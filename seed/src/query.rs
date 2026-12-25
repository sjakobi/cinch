//! The query graph: demand-driven queries with recorded dependencies,
//! early cutoff by fingerprint, negative lookups as dependencies, and
//! interface-first pipelining (design/compilation-speed.md section 3,
//! design/incremental-recompilation.md).
//!
//! Shape, in Salsa's and Shake's terms and in this compiler's:
//!
//! * A [`Query`] is a key, an [`Engine`] is the memo table plus a revision
//!   counter, and a [`Subject`] computes values. A subject reads its
//!   dependencies through [`get`], so the engine records what the
//!   evaluation actually read rather than what a schema says it should
//!   have read.
//! * Verification is by fingerprint. A memo entry whose every recorded
//!   dependency still carries the fingerprint it had when the entry was
//!   written is valid for the current revision and is not re-executed.
//!   That is Shake's early cutoff, and it is what makes a recomputed
//!   query whose output fingerprint held leave its dependents alone.
//! * A negative lookup is an ordinary cached value ([`Value::Instances`]
//!   with no ids). Recording the searched bucket as a dependency is what
//!   makes "no instance for `C T`" invalidate when a matching instance
//!   appears, and what keeps it valid when one appears elsewhere.
//! * Inputs ([`Query::Input`]) are the leaves a client sets with
//!   [`Engine::set_input`]. Only a set that changes a value's fingerprint
//!   bumps the revision, and the revision is the only thing that makes
//!   anything stale, so setting an input to what it already was costs
//!   nothing.
//!
//! Correctness discipline: a cycle is an error naming the chain, never a
//! guess, and a caller that hits one falls back to the coarser module
//! closure it already had. A bug here costs time, never a stale build.
//!
//! Every query this module defines is answered from state the compiler
//! already produced. `erasedCore` and `ownedCore` from the design note are
//! deliberately absent: erasure and reference counting are whole-program
//! passes over the merged program, not functions of one declaration's
//! inputs, so memoizing them per declaration would record a dependency
//! set that does not describe the work. They become queries when those
//! passes take declaration granularity.

use crate::core::{FnDef, Program};
use crate::interface::{self, Iface};
use crate::meta_eval::{self, DerivationTrace, MetaEngine};
use crate::meta_tables::{CanonicalRows, MetaScope, MetaValue, TableId};
use crate::{Error, Result};
use std::collections::{BTreeMap, BTreeSet};

// ============================================================ keys and values

/// One build revision. A revision is bumped only when an input's
/// fingerprint changes, so "valid at the current revision" means "verified
/// against the current inputs".
pub type Revision = u64;

/// Tiered input/memo durability (Salsa `Durability::Low` vs `Durability::High`):
/// Tier-0 sealed library/prelude/external `.cpk` inputs use `High`, allowing O(1)
/// verification skip when only `Low` workspace files changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Durability {
    Low,
    High,
}

/// Stratum identifier inside a single Step 2 / Step 4 meta evaluation pass.
pub type StratumId = u32;

/// Core analysis fact kinds stored in `Query::CoreAnalysisFacts` and reclaimed
/// after `.cpk` + `.o` emission while preserving content digests.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CoreFactKind {
    Escape,
    Usage,
    TailCall,
    NoAlloc,
    CallSummary,
    FlowSummary,
    CoreIr,
    CoreCfgDom,
    CoreSsa,
    CoreStoresReads,
    CoreGuards,
    ElabInfo,
}

/// Demanded secondary-index bucket key for `Query::MetaTableBucket`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MetaIndexKey {
    pub col_index: u16,
    pub key_value: String,
}

/// A query key.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Query {
    /// A named leaf: a module's source hash, a class's visible instance
    /// set. Nothing computes an input; a client sets it.
    Input(String),
    /// One item's contract projection (interface rows: scheme,
    /// contract facts, layouts, laws, `scc_hash`).
    Signature(String),
    /// One item's checked body (its units' `FnDef` state, span free).
    ElaboratedBody(String),
    /// One item's total-body closure (the primitive bodies its contract
    /// projection carries).
    ProofClosure(String),
    /// The instances that can serve `class` at `head`; `"*"` asks for
    /// every instance of the class. An empty answer is the negative
    /// lookup.
    InstanceBucket(String, String),
    /// One item's optimization summary: what the optimizer decided about
    /// the units it owns.
    OptSummary(String),
    /// One codegen unit's emitted IR text.
    Object(String),
    /// Converged relational table/lattice stored as provenance-free SoA `CanonicalRows`.
    MetaTable(MetaScope, TableId),
    /// Secondary index bucket read by a rule on a `(scope, table, col_index, key)`.
    MetaTableBucket(MetaScope, TableId, MetaIndexKey),
    /// Stratified meta fixpoint digest for `(scope, stratum)`.
    MetaStratum(MetaScope, StratumId),
    /// Generated AST/Core declarations digest for a module produced by Step 2.
    GeneratedDecls(String),
    /// Heavy Core analysis fact (`Escape`, `Usage`, `TailCall`, `NoAlloc`,
    /// `CallSummary`, `FlowSummary`) eligible for LRU / post-emit eviction.
    CoreAnalysisFacts(String, CoreFactKind),
}

impl Query {
    /// The input naming one module's source.
    pub fn source(module: &str) -> Query {
        Query::Input(format!("source:{module}"))
    }

    /// The input naming one class's visible instance set.
    pub fn instances(class: &str) -> Query {
        Query::Input(format!("instances:{class}"))
    }

    /// The item a query is about, when it is about one.
    pub fn item(&self) -> Option<&str> {
        match self {
            Query::Signature(item)
            | Query::ElaboratedBody(item)
            | Query::ProofClosure(item)
            | Query::OptSummary(item)
            | Query::Object(item)
            | Query::GeneratedDecls(item)
            | Query::CoreAnalysisFacts(item, _) => Some(item),
            _ => None,
        }
    }
}

/// A query value. Covers text, instance sets, packed SoA `CanonicalRows`
/// (with zero provenance), and evicted heavy facts with intact digests.
#[derive(crate::StackClone, Debug, PartialEq, Eq)]
pub enum Value {
    Text(String),
    Instances(Vec<String>),
    MetaRows(CanonicalRows),
    Evicted {
        kind_tag: &'static str,
        digest: String,
    },
}

impl Value {
    pub fn text(&self) -> Option<&str> {
        match self {
            Value::Text(t) => Some(t),
            Value::Instances(_) | Value::MetaRows(_) | Value::Evicted { .. } => None,
        }
    }

    pub fn instances(&self) -> Option<&[String]> {
        match self {
            Value::Instances(ids) => Some(ids),
            Value::Text(_) | Value::MetaRows(_) | Value::Evicted { .. } => None,
        }
    }

    pub fn meta_rows(&self) -> Option<&CanonicalRows> {
        match self {
            Value::MetaRows(rows) => Some(rows),
            Value::Text(_) | Value::Instances(_) | Value::Evicted { .. } => None,
        }
    }

    pub fn is_evicted(&self) -> bool {
        matches!(self, Value::Evicted { .. })
    }
}

/// What a query's value is worth to its dependents. Equal fingerprints
/// mean downstream work is reusable; that is the whole contract. The
/// fingerprint carries its value's kind, because an empty text and an
/// empty instance list are different answers.
pub trait QueryValue: Clone {
    fn fingerprint(&self) -> String;
}

impl QueryValue for Value {
    fn fingerprint(&self) -> String {
        match self {
            Value::Text(t) => format!("t:{}", interface::content_hash(t)),
            Value::Instances(ids) => {
                format!("i:{}", interface::content_hash(&ids.join("\u{1}")))
            }
            Value::MetaRows(rows) => format!("m:{:032x}", rows.content_hash_128),
            Value::Evicted { digest, .. } => digest.clone(),
        }
    }
}

// ============================================================ the engine

/// A subject computes one query's value, reading its dependencies through
/// [`get`]. `evaluate` is called only when the memo has no entry valid for
/// the current revision, so it may be as expensive as the real work is.
pub trait Subject<V: QueryValue> {
    fn evaluate(&mut self, engine: &mut Engine<V>, key: &Query) -> Result<V>;
}

/// What one round of demand actually did (the honesty discipline: report
/// the counts, do not assume them).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Queries evaluated from scratch.
    pub executed: usize,
    /// Stale entries whose dependency fingerprints all held: verified
    /// without re-executing.
    pub verified: usize,
    /// Entries already valid at the current revision: no walk at all.
    pub hits: usize,
    /// Queries that re-executed and produced the fingerprint they had
    /// before. Their dependents were reused, which is early cutoff.
    pub cutoff: Vec<Query>,
    /// Queries that re-executed and produced a different fingerprint:
    /// what the change actually reached.
    pub changed: Vec<Query>,
    /// The revision this round ran at.
    pub revision: Revision,
}

impl Report {
    /// Merge another report into this one.
    pub fn absorb(&mut self, other: &Report) {
        self.executed += other.executed;
        self.verified += other.verified;
        self.hits += other.hits;
        self.cutoff.extend(other.cutoff.iter().cloned());
        self.changed.extend(other.changed.iter().cloned());
        self.revision = other.revision;
    }
}

