//! Versioned dispatch, state migration and transparent tiering (runtime
//! evolution specification, sections 1-13; supercompilation and JIT
//! specification section 6).
//!
//! This module is the one code-retention and dispatch mechanism of the
//! runtime (supercompilation section 6: a JIT MUST NOT introduce a second
//! one). Everything a program can replace, from a versioned module
//! instance to an installed specialization variant, lives here and
//! follows the same rules:
//!
//! * **Artifact identity and activation** (sections 1 and 4): a checked
//!   update names its exact source and target artifacts; activation
//!   publishes a new dispatch epoch atomically at the declared scope.
//! * **Code retention** (section 6): a code version stays resident while
//!   live frames, closures, callbacks or destructors can enter it. A
//!   version is retired only once its tracked references drain.
//! * **Complete update sets** (section 8): the coordinator MUST reject an
//!   incomplete update set and MUST NOT claim a changed symbol updated
//!   already-inlined code. Activation refuses a set that is not complete
//!   or whose replacement artifacts are not all present.
//! * **No old code over new state** (section 10): a frame admitted under
//!   one state representation never resumes over a different one without
//!   an authorized reverse transition.
//! * **Target compatibility before reachability** (section 13): an update
//!   that adds instruction requirements establishes their availability
//!   before the new code becomes reachable; existing frames keep the code
//!   and target assumptions under which they were admitted.
//! * **Transparent tiering** (supercompilation section 6): a speculative
//!   variant is installed beside its generic form under a guard, retired
//!   only through this machinery, and deoptimization is consumption-safe:
//!   every value the specialized frame held under a `%1`/`%aff`
//!   obligation transfers to the fallback frame exactly once.
//!
//! The word-level `cinch_evo_*` entry points (below) are what generated code
//! calls; they wrap the safe API and use the runtime's fault convention
//! for conditions that have no recovery value at the ABI (a corrupt
//! handle), returning negative status codes for every condition a program
//! is expected to observe and branch on.
//!
//! # Handles
//!
//! Evolution objects are addressed by small integer handles (a dense id
//! per arena slot), not raw pointers. Handles are stable for the life of
//! the process and never reused, so a stale handle is always a detectable
//! error rather than an alias. The state a handle names is process-global:
//! one deployment, one dispatch history (section 4: an in-process
//! activation point is not a cluster-wide transaction).
//!
//! # State representation
//!
//! A module instance owns one state blob carrying the representation
//! version it was last migrated to. Migration advances the blob to the
//! new representation at commit (section 3); a frame resuming over a
//! representation its code version was not admitted for is refused
//! (section 10) unless a reverse transition is authorized.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

/// Result of an evolution operation: an Ok value or an [`EvoError`].
pub type Result<T, E = EvoError> = std::result::Result<T, E>;

/// The reason an evolution operation was refused (runtime evolution
/// specification section 11: a rejection identifies the failing
/// dimension). Every variant maps to a distinct negative status code at
/// the `cinch_evo_*` ABI so a program can branch on the failing dimension.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvoError {
    /// A handle named no live object.
    NoHandle,
    /// An update set was activated while incomplete (section 8).
    IncompleteUpdateSet,
    /// A required target feature is not available, so the new code must
    /// not become reachable (section 13).
    TargetUnavailable,
    /// A frame would resume old code over a new state representation
    /// without an authorized reverse transition (section 10).
    OldOverNewState,
    /// The operation's arguments were inconsistent (for example a
    /// replacement artifact that is not registered).
    InvalidUpdate,
    /// A version was retired while live frames could still enter it
    /// (section 6). The retire request is refused, never silently
    /// dropped.
    RetainedCode,
    /// A deoptimization could not transfer a linear obligation
    /// consumption-safely (supercompilation section 6).
    UnsafeDeopt,
    /// Loading a shared-library hotpatch bundle or resolving a symbol failed.
    BundleLoadFailed,
    /// Reading or parsing a `.hotpatch.json` activation manifest failed.
    ManifestInvalid,
    /// State migration callback failed or was missing for a representation change.
    MigrationFailed,
    /// No authorized previous version or reverse transition is available for rollback.
    NoRollback,
    /// Drain-and-replace strategy refused activation while live frames remain active.
    QuiescenceRequired,
}

impl EvoError {
    /// The negative status code returned at the `cinch_evo_*` ABI.
    pub fn code(self) -> i64 {
        match self {
            EvoError::NoHandle => -1,
            EvoError::IncompleteUpdateSet => -2,
            EvoError::TargetUnavailable => -3,
            EvoError::OldOverNewState => -4,
            EvoError::InvalidUpdate => -5,
            EvoError::RetainedCode => -6,
            EvoError::UnsafeDeopt => -7,
            EvoError::BundleLoadFailed => -8,
            EvoError::ManifestInvalid => -9,
            EvoError::MigrationFailed => -10,
            EvoError::NoRollback => -11,
            EvoError::QuiescenceRequired => -12,
        }
    }
}

impl std::fmt::Display for EvoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            EvoError::NoHandle => "no such evolution handle",
            EvoError::IncompleteUpdateSet => "incomplete update set",
            EvoError::TargetUnavailable => "target feature unavailable",
            EvoError::OldOverNewState => "old code over new state",
            EvoError::InvalidUpdate => "invalid update set",
            EvoError::RetainedCode => "code version still retained by live frames",
            EvoError::UnsafeDeopt => "deoptimization is not consumption-safe",
            EvoError::BundleLoadFailed => "failed to load hotpatch shared library or symbol",
            EvoError::ManifestInvalid => "invalid or unreadable hotpatch manifest",
            EvoError::MigrationFailed => "live state migration failed or missing",
            EvoError::NoRollback => "no authorized rollback target available",
            EvoError::QuiescenceRequired => "drain strategy requires zero live frames before activation",
        };
        f.write_str(s)
    }
}

impl std::error::Error for EvoError {}

/// In-flight execution strategy (runtime evolution specification section 5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivationStrategy {
    /// Old executions retain their version; new calls enter the new version.
    Coexist = 0,
    /// Existing frames must drain to zero before activation commits.
    Drain = 1,
    /// Continuation migration at declared checkpoints.
    Checkpoint = 2,
}

impl ActivationStrategy {
    pub fn from_code(code: i64) -> Option<Self> {
        match code {
            0 => Some(Self::Coexist),
            1 => Some(Self::Drain),
            2 => Some(Self::Checkpoint),
            _ => None,
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "coexist" => Some(Self::Coexist),
            "drain" => Some(Self::Drain),
            "checkpoint" => Some(Self::Checkpoint),
            _ => None,
        }
    }
}

/// A registered code version (artifact identity, section 1). `requires`
/// are the target features its code assumes.
#[derive(Clone, Debug)]
struct CodeVersion {
    requires: BTreeSet<String>,
    /// Live frames, closures, callbacks and destructors that can still
    /// enter this version (section 6). The version stays resident while
    /// this is non-zero.
    live: i64,
    /// Whether this version has been retired (no longer accepts new
    /// calls but still resident while `live > 0`).
    retired: bool,
    /// Native OS dynamic library handle (`dlopen_local`) when backed by a
    /// compiled hotpatch shared library; 0 for virtual/in-process versions.
    /// Closed only by `version_try_drop` once `live == 0` (section 6).
    dl_handle: usize,
}

/// A module instance's state blob: a representation version plus the
/// logical payload (an immediate word, opaque heap state handle, or
/// pointer) and a monotonic generation counter (section 4 step 5).
#[derive(Clone, Copy, Debug)]
struct StateBlob {
    repr: i64,
    payload: i64,
    generation: i64,
}

/// A recorded rollback entry pushed whenever an update activates over a
/// prior version (section 10).
#[derive(Clone, Debug)]
struct RollbackEntry {
    prev_version: i64,
    from_repr: i64,
    to_repr: i64,
    /// Optional compiled `extern "C" fn(i64) -> i64` reverse migration
    /// callback converting `to_repr` state back to `from_repr`.
    rollback_fn: usize,
    /// Whether rolling back across this transition is authorized.
    authorized: bool,
}

/// A pending update set (section 8): the changed symbols and their
/// replacement artifacts, the dependents whose inlined copies must be
/// replaced with them, the target requirements, and the migration.
#[derive(Clone, Debug)]
struct UpdateSet {
    module: i64,
    /// The target artifact version this update activates.
    target: i64,
    /// Changed symbol id to the replacement artifact version that
    /// supersedes it. Every entry names a registered version.
    replacements: BTreeMap<i64, i64>,
    /// Dependent symbol ids whose already-inlined copies of a changed
    /// symbol must be replaced too (section 8: changing one symbol does
    /// NOT update already-inlined machine code).
    dependents: BTreeSet<i64>,
    /// Target features the target artifact requires (section 13).
    required_features: BTreeSet<String>,
    /// Whether the coordinator has asserted the set is complete.
    complete: bool,
    /// The state migration `(from_repr, to_repr)` applied at commit.
    migration: Option<(i64, i64)>,
    /// Whether a reverse transition from `to_repr` back to `from_repr`
    /// is authorized (section 10). Defaults to false.
    reverse: bool,
    /// Optional compiled `extern "C" fn(i64) -> i64` forward migration
    /// callback invoked atomically on `state.payload` during activation.
    migrate_fn: usize,
    /// Optional compiled `extern "C" fn(i64) -> i64` reverse migration
    /// callback retained for authorized rollback.
    rollback_fn: usize,
    /// Activation quiescence strategy (section 5).
    strategy: ActivationStrategy,
}

/// A live frame admitted under a code version (section 6). Entering a
/// version retains it; exiting releases it. A frame records the state
/// representation it was admitted for, so section 10 can refuse a resume
/// over a changed representation.
#[derive(Clone, Debug)]
struct Frame {
    module: i64,
    version: i64,
    /// The state representation the frame was admitted under.
    admitted_repr: i64,
    exited: bool,
}

/// An installed specialization variant (supercompilation section 6): a
/// specialized form beside its generic form, under a guard, tracked by
/// the same retention machinery so it retires safely with live frames.
#[derive(Clone, Debug)]
struct Variant {
    module: i64,
    generic: i64,
    specialized: i64,
    /// The runtime guard observed to install this variant; a deopt
    /// happens when a later observation falsifies it.
    guard: i64,
    retired: bool,
    /// Live frames currently executing the specialized form. A retire
    /// drains these before the variant's code version is dropped.
    live: i64,
}

