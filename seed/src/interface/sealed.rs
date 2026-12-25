//! The sealed facts in a module's contract. The receipt identifies the
//! check, not the implementation of a proof. An assumption is disclosed
//! but never installed as a checked lemma. Hashes check consistency with
//! the linked artifact; they do not authenticate an untrusted producer.
use super::{content_hash, Iface, JsonValue as J, ParseError};
use std::collections::{BTreeMap, BTreeSet};

const SCHEMA: u64 = 1;
const LOGIC: &str = "cinch-logic-1";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SealReceipt {
    pub tier: String,
    pub tcb: Vec<String>,
    pub semantics_id: String,
    pub evidence_hash: String,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SealedFact {
    pub name: String,
    pub kind: String,
    pub statement_hash: String,
    pub sealed: bool,
    pub receipt: SealReceipt,
    pub receipt_hash: String,
}

impl SealReceipt {
    fn document(&self) -> J {
        J::obj([
            ("tier", (&self.tier).into()), ("tcb", self.tcb.as_slice().into()),
            ("semantics_id", (&self.semantics_id).into()), ("evidence_hash", (&self.evidence_hash).into()),
        ])
    }
}

fn hash(value: &J) -> String { content_hash(&value.to_canonical_string()) }

impl SealedFact {
    fn new(name: String, kind: &str, statement: &J, sealed: bool, tier: &str, tcb: Vec<String>, semantics: &str) -> Self {
        // The evidence in this tier is the defining compiler's acceptance
        // of this exact statement under these assumptions. Do not represent
        // it as a solver certificate or include the proof script's spans.
        let statement_hash = hash(statement);
        let evidence_hash = hash(&J::Arr(vec![(&name).into(), kind.into(), (&statement_hash).into(), sealed.into(),
            tier.into(), semantics.into(), tcb.as_slice().into()]));
        let receipt = SealReceipt { tier: tier.into(), tcb, semantics_id: semantics.into(), evidence_hash };
        let receipt_hash = hash(&receipt.document());
        Self { name, kind: kind.into(), statement_hash, sealed, receipt, receipt_hash }
    }

    fn document(&self) -> J {
        J::obj([
            ("name", (&self.name).into()), ("kind", (&self.kind).into()),
            ("statement_hash", (&self.statement_hash).into()), ("sealed", self.sealed.into()),
            ("receipt", self.receipt.document()), ("receipt_hash", (&self.receipt_hash).into()),
        ])
    }
}

pub(super) fn document(facts: &[SealedFact]) -> J {
    J::obj([("schema", J::Num(SCHEMA)), ("rows", J::arr(facts, SealedFact::document))])
}

pub(super) fn parse(value: &J) -> Result<Vec<SealedFact>, ParseError> {
    let fields = value.as_object()?;
    if fields.len() != 2 || fields.get("schema") != Some(&J::Num(SCHEMA)) {
        return Err(ParseError("unknown sealed fact schema".into()));
    }
    let rows = fields.get("rows").ok_or_else(|| ParseError("missing sealed fact rows".into()))?;
    let facts: Vec<SealedFact> = serde_json::from_value(super::iface_json_to_serde_json(rows))
        .map_err(|e| ParseError(format!("invalid sealed fact: {e}")))?;
    if facts.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err(ParseError("duplicate or unsorted sealed facts".into()));
    }
    for fact in &facts {
        if fact.receipt_hash != hash(&fact.receipt.document()) {
            return Err(ParseError(format!("{}: sealed receipt hash mismatch", fact.name)));
        }
    }
    Ok(facts)
}

impl Iface {
    /// Produce the inventory from the declaration statements and the
    /// checker's actual verdicts. A proof may have no runtime value or
    /// public name, so enumerating only exports would lose private lemmas.
    pub(crate) fn seal_items(&mut self, checked: impl Fn(&str, &str) -> bool) -> Result<(), String> {
        self.sealed = self.item_facts(checked)?;
        Ok(())
    }

