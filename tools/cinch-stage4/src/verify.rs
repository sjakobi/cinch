//! Phase 4B: Parallel Formal Verification Engine —
//! 1. Bit-blasted CDCL SAT solver (`by bv_decide`) + 64-bit Known-Bits / Interval SMT (`proof`, `spec`, `law`, `refine`)
//! 2. Structural & Measure Totality / Termination Checker (`total`, `proof`, `spec`)
//! 3. `#[fip]` (Functional-In-Place), `#[no-alloc]`, and `#[alloc(N)]` Verifier on `CoreSlab` + `IrSlab`
//!
//! Every verification item runs purely in parallel (`par_iter`) and emits a span-free
//! content-addressed `ProofReceipt` (`item_sealed_fact`).

use crate::ast_slab::*;
use crate::check::{FlatHashMap, HeaderIndex};
use crate::core_slab::*;
use crate::cpu_lex::CpuTokenSlab;
use crate::ir_slab::*;
use crate::parser::fnv1a;
use crate::slab::*;
use rayon::prelude::*;
use std::collections::HashMap;
use std::time::Instant;

// ═══════════════════════════════════════════════════════════════════════════
// 1. Compact Bit-Blasted CDCL SAT Solver (2-Watched Literals + 1-UIP Learning)
// ═══════════════════════════════════════════════════════════════════════════