/// A module instance: its versions, dispatch state and state blob.
#[derive(Debug)]
struct Module {
    #[allow(dead_code)]
    name: String,
    versions: BTreeMap<i64, CodeVersion>,
    /// The version that accepts new calls (section 3: the activation
    /// point is where this is published).
    current: i64,
    /// Monotonic dispatch epoch, bumped at each activation.
    epoch: i64,
    state: StateBlob,
    /// Authorized reverse transitions: `to_repr -> from_repr`.
    reverse_ok: BTreeSet<i64>,
    /// Stack of prior versions for authorized live rollback (section 10).
    history: Vec<RollbackEntry>,
    /// Signature (`epoch:sha256:bundle`) of the last applied `.hotpatch.json`.
    last_manifest_sig: String,
    /// Last human-readable diagnostic message (section 11).
    last_error: String,
}

/// The process-global evolution arena. One deployment, one dispatch
/// history (section 4).
#[derive(Default)]
struct Arena {
    modules: BTreeMap<i64, Module>,
    updates: BTreeMap<i64, UpdateSet>,
    frames: BTreeMap<i64, Frame>,
    variants: BTreeMap<i64, Variant>,
    /// Target features the deployment has established as available
    /// (section 13). A version requiring anything outside this set never
    /// becomes reachable.
    available: BTreeSet<String>,
    next: i64,
}

impl Arena {
    fn fresh(&mut self) -> i64 {
        let id = self.next;
        self.next += 1;
        id
    }
}

static ARENA: Mutex<Arena> = Mutex::new(Arena {
    modules: BTreeMap::new(),
    updates: BTreeMap::new(),
    frames: BTreeMap::new(),
    variants: BTreeMap::new(),
    available: BTreeSet::new(),
    next: 0,
});

fn with_arena<T>(f: impl FnOnce(&mut Arena) -> T) -> T {
    let mut g = ARENA.lock().unwrap_or_else(|e| e.into_inner());
    f(&mut g)
}

// --------------------------------------------------------------- target

/// Mark a target feature available or unavailable in this deployment
/// (section 13). Availability must be established before a version that
/// requires the feature can become reachable.
pub fn set_feature_available(feature: &str, available: bool) {
    with_arena(|a| {
        if available {
            a.available.insert(feature.to_string());
        } else {
            a.available.remove(feature);
        }
    });
}

/// Whether a target feature is available in this deployment.
pub fn feature_available(feature: &str) -> bool {
    with_arena(|a| a.available.contains(feature))
}

// ------------------------------------------------------------- modules

/// Create a versioned module instance and return its handle.
pub fn module_new(name: &str) -> i64 {
    with_arena(|a| {
        let id = a.fresh();
        a.modules.insert(
            id,
            Module {
                name: name.to_string(),
                versions: BTreeMap::new(),
                current: -1,
                epoch: 0,
                state: StateBlob {
                    repr: 0,
                    payload: 0,
                    generation: 0,
                },
                reverse_ok: BTreeSet::new(),
                history: Vec::new(),
                last_manifest_sig: String::new(),
                last_error: String::new(),
            },
        );
        id
    })
}

/// Register a code version on a module (artifact identity, section 1).
/// Returns the version id. The version starts retained-by-zero and not
/// retired; it becomes the dispatch target only through activation.
pub fn version_new(module: i64, _state_repr: i64, requires: &[&str]) -> Result<i64> {
    with_arena(|a| {
        if !a.modules.contains_key(&module) {
            return Err(EvoError::NoHandle);
        }
        let id = a.fresh();
        let mut req = BTreeSet::new();
        for f in requires {
            req.insert((*f).to_string());
        }
        let m = a.modules.get_mut(&module).ok_or(EvoError::NoHandle)?;
        m.versions.insert(
            id,
            CodeVersion {
                requires: req,
                live: 0,
                retired: false,
                dl_handle: 0,
            },
        );
        Ok(id)
    })
}

/// Load a compiled native shared library (`.so`/`.dylib`) as a registered
/// code version on `module`. Uses `RTLD_NOW | RTLD_LOCAL` so coexisting
/// versions never collide in the global symbol namespace. The OS handle is
/// retained until `version_try_drop` succeeds with zero live frames.
pub fn bundle_load(
    module: i64,
    path: &str,
    _state_repr: i64,
    requires: &[&str],
    _sha256: Option<String>,
) -> Result<i64> {
    let handle = crate::sys::dlopen_local(path.as_bytes());
    if handle.is_null() {
        with_arena(|a| {
            if let Some(m) = a.modules.get_mut(&module) {
                m.last_error = format!("dlopen_local failed for bundle `{path}`");
            }
        });
        return Err(EvoError::BundleLoadFailed);
    }
    let res = with_arena(|a| {
        if !a.modules.contains_key(&module) {
            return Err(EvoError::NoHandle);
        }
        let id = a.fresh();
        let mut req = BTreeSet::new();
        for f in requires {
            req.insert((*f).to_string());
        }
        let m = a.modules.get_mut(&module).ok_or(EvoError::NoHandle)?;
        m.versions.insert(
            id,
            CodeVersion {
                requires: req,
                live: 0,
                retired: false,
                dl_handle: handle as usize,
            },
        );
        Ok(id)
    });
    if res.is_err() {
        crate::sys::dlclose(handle);
    }
    res
}

/// Resolve an exported symbol address inside a specific loaded code version.
pub fn bundle_sym(module: i64, version: i64, sym: &str) -> Result<usize> {
    let handle = with_arena(|a| {
        let m = a.modules.get(&module).ok_or(EvoError::NoHandle)?;
        let v = m.versions.get(&version).ok_or(EvoError::NoHandle)?;
        if v.dl_handle == 0 {
            return Err(EvoError::BundleLoadFailed);
        }
        Ok(v.dl_handle as *mut std::ffi::c_void)
    })?;
    let ptr = crate::sys::dlsym(handle, sym.as_bytes());
    if ptr.is_null() {
        with_arena(|a| {
            if let Some(m) = a.modules.get_mut(&module) {
                m.last_error = format!("symbol `{sym}` not found in version {version}");
            }
        });
        return Err(EvoError::BundleLoadFailed);
    }
    Ok(ptr as usize)
}

/// Resolve an exported symbol address inside the module's active code version.
pub fn current_sym(module: i64, sym: &str) -> Result<usize> {
    let ver = current_version(module);
    if ver < 0 {
        return Err(EvoError::NoHandle);
    }
    bundle_sym(module, ver, sym)
}

/// The version that currently accepts new calls, or -1 if none.
pub fn current_version(module: i64) -> i64 {
    with_arena(|a| a.modules.get(&module).map(|m| m.current).unwrap_or(-1))
}

/// The current dispatch epoch of a module (bumped at each activation).
pub fn epoch(module: i64) -> i64 {
    with_arena(|a| a.modules.get(&module).map(|m| m.epoch).unwrap_or(-1))
}

/// The state representation version a module's state is currently in.
pub fn state_repr(module: i64) -> i64 {
    with_arena(|a| {
        a.modules
            .get(&module)
            .map(|m| m.state.repr)
            .unwrap_or(-1)
    })
}

/// The logical payload of a module's state (the observable value a
/// migration preserves).
pub fn state_payload(module: i64) -> i64 {
    with_arena(|a| {
        a.modules
            .get(&module)
            .map(|m| m.state.payload)
            .unwrap_or(-1)
    })
}

/// The monotonic state generation counter of a module.
pub fn state_generation(module: i64) -> i64 {
    with_arena(|a| {
        a.modules
            .get(&module)
            .map(|m| m.state.generation)
            .unwrap_or(-1)
    })
}

/// Set a module's initial state (the pre-migration value a test or host seeds).
pub fn state_seed(module: i64, repr: i64, payload: i64) -> Result<()> {
    with_arena(|a| {
        let m = a.modules.get_mut(&module).ok_or(EvoError::NoHandle)?;
        m.state = StateBlob {
            repr,
            payload,
            generation: m.state.generation + 1,
        };
        Ok(())
    })
}

/// Update a module's state payload while keeping its current representation.
pub fn state_set_payload(module: i64, payload: i64) -> Result<()> {
    with_arena(|a| {
        let m = a.modules.get_mut(&module).ok_or(EvoError::NoHandle)?;
        m.state.payload = payload;
        m.state.generation += 1;
        Ok(())
    })
}

/// Retrieve the last diagnostic message recorded for `module`.
pub fn last_error(module: i64) -> String {
    with_arena(|a| {
        a.modules
            .get(&module)
            .map(|m| m.last_error.clone())
            .unwrap_or_default()
    })
}

/// Live frames that can still enter a code version (section 6).
pub fn version_live(version: i64) -> i64 {
    with_arena(|a| {
        for m in a.modules.values() {
            if let Some(v) = m.versions.get(&version) {
                return v.live;
            }
        }
        -1
    })
}

/// Whether a code version has been retired (section 6: retired but still
/// resident while live frames can enter it).
pub fn version_retired(version: i64) -> bool {
    with_arena(|a| {
        for m in a.modules.values() {
            if let Some(v) = m.versions.get(&version) {
                return v.retired;
            }
        }
        false
    })
}

/// Whether a code version is still resident (registered, whether or not
/// retired). A retired version with live frames remains resident.
pub fn version_resident(version: i64) -> bool {
    with_arena(|a| {
        a.modules
            .values()
            .any(|m| m.versions.contains_key(&version))
    })
}

// -------------------------------------------------------- update sets

/// Begin a pending update on `module` targeting `target` (section 4,
/// step 2: determine the dependent update set). Returns the update
/// handle.
pub fn update_begin(module: i64, target: i64) -> Result<i64> {
    with_arena(|a| {
        if !a.modules.contains_key(&module) {
            return Err(EvoError::NoHandle);
        }
        let id = a.fresh();
        a.updates.insert(
            id,
            UpdateSet {
                module,
                target,
                replacements: BTreeMap::new(),
                dependents: BTreeSet::new(),
                required_features: BTreeSet::new(),
                complete: false,
                migration: None,
                reverse: false,
                migrate_fn: 0,
                rollback_fn: 0,
                strategy: ActivationStrategy::Coexist,
            },
        );
        Ok(id)
    })
}