struct Memo<V> {
    value: V,
    fingerprint: String,
    /// The revision this entry was last proven valid at.
    verified_at: Revision,
    /// The revision the value last actually changed at. Early cutoff keeps
    /// the old revision when a re-execution reproduces the value.
    changed_at: Revision,
    /// Minimum durability of all inputs/queries read while computing this entry.
    durability: Durability,
    /// Monotonic access tick for LRU eviction of heavy `CoreAnalysisFacts`.
    last_accessed_rev: u64,
    /// The dependencies the evaluation read, with each one's fingerprint
    /// at the moment it was read.
    deps: Vec<(Query, String)>,
    /// Set by [`Engine::force`]: the value must be recomputed whatever the
    /// dependencies say, because the state it reads was replaced.
    forced: bool,
}

/// One evaluation in progress: the key being evaluated, dependencies read, and
/// running minimum durability.
struct Frame {
    key: Query,
    deps: Vec<(Query, String)>,
    min_durability: Durability,
}

/// The memo table and the revision counter.
pub struct Engine<V: QueryValue> {
    revision: Revision,
    memo: BTreeMap<Query, Memo<V>>,
    frames: Vec<Frame>,
    report: Report,
    low_changed_at: Revision,
    high_changed_at: Revision,
    access_clock: u64,
    /// Evaluations in the current round, so a runaway graph fails with a
    /// number instead of hanging a build.
    executed_this_round: usize,
    budget: usize,
}

impl<V: QueryValue> Default for Engine<V> {
    #[crate::grows_stack]
    fn default() -> Self {
        Engine::new()
    }
}

impl<V: QueryValue> Engine<V> {
    #[crate::grows_stack]
    pub fn new() -> Engine<V> {
        Engine {
            revision: 1,
            memo: BTreeMap::new(),
            frames: Vec::new(),
            report: Report::default(),
            low_changed_at: 1,
            high_changed_at: 1,
            access_clock: 1,
            executed_this_round: 0,
            budget: 8_000_000,
        }
    }

    fn bump_clock(&mut self) -> u64 {
        self.access_clock += 1;
        self.access_clock
    }

    pub fn last_changed_at(&self, durability: Durability) -> Revision {
        match durability {
            Durability::Low => self.low_changed_at.max(self.high_changed_at),
            Durability::High => self.high_changed_at,
        }
    }

    pub fn revision(&self) -> Revision {
        self.revision
    }

    pub fn report(&self) -> &Report {
        &self.report
    }

    /// Take the report, leaving a fresh one. A round's counters and its
    /// cutoff and changed lists are what one rebuild did.
    pub fn take_report(&mut self) -> Report {
        self.executed_this_round = 0;
        let mut out = std::mem::take(&mut self.report);
        out.revision = self.revision;
        out
    }

    pub fn memo_len(&self) -> usize {
        self.memo.len()
    }

    /// The dependencies the last evaluation of `key` recorded.
    pub fn dependencies_of(&self, key: &Query) -> Option<&[(Query, String)]> {
        self.memo.get(key).map(|m| m.deps.as_slice())
    }

    pub fn is_memoized(&self, key: &Query) -> bool {
        self.memo.contains_key(key)
    }

    /// A memo entry's value, fingerprint, and the revision it last changed
    /// at (a probe and the store's writer read these).
    pub fn memo(&self, key: &Query) -> Option<(&V, &str, Revision)> {
        self.memo
            .get(key)
            .map(|m| (&m.value, m.fingerprint.as_str(), m.changed_at))
    }

    /// Every memo entry, for a writer that files them all.
    pub fn entries(&self) -> impl Iterator<Item = (&Query, &V, Revision, &[(Query, String)])> {
        self.memo
            .iter()
            .map(|(k, m)| (k, &m.value, m.changed_at, m.deps.as_slice()))
    }

    /// Set a named input with explicit durability. Returns whether it bumped the revision.
    pub fn set_input_with_durability(
        &mut self,
        name: &str,
        value: V,
        durability: Durability,
    ) -> bool {
        let key = Query::Input(name.to_string());
        let fingerprint = value.fingerprint();
        let seq = self.bump_clock();
        if let Some(m) = self.memo.get_mut(&key) {
            if m.fingerprint == fingerprint && m.durability == durability {
                m.verified_at = self.revision;
                m.last_accessed_rev = seq;
                return false;
            }
        }
        self.revision += 1;
        let changed_at = self.revision;
        match durability {
            Durability::Low => self.low_changed_at = changed_at,
            Durability::High => self.high_changed_at = changed_at,
        }
        self.memo.insert(
            key,
            Memo {
                value,
                fingerprint,
                verified_at: changed_at,
                changed_at,
                durability,
                last_accessed_rev: seq,
                deps: Vec::new(),
                forced: false,
            },
        );
        true
    }

    /// Set a named input (`Durability::Low`). Returns whether it bumped the revision,
    /// which happens exactly when the value's fingerprint changed: setting an
    /// input to what it already was invalidates nothing.
    pub fn set_input(&mut self, name: &str, value: V) -> bool {
        self.set_input_with_durability(name, value, Durability::Low)
    }

    /// Every input's `(name, fingerprint)` the memo holds, sorted: the
    /// record of what the memo was computed against.
    pub fn inputs(&self) -> Vec<(String, String)> {
        self.memo
            .iter()
            .filter_map(|(k, m)| match k {
                Query::Input(name) => Some((name.clone(), m.fingerprint.clone())),
                _ => None,
            })
            .collect()
    }

    /// Install a memo entry read back from the store. The entry is stale
    /// by construction (`verified_at` is zero, and revisions start at one),
    /// so the next demand verifies it against the current inputs instead
    /// of trusting it. The store is advisory, and this is where that is
    /// enforced.
    pub fn restore(
        &mut self,
        key: Query,
        value: V,
        changed_at: Revision,
        deps: Vec<(Query, String)>,
    ) {
        if self.memo.contains_key(&key) {
            return;
        }
        let fingerprint = value.fingerprint();
        let seq = self.bump_clock();
        self.memo.insert(
            key,
            Memo {
                value,
                fingerprint,
                verified_at: 0,
                changed_at,
                durability: Durability::Low,
                last_accessed_rev: seq,
                deps,
                forced: false,
            },
        );
    }

    /// Mark these entries as needing a recomputation even if every
    /// recorded dependency still holds. A client calls this when the
    /// state a query reads has been replaced by a fresh computation (a
    /// re-checked module), where the inputs may legitimately be identical
    /// while the value is new. The prior fingerprint is kept, so the
    /// recomputation still reports a cutoff when it reproduces the value.
    pub fn force(&mut self, keys: impl IntoIterator<Item = Query>) {
        for key in keys {
            if let Some(m) = self.memo.get_mut(&key) {
                m.verified_at = 0;
                m.forced = true;
            }
        }
    }

    /// Every memo entry that recorded a dependency on something in
    /// `seeds`, transitively, over the dependencies the evaluations
    /// actually read. This is the recorded-reads dirty set, and it is
    /// what makes the graph precise: an item that mentions a changed
    /// declaration in a comment, or references it only from a body whose
    /// fingerprint the change cannot move, is not in it, while an item
    /// whose instance search consulted a bucket whose answer moved is.
    pub fn stale_from(&self, seeds: &BTreeSet<Query>) -> BTreeSet<Query> {
        // The reverse of the recorded dependency edges.
        let mut dependents: BTreeMap<&Query, Vec<&Query>> = BTreeMap::new();
        for (key, memo) in &self.memo {
            for (dep, _) in &memo.deps {
                dependents.entry(dep).or_default().push(key);
            }
        }
        let mut stale: BTreeSet<Query> = BTreeSet::new();
        let mut work: Vec<Query> = seeds.iter().cloned().collect();
        while let Some(q) = work.pop() {
            for next in dependents.get(&q).into_iter().flatten() {
                if stale.insert((*next).clone()) {
                    work.push((*next).clone());
                }
            }
        }
        stale
    }

    fn record(&mut self, key: &Query, fingerprint: String, dep_durability: Durability) {
        if let Some(frame) = self.frames.last_mut() {
            if dep_durability < frame.min_durability {
                frame.min_durability = dep_durability;
            }
            if frame.deps.iter().any(|(k, _)| k == key) {
                return;
            }
            frame.deps.push((key.clone(), fingerprint));
        }
    }

    fn cycle(&self, at: usize, key: &Query) -> Error {
        let mut chain: Vec<String> = self.frames[at..]
            .iter()
            .map(|f| format!("{:?}", f.key))
            .collect();
        chain.push(format!("{key:?}"));
        Error::plain(format!("query cycle: {}", chain.join(" -> ")))
    }
}

impl Engine<Value> {
    /// Evict oldest resident `CoreAnalysisFacts` values when count exceeds `max_resident`.
    /// Replaces payloads with `Value::Evicted` while preserving exact `memo.fingerprint`.
    pub fn evict_core_analysis_lru(&mut self, max_resident: usize) -> usize {
        let mut resident: Vec<(u64, Query)> = self
            .memo
            .iter()
            .filter_map(|(k, m)| {
                if matches!(k, Query::CoreAnalysisFacts(_, _)) && !m.value.is_evicted() {
                    Some((m.last_accessed_rev, k.clone()))
                } else {
                    None
                }
            })
            .collect();
        if resident.len() <= max_resident {
            return 0;
        }
        resident.sort_by_key(|(seq, _)| *seq);
        let to_evict = resident.len() - max_resident;
        let mut evicted = 0usize;
        for (_, k) in resident.into_iter().take(to_evict) {
            if let Some(m) = self.memo.get_mut(&k) {
                m.value = Value::Evicted {
                    kind_tag: "CoreAnalysisFacts",
                    digest: m.fingerprint.clone(),
                };
                evicted += 1;
            }
        }
        evicted
    }