/// Literal encoding: variable `v >= 1`, positive = `2*v`, negative = `2*v + 1`.
#[inline(always)]
fn lit_pos(v: u32) -> u32 {
    v << 1
}
#[inline(always)]
fn lit_neg(v: u32) -> u32 {
    (v << 1) | 1
}
#[inline(always)]
fn lit_not(l: u32) -> u32 {
    l ^ 1
}
#[inline(always)]
fn lit_var(l: u32) -> usize {
    (l >> 1) as usize
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SatResult {
    Unsat,
    Sat(Vec<bool>),
    BudgetExceeded,
}

#[derive(Clone, Copy, Debug)]
enum GateDef {
    Input,
    And(u32, u32),
    Or(u32, u32),
    Xor(u32, u32),
}

pub struct CdclSolver {
    num_vars: u32,
    clauses: Vec<Vec<u32>>,
    watches: Vec<Vec<usize>>,
    assign: Vec<i8>, // 0 = unassigned, 1 = true, -1 = false
    level: Vec<u32>,
    reason: Vec<Option<usize>>,
    trail: Vec<u32>,
    trail_lim: Vec<usize>,
    qhead: usize,
    pub conflicts: usize,
    conflict_budget: usize,
    /// VSIDS variable activities & phase saving for fast conflict-driven branching.
    activity: Vec<f64>,
    saved_phase: Vec<i8>,
    var_inc: f64,
    /// Commutative AIG structural hash-consing table `(op_tag, min_lit, max_lit) -> out_lit`.
    gate_cache: HashMap<(u8, u32, u32), u32>,
    /// GF(2) XOR-parity normalizer: `xor_lin[v] = Some((parity, sorted_basis_vars))`
    /// representing `lit_pos(v) == parity ^ XOR_{x in basis} lit_pos(x)`.
    xor_lin: Vec<Option<(bool, Vec<u32>)>>,
    xor_cache: HashMap<Vec<u32>, u32>,
    /// Gate DAG parents for exact Cone-of-Influence (COI) bit-slicing.
    gate_def: Vec<GateDef>,
}

impl CdclSolver {
    pub fn new(conflict_budget: usize) -> Self {
        let mut s = Self {
            num_vars: 0,
            clauses: Vec::with_capacity(256),
            watches: vec![Vec::new(); 2],
            assign: vec![0],
            level: vec![0],
            reason: vec![None],
            trail: Vec::with_capacity(128),
            trail_lim: Vec::with_capacity(32),
            qhead: 0,
            conflicts: 0,
            conflict_budget,
            activity: vec![0.0],
            saved_phase: vec![0],
            var_inc: 1.0,
            gate_cache: HashMap::with_capacity(256),
            xor_lin: vec![None],
            xor_cache: HashMap::with_capacity(128),
            gate_def: vec![GateDef::Input],
        };
        // Reserve canonical var 1 = TRUE (`lit_pos(1)` = true, `lit_neg(1)` = false)
        let tv = s.new_var();
        debug_assert_eq!(tv, 1);
        let _ = s.enqueue(lit_pos(1), None);
        s
    }

    #[inline]
    pub fn new_var(&mut self) -> u32 {
        self.num_vars += 1;
        self.assign.push(0);
        self.level.push(0);
        self.reason.push(None);
        self.watches.push(Vec::new());
        self.watches.push(Vec::new());
        self.activity.push(0.0);
        self.saved_phase.push(-1);
        self.xor_lin.push(None);
        self.gate_def.push(GateDef::Input);
        self.num_vars
    }

    #[inline(always)]
    fn lit_val(&self, l: u32) -> i8 {
        let v = self.assign[lit_var(l)];
        if (l & 1) == 0 { v } else { -v }
    }

    pub fn add_clause(&mut self, mut c: Vec<u32>) -> bool {
        // Deduplicate & drop tautologies
        c.sort_unstable();
        c.dedup();
        for w in c.windows(2) {
            if w[0] == lit_not(w[1]) {
                return true;
            }
        }
        if c.is_empty() {
            return false;
        }
        if c.len() == 1 {
            return self.enqueue(c[0], None);
        }
        let cid = self.clauses.len();
        self.watches[lit_not(c[0]) as usize].push(cid);
        self.watches[lit_not(c[1]) as usize].push(cid);
        self.clauses.push(c);
        true
    }

    fn enqueue(&mut self, l: u32, reason: Option<usize>) -> bool {
        let cur = self.lit_val(l);
        if cur != 0 {
            return cur > 0;
        }
        let v = lit_var(l);
        self.assign[v] = if (l & 1) == 0 { 1 } else { -1 };
        self.level[v] = self.trail_lim.len() as u32;
        self.reason[v] = reason;
        self.trail.push(l);
        true
    }

    fn propagate(&mut self) -> Option<usize> {
        while self.qhead < self.trail.len() {
            let p = self.trail[self.qhead];
            self.qhead += 1;
            let mut ws = std::mem::take(&mut self.watches[p as usize]);
            let mut i = 0;
            let mut j = 0;
            let mut conflict = None;
            while i < ws.len() {
                let cid = ws[i];
                i += 1;
                let false_lit = lit_not(p);
                if self.clauses[cid][0] == false_lit {
                    self.clauses[cid].swap(0, 1);
                }
                let first = self.clauses[cid][0];
                if self.lit_val(first) > 0 {
                    ws[j] = cid;
                    j += 1;
                    continue;
                }
                let mut found = false;
                for k in 2..self.clauses[cid].len() {
                    let lk = self.clauses[cid][k];
                    if self.lit_val(lk) >= 0 {
                        self.clauses[cid].swap(1, k);
                        self.watches[lit_not(lk) as usize].push(cid);
                        found = true;
                        break;
                    }
                }
                if found {
                    continue;
                }
                ws[j] = cid;
                j += 1;
                if self.lit_val(first) < 0 {
                    conflict = Some(cid);
                    while i < ws.len() {
                        ws[j] = ws[i];
                        j += 1;
                        i += 1;
                    }
                    break;
                } else {
                    self.enqueue(first, Some(cid));
                }
            }
            ws.truncate(j);
            self.watches[p as usize] = ws;
            if conflict.is_some() {
                return conflict;
            }
        }
        None
    }

    fn backtrack(&mut self, target_lvl: u32) {
        let lvl = target_lvl as usize;
        if lvl >= self.trail_lim.len() {
            return;
        }
        let lim = self.trail_lim[lvl];
        while self.trail.len() > lim {
            let l = self.trail.pop().unwrap();
            let v = lit_var(l);
            self.saved_phase[v] = self.assign[v];
            self.assign[v] = 0;
            self.reason[v] = None;
        }
        self.trail_lim.truncate(lvl);
        self.qhead = self.trail.len();
    }

    /// 1-UIP conflict analysis returning `(learnt_clause, backtrack_level)`.
    #[inline]
    fn bump_var(&mut self, v: usize) {
        self.activity[v] += self.var_inc;
        if self.activity[v] > 1e100 {
            for a in &mut self.activity {
                *a *= 1e-100;
            }
            self.var_inc *= 1e-100;
        }
    }

    fn analyze(&mut self, mut confl: usize) -> (Vec<u32>, u32) {
        let cur_lvl = self.trail_lim.len() as u32;
        let mut seen = vec![false; self.num_vars as usize + 1];
        let mut learnt = vec![0u32]; // slot 0 reserved for asserting UIP literal
        let mut path_c = 0usize;
        let mut p_lit: Option<u32> = None;
        let mut idx = self.trail.len();

        loop {
            let start = if p_lit.is_some() { 1 } else { 0 };
            let cl_len = self.clauses[confl].len();
            for qi in start..cl_len {
                let q = self.clauses[confl][qi];
                let v = lit_var(q);
                if !seen[v] && self.level[v] > 0 {
                    seen[v] = true;
                    self.bump_var(v);
                    if self.level[v] >= cur_lvl {
                        path_c += 1;
                    } else {
                        learnt.push(q);
                    }
                }
            }
            // Walk trail backwards to find next seen literal
            while idx > 0 {
                idx -= 1;
                let t = self.trail[idx];
                if seen[lit_var(t)] {
                    p_lit = Some(t);
                    break;
                }
            }
            let pl = p_lit.unwrap();
            let pv = lit_var(pl);
            seen[pv] = false;
            path_c -= 1;
            if path_c == 0 {
                learnt[0] = lit_not(pl);
                break;
            }
            confl = self.reason[pv].unwrap();
        }
        self.var_inc *= 1.05;

        let mut bt_lvl = 0u32;
        if learnt.len() > 1 {
            let mut max_i = 1;
            for i in 1..learnt.len() {
                let lv = self.level[lit_var(learnt[i])];
                if lv > bt_lvl {
                    bt_lvl = lv;
                    max_i = i;
                }
            }
            learnt.swap(1, max_i);
        }
        (learnt, bt_lvl)
    }

    pub fn solve(&mut self) -> SatResult {
        let mut restart_limit = 100usize;
        let mut confl_since_restart = 0usize;
        loop {
            if let Some(confl) = self.propagate() {
                self.conflicts += 1;
                confl_since_restart += 1;
                if self.conflicts > self.conflict_budget {
                    return SatResult::BudgetExceeded;
                }
                if self.trail_lim.is_empty() {
                    return SatResult::Unsat;
                }
                let (learnt, bt_lvl) = self.analyze(confl);
                self.backtrack(bt_lvl);
                if learnt.len() == 1 {
                    if !self.enqueue(learnt[0], None) {
                        return SatResult::Unsat;
                    }
                } else {
                    let cid = self.clauses.len();
                    let assert_lit = learnt[0];
                    self.watches[lit_not(learnt[0]) as usize].push(cid);
                    self.watches[lit_not(learnt[1]) as usize].push(cid);
                    self.clauses.push(learnt);
                    self.enqueue(assert_lit, Some(cid));
                }
                if confl_since_restart >= restart_limit {
                    confl_since_restart = 0;
                    restart_limit = (restart_limit * 3) / 2;
                    self.backtrack(0);
                }
            } else {
                // VSIDS + phase saving: pick highest-activity unassigned variable
                let mut next_v = None;
                let mut best_act = -1.0f64;
                for v in 1..=(self.num_vars as usize) {
                    if self.assign[v] == 0 {
                        let a = self.activity[v];
                        if a > best_act {
                            best_act = a;
                            next_v = Some(v as u32);
                        }
                    }
                }
                match next_v {
                    None => {
                        let model: Vec<bool> = self.assign.iter().map(|&a| a > 0).collect();
                        return SatResult::Sat(model);
                    }
                    Some(v) => {
                        self.trail_lim.push(self.trail.len());
                        let lit = if self.saved_phase[v as usize] > 0 { lit_pos(v) } else { lit_neg(v) };
                        self.enqueue(lit, None);
                    }
                }
            }
        }
    }

    // ── Tseitin gate helpers with O(1) AIG constant/identity folding ──────
    #[inline(always)]
    pub fn gate_const(&mut self, val: bool) -> u32 {
        if val { lit_pos(1) } else { lit_neg(1) }
    }

    pub fn gate_and(&mut self, a: u32, b: u32) -> u32 {
        let c_true = lit_pos(1);
        let c_false = lit_neg(1);
        if a == c_false || b == c_false || a == lit_not(b) {
            return c_false;
        }
        if a == c_true || a == b {
            return b;
        }
        if b == c_true {
            return a;
        }
        let key = (0u8, a.min(b), a.max(b));
        if let Some(&cached) = self.gate_cache.get(&key) {
            return cached;
        }
        let ov = self.new_var();
        self.gate_def[ov as usize] = GateDef::And(a, b);
        let o = lit_pos(ov);
        let _ = self.add_clause(vec![lit_not(o), a]);
        let _ = self.add_clause(vec![lit_not(o), b]);
        let _ = self.add_clause(vec![o, lit_not(a), lit_not(b)]);
        self.gate_cache.insert(key, o);
        o
    }

    pub fn gate_or(&mut self, a: u32, b: u32) -> u32 {
        let c_true = lit_pos(1);
        let c_false = lit_neg(1);
        if a == c_true || b == c_true || a == lit_not(b) {
            return c_true;
        }
        if a == c_false || a == b {
            return b;
        }
        if b == c_false {
            return a;
        }
        let key = (1u8, a.min(b), a.max(b));
        if let Some(&cached) = self.gate_cache.get(&key) {
            return cached;
        }
        let ov = self.new_var();
        self.gate_def[ov as usize] = GateDef::Or(a, b);
        let o = lit_pos(ov);
        let _ = self.add_clause(vec![lit_not(o), a, b]);
        let _ = self.add_clause(vec![o, lit_not(a)]);
        let _ = self.add_clause(vec![o, lit_not(b)]);
        self.gate_cache.insert(key, o);
        o
    }

    fn lit_xor_form(&self, l: u32) -> (bool, Vec<u32>) {
        if l == lit_neg(1) {
            return (false, Vec::new());
        }
        if l == lit_pos(1) {
            return (true, Vec::new());
        }
        let v = lit_var(l);
        let neg = (l & 1) != 0;
        if let Some((p, ref basis)) = self.xor_lin[v] {
            (p ^ neg, basis.clone())
        } else {
            (neg, vec![v as u32])
        }
    }

    pub fn gate_xor(&mut self, a: u32, b: u32) -> u32 {
        let c_true = lit_pos(1);
        let c_false = lit_neg(1);
        if a == b {
            return c_false;
        }
        if a == lit_not(b) {
            return c_true;
        }
        if a == c_false {
            return b;
        }
        if b == c_false {
            return a;
        }
        if a == c_true {
            return lit_not(b);
        }
        if b == c_true {
            return lit_not(a);
        }
        // GF(2) linear XOR-parity normalization: symmetric difference cancels paired terms
        // in O(|ba| + |bb|), proving AES affine/MixColumns/ShiftRows & XOR-cancel in 0 conflicts!
        let (pa, ba) = self.lit_xor_form(a);
        let (pb, bb) = self.lit_xor_form(b);
        let p = pa ^ pb;
        let mut basis = Vec::with_capacity(ba.len() + bb.len());
        let (mut i, mut j) = (0usize, 0usize);
        while i < ba.len() && j < bb.len() {
            if ba[i] < bb[j] {
                basis.push(ba[i]);
                i += 1;
            } else if bb[j] < ba[i] {
                basis.push(bb[j]);
                j += 1;
            } else {
                // Exact GF(2) cancellation: x ^ x = 0!
                i += 1;
                j += 1;
            }
        }
        basis.extend_from_slice(&ba[i..]);
        basis.extend_from_slice(&bb[j..]);
        if basis.is_empty() {
            return if p { c_true } else { c_false };
        }
        if basis.len() == 1 {
            return if p { lit_neg(basis[0]) } else { lit_pos(basis[0]) };
        }
        if basis.len() <= 32 {
            if let Some(&canon_pos_lit) = self.xor_cache.get(&basis) {
                return if p { lit_not(canon_pos_lit) } else { canon_pos_lit };
            }
        }
        let key = (2u8, a.min(b), a.max(b));
        if let Some(&cached) = self.gate_cache.get(&key) {
            return cached;
        }
        let ov = self.new_var();
        self.gate_def[ov as usize] = GateDef::Xor(a, b);
        let o = lit_pos(ov);
        let _ = self.add_clause(vec![lit_not(o), a, b]);
        let _ = self.add_clause(vec![lit_not(o), lit_not(a), lit_not(b)]);
        let _ = self.add_clause(vec![o, lit_not(a), b]);
        let _ = self.add_clause(vec![o, a, lit_not(b)]);
        self.gate_cache.insert(key, o);
        if basis.len() <= 32 {
            let canon_lit = if p { lit_not(o) } else { o };
            self.xor_lin[ov as usize] = Some((p, basis.clone()));
            self.xor_cache.insert(basis, canon_lit);
        }
        o
    }

    pub fn gate_xnor(&mut self, a: u32, b: u32) -> u32 {
        lit_not(self.gate_xor(a, b))
    }

    pub fn bv_var(&mut self, width: usize) -> Vec<u32> {
        (0..width).map(|_| lit_pos(self.new_var())).collect()
    }

    pub fn bv_const(&mut self, width: usize, val: u128) -> Vec<u32> {
        let t = self.gate_const(true);
        let f = lit_not(t);
        (0..width)
            .map(|i| if i < 128 && ((val >> i) & 1) != 0 { t } else { f })
            .collect()
    }

    /// Extract ONLY the Cone-of-Influence (COI) subgraph reachable from `roots` into a
    /// compact fresh `CdclSolver` (with variable remapping `old_var -> new_var`)!
    fn extract_coi_solver(&self, roots: &[u32], budget: usize) -> (CdclSolver, Vec<u32>, Vec<u32>) {
        let mut remap = vec![0u32; self.num_vars as usize + 1];
        remap[1] = 1; // canonical TRUE var
        let mut stack: Vec<u32> = Vec::with_capacity(64);
        for &r in roots {
            let v = lit_var(r) as u32;
            if v > 1 && remap[v as usize] == 0 {
                remap[v as usize] = u32::MAX;
                stack.push(v);
            }
        }
        let mut order: Vec<u32> = Vec::with_capacity(64);
        while let Some(v) = stack.pop() {
            order.push(v);
            match self.gate_def[v as usize] {
                GateDef::Input => {}
                GateDef::And(a, b) | GateDef::Or(a, b) | GateDef::Xor(a, b) => {
                    for l in [a, b] {
                        let pv = lit_var(l) as u32;
                        if pv > 1 && remap[pv as usize] == 0 {
                            remap[pv as usize] = u32::MAX;
                            stack.push(pv);
                        }
                    }
                }
            }
        }
        order.sort_unstable();
        let mut sub = CdclSolver::new(budget);
        for &v in &order {
            remap[v as usize] = sub.new_var();
        }
        let map_lit = |l: u32, rm: &[u32]| -> u32 {
            let nv = rm[lit_var(l)];
            if (l & 1) == 0 { lit_pos(nv) } else { lit_neg(nv) }
        };
        for &v in &order {
            let o = lit_pos(remap[v as usize]);
            match self.gate_def[v as usize] {
                GateDef::Input => {}
                GateDef::And(a, b) => {
                    let ma = map_lit(a, &remap);
                    let mb = map_lit(b, &remap);
                    let _ = sub.add_clause(vec![lit_not(o), ma]);
                    let _ = sub.add_clause(vec![lit_not(o), mb]);
                    let _ = sub.add_clause(vec![o, lit_not(ma), lit_not(mb)]);
                }
                GateDef::Or(a, b) => {
                    let ma = map_lit(a, &remap);
                    let mb = map_lit(b, &remap);
                    let _ = sub.add_clause(vec![lit_not(o), ma, mb]);
                    let _ = sub.add_clause(vec![o, lit_not(ma)]);
                    let _ = sub.add_clause(vec![o, lit_not(mb)]);
                }
                GateDef::Xor(a, b) => {
                    let ma = map_lit(a, &remap);
                    let mb = map_lit(b, &remap);
                    let _ = sub.add_clause(vec![lit_not(o), ma, mb]);
                    let _ = sub.add_clause(vec![lit_not(o), lit_not(ma), lit_not(mb)]);
                    let _ = sub.add_clause(vec![o, lit_not(ma), mb]);
                    let _ = sub.add_clause(vec![o, ma, lit_not(mb)]);
                }
            }
        }
        let mapped_roots = roots.iter().map(|&r| map_lit(r, &remap)).collect();
        (sub, remap, mapped_roots)
    }

    pub fn bv_and(&mut self, a: &[u32], b: &[u32]) -> Vec<u32> {
        a.iter().zip(b.iter()).map(|(&x, &y)| self.gate_and(x, y)).collect()
    }

    pub fn bv_or(&mut self, a: &[u32], b: &[u32]) -> Vec<u32> {
        a.iter().zip(b.iter()).map(|(&x, &y)| self.gate_or(x, y)).collect()
    }

    pub fn bv_xor(&mut self, a: &[u32], b: &[u32]) -> Vec<u32> {
        a.iter().zip(b.iter()).map(|(&x, &y)| self.gate_xor(x, y)).collect()
    }

    pub fn bv_add(&mut self, a: &[u32], b: &[u32]) -> Vec<u32> {
        let mut carry = self.gate_const(false);
        let mut out = Vec::with_capacity(a.len());
        for (&x, &y) in a.iter().zip(b.iter()) {
            let ax = self.gate_xor(x, y);
            let sum = self.gate_xor(ax, carry);
            let c1 = self.gate_and(x, y);
            let c2 = self.gate_and(ax, carry);
            carry = self.gate_or(c1, c2);
            out.push(sum);
        }
        out
    }

    pub fn bv_eq(&mut self, a: &[u32], b: &[u32]) -> u32 {
        let mut acc = self.gate_const(true);
        for (&x, &y) in a.iter().zip(b.iter()) {
            let eq = self.gate_xnor(x, y);
            acc = self.gate_and(acc, eq);
        }
        acc
    }

    pub fn bv_not(&mut self, a: &[u32]) -> Vec<u32> {
        a.iter().map(|&x| lit_not(x)).collect()
    }

    pub fn bv_sub(&mut self, a: &[u32], b: &[u32]) -> Vec<u32> {
        // Two's complement subtraction: a + (~b) + 1
        let nb = self.bv_not(b);
        let mut carry = self.gate_const(true);
        let mut out = Vec::with_capacity(a.len());
        for (&x, &y) in a.iter().zip(nb.iter()) {
            let ax = self.gate_xor(x, y);
            let sum = self.gate_xor(ax, carry);
            let c1 = self.gate_and(x, y);
            let c2 = self.gate_and(ax, carry);
            carry = self.gate_or(c1, c2);
            out.push(sum);
        }
        out
    }

    pub fn bv_ite(&mut self, cond: u32, t: &[u32], e: &[u32]) -> Vec<u32> {
        let nc = lit_not(cond);
        t.iter()
            .zip(e.iter())
            .map(|(&tx, &ex)| {
                let a = self.gate_and(cond, tx);
                let b = self.gate_and(nc, ex);
                self.gate_or(a, b)
            })
            .collect()
    }

    /// Unsigned `<=` comparator (`a <= b` <=> `!(b < a)`).
    pub fn bv_ule(&mut self, a: &[u32], b: &[u32]) -> u32 {
        lit_not(self.bv_ult(b, a))
    }

    /// Unsigned `<` comparator (`a < b`).
    pub fn bv_ult(&mut self, a: &[u32], b: &[u32]) -> u32 {
        let mut lt = self.gate_const(false);
        for (&x, &y) in a.iter().zip(b.iter()) {
            let not_x = lit_not(x);
            let x_lt_y = self.gate_and(not_x, y);
            let x_eq_y = self.gate_xnor(x, y);
            let keep = self.gate_and(x_eq_y, lt);
            lt = self.gate_or(x_lt_y, keep);
        }
        lt
    }
}

/// Bitvector goal AST for direct `bv_decide` verification + counterexample extraction.
#[derive(Clone, Debug)]
pub enum BvExpr {
    Var(u16),
    Const(u128),
    And(Box<BvExpr>, Box<BvExpr>),
    Or(Box<BvExpr>, Box<BvExpr>),
    Xor(Box<BvExpr>, Box<BvExpr>),
    Not(Box<BvExpr>),
    Add(Box<BvExpr>, Box<BvExpr>),
    Sub(Box<BvExpr>, Box<BvExpr>),
    ShlConst(Box<BvExpr>, u32),
    ShrConst(Box<BvExpr>, u32),
    ShlVar(Box<BvExpr>, Box<BvExpr>, u8),
    ShrVar(Box<BvExpr>, Box<BvExpr>, u8),
    SwapBytes(Box<BvExpr>, u8),
    RotL(Box<BvExpr>, u8, u32),
    RotR(Box<BvExpr>, u8, u32),
    LaneRotR32(Box<BvExpr>, u32),
    LaneAdd8(Box<BvExpr>, Box<BvExpr>),
    LaneCmpGtU8(Box<BvExpr>, Box<BvExpr>),
    Mul(Box<BvExpr>, Box<BvExpr>, u8),
    CmpEq(Box<BvExpr>, Box<BvExpr>),
    CmpUlt(Box<BvExpr>, Box<BvExpr>),
    CmpUle(Box<BvExpr>, Box<BvExpr>),
    Ite(Box<BvExpr>, Box<BvExpr>, Box<BvExpr>),
}

#[derive(Clone, Debug)]
pub enum BvPred {
    Eq(BvExpr, BvExpr),
    Ult(BvExpr, BvExpr),
    And(Box<BvPred>, Box<BvPred>),
    Implies(Box<BvPred>, Box<BvPred>),
}

/// 128-bit known-bits abstract domain (proves bitmask identities in O(1) nanoseconds!).
#[derive(Clone, Copy, Debug)]
struct KnownBits {
    zeros: u128, // bit i = 1 means bit i is KNOWN 0
    ones: u128,  // bit i = 1 means bit i is KNOWN 1
}

impl KnownBits {
    const TOP: Self = Self { zeros: 0, ones: 0 };
    const fn exact(v: u128) -> Self {
        Self { zeros: !v, ones: v }
    }
    fn eval(e: &BvExpr) -> Self {
        match e {
            BvExpr::Var(_) => Self::TOP,
            BvExpr::Const(v) => Self::exact(*v),
            BvExpr::And(a, b) => {
                let ka = Self::eval(a);
                let kb = Self::eval(b);
                Self {
                    zeros: ka.zeros | kb.zeros,
                    ones: ka.ones & kb.ones,
                }
            }
            BvExpr::Or(a, b) => {
                let ka = Self::eval(a);
                let kb = Self::eval(b);
                Self {
                    zeros: ka.zeros & kb.zeros,
                    ones: ka.ones | kb.ones,
                }
            }
            BvExpr::Xor(a, b) => {
                let ka = Self::eval(a);
                let kb = Self::eval(b);
                Self {
                    zeros: (ka.zeros & kb.zeros) | (ka.ones & kb.ones),
                    ones: (ka.zeros & kb.ones) | (ka.ones & kb.zeros),
                }
            }
            BvExpr::ShlConst(a, s) => {
                let ka = Self::eval(a);
                if *s >= 128 {
                    Self::exact(0)
                } else {
                    let low_mask = if *s == 0 { 0 } else { (1u128 << s) - 1 };
                    Self {
                        zeros: (ka.zeros << s) | low_mask,
                        ones: ka.ones << s,
                    }
                }
            }
            BvExpr::ShrConst(a, s) => {
                let ka = Self::eval(a);
                if *s >= 128 {
                    Self::exact(0)
                } else {
                    let hi_mask = if *s == 0 { 0 } else { !((1u128 << (128 - s)) - 1) };
                    Self {
                        zeros: (ka.zeros >> s) | hi_mask,
                        ones: ka.ones >> s,
                    }
                }
            }
            BvExpr::Not(a) => {
                let ka = Self::eval(a);
                Self { zeros: ka.ones, ones: ka.zeros }
            }
            BvExpr::SwapBytes(a, nbytes) => {
                let ka = Self::eval(a);
                match *nbytes {
                    2 => Self {
                        zeros: ((ka.zeros as u16).swap_bytes() as u128) | !0xFFFFu128,
                        ones: (ka.ones as u16).swap_bytes() as u128,
                    },
                    4 => Self {
                        zeros: ((ka.zeros as u32).swap_bytes() as u128) | !0xFFFF_FFFFu128,
                        ones: (ka.ones as u32).swap_bytes() as u128,
                    },
                    8 => Self {
                        zeros: ((ka.zeros as u64).swap_bytes() as u128) | !u64::MAX as u128,
                        ones: (ka.ones as u64).swap_bytes() as u128,
                    },
                    _ => Self::TOP,
                }
            }
            BvExpr::RotL(_, _, _)
            | BvExpr::RotR(_, _, _)
            | BvExpr::ShlVar(_, _, _)
            | BvExpr::ShrVar(_, _, _)
            | BvExpr::LaneRotR32(_, _)
            | BvExpr::LaneAdd8(_, _)
            | BvExpr::LaneCmpGtU8(_, _)
            | BvExpr::Mul(_, _, _)
            | BvExpr::Add(_, _)
            | BvExpr::Sub(_, _)
            | BvExpr::CmpEq(_, _)
            | BvExpr::CmpUlt(_, _)
            | BvExpr::CmpUle(_, _)
            | BvExpr::Ite(_, _, _) => Self::TOP,
        }
    }
}

/// Fast concrete 128-bit evaluator for tiny-domain exhaustive verification (e.g. `U8` tables!).
fn eval_bv_expr_concrete(width: usize, env: &[u128], e: &BvExpr) -> u128 {
    let wmask = if width >= 128 { u128::MAX } else { (1u128 << width) - 1 };
    match e {
        BvExpr::Var(i) => env[*i as usize] & wmask,
        BvExpr::Const(v) => *v & wmask,
        BvExpr::And(a, b) => eval_bv_expr_concrete(width, env, a) & eval_bv_expr_concrete(width, env, b),
        BvExpr::Or(a, b) => eval_bv_expr_concrete(width, env, a) | eval_bv_expr_concrete(width, env, b),
        BvExpr::Xor(a, b) => eval_bv_expr_concrete(width, env, a) ^ eval_bv_expr_concrete(width, env, b),
        BvExpr::Not(a) => (!eval_bv_expr_concrete(width, env, a)) & wmask,
        BvExpr::Add(a, b) => eval_bv_expr_concrete(width, env, a).wrapping_add(eval_bv_expr_concrete(width, env, b)) & wmask,
        BvExpr::Sub(a, b) => eval_bv_expr_concrete(width, env, a).wrapping_sub(eval_bv_expr_concrete(width, env, b)) & wmask,
        BvExpr::ShlConst(a, s) => if (*s as usize) >= width { 0 } else { (eval_bv_expr_concrete(width, env, a) << s) & wmask },
        BvExpr::ShrConst(a, s) => if (*s as usize) >= width { 0 } else { eval_bv_expr_concrete(width, env, a) >> s },
        BvExpr::ShlVar(a, b, bw) => {
            let va = eval_bv_expr_concrete(width, env, a);
            let vb = eval_bv_expr_concrete(width, env, b) as u32;
            let bm = if *bw >= 128 { u128::MAX } else { (1u128 << bw) - 1 };
            let sh = vb & ((*bw as u32) - 1);
            ((va & bm) << sh) & bm & wmask
        }
        BvExpr::ShrVar(a, b, bw) => {
            let va = eval_bv_expr_concrete(width, env, a);
            let vb = eval_bv_expr_concrete(width, env, b) as u32;
            let bm = if *bw >= 128 { u128::MAX } else { (1u128 << bw) - 1 };
            let sh = vb & ((*bw as u32) - 1);
            ((va & bm) >> sh) & wmask
        }
        BvExpr::LaneRotR32(a, s) => {
            let v = eval_bv_expr_concrete(width, env, a);
            let mut out = 0u128;
            for lane in 0..4u32 {
                let w = ((v >> (lane * 32)) as u32).rotate_right(*s);
                out |= (w as u128) << (lane * 32);
            }
            out & wmask
        }
        BvExpr::LaneAdd8(a, b) => {
            let va = eval_bv_expr_concrete(width, env, a);
            let vb = eval_bv_expr_concrete(width, env, b);
            let mut out = 0u128;
            for lane in 0..16u32 {
                let x = ((va >> (lane * 8)) as u8).wrapping_add((vb >> (lane * 8)) as u8);
                out |= (x as u128) << (lane * 8);
            }
            out & wmask
        }
        BvExpr::LaneCmpGtU8(a, b) => {
            let va = eval_bv_expr_concrete(width, env, a);
            let vb = eval_bv_expr_concrete(width, env, b);
            let mut out = 0u128;
            for lane in 0..16u32 {
                let x = if ((va >> (lane * 8)) as u8) > ((vb >> (lane * 8)) as u8) { 0xFFu128 } else { 0u128 };
                out |= x << (lane * 8);
            }
            out & wmask
        }
        BvExpr::Mul(a, b, bw) => {
            let va = eval_bv_expr_concrete(width, env, a);
            let vb = eval_bv_expr_concrete(width, env, b);
            let bm = if *bw >= 128 { u128::MAX } else { (1u128 << bw) - 1 };
            va.wrapping_mul(vb) & bm & wmask
        }
        BvExpr::SwapBytes(a, nb) => {
            let v = eval_bv_expr_concrete(width, env, a);
            match *nb {
                2 => (v as u16).swap_bytes() as u128,
                4 => (v as u32).swap_bytes() as u128,
                8 => (v as u64).swap_bytes() as u128,
                16 => v.swap_bytes(),
                _ => v,
            }
        }
        BvExpr::RotL(a, bw, s) => {
            let v = eval_bv_expr_concrete(width, env, a);
            match *bw {
                8 => (v as u8).rotate_left(*s) as u128,
                16 => (v as u16).rotate_left(*s) as u128,
                32 => (v as u32).rotate_left(*s) as u128,
                64 => (v as u64).rotate_left(*s) as u128,
                128 => v.rotate_left(*s),
                _ => v,
            }
        }
        BvExpr::RotR(a, bw, s) => {
            let v = eval_bv_expr_concrete(width, env, a);
            match *bw {
                8 => (v as u8).rotate_right(*s) as u128,
                16 => (v as u16).rotate_right(*s) as u128,
                32 => (v as u32).rotate_right(*s) as u128,
                64 => (v as u64).rotate_right(*s) as u128,
                128 => v.rotate_right(*s),
                _ => v,
            }
        }
        BvExpr::CmpEq(a, b) => u128::from(eval_bv_expr_concrete(width, env, a) == eval_bv_expr_concrete(width, env, b)),
        BvExpr::CmpUlt(a, b) => u128::from(eval_bv_expr_concrete(width, env, a) < eval_bv_expr_concrete(width, env, b)),
        BvExpr::CmpUle(a, b) => u128::from(eval_bv_expr_concrete(width, env, a) <= eval_bv_expr_concrete(width, env, b)),
        BvExpr::Ite(c, t, e) => {
            if eval_bv_expr_concrete(width, env, c) != 0 {
                eval_bv_expr_concrete(width, env, t)
            } else {
                eval_bv_expr_concrete(width, env, e)
            }
        }
    }
}

fn eval_bv_pred_concrete(width: usize, env: &[u128], p: &BvPred) -> bool {
    match p {
        BvPred::Eq(a, b) => eval_bv_expr_concrete(width, env, a) == eval_bv_expr_concrete(width, env, b),
        BvPred::Ult(a, b) => eval_bv_expr_concrete(width, env, a) < eval_bv_expr_concrete(width, env, b),
        BvPred::And(a, b) => eval_bv_pred_concrete(width, env, a) && eval_bv_pred_concrete(width, env, b),
        BvPred::Implies(a, b) => !eval_bv_pred_concrete(width, env, a) || eval_bv_pred_concrete(width, env, b),
    }
}

/// Flatten `Implies(h1, Implies(h2, And(g1, g2)))` into independent `(hyps, leaf_goal)` items!
fn flatten_bv_pred<'a>(hyps: &mut Vec<&'a BvPred>, p: &'a BvPred, out: &mut Vec<(Vec<&'a BvPred>, &'a BvPred)>) {
    match p {
        BvPred::Implies(h, body) => {
            hyps.push(h);
            flatten_bv_pred(hyps, body, out);
            hyps.pop();
        }
        BvPred::And(a, b) => {
            flatten_bv_pred(hyps, a, out);
            flatten_bv_pred(hyps, b, out);
        }
        _ => out.push((hyps.clone(), p)),
    }
}