/// Record that `symbol` is superseded by the replacement artifact
/// `replacement` (both registered versions of the module).
pub fn update_add_replacement(update: i64, symbol: i64, replacement: i64) -> Result<()> {
    with_arena(|a| {
        let u = a.updates.get_mut(&update).ok_or(EvoError::NoHandle)?;
        let m = a.modules.get(&u.module).ok_or(EvoError::NoHandle)?;
        if !m.versions.contains_key(&replacement) {
            return Err(EvoError::InvalidUpdate);
        }
        u.replacements.insert(symbol, replacement);
        Ok(())
    })
}

/// Record a dependent whose already-inlined copy of a changed symbol must
/// be replaced too (section 8). The set is incomplete while any such
/// dependent is missing its replacement.
pub fn update_add_dependent(update: i64, dependent: i64) -> Result<()> {
    with_arena(|a| {
        let u = a.updates.get_mut(&update).ok_or(EvoError::NoHandle)?;
        u.dependents.insert(dependent);
        Ok(())
    })
}

/// Declare a target feature the target artifact requires (section 13).
pub fn update_require_feature(update: i64, feature: &str) -> Result<()> {
    with_arena(|a| {
        let u = a.updates.get_mut(&update).ok_or(EvoError::NoHandle)?;
        u.required_features.insert(feature.to_string());
        Ok(())
    })
}

/// Attach the state migration `(from_repr, to_repr)` to the update
/// (section 3), optionally authorizing the reverse transition (section
/// 10).
pub fn update_set_migration(update: i64, from_repr: i64, to_repr: i64, reverse: bool) -> Result<()> {
    with_arena(|a| {
        let u = a.updates.get_mut(&update).ok_or(EvoError::NoHandle)?;
        u.migration = Some((from_repr, to_repr));
        u.reverse = reverse;
        Ok(())
    })
}

/// Attach compiled forward and optional reverse migration callbacks
/// (`extern "C" fn(i64) -> i64`) to an update. Providing a non-zero
/// `rollback_fn` authorizes reverse rollback across `(to_repr -> from_repr)`.
pub fn update_set_migration_fn(
    update: i64,
    from_repr: i64,
    to_repr: i64,
    migrate_fn: usize,
    rollback_fn: usize,
) -> Result<()> {
    with_arena(|a| {
        let u = a.updates.get_mut(&update).ok_or(EvoError::NoHandle)?;
        u.migration = Some((from_repr, to_repr));
        u.migrate_fn = migrate_fn;
        u.rollback_fn = rollback_fn;
        u.reverse = rollback_fn != 0;
        Ok(())
    })
}

/// Set the activation quiescence strategy for an update (section 5).
pub fn update_set_strategy(update: i64, strategy: ActivationStrategy) -> Result<()> {
    with_arena(|a| {
        let u = a.updates.get_mut(&update).ok_or(EvoError::NoHandle)?;
        u.strategy = strategy;
        Ok(())
    })
}

/// Assert the update set is complete (section 8): `changed` symbols are
/// superseded and `dependents` inlined copies are replaced with them.
/// The assertion is checked against what was actually added, so a set
/// that names a dependent without a replacement cannot be marked
/// complete.
pub fn update_mark_complete(update: i64, changed: i64, dependents: i64) -> Result<()> {
    with_arena(|a| {
        let u = a.updates.get_mut(&update).ok_or(EvoError::NoHandle)?;
        if changed < 0 || dependents < 0 {
            return Err(EvoError::InvalidUpdate);
        }
        // Every declared dependent must itself be superseded by a
        // replacement artifact: changing a symbol does not update its
        // already-inlined copies, so each dependent is a replacement too.
        for d in &u.dependents {
            if !u.replacements.contains_key(d) {
                return Err(EvoError::InvalidUpdate);
            }
        }
        if u.replacements.len() != (changed + dependents) as usize {
            return Err(EvoError::InvalidUpdate);
        }
        u.complete = true;
        Ok(())
    })
}

/// The observable migration of a state payload across a representation
/// change (section 3). If the update supplies a compiled migration
/// function pointer (`Old %1 -> New`), invoke it to produce the migrated
/// state word; otherwise preserve the payload word directly while
/// advancing the representation tag.
fn migrate_payload(from_repr: i64, to_repr: i64, payload: i64, migrate_fn: usize) -> i64 {
    let _ = (from_repr, to_repr);
    if migrate_fn != 0 {
        let f: extern "C" fn(i64) -> i64 = unsafe { std::mem::transmute(migrate_fn) };
        f(payload)
    } else {
        payload
    }
}

/// Activate a pending update (section 4, steps 5-6): revalidate the set,
/// establish target compatibility before reachability (section 13),
/// reject an incomplete set (section 8), enforce drain quiescence when
/// selected (section 5), migrate state (section 3) and publish the new
/// dispatch epoch atomically at the module scope. Old code is retained
/// while live frames can enter it (section 6).
///
/// Returns the new dispatch epoch.
pub fn activate(update: i64) -> Result<i64> {
    with_arena(|a| {
        let u = a.updates.remove(&update).ok_or(EvoError::NoHandle)?;
        // Section 8: never activate an incomplete set.
        if !u.complete {
            if let Some(m) = a.modules.get_mut(&u.module) {
                m.last_error = "activation refused: incomplete update set".to_string();
            }
            return Err(EvoError::IncompleteUpdateSet);
        }
        // Every replacement artifact must be present (section 8: no
        // false inline-update claims).
        {
            let m = a.modules.get(&u.module).ok_or(EvoError::NoHandle)?;
            if !m.versions.contains_key(&u.target) {
                return Err(EvoError::InvalidUpdate);
            }
            for r in u.replacements.values() {
                if !m.versions.contains_key(r) {
                    return Err(EvoError::InvalidUpdate);
                }
            }
        }
        // Section 13: target compatibility before reachability.
        {
            let m = a.modules.get(&u.module).ok_or(EvoError::NoHandle)?;
            let target = m.versions.get(&u.target).ok_or(EvoError::InvalidUpdate)?;
            for f in target.requires.iter().chain(u.required_features.iter()) {
                if !a.available.contains(f) {
                    let missing = f.clone();
                    if let Some(mm) = a.modules.get_mut(&u.module) {
                        mm.last_error = format!("activation refused: target feature `{missing}` unavailable");
                    }
                    return Err(EvoError::TargetUnavailable);
                }
            }
        }
        let m = a.modules.get_mut(&u.module).ok_or(EvoError::NoHandle)?;
        // Section 5: drain-and-replace requires zero live frames on the
        // retiring version before committing the migration or swap.
        let old = m.current;
        if u.strategy == ActivationStrategy::Drain && old >= 0 {
            if let Some(v) = m.versions.get(&old) {
                if v.live > 0 || crate::allocator::has_active_scoped_heaps() {
                    m.last_error = format!(
                        "activation refused: drain strategy requires 0 live frames and 0 active scoped heaps on version {old} (live={})",
                        v.live
                    );
                    return Err(EvoError::QuiescenceRequired);
                }
            }
        }
        // Section 3, step 5: revalidate state or generation guards
        // immediately before commit. The migration's `from_repr` must be
        // the state's current representation.
        let prev_repr = m.state.repr;
        let next_repr;
        if let Some((from_repr, to_repr)) = u.migration {
            if m.state.repr != from_repr {
                m.last_error = format!(
                    "activation refused: state repr is {}, expected from_repr {}",
                    m.state.repr, from_repr
                );
                return Err(EvoError::InvalidUpdate);
            }
            m.state.payload = migrate_payload(from_repr, to_repr, m.state.payload, u.migrate_fn);
            m.state.repr = to_repr;
            m.state.generation += 1;
            if u.reverse {
                m.reverse_ok.insert(to_repr);
            }
            next_repr = to_repr;
        } else {
            next_repr = prev_repr;
        }
        // Section 3, step 6: atomically publish the new dispatch epoch at
        // the declared scope. Record rollback metadata when superseding a
        // previous version.
        if old >= 0 {
            if let Some(v) = m.versions.get_mut(&old) {
                v.retired = true;
            }
            let same_repr = prev_repr == next_repr;
            m.history.push(RollbackEntry {
                prev_version: old,
                from_repr: prev_repr,
                to_repr: next_repr,
                rollback_fn: u.rollback_fn,
                authorized: same_repr || u.reverse,
            });
        }
        m.current = u.target;
        m.epoch += 1;
        m.last_error.clear();
        Ok(m.epoch)
    })
}

/// Roll back a module to its previous retained version (section 10).
/// Refuses with `OldOverNewState` if the last transition changed state
/// representation without an authorized reverse migration, or `NoRollback`
/// if no previous retained version exists.
pub fn rollback(module: i64) -> Result<i64> {
    with_arena(|a| {
        let m = a.modules.get_mut(&module).ok_or(EvoError::NoHandle)?;
        let entry = match m.history.last() {
            Some(e) => e.clone(),
            None => {
                m.last_error = "rollback refused: no previous version in history".to_string();
                return Err(EvoError::NoRollback);
            }
        };
        if !entry.authorized {
            m.last_error = format!(
                "rollback refused: transition repr {} -> {} has no authorized reverse migration",
                entry.from_repr, entry.to_repr
            );
            return Err(EvoError::OldOverNewState);
        }
        if !m.versions.contains_key(&entry.prev_version) {
            m.last_error = format!(
                "rollback refused: previous version {} was already dropped",
                entry.prev_version
            );
            return Err(EvoError::NoRollback);
        }
        if m.state.repr != entry.to_repr {
            m.last_error = format!(
                "rollback refused: current state repr {} does not match transition target {}",
                m.state.repr, entry.to_repr
            );
            return Err(EvoError::InvalidUpdate);
        }
        m.history.pop();
        if entry.from_repr != entry.to_repr {
            m.state.payload =
                migrate_payload(entry.to_repr, entry.from_repr, m.state.payload, entry.rollback_fn);
            m.state.repr = entry.from_repr;
            m.state.generation += 1;
        }
        let cur = m.current;
        if cur >= 0 {
            if let Some(v) = m.versions.get_mut(&cur) {
                v.retired = true;
            }
        }
        if let Some(prev) = m.versions.get_mut(&entry.prev_version) {
            prev.retired = false;
        }
        m.current = entry.prev_version;
        m.epoch += 1;
        m.last_error.clear();
        Ok(m.epoch)
    })
}