    fn item_facts(&self, checked: impl Fn(&str, &str) -> bool) -> Result<Vec<SealedFact>, String> {
        let mut facts = Vec::new();
        let table = self.exports.extra.get("native_module").ok_or_else(|| format!("{}: missing declarations", self.module))?;
        let mut statements = BTreeMap::new();
        crate::native_wire::logical_statements(table, |id, kind, statement| {
            if kind == "prim" {
                // Verified and proof-cited plans get their own receipt
                // below. A law citation or an assumed fragment is never
                // independent evidence of the primitive's correctness.
                statements.insert(id.clone(), hash(statement));
                if !self.prim_proofs.iter().any(|p| id == format!("{}.{}", self.module, p.name)) {
                    let mut assumptions = self.assumptions.declared.clone();
                    assumptions.extend(self.assumptions.primitives.iter().filter(|a|
                        a.strip_prefix("prim:").and_then(|s| s.split_once('#')).is_some_and(|(unit, _)| unit == id)
                    ).cloned());
                    assumptions.sort();
                    assumptions.dedup();
                    facts.push(SealedFact::new(id, kind, statement, false, "assumed", assumptions, LOGIC));
                }
                return;
            }
            let sealed = checked(&id, kind);
            let tier = if sealed { "checked" } else { "assumed" };
            let mut tcb = vec!["cinch-checker".to_string()];
            if !sealed {
                tcb.extend(self.assumptions.declared.iter().cloned());
                tcb.sort();
                tcb.dedup();
            }
            facts.push(SealedFact::new(id.clone(), kind, statement, sealed, tier, tcb, LOGIC));
            statements.insert(id, hash(statement));
        })?;
        let name = |n: &str| format!("{}.{n}", self.module);
        let mut asserted = BTreeSet::new();
        for fact in &self.assertions {
            let subject = name(&fact.name);
            let owned = self.exports.values.iter().any(|v| v.name == fact.name)
                || self.exports.instances.iter().any(|inst| {
                    inst.methods.iter().any(|m| m == &subject)
                });
            if !asserted.insert(&fact.name) || !owned {
                return Err(format!("{subject}: missing or duplicate assertion subject"));
            }
            let mut status = None;
            for field in &fact.facts {
                if let Some(value) = field.strip_prefix("diverges=") {
                    if !matches!(value, "cancellable" | "uncancellable") || status.replace(value).is_some() {
                        return Err(format!("{}: invalid divergence status in {:?}", name(&fact.name), fact.facts));
                    }
                }
            }
            let mut assertions = fact.facts.clone();
            assertions.sort();
            let statement = J::Arr(vec![name(&fact.name).into(), assertions.into()]);
            facts.push(SealedFact::new(name(&fact.name), "assertion", &statement, true,
                "checked", vec!["cinch-checker".into()], LOGIC));
        }
        for contract in &self.contracts {
            let statement = J::Arr(vec![name(&contract.name).into(), (&contract.kind).into(), (&contract.formula).into()]);
            let mut assumptions = contract.assumptions.clone();
            assumptions.sort();
            facts.push(SealedFact::new(name(&contract.name), "contract", &statement, true,
                "checked", assumptions, LOGIC));
        }
        for law in &self.laws {
            // A sample report is not a proof, even when all samples passed.
            let statement = J::Arr(vec![(&law.instance).into(), (&law.class).into(), (&law.law).into()]);
            facts.push(SealedFact::new(name(&law.instance), "law", &statement, false,
                "report", vec![law.status.clone()], LOGIC));
        }
        for prim in &self.prim_proofs {
            if prim.tier == "checked" && !facts.iter().any(|fact| fact.name == prim.spec
                && fact.sealed && matches!(fact.kind.as_str(), "proof" | "corec proof")) {
                return Err(format!("{}: primitive justification requires a sealed proof `{}`", prim.name, prim.spec));
            }
            let statement = J::Arr(vec![name(&prim.name).into(), statements.get(&name(&prim.name)).cloned().into(),
                (&prim.spec).into(), statements.get(&prim.spec).cloned().into()]);
            facts.push(SealedFact::new(name(&prim.name), "prim", &statement, prim.tier != "assumed",
                &prim.tier, prim.tcb.clone(), &prim.semantics_id));
        }
        facts.sort();
        facts.dedup();
        Ok(facts)
    }

    /// Compare against the declarations before touching checker state.
    /// A proof-todo is never evidence, including an axiom or a private
    /// helper reachable from an exported lemma.
    pub(crate) fn admit_seals(&self) -> Result<(), String> {
        let mut proofs = BTreeSet::new();
        for fact in &self.sealed {
            if matches!(fact.kind.as_str(), "proof" | "corec proof" | "spec" | "corec") {
                if !fact.sealed { return Err(format!("{}: proof is not sealed", fact.name)); }
                proofs.insert((fact.name.as_str(), fact.kind.as_str()));
            }
        }
        if let Some(todo) = self.assumptions.declared.iter().find(|a| a.starts_with("proof-todo ")) {
            return Err(format!("{}: unsealed assumption {todo}", self.module));
        }
        let expected = self.item_facts(|id, kind| proofs.contains(&(id, kind)))?;
        if expected != self.sealed {
            let first = expected.iter().zip(&self.sealed).position(|(a, b)| a != b)
                .unwrap_or(expected.len().min(self.sealed.len()));
            let item = expected.get(first).or_else(|| self.sealed.get(first)).unwrap();
            return Err(format!("{}: sealed fact disagrees with its statement or receipt", item.name));
        }
        Ok(())
    }
}