    /// Reclaim ALL resident `CoreAnalysisFacts` buffers after `.cpk` and `.o` emission,
    /// retaining intact digests (`Value::Evicted`) for incremental verification.
    pub fn reclaim_core_analysis_after_emit(&mut self) -> usize {
        self.evict_core_analysis_lru(0)
    }

    pub fn resident_core_analysis_count(&self) -> usize {
        self.memo
            .iter()
            .filter(|(k, m)| matches!(k, Query::CoreAnalysisFacts(_, _)) && !m.value.is_evicted())
            .count()
    }

    pub fn resident_meta_bytes(&self) -> usize {
        self.memo
            .values()
            .filter_map(|m| m.value.meta_rows())
            .map(CanonicalRows::heap_bytes)
            .sum()
    }
}

/// Demand one query. The subject is asked only when the memo has no entry
/// valid for the current revision, and every read the evaluation performs
/// is recorded against the enclosing evaluation.
pub fn get<S: Subject<V>, V: QueryValue>(
    engine: &mut Engine<V>,
    subject: &mut S,
    key: &Query,
) -> Result<V> {
    if let Some(at) = engine.frames.iter().position(|f| &f.key == key) {
        return Err(engine.cycle(at, key));
    }
    let seq = engine.bump_clock();
    // Inputs are leaves: no subject computes them.
    if let Query::Input(_) = key {
        let Some(m) = engine.memo.get_mut(key) else {
            return Err(Error::plain(format!(
                "query graph: the input {key:?} was never set, so nothing can depend on it"
            )));
        };
        m.last_accessed_rev = seq;
        let (value, fingerprint, dur) = (m.value.clone(), m.fingerprint.clone(), m.durability);
        engine.record(key, fingerprint, dur);
        return Ok(value);
    }
    // A live entry needs no walk.
    if let Some(m) = engine.memo.get_mut(key) {
        if m.verified_at == engine.revision {
            m.last_accessed_rev = seq;
            let (value, fingerprint, dur) = (m.value.clone(), m.fingerprint.clone(), m.durability);
            engine.report.hits += 1;
            engine.record(key, fingerprint, dur);
            return Ok(value);
        }
    }
    // Tier-0 (`Durability::High`) fast path: if no `High` input has changed since
    // this entry was last verified, validate in O(1) without walking dep edges.
    let high_changed = engine.last_changed_at(Durability::High);
    if let Some(m) = engine.memo.get_mut(key) {
        if !m.forced && m.durability == Durability::High && high_changed <= m.verified_at {
            m.verified_at = engine.revision;
            m.last_accessed_rev = seq;
            let (value, fingerprint, dur) = (m.value.clone(), m.fingerprint.clone(), m.durability);
            engine.report.verified += 1;
            engine.record(key, fingerprint, dur);
            return Ok(value);
        }
    }
    // A stale entry is verified by re-reading its dependencies: each one is
    // demanded (which may itself verify or re-execute), and the entry holds
    // only when every fingerprint is the one it was written with.
    let forced = engine.memo.get(key).map(|m| m.forced).unwrap_or(false);
    if let Some(deps) = engine.memo.get(key).map(|m| m.deps.clone()).filter(|_| !forced) {
        let mut holds = true;
        for (dep, was) in &deps {
            if get(engine, subject, dep)?.fingerprint() != *was {
                holds = false;
                break;
            }
        }
        if holds {
            let mut out = None;
            if let Some(m) = engine.memo.get_mut(key) {
                m.verified_at = engine.revision;
                m.last_accessed_rev = seq;
                out = Some((m.value.clone(), m.fingerprint.clone(), m.durability));
            }
            if let Some((value, fingerprint, dur)) = out {
                engine.report.verified += 1;
                engine.record(key, fingerprint, dur);
                return Ok(value);
            }
        }
    }
    // Execute.
    if engine.executed_this_round >= engine.budget {
        return Err(Error::plain(format!(
            "query graph: {} evaluations in one round, which is the budget; \
             the graph is not converging",
            engine.budget
        )));
    }
    engine.executed_this_round += 1;
    engine.frames.push(Frame {
        key: key.clone(),
        deps: Vec::new(),
        min_durability: Durability::High,
    });
    let evaluated = subject.evaluate(engine, key);
    let frame = engine.frames.pop().expect("the frame just pushed");
    let value = evaluated?;
    let fingerprint = value.fingerprint();
    let prior = engine
        .memo
        .get(key)
        .map(|m| (m.fingerprint.clone(), m.changed_at));
    let (changed_at, cut) = match &prior {
        Some((old, at)) if *old == fingerprint => (*at, true),
        _ => (engine.revision, false),
    };
    match &prior {
        Some(_) if cut => engine.report.cutoff.push(key.clone()),
        Some(_) => engine.report.changed.push(key.clone()),
        None => {}
    }
    engine.report.executed += 1;
    let dur = frame.min_durability;
    engine.memo.insert(
        key.clone(),
        Memo {
            value: value.clone(),
            fingerprint: fingerprint.clone(),
            verified_at: engine.revision,
            changed_at,
            durability: dur,
            last_accessed_rev: seq,
            deps: frame.deps,
            forced: false,
        },
    );
    engine.record(key, fingerprint, dur);
    Ok(value)
}

/// Demand one query and guarantee a resident (non-evicted) payload, recomputing
/// on demand if a `CoreAnalysisFacts` entry was previously evicted to `Value::Evicted`.
pub fn get_resident<S: Subject<Value>>(
    engine: &mut Engine<Value>,
    subject: &mut S,
    key: &Query,
) -> Result<Value> {
    let val = get(engine, subject, key)?;
    if !val.is_evicted() {
        return Ok(val);
    }
    engine.force([key.clone()]);
    get(engine, subject, key)
}

/// Separate on-demand derivation provenance query (NEVER stored on `CanonicalRows`).
pub fn explain_derivation(
    meta_engine: &MetaEngine<'_>,
    table: TableId,
    key: &[MetaValue],
) -> Option<DerivationTrace> {
    meta_eval::explain_derivation_values(meta_engine, table, key)
}

// ============================================================ the compiler's queries

/// One module as the queries see it: its source identity, its checked
/// contract, and its checked units. Borrowed, so analysis costs no copy.
#[derive(Clone, Copy)]
pub struct ModuleView<'a> {
    pub source_hash: &'a str,
    pub iface: &'a Iface,
    pub fns: &'a [FnDef],
}

/// The reference dependencies of one item: what its contract mentions
/// (`surface`) and what its body references (`body`).
#[derive(Clone, Debug, Default)]
pub struct Deps {
    pub surface: Vec<String>,
    pub body: Vec<String>,
}

/// One instance-search row the checker recorded: the declaration whose
/// check searched the bucket, the class, and the head symbol (`"*"` when
/// the head was not determined). A row is recorded whether or not the
/// search found an instance, which is what makes the negative case a
/// dependency.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchRow {
    pub decl: String,
    pub class: String,
    pub head: String,
}

/// The subject: the checked state and the emission, in the shape the
/// queries read.
#[derive(Default)]
pub struct QueryState<'a> {
    pub modules: BTreeMap<String, ModuleView<'a>>,
    /// Item id to its reference dependencies.
    pub deps: BTreeMap<String, Deps>,
    /// Item id to the instance-search buckets its check consulted.
    pub searches: BTreeMap<String, Vec<(String, String)>>,
    /// Class to its implicit instances: `(item id, normalized head)`.
    pub instances: BTreeMap<String, Vec<(String, String)>>,
    /// Module to the item ids it owns (including its module node).
    pub items: BTreeMap<String, Vec<String>>,
    /// Contract fact node id to the fact it states. A fact node's
    /// signature is the fact, and it reads nothing back into its owner:
    /// the owner's own signature already reads the fact, so reading back
    /// would be a cycle with no information in it.
    pub facts: BTreeMap<String, String>,
    /// The emitted IR text of each codegen unit, by symbol.
    pub units: BTreeMap<String, String>,
    /// The optimizer's per-unit decision facts, rendered.
    pub inline: BTreeMap<String, String>,
    /// Compact SoA `CanonicalRows` populated ONLY for demanded or `#[materialize]` tables.
    pub meta_tables: BTreeMap<(MetaScope, TableId), CanonicalRows>,
    /// Tables explicitly marked `#[materialize]`.
    pub materialized_tables: BTreeSet<(MetaScope, TableId)>,
    /// Rule-driven table read demand set (0 bytes allocated for unread tables).
    pub demanded_tables: BTreeSet<(MetaScope, TableId)>,
    /// Rule-driven secondary index demand set (0 bytes for unread indices).
    pub demanded_indices: BTreeSet<(MetaScope, TableId, u16)>,
    /// Stratified meta fixpoint digests keyed by `(scope, stratum)`.
    pub meta_strata: BTreeMap<(MetaScope, StratumId), String>,
    /// Generated declarations digest per module.
    pub generated_decls: BTreeMap<String, String>,
    /// Heavy Core analysis facts (LRU-evictable & batch-reclaimable after emit).
    pub core_analysis_facts: BTreeMap<(String, CoreFactKind), String>,
    /// Compact SoA `CanonicalRows` for per-function `CoreAnalysisFacts` queries.
    pub core_analysis_rows: BTreeMap<(String, CoreFactKind), CanonicalRows>,
    /// Modules whose durability should be promoted to `Durability::High` (Tier-0 deps).
    pub high_durability_modules: BTreeSet<String>,
}