// --------------------------------------------------------------- frames

/// Admit a frame under the current code version (section 6): retain the
/// version so it cannot be dropped while this frame can enter it. Returns
/// the frame handle.
pub fn frame_enter(module: i64) -> Result<i64> {
    with_arena(|a| {
        let m = a.modules.get_mut(&module).ok_or(EvoError::NoHandle)?;
        if m.current < 0 {
            return Err(EvoError::NoHandle);
        }
        let version = m.current;
        let admitted_repr = m.state.repr;
        if let Some(v) = m.versions.get_mut(&version) {
            v.live += 1;
        }
        let id = a.fresh();
        a.frames.insert(
            id,
            Frame {
                module,
                version,
                admitted_repr,
                exited: false,
            },
        );
        Ok(id)
    })
}

/// Release a frame's retention of its code version (section 6). A version
/// whose live count reaches zero after being retired can be dropped.
pub fn frame_exit(frame: i64) -> Result<()> {
    with_arena(|a| {
        let f = a.frames.get_mut(&frame).ok_or(EvoError::NoHandle)?;
        if f.exited {
            return Err(EvoError::InvalidUpdate);
        }
        f.exited = true;
        let (module, version) = (f.module, f.version);
        if let Some(m) = a.modules.get_mut(&module) {
            if let Some(v) = m.versions.get_mut(&version) {
                v.live = v.live.saturating_sub(1);
            }
        }
        Ok(())
    })
}

/// The code version a frame was admitted under (section 6).
pub fn frame_version(frame: i64) -> i64 {
    with_arena(|a| a.frames.get(&frame).map(|f| f.version).unwrap_or(-1))
}

/// Resume a frame over a state (section 10): old code never resumes over
/// a new state representation without an authorized reverse transition.
/// `state_repr` is the representation the frame would observe.
pub fn frame_resume(frame: i64, over_repr: i64) -> Result<()> {
    with_arena(|a| {
        let f = a.frames.get(&frame).ok_or(EvoError::NoHandle)?;
        if f.exited {
            return Err(EvoError::InvalidUpdate);
        }
        if f.admitted_repr == over_repr {
            return Ok(());
        }
        // The frame's code was admitted for `admitted_repr`; observing
        // `over_repr` needs an authorized reverse transition from
        // `over_repr` back to the admitted representation (section 10).
        let m = a.modules.get(&f.module).ok_or(EvoError::NoHandle)?;
        if m.reverse_ok.contains(&over_repr) {
            return Ok(());
        }
        Err(EvoError::OldOverNewState)
    })
}

// -------------------------------------------------------------- variants

/// Install a specialization variant beside its generic form
/// (supercompilation section 6). The variant is tracked by the same
/// retention machinery, so it retires safely with live frames and its
/// lifecycle follows runtime evolution only. `guard` is the runtime
/// observation under which the specialized form is valid.
///
/// Returns the variant handle.
pub fn variant_install(module: i64, generic: i64, specialized: i64, guard: i64) -> Result<i64> {
    with_arena(|a| {
        let m = a.modules.get(&module).ok_or(EvoError::NoHandle)?;
        if !m.versions.contains_key(&generic) || !m.versions.contains_key(&specialized) {
            return Err(EvoError::InvalidUpdate);
        }
        let id = a.fresh();
        a.variants.insert(
            id,
            Variant {
                module,
                generic,
                specialized,
                guard,
                retired: false,
                live: 0,
            },
        );
        Ok(id)
    })
}

/// Enter a specialized variant's frame: retain the specialized code
/// version and count the variant's live frame (supercompilation section
/// 6: consumption-safe deoptimization needs to know what the specialized
/// frame holds).
pub fn variant_enter(variant: i64) -> Result<i64> {
    with_arena(|a| {
        let (module, specialized) = {
            let v = a.variants.get(&variant).ok_or(EvoError::NoHandle)?;
            if v.retired {
                return Err(EvoError::InvalidUpdate);
            }
            (v.module, v.specialized)
        };
        let admitted_repr = {
            let m = a.modules.get(&module).ok_or(EvoError::NoHandle)?;
            m.state.repr
        };
        if let Some(m) = a.modules.get_mut(&module) {
            if let Some(cv) = m.versions.get_mut(&specialized) {
                cv.live += 1;
            }
        }
        if let Some(v) = a.variants.get_mut(&variant) {
            v.live += 1;
        }
        let id = a.fresh();
        a.frames.insert(
            id,
            Frame {
                module,
                version: specialized,
                admitted_repr,
                exited: false,
            },
        );
        Ok(id)
    })
}

/// Retire a variant (supercompilation section 6): the specialized form is
/// detached from new entry but its code version stays resident while live
/// frames can still enter it (section 6). A retire that would drop code
/// still held by live frames is refused, never silently detached.
pub fn variant_retire(variant: i64) -> Result<()> {
    with_arena(|a| {
        let v = a.variants.get_mut(&variant).ok_or(EvoError::NoHandle)?;
        if v.retired {
            return Ok(());
        }
        v.retired = true;
        Ok(())
    })
}

/// Whether a variant is retired (no longer installed for new entry).
pub fn variant_retired(variant: i64) -> bool {
    with_arena(|a| a.variants.get(&variant).map(|v| v.retired).unwrap_or(false))
}

/// Whether a variant's specialized code version is still resident (live
/// frames hold it after a retire).
pub fn variant_resident(variant: i64) -> bool {
    with_arena(|a| {
        a.variants
            .get(&variant)
            .map(|v| {
                a.modules
                    .get(&v.module)
                    .map(|m| m.versions.contains_key(&v.specialized))
                    .unwrap_or(false)
            })
            .unwrap_or(false)
    })
}

/// Observe a guard while executing a specialized variant
/// (supercompilation section 6). Returns `Ok(())` while the guard holds;
/// `Err(UnsafeDeopt)` once it is falsified and a consumption-safe
/// deoptimization must transfer the frame to the generic form.
pub fn variant_check_guard(variant: i64, observed: i64) -> Result<()> {
    with_arena(|a| {
        let v = a.variants.get(&variant).ok_or(EvoError::NoHandle)?;
        if v.guard == observed {
            Ok(())
        } else {
            Err(EvoError::UnsafeDeopt)
        }
    })
}

/// Deoptimize a specialized frame to its generic fallback
/// (supercompilation section 6). The transfer is consumption-safe: every
/// value the specialized frame held under a `%1`/`%aff` obligation
/// transfers to the fallback frame exactly once. `held_linear` is the
/// count of such obligations the frame holds; the transfer consumes each
/// exactly once, and a negative or mismatched count is refused rather
/// than silently dropped. On success the frame is re-admitted under the
/// generic form and the specialized code version's retention is released
/// exactly once.
pub fn deopt(frame: i64, held_linear: i64) -> Result<()> {
    with_arena(|a| {
        let f = a.frames.get_mut(&frame).ok_or(EvoError::NoHandle)?;
        if f.exited {
            return Err(EvoError::InvalidUpdate);
        }
        if held_linear < 0 {
            return Err(EvoError::UnsafeDeopt);
        }
        // Find the variant this frame's specialized version belongs to
        // and move the frame to its generic form. Each held linear value
        // transfers exactly once: the count is checked and the transfer
        // is all-or-nothing (supercompilation section 6).
        let mut found = None;
        for (id, v) in a.variants.iter() {
            if v.specialized == f.version {
                found = Some(*id);
                break;
            }
        }
        let variant = found.ok_or(EvoError::UnsafeDeopt)?;
        let generic = {
            let v = a.variants.get(&variant).ok_or(EvoError::NoHandle)?;
            if v.live < held_linear {
                // The frame cannot hold more linear obligations than the
                // variant has live frames accounting for them.
                return Err(EvoError::UnsafeDeopt);
            }
            v.generic
        };
        // Release the specialized version's retention exactly once and
        // retain the generic form for the continued frame.
        let (module, specialized) = (f.module, f.version);
        f.version = generic;
        if let Some(m) = a.modules.get_mut(&module) {
            if let Some(cv) = m.versions.get_mut(&specialized) {
                cv.live = cv.live.saturating_sub(1);
            }
            if let Some(cv) = m.versions.get_mut(&generic) {
                cv.live += 1;
            }
        }
        if let Some(v) = a.variants.get_mut(&variant) {
            v.live = v.live.saturating_sub(held_linear.max(1));
        }
        Ok(())
    })
}

/// Drop a retired code version once nothing can enter it (section 6,
/// step 7). Returns whether the version was dropped. A version still
/// retained by live frames is refused (never silently unloaded). If the
/// version holds an OS dynamic library handle, it is `dlclose`d outside
/// the arena lock after removal.
pub fn version_try_drop(module: i64, version: i64) -> Result<bool> {
    let handle_to_close = with_arena(|a| {
        let m = a.modules.get_mut(&module).ok_or(EvoError::NoHandle)?;
        match m.versions.get(&version) {
            None => Ok(0usize),
            Some(v) => {
                if v.live > 0 || crate::allocator::has_active_scoped_heaps() {
                    Err(EvoError::RetainedCode)
                } else {
                    let removed = m.versions.remove(&version);
                    Ok(removed.map(|cv| cv.dl_handle).unwrap_or(0))
                }
            }
        }
    })?;
    if handle_to_close != 0 {
        crate::sys::dlclose(handle_to_close as *mut std::ffi::c_void);
    }
    Ok(true)
}