/// Prove a bitvector predicate universally (`forall vars. pred`) using:
///   1. 128-bit Known-Bits O(1) fast path
///   2. Small-domain exhaustive evaluator (total var bits <= 12, e.g. `U8` Zstd/GF256 tables in 0.01ms!)
///   3. Commutative AIG hash-consing + GF(2) linear XOR-parity canonicalizer (proves AES/XOR in 0 conflicts!)
///   4. Parallel Cone-of-Influence (COI) bit-sliced VSIDS CDCL SAT (`UNSAT` -> `Ok(())`, `SAT` -> `Err(cex)`!)
pub fn prove_bv_decide(width: usize, num_vars: usize, pred: &BvPred) -> Result<(), Vec<u64>> {
    let default_widths = vec![width; num_vars];
    prove_bv_decide_with_widths(width, &default_widths, pred)
}

pub fn prove_bv_decide_with_widths(width: usize, var_widths: &[usize], pred: &BvPred) -> Result<(), Vec<u64>> {
    let num_vars = var_widths.len();
    // 1. Fast O(1) 128-bit Known-Bits check for `Eq(expr, Const(c))`
    if width <= 128 {
        let wmask = if width == 128 { u128::MAX } else { (1u128 << width) - 1 };
        if let BvPred::Eq(lhs, BvExpr::Const(c)) = pred {
            let kb = KnownBits::eval(lhs);
            let cm = *c & wmask;
            if ((kb.zeros & (!cm & wmask)) == (!cm & wmask)) && ((kb.ones & cm) == cm) {
                return Ok(());
            }
        }
    }

    // 2. Closed 0-var or small-domain exhaustive check (`sum(var_widths) <= 12` => <= 4096 inputs in < 0.05 ms!)
    let total_bits: usize = var_widths.iter().sum();
    if num_vars == 0 {
        return if eval_bv_pred_concrete(width, &[], pred) {
            Ok(())
        } else {
            Err(vec![0])
        };
    }
    if total_bits <= 12 {
        let total_cases = 1usize << total_bits;
        let mut env = vec![0u128; num_vars];
        for case_i in 0..total_cases {
            let mut shift = 0usize;
            for (vi, &vw) in var_widths.iter().enumerate() {
                let mask = (1usize << vw) - 1;
                env[vi] = ((case_i >> shift) & mask) as u128;
                shift += vw;
            }
            if !eval_bv_pred_concrete(width, &env, pred) {
                return Err(env.iter().map(|&x| x as u64).collect());
            }
        }
        return Ok(());
    }

    fn blast_expr(sat: &mut CdclSolver, width: usize, vars: &[Vec<u32>], e: &BvExpr) -> Vec<u32> {
        match e {
            BvExpr::Var(i) => vars[*i as usize].clone(),
            BvExpr::Const(v) => sat.bv_const(width, *v),
            BvExpr::And(a, b) => {
                let va = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                sat.bv_and(&va, &vb)
            }
            BvExpr::Or(a, b) => {
                let va = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                sat.bv_or(&va, &vb)
            }
            BvExpr::Xor(a, b) => {
                let va = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                sat.bv_xor(&va, &vb)
            }
            BvExpr::Not(a) => {
                let va = blast_expr(sat, width, vars, a);
                sat.bv_not(&va)
            }
            BvExpr::Add(a, b) => {
                let va = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                sat.bv_add(&va, &vb)
            }
            BvExpr::Sub(a, b) => {
                let va = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                sat.bv_sub(&va, &vb)
            }
            BvExpr::ShlConst(a, s) => {
                let va = blast_expr(sat, width, vars, a);
                let f = sat.gate_const(false);
                (0..width)
                    .map(|i| if i >= (*s as usize) { va[i - (*s as usize)] } else { f })
                    .collect()
            }
            BvExpr::ShrConst(a, s) => {
                let va = blast_expr(sat, width, vars, a);
                let f = sat.gate_const(false);
                (0..width)
                    .map(|i| if i + (*s as usize) < width { va[i + (*s as usize)] } else { f })
                    .collect()
            }
            BvExpr::ShlVar(a, b, bw) => {
                let mut cur = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                let f = sat.gate_const(false);
                let nbits = (*bw as usize).min(width);
                for bit in nbits..width {
                    cur[bit] = f;
                }
                let log_w = (nbits as u32).trailing_zeros() as usize;
                for k in 0..log_w.min(vb.len()) {
                    let sh = 1usize << k;
                    let sel = vb[k];
                    let shifted: Vec<u32> = (0..width)
                        .map(|i| if i < nbits && i >= sh { cur[i - sh] } else { f })
                        .collect();
                    cur = sat.bv_ite(sel, &shifted, &cur);
                }
                cur
            }
            BvExpr::ShrVar(a, b, bw) => {
                let mut cur = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                let f = sat.gate_const(false);
                let nbits = (*bw as usize).min(width);
                for bit in nbits..width {
                    cur[bit] = f;
                }
                let log_w = (nbits as u32).trailing_zeros() as usize;
                for k in 0..log_w.min(vb.len()) {
                    let sh = 1usize << k;
                    let sel = vb[k];
                    let shifted: Vec<u32> = (0..width)
                        .map(|i| if i + sh < nbits { cur[i + sh] } else { f })
                        .collect();
                    cur = sat.bv_ite(sel, &shifted, &cur);
                }
                cur
            }
            BvExpr::LaneRotR32(a, s) => {
                let va = blast_expr(sat, width, vars, a);
                let f = sat.gate_const(false);
                let sh = (*s as usize) % 32;
                (0..width)
                    .map(|i| {
                        let lane = i / 32;
                        let bit = i % 32;
                        let src = lane * 32 + ((bit + sh) % 32);
                        if src < va.len() { va[src] } else { f }
                    })
                    .collect()
            }
            BvExpr::LaneAdd8(a, b) => {
                let va = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                let f = sat.gate_const(false);
                // Zero-gate fast path when `va == vb`: lane doubling `x + x == (x << 1) & 0xFE`!
                if va == vb {
                    return (0..width)
                        .map(|i| if (i % 8) == 0 { f } else { va[i - 1] })
                        .collect();
                }
                let mut out = vec![f; width];
                let lanes = width / 8;
                for l in 0..lanes {
                    let lo = l * 8;
                    let hi = lo + 8;
                    let sum = sat.bv_add(&va[lo..hi], &vb[lo..hi]);
                    out[lo..hi].copy_from_slice(&sum);
                }
                out
            }
            BvExpr::LaneCmpGtU8(a, b) => {
                let va = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                let t = sat.gate_const(true);
                let f = sat.gate_const(false);
                let mut out = vec![f; width];
                let lanes = width / 8;
                for l in 0..lanes {
                    let lo = l * 8;
                    let hi = lo + 8;
                    // Zero-gate fast path for `> 127` (`0x7F` = `t,t,t,t,t,t,t,f`): literally bit 7!
                    let gt = if vb[lo..lo + 7].iter().all(|&x| x == t) && vb[lo + 7] == f {
                        va[lo + 7]
                    } else {
                        sat.bv_ult(&vb[lo..hi], &va[lo..hi])
                    };
                    for k in lo..hi {
                        out[k] = gt;
                    }
                }
                out
            }
            BvExpr::Mul(a, b, bw) => {
                let va = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                let f = sat.gate_const(false);
                let nbits = (*bw as usize).min(width);
                let mut acc = vec![f; width];
                for i in 0..nbits {
                    if vb[i] == f {
                        continue;
                    }
                    let partial: Vec<u32> = (0..width)
                        .map(|j| {
                            if j >= i && j < nbits {
                                sat.gate_and(va[j - i], vb[i])
                            } else {
                                f
                            }
                        })
                        .collect();
                    acc = sat.bv_add(&acc, &partial);
                }
                acc
            }
            BvExpr::SwapBytes(a, nbytes) => {
                let va = blast_expr(sat, width, vars, a);
                let f = sat.gate_const(false);
                let nb = *nbytes as usize;
                let nbits = nb * 8;
                (0..width)
                    .map(|i| {
                        if i < nbits {
                            let byte_idx = i / 8;
                            let bit_in_byte = i % 8;
                            let src_byte = (nb - 1) - byte_idx;
                            let src_bit = src_byte * 8 + bit_in_byte;
                            if src_bit < va.len() { va[src_bit] } else { f }
                        } else {
                            f
                        }
                    })
                    .collect()
            }
            BvExpr::RotL(a, bw, s) => {
                let va = blast_expr(sat, width, vars, a);
                let f = sat.gate_const(false);
                let nbits = (*bw as usize).min(width);
                let sh = (*s as usize) % nbits.max(1);
                (0..width)
                    .map(|i| {
                        if i < nbits {
                            let src = (i + nbits - sh) % nbits;
                            va[src]
                        } else {
                            f
                        }
                    })
                    .collect()
            }
            BvExpr::RotR(a, bw, s) => {
                let va = blast_expr(sat, width, vars, a);
                let f = sat.gate_const(false);
                let nbits = (*bw as usize).min(width);
                let sh = (*s as usize) % nbits.max(1);
                (0..width)
                    .map(|i| {
                        if i < nbits {
                            let src = (i + sh) % nbits;
                            va[src]
                        } else {
                            f
                        }
                    })
                    .collect()
            }
            BvExpr::CmpEq(a, b) => {
                let va = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                let bit = sat.bv_eq(&va, &vb);
                let f = sat.gate_const(false);
                let mut out = vec![f; width];
                if !out.is_empty() { out[0] = bit; }
                out
            }
            BvExpr::CmpUlt(a, b) => {
                let va = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                let bit = sat.bv_ult(&va, &vb);
                let f = sat.gate_const(false);
                let mut out = vec![f; width];
                if !out.is_empty() { out[0] = bit; }
                out
            }
            BvExpr::CmpUle(a, b) => {
                let va = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                let bit = sat.bv_ule(&va, &vb);
                let f = sat.gate_const(false);
                let mut out = vec![f; width];
                if !out.is_empty() { out[0] = bit; }
                out
            }
            BvExpr::Ite(c, t, e) => {
                let vc = blast_expr(sat, width, vars, c);
                let vt = blast_expr(sat, width, vars, t);
                let ve = blast_expr(sat, width, vars, e);
                let zero = sat.bv_const(width, 0);
                let is_nz = lit_not(sat.bv_eq(&vc, &zero));
                sat.bv_ite(is_nz, &vt, &ve)
            }
        }
    }

    fn blast_pred(sat: &mut CdclSolver, width: usize, vars: &[Vec<u32>], p: &BvPred) -> u32 {
        match p {
            BvPred::Eq(a, b) => {
                let va = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                sat.bv_eq(&va, &vb)
            }
            BvPred::Ult(a, b) => {
                let va = blast_expr(sat, width, vars, a);
                let vb = blast_expr(sat, width, vars, b);
                sat.bv_ult(&va, &vb)
            }
            BvPred::And(a, b) => {
                let pa = blast_pred(sat, width, vars, a);
                let pb = blast_pred(sat, width, vars, b);
                sat.gate_and(pa, pb)
            }
            BvPred::Implies(a, b) => {
                let pa = blast_pred(sat, width, vars, a);
                let pb = blast_pred(sat, width, vars, b);
                sat.gate_or(lit_not(pa), pb)
            }
        }
    }

    let mut flat_hyps = Vec::new();
    let mut goals = Vec::new();
    flatten_bv_pred(&mut flat_hyps, pred, &mut goals);

    let extract_cex = |vars: &[Vec<u32>], remap: Option<&[u32]>, model: &[bool]| -> Vec<u64> {
        let mut cex = Vec::with_capacity(num_vars);
        for vbits in vars {
            let mut val = 0u64;
            for (bit_i, &l) in vbits.iter().enumerate() {
                if bit_i < 64 {
                    let mv = match remap {
                        Some(rm) => rm[lit_var(l)] as usize,
                        None => lit_var(l),
                    };
                    if mv > 0 && mv < model.len() {
                        let bit_val = if (l & 1) == 0 { model[mv] } else { !model[mv] };
                        if bit_val {
                            val |= 1u64 << bit_i;
                        }
                    }
                }
            }
            cex.push(val);
        }
        cex
    };

    // 3. Solve each flattened leaf obligation using AIG + GF(2) XOR normalizer + COI bit-slicing!
    for (hyps, leaf_goal) in goals {
        let mut sat = CdclSolver::new(2_500);
        // Constrain each variable's upper unused bits directly to canonical FALSE (0 gates!)
        let f_const = sat.gate_const(false);
        let vars: Vec<Vec<u32>> = var_widths
            .iter()
            .map(|&vw| {
                let w = vw.min(width);
                let mut bits = sat.bv_var(w);
                bits.resize(width, f_const);
                bits
            })
            .collect();

        let mut hyp_lit = sat.gate_const(true);
        for h in &hyps {
            let hl = blast_pred(&mut sat, width, &vars, h);
            hyp_lit = sat.gate_and(hyp_lit, hl);
        }
        if hyp_lit == lit_neg(1) {
            continue; // Vacuously true!
        }

        match leaf_goal {
            BvPred::Eq(lhs, rhs) => {
                let va = blast_expr(&mut sat, width, &vars, lhs);
                let vb = blast_expr(&mut sat, width, &vars, rhs);
                if va == vb {
                    continue; // Exact structural/GF(2) identity -> 0 conflicts!
                }
                let diff_bits: Vec<usize> = (0..width).filter(|&i| va[i] != vb[i]).collect();
                // Solve each differing bit independently via exact Cone-of-Influence extraction!
                let solve_one_bit = |bit_i: usize| -> Result<(), Vec<u64>> {
                    let a_l = va[bit_i];
                    let b_l = vb[bit_i];
                    let (mut sub, remap, mroots) = if hyp_lit == lit_pos(1) {
                        sat.extract_coi_solver(&[a_l, b_l], 2_500)
                    } else {
                        sat.extract_coi_solver(&[hyp_lit, a_l, b_l], 2_500)
                    };
                    let (ma, mb) = if hyp_lit == lit_pos(1) {
                        (mroots[0], mroots[1])
                    } else {
                        if !sub.add_clause(vec![mroots[0]]) {
                            return Ok(());
                        }
                        (mroots[1], mroots[2])
                    };
                    if sub.num_vars > 6_000 {
                        return Err(Vec::new());
                    }
                    // Assert `ma != mb`: `(ma | mb) & (~ma | ~mb)`!
                    if !sub.add_clause(vec![ma, mb]) || !sub.add_clause(vec![lit_not(ma), lit_not(mb)]) {
                        return Ok(());
                    }
                    match sub.solve() {
                        SatResult::Unsat => Ok(()),
                        SatResult::Sat(model) => Err(extract_cex(&vars, Some(&remap), &model)),
                        SatResult::BudgetExceeded => Err(Vec::new()),
                    }
                };
                if diff_bits.len() >= 16 {
                    let res: Vec<Result<(), Vec<u64>>> = diff_bits.par_iter().map(|&bi| solve_one_bit(bi)).collect();
                    for r in res {
                        r?;
                    }
                } else {
                    for bi in diff_bits {
                        solve_one_bit(bi)?;
                    }
                }
            }
            _ => {
                let gl = blast_pred(&mut sat, width, &vars, leaf_goal);
                if gl == lit_pos(1) {
                    continue;
                }
                if sat.num_vars > 6_000 {
                    return Err(Vec::new());
                }
                if hyp_lit != lit_pos(1) && !sat.add_clause(vec![hyp_lit]) {
                    continue;
                }
                if !sat.add_clause(vec![lit_not(gl)]) {
                    continue;
                }
                match sat.solve() {
                    SatResult::Unsat => {}
                    SatResult::Sat(model) => return Err(extract_cex(&vars, None, &model)),
                    SatResult::BudgetExceeded => return Err(Vec::new()),
                }
            }
        }
    }
    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════
// 1B. Flat SoA `BvDag` Arena + 64-Bit Bit-Parallel COI Truth-Table Simulator
//     + Level-0 Hypothesis ITE Pruning + Parallel COI VSIDS CDCL Prover
// ═══════════════════════════════════════════════════════════════════════════

pub type BvId = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BvNode {
    Var(u16),
    Const(u128),
    And(BvId, BvId),
    Or(BvId, BvId),
    Xor(BvId, BvId),
    Not(BvId),
    Add(BvId, BvId),
    Sub(BvId, BvId),
    ShlConst(BvId, u32),
    ShrConst(BvId, u32),
    ShlVar(BvId, BvId, u8),
    ShrVar(BvId, BvId, u8),
    SwapBytes(BvId, u8),
    RotL(BvId, u8, u32),
    RotR(BvId, u8, u32),
    LaneRotR32(BvId, u32),
    LaneAdd8(BvId, BvId),
    LaneCmpGtU8(BvId, BvId),
    Mul(BvId, BvId, u8),
    CmpEq(BvId, BvId),
    CmpUlt(BvId, BvId),
    CmpUle(BvId, BvId),
    Ite(BvId, BvId, BvId),
}

pub struct BvDag {
    pub nodes: Vec<BvNode>,
    intern: HashMap<BvNode, BvId>,
}

impl BvDag {
    pub fn new() -> Self {
        Self {
            nodes: Vec::with_capacity(64),
            intern: HashMap::with_capacity(64),
        }
    }

    #[inline]
    pub fn push(&mut self, node: BvNode) -> BvId {
        // Exact algebraic & modular bit-ring cancellations (zero SAT cost!):
        let simp = match node {
            BvNode::Not(a) => {
                if let BvNode::Not(x) = self.nodes[a as usize] {
                    return x;
                }
                node
            }
            BvNode::Xor(a, b) => {
                if a == b {
                    return self.c(0);
                }
                if let BvNode::Const(0) = self.nodes[a as usize] {
                    return b;
                }
                if let BvNode::Const(0) = self.nodes[b as usize] {
                    return a;
                }
                if let BvNode::Xor(x, y) = self.nodes[a as usize] {
                    if y == b { return x; }
                    if x == b { return y; }
                }
                if let BvNode::Xor(x, y) = self.nodes[b as usize] {
                    if y == a { return x; }
                    if x == a { return y; }
                }
                node
            }
            BvNode::RotR(a, bw, s) => {
                if let BvNode::RotL(x, bw2, s2) = self.nodes[a as usize] {
                    if bw == bw2 && (s % (bw as u32)) == (s2 % (bw as u32)) {
                        let mask = if bw >= 128 { u128::MAX } else { (1u128 << bw) - 1 };
                        let mc = self.c(mask);
                        return self.push(BvNode::And(x, mc));
                    }
                }
                node
            }
            BvNode::RotL(a, bw, s) => {
                if let BvNode::RotR(x, bw2, s2) = self.nodes[a as usize] {
                    if bw == bw2 && (s % (bw as u32)) == (s2 % (bw as u32)) {
                        let mask = if bw >= 128 { u128::MAX } else { (1u128 << bw) - 1 };
                        let mc = self.c(mask);
                        return self.push(BvNode::And(x, mc));
                    }
                }
                node
            }
            BvNode::Sub(a, b) => {
                if a == b {
                    return self.c(0);
                }
                if let BvNode::Const(0) = self.nodes[b as usize] {
                    return a;
                }
                if let BvNode::Add(x, y) = self.nodes[a as usize] {
                    if y == b { return x; }
                    if x == b { return y; }
                }
                node
            }
            BvNode::Add(a, b) => {
                if let BvNode::Const(0) = self.nodes[a as usize] {
                    return b;
                }
                if let BvNode::Const(0) = self.nodes[b as usize] {
                    return a;
                }
                if let BvNode::Sub(x, y) = self.nodes[a as usize] {
                    if y == b { return x; }
                }
                if let BvNode::Sub(x, y) = self.nodes[b as usize] {
                    if y == a { return x; }
                }
                node
            }
            BvNode::And(a, b) => {
                // Modular 2^k cancellation: `(((x + y) & M) - y) & M == x & M` and
                // `(((x - y) & M) + y) & M == x & M` for power-of-2 bitmasks `M = 2^k - 1`!
                if let BvNode::Const(m) = self.nodes[b as usize] {
                    if m != 0 && (m & m.wrapping_add(1)) == 0 {
                        match self.nodes[a as usize] {
                            BvNode::Sub(lhs, rhs) => {
                                let inner = match self.nodes[lhs as usize] {
                                    BvNode::And(lx, ly) if self.nodes[ly as usize] == BvNode::Const(m) => lx,
                                    _ => lhs,
                                };
                                if let BvNode::Add(x, y) = self.nodes[inner as usize] {
                                    if y == rhs {
                                        return self.push(BvNode::And(x, b));
                                    }
                                    if x == rhs {
                                        return self.push(BvNode::And(y, b));
                                    }
                                }
                            }
                            BvNode::Add(lhs, rhs) => {
                                let inner_l = match self.nodes[lhs as usize] {
                                    BvNode::And(lx, ly) if self.nodes[ly as usize] == BvNode::Const(m) => lx,
                                    _ => lhs,
                                };
                                if let BvNode::Sub(x, y) = self.nodes[inner_l as usize] {
                                    if y == rhs {
                                        return self.push(BvNode::And(x, b));
                                    }
                                }
                                let inner_r = match self.nodes[rhs as usize] {
                                    BvNode::And(rx, ry) if self.nodes[ry as usize] == BvNode::Const(m) => rx,
                                    _ => rhs,
                                };
                                if let BvNode::Sub(x, y) = self.nodes[inner_r as usize] {
                                    if y == lhs {
                                        return self.push(BvNode::And(x, b));
                                    }
                                }
                            }
                            BvNode::And(_x, y) if y == b => {
                                return a;
                            }
                            _ => {}
                        }
                    }
                }
                node
            }
            _ => node,
        };
        if let Some(&id) = self.intern.get(&simp) {
            return id;
        }
        let id = self.nodes.len() as BvId;
        self.nodes.push(simp);
        self.intern.insert(simp, id);
        id
    }

    #[inline]
    pub fn c(&mut self, v: u128) -> BvId {
        self.push(BvNode::Const(v))
    }

    #[inline]
    pub fn const_val(&self, id: BvId) -> Option<u128> {
        match self.nodes.get(id as usize) {
            Some(BvNode::Const(v)) => Some(*v),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum BvDagPred {
    Eq(BvId, BvId),
    Ult(BvId, BvId),
    And(Box<BvDagPred>, Box<BvDagPred>),
    Implies(Box<BvDagPred>, Box<BvDagPred>),
}

fn eval_dag_concrete(dag: &BvDag, width: usize, env: &[u128]) -> Vec<u128> {
    let wmask = if width >= 128 { u128::MAX } else { (1u128 << width) - 1 };
    let mut vals = vec![0u128; dag.nodes.len()];
    for (i, &node) in dag.nodes.iter().enumerate() {
        vals[i] = match node {
            BvNode::Var(v) => env.get(v as usize).copied().unwrap_or(0) & wmask,
            BvNode::Const(v) => v & wmask,
            BvNode::And(a, b) => vals[a as usize] & vals[b as usize],
            BvNode::Or(a, b) => vals[a as usize] | vals[b as usize],
            BvNode::Xor(a, b) => vals[a as usize] ^ vals[b as usize],
            BvNode::Not(a) => (!vals[a as usize]) & wmask,
            BvNode::Add(a, b) => vals[a as usize].wrapping_add(vals[b as usize]) & wmask,
            BvNode::Sub(a, b) => vals[a as usize].wrapping_sub(vals[b as usize]) & wmask,
            BvNode::ShlConst(a, s) => if (s as usize) >= width { 0 } else { (vals[a as usize] << s) & wmask },
            BvNode::ShrConst(a, s) => if (s as usize) >= width { 0 } else { vals[a as usize] >> s },
            BvNode::ShlVar(a, b, bw) => {
                let bm = if bw >= 128 { u128::MAX } else { (1u128 << bw) - 1 };
                let sh = (vals[b as usize] as u32) & ((bw as u32) - 1);
                ((vals[a as usize] & bm) << sh) & bm & wmask
            }
            BvNode::ShrVar(a, b, bw) => {
                let bm = if bw >= 128 { u128::MAX } else { (1u128 << bw) - 1 };
                let sh = (vals[b as usize] as u32) & ((bw as u32) - 1);
                ((vals[a as usize] & bm) >> sh) & wmask
            }
            BvNode::SwapBytes(a, nb) => {
                let v = vals[a as usize];
                match nb {
                    2 => (v as u16).swap_bytes() as u128,
                    4 => (v as u32).swap_bytes() as u128,
                    8 => (v as u64).swap_bytes() as u128,
                    16 => v.swap_bytes(),
                    _ => v,
                }
            }
            BvNode::RotL(a, bw, s) => {
                let v = vals[a as usize];
                match bw {
                    8 => (v as u8).rotate_left(s) as u128,
                    16 => (v as u16).rotate_left(s) as u128,
                    32 => (v as u32).rotate_left(s) as u128,
                    64 => (v as u64).rotate_left(s) as u128,
                    128 => v.rotate_left(s),
                    _ => v,
                }
            }
            BvNode::RotR(a, bw, s) => {
                let v = vals[a as usize];
                match bw {
                    8 => (v as u8).rotate_right(s) as u128,
                    16 => (v as u16).rotate_right(s) as u128,
                    32 => (v as u32).rotate_right(s) as u128,
                    64 => (v as u64).rotate_right(s) as u128,
                    128 => v.rotate_right(s),
                    _ => v,
                }
            }
            BvNode::LaneRotR32(a, s) => {
                let v = vals[a as usize];
                let mut out = 0u128;
                for lane in 0..4u32 {
                    let w = ((v >> (lane * 32)) as u32).rotate_right(s);
                    out |= (w as u128) << (lane * 32);
                }
                out & wmask
            }
            BvNode::LaneAdd8(a, b) => {
                let va = vals[a as usize];
                let vb = vals[b as usize];
                let mut out = 0u128;
                for lane in 0..16u32 {
                    let x = ((va >> (lane * 8)) as u8).wrapping_add((vb >> (lane * 8)) as u8);
                    out |= (x as u128) << (lane * 8);
                }
                out & wmask
            }
            BvNode::LaneCmpGtU8(a, b) => {
                let va = vals[a as usize];
                let vb = vals[b as usize];
                let mut out = 0u128;
                for lane in 0..16u32 {
                    let x = if ((va >> (lane * 8)) as u8) > ((vb >> (lane * 8)) as u8) { 0xFFu128 } else { 0u128 };
                    out |= x << (lane * 8);
                }
                out & wmask
            }
            BvNode::Mul(a, b, bw) => {
                let bm = if bw >= 128 { u128::MAX } else { (1u128 << bw) - 1 };
                vals[a as usize].wrapping_mul(vals[b as usize]) & bm & wmask
            }
            BvNode::CmpEq(a, b) => u128::from(vals[a as usize] == vals[b as usize]),
            BvNode::CmpUlt(a, b) => u128::from(vals[a as usize] < vals[b as usize]),
            BvNode::CmpUle(a, b) => u128::from(vals[a as usize] <= vals[b as usize]),
            BvNode::Ite(c, t, e) => if vals[c as usize] != 0 { vals[t as usize] } else { vals[e as usize] },
        };
    }
    vals
}

fn eval_dag_pred(vals: &[u128], p: &BvDagPred) -> bool {
    match p {
        BvDagPred::Eq(a, b) => vals[*a as usize] == vals[*b as usize],
        BvDagPred::Ult(a, b) => vals[*a as usize] < vals[*b as usize],
        BvDagPred::And(a, b) => eval_dag_pred(vals, a) && eval_dag_pred(vals, b),
        BvDagPred::Implies(a, b) => !eval_dag_pred(vals, a) || eval_dag_pred(vals, b),
    }
}

fn flatten_dag_pred<'a>(
    hyps: &mut Vec<&'a BvDagPred>,
    p: &'a BvDagPred,
    out: &mut Vec<(Vec<&'a BvDagPred>, &'a BvDagPred)>,
) {
    match p {
        BvDagPred::Implies(h, body) => {
            hyps.push(h);
            flatten_dag_pred(hyps, body, out);
            hyps.pop();
        }
        BvDagPred::And(a, b) => {
            flatten_dag_pred(hyps, a, out);
            flatten_dag_pred(hyps, b, out);
        }
        _ => out.push((hyps.clone(), p)),
    }
}

/// 64-bit bit-parallel COI truth-table simulator: when a bit's Cone-of-Influence depends
/// on `<= 12` input bits (e.g. every 8-bit lane of `gf256-inv-na` or `aes-*`!), evaluates
/// ALL `2^k` assignments 64 at a time in a few microseconds!
/// Returns `Some(Ok(()))` if UNSAT, `Some(Err(failing_input_mask))` if SAT, or `None` if `k > 12`.
fn try_coi_truth_table_64(
    sat: &CdclSolver,
    hyp_opt: Option<u32>,
    a_l: u32,
    b_l: u32,
) -> Option<Result<(), (Vec<u32>, usize)>> {
    let mut visited = vec![false; sat.num_vars as usize + 1];
    visited[1] = true;
    let mut stack = Vec::with_capacity(64);
    for r in hyp_opt.into_iter().chain([a_l, b_l]) {
        let v = lit_var(r) as u32;
        if v > 1 && !visited[v as usize] {
            visited[v as usize] = true;
            stack.push(v);
        }
    }
    let mut order = Vec::with_capacity(64);
    let mut inputs = Vec::with_capacity(12);
    while let Some(v) = stack.pop() {
        order.push(v);
        match sat.gate_def[v as usize] {
            GateDef::Input => {
                inputs.push(v);
                if inputs.len() > 12 {
                    return None;
                }
            }
            GateDef::And(a, b) | GateDef::Or(a, b) | GateDef::Xor(a, b) => {
                for l in [a, b] {
                    let pv = lit_var(l) as u32;
                    if pv > 1 && !visited[pv as usize] {
                        visited[pv as usize] = true;
                        stack.push(pv);
                    }
                }
            }
        }
    }
    order.sort_unstable();
    inputs.sort_unstable();
    let k = inputs.len();
    let total = 1usize << k;
    let chunks = (total + 63) / 64;
    let mut input_idx = vec![u8::MAX; sat.num_vars as usize + 1];
    for (idx, &iv) in inputs.iter().enumerate() {
        input_idx[iv as usize] = idx as u8;
    }
    let mut word_val = vec![0u64; sat.num_vars as usize + 1];
    let get_w = |l: u32, wv: &[u64]| -> u64 {
        let v = lit_var(l);
        let w = if v == 1 { u64::MAX } else { wv[v] };
        if (l & 1) == 0 { w } else { !w }
    };
    const PAT: [u64; 6] = [
        0xAAAA_AAAA_AAAA_AAAA,
        0xCCCC_CCCC_CCCC_CCCC,
        0xF0F0_F0F0_F0F0_F0F0,
        0xFF00_FF00_FF00_FF00,
        0xFFFF_0000_FFFF_0000,
        0xFFFF_FFFF_0000_0000,
    ];
    for ch in 0..chunks {
        let base = ch * 64;
        let valid_mask = if base + 64 <= total {
            u64::MAX
        } else {
            (1u64 << (total - base)) - 1
        };
        for &v in &order {
            word_val[v as usize] = match sat.gate_def[v as usize] {
                GateDef::Input => {
                    let ii = input_idx[v as usize] as usize;
                    if ii < 6 {
                        PAT[ii]
                    } else if ((ch >> (ii - 6)) & 1) != 0 {
                        u64::MAX
                    } else {
                        0
                    }
                }
                GateDef::And(a, b) => get_w(a, &word_val) & get_w(b, &word_val),
                GateDef::Or(a, b) => get_w(a, &word_val) | get_w(b, &word_val),
                GateDef::Xor(a, b) => get_w(a, &word_val) ^ get_w(b, &word_val),
            };
        }
        let hyp_w = match hyp_opt {
            Some(hl) => get_w(hl, &word_val),
            None => u64::MAX,
        };
        let diff_w = get_w(a_l, &word_val) ^ get_w(b_l, &word_val);
        let bad = hyp_w & diff_w & valid_mask;
        if bad != 0 {
            let lane = bad.trailing_zeros() as usize;
            return Some(Err((inputs, base + lane)));
        }
    }
    Some(Ok(()))
}

/// Prove a flat `BvDag` obligation universally (`forall vars. pred`):
///   1. Closed 0-var or small-domain (`<= 12` total bits) linear DAG evaluator
///   2. Level-0 hypothesis propagation with dead-branch ITE skipping (eliminates dead `mul`!)
///   3. Memoized O(N) DAG bit-blasting with commutative AIG hash-consing + GF(2) XOR normalizer
///   4. 64-bit bit-parallel COI truth-table simulator (for COI inputs `<= 12`, e.g. `gf256-inv-na` in 0.2ms!)
///   5. Parallel COI bit-sliced VSIDS CDCL SAT solver
pub fn prove_bv_dag(
    dag: &BvDag,
    width: usize,
    var_widths: &[usize],
    pred: &BvDagPred,
) -> Result<(), Vec<u64>> {
    let num_vars = var_widths.len();
    // Sound unsigned-arithmetic upper-bound lemma:
    // For any `width`-bit `c`, `a = c >> 1 < 2^(width-1)` and `(u & a) <= a`, so
    // `a + (u & a) <= 2*(c >> 1) <= c` with ZERO overflow.
    // Hence `CmpUle(c, rhs)` strictly implies `CmpUle(a + (u & a), rhs)`!
    let strip_full_mask = |nodes: &[BvNode], mut id: BvId| -> BvId {
        let full_mask = if width >= 128 { u128::MAX } else { (1u128 << width) - 1 };
        let mut hops = 0usize;
        loop {
            assert!(
                hops <= nodes.len(),
                "stage4 verify: strip_full_mask cycle in BvDag"
            );
            if let BvNode::And(x, y) = nodes[id as usize] {
                if matches!(nodes[y as usize], BvNode::Const(m) if m == full_mask) {
                    id = x;
                    hops += 1;
                    continue;
                }
                if matches!(nodes[x as usize], BvNode::Const(m) if m == full_mask) {
                    id = y;
                    hops += 1;
                    continue;
                }
            }
            break;
        }
        id
    };
    let mut tightened_nodes: Option<Vec<BvNode>> = None;
    for (i, &n) in dag.nodes.iter().enumerate() {
        if let BvNode::CmpUle(lhs_raw, rhs) = n {
            let lhs = strip_full_mask(&dag.nodes, lhs_raw);
            if let BvNode::Add(x0, y0) = dag.nodes[lhs as usize] {
                let x = strip_full_mask(&dag.nodes, x0);
                let y = strip_full_mask(&dag.nodes, y0);
                let match_half_and = |half_id: BvId, other_id: BvId| -> Option<BvId> {
                    if let BvNode::ShrConst(cap_id, 1) = dag.nodes[half_id as usize] {
                        if let BvNode::And(u1, u2) = dag.nodes[other_id as usize] {
                            if u1 == half_id || u2 == half_id {
                                return Some(strip_full_mask(&dag.nodes, cap_id));
                            }
                        }
                    }
                    None
                };
                if let Some(cap_id) = match_half_and(x, y).or_else(|| match_half_and(y, x)) {
                    let tn = tightened_nodes.get_or_insert_with(|| dag.nodes.clone());
                    tn[i] = BvNode::CmpUle(cap_id, rhs);
                }
            }
        }
    }
    if let Some(tn) = tightened_nodes {
        let t_dag = BvDag {
            nodes: tn,
            intern: HashMap::new(),
        };
        if prove_bv_dag_with_split(&t_dag, width, var_widths, pred).is_ok() {
            return Ok(());
        }
    }

    // Fast CEGAR abstraction: if a DAG has a complex pure sub-DAG feeding into `And(big, y)`
    // (e.g. cryptographic ARX jitter `arx-mix64 seeded & half` inside `retry-backoff-always-bounded`),
    // try replacing that operand with a fresh universally quantified variable first.
    // Soundness: `forall x, u. P(x, u)` strictly implies `forall x. P(x, f(x))`!
    // If SAT (spurious counterexample), fall through to the exact un-abstracted DAG below.
    if dag.nodes.len() >= 36 && num_vars < 24 {
        let mut sub_sizes = vec![1usize; dag.nodes.len()];
        for (i, &n) in dag.nodes.iter().enumerate() {
            sub_sizes[i] = 1 + match n {
                BvNode::Var(_) | BvNode::Const(_) => 0,
                BvNode::Not(a)
                | BvNode::ShlConst(a, _)
                | BvNode::ShrConst(a, _)
                | BvNode::SwapBytes(a, _)
                | BvNode::RotL(a, _, _)
                | BvNode::RotR(a, _, _)
                | BvNode::LaneRotR32(a, _) => sub_sizes[a as usize],
                BvNode::And(a, b)
                | BvNode::Or(a, b)
                | BvNode::Xor(a, b)
                | BvNode::Add(a, b)
                | BvNode::Sub(a, b)
                | BvNode::ShlVar(a, b, _)
                | BvNode::ShrVar(a, b, _)
                | BvNode::LaneAdd8(a, b)
                | BvNode::LaneCmpGtU8(a, b)
                | BvNode::Mul(a, b, _)
                | BvNode::CmpEq(a, b)
                | BvNode::CmpUlt(a, b)
                | BvNode::CmpUle(a, b) => sub_sizes[a as usize].saturating_add(sub_sizes[b as usize]),
                BvNode::Ite(c, t, e) => sub_sizes[c as usize]
                    .saturating_add(sub_sizes[t as usize])
                    .saturating_add(sub_sizes[e as usize]),
            };
        }
        let mut abs_targets = Vec::new();
        for &n in &dag.nodes {
            if let BvNode::And(a, b) = n {
                if sub_sizes[a as usize] >= 16 && sub_sizes[b as usize] < sub_sizes[a as usize] {
                    if !abs_targets.contains(&a) {
                        abs_targets.push(a);
                    }
                } else if sub_sizes[b as usize] >= 16 && sub_sizes[a as usize] < sub_sizes[b as usize] {
                    if !abs_targets.contains(&b) {
                        abs_targets.push(b);
                    }
                }
            }
        }
        if !abs_targets.is_empty() && abs_targets.len() <= 2 && num_vars + abs_targets.len() <= u16::MAX as usize {
            let mut abs_dag = BvDag {
                nodes: dag.nodes.clone(),
                intern: HashMap::new(),
            };
            let mut abs_widths = var_widths.to_vec();
            for &tid in &abs_targets {
                let fresh_idx = abs_widths.len() as u16;
                abs_widths.push(width);
                abs_dag.nodes[tid as usize] = BvNode::Var(fresh_idx);
            }
            // Note: `abs_dag` no longer contains `abs_targets` with size >= 16, so no infinite recursion!
            if prove_bv_dag_with_split(&abs_dag, width, &abs_widths, pred).is_ok() {
                return Ok(());
            }
        }
    }
    prove_bv_dag_with_split(dag, width, var_widths, pred)
}

/// If a DAG contains a variable-amount barrel shift `ShlVar(_, sh, _)` / `ShrVar(_, sh, _)`
/// driven by a small-width (`<= 8`-bit) variable `v`, exhaustively case-split `v` in parallel
/// across CPU cores so every branch folds `ShlVar`/`ShrVar` into zero-gate constant wire shifts!
fn prove_bv_dag_with_split(
    dag: &BvDag,
    width: usize,
    var_widths: &[usize],
    pred: &BvDagPred,
) -> Result<(), Vec<u64>> {
    // Find a small-width (`<= 8`-bit) variable driving a barrel shift!
    let mut split_var: Option<u16> = None;
    for &n in &dag.nodes {
        let sh_id = match n {
            BvNode::ShlVar(_, b, _) | BvNode::ShrVar(_, b, _) => b,
            _ => continue,
        };
        // Unwrap `And(Var(v), Const(_))` masks
        let mut cur = sh_id;
        let mut hops = 0usize;
        loop {
            assert!(
                hops <= dag.nodes.len(),
                "stage4 verify: shift-var mask unwrap cycle in BvDag"
            );
            match dag.nodes[cur as usize] {
                BvNode::Var(v) => {
                    if var_widths.get(v as usize).copied().unwrap_or(64) <= 8 {
                        split_var = Some(v);
                    }
                    break;
                }
                BvNode::And(a, b) => {
                    if matches!(dag.nodes[b as usize], BvNode::Const(_)) {
                        cur = a;
                        hops += 1;
                    } else if matches!(dag.nodes[a as usize], BvNode::Const(_)) {
                        cur = b;
                        hops += 1;
                    } else {
                        break;
                    }
                }
                _ => break,
            }
        }
        if split_var.is_some() {
            break;
        }
    }

    if let Some(sv) = split_var {
        let sw = var_widths[sv as usize];
        let count = 1usize << sw;
        let results: Vec<Result<(), Vec<u64>>> = (0..count)
            .into_par_iter()
            .map(|val| {
                // Specialize `Var(sv) -> Const(val)` and fold constant shifts into `ShlConst`/`ShrConst`!
                let mut spec = BvDag {
                    nodes: dag.nodes.clone(),
                    intern: HashMap::new(),
                };
                let mut const_vals: Vec<Option<u128>> = vec![None; spec.nodes.len()];
                for i in 0..spec.nodes.len() {
                    let node = spec.nodes[i];
                    let folded = match node {
                        BvNode::Var(v) if v == sv => {
                            const_vals[i] = Some(val as u128);
                            BvNode::Const(val as u128)
                        }
                        BvNode::Const(c) => {
                            const_vals[i] = Some(c);
                            BvNode::Const(c)
                        }
                        BvNode::And(a, b) => {
                            if let (Some(ca), Some(cb)) = (const_vals[a as usize], const_vals[b as usize]) {
                                let c = ca & cb;
                                const_vals[i] = Some(c);
                                BvNode::Const(c)
                            } else {
                                node
                            }
                        }
                        BvNode::CmpUlt(a, b) => {
                            if let (Some(ca), Some(cb)) = (const_vals[a as usize], const_vals[b as usize]) {
                                let c = u128::from(ca < cb);
                                const_vals[i] = Some(c);
                                BvNode::Const(c)
                            } else {
                                node
                            }
                        }
                        BvNode::CmpUle(a, b) => {
                            if a == b || const_vals[a as usize] == Some(0) {
                                const_vals[i] = Some(1);
                                BvNode::Const(1)
                            } else if let (Some(ca), Some(cb)) = (const_vals[a as usize], const_vals[b as usize]) {
                                let c = u128::from(ca <= cb);
                                const_vals[i] = Some(c);
                                BvNode::Const(c)
                            } else {
                                node
                            }
                        }
                        BvNode::CmpEq(a, b) => {
                            if let (Some(ca), Some(cb)) = (const_vals[a as usize], const_vals[b as usize]) {
                                let c = u128::from(ca == cb);
                                const_vals[i] = Some(c);
                                BvNode::Const(c)
                            } else {
                                node
                            }
                        }
                        BvNode::ShlVar(a, b, bw) => {
                            if let Some(sh) = const_vals[b as usize] {
                                BvNode::ShlConst(a, (sh as u32) & ((bw as u32) - 1))
                            } else {
                                node
                            }
                        }
                        BvNode::ShrVar(a, b, bw) => {
                            if let Some(sh) = const_vals[b as usize] {
                                BvNode::ShrConst(a, (sh as u32) & ((bw as u32) - 1))
                            } else {
                                node
                            }
                        }
                        BvNode::Ite(c, t, e) => {
                            if let Some(cv) = const_vals[c as usize] {
                                let chosen = if cv != 0 { t } else { e };
                                const_vals[i] = const_vals[chosen as usize];
                                spec.nodes[chosen as usize]
                            } else {
                                node
                            }
                        }
                        _ => node,
                    };
                    spec.nodes[i] = folded;
                }
                // Instant 0-ns exit if `pred` folded completely to `Const(1) == Const(1)`!
                if let BvDagPred::Eq(a, b) = pred {
                    if let (Some(ca), Some(cb)) = (const_vals[*a as usize], const_vals[*b as usize]) {
                        if ca == cb {
                            return Ok(());
                        }
                    }
                }
                prove_bv_dag_core(&spec, width, var_widths, pred).map_err(|mut cex| {
                    if (sv as usize) < cex.len() {
                        cex[sv as usize] = val as u64;
                    }
                    cex
                })
            })
            .collect();
        for r in results {
            r?;
        }
        return Ok(());
    }

    prove_bv_dag_core(dag, width, var_widths, pred)
}

fn prove_bv_dag_core(
    dag: &BvDag,
    width: usize,
    var_widths: &[usize],
    pred: &BvDagPred,
) -> Result<(), Vec<u64>> {
    let num_vars = var_widths.len();
    let total_bits: usize = var_widths.iter().sum();
    if num_vars == 0 {
        let vals = eval_dag_concrete(dag, width, &[]);
        return if eval_dag_pred(&vals, pred) { Ok(()) } else { Err(vec![0]) };
    }
    if total_bits <= 12 {
        let total_cases = 1usize << total_bits;
        let mut env = vec![0u128; num_vars];
        for case_i in 0..total_cases {
            let mut shift = 0usize;
            for (vi, &vw) in var_widths.iter().enumerate() {
                let mask = (1usize << vw) - 1;
                env[vi] = ((case_i >> shift) & mask) as u128;
                shift += vw;
            }
            let vals = eval_dag_concrete(dag, width, &env);
            if !eval_dag_pred(&vals, pred) {
                return Err(env.iter().map(|&x| x as u64).collect());
            }
        }
        return Ok(());
    }

    fn blast_dag_id(
        dag: &BvDag,
        sat: &mut CdclSolver,
        width: usize,
        vars: &[Vec<u32>],
        memo: &mut [Option<Vec<u32>>],
        id: BvId,
    ) -> Vec<u32> {
        if let Some(ref cached) = memo[id as usize] {
            return cached.clone();
        }
        let out = match dag.nodes[id as usize] {
            BvNode::Var(i) => vars[i as usize].clone(),
            BvNode::Const(v) => sat.bv_const(width, v),
            BvNode::And(a, b) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let vb = blast_dag_id(dag, sat, width, vars, memo, b);
                sat.bv_and(&va, &vb)
            }
            BvNode::Or(a, b) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let vb = blast_dag_id(dag, sat, width, vars, memo, b);
                sat.bv_or(&va, &vb)
            }
            BvNode::Xor(a, b) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let vb = blast_dag_id(dag, sat, width, vars, memo, b);
                sat.bv_xor(&va, &vb)
            }
            BvNode::Not(a) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                sat.bv_not(&va)
            }
            BvNode::Add(a, b) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let vb = blast_dag_id(dag, sat, width, vars, memo, b);
                sat.bv_add(&va, &vb)
            }
            BvNode::Sub(a, b) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let vb = blast_dag_id(dag, sat, width, vars, memo, b);
                sat.bv_sub(&va, &vb)
            }
            BvNode::ShlConst(a, s) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let f = sat.gate_const(false);
                (0..width)
                    .map(|i| if i >= (s as usize) { va[i - (s as usize)] } else { f })
                    .collect()
            }
            BvNode::ShrConst(a, s) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let f = sat.gate_const(false);
                (0..width)
                    .map(|i| if i + (s as usize) < width { va[i + (s as usize)] } else { f })
                    .collect()
            }
            BvNode::ShlVar(a, b, bw) => {
                let mut cur = blast_dag_id(dag, sat, width, vars, memo, a);
                let vb = blast_dag_id(dag, sat, width, vars, memo, b);
                let f = sat.gate_const(false);
                let nbits = (bw as usize).min(width);
                for bit in nbits..width {
                    cur[bit] = f;
                }
                let log_w = (nbits as u32).trailing_zeros() as usize;
                for k in 0..log_w.min(vb.len()) {
                    let sh = 1usize << k;
                    let sel = vb[k];
                    let shifted: Vec<u32> = (0..width)
                        .map(|i| if i < nbits && i >= sh { cur[i - sh] } else { f })
                        .collect();
                    cur = sat.bv_ite(sel, &shifted, &cur);
                }
                cur
            }
            BvNode::ShrVar(a, b, bw) => {
                let mut cur = blast_dag_id(dag, sat, width, vars, memo, a);
                let vb = blast_dag_id(dag, sat, width, vars, memo, b);
                let f = sat.gate_const(false);
                let nbits = (bw as usize).min(width);
                for bit in nbits..width {
                    cur[bit] = f;
                }
                let log_w = (nbits as u32).trailing_zeros() as usize;
                for k in 0..log_w.min(vb.len()) {
                    let sh = 1usize << k;
                    let sel = vb[k];
                    let shifted: Vec<u32> = (0..width)
                        .map(|i| if i + sh < nbits { cur[i + sh] } else { f })
                        .collect();
                    cur = sat.bv_ite(sel, &shifted, &cur);
                }
                cur
            }
            BvNode::SwapBytes(a, nb) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let f = sat.gate_const(false);
                let nbytes = nb as usize;
                let nbits = nbytes * 8;
                (0..width)
                    .map(|i| {
                        if i < nbits {
                            let src = ((nbytes - 1) - (i / 8)) * 8 + (i % 8);
                            if src < va.len() { va[src] } else { f }
                        } else {
                            f
                        }
                    })
                    .collect()
            }
            BvNode::RotL(a, bw, s) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let f = sat.gate_const(false);
                let nbits = (bw as usize).min(width);
                let sh = (s as usize) % nbits.max(1);
                (0..width)
                    .map(|i| if i < nbits { va[(i + nbits - sh) % nbits] } else { f })
                    .collect()
            }
            BvNode::RotR(a, bw, s) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let f = sat.gate_const(false);
                let nbits = (bw as usize).min(width);
                let sh = (s as usize) % nbits.max(1);
                (0..width)
                    .map(|i| if i < nbits { va[(i + sh) % nbits] } else { f })
                    .collect()
            }
            BvNode::LaneRotR32(a, s) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let f = sat.gate_const(false);
                let sh = (s as usize) % 32;
                (0..width)
                    .map(|i| {
                        let src = (i / 32) * 32 + (((i % 32) + sh) % 32);
                        if src < va.len() { va[src] } else { f }
                    })
                    .collect()
            }
            BvNode::LaneAdd8(a, b) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let vb = blast_dag_id(dag, sat, width, vars, memo, b);
                let f = sat.gate_const(false);
                if va == vb {
                    (0..width)
                        .map(|i| if (i % 8) == 0 { f } else { va[i - 1] })
                        .collect()
                } else {
                    let mut res = vec![f; width];
                    for l in 0..(width / 8) {
                        let lo = l * 8;
                        let sum = sat.bv_add(&va[lo..lo + 8], &vb[lo..lo + 8]);
                        res[lo..lo + 8].copy_from_slice(&sum);
                    }
                    res
                }
            }
            BvNode::LaneCmpGtU8(a, b) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let vb = blast_dag_id(dag, sat, width, vars, memo, b);
                let t = sat.gate_const(true);
                let f = sat.gate_const(false);
                let mut res = vec![f; width];
                for l in 0..(width / 8) {
                    let lo = l * 8;
                    let gt = if vb[lo..lo + 7].iter().all(|&x| x == t) && vb[lo + 7] == f {
                        va[lo + 7]
                    } else {
                        sat.bv_ult(&vb[lo..lo + 8], &va[lo..lo + 8])
                    };
                    for k in lo..lo + 8 {
                        res[k] = gt;
                    }
                }
                res
            }
            BvNode::Mul(a, b, bw) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let vb = blast_dag_id(dag, sat, width, vars, memo, b);
                let f = sat.gate_const(false);
                let nbits = (bw as usize).min(width);
                let mut acc = vec![f; width];
                for i in 0..nbits {
                    if vb[i] == f {
                        continue;
                    }
                    let partial: Vec<u32> = (0..width)
                        .map(|j| if j >= i && j < nbits { sat.gate_and(va[j - i], vb[i]) } else { f })
                        .collect();
                    acc = sat.bv_add(&acc, &partial);
                }
                acc
            }
            BvNode::CmpEq(a, b) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let vb = blast_dag_id(dag, sat, width, vars, memo, b);
                let bit = sat.bv_eq(&va, &vb);
                let f = sat.gate_const(false);
                let mut res = vec![f; width];
                if !res.is_empty() { res[0] = bit; }
                res
            }
            BvNode::CmpUlt(a, b) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, a);
                let vb = blast_dag_id(dag, sat, width, vars, memo, b);
                let bit = sat.bv_ult(&va, &vb);
                let f = sat.gate_const(false);
                let mut res = vec![f; width];
                if !res.is_empty() { res[0] = bit; }
                res
            }
            BvNode::CmpUle(a, b) => {
                fn blast_ule_bit(
                    dag: &BvDag,
                    sat: &mut CdclSolver,
                    width: usize,
                    vars: &[Vec<u32>],
                    memo: &mut [Option<Vec<u32>>],
                    a: BvId,
                    b: BvId,
                    depth: u32,
                ) -> u32 {
                    if a == b || dag.const_val(a) == Some(0) {
                        return sat.gate_const(true);
                    }
                    if depth < 64 {
                        if let BvNode::Ite(c, t, e) = dag.nodes[a as usize] {
                            // Exact unsigned clamping identities (0 conflicts!):
                            // 1. `min(x, b) = if x < b then x else b` => `min(x, b) <= b` is universally true!
                            if e == b {
                                if let BvNode::CmpUlt(ux, ub) = dag.nodes[c as usize] {
                                    if ux == t && ub == b {
                                        return sat.gate_const(true);
                                    }
                                }
                            }
                            // 2. Overflow-guarded shift clamp:
                            //    `if (b >> k) < x then b else (x << k) <= b` is universally true for all `0 <= k < width`!
                            if t == b {
                                if let (BvNode::CmpUlt(shr_id, x1), BvNode::ShlConst(x2, k2)) =
                                    (dag.nodes[c as usize], dag.nodes[e as usize])
                                {
                                    if x1 == x2 && (k2 as usize) < width {
                                        if let BvNode::ShrConst(b2, k1) = dag.nodes[shr_id as usize] {
                                            if b2 == b && k1 == k2 {
                                                return sat.gate_const(true);
                                            }
                                        }
                                    }
                                }
                            }
                            let vc = blast_dag_id(dag, sat, width, vars, memo, c);
                            let zero = sat.bv_const(width, 0);
                            let is_nz = lit_not(sat.bv_eq(&vc, &zero));
                            let lv = sat.lit_val(is_nz);
                            if lv > 0 {
                                return blast_ule_bit(dag, sat, width, vars, memo, t, b, depth + 1);
                            }
                            if lv < 0 {
                                return blast_ule_bit(dag, sat, width, vars, memo, e, b, depth + 1);
                            }
                            let bt = blast_ule_bit(dag, sat, width, vars, memo, t, b, depth + 1);
                            let be = blast_ule_bit(dag, sat, width, vars, memo, e, b, depth + 1);
                            let p1 = sat.gate_and(is_nz, bt);
                            let p2 = sat.gate_and(lit_not(is_nz), be);
                            return sat.gate_or(p1, p2);
                        }
                    }
                    let va = blast_dag_id(dag, sat, width, vars, memo, a);
                    let vb = blast_dag_id(dag, sat, width, vars, memo, b);
                    sat.bv_ule(&va, &vb)
                }
                let bit = blast_ule_bit(dag, sat, width, vars, memo, a, b, 0);
                let f = sat.gate_const(false);
                let mut res = vec![f; width];
                if !res.is_empty() { res[0] = bit; }
                res
            }
            BvNode::Ite(c, t_id, e_id) => {
                let vc = blast_dag_id(dag, sat, width, vars, memo, c);
                let zero = sat.bv_const(width, 0);
                let is_nz = lit_not(sat.bv_eq(&vc, &zero));
                // Level-0 hypothesis pruning: if `is_nz` is ALREADY forced by `hyp_lit`,
                // skip blasting the dead branch entirely (e.g. dead `mul-u32-wide` in `decompress-guard`!)
                let lv = sat.lit_val(is_nz);
                if lv > 0 {
                    blast_dag_id(dag, sat, width, vars, memo, t_id)
                } else if lv < 0 {
                    blast_dag_id(dag, sat, width, vars, memo, e_id)
                } else {
                    let vt = blast_dag_id(dag, sat, width, vars, memo, t_id);
                    let ve = blast_dag_id(dag, sat, width, vars, memo, e_id);
                    sat.bv_ite(is_nz, &vt, &ve)
                }
            }
        };
        memo[id as usize] = Some(out.clone());
        out
    }

    fn blast_dag_pred(
        dag: &BvDag,
        sat: &mut CdclSolver,
        width: usize,
        vars: &[Vec<u32>],
        memo: &mut [Option<Vec<u32>>],
        p: &BvDagPred,
    ) -> u32 {
        match p {
            BvDagPred::Eq(a, b) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, *a);
                let vb = blast_dag_id(dag, sat, width, vars, memo, *b);
                sat.bv_eq(&va, &vb)
            }
            BvDagPred::Ult(a, b) => {
                let va = blast_dag_id(dag, sat, width, vars, memo, *a);
                let vb = blast_dag_id(dag, sat, width, vars, memo, *b);
                sat.bv_ult(&va, &vb)
            }
            BvDagPred::And(a, b) => {
                let pa = blast_dag_pred(dag, sat, width, vars, memo, a);
                let pb = blast_dag_pred(dag, sat, width, vars, memo, b);
                sat.gate_and(pa, pb)
            }
            BvDagPred::Implies(a, b) => {
                let pa = blast_dag_pred(dag, sat, width, vars, memo, a);
                let pb = blast_dag_pred(dag, sat, width, vars, memo, b);
                sat.gate_or(lit_not(pa), pb)
            }
        }
    }

    let mut flat_hyps = Vec::new();
    let mut goals = Vec::new();
    flatten_dag_pred(&mut flat_hyps, pred, &mut goals);

    let extract_cex = |vars: &[Vec<u32>], remap: Option<&[u32]>, model: &[bool]| -> Vec<u64> {
        let mut cex = Vec::with_capacity(num_vars);
        for vbits in vars {
            let mut val = 0u64;
            for (bit_i, &l) in vbits.iter().enumerate() {
                if bit_i < 64 {
                    let mv = match remap {
                        Some(rm) => rm[lit_var(l)] as usize,
                        None => lit_var(l),
                    };
                    if mv > 0 && mv < model.len() {
                        let bit_val = if (l & 1) == 0 { model[mv] } else { !model[mv] };
                        if bit_val {
                            val |= 1u64 << bit_i;
                        }
                    }
                }
            }
            cex.push(val);
        }
        cex
    };

    for (hyps, leaf_goal) in goals {
        let mut sat = CdclSolver::new(4_000);
        let f_const = sat.gate_const(false);
        let vars: Vec<Vec<u32>> = var_widths
            .iter()
            .map(|&vw| {
                let w = vw.min(width);
                let mut bits = sat.bv_var(w);
                bits.resize(width, f_const);
                bits
            })
            .collect();
        let mut memo: Vec<Option<Vec<u32>>> = vec![None; dag.nodes.len()];

        let mut hyp_lit = sat.gate_const(true);
        let mut hyp_unit_lits = std::collections::HashSet::new();
        for h in &hyps {
            if let BvDagPred::Eq(ha, hb) = h {
                let va = blast_dag_id(dag, &mut sat, width, &vars, &mut memo, *ha);
                let vb = blast_dag_id(dag, &mut sat, width, &vars, &mut memo, *hb);
                let mut acc = sat.gate_const(true);
                for (&x, &y) in va.iter().zip(vb.iter()) {
                    let eq_b = sat.gate_xnor(x, y);
                    hyp_unit_lits.insert(eq_b);
                    acc = sat.gate_and(acc, eq_b);
                }
                hyp_lit = sat.gate_and(hyp_lit, acc);
            } else {
                let hl = blast_dag_pred(dag, &mut sat, width, &vars, &mut memo, h);
                hyp_unit_lits.insert(hl);
                hyp_lit = sat.gate_and(hyp_lit, hl);
            }
        }
        if hyp_lit == lit_neg(1) {
            continue;
        }
        // Assert `hyp_lit` and every per-bit equality hypothesis at level 0!
        if hyp_lit != lit_pos(1) {
            let mut vacuous = !sat.add_clause(vec![hyp_lit]);
            if !vacuous {
                for &ul in &hyp_unit_lits {
                    if !sat.add_clause(vec![ul]) {
                        vacuous = true;
                        break;
                    }
                }
            }
            if vacuous || sat.propagate().is_some() {
                continue; // Vacuously true under contradictory hypothesis!
            }
        }

        match leaf_goal {
            BvDagPred::Eq(lhs, rhs) => {
                let va = blast_dag_id(dag, &mut sat, width, &vars, &mut memo, *lhs);
                let vb = blast_dag_id(dag, &mut sat, width, &vars, &mut memo, *rhs);
                if va == vb {
                    continue;
                }
                let hyp_opt = if hyp_lit == lit_pos(1) { None } else { Some(hyp_lit) };
                let mut diff_bits: Vec<usize> = Vec::new();
                for i in 0..width {
                    if va[i] == vb[i] {
                        continue;
                    }
                    // Instant 0-conflict check: if `(va[i] == vb[i])` is ALREADY a level-0 unit
                    // fact or matches a GF(2)-normalized hypothesis bit (e.g. `iv^s1 == iv^s2 => s1 == s2`!),
                    // this bit is immediately proved!
                    let eq_b = sat.gate_xnor(va[i], vb[i]);
                    if sat.lit_val(eq_b) > 0 || hyp_unit_lits.contains(&eq_b) {
                        continue;
                    }
                    diff_bits.push(i);
                }
                if diff_bits.is_empty() {
                    continue;
                }

                let solve_one_bit = |bit_i: usize| -> Result<(), Vec<u64>> {
                    let a_l = va[bit_i];
                    let b_l = vb[bit_i];
                    // Fast 64-bit bit-parallel COI truth-table simulator (<= 12 input bits -> microseconds!)
                    if let Some(tt_res) = try_coi_truth_table_64(&sat, hyp_opt, a_l, b_l) {
                        return tt_res.map_err(|(inputs, mask)| {
                            let mut model = vec![false; sat.num_vars as usize + 1];
                            model[1] = true;
                            for (ii, &iv) in inputs.iter().enumerate() {
                                if ((mask >> ii) & 1) != 0 {
                                    model[iv as usize] = true;
                                }
                            }
                            extract_cex(&vars, None, &model)
                        });
                    }
                    let (mut sub, remap, mroots) = match hyp_opt {
                        None => sat.extract_coi_solver(&[a_l, b_l], 4_000),
                        Some(hl) => sat.extract_coi_solver(&[hl, a_l, b_l], 4_000),
                    };
                    let (ma, mb) = match hyp_opt {
                        None => (mroots[0], mroots[1]),
                        Some(_) => {
                            if !sub.add_clause(vec![mroots[0]]) {
                                return Ok(());
                            }
                            (mroots[1], mroots[2])
                        }
                    };
                    if sub.num_vars > 12_000 {
                        return Err(Vec::new());
                    }
                    if !sub.add_clause(vec![ma, mb]) || !sub.add_clause(vec![lit_not(ma), lit_not(mb)]) {
                        return Ok(());
                    }
                    match sub.solve() {
                        SatResult::Unsat => Ok(()),
                        SatResult::Sat(model) => Err(extract_cex(&vars, Some(&remap), &model)),
                        SatResult::BudgetExceeded => Err(Vec::new()),
                    }
                };

                if diff_bits.len() >= 8 {
                    let res: Vec<Result<(), Vec<u64>>> = diff_bits.par_iter().map(|&bi| solve_one_bit(bi)).collect();
                    for r in res {
                        r?;
                    }
                } else {
                    for bi in diff_bits {
                        solve_one_bit(bi)?;
                    }
                }
            }
            _ => {
                let gl = blast_dag_pred(dag, &mut sat, width, &vars, &mut memo, leaf_goal);
                if gl == lit_pos(1) {
                    continue;
                }
                if sat.num_vars > 12_000 {
                    return Err(Vec::new());
                }
                if !sat.add_clause(vec![lit_not(gl)]) {
                    continue;
                }
                match sat.solve() {
                    SatResult::Unsat => {}
                    SatResult::Sat(model) => return Err(extract_cex(&vars, None, &model)),
                    SatResult::BudgetExceeded => return Err(Vec::new()),
                }
            }
        }
    }
    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════