impl<'a> QueryState<'a> {
    /// Build the state from a checked program and its emission. `deps` and
    /// `searches` come from the graph builder and the checker's recorder;
    /// the rest is derived here so one call site assembles it.
    pub fn of(
        modules: BTreeMap<String, ModuleView<'a>>,
        program: &Program,
        deps: BTreeMap<String, Deps>,
        searches: BTreeMap<String, Vec<(String, String)>>,
    ) -> QueryState<'a> {
        let mut instances: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
        for inst in &program.instances {
            let head = crate::driver::incremental::instance_head(&inst.id.symbol(), &modules);
            instances
                .entry(inst.class.clone())
                .or_default()
                .push((format!("i:{}", inst.id.symbol()), head));
        }
        for rows in instances.values_mut() {
            rows.sort();
            rows.dedup();
        }
        let mut items: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (module, view) in &modules {
            let mut ids = vec![format!("m:{module}.")];
            ids.extend(crate::driver::incremental::item_ids_from(view.iface, module));
            items.insert(module.clone(), ids);
        }
        let mut core_analysis_facts: BTreeMap<(String, CoreFactKind), String> = BTreeMap::new();
        for (module, view) in &modules {
            if !view.iface.call_summary.summary_digest.is_empty() {
                core_analysis_facts.insert(
                    (module.clone(), CoreFactKind::CallSummary),
                    view.iface.call_summary.summary_digest.clone(),
                );
            }
        }
        QueryState {
            modules,
            deps,
            searches,
            instances,
            items,
            facts: BTreeMap::new(),
            units: BTreeMap::new(),
            inline: BTreeMap::new(),
            meta_tables: BTreeMap::new(),
            materialized_tables: BTreeSet::new(),
            demanded_tables: BTreeSet::new(),
            demanded_indices: BTreeSet::new(),
            meta_strata: BTreeMap::new(),
            generated_decls: BTreeMap::new(),
            core_analysis_facts,
            core_analysis_rows: BTreeMap::new(),
            high_durability_modules: BTreeSet::new(),
        }
    }

    /// Record the emission: the per-unit IR text and the optimizer's
    /// per-unit facts. Both are what `Object` and `OptSummary` answer
    /// from, so a state without them answers those two queries with empty
    /// text, which is honest (nothing was emitted) and not a stub.
    pub fn set_emission(
        &mut self,
        units: BTreeMap<String, String>,
        inline: BTreeMap<String, String>,
    ) {
        self.units = units;
        self.inline = inline;
    }

    /// The module an item id belongs to (the longest module prefix).
    fn module_of(&self, item: &str) -> Option<String> {
        let name = crate::driver::incremental::name_of_id(item);
        let mut best: Option<&String> = None;
        for m in self.modules.keys() {
            if name == m.as_str() || name.starts_with(&format!("{m}.")) {
                if best.map(|b: &String| m.len() > b.len()).unwrap_or(true) {
                    best = Some(m);
                }
            }
        }
        best.cloned()
    }

    /// The view of the module that owns `item`, copied out with its own
    /// `'a` lifetime: reading a dependency needs `&mut self`, so the view
    /// cannot keep borrowing it.
    fn view(&self, item: &str) -> Result<(ModuleView<'a>, String)> {
        let module = self
            .module_of(item)
            .ok_or_else(|| Error::plain(format!("query graph: no module owns the item {item}")))?;
        let view = self
            .modules
            .get(&module)
            .ok_or_else(|| Error::plain(format!("query graph: no view for module {module}")))?;
        Ok((*view, module))
    }

    /// The unit symbols a declaration owns: its own symbol, the units
    /// under it (methods, hoisted closures), and its dictionary factory.
    fn owned_units(&self, module: &str, item: &str, fns: &[FnDef]) -> Vec<String> {
        let name = crate::driver::incremental::name_of_id(item);
        let prefix = format!("{name}.");
        let mut out: Vec<String> = Vec::new();
        for f in fns {
            if f.id.symbol() == name || f.id.as_str().starts_with(&prefix) {
                out.push(f.id.to_string());
            }
        }
        // An instance's dictionary factory and methods are spelled
        // `<Module>.<instance id>` with the instance's own identity, which
        // the `name` above already is; the factory adds `.mk`.
        if crate::driver::incremental::kind_of_id(item)
            == crate::driver::incremental::ItemKind::Instance
        {
            let mk = format!("{name}.mk");
            if !out.contains(&mk) {
                out.push(mk);
            }
        }
        let _ = module;
        out.sort();
        out.dedup();
        out
    }
}

/// The head symbol of a rendered instance target: its first identifier,
/// normalized (see [`normalize_head`]). `None` when the target does not
/// start with one (a metavariable, a product).
pub fn head_symbol(target: &str) -> Option<String> {
    let head: String = target
        .trim_start()
        .chars()
        .take_while(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '\'' | '.' | '/'))
        .collect();
    if head.is_empty() || head.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(true) {
        return None;
    }
    Some(normalize_head(&head))
}

/// The comparison form of a head symbol. A checked type identity is
/// spelled `module.Count` (or `mod/sub.Count`) and an interface target `Count`; comparing the
/// last segment makes the two agree. Two modules' same-named types then
/// share a bucket, which only makes the dependency coarser: a change
/// re-executes more, never less.
pub fn normalize_head(head: &str) -> String {
    head.rsplit(&['.', '/'][..]).next().unwrap_or(head).to_string()
}