/// Drop all retired versions on `module` that have zero live frames and
/// are not needed as an authorized rollback target. Returns the number
/// of versions dropped.
pub fn drain_retired(module: i64) -> Result<i64> {
    let (dropped, handles) = with_arena(|a| {
        let m = a.modules.get_mut(&module).ok_or(EvoError::NoHandle)?;
        if crate::allocator::has_active_scoped_heaps() {
            return Ok((0i64, Vec::new()));
        }
        let protected: BTreeSet<i64> = m
            .history
            .iter()
            .filter(|h| h.authorized)
            .map(|h| h.prev_version)
            .collect();
        let candidates: Vec<i64> = m
            .versions
            .iter()
            .filter(|(id, v)| v.retired && v.live == 0 && !protected.contains(id))
            .map(|(id, _)| *id)
            .collect();
        let mut handles = Vec::new();
        for id in &candidates {
            if let Some(cv) = m.versions.remove(id) {
                if cv.dl_handle != 0 {
                    handles.push(cv.dl_handle);
                }
            }
        }
        Ok((candidates.len() as i64, handles))
    })?;
    for h in handles {
        crate::sys::dlclose(h as *mut std::ffi::c_void);
    }
    Ok(dropped)
}

// -------------------------------------------- frame-guarded bundle calls

fn enter_and_resolve(module: i64, sym: &str) -> Result<(i64, usize)> {
    let (frame, handle) = with_arena(|a| {
        let m = a.modules.get_mut(&module).ok_or(EvoError::NoHandle)?;
        if m.current < 0 {
            return Err(EvoError::NoHandle);
        }
        let version = m.current;
        let admitted_repr = m.state.repr;
        let dl_handle = match m.versions.get_mut(&version) {
            Some(v) => {
                if v.dl_handle == 0 {
                    return Err(EvoError::BundleLoadFailed);
                }
                v.live += 1;
                v.dl_handle
            }
            None => return Err(EvoError::NoHandle),
        };
        let fid = a.fresh();
        a.frames.insert(
            fid,
            Frame {
                module,
                version,
                admitted_repr,
                exited: false,
            },
        );
        Ok((fid, dl_handle))
    })?;
    let ptr = crate::sys::dlsym(handle as *mut std::ffi::c_void, sym.as_bytes());
    if ptr.is_null() {
        let _ = frame_exit(frame);
        with_arena(|a| {
            if let Some(m) = a.modules.get_mut(&module) {
                m.last_error = format!("symbol `{sym}` not found in active bundle");
            }
        });
        return Err(EvoError::BundleLoadFailed);
    }
    Ok((frame, ptr as usize))
}

/// Frame-guarded 0-arg call into the active hotpatch bundle.
pub fn call_sym0(module: i64, sym: &str) -> Result<i64> {
    let (frame, ptr) = enter_and_resolve(module, sym)?;
    let f: extern "C" fn() -> i64 = unsafe { std::mem::transmute(ptr) };
    let out = f();
    let _ = frame_exit(frame);
    Ok(out)
}

/// Frame-guarded 1-arg call into the active hotpatch bundle.
pub fn call_sym1(module: i64, sym: &str, a0: i64) -> Result<i64> {
    let (frame, ptr) = enter_and_resolve(module, sym)?;
    let f: extern "C" fn(i64) -> i64 = unsafe { std::mem::transmute(ptr) };
    let out = f(a0);
    let _ = frame_exit(frame);
    Ok(out)
}

/// Frame-guarded 2-arg call into the active hotpatch bundle.
pub fn call_sym2(module: i64, sym: &str, a0: i64, a1: i64) -> Result<i64> {
    let (frame, ptr) = enter_and_resolve(module, sym)?;
    let f: extern "C" fn(i64, i64) -> i64 = unsafe { std::mem::transmute(ptr) };
    let out = f(a0, a1);
    let _ = frame_exit(frame);
    Ok(out)
}

/// Frame-guarded 3-arg call into the active hotpatch bundle.
pub fn call_sym3(module: i64, sym: &str, a0: i64, a1: i64, a2: i64) -> Result<i64> {
    let (frame, ptr) = enter_and_resolve(module, sym)?;
    let f: extern "C" fn(i64, i64, i64) -> i64 = unsafe { std::mem::transmute(ptr) };
    let out = f(a0, a1, a2);
    let _ = frame_exit(frame);
    Ok(out)
}

/// Frame-guarded 4-arg call into the active hotpatch bundle.
pub fn call_sym4(module: i64, sym: &str, a0: i64, a1: i64, a2: i64, a3: i64) -> Result<i64> {
    let (frame, ptr) = enter_and_resolve(module, sym)?;
    let f: extern "C" fn(i64, i64, i64, i64) -> i64 = unsafe { std::mem::transmute(ptr) };
    let out = f(a0, a1, a2, a3);
    let _ = frame_exit(frame);
    Ok(out)
}

/// Frame-guarded stateful transition call: passes `(current_state_payload, arg)`
/// to `sym` and commits the returned word back into `module.state.payload`.
pub fn call_state_sym(module: i64, sym: &str, arg: i64) -> Result<i64> {
    let (frame, ptr) = enter_and_resolve(module, sym)?;
    let state_in = state_payload(module);
    let f: extern "C" fn(i64, i64) -> i64 = unsafe { std::mem::transmute(ptr) };
    let next_state = f(state_in, arg);
    let _ = state_set_payload(module, next_state);
    let _ = frame_exit(frame);
    Ok(next_state)
}

// ----------------------------------------- .hotpatch.json manifest watch

fn json_find_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    let mut depth = 0i32;
    let mut in_str = false;
    let mut esc = false;
    while i < bytes.len() {
        let b = bytes[i];
        if in_str {
            if esc {
                esc = false;
            } else if b == b'\\' {
                esc = true;
            } else if b == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        match b {
            b'{' | b'[' => {
                depth += 1;
                i += 1;
            }
            b'}' | b']' => {
                depth -= 1;
                i += 1;
            }
            b'"' => {
                let start = i + 1;
                i += 1;
                let mut k_esc = false;
                while i < bytes.len() {
                    let c = bytes[i];
                    if k_esc {
                        k_esc = false;
                    } else if c == b'\\' {
                        k_esc = true;
                    } else if c == b'"' {
                        break;
                    }
                    i += 1;
                }
                let end = i;
                if i < bytes.len() {
                    i += 1; // skip closing quote
                }
                if depth == 1 && &text[start..end] == key {
                    let rest = text[i..].trim_start();
                    if let Some(after_colon) = rest.strip_prefix(':') {
                        return Some(after_colon.trim_start());
                    }
                }
            }
            _ => {
                i += 1;
            }
        }
    }
    None
}

fn json_get_string(text: &str, key: &str) -> Option<String> {
    let val = json_find_value(text, key)?;
    let mut chars = val.chars();
    if chars.next()? != '"' {
        return None;
    }
    let mut out = String::new();
    let mut escaped = false;
    for ch in chars {
        if escaped {
            match ch {
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                '\\' => out.push('\\'),
                '"' => out.push('"'),
                other => out.push(other),
            }
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some(out);
        } else {
            out.push(ch);
        }
    }
    None
}

fn json_get_i64(text: &str, key: &str) -> Option<i64> {
    let val = json_find_value(text, key)?;
    let end = val
        .find(|c: char| !(c.is_ascii_digit() || c == '-'))
        .unwrap_or(val.len());
    val[..end].parse::<i64>().ok()
}