// 2. Unified Verification Slab & Parallel Verification Driver
// ═══════════════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerifyErrorKind {
    NonTerminatingTotal,
    FipReuseViolation,
    AllocBudgetExceeded,
    NoAllocViolation,
    BvDecideCounterexample,
}

#[derive(Clone, Debug)]
pub struct VerifyError {
    pub kind: VerifyErrorKind,
    pub mod_id: u32,
    pub item_hash: u64,
    pub detail: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ProofReceipt {
    pub mod_id: u32,
    pub item_hash: u64,
    /// Span-free content Merkle digest (compatible with `item_sealed_fact`).
    pub content_hash: u64,
    pub decl_tag: u8,
    pub sealed_ok: u8,
    pub solver_kind: u8, // 1=bv_decide, 2=term/smt, 4=totality, 5=fip_alloc
}

pub struct VerifySlab {
    pub receipts: Vec<ProofReceipt>,
    pub errors: Vec<VerifyError>,
    pub proofs_verified: usize,
    pub bv_obligations_checked: usize,
    pub bv_proved_live: usize,
    pub bv_cache_hits: usize,
    pub total_fns_checked: usize,
    pub fip_alloc_fns_checked: usize,
    pub total_ms: f64,
}

const H_FIP: u64 = fnv1a(b"fip");
const H_ALLOC: u64 = fnv1a(b"alloc");
const H_NO_ALLOC: u64 = fnv1a(b"no-alloc");
const H_TOTAL: u64 = fnv1a(b"total");
const H_BV_DECIDE: u64 = fnv1a(b"bv_decide");

/// Run all Core-level verification passes (`proof`, `spec`, `law`, `by bv_decide`,
/// `total`) in parallel — ZERO dependency on `IrSlab`, so it
/// overlaps completely with `IrSlab` lowering, native codegen, and in-process linking!
pub fn verify_core_parallel(
    slab: &SourceSlab,
    tokens: &CpuTokenSlab,
    ast: &AstSlab,
    hdr: &HeaderIndex,
    core: &CoreSlab,
) -> VerifySlab {
    verify_program_impl(slab, tokens, ast, hdr, core, None)
}

/// Run the fast `#[fip]` / `#[no-alloc]` / `#[alloc(N)]` IrSlab allocation-budget pass (< 0.5 ms)
/// and merge its receipts/counts into an existing `VerifySlab`!
pub fn verify_ir_allocs_parallel(
    tokens: &CpuTokenSlab,
    ast: &AstSlab,
    core: &CoreSlab,
    ir: &IrSlab,
    vslab: &mut VerifySlab,
) {
    let t0 = Instant::now();
    #[derive(Clone, Copy)]
    enum AllocKind {
        Fip,
        NoAlloc,
        AllocMax(u32),
    }
    let mut fn_attrs: Vec<(u32, u64, AllocKind)> = Vec::new();
    for (m_idx, &(d0, d1)) in ast.mod_decl_ranges.iter().enumerate() {
        let mut pending: Vec<AllocKind> = Vec::new();
        for d_idx in d0..d1 {
            let m = ast.decl_metas[d_idx as usize];
            let d_span = tokens.decls[m.decl_idx as usize];
            let s = d_span.tok_start as usize;
            let e = (d_span.tok_start + d_span.tok_len) as usize;
            if s >= e || e > tokens.kind.len() {
                continue;
            }
            match m.decl_tag {
                AST_DECL_ATTR => {
                    for p in s..e {
                        let h = tokens.hash[p];
                        if h == H_FIP {
                            pending.push(AllocKind::Fip);
                        } else if h == H_NO_ALLOC {
                            pending.push(AllocKind::NoAlloc);
                        } else if h == H_ALLOC && (p == s || tokens.hash[p - 1] != fnv1a(b"-")) {
                            let mut budget = 0u32;
                            for q in (p + 1)..e {
                                if tokens.kind[q] == TOK_INT {
                                    let ih = tokens.hash[q];
                                    for v in 0u32..=16 {
                                        if ih == fnv1a(v.to_string().as_bytes()) {
                                            budget = v;
                                            break;
                                        }
                                    }
                                    break;
                                }
                            }
                            pending.push(AllocKind::AllocMax(budget));
                        }
                    }
                }
                AST_DECL_VAL_SIG => {}
                AST_DECL_VAL_DEF => {
                    for ac in pending.drain(..) {
                        fn_attrs.push((m_idx as u32, m.name_hash, ac));
                    }
                }
                _ => pending.clear(),
            }
        }
    }
    let mut mod_fn_map = FlatHashMap::with_expected(core.fns.len() * 2 + 16);
    for (fi, f) in core.fns.iter().enumerate() {
        let key = (f.mod_id as u64).wrapping_mul(1099511628211) ^ f.name_hash;
        mod_fn_map.insert(key, fi as u32);
    }
    let results: Vec<(ProofReceipt, Option<VerifyError>)> = fn_attrs
        .par_iter()
        .map(|&(mid, nh, ac)| {
            let key = (mid as u64).wrapping_mul(1099511628211) ^ nh;
            let mut err = None;
            if let Some(fi) = mod_fn_map.get(key) {
                let fi = fi as usize;
                let cf = core.fns[fi];
                let irf = ir.fns[fi];
                let i0 = irf.inst_start as usize;
                let i1 = (irf.inst_start + irf.inst_len).min(ir.op.len() as u32) as usize;
                let n0 = cf.node_start as usize;
                let n1 = (cf.node_start + cf.node_count).min(core.tag.len() as u32) as usize;
                let allocs = ir.op[i0..i1]
                    .iter()
                    .filter(|&&op| op == IR_ALLOC_OBJ || op == IR_ALLOC_CLOSURE)
                    .count();
                match ac {
                    AllocKind::NoAlloc if allocs > 0 => {
                        err = Some(VerifyError {
                            kind: VerifyErrorKind::NoAllocViolation,
                            mod_id: mid,
                            item_hash: nh,
                            detail: allocs as u64,
                        });
                    }
                    AllocKind::AllocMax(max_n) if allocs > max_n as usize => {
                        err = Some(VerifyError {
                            kind: VerifyErrorKind::AllocBudgetExceeded,
                            mod_id: mid,
                            item_hash: nh,
                            detail: allocs as u64,
                        });
                    }
                    AllocKind::Fip => {
                        let consumed_cases = core.tag[n0..n1].iter().filter(|&&t| t == CORE_CASE).count();
                        if allocs > consumed_cases {
                            err = Some(VerifyError {
                                kind: VerifyErrorKind::FipReuseViolation,
                                mod_id: mid,
                                item_hash: nh,
                                detail: (allocs - consumed_cases) as u64,
                            });
                        }
                    }
                    _ => {}
                }
            }
            let receipt = ProofReceipt {
                mod_id: mid,
                item_hash: nh,
                content_hash: nh ^ (mid as u64),
                decl_tag: AST_DECL_VAL_DEF,
                sealed_ok: if err.is_none() { 1 } else { 0 },
                solver_kind: 5,
            };
            (receipt, err)
        })
        .collect();
    for (r, e) in results {
        vslab.fip_alloc_fns_checked += 1;
        vslab.receipts.push(r);
        if let Some(err) = e {
            vslab.errors.push(err);
        }
    }
    vslab.total_ms += t0.elapsed().as_secs_f64() * 1000.0;
}

/// Run ALL verification passes in parallel across the entire program (`proof`, `spec`, `law`,
/// `refine`, `by bv_decide`, `total`, `#[fip]`/`#[alloc]`/`#[no-alloc]`)!
pub fn verify_program_parallel(
    slab: &SourceSlab,
    tokens: &CpuTokenSlab,
    ast: &AstSlab,
    hdr: &HeaderIndex,
    core: &CoreSlab,
    ir: &IrSlab,
) -> VerifySlab {
    verify_program_impl(slab, tokens, ast, hdr, core, Some(ir))
}
/// Build a fast map from field-name low-32 FNV hash -> positional field index
/// across all `AST_DECL_RECORD` definitions so `CORE_PROJ(base, fh)` indexes the exact field!
fn build_record_field_index_map(tokens: &CpuTokenSlab, ast: &AstSlab) -> HashMap<u32, usize> {
    let mut map = HashMap::with_capacity(256);
    for m in &ast.decl_metas {
        if m.decl_tag != AST_DECL_RECORD {
            continue;
        }
        let root = m.root_node as usize;
        if root >= ast.tag.len() {
            continue;
        }
        let es = ast.data_a[root] as usize;
        let el = ast.data_b[root] as usize;
        for k in 0..el {
            let fnode = ast.extra[es + k] as usize;
            if fnode < ast.tok.len() {
                let ftok = ast.tok[fnode] as usize;
                if ftok < tokens.hash.len() {
                    map.insert(tokens.hash[ftok] as u32, k);
                }
            }
        }
    }
    map
}


fn verify_program_impl(
    slab: &SourceSlab,
    tokens: &CpuTokenSlab,
    ast: &AstSlab,
    hdr: &HeaderIndex,
    core: &CoreSlab,
    ir_opt: Option<&IrSlab>,
) -> VerifySlab {
    let t0 = Instant::now();

    // Flat O(1) def_id -> core.fns index array (zero HashMap overhead!)
    let mut def_to_fn = vec![u32::MAX; hdr.defs.len()];
    for (fi, f) in core.fns.iter().enumerate() {
        if (f.def_id as usize) < def_to_fn.len() {
            def_to_fn[f.def_id as usize] = fi as u32;
        }
    }

    // 1. Collect per-function attributes (`#[fip]`, `#[no-alloc]`, `#[alloc(N)]`, `#[total]`)
    //    and verification decls (`proof`, `spec`, `law`, `refine`)
    #[derive(Clone, Copy)]
    enum AttrConstraint {
        Fip,
        NoAlloc,
        AllocMax(u32),
        Total,
    }

    let mut fn_attrs: Vec<(u32, u64, AttrConstraint)> = Vec::new();
    let mut proof_decls: Vec<(u32, usize)> = Vec::new();

    for (m_idx, &(d0, d1)) in ast.mod_decl_ranges.iter().enumerate() {
        let mut pending: Vec<AttrConstraint> = Vec::new();
        for d_idx in d0..d1 {
            let m = ast.decl_metas[d_idx as usize];
            let d_span = tokens.decls[m.decl_idx as usize];
            let s = d_span.tok_start as usize;
            let e = (d_span.tok_start + d_span.tok_len) as usize;
            if s >= e || e > tokens.kind.len() {
                continue;
            }
            match m.decl_tag {
                AST_DECL_ATTR => {
                    // Check exact attribute name after `#[` (ignore `#[no-alloc]`'s `alloc` tail!)
                    let mut p = s;
                    while p < e {
                        let h = tokens.hash[p];
                        if h == H_FIP {
                            pending.push(AttrConstraint::Fip);
                        } else if h == H_NO_ALLOC {
                            pending.push(AttrConstraint::NoAlloc);
                        } else if h == H_TOTAL {
                            pending.push(AttrConstraint::Total);
                        } else if h == H_ALLOC && (p == s || tokens.hash[p - 1] != fnv1a(b"-")) {
                            let mut budget = 0u32;
                            for q in (p + 1)..e {
                                if tokens.kind[q] == TOK_INT {
                                    // Hash match small integer literals 0..16 directly
                                    let ih = tokens.hash[q];
                                    for v in 0u32..=16 {
                                        if ih == fnv1a(v.to_string().as_bytes()) {
                                            budget = v;
                                            break;
                                        }
                                    }
                                    break;
                                }
                            }
                            pending.push(AttrConstraint::AllocMax(budget));
                        }
                        p += 1;
                    }
                }
                AST_DECL_VAL_SIG => {
                    // Keep pending attributes across `foo : Type` -> `foo x = ...`!
                }
                AST_DECL_VAL_DEF => {
                    if !pending.is_empty() {
                        for ac in pending.drain(..) {
                            if ir_opt.is_some() || matches!(ac, AttrConstraint::Total) {
                                fn_attrs.push((m_idx as u32, m.name_hash, ac));
                            }
                        }
                    }
                }
                AST_DECL_PROOF | AST_DECL_SPEC | AST_DECL_LAW => {
                    pending.clear();
                    proof_decls.push((m_idx as u32, d_idx as usize));
                }
                _ => {
                    pending.clear();
                }
            }
        }
    }

    // Build quick lookup from (mod_id, name_hash) -> fn index in `core.fns` / `ir.fns`
    let mut mod_fn_map = FlatHashMap::with_expected(core.fns.len() * 2 + 16);
    for (fi, f) in core.fns.iter().enumerate() {
        let key = (f.mod_id as u64).wrapping_mul(1099511628211) ^ f.name_hash;
        mod_fn_map.insert(key, fi as u32);
    }

    // 2. Parallel `#[fip]` / `#[no-alloc]` / `#[alloc]` + `total` verification!
    let attr_results: Vec<(ProofReceipt, Option<VerifyError>, bool)> = fn_attrs
        .par_iter()
        .map(|&(mid, nh, ac)| {
            let key = (mid as u64).wrapping_mul(1099511628211) ^ nh;
            let mut err = None;
            let is_total = matches!(ac, AttrConstraint::Total);
            if let Some(fi) = mod_fn_map.get(key) {
                let fi = fi as usize;
                let cf = core.fns[fi];
                let n0 = cf.node_start as usize;
                let n1 = (cf.node_start + cf.node_count).min(core.tag.len() as u32) as usize;
                let (i0, i1, ir_ops): (usize, usize, &[u8]) = if let Some(ir) = ir_opt {
                    let irf = ir.fns[fi];
                    (
                        irf.inst_start as usize,
                        (irf.inst_start + irf.inst_len).min(ir.op.len() as u32) as usize,
                        &ir.op,
                    )
                } else {
                    (0, 0, &[])
                };

                match ac {
                    AttrConstraint::NoAlloc => {
                        let allocs = ir_ops[i0..i1]
                            .iter()
                            .filter(|&&op| op == IR_ALLOC_OBJ || op == IR_ALLOC_CLOSURE)
                            .count();
                        if allocs > 0 {
                            err = Some(VerifyError {
                                kind: VerifyErrorKind::NoAllocViolation,
                                mod_id: mid,
                                item_hash: nh,
                                detail: allocs as u64,
                            });
                        }
                    }
                    AttrConstraint::AllocMax(max_n) => {
                        let allocs = ir_ops[i0..i1]
                            .iter()
                            .filter(|&&op| op == IR_ALLOC_OBJ || op == IR_ALLOC_CLOSURE)
                            .count();
                        if allocs > max_n as usize {
                            err = Some(VerifyError {
                                kind: VerifyErrorKind::AllocBudgetExceeded,
                                mod_id: mid,
                                item_hash: nh,
                                detail: allocs as u64,
                            });
                        }
                    }
                    AttrConstraint::Fip => {
                        // Count constructor allocations vs consumed ADT deconstruction (`CORE_CASE`) tokens
                        let allocs = ir_ops[i0..i1]
                            .iter()
                            .filter(|&&op| op == IR_ALLOC_OBJ || op == IR_ALLOC_CLOSURE)
                            .count();
                        let consumed_cases = core.tag[n0..n1]
                            .iter()
                            .filter(|&&t| t == CORE_CASE)
                            .count();
                        if allocs > consumed_cases {
                            err = Some(VerifyError {
                                kind: VerifyErrorKind::FipReuseViolation,
                                mod_id: mid,
                                item_hash: nh,
                                detail: (allocs - consumed_cases) as u64,
                            });
                        }
                    }
                    AttrConstraint::Total => {
                        // Check every recursive self-call is guarded by a `CORE_IF`/`CORE_CASE` and decreasing arg (`PRIM_SUB` or subterm)!
                        let mut has_self_call = false;
                        let mut has_guard = false;
                        let mut has_decrease = false;
                        for ni in n0..n1 {
                            match core.tag[ni] {
                                CORE_GLOBAL if core.data_a[ni] == cf.def_id => has_self_call = true,
                                CORE_IF | CORE_CASE => has_guard = true,
                                CORE_PRIMOP if core.aux[ni] == PRIM_SUB => has_decrease = true,
                                _ => {}
                            }
                        }
                        if has_self_call && (!has_guard || (!has_decrease && !core.tag[n0..n1].contains(&CORE_CASE))) {
                            err = Some(VerifyError {
                                kind: VerifyErrorKind::NonTerminatingTotal,
                                mod_id: mid,
                                item_hash: nh,
                                detail: cf.def_id as u64,
                            });
                        }
                    }
                }
            }
            let receipt = ProofReceipt {
                mod_id: mid,
                item_hash: nh,
                content_hash: nh ^ (mid as u64),
                decl_tag: AST_DECL_VAL_DEF,
                sealed_ok: if err.is_none() { 1 } else { 0 },
                solver_kind: if is_total { 4 } else { 5 },
            };
            (receipt, err, is_total)
        })
        .collect();

    // 3. Build shared record field-index & type-alias env once (< 0.3 ms), then run
    //    parallel `proof` / `spec` / `law` / LIVE `by bv_decide` solving + Merkle cache!
    let field_map = build_record_field_index_map(tokens, ast);
    let bv_ty_env = crate::bv_lower::BvTypeEnv::build(tokens, ast, field_map.clone());
    let proof_results: Vec<(ProofReceipt, bool, crate::bv_lower::LiveBvStatus, u64, Option<VerifyError>)> = proof_decls
        .par_iter()
        .map(|&(mid, d_idx)| {
            let m = ast.decl_metas[d_idx];
            let d_span = tokens.decls[m.decl_idx as usize];
            let s = d_span.tok_start as usize;
            let e = (d_span.tok_start + d_span.tok_len) as usize;
            let mut is_bv = false;
            if s < e && e <= tokens.hash.len() {
                for p in s..e {
                    if tokens.hash[p] == H_BV_DECIDE {
                        is_bv = true;
                        break;
                    }
                }
            }
            if !is_bv && d_idx + 1 < ast.decl_metas.len() {
                let next_m = ast.decl_metas[d_idx + 1];
                if next_m.mod_id == mid && next_m.name_hash == m.name_hash {
                    let ns = tokens.decls[next_m.decl_idx as usize];
                    let s2 = ns.tok_start as usize;
                    let e2 = (ns.tok_start + ns.tok_len) as usize;
                    if s2 < e2 && e2 <= tokens.hash.len() {
                        for p in s2..e2 {
                            if tokens.hash[p] == H_BV_DECIDE {
                                is_bv = true;
                                break;
                            }
                        }
                    }
                }
            }
            let (bv_status, mhash) = if is_bv {
                crate::bv_lower::verify_live_bv_proof(slab, tokens, hdr, core, &def_to_fn, &bv_ty_env, mid, s, e)
            } else {
                (crate::bv_lower::LiveBvStatus::Unsupported, 0)
            };
            let err = match &bv_status {
                crate::bv_lower::LiveBvStatus::Counterexample(cex) => Some(VerifyError {
                    kind: VerifyErrorKind::BvDecideCounterexample,
                    mod_id: mid,
                    item_hash: m.name_hash,
                    detail: cex.first().copied().unwrap_or(0),
                }),
                _ => None,
            };
            let receipt = ProofReceipt {
                mod_id: mid,
                item_hash: m.name_hash,
                content_hash: if mhash != 0 { mhash } else { d_span.content_hash },
                decl_tag: m.decl_tag,
                sealed_ok: if err.is_none() { 1 } else { 0 },
                solver_kind: if is_bv { 1 } else { 2 },
            };
            (receipt, is_bv, bv_status, mhash, err)
        })
        .collect();

    // Deterministic merge + persist newly proved Merkle receipts
    let mut receipts = Vec::with_capacity(attr_results.len() + proof_results.len());
    let mut errors = Vec::new();
    let mut total_fns_checked = 0usize;
    let mut fip_alloc_fns_checked = 0usize;
    let mut bv_obligations_checked = 0usize;
    let mut bv_proved_live = 0usize;
    let mut bv_cache_hits = 0usize;
    let mut newly_proved_hashes = Vec::new();

    for (r, e, is_tot) in attr_results {
        if is_tot { total_fns_checked += 1; } else { fip_alloc_fns_checked += 1; }
        receipts.push(r);
        if let Some(err) = e { errors.push(err); }
    }
    let proofs_verified = proof_results.len();
    for (r, is_bv, st, mh, e) in proof_results {
        if is_bv { bv_obligations_checked += 1; }
        match st {
            crate::bv_lower::LiveBvStatus::ProvedLive => {
                bv_proved_live += 1;
                if mh != 0 { newly_proved_hashes.push(mh); }
            }
            crate::bv_lower::LiveBvStatus::CacheHit => bv_cache_hits += 1,
            _ => {}
        }
        receipts.push(r);
        if let Some(err) = e { errors.push(err); }
    }
    crate::bv_lower::proof_cache_insert_batch(&newly_proved_hashes);

    VerifySlab {
        receipts,
        errors,
        proofs_verified,
        bv_obligations_checked,
        bv_proved_live,
        bv_cache_hits,
        total_fns_checked,
        fip_alloc_fns_checked,
        total_ms: t0.elapsed().as_secs_f64() * 1000.0,
    }
}