impl<'a> Subject<Value> for QueryState<'a> {
    fn evaluate(&mut self, engine: &mut Engine<Value>, key: &Query) -> Result<Value> {
        match key {
            Query::Input(_) => Err(Error::plain(format!(
                "query graph: the input {key:?} has no evaluation"
            ))),
            Query::Signature(item) => {
                // A contract fact node's contract is the fact itself.
                if crate::driver::incremental::kind_of_id(item)
                    == crate::driver::incremental::ItemKind::Contract
                {
                    let fact = self.facts.get(item).cloned().ok_or_else(|| {
                        Error::plain(format!("query graph: no fact recorded for {item}"))
                    })?;
                    let module = self
                        .module_of(item)
                        .ok_or_else(|| Error::plain(format!("query graph: no module owns {item}")))?;
                    get(engine, self, &Query::source(&module))?;
                    return Ok(Value::Text(fact));
                }
                let (view, module) = self.view(item)?;
                let iface = view.iface;
                get(engine, self, &Query::source(&module))?;
                // A module node's contract is the whole module's surface,
                // so it reads every item it owns and every module it
                // imports. That is what makes a change reach an importer
                // that names none of the changed declarations itself, which
                // is the `.cinchif` chain's own rule.
                let module_signature = crate::driver::incremental::kind_of_id(item)
                    == crate::driver::incremental::ItemKind::Module;
                if module_signature {
                    for own in self.items.get(&module).cloned().unwrap_or_default() {
                        if &own != item {
                            get(engine, self, &Query::Signature(own))?;
                        }
                    }
                }
                let surface = self
                    .deps
                    .get(item)
                    .map(|d| d.surface.clone())
                    .unwrap_or_default();
                // Unindexed effects conservatively reference the owning
                // module. Its source is already an input above. Depend on
                // the same imported contracts directly, without a cycle
                // through the aggregate signature that contains this item.
                let module_item = format!("m:{module}.");
                if module_signature || surface.contains(&module_item) {
                    for import in &iface.imports {
                        if import.in_scc {
                            // Intra-SCC module contracts converge via shared `scc_hash`;
                            // reading the peer's `Signature` directly would recurse.
                            // Use a stable key `scc_hash:<module>` so changing the hash
                            // updates the existing input in place without leaking stale keys.
                            if iface.scc_hash.is_some() {
                                get(engine, self, &Query::Input(format!("scc_hash:{module}")))?;
                            } else {
                                get(engine, self, &Query::source(&import.module))?;
                            }
                        } else if self.modules.contains_key(&import.module) {
                            get(
                                engine,
                                self,
                                &Query::Signature(format!("m:{}.", import.module)),
                            )?;
                        }
                    }
                }
                for dep in &surface {
                    if dep != item && dep != &module_item {
                        get(engine, self, &Query::Signature(dep.clone()))?;
                    }
                }
                // A contract projection carries the item's total-body
                // rows, so it reads the closure that produced them.
                get(engine, self, &Query::ProofClosure(item.clone()))?;
                Ok(Value::Text(crate::driver::incremental::surface_text(
                    iface, item,
                )))
            }
            Query::ElaboratedBody(item) => {
                let (view, module) = self.view(item)?;
                let fns = view.fns;
                get(engine, self, &Query::Signature(item.clone()))?;
                get(engine, self, &Query::source(&module))?;
                let body = self.deps.get(item).map(|d| d.body.clone()).unwrap_or_default();
                for dep in &body {
                    if dep != item {
                        // A body reference reads the callee's CONTRACT and
                        // not its body: the checker elaborates a call from
                        // the callee's scheme, and a dependency is an
                        // interface (D3). This is the split that makes
                        // interface-first pipelining possible: the body
                        // layer never gates the signature layer, so a
                        // module's contract is usable the moment it exists
                        // and the optimizer is the only layer that reads
                        // bodies.
                        get(engine, self, &Query::Signature(dep.clone()))?;
                    }
                }
                for (class, head) in self.searches.get(item).cloned().unwrap_or_default() {
                    get(engine, self, &Query::InstanceBucket(class, head))?;
                }
                Ok(Value::Text(crate::driver::incremental::body_text(
                    &module, item, fns,
                )))
            }
            Query::ProofClosure(item) => {
                let (view, module) = self.view(item)?;
                let iface = view.iface;
                get(engine, self, &Query::source(&module))?;
                Ok(Value::Text(crate::driver::incremental::proof_text(
                    iface, item,
                )))
            }
            Query::InstanceBucket(class, head) => {
                get(engine, self, &Query::instances(class))?;
                let mut found: Vec<String> = Vec::new();
                for (item, inst_head) in self.instances.get(class).cloned().unwrap_or_default() {
                    if head == "*" || &inst_head == head {
                        found.push(item);
                    }
                }
                found.sort();
                // The candidates' contracts are read: an instance whose
                // signature changes can change which candidate serves the
                // head (its context, its implicitness), so the answer
                // depends on them and not only on the input's id list.
                for item in &found {
                    get(engine, self, &Query::Signature(item.clone()))?;
                }
                Ok(Value::Instances(found))
            }
            Query::OptSummary(item) => {
                let (view, module) = self.view(item)?;
                let fns = view.fns;
                get(engine, self, &Query::ElaboratedBody(item.clone()))?;
                // The optimizer is the layer that reads bodies: an
                // inlined callee's body is copied into this unit, so the
                // summary depends on the bodies this unit references.
                for dep in self.deps.get(item).map(|d| d.body.clone()).unwrap_or_default() {
                    if dep != *item {
                        get(engine, self, &Query::ElaboratedBody(dep))?;
                    }
                }
                let mut rows: Vec<String> = Vec::new();
                for symbol in self.owned_units(&module, item, fns) {
                    if let Some(facts) = self.inline.get(&symbol) {
                        rows.push(format!("{symbol}={facts}"));
                    }
                }
                Ok(Value::Text(rows.join("\n")))
            }
            Query::Object(symbol) => {
                // A unit's IR is a function of the unit's own body and of
                // every body the optimizer copied into it, which is the
                // `OptSummary`'s dependency set. Reading the summary here
                // rather than the bodies keeps that set in one place.
                let owner = self
                    .owner_of_unit(symbol)
                    .ok_or_else(|| Error::plain(format!("query graph: no declaration owns the unit {symbol}")))?;
                get(engine, self, &Query::OptSummary(owner))?;
                Ok(Value::Text(
                    self.units.get(symbol).cloned().unwrap_or_default(),
                ))
            }
            Query::MetaTable(scope, tid) => {
                // Constraint (2): unread tables allocate 0 bytes unless `#[materialize]`.
                if !self.demanded_tables.contains(&(*scope, *tid))
                    && !self.materialized_tables.contains(&(*scope, *tid))
                {
                    return Ok(Value::MetaRows(CanonicalRows::empty(*tid, *scope, false, 0)));
                }
                let rows = self
                    .meta_tables
                    .get(&(*scope, *tid))
                    .cloned()
                    .unwrap_or_else(|| CanonicalRows::empty(*tid, *scope, false, 0));
                Ok(Value::MetaRows(rows))
            }
            Query::MetaTableBucket(scope, tid, idx_key) => {
                // Constraint (2): unread indices allocate 0 bytes unless demanded.
                if !self.demanded_indices.contains(&(*scope, *tid, idx_key.col_index))
                    && !self.materialized_tables.contains(&(*scope, *tid))
                {
                    return Ok(Value::MetaRows(CanonicalRows::empty(*tid, *scope, false, 0)));
                }
                let full = get(engine, self, &Query::MetaTable(*scope, *tid))?;
                let bucket = full
                    .meta_rows()
                    .map(|r| r.filter_col_eq(idx_key.col_index, &idx_key.key_value))
                    .unwrap_or_else(|| CanonicalRows::empty(*tid, *scope, false, 0));
                Ok(Value::MetaRows(bucket))
            }
            Query::MetaStratum(scope, sid) => {
                let digest = self
                    .meta_strata
                    .get(&(*scope, *sid))
                    .cloned()
                    .unwrap_or_default();
                Ok(Value::Text(digest))
            }
            Query::GeneratedDecls(module) => {
                if self.modules.contains_key(module.as_str()) {
                    get(engine, self, &Query::source(module))?;
                }
                Ok(Value::Text(
                    self.generated_decls.get(module).cloned().unwrap_or_default(),
                ))
            }
            Query::CoreAnalysisFacts(item, kind) => {
                if self.modules.contains_key(item.as_str()) {
                    get(engine, self, &Query::source(item))?;
                } else if self.view(item).is_ok() {
                    get(engine, self, &Query::ElaboratedBody(item.clone()))?;
                }
                if let Some(rows) = self.core_analysis_rows.get(&(item.clone(), *kind)) {
                    return Ok(Value::MetaRows(rows.clone()));
                }
                Ok(Value::Text(
                    self.core_analysis_facts
                        .get(&(item.clone(), *kind))
                        .cloned()
                        .unwrap_or_default(),
                ))
            }
        }
    }
}

impl<'a> QueryState<'a> {
    /// The declaration a unit symbol belongs to: its exact item, else the
    /// longest item symbol it is a strict extension of (hoisted closures
    /// spell out `Unit.name`).
    fn owner_of_unit(&self, symbol: &str) -> Option<String> {
        let mut best: Option<(usize, String)> = None;
        for ids in self.items.values() {
            for id in ids {
                if matches!(
                    crate::driver::incremental::kind_of_id(id),
                    crate::driver::incremental::ItemKind::Module
                        | crate::driver::incremental::ItemKind::Contract
                ) {
                    continue;
                }
                let name = crate::driver::incremental::name_of_id(id);
                if symbol == name {
                    return Some(id.clone());
                }
                if symbol.starts_with(&format!("{name}.")) {
                    if best.as_ref().map(|(s, _)| name.len() > *s).unwrap_or(true) {
                        best = Some((name.len(), id.clone()));
                    }
                }
            }
        }
        best.map(|(_, id)| id)
    }
}

// ============================================================ the analysis

/// What one round of demand over the whole graph found.
#[derive(Clone, Debug, Default)]
pub struct Analysis {
    /// Items whose contract, body, or proof closure fingerprint changed:
    /// the change's real reach, which is what has to propagate.
    pub changed: BTreeSet<String>,
    /// Items that re-executed and produced the fingerprint they had
    /// before. Their dependents were reused, so these are the early
    /// cutoffs: work the change did not have to reach.
    pub cutoff: BTreeSet<String>,
    /// Declarations whose checks consulted a bucket whose answer moved:
    /// the searches that must run again, including the ones that found
    /// nothing before.
    pub researched: BTreeSet<String>,
    pub report: Report,
}