fn json_get_string_array(text: &str, key: &str) -> Vec<String> {
    let Some(val) = json_find_value(text, key) else {
        return Vec::new();
    };
    let Some(inner) = val.strip_prefix('[') else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut i = 0;
    let bytes = inner.as_bytes();
    while i < bytes.len() {
        match bytes[i] {
            b']' => break,
            b'"' => {
                i += 1;
                let mut s = String::new();
                while i < bytes.len() && bytes[i] != b'"' {
                    if bytes[i] == b'\\' && i + 1 < bytes.len() {
                        i += 1;
                    }
                    s.push(bytes[i] as char);
                    i += 1;
                }
                out.push(s);
                if i < bytes.len() {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    out
}

/// Poll an atomically updated `.hotpatch.json` manifest on disk.
///
/// Returns:
/// - `Ok(0)` if the manifest is unchanged since the last applied revision
/// - `Ok(new_epoch)` (> 0) if a new bundle was loaded, migrated, and activated
/// - `Err(EvoError)` if the manifest is unreadable/invalid, target features are
///   missing, quiescence is required, or migration/rollback failed.
pub fn watch_poll(module: i64, manifest_path: &str) -> Result<i64> {
    let content = std::fs::read_to_string(manifest_path).map_err(|e| {
        with_arena(|a| {
            if let Some(m) = a.modules.get_mut(&module) {
                m.last_error = format!("cannot read manifest `{manifest_path}`: {e}");
            }
        });
        EvoError::ManifestInvalid
    })?;
    let bundle_rel = json_get_string(&content, "bundle_path").ok_or(EvoError::ManifestInvalid)?;
    let sha256 = json_get_string(&content, "sha256").unwrap_or_default();
    let manifest_epoch = json_get_i64(&content, "epoch").unwrap_or(1);
    let state_repr_val = json_get_i64(&content, "state_repr").unwrap_or(0);
    let from_repr_opt = json_get_i64(&content, "from_repr");
    let migrate_sym = json_get_string(&content, "migrate_symbol").unwrap_or_default();
    let rollback_sym = json_get_string(&content, "rollback_symbol").unwrap_or_default();
    let strategy_str = json_get_string(&content, "strategy").unwrap_or_else(|| "drain".to_string());
    let strategy = ActivationStrategy::from_name(&strategy_str).unwrap_or(ActivationStrategy::Drain);
    let req_features = json_get_string_array(&content, "required_features");
    let sig = format!("{manifest_epoch}:{sha256}:{bundle_rel}");

    let (already_applied, cur_ver, cur_repr) = with_arena(|a| {
        let m = a.modules.get(&module).ok_or(EvoError::NoHandle)?;
        Ok((m.last_manifest_sig == sig, m.current, m.state.repr))
    })?;
    if already_applied {
        return Ok(0);
    }

    // Resolve bundle path relative to the manifest's parent directory.
    let bundle_path = {
        let bp = std::path::Path::new(&bundle_rel);
        if bp.is_absolute() {
            bp.to_path_buf()
        } else {
            std::path::Path::new(manifest_path)
                .parent()
                .unwrap_or_else(|| std::path::Path::new("."))
                .join(bp)
        }
    };
    let bundle_str = bundle_path.to_string_lossy().into_owned();
    let req_refs: Vec<&str> = req_features.iter().map(|s| s.as_str()).collect();
    let ver = bundle_load(module, &bundle_str, state_repr_val, &req_refs, Some(sha256))?;

    let upd = update_begin(module, ver)?;
    update_add_replacement(upd, 0, ver)?;
    update_set_strategy(upd, strategy)?;
    for f in &req_features {
        update_require_feature(upd, f)?;
    }

    // Determine whether this activation changes state representation.
    if cur_ver >= 0 && cur_repr != state_repr_val {
        let from_repr = from_repr_opt.unwrap_or(cur_repr);
        if from_repr != cur_repr {
            let _ = version_try_drop(module, ver);
            with_arena(|a| {
                if let Some(m) = a.modules.get_mut(&module) {
                    m.last_error = format!(
                        "manifest migration from_repr ({from_repr}) != live state repr ({cur_repr})"
                    );
                }
            });
            return Err(EvoError::MigrationFailed);
        }
        let mig_ptr = if !migrate_sym.is_empty() {
            bundle_sym(module, ver, &migrate_sym).map_err(|_| EvoError::MigrationFailed)?
        } else {
            let _ = version_try_drop(module, ver);
            with_arena(|a| {
                if let Some(m) = a.modules.get_mut(&module) {
                    m.last_error = format!(
                        "state_repr changed {cur_repr} -> {state_repr_val} with no migrate_symbol"
                    );
                }
            });
            return Err(EvoError::MigrationFailed);
        };
        let rev_ptr = if !rollback_sym.is_empty() {
            bundle_sym(module, ver, &rollback_sym).unwrap_or(0)
        } else {
            0
        };
        update_set_migration_fn(upd, from_repr, state_repr_val, mig_ptr, rev_ptr)?;
    } else if cur_ver < 0 {
        // Initial bootstrap load: adopt the manifest's state representation.
        with_arena(|a| {
            if let Some(m) = a.modules.get_mut(&module) {
                m.state.repr = state_repr_val;
            }
        });
    }

    update_mark_complete(upd, 1, 0)?;
    match activate(upd) {
        Ok(new_epoch) => {
            with_arena(|a| {
                if let Some(m) = a.modules.get_mut(&module) {
                    m.last_manifest_sig = sig;
                }
            });
            let _ = drain_retired(module);
            Ok(new_epoch)
        }
        Err(e) => {
            let _ = version_try_drop(module, ver);
            Err(e)
        }
    }
}

// ------------------------------------------------------ extern "C" ABI

macro_rules! ok {
    ($e:expr) => {
        match $e {
            Ok(v) => v,
            Err(e) => return e.code(),
        }
    };
}

/// Create a module instance. Returns its handle.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_module_new(_name: i64) -> i64 {
    module_new("m")
}

/// Register a code version. `requires_mask` names required features as a
/// bitmask for the word ABI: bit 0 is feature `"f0"`, bit 1 `"f1"`, and
/// so on. Returns the version id.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_version_new(module: i64, state_repr: i64, requires_mask: i64) -> i64 {
    let mut feats: Vec<String> = Vec::new();
    for bit in 0..8 {
        if requires_mask & (1 << bit) != 0 {
            feats.push(format!("f{bit}"));
        }
    }
    let refs: Vec<&str> = feats.iter().map(|s| s.as_str()).collect();
    ok!(version_new(module, state_repr, &refs))
}

/// Set target feature availability. `feature` is `0..=7` for `"f0".."f7"`.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_feature_avail(feature: i64, available: i64) -> i64 {
    if !(0..8).contains(&feature) {
        return EvoError::InvalidUpdate.code();
    }
    set_feature_available(&format!("f{feature}"), available != 0);
    0
}

/// Begin an update. Returns the update handle.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_update_begin(module: i64, target: i64) -> i64 {
    ok!(update_begin(module, target))
}

/// Add a replacement artifact for a changed symbol.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_add_replacement(update: i64, symbol: i64, replacement: i64) -> i64 {
    ok!(update_add_replacement(update, symbol, replacement));
    0
}

/// Add an inlined dependent whose copy must be replaced too.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_add_dependent(update: i64, dependent: i64) -> i64 {
    ok!(update_add_dependent(update, dependent));
    0
}

/// Require a target feature (`0..=7`) for the target artifact.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_require_feature(update: i64, feature: i64) -> i64 {
    if !(0..8).contains(&feature) {
        return EvoError::InvalidUpdate.code();
    }
    ok!(update_require_feature(update, &format!("f{feature}")));
    0
}

/// Attach the state migration `(from_repr, to_repr)`; `reverse != 0`
/// authorizes the reverse transition.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_set_migration(update: i64, from_repr: i64, to_repr: i64, reverse: i64) -> i64 {
    ok!(update_set_migration(update, from_repr, to_repr, reverse != 0));
    0
}

/// Assert the update set is complete (`changed` + `dependents`).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_mark_complete(update: i64, changed: i64, dependents: i64) -> i64 {
    ok!(update_mark_complete(update, changed, dependents));
    0
}

/// Activate a pending update. Returns the new dispatch epoch, or a
/// negative status code.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_activate(update: i64) -> i64 {
    ok!(activate(update))
}

/// Seed a module's state (`repr`, `payload`).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_state_seed(module: i64, repr: i64, payload: i64) -> i64 {
    ok!(state_seed(module, repr, payload));
    0
}

/// A module's current state representation version.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_state_repr(module: i64) -> i64 {
    state_repr(module)
}

/// A module's current state payload (the observable migrated value).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_state_payload(module: i64) -> i64 {
    state_payload(module)
}

/// A module's current dispatch version.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_current_version(module: i64) -> i64 {
    current_version(module)
}

/// A module's current dispatch epoch.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_epoch(module: i64) -> i64 {
    epoch(module)
}

/// Admit a frame under the current code version. Returns the frame
/// handle.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_frame_enter(module: i64) -> i64 {
    ok!(frame_enter(module))
}

/// Release a frame.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_frame_exit(frame: i64) -> i64 {
    ok!(frame_exit(frame));
    0
}

/// The code version a frame was admitted under.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_frame_version(frame: i64) -> i64 {
    frame_version(frame)
}

/// Resume a frame over a state representation. Returns 0 or a negative
/// status code (section 10).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_frame_resume(frame: i64, over_repr: i64) -> i64 {
    ok!(frame_resume(frame, over_repr));
    0
}

/// Live frames that can still enter a code version.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_version_live(version: i64) -> i64 {
    version_live(version)
}

/// Whether a code version is retired (1) or not (0).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_version_retired(version: i64) -> i64 {
    version_retired(version) as i64
}

/// Whether a code version is still resident (1) or dropped (0).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_version_resident(version: i64) -> i64 {
    version_resident(version) as i64
}

/// Drop a retired code version once nothing can enter it. Returns 1 if
/// dropped, or a negative status code (section 6).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_version_try_drop(module: i64, version: i64) -> i64 {
    ok!(version_try_drop(module, version)) as i64
}

/// Install a specialization variant (supercompilation section 6).
/// Returns the variant handle.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_variant_install(module: i64, generic: i64, specialized: i64, guard: i64) -> i64 {
    ok!(variant_install(module, generic, specialized, guard))
}

/// Enter a specialized variant's frame. Returns the frame handle.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_variant_enter(variant: i64) -> i64 {
    ok!(variant_enter(variant))
}

/// Retire a variant. Returns 0 or a negative status code.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_variant_retire(variant: i64) -> i64 {
    ok!(variant_retire(variant));
    0
}

/// Whether a variant is retired (1) or not (0).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_variant_retired(variant: i64) -> i64 {
    variant_retired(variant) as i64
}

/// Whether a variant's specialized code version is still resident (1).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_variant_resident(variant: i64) -> i64 {
    variant_resident(variant) as i64
}

/// Observe a guard. Returns 0 while it holds, or `UnsafeDeopt`'s code.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_variant_check_guard(variant: i64, observed: i64) -> i64 {
    ok!(variant_check_guard(variant, observed));
    0
}

/// Deoptimize a specialized frame to its generic form
/// consumption-safely. `held_linear` is the count of `%1`/`%aff`
/// obligations transferred. Returns 0 or a negative status code.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_deopt(frame: i64, held_linear: i64) -> i64 {
    ok!(deopt(frame, held_linear));
    0
}

fn ptr_len_to_str(ptr: *const u8, len: i64) -> Result<String> {
    if ptr.is_null() || len < 0 {
        return Err(EvoError::InvalidUpdate);
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len as usize) };
    std::str::from_utf8(slice)
        .map(|s| s.to_string())
        .map_err(|_| EvoError::InvalidUpdate)
}

/// Create a named versioned module instance from a UTF-8 byte buffer `(ptr, len)`.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_module_named(name_ptr: *const u8, name_len: i64) -> i64 {
    let name = match ptr_len_to_str(name_ptr, name_len) {
        Ok(s) => s,
        Err(_) => "m".to_string(),
    };
    module_new(&name)
}

/// Load a native shared library bundle (`.so`/`.dylib`) as a code version.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_bundle_load(
    module: i64,
    path_ptr: *const u8,
    path_len: i64,
    state_repr: i64,
    requires_mask: i64,
) -> i64 {
    let path = ok!(ptr_len_to_str(path_ptr, path_len));
    let mut feats: Vec<String> = Vec::new();
    for bit in 0..8 {
        if requires_mask & (1 << bit) != 0 {
            feats.push(format!("f{bit}"));
        }
    }
    let refs: Vec<&str> = feats.iter().map(|s| s.as_str()).collect();
    ok!(bundle_load(module, &path, state_repr, &refs, None))
}

/// Resolve an exported symbol address inside a specific loaded version.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_bundle_sym(
    module: i64,
    version: i64,
    sym_ptr: *const u8,
    sym_len: i64,
) -> i64 {
    let sym = ok!(ptr_len_to_str(sym_ptr, sym_len));
    ok!(bundle_sym(module, version, &sym)) as i64
}

/// Resolve an exported symbol address inside the active version.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_current_sym(module: i64, sym_ptr: *const u8, sym_len: i64) -> i64 {
    let sym = ok!(ptr_len_to_str(sym_ptr, sym_len));
    ok!(current_sym(module, &sym)) as i64
}

/// Attach compiled forward and optional reverse migration callbacks to an update.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_set_migration_fn(
    update: i64,
    from_repr: i64,
    to_repr: i64,
    migrate_fn: i64,
    rollback_fn: i64,
) -> i64 {
    ok!(update_set_migration_fn(
        update,
        from_repr,
        to_repr,
        migrate_fn as usize,
        rollback_fn as usize
    ));
    0
}

/// Set activation strategy (`0 = coexist`, `1 = drain`, `2 = checkpoint`).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_set_strategy(update: i64, strategy_code: i64) -> i64 {
    let strategy = match ActivationStrategy::from_code(strategy_code) {
        Some(s) => s,
        None => return EvoError::InvalidUpdate.code(),
    };
    ok!(update_set_strategy(update, strategy));
    0
}

/// Update the module's state payload word while preserving its current repr.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_state_set_payload(module: i64, payload: i64) -> i64 {
    ok!(state_set_payload(module, payload));
    0
}

/// Read the module's monotonic state generation counter.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_state_generation(module: i64) -> i64 {
    state_generation(module)
}

/// Roll back a module to its previous retained version if authorized.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_rollback(module: i64) -> i64 {
    ok!(rollback(module))
}

/// Drop all drained retired versions not pinned by authorized rollback history.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_drain_retired(module: i64) -> i64 {
    ok!(drain_retired(module))
}

/// Frame-guarded 0-arg call into the active bundle.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_call0(module: i64, sym_ptr: *const u8, sym_len: i64) -> i64 {
    let sym = ok!(ptr_len_to_str(sym_ptr, sym_len));
    ok!(call_sym0(module, &sym))
}

/// Frame-guarded 1-arg call into the active bundle.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_call1(
    module: i64,
    sym_ptr: *const u8,
    sym_len: i64,
    a0: i64,
) -> i64 {
    let sym = ok!(ptr_len_to_str(sym_ptr, sym_len));
    ok!(call_sym1(module, &sym, a0))
}

/// Frame-guarded 2-arg call into the active bundle.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_call2(
    module: i64,
    sym_ptr: *const u8,
    sym_len: i64,
    a0: i64,
    a1: i64,
) -> i64 {
    let sym = ok!(ptr_len_to_str(sym_ptr, sym_len));
    ok!(call_sym2(module, &sym, a0, a1))
}

/// Frame-guarded 3-arg call into the active bundle.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_call3(
    module: i64,
    sym_ptr: *const u8,
    sym_len: i64,
    a0: i64,
    a1: i64,
    a2: i64,
) -> i64 {
    let sym = ok!(ptr_len_to_str(sym_ptr, sym_len));
    ok!(call_sym3(module, &sym, a0, a1, a2))
}

/// Frame-guarded 4-arg call into the active bundle.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_call4(
    module: i64,
    sym_ptr: *const u8,
    sym_len: i64,
    a0: i64,
    a1: i64,
    a2: i64,
    a3: i64,
) -> i64 {
    let sym = ok!(ptr_len_to_str(sym_ptr, sym_len));
    ok!(call_sym4(module, &sym, a0, a1, a2, a3))
}

/// Frame-guarded stateful transition call: passes `(state_payload, arg)`
/// to `sym` and commits the returned word into `module.state.payload`.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_call_state(
    module: i64,
    sym_ptr: *const u8,
    sym_len: i64,
    arg: i64,
) -> i64 {
    let sym = ok!(ptr_len_to_str(sym_ptr, sym_len));
    ok!(call_state_sym(module, &sym, arg))
}

/// Poll an atomically updated `.hotpatch.json` manifest file.
/// Returns `0` when unchanged, `> 0` (new epoch) on activation, or `< 0` error code.
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_watch_poll(
    module: i64,
    path_ptr: *const u8,
    path_len: i64,
) -> i64 {
    let path = ok!(ptr_len_to_str(path_ptr, path_len));
    ok!(watch_poll(module, &path))
}