/// Set every input the graph reads, then demand every item's contract and
/// body. A memo entry that holds is not re-executed; one whose fingerprint
/// moves lands in `changed`.
///
/// The demand is the whole project on purpose. It is a traversal over memo
/// entries, not a re-check: the cost is one fingerprint comparison per
/// dependency edge, which is the "unchanged rebuild cost does not grow
/// with program size except for graph traversal" bound the design note
/// sets.
pub fn analyze(engine: &mut Engine<Value>, state: &mut QueryState<'_>) -> Result<Analysis> {
    engine.take_report();
    for (module, view) in &state.modules {
        let dur = if state.high_durability_modules.contains(module) {
            Durability::High
        } else {
            Durability::Low
        };
        engine.set_input_with_durability(
            &format!("source:{module}"),
            Value::Text(view.source_hash.to_string()),
            dur,
        );
        if let Some(scc) = &view.iface.scc_hash {
            engine.set_input_with_durability(
                &format!("scc_hash:{module}"),
                Value::Text(scc.clone()),
                dur,
            );
        }
    }
    for (class, instances) in &state.instances {
        let mut ids: Vec<String> = instances.iter().map(|(id, _)| id.clone()).collect();
        ids.sort();
        engine.set_input(&format!("instances:{class}"), Value::Instances(ids));
    }
    let mut items: Vec<String> = Vec::new();
    for ids in state.items.values() {
        items.extend(ids.iter().cloned());
    }
    items.sort();
    items.dedup();
    for item in &items {
        get(engine, state, &Query::Signature(item.clone()))?;
    }
    for item in &items {
        // A contract fact node is a stated fact, not code: it has no body
        // query, and its owner's body already reads it.
        if crate::driver::incremental::kind_of_id(item)
            == crate::driver::incremental::ItemKind::Contract
        {
            continue;
        }
        get(engine, state, &Query::ElaboratedBody(item.clone()))?;
    }
    let demanded_meta: BTreeSet<(MetaScope, TableId)> = state
        .demanded_tables
        .iter()
        .chain(state.materialized_tables.iter())
        .copied()
        .collect();
    for (scope, tid) in demanded_meta {
        get(engine, state, &Query::MetaTable(scope, tid))?;
    }
    let bucket_keys: Vec<(MetaScope, TableId, u16)> = state.demanded_indices.iter().copied().collect();
    for (scope, tid, col_index) in bucket_keys {
        if let Some(rows) = state.meta_tables.get(&(scope, tid)) {
            if let Some(first_val) = rows.col_str_at(0, col_index) {
                get(
                    engine,
                    state,
                    &Query::MetaTableBucket(
                        scope,
                        tid,
                        MetaIndexKey {
                            col_index,
                            key_value: first_val,
                        },
                    ),
                )?;
            }
        }
    }
    let stratum_keys: Vec<(MetaScope, u32)> =
        state.meta_strata.keys().copied().collect();
    for (scope, sid) in stratum_keys {
        get(engine, state, &Query::MetaStratum(scope, sid))?;
    }
    let gen_modules: Vec<String> = state.generated_decls.keys().cloned().collect();
    for mod_name in gen_modules {
        get(engine, state, &Query::GeneratedDecls(mod_name))?;
    }
    let core_keys: Vec<(String, CoreFactKind)> = state.core_analysis_facts.keys().cloned().collect();
    for (item, kind) in core_keys {
        get(engine, state, &Query::CoreAnalysisFacts(item, kind))?;
    }
    let report = engine.take_report();
    let mut analysis = Analysis::default();
    for q in &report.changed {
        if let Some(item) = q.item() {
            analysis.changed.insert(item.to_string());
        }
        if let Query::InstanceBucket(class, head) = q {
            for (decl, rows) in &state.searches {
                if rows.iter().any(|(c, h)| c == class && h == head) {
                    analysis.researched.insert(decl.clone());
                }
            }
        }
    }
    for q in &report.cutoff {
        if let Some(item) = q.item() {
            analysis.cutoff.insert(item.to_string());
        }
    }
    analysis.report = report;
    Ok(analysis)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A subject with the shapes the engine has to get right: `a` reads the
    /// input `x` and returns a fixed text, `b` reads `a`, `c` reads a
    /// bucket, and `d` reads `x` directly.
    #[derive(Default)]
    struct Probe {
        bucket: Vec<String>,
        executed: Vec<String>,
    }

    impl Subject<Value> for Probe {
        fn evaluate(&mut self, engine: &mut Engine<Value>, key: &Query) -> Result<Value> {
            self.executed.push(format!("{key:?}"));
            match key {
                Query::Signature(name) if name == "a" => {
                    get(engine, self, &Query::Input("x".into()))?;
                    Ok(Value::Text("a".into()))
                }
                Query::Signature(name) if name == "b" => {
                    let a = get(engine, self, &Query::Signature("a".into()))?;
                    Ok(Value::Text(format!("b({})", a.text().unwrap_or(""))))
                }
                Query::Signature(name) if name == "c" => {
                    let bucket = get(engine, self, &Query::InstanceBucket("K".into(), "T".into()))?;
                    Ok(Value::Text(format!(
                        "c({})",
                        bucket.instances().unwrap_or(&[]).join(",")
                    )))
                }
                Query::Signature(name) if name == "d" => {
                    let x = get(engine, self, &Query::Input("x".into()))?;
                    Ok(Value::Text(format!("d({})", x.text().unwrap_or(""))))
                }
                Query::InstanceBucket(class, head) => {
                    get(engine, self, &Query::instances(class))?;
                    let found: Vec<String> = self
                        .bucket
                        .iter()
                        .filter(|id| head == "*" || id.ends_with(head))
                        .cloned()
                        .collect();
                    Ok(Value::Instances(found))
                }
                other => Err(Error::plain(format!("probe: no query {other:?}"))),
            }
        }
    }

    fn demand(engine: &mut Engine<Value>, probe: &mut Probe, key: &Query) -> String {
        let v = get(engine, probe, key).expect("query");
        v.text().unwrap_or_default().to_string()
    }

    fn fresh() -> Engine<Value> {
        let mut engine = Engine::new();
        engine.set_input("x", Value::Text("1".into()));
        engine.set_input("instances:K", Value::Instances(vec![]));
        engine
    }

    #[test]
    fn an_unchanged_input_reuses_everything() {
        let mut engine = fresh();
        let mut probe = Probe::default();
        assert_eq!(demand(&mut engine, &mut probe, &Query::Signature("b".into())), "b(a)");
        let first = probe.executed.len();
        engine.take_report();
        assert!(
            !engine.set_input("x", Value::Text("1".into())),
            "the same fingerprint bumps no revision"
        );
        assert_eq!(demand(&mut engine, &mut probe, &Query::Signature("b".into())), "b(a)");
        assert_eq!(probe.executed.len(), first, "nothing re-executed: {:?}", probe.executed);
        let report = engine.take_report();
        assert_eq!(report.executed, 0, "{report:?}");
        assert_eq!(report.hits, 1, "b is live at the revision: {report:?}");
    }

    #[test]
    fn a_cutoff_reuses_the_dependent() {
        let mut engine = fresh();
        let mut probe = Probe::default();
        assert_eq!(demand(&mut engine, &mut probe, &Query::Signature("b".into())), "b(a)");
        engine.take_report();
        probe.executed.clear();
        assert!(engine.set_input("x", Value::Text("2".into())));
        // `a` re-executes (its dependency moved) and returns the same text,
        // so `b` is never re-executed. That is early cutoff.
        assert_eq!(demand(&mut engine, &mut probe, &Query::Signature("b".into())), "b(a)");
        assert_eq!(probe.executed.len(), 1, "only `a`: {:?}", probe.executed);
        assert!(probe.executed[0].contains("\"a\""), "{:?}", probe.executed);
        let report = engine.take_report();
        assert_eq!(report.executed, 1, "{report:?}");
        assert_eq!(report.changed.len(), 0, "{report:?}");
        assert_eq!(report.cutoff.len(), 1, "{report:?}");
        assert_eq!(report.cutoff[0], Query::Signature("a".into()));
    }

    #[test]
    fn a_changed_fingerprint_reaches_the_dependent() {
        let mut engine = fresh();
        let mut probe = Probe::default();
        assert_eq!(demand(&mut engine, &mut probe, &Query::Signature("b".into())), "b(a)");
        assert_eq!(demand(&mut engine, &mut probe, &Query::Signature("d".into())), "d(1)");
        engine.take_report();
        probe.executed.clear();
        assert!(engine.set_input("x", Value::Text("2".into())));
        // `d` reads `x` into its value, so its fingerprint moves.
        assert_eq!(demand(&mut engine, &mut probe, &Query::Signature("d".into())), "d(2)");
        let report = engine.take_report();
        assert_eq!(report.changed, vec![Query::Signature("d".into())], "{report:?}");
        assert!(report.cutoff.is_empty(), "{report:?}");
    }

    #[test]
    fn a_negative_lookup_is_a_dependency() {
        let mut engine = fresh();
        let mut probe = Probe::default();
        // No instance: the negative answer is cached and `c` records it.
        assert_eq!(demand(&mut engine, &mut probe, &Query::Signature("c".into())), "c()");
        engine.take_report();
        probe.executed.clear();
        // Nothing changed: the miss holds and `c` is not re-executed.
        assert_eq!(demand(&mut engine, &mut probe, &Query::Signature("c".into())), "c()");
        assert!(probe.executed.is_empty(), "{:?}", probe.executed);
        // An instance appears: the miss is stale, so `c` must re-execute.
        probe.bucket = vec!["Lib.InstT".into()];
        assert!(engine.set_input(
            "instances:K",
            Value::Instances(vec!["Lib.InstT".into()])
        ));
        assert_eq!(
            demand(&mut engine, &mut probe, &Query::Signature("c".into())),
            "c(Lib.InstT)"
        );
        let report = engine.take_report();
        assert!(
            report
                .changed
                .contains(&Query::InstanceBucket("K".into(), "T".into())),
            "{report:?}"
        );
        assert!(report.changed.contains(&Query::Signature("c".into())), "{report:?}");
    }

    #[test]
    fn an_instance_elsewhere_keeps_the_miss_valid() {
        let mut engine = fresh();
        let mut probe = Probe::default();
        assert_eq!(demand(&mut engine, &mut probe, &Query::Signature("c".into())), "c()");
        engine.take_report();
        probe.executed.clear();
        probe.bucket = vec!["Lib.InstOther".into()];
        assert!(engine.set_input(
            "instances:K",
            Value::Instances(vec!["Lib.InstOther".into()])
        ));
        // The class input moved, so the bucket for head `T` re-executes,
        // but its answer did not: the miss still holds and `c`, which
        // reads the bucket, is not re-executed. That is the cutoff doing
        // its job one level in.
        assert_eq!(demand(&mut engine, &mut probe, &Query::Signature("c".into())), "c()");
        assert_eq!(
            probe.executed,
            vec![format!("{:?}", Query::InstanceBucket("K".into(), "T".into()))],
            "the bucket re-executes and `c` does not"
        );
        let report = engine.take_report();
        assert_eq!(
            report.cutoff,
            vec![Query::InstanceBucket("K".into(), "T".into())],
            "{report:?}"
        );
        assert!(report.changed.is_empty(), "{report:?}");
    }

    #[test]
    fn a_cycle_is_an_error_naming_the_chain() {
        #[derive(Default)]
        struct Loop;
        impl Subject<Value> for Loop {
            fn evaluate(&mut self, engine: &mut Engine<Value>, key: &Query) -> Result<Value> {
                let next = match key {
                    Query::Signature(n) if n == "a" => Query::Signature("b".into()),
                    _ => Query::Signature("a".into()),
                };
                get(engine, self, &next)
            }
        }
        let mut engine = Engine::new();
        let mut subject = Loop;
        let error = get(&mut engine, &mut subject, &Query::Signature("a".into()))
            .expect_err("a cycle");
        assert!(error.message.contains("query cycle"), "{}", error.message);
        assert!(
            error.message.contains("Signature(\"a\")"),
            "{}",
            error.message
        );
    }

    #[test]
    fn a_restored_entry_is_verified_not_trusted() {
        // The recorded dependency still holds: the stored value is used.
        let mut engine = fresh();
        let mut probe = Probe::default();
        engine.restore(
            Query::Signature("a".into()),
            Value::Text("from the store".into()),
            1,
            vec![(
                Query::Input("x".into()),
                Value::Text("1".into()).fingerprint(),
            )],
        );
        assert_eq!(
            demand(&mut engine, &mut probe, &Query::Signature("a".into())),
            "from the store"
        );
        assert!(probe.executed.is_empty(), "{:?}", probe.executed);
        // The recorded dependency moved: the stored value is recomputed.
        let mut engine = fresh();
        engine.set_input("x", Value::Text("2".into()));
        let mut probe = Probe::default();
        engine.restore(
            Query::Signature("a".into()),
            Value::Text("from the store".into()),
            1,
            vec![(
                Query::Input("x".into()),
                Value::Text("1".into()).fingerprint(),
            )],
        );
        assert_eq!(
            demand(&mut engine, &mut probe, &Query::Signature("a".into())),
            "a"
        );
        assert_eq!(probe.executed.len(), 1, "{:?}", probe.executed);
    }

    #[test]
    fn staleness_walks_the_reads_and_not_the_names() {
        let mut engine = fresh();
        let mut probe = Probe::default();
        demand(&mut engine, &mut probe, &Query::Signature("b".into()));
        demand(&mut engine, &mut probe, &Query::Signature("c".into()));
        // `x` moved: `a` read it and `b` read `a`. `c` read a bucket and
        // no input, so it is untouched.
        let mut seeds = BTreeSet::new();
        seeds.insert(Query::Input("x".into()));
        let stale = engine.stale_from(&seeds);
        assert!(stale.contains(&Query::Signature("a".into())), "{stale:?}");
        assert!(stale.contains(&Query::Signature("b".into())), "{stale:?}");
        assert!(!stale.contains(&Query::Signature("c".into())), "{stale:?}");
        // A bucket whose answer moved reaches only its readers.
        let mut seeds = BTreeSet::new();
        seeds.insert(Query::instances("K"));
        let stale = engine.stale_from(&seeds);
        assert!(
            stale.contains(&Query::InstanceBucket("K".into(), "T".into())),
            "{stale:?}"
        );
        assert!(stale.contains(&Query::Signature("c".into())), "{stale:?}");
        assert!(!stale.contains(&Query::Signature("b".into())), "{stale:?}");
    }

    #[test]
    fn head_symbols_normalize_to_their_last_segment() {
        assert_eq!(head_symbol("Count"), Some("Count".into()));
        assert_eq!(head_symbol("data/count.Count"), Some("Count".into()));
        assert_eq!(head_symbol("List Int"), Some("List".into()));
        assert_eq!(head_symbol("?m1"), None);
        assert_eq!(head_symbol("(Int, Int)"), None);
        assert_eq!(normalize_head("base.Count"), "Count");
    }

    #[test]
    fn durability_high_skips_dep_walks_on_low_workspace_edits() {
        struct DurProbe {
            walks: usize,
        }
        impl Subject<Value> for DurProbe {
            fn evaluate(&mut self, engine: &mut Engine<Value>, key: &Query) -> Result<Value> {
                self.walks += 1;
                match key {
                    Query::Signature(n) if n == "tier0" => {
                        let v = get(engine, self, &Query::Input("tier0_in".into()))?;
                        Ok(v)
                    }
                    Query::Signature(n) if n == "tier1" => {
                        let t0 = get(engine, self, &Query::Signature("tier0".into()))?;
                        let l = get(engine, self, &Query::Input("tier1_in".into()))?;
                        Ok(Value::Text(format!("{}:{}", t0.text().unwrap_or(""), l.text().unwrap_or(""))))
                    }
                    other => Err(Error::plain(format!("unexpected {other:?}"))),
                }
            }
        }
        let mut engine = Engine::new();
        engine.set_input_with_durability("tier0_in", Value::Text("lib_v1".into()), Durability::High);
        engine.set_input_with_durability("tier1_in", Value::Text("ws_v1".into()), Durability::Low);
        let mut probe = DurProbe { walks: 0 };
        let v1 = get(&mut engine, &mut probe, &Query::Signature("tier1".into())).unwrap();
        assert_eq!(v1.text(), Some("lib_v1:ws_v1"));
        assert_eq!(probe.walks, 2);
        engine.take_report();

        // Low-durability edit: `tier0` (High) verifies in O(1) via `last_changed_at(High)`
        // without re-evaluating or walking its dependency input!
        assert!(engine.set_input_with_durability("tier1_in", Value::Text("ws_v2".into()), Durability::Low));
        let v2 = get(&mut engine, &mut probe, &Query::Signature("tier1".into())).unwrap();
        assert_eq!(v2.text(), Some("lib_v1:ws_v2"));
        assert_eq!(probe.walks, 3, "only tier1 re-evaluated, tier0 stayed cached");
        let rep = engine.take_report();
        assert_eq!(rep.executed, 1);
        assert_eq!(rep.verified, 1);
    }

    #[test]
    fn rule_driven_demand_allocates_zero_bytes_for_unread_tables_and_indices() {
        let mut iface = Iface::new("Main", "h1");
        iface.call_summary.calls.push(("Main.f".into(), "Main.g".into(), false));
        iface.call_summary.canonicalize_and_digest();

        let t_unread = TableId(901);
        let t_read = TableId(902);
        let t_mat = TableId(903);
        let mut state = QueryState {
            modules: BTreeMap::from([(
                "Main".into(),
                ModuleView { source_hash: "h1", iface: &iface, fns: &[] },
            )]),
            deps: BTreeMap::new(),
            searches: BTreeMap::new(),
            instances: BTreeMap::new(),
            items: BTreeMap::new(),
            facts: BTreeMap::new(),
            units: BTreeMap::new(),
            inline: BTreeMap::new(),
            core_analysis_rows: BTreeMap::new(),
            meta_tables: BTreeMap::from([
                (
                    (MetaScope::Local, t_unread),
                    CanonicalRows::from_meta_rows(
                        t_unread,
                        MetaScope::Local,
                        false,
                        2,
                        vec![vec![MetaValue::Symbol("unused".into()), MetaValue::Nat(42)]],
                    ),
                ),
                (
                    (MetaScope::Local, t_read),
                    CanonicalRows::from_meta_rows(
                        t_read,
                        MetaScope::Local,
                        false,
                        2,
                        vec![vec![MetaValue::Symbol("k1".into()), MetaValue::Nat(7)]],
                    ),
                ),
                (
                    (MetaScope::Local, t_mat),
                    CanonicalRows::from_meta_rows(
                        t_mat,
                        MetaScope::Local,
                        false,
                        1,
                        vec![vec![MetaValue::Symbol("mat_row".into())]],
                    ),
                ),
            ]),
            materialized_tables: BTreeSet::from([(MetaScope::Local, t_mat)]),
            demanded_tables: BTreeSet::from([(MetaScope::Local, t_read)]),
            demanded_indices: BTreeSet::new(),
            meta_strata: BTreeMap::new(),
            generated_decls: BTreeMap::new(),
            core_analysis_facts: BTreeMap::new(),
            high_durability_modules: BTreeSet::new(),
        };

        let mut engine = Engine::new();
        let unread_val = get(&mut engine, &mut state, &Query::MetaTable(MetaScope::Local, t_unread)).unwrap();
        assert_eq!(unread_val.meta_rows().unwrap().heap_bytes(), 0);
        assert_eq!(engine.resident_meta_bytes(), 0);

        let unread_idx = get(
            &mut engine,
            &mut state,
            &Query::MetaTableBucket(
                MetaScope::Local,
                t_read,
                MetaIndexKey { col_index: 0, key_value: "k1".into() },
            ),
        )
        .unwrap();
        assert_eq!(unread_idx.meta_rows().unwrap().heap_bytes(), 0);

        let read_val = get(&mut engine, &mut state, &Query::MetaTable(MetaScope::Local, t_read)).unwrap();
        assert!(read_val.meta_rows().unwrap().heap_bytes() > 0);
        let mat_val = get(&mut engine, &mut state, &Query::MetaTable(MetaScope::Local, t_mat)).unwrap();
        assert_eq!(mat_val.meta_rows().unwrap().row_count, 1);
    }

    #[test]
    fn core_analysis_lru_and_post_emit_reclamation_preserve_fingerprints() {
        let mut engine = Engine::new();
        let mut iface = Iface::new("Main", "s1");
        iface.call_summary.calls.push(("Main.a".into(), "Main.b".into(), true));
        iface.call_summary.canonicalize_and_digest();
        let mut state = QueryState::of(
            BTreeMap::from([(
                "Main".into(),
                ModuleView { source_hash: "s1", iface: &iface, fns: &[] },
            )]),
            &Program::from_functions(Vec::new()),
            BTreeMap::new(),
            BTreeMap::new(),
        );
        state.core_analysis_facts.insert(("Main.a".into(), CoreFactKind::Escape), "no-escape".into());
        state.core_analysis_facts.insert(("Main.b".into(), CoreFactKind::Usage), "use-once".into());
        engine.set_input("source:Main", Value::Text("s1".into()));

        let k1 = Query::CoreAnalysisFacts("Main.a".into(), CoreFactKind::Escape);
        let k2 = Query::CoreAnalysisFacts("Main.b".into(), CoreFactKind::Usage);
        let k3 = Query::CoreAnalysisFacts("Main".into(), CoreFactKind::CallSummary);
        let fp1 = get(&mut engine, &mut state, &k1).unwrap().fingerprint();
        let _ = get(&mut engine, &mut state, &k2).unwrap();
        let _ = get(&mut engine, &mut state, &k3).unwrap();
        assert_eq!(engine.resident_core_analysis_count(), 3);

        // LRU cap to 1 resident entry
        let evicted = engine.evict_core_analysis_lru(1);
        assert_eq!(evicted, 2);
        assert_eq!(engine.resident_core_analysis_count(), 1);
        let (memo_val, memo_fp, _) = engine.memo(&k1).unwrap();
        assert!(memo_val.is_evicted());
        assert_eq!(memo_val.fingerprint(), fp1);
        assert_eq!(memo_fp, fp1);

        // Post-emit reclamation drops remaining entries while preserving fingerprints
        let reclaimed = engine.reclaim_core_analysis_after_emit();
        assert_eq!(reclaimed, 1);
        assert_eq!(engine.resident_core_analysis_count(), 0);
    }

    #[test]
    fn canonical_rows_provenance_free_and_explain_derivation_on_demand() {
        use crate::meta_eval::{MetaEngine, MetaLimits};
        use crate::meta_tables::TableRegistry;
        let reg = TableRegistry::with_builtins();
        let mut meta_engine = MetaEngine::new(&reg, MetaLimits::default());
        let tid = *reg.by_name.get("meta/calls").expect("builtin table");
        let row = [
            MetaValue::Symbol("Main/a".into()),
            MetaValue::Symbol("Main/b".into()),
            MetaValue::Bool(false),
            MetaValue::Bool(false),
            MetaValue::Span(1, 1),
        ];
        meta_engine.provenance.register_rule(1, "check_rule".into(), 0);
        let rid = meta_engine.insert_fact(tid, &row);
        meta_engine.provenance.record_row(tid, rid, 1, 0, &[]);
        let rows = meta_engine.snapshot_canonical(tid, MetaScope::Local);
        assert_eq!(rows.row_count, 1);
        // `CanonicalRows` contains zero provenance fields; separate on-demand trace still works.
        let trace = explain_derivation(&meta_engine, tid, &row);
        assert!(trace.is_some());
        assert_eq!(trace.unwrap().rule, "check_rule");
    }

    #[test]
    fn scc_hash_and_call_summary_red_green_early_cutoff() {
        #[derive(Default)]
        struct SccProbe {
            scc_hash: String,
            call_summary_digest: String,
            evals: Vec<String>,
        }
        impl Subject<Value> for SccProbe {
            fn evaluate(&mut self, engine: &mut Engine<Value>, key: &Query) -> Result<Value> {
                match key {
                    Query::Signature(m) if m == "iface:A" => {
                        self.evals.push("iface:A".into());
                        let _ = get(engine, self, &Query::Input("src_a".into()))?;
                        Ok(Value::Text(format!("{}:{}", self.scc_hash, self.call_summary_digest)))
                    }
                    Query::Signature(m) if m == "iface:B" => {
                        self.evals.push("iface:B".into());
                        let _ = get(engine, self, &Query::Input("src_b".into()))?;
                        Ok(Value::Text(format!("{}:{}", self.scc_hash, self.call_summary_digest)))
                    }
                    Query::ElaboratedBody(m) if m == "check:C" => {
                        self.evals.push("check:C".into());
                        let ia = get(engine, self, &Query::Signature("iface:A".into()))?
                            .text()
                            .unwrap_or("")
                            .to_string();
                        let ib = get(engine, self, &Query::Signature("iface:B".into()))?
                            .text()
                            .unwrap_or("")
                            .to_string();
                        Ok(Value::Text(format!("{ia}+{ib}")))
                    }
                    other => Ok(Value::Text(format!("unexpected:{other:?}"))),
                }
            }
        }

        let mut engine: Engine<Value> = Engine::new();
        engine.set_input("src_a", Value::Text("a_v1".into()));
        engine.set_input("src_b", Value::Text("b_v1".into()));
        let mut probe = SccProbe {
            scc_hash: "scc_v1".into(),
            call_summary_digest: "cs_v1".into(),
            evals: Vec::new(),
        };
        let c1 = get(&mut engine, &mut probe, &Query::ElaboratedBody("check:C".into())).unwrap();
        assert_eq!(c1.text(), Some("scc_v1:cs_v1+scc_v1:cs_v1"));
        assert_eq!(probe.evals.len(), 3);
        engine.take_report();
        probe.evals.clear();

        // Body-only edit inside SCC `A <-> B` changes `src_a` while `scc_hash` + `call_summary_digest` hold:
        // `Signature("iface:A")` re-evaluates and reproduces its fingerprint; early cutoff skips `ElaboratedBody("check:C")`!
        assert!(engine.set_input("src_a", Value::Text("a_v2_body_only".into())));
        let c2 = get(&mut engine, &mut probe, &Query::ElaboratedBody("check:C".into())).unwrap();
        assert_eq!(c2, c1);
        assert!(
            !probe.evals.contains(&"check:C".to_string()),
            "downstream consumer C must be cut off when scc_hash & call_summary hold: {:?}",
            probe.evals
        );
        let rep2 = engine.take_report();
        assert!(rep2.cutoff.contains(&Query::Signature("iface:A".into())), "{rep2:?}");
        probe.evals.clear();

        // Changing `call_summary_digest` invalidates `Signature("iface:B")` and propagates to `ElaboratedBody("check:C")`.
        probe.call_summary_digest = "cs_v2".into();
        assert!(engine.set_input("src_b", Value::Text("b_v2_summary_moved".into())));
        let c3 = get(&mut engine, &mut probe, &Query::ElaboratedBody("check:C".into())).unwrap();
        assert_eq!(c3.text(), Some("scc_v1:cs_v1+scc_v1:cs_v2"));
        assert!(probe.evals.contains(&"check:C".to_string()));
    }

    #[test]
    fn scc_hash_stable_key_invalidates_without_force_and_no_key_leak() {
        let mut iface_a = Iface::new("A", "sa1");
        iface_a.scc_hash = Some("scc_v1".into());
        iface_a.imports.push(crate::interface::IfaceRef {
            module: "B".into(),
            in_scc: true,
            iface_hash: "scc_v1".into(),
        });
        let mut iface_b = Iface::new("B", "sb1");
        iface_b.scc_hash = Some("scc_v1".into());
        iface_b.imports.push(crate::interface::IfaceRef {
            module: "A".into(),
            in_scc: true,
            iface_hash: "scc_v1".into(),
        });

        let mut engine: Engine<Value> = Engine::new();
        {
            let mut state = QueryState::of(
                BTreeMap::from([
                    ("A".into(), ModuleView { source_hash: "sa1", iface: &iface_a, fns: &[] }),
                    ("B".into(), ModuleView { source_hash: "sb1", iface: &iface_b, fns: &[] }),
                ]),
                &Program::from_functions(Vec::new()),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            state.items.insert("A".into(), vec!["m:A.".into()]);
            state.items.insert("B".into(), vec!["m:B.".into()]);
            let a1 = analyze(&mut engine, &mut state).unwrap();
            assert_eq!(a1.report.executed, 6, "{a1:?}");
            assert!(engine.memo(&Query::Input("scc_hash:A".into())).is_some());
            assert!(engine.memo(&Query::Input("scc_hash:scc_v1".into())).is_none());
        }

        // Now bump `scc_hash` from `scc_v1` -> `scc_v2` WITHOUT calling `engine.force(...)`:
        // stable key `scc_hash:A` must update in place and invalidate `m:A.` (with no stale key leak).
        iface_a.scc_hash = Some("scc_v2".into());
        iface_b.scc_hash = Some("scc_v2".into());
        {
            let mut state2 = QueryState::of(
                BTreeMap::from([
                    ("A".into(), ModuleView { source_hash: "sa1", iface: &iface_a, fns: &[] }),
                    ("B".into(), ModuleView { source_hash: "sb1", iface: &iface_b, fns: &[] }),
                ]),
                &Program::from_functions(Vec::new()),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            state2.items.insert("A".into(), vec!["m:A.".into()]);
            state2.items.insert("B".into(), vec!["m:B.".into()]);
            let a2 = analyze(&mut engine, &mut state2).unwrap();
            assert!(
                a2.report.executed >= 2 && (a2.cutoff.contains("m:A.") || a2.changed.contains("m:A.")),
                "changing scc_hash must invalidate and re-evaluate m:A. without force: {a2:?}"
            );
            assert_eq!(
                engine.memo(&Query::Input("scc_hash:A".into())).map(|(v, _, _)| v.clone()),
                Some(Value::Text("scc_v2".into()))
            );
            assert!(engine.memo(&Query::Input("scc_hash:scc_v1".into())).is_none());
            assert!(engine.memo(&Query::Input("scc_hash:scc_v2".into())).is_none());
        }

        // Re-running with unchanged `scc_v2` hits memo with 0 re-executions.
        {
            let mut state3 = QueryState::of(
                BTreeMap::from([
                    ("A".into(), ModuleView { source_hash: "sa1", iface: &iface_a, fns: &[] }),
                    ("B".into(), ModuleView { source_hash: "sb1", iface: &iface_b, fns: &[] }),
                ]),
                &Program::from_functions(Vec::new()),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            state3.items.insert("A".into(), vec!["m:A.".into()]);
            state3.items.insert("B".into(), vec!["m:B.".into()]);
            let a3 = analyze(&mut engine, &mut state3).unwrap();
            assert_eq!(a3.report.executed, 0, "unchanged scc_v2 must reuse memo: {a3:?}");
        }
    }
}