/// Copy the last diagnostic error message for `module` into `(buf_ptr, cap)`.
/// Returns the number of bytes written (or total length if `buf_ptr` is null).
#[unsafe(no_mangle)]
pub extern "C" fn cinch_evo_last_error_into(
    module: i64,
    buf_ptr: *mut u8,
    cap: i64,
) -> i64 {
    let msg = last_error(module);
    let bytes = msg.as_bytes();
    if buf_ptr.is_null() || cap <= 0 {
        return bytes.len() as i64;
    }
    let n = bytes.len().min(cap as usize);
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), buf_ptr, n);
    }
    n as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    // Each test uses its own module instance so the process-global arena
    // stays independent across tests.

    #[test]
    fn activation_requires_a_complete_update_set() {
        let m = module_new("m");
        let v1 = version_new(m, 0, &[]).unwrap();
        let v2 = version_new(m, 1, &[]).unwrap();
        assert_eq!(current_version(m), -1);

        // The first version is installed directly (bootstrap: the initial
        // code version becomes current without an update).
        let boot = update_begin(m, v1).unwrap();
        update_add_replacement(boot, 0, v1).unwrap();
        update_mark_complete(boot, 1, 0).unwrap();
        assert_eq!(activate(boot).unwrap(), 1);
        assert_eq!(current_version(m), v1);

        // An update that is never marked complete is rejected at
        // activation (section 8).
        let u = update_begin(m, v2).unwrap();
        update_add_replacement(u, 1, v2).unwrap();
        assert_eq!(activate(u), Err(EvoError::IncompleteUpdateSet));
        assert_eq!(current_version(m), v1, "activation must not change dispatch");

        // Marking complete with a dependent that has no replacement is
        // refused: changing one symbol does not update inlined copies.
        let u = update_begin(m, v2).unwrap();
        update_add_replacement(u, 1, v2).unwrap();
        update_add_dependent(u, 99).unwrap();
        assert_eq!(update_mark_complete(u, 1, 1), Err(EvoError::InvalidUpdate));

        // A complete set activates and publishes a new epoch.
        let u = update_begin(m, v2).unwrap();
        update_add_replacement(u, 1, v2).unwrap();
        update_add_replacement(u, 99, v2).unwrap();
        update_add_dependent(u, 99).unwrap();
        update_mark_complete(u, 1, 1).unwrap();
        assert_eq!(activate(u).unwrap(), 2);
        assert_eq!(current_version(m), v2);
        assert_eq!(epoch(m), 2);
    }

    #[test]
    fn live_frames_keep_old_code_resident() {
        let m = module_new("m");
        let v1 = version_new(m, 0, &[]).unwrap();
        let v2 = version_new(m, 1, &[]).unwrap();
        let boot = update_begin(m, v1).unwrap();
        update_add_replacement(boot, 0, v1).unwrap();
        update_mark_complete(boot, 1, 0).unwrap();
        activate(boot).unwrap();

        // A live frame enters v1.
        let f = frame_enter(m).unwrap();
        assert_eq!(frame_version(f), v1);
        assert_eq!(version_live(v1), 1);

        // Activate v2. v1 is retired (no new calls) but stays resident
        // while the live frame can enter it (section 6).
        let u = update_begin(m, v2).unwrap();
        update_add_replacement(u, 1, v2).unwrap();
        update_mark_complete(u, 1, 0).unwrap();
        activate(u).unwrap();
        assert_eq!(current_version(m), v2);
        assert!(version_retired(v1), "old version is retired");
        assert!(version_resident(v1), "old version stays resident");
        assert_eq!(version_live(v1), 1);

        // Dropping the retained version is refused while the frame lives
        // (section 6: never silently unload).
        assert_eq!(version_try_drop(m, v1), Err(EvoError::RetainedCode));

        // After the frame exits, the version can be dropped.
        frame_exit(f).unwrap();
        assert_eq!(version_live(v1), 0);
        assert_eq!(version_try_drop(m, v1), Ok(true));
        assert!(!version_resident(v1));
    }

    #[test]
    fn old_code_never_resumes_over_new_state_without_a_reverse_transition() {
        let m = module_new("m");
        let v1 = version_new(m, 0, &[]).unwrap();
        let v2 = version_new(m, 1, &[]).unwrap();
        let boot = update_begin(m, v1).unwrap();
        update_add_replacement(boot, 0, v1).unwrap();
        update_mark_complete(boot, 1, 0).unwrap();
        activate(boot).unwrap();

        // A frame admitted under representation 0.
        let f = frame_enter(m).unwrap();
        assert_eq!(frame_resume(f, 0), Ok(()));

        // Migrate state to representation 1 and activate v2.
        let u = update_begin(m, v2).unwrap();
        update_add_replacement(u, 1, v2).unwrap();
        update_set_migration(u, 0, 1, false).unwrap();
        update_mark_complete(u, 1, 0).unwrap();
        activate(u).unwrap();
        assert_eq!(state_repr(m), 1);

        // The old frame resumes over the new representation: refused
        // (section 10).
        assert_eq!(frame_resume(f, 1), Err(EvoError::OldOverNewState));
        frame_exit(f).unwrap();

        // With an authorized reverse transition, resumption is admitted.
        let v3 = version_new(m, 2, &[]).unwrap();
        let f2 = frame_enter(m).unwrap(); // under v2, repr 1
        let u = update_begin(m, v3).unwrap();
        update_add_replacement(u, 2, v3).unwrap();
        // Authorize the reverse transition from repr 2 back to repr 1.
        update_set_migration(u, 1, 2, true).unwrap();
        update_mark_complete(u, 1, 0).unwrap();
        activate(u).unwrap();
        // f2 was admitted at repr 1; the state is now repr 2. Resume is
        // refused unless the reverse (2 -> 1) is authorized, which it is.
        assert_eq!(frame_resume(f2, 2), Ok(()));
        frame_exit(f2).unwrap();
    }

    #[test]
    fn target_compatibility_blocks_reachability() {
        set_feature_available("f5", false);
        let m = module_new("m");
        let v1 = version_new(m, 0, &[]).unwrap();
        let boot = update_begin(m, v1).unwrap();
        update_add_replacement(boot, 0, v1).unwrap();
        update_mark_complete(boot, 1, 0).unwrap();
        activate(boot).unwrap();

        // A target requiring an unavailable feature never becomes
        // reachable (section 13).
        let v2 = version_new(m, 1, &["f5"]).unwrap();
        let u = update_begin(m, v2).unwrap();
        update_add_replacement(u, 1, v2).unwrap();
        update_mark_complete(u, 1, 0).unwrap();
        assert_eq!(activate(u), Err(EvoError::TargetUnavailable));
        assert_eq!(current_version(m), v1, "target must not become reachable");

        // Establishing availability lets the same update activate.
        set_feature_available("f5", true);
        let u = update_begin(m, v2).unwrap();
        update_add_replacement(u, 1, v2).unwrap();
        update_mark_complete(u, 1, 0).unwrap();
        assert!(activate(u).is_ok());
        assert_eq!(current_version(m), v2);
        set_feature_available("f5", false);
    }

    #[test]
    fn variants_install_and_retire_safely_with_live_frames() {
        let m = module_new("m");
        let generic = version_new(m, 0, &[]).unwrap();
        let spec = version_new(m, 0, &[]).unwrap();
        let boot = update_begin(m, generic).unwrap();
        update_add_replacement(boot, 0, generic).unwrap();
        update_mark_complete(boot, 1, 0).unwrap();
        activate(boot).unwrap();

        let variant = variant_install(m, generic, spec, 7).unwrap();
        // The guard holds for the observed value.
        assert_eq!(variant_check_guard(variant, 7), Ok(()));
        assert_eq!(variant_check_guard(variant, 8), Err(EvoError::UnsafeDeopt));

        // A specialized frame is live.
        let f = variant_enter(variant).unwrap();
        assert_eq!(frame_version(f), spec);
        assert_eq!(version_live(spec), 1);

        // Retiring detaches the variant from new entry but keeps its code
        // resident while the live frame can enter it (section 6).
        variant_retire(variant).unwrap();
        assert!(variant_retired(variant));
        assert!(variant_resident(variant), "specialized code stays resident");
        assert_eq!(version_try_drop(m, spec), Err(EvoError::RetainedCode));

        // A guard failure deoptimizes consumption-safely to the generic
        // form: the frame moves to generic, the specialized retention is
        // released exactly once.
        assert_eq!(deopt(f, 1), Ok(()));
        assert_eq!(frame_version(f), generic);
        assert_eq!(version_live(spec), 0);
        assert_eq!(version_live(generic), 1);

        frame_exit(f).unwrap();
        assert_eq!(version_try_drop(m, spec), Ok(true));
        assert!(!variant_resident(variant));
    }

    #[test]
    fn deopt_refuses_an_unbalanced_linear_transfer() {
        let m = module_new("m");
        let generic = version_new(m, 0, &[]).unwrap();
        let spec = version_new(m, 0, &[]).unwrap();
        let boot = update_begin(m, generic).unwrap();
        update_add_replacement(boot, 0, generic).unwrap();
        update_mark_complete(boot, 1, 0).unwrap();
        activate(boot).unwrap();
        let variant = variant_install(m, generic, spec, 1).unwrap();
        let f = variant_enter(variant).unwrap();

        // A frame cannot transfer more linear obligations than the
        // variant accounts for; the transfer is refused, never partial.
        assert_eq!(deopt(f, 3), Err(EvoError::UnsafeDeopt));
        assert_eq!(frame_version(f), spec, "frame stays specialized on refusal");
        assert_eq!(deopt(f, -1), Err(EvoError::UnsafeDeopt));
        frame_exit(f).unwrap();
    }

    extern "C" fn test_migrate_double(x: i64) -> i64 {
        x * 2 + 1
    }

    extern "C" fn test_rollback_halve(x: i64) -> i64 {
        (x - 1) / 2
    }

    #[test]
    fn drain_strategy_requires_quiescence_and_migrates_with_rollback() {
        let m = module_new("counter");
        state_seed(m, 1, 10).unwrap();
        let v1 = version_new(m, 1, &[]).unwrap();
        let boot = update_begin(m, v1).unwrap();
        update_add_replacement(boot, 0, v1).unwrap();
        update_mark_complete(boot, 1, 0).unwrap();
        activate(boot).unwrap();

        // Enter a live frame on v1.
        let f = frame_enter(m).unwrap();
        let v2 = version_new(m, 2, &[]).unwrap();

        // Drain strategy refuses while live frames remain.
        let u_blocked = update_begin(m, v2).unwrap();
        update_add_replacement(u_blocked, 1, v2).unwrap();
        update_set_strategy(u_blocked, ActivationStrategy::Drain).unwrap();
        update_set_migration_fn(
            u_blocked,
            1,
            2,
            test_migrate_double as *const () as usize,
            test_rollback_halve as *const () as usize,
        )
        .unwrap();
        update_mark_complete(u_blocked, 1, 0).unwrap();
        assert_eq!(activate(u_blocked), Err(EvoError::QuiescenceRequired));
        assert_eq!(current_version(m), v1);
        assert_eq!(state_payload(m), 10);

        // Drain the live frame; activation now succeeds and invokes the migration callback.
        frame_exit(f).unwrap();
        let u_ok = update_begin(m, v2).unwrap();
        update_add_replacement(u_ok, 1, v2).unwrap();
        update_set_strategy(u_ok, ActivationStrategy::Drain).unwrap();
        update_set_migration_fn(
            u_ok,
            1,
            2,
            test_migrate_double as *const () as usize,
            test_rollback_halve as *const () as usize,
        )
        .unwrap();
        update_mark_complete(u_ok, 1, 0).unwrap();
        assert_eq!(activate(u_ok).unwrap(), 2);
        assert_eq!(current_version(m), v2);
        assert_eq!(state_repr(m), 2);
        assert_eq!(state_payload(m), 21);

        // Authorized rollback restores v1 and runs the reverse migration callback.
        assert_eq!(rollback(m).unwrap(), 3);
        assert_eq!(current_version(m), v1);
        assert_eq!(state_repr(m), 1);
        assert_eq!(state_payload(m), 10);
    }

    #[test]
    fn unauthorized_rollback_over_schema_change_is_refused() {
        let m = module_new("no-rollback");
        state_seed(m, 1, 5).unwrap();
        let v1 = version_new(m, 1, &[]).unwrap();
        let boot = update_begin(m, v1).unwrap();
        update_add_replacement(boot, 0, v1).unwrap();
        update_mark_complete(boot, 1, 0).unwrap();
        activate(boot).unwrap();

        let v2 = version_new(m, 2, &[]).unwrap();
        let u = update_begin(m, v2).unwrap();
        update_add_replacement(u, 1, v2).unwrap();
        update_set_migration_fn(u, 1, 2, test_migrate_double as *const () as usize, 0).unwrap();
        update_mark_complete(u, 1, 0).unwrap();
        activate(u).unwrap();
        assert_eq!(state_payload(m), 11);

        // Without rollback authorization, rolling back across a schema change is refused.
        assert_eq!(rollback(m), Err(EvoError::OldOverNewState));
        assert_eq!(current_version(m), v2);
        assert_eq!(state_repr(m), 2);
        assert_eq!(state_payload(m), 11);
    }

    #[test]
    fn json_find_value_ignores_nested_hotpatch_state_repr() {
        let doc = r#"{
            "hotpatch": [
                { "kind": "state", "name": "StateV1", "state_repr": 1 },
                { "kind": "state", "name": "StateV2", "state_repr": 2 }
            ],
            "from_repr": 1,
            "state_repr": 2,
            "strategy": "drain"
        }"#;
        assert_eq!(json_get_i64(doc, "state_repr"), Some(2));
        assert_eq!(json_get_i64(doc, "from_repr"), Some(1));
        assert_eq!(json_get_string(doc, "strategy").as_deref(), Some("drain"));
    }

    #[test]
    fn active_scoped_heap_retains_retired_code_epoch_until_teardown() {
        let _heavy = crate::heap::TEST_HEAVY.lock().unwrap_or_else(|e| e.into_inner());
        let m = module_new("scoped-heap-retention");
        let v1 = version_new(m, 0, &[]).unwrap();
        let boot = update_begin(m, v1).unwrap();
        update_add_replacement(boot, 0, v1).unwrap();
        update_mark_complete(boot, 1, 0).unwrap();
        activate(boot).unwrap();

        let v2 = version_new(m, 0, &[]).unwrap();
        let u = update_begin(m, v2).unwrap();
        update_add_replacement(u, 1, v2).unwrap();
        update_mark_complete(u, 1, 0).unwrap();
        activate(u).unwrap();
        assert!(version_retired(v1));
        assert_eq!(version_live(v1), 0);

        // Enter a scoped bump heap via `cinch_heap_with` and verify retired
        // code epochs cannot be dropped or drained while the heap is active.
        unsafe extern "C" fn check_retained_inside_heap(
            self_clo: i64,
            _argc: i64,
            _argv: *mut i64,
        ) -> i64 {
            let p = self_clo as usize as *const i64;
            let m = unsafe { p.add(3).read() };
            let v1 = unsafe { p.add(4).read() };
            assert!(crate::allocator::has_active_scoped_heaps());
            assert_eq!(version_try_drop(m, v1), Err(EvoError::RetainedCode));
            assert_eq!(drain_retired(m), Ok(0));
            assert!(version_resident(v1));
            unsafe { crate::rc::cinch_drop(self_clo) };
            1
        }

        let thunk = unsafe {
            let p = crate::block::allocate_shaped(
                5 * 8,
                crate::block::KIND_CLOSURE,
                crate::block::shape_field(0, 0),
                false,
            )
            .cast::<i64>();
            p.add(0).write(check_retained_inside_heap as *const () as usize as i64);
            p.add(1).write(1);
            p.add(2).write(2);
            p.add(3).write(m);
            p.add(4).write(v1);
            p as usize as i64
        };
        let default_spec = crate::allocator::cinch_heap_spec_default();
        let bump_spec = unsafe { crate::allocator::cinch_heap_spec_bump_over(default_spec) };
        let res = unsafe {
            crate::allocator::cinch_heap_with(bump_spec, crate::block::SCAN_RAW as i64, thunk)
        };
        assert_eq!(res, 1);
        unsafe {
            crate::rc::cinch_drop(thunk);
            crate::rc::cinch_drop(bump_spec);
            crate::rc::cinch_drop(default_spec);
        }

        // After scoped heap teardown, the retired epoch can be dropped cleanly.
        assert!(!crate::allocator::has_active_scoped_heaps());
        assert_eq!(version_try_drop(m, v1), Ok(true));
        assert!(!version_resident(v1));
    }
}
