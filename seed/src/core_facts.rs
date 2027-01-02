//! Demand-driven Step 3 Core IR extraction, virtual Euler-tour `DomTree`
//! (via $O(E)$ Lengauer-Tarjan), `meta/machine-{states,transitions}`, and
//! `meta/elab-info` (`InfoTree`) capture.
//!
//! Zero bytes are allocated and zero extraction runs for any `meta/core-*`,
//! `meta/machine-{states,transitions}`, or `meta/elab-info` table unless
//! demanded by an active rule, `#[materialize]`, or LSP/CLI query.

use crate::ast::Span;
use crate::check::MachineReport;
use crate::core::{CPat, Core, FnDef, PrimOp};
use crate::interface::MetaRuleExport;
use crate::meta_eval::{CoreSlice, TwoTierInterner};
use crate::meta_plan::CompiledRulePlan;
use crate::meta_tables::{meta_symbol, qualified_meta_symbol, MetaValue, TableId, TableRegistry};
use std::collections::{BTreeSet, HashMap, HashSet};

// ============================================================================
// 1. Step 3 Demand Gating
// ============================================================================

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Step3Demand {
    pub core_exprs: bool,
    pub core_call_args: bool,
    pub core_params: bool,
    pub core_returns: bool,
    pub core_ssa: bool,
    pub core_ssa_phi: bool,
    pub core_ssa_use: bool,
    pub core_stores: bool,
    pub core_reads: bool,
    pub core_cfg: bool,
    pub core_dominates: bool,
    pub core_post_dominates: bool,
    pub core_guards: bool,
    pub machine_states: bool,
    pub machine_transitions: bool,
    pub elab_info: bool,
    /// Reads of eager Step 3 tables depend on bodies even when no
    /// demand-driven Core analysis runs.
    pub reads_body_facts: bool,
    pub materialize_all: bool,
}

impl Step3Demand {
    pub fn any_core(&self) -> bool {
        self.materialize_all
            || self.core_exprs
            || self.core_call_args
            || self.core_params
            || self.core_returns
            || self.core_ssa
            || self.core_ssa_phi
            || self.core_ssa_use
            || self.core_stores
            || self.core_reads
            || self.core_cfg
            || self.core_dominates
            || self.core_post_dominates
            || self.core_guards
    }

    pub fn any_machine_graph(&self) -> bool {
        self.materialize_all || self.machine_states || self.machine_transitions
    }

    pub fn mark_table_name(&mut self, name: &str) {
        let stripped = name
            .strip_prefix("local/")
            .or_else(|| name.strip_prefix("package/"))
            .or_else(|| name.strip_prefix("world/"))
            .unwrap_or(name);
        match stripped {
            "meta/core-exprs" => self.core_exprs = true,
            "meta/core-call-args" => self.core_call_args = true,
            "meta/core-params" => self.core_params = true,
            "meta/core-returns" => self.core_returns = true,
            "meta/core-ssa" => self.core_ssa = true,
            "meta/core-ssa-phi" => self.core_ssa_phi = true,
            "meta/core-ssa-use" => self.core_ssa_use = true,
            "meta/core-stores" => self.core_stores = true,
            "meta/core-reads" => self.core_reads = true,
            "meta/core-cfg" => self.core_cfg = true,
            "meta/core-dominates" => self.core_dominates = true,
            "meta/core-post-dominates" => self.core_post_dominates = true,
            "meta/core-guards" => self.core_guards = true,
            "meta/machine-states" => self.machine_states = true,
            "meta/machine-transitions" => self.machine_transitions = true,
            "meta/elab-info" => self.elab_info = true,
            "meta/calls" | "meta/method-calls" | "meta/resolved-instances" | "meta/effect-ops" | "meta/handler-bindings"
            | "meta/param-calls" | "meta/arg-fns" | "meta/fn-effects" | "meta/fn-allocs" | "meta/alloc-sites" => {
                self.reads_body_facts = true;
            }
            _ => {}
        }
    }

    pub fn propagate_implications(&mut self) {
        if self.materialize_all {
            self.core_exprs = true;
            self.core_call_args = true;
            self.core_params = true;
            self.core_returns = true;
            self.core_ssa = true;
            self.core_ssa_phi = true;
            self.core_ssa_use = true;
            self.core_stores = true;
            self.core_reads = true;
            self.core_cfg = true;
            self.core_dominates = true;
            self.core_post_dominates = true;
            self.core_guards = true;
            self.machine_states = true;
            self.machine_transitions = true;
            self.elab_info = true;
        }
        if self.core_dominates
            || self.core_post_dominates
            || self.core_guards
            || self.core_ssa
            || self.core_ssa_phi
            || self.core_ssa_use
        {
            self.core_cfg = true;
        }
        if self.core_stores || self.core_reads {
            self.core_ssa = true;
        }
    }

    pub fn from_rules_and_flags(
        rules: &[CompiledRulePlan],
        world_rules: &[MetaRuleExport],
        registry: &TableRegistry,
        demand_elab_info: bool,
        demand_core_tables: &BTreeSet<String>,
        materialized_tables: &BTreeSet<TableId>,
    ) -> Self {
        let mut d = Step3Demand::default();
        if demand_elab_info {
            d.elab_info = true;
        }
        for name in demand_core_tables {
            d.mark_table_name(name);
        }
        for tid in materialized_tables {
            if let Some(s) = registry.get_by_id(*tid) {
                d.mark_table_name(&s.canonical_name);
            }
        }
        for r in rules {
            if r.annotations.materialize {
                for (tid, _, _, _) in &r.reads {
                    if let Some(s) = registry.get_by_id(*tid) {
                        d.mark_table_name(&s.canonical_name);
                    }
                }
            }
            for (tid, _, _, _) in &r.reads {
                if let Some(s) = registry.get_by_id(*tid) {
                    d.mark_table_name(&s.canonical_name);
                }
            }
        }
        for wr in world_rules {
            for rname in &wr.reads {
                d.mark_table_name(rname);
            }
        }
        d.propagate_implications();
        d
    }

    pub fn is_table_demanded(&self, canonical_name: &str) -> bool {
        if self.materialize_all {
            return true;
        }
        match canonical_name {
            "meta/core-exprs" => self.core_exprs,
            "meta/core-call-args" => self.core_call_args,
            "meta/core-params" => self.core_params,
            "meta/core-returns" => self.core_returns,
            "meta/core-ssa" => self.core_ssa,
            "meta/core-ssa-phi" => self.core_ssa_phi,
            "meta/core-ssa-use" => self.core_ssa_use,
            "meta/core-stores" => self.core_stores,
            "meta/core-reads" => self.core_reads,
            "meta/core-cfg" => self.core_cfg,
            "meta/core-dominates" => self.core_dominates,
            "meta/core-post-dominates" => self.core_post_dominates,
            "meta/core-guards" => self.core_guards,
            "meta/machine-states" => self.machine_states,
            "meta/machine-transitions" => self.machine_transitions,
            "meta/elab-info" => self.elab_info,
            _ => false,
        }
    }
}

pub fn is_core_demand_table(canonical_name: &str) -> bool {
    matches!(
        canonical_name,
        "meta/core-exprs"
            | "meta/core-call-args"
            | "meta/core-params"
            | "meta/core-returns"
            | "meta/core-ssa"
            | "meta/core-ssa-phi"
            | "meta/core-ssa-use"
            | "meta/core-stores"
            | "meta/core-reads"
            | "meta/core-cfg"
            | "meta/core-dominates"
            | "meta/core-post-dominates"
            | "meta/core-guards"
    )
}

// ============================================================================
// 2. Virtual Euler-Tour DomTree (O(E) Lengauer-Tarjan)
// ============================================================================

/// Compact Euler-tour dominator tree.
/// - `dominates(a, b)` in O(1): `tin[a] <= tin[b] && tout[b] <= tout[a]`
/// - `dominated_subtree(a)` in O(|out|): `&dfs_order[tin[a]..tout[a]]`
/// - `dominators_of(b)` in O(depth): walk `idom`
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DomTree {
    pub idom: Vec<u32>,
    pub tin: Vec<u32>,
    pub tout: Vec<u32>,
    pub dfs_order: Vec<u32>,
    pub entry: u32,
    pub visible_blocks: usize,
}

impl DomTree {
    /// Construct dominator tree using Lengauer-Tarjan (`O(E alpha(V, E))`) and Euler-tour DFS.
    pub fn from_cfg(
        num_blocks: usize,
        entry: u32,
        succs: &[Vec<u32>],
        preds: &[Vec<u32>],
    ) -> Self {
        let mut tree = DomTree {
            idom: vec![u32::MAX; num_blocks],
            tin: vec![u32::MAX; num_blocks],
            tout: vec![u32::MAX; num_blocks],
            dfs_order: Vec::new(),
            entry,
            visible_blocks: num_blocks,
        };
        if num_blocks == 0 || (entry as usize) >= num_blocks {
            return tree;
        }

        // 1. Iterative DFS to compute dfsnum (1-based; 0 = unvisited) and parent.
        let mut dfnum = vec![0usize; num_blocks];
        let mut vertex = Vec::with_capacity(num_blocks + 1);
        vertex.push(0usize); // 1-based index
        let mut parent = vec![0usize; num_blocks + 1];

        let mut stack: Vec<(usize, usize)> = vec![(entry as usize, 0)];
        let mut iter_stack: Vec<(usize, usize)> = Vec::new();
        dfnum[entry as usize] = 1;
        vertex.push(entry as usize);
        parent[1] = 0;
        let _ = &mut stack;
        iter_stack.push((entry as usize, 0));
        while let Some((u, idx)) = iter_stack.pop() {
            if let Some(u_succs) = succs.get(u) {
                if idx < u_succs.len() {
                    iter_stack.push((u, idx + 1));
                    let v = u_succs[idx] as usize;
                    if v < num_blocks && dfnum[v] == 0 {
                        let v_num = vertex.len();
                        dfnum[v] = v_num;
                        vertex.push(v);
                        parent[v_num] = dfnum[u];
                        iter_stack.push((v, 0));
                    }
                }
            }
        }

        let n = vertex.len() - 1; // reachable count
        if n == 0 {
            return tree;
        }

        // Lengauer-Tarjan arrays in 1-based DFS numbering.
        let mut semi = vec![0usize; n + 1];
        for i in 1..=n {
            semi[i] = i;
        }
        let mut ancestor = vec![0usize; n + 1];
        let mut best = (0..=n).collect::<Vec<usize>>();
        let mut bucket: Vec<Vec<usize>> = vec![Vec::new(); n + 1];
        let mut idom_dfs = vec![0usize; n + 1];

        #[crate::grows_stack]
        fn compress(v: usize, ancestor: &mut [usize], best: &mut [usize], semi: &[usize]) {
            let a = ancestor[v];
            if ancestor[a] != 0 {
                compress(a, ancestor, best, semi);
                if semi[best[a]] < semi[best[v]] {
                    best[v] = best[a];
                }
                ancestor[v] = ancestor[a];
            }
        }

        fn eval(v: usize, ancestor: &mut [usize], best: &mut [usize], semi: &[usize]) -> usize {
            if ancestor[v] == 0 {
                v
            } else {
                compress(v, ancestor, best, semi);
                if semi[best[ancestor[v]]] >= semi[best[v]] {
                    best[v]
                } else {
                    best[ancestor[v]]
                }
            }
        }

        // 2. Semi-dominators and bucket implicit idoms in reverse DFS order.
        for w in (2..=n).rev() {
            let w_orig = vertex[w];
            if let Some(w_preds) = preds.get(w_orig) {
                for &v_orig in w_preds {
                    let v = dfnum[v_orig as usize];
                    if v == 0 {
                        continue; // unreachable predecessor
                    }
                    let u = if v <= w {
                        v
                    } else {
                        eval(v, &mut ancestor, &mut best, &semi)
                    };
                    if semi[u] < semi[w] {
                        semi[w] = semi[u];
                    }
                }
            }
            bucket[semi[w]].push(w);
            let p = parent[w];
            ancestor[w] = p;

            let items = std::mem::take(&mut bucket[p]);
            for v in items {
                let u = eval(v, &mut ancestor, &mut best, &semi);
                idom_dfs[v] = if semi[u] < semi[v] { u } else { p };
            }
        }

        // 3. Explicit immediate dominators in forward DFS order.
        for w in 2..=n {
            if idom_dfs[w] != semi[w] {
                idom_dfs[w] = idom_dfs[idom_dfs[w]];
            }
        }
        idom_dfs[1] = 1;

        for w in 1..=n {
            let b = vertex[w];
            if w == 1 {
                tree.idom[b] = b as u32;
            } else {
                tree.idom[b] = vertex[idom_dfs[w]] as u32;
            }
        }

        // 4. Build children adjacency of dominator tree & Euler-tour DFS.
        let mut children: Vec<Vec<u32>> = vec![Vec::new(); num_blocks];
        for w in 2..=n {
            let b = vertex[w] as u32;
            let p = tree.idom[b as usize];
            if p != b && (p as usize) < num_blocks {
                children[p as usize].push(b);
            }
        }
        for cs in &mut children {
            cs.sort_unstable();
        }

        // Iterative Euler-tour DFS assigning half-open [tin, tout) in dfs_order.
        let mut euler_stack: Vec<(u32, usize, bool)> = vec![(entry, 0, false)];
        while let Some((b, cidx, entered)) = euler_stack.pop() {
            let bi = b as usize;
            if !entered {
                tree.tin[bi] = tree.dfs_order.len() as u32;
                tree.dfs_order.push(b);
                euler_stack.push((b, 0, true));
            } else if cidx < children[bi].len() {
                let child = children[bi][cidx];
                euler_stack.push((b, cidx + 1, true));
                euler_stack.push((child, 0, false));
            } else {
                tree.tout[bi] = tree.dfs_order.len() as u32;
            }
        }

        tree
    }

    /// Construct post-dominator tree using a virtual exit node wired to all exits/sinks.
    pub fn post_dom_from_cfg(num_blocks: usize, exits: &[u32], succs: &[Vec<u32>]) -> Self {
        if num_blocks == 0 {
            return Self::default();
        }
        let v_exit = num_blocks;
        let total = num_blocks + 1;
        let mut rev_succs = vec![Vec::new(); total];
        let mut rev_preds = vec![Vec::new(); total];
        for (u, su) in succs.iter().enumerate() {
            for &v in su {
                let vi = v as usize;
                if vi < num_blocks {
                    rev_succs[vi].push(u as u32);
                    rev_preds[u].push(v);
                }
            }
        }
        let mut exit_set: BTreeSet<u32> = exits.iter().copied().filter(|&b| (b as usize) < num_blocks).collect();
        for (u, su) in succs.iter().enumerate() {
            if su.is_empty() {
                exit_set.insert(u as u32);
            }
        }
        if exit_set.is_empty() {
            // Cyclic CFG without explicit return block: tie last block so tree isn't empty.
            exit_set.insert((num_blocks - 1) as u32);
        }
        for e in exit_set {
            rev_succs[v_exit].push(e);
            rev_preds[e as usize].push(v_exit as u32);
        }
        let mut pd = Self::from_cfg(total, v_exit as u32, &rev_succs, &rev_preds);
        pd.visible_blocks = num_blocks;
        pd
    }

    #[inline]
    pub fn dominates(&self, a: u32, b: u32) -> bool {
        let ai = a as usize;
        let bi = b as usize;
        if ai >= self.visible_blocks || bi >= self.visible_blocks {
            return false;
        }
        let ta = self.tin[ai];
        let tb = self.tin[bi];
        if ta == u32::MAX || tb == u32::MAX {
            return false;
        }
        ta <= tb && self.tout[bi] <= self.tout[ai]
    }

    #[inline]
    pub fn dominated_subtree(&self, a: u32) -> Vec<u32> {
        let ai = a as usize;
        if ai >= self.visible_blocks {
            return Vec::new();
        }
        let tin = self.tin[ai];
        let tout = self.tout[ai];
        if tin == u32::MAX || tout == u32::MAX || tin > tout || (tout as usize) > self.dfs_order.len() {
            return Vec::new();
        }
        self.dfs_order[tin as usize..tout as usize]
            .iter()
            .copied()
            .filter(|&b| (b as usize) < self.visible_blocks)
            .collect()
    }

    pub fn dominators_of(&self, b: u32) -> Vec<u32> {
        let mut out = Vec::new();
        let bi = b as usize;
        if bi >= self.visible_blocks || self.tin[bi] == u32::MAX {
            return out;
        }
        let mut cur = b;
        let mut guard = 0usize;
        while guard <= self.idom.len() {
            guard += 1;
            if (cur as usize) < self.visible_blocks {
                out.push(cur);
            }
            if cur == self.entry {
                break;
            }
            let parent = self.idom.get(cur as usize).copied().unwrap_or(u32::MAX);
            if parent == u32::MAX || parent == cur {
                break;
            }
            cur = parent;
        }
        out
    }
}

// ============================================================================
// 3. ElabInfoRecord (Lean 4 InfoTree)
// ============================================================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElabInfoRecord {
    pub span: Span,
    pub module: String,
    pub expected_ty: Option<String>,
    pub inferred_ty: String,
    pub goal_before: Option<String>,
    pub goal_after: Option<String>,
    pub local_ctx: Vec<(String, String)>,
}

impl ElabInfoRecord {
    pub fn to_meta_row(&self) -> Vec<MetaValue> {
        vec![
            MetaValue::Span(self.span.line(), self.span.col()),
            MetaValue::ModulePath(self.module.clone()),
            MetaValue::Option(
                self.expected_ty
                    .as_ref()
                    .map(|t| Box::new(MetaValue::TypeExpr(t.clone()))),
            ),
            MetaValue::TypeExpr(self.inferred_ty.clone()),
            MetaValue::Option(
                self.goal_before
                    .as_ref()
                    .map(|g| Box::new(MetaValue::String(g.clone()))),
            ),
            MetaValue::Option(
                self.goal_after
                    .as_ref()
                    .map(|g| Box::new(MetaValue::String(g.clone()))),
            ),
            MetaValue::List(
                self.local_ctx
                    .iter()
                    .map(|(n, ty)| {
                        MetaValue::Tuple(vec![
                            MetaValue::String(n.clone()),
                            MetaValue::TypeExpr(ty.clone()),
                        ])
                    })
                    .collect(),
            ),
        ]
    }
}

// ============================================================================
// 4. Per-Function Core IR / CFG / SSA / Store-Read / Guard Extraction
// ============================================================================

#[derive(Clone, Debug, Default)]
pub struct ExtractedFnCoreFacts {
    pub fn_sym: String,
    pub core_slice: CoreSlice,
    pub dom_tree: Option<DomTree>,
    pub post_dom_tree: Option<DomTree>,
    pub rows_by_table: HashMap<&'static str, Vec<Vec<MetaValue>>>,
}

fn adt_enum(ctor: &str, tag: u32, fields: Vec<MetaValue>) -> MetaValue {
    MetaValue::Adt {
        ctor: ctor.to_string(),
        tag,
        fields,
    }
}

fn flow_content_field(owner: &str, field: &str) -> MetaValue {
    adt_enum(
        "FieldContent",
        0,
        vec![
            MetaValue::Symbol(owner.to_string()),
            MetaValue::String(field.to_string()),
        ],
    )
}

fn flow_content_ctor_arg(ctor: &str, arg_idx: usize) -> MetaValue {
    adt_enum(
        "CtorArgContent",
        1,
        vec![MetaValue::Symbol(ctor.to_string()), MetaValue::Nat(arg_idx as u128)],
    )
}

fn flow_content_list_elem() -> MetaValue {
    adt_enum("ListElem", 2, Vec::new())
}

fn flow_content_map_key() -> MetaValue {
    adt_enum("MapKey", 3, Vec::new())
}

fn flow_content_map_val() -> MetaValue {
    adt_enum("MapValue", 4, Vec::new())
}

fn flow_content_closure_cap(idx: usize) -> MetaValue {
    adt_enum("ClosureCapture", 5, vec![MetaValue::Nat(idx as u128)])
}

fn flow_content_mut_cell() -> MetaValue {
    adt_enum("MutCell", 6, Vec::new())
}

struct FnExtractCx<'a> {
    fn_sym: &'a str,
    def_span: Span,
    span_sidecar: &'a [Span],
    demand: &'a Step3Demand,
    next_expr_id: u32,
    next_var_id: u32,
    local_to_var: HashMap<usize, u32>,
    var_to_expr: HashMap<u32, u32>,
    join_blocks: HashMap<usize, (u32, Vec<u32>)>,
    succs: Vec<Vec<u32>>,
    preds: Vec<Vec<u32>>,
    exits: Vec<u32>,
    in_loop_depth: u32,
    rows: HashMap<&'static str, Vec<Vec<MetaValue>>>,
}

impl<'a> FnExtractCx<'a> {
    #[crate::grows_stack]
    fn new(
        fn_sym: &'a str,
        def_span: Span,
        span_sidecar: &'a [Span],
        demand: &'a Step3Demand,
    ) -> Self {
        FnExtractCx {
            fn_sym,
            def_span,
            span_sidecar,
            demand,
            next_expr_id: 0,
            next_var_id: 0,
            local_to_var: HashMap::new(),
            var_to_expr: HashMap::new(),
            join_blocks: HashMap::new(),
            succs: vec![Vec::new()],
            preds: vec![Vec::new()],
            exits: Vec::new(),
            in_loop_depth: 0,
            rows: HashMap::new(),
        }
    }

    fn alloc_block(&mut self) -> u32 {
        let id = self.succs.len() as u32;
        self.succs.push(Vec::new());
        self.preds.push(Vec::new());
        id
    }

    fn add_cfg_edge(&mut self, from: u32, to: u32, kind: &str, in_loop: bool) {
        if !self.succs[from as usize].contains(&to) {
            self.succs[from as usize].push(to);
        }
        if !self.preds[to as usize].contains(&from) {
            self.preds[to as usize].push(from);
        }
        if self.demand.core_cfg {
            self.rows.entry("meta/core-cfg").or_default().push(vec![
                MetaValue::Symbol(self.fn_sym.to_string()),
                MetaValue::CoreBlockId(from),
                MetaValue::CoreBlockId(to),
                MetaValue::Symbol(kind.to_string()),
                MetaValue::Bool(in_loop),
            ]);
        }
    }

    fn span_for(&self, expr_id: u32) -> Span {
        self.span_sidecar
            .get(expr_id as usize)
            .copied()
            .unwrap_or(self.def_span)
    }

    fn meta_span(&self, expr_id: u32) -> MetaValue {
        let sp = self.span_for(expr_id);
        MetaValue::Span(sp.line(), sp.col())
    }

    fn alloc_expr(
        &mut self,
        parent: Option<u32>,
        block: u32,
        kind: &str,
        type_id: &str,
        lit_val: Option<MetaValue>,
    ) -> u32 {
        let eid = self.next_expr_id;
        self.next_expr_id += 1;
        if self.demand.core_exprs {
            let sp = self.meta_span(eid);
            self.rows.entry("meta/core-exprs").or_default().push(vec![
                MetaValue::Symbol(self.fn_sym.to_string()),
                MetaValue::CoreExprId(eid),
                MetaValue::Option(parent.map(|p| Box::new(MetaValue::CoreExprId(p)))),
                MetaValue::CoreBlockId(block),
                MetaValue::Symbol(kind.to_string()),
                MetaValue::TypeId(type_id.to_string()),
                MetaValue::Option(lit_val.map(Box::new)),
                sp,
            ]);
        }
        eid
    }

    fn get_or_alloc_var(&mut self, local_id: usize) -> u32 {
        if let Some(&v) = self.local_to_var.get(&local_id) {
            return v;
        }
        let v = self.next_var_id;
        self.next_var_id += 1;
        self.local_to_var.insert(local_id, v);
        v
    }

    fn alloc_fresh_var(&mut self) -> u32 {
        let v = self.next_var_id;
        self.next_var_id += 1;
        v
    }

    fn record_ssa_def(
        &mut self,
        ssa_var: u32,
        source_var: &str,
        def_expr: u32,
        def_block: u32,
        def_kind: &str,
    ) {
        self.var_to_expr.insert(ssa_var, def_expr);
        if self.demand.core_ssa {
            let sp = self.meta_span(def_expr);
            self.rows.entry("meta/core-ssa").or_default().push(vec![
                MetaValue::Symbol(self.fn_sym.to_string()),
                MetaValue::CoreVarId(ssa_var),
                MetaValue::String(source_var.to_string()),
                MetaValue::CoreExprId(def_expr),
                MetaValue::CoreBlockId(def_block),
                MetaValue::Symbol(def_kind.to_string()),
                sp,
            ]);
        }
    }

    fn record_ssa_use(&mut self, ssa_var: u32, use_expr: u32, use_block: u32) {
        if self.demand.core_ssa_use {
            self.rows.entry("meta/core-ssa-use").or_default().push(vec![
                MetaValue::Symbol(self.fn_sym.to_string()),
                MetaValue::CoreVarId(ssa_var),
                MetaValue::CoreExprId(use_expr),
                MetaValue::CoreBlockId(use_block),
            ]);
        }
    }

    fn record_store(&mut self, src_expr: u32, dst_var: u32, content: MetaValue) {
        if self.demand.core_stores {
            let sp = self.meta_span(src_expr);
            self.rows.entry("meta/core-stores").or_default().push(vec![
                MetaValue::Symbol(self.fn_sym.to_string()),
                MetaValue::CoreExprId(src_expr),
                MetaValue::CoreVarId(dst_var),
                content,
                sp,
            ]);
        }
    }

    fn record_read(&mut self, src_var: u32, dst_var: u32, content: MetaValue, expr_id: u32) {
        if self.demand.core_reads {
            let sp = self.meta_span(expr_id);
            self.rows.entry("meta/core-reads").or_default().push(vec![
                MetaValue::Symbol(self.fn_sym.to_string()),
                MetaValue::CoreVarId(src_var),
                MetaValue::CoreVarId(dst_var),
                content,
                sp,
            ]);
        }
    }

    #[crate::grows_stack]
    fn find_tested_var(&self, expr: &Core) -> Option<u32> {
        match expr {
            Core::Var(lid) => self.local_to_var.get(&lid.0).copied(),
            Core::App(_, args) => {
                for a in args {
                    if let Some(v) = self.find_tested_var(a) {
                        return Some(v);
                    }
                }
                None
            }
            Core::Proj(inner, _) | Core::BoxGet(inner, _) | Core::Demand(inner, _) => {
                self.find_tested_var(inner)
            }
            _ => None,
        }
    }

    #[crate::grows_stack]
    fn visit_expr(
        &mut self,
        expr: &Core,
        parent: Option<u32>,
        block: u32,
        is_tail: bool,
    ) -> (u32, Option<u32>) {
        let mut produced_var: Option<u32> = None;
        let eid = match expr {
            Core::Int(n) => {
                self.alloc_expr(parent, block, "LitInt", "Int", Some(MetaValue::Int(*n as i128)))
            }
            Core::Wide(n) => {
                self.alloc_expr(parent, block, "LitInt", "I128", Some(MetaValue::Nat(**n)))
            }
            Core::ConstBig { nat, digits } => {
                let ty = if *nat { "Nat" } else { "Int" };
                let lv = digits
                    .parse::<i128>()
                    .map(MetaValue::Int)
                    .unwrap_or_else(|_| MetaValue::String(digits.clone()));
                self.alloc_expr(parent, block, "LitInt", ty, Some(lv))
            }
            Core::ConstString { bytes, .. } => self.alloc_expr(
                parent,
                block,
                "LitStr",
                "String",
                Some(MetaValue::String(String::from_utf8_lossy(bytes).to_string())),
            ),
            Core::StrLit(s) => {
                self.alloc_expr(parent, block, "LitStr", "String", Some(MetaValue::String(s.clone())))
            }
            Core::ConstBytes(bs) => self.alloc_expr(
                parent,
                block,
                "LitBytes",
                "Bytes",
                Some(MetaValue::Bytes(bs.clone())),
            ),
            Core::ConstSym(s) => {
                self.alloc_expr(parent, block, "LitStr", "Symbol", Some(MetaValue::Symbol(s.clone())))
            }
            Core::Bool(b) => {
                self.alloc_expr(parent, block, "LitInt", "Bool", Some(MetaValue::Bool(*b)))
            }
            Core::Unit => self.alloc_expr(parent, block, "LitInt", "Unit", Some(MetaValue::Unit)),
            Core::Var(lid) => {
                let v = self.get_or_alloc_var(lid.0);
                produced_var = Some(v);
                let eid = self.alloc_expr(
                    parent,
                    block,
                    "Var",
                    "Unknown",
                    Some(MetaValue::CoreVarId(v)),
                );
                self.record_ssa_use(v, eid, block);
                eid
            }
            Core::Global(gid, _) => {
                let gid_s = meta_symbol(gid.as_str());
                self.alloc_expr(
                    parent,
                    block,
                    "Var",
                    &gid_s,
                    Some(MetaValue::Symbol(gid_s.clone())),
                )
            }
            Core::Ctor(gid, _) => {
                let gid_s = meta_symbol(gid.as_str());
                self.alloc_expr(
                    parent,
                    block,
                    "Ctor",
                    &gid_s,
                    Some(MetaValue::Symbol(gid_s.clone())),
                )
            }
            Core::Prim(op) => self.alloc_expr(
                parent,
                block,
                "Var",
                "Prim",
                Some(MetaValue::String(format!("{op:?}"))),
            ),
            Core::Foreign(sym) => {
                self.alloc_expr(parent, block, "Var", sym, Some(MetaValue::Symbol(sym.clone())))
            }
            Core::Proj(base, pf) => {
                let eid = self.alloc_expr(
                    parent,
                    block,
                    "FieldProj",
                    "Unknown",
                    Some(MetaValue::Nat(pf.slot as u128)),
                );
                let (_, base_var) = self.visit_expr(base, Some(eid), block, false);
                let dst = self.alloc_fresh_var();
                produced_var = Some(dst);
                self.record_ssa_def(dst, &format!("proj_{}", pf.slot), eid, block, "Let");
                if let Some(sv) = base_var {
                    let content = if pf.mutable {
                        flow_content_mut_cell()
                    } else {
                        flow_content_ctor_arg("_", pf.slot)
                    };
                    self.record_read(sv, dst, content, eid);
                }
                eid
            }
            Core::ClosureEnv { closure, index, .. } => {
                let eid = self.alloc_expr(
                    parent,
                    block,
                    "FieldProj",
                    "ClosureEnv",
                    Some(MetaValue::Nat(*index as u128)),
                );
                let (_, cl_var) = self.visit_expr(closure, Some(eid), block, false);
                let dst = self.alloc_fresh_var();
                produced_var = Some(dst);
                self.record_ssa_def(dst, &format!("env_{index}"), eid, block, "Let");
                if let Some(sv) = cl_var {
                    self.record_read(sv, dst, flow_content_closure_cap(*index), eid);
                }
                eid
            }
            Core::Lam { fn_id, env, .. } => {
                let fid_s = meta_symbol(fn_id.as_str());
                let eid = self.alloc_expr(
                    parent,
                    block,
                    "Lam",
                    &fid_s,
                    Some(MetaValue::Symbol(fid_s.clone())),
                );
                let dst = self.alloc_fresh_var();
                produced_var = Some(dst);
                self.record_ssa_def(dst, &fid_s, eid, block, "Let");
                for (idx, e) in env.iter().enumerate() {
                    let (eeid, _) = self.visit_expr(e, Some(eid), block, false);
                    self.record_store(eeid, dst, flow_content_closure_cap(idx));
                }
                eid
            }
            Core::App(head, args) => {
                let (callee_kind, callee_sym, is_ctor) = match head.as_ref() {
                    Core::Global(gid, _) => ("Direct", Some(meta_symbol(gid.as_str())), false),
                    Core::Ctor(gid, _) => ("Direct", Some(meta_symbol(gid.as_str())), true),
                    Core::DictProj(_, idx, site, _) => {
                        let s = site
                            .as_ref()
                            .map(|ms| meta_symbol(&format!("{}.method#{idx}", ms.class)))
                            .unwrap_or_else(|| format!("dict.method#{idx}"));
                        ("Method", Some(s), false)
                    }
                    Core::Foreign(name) => ("Foreign", Some(name.clone()), false),
                    Core::Prim(PrimOp::Ev { .. }) => ("EffectOp", Some("Perform".to_string()), false),
                    Core::Prim(op) => ("Direct", Some(format!("prim:{op:?}")), false),
                    _ => ("Indirect", None, false),
                };
                let expr_kind = if is_ctor {
                    "Ctor"
                } else if callee_kind == "EffectOp" {
                    "Perform"
                } else {
                    "Call"
                };
                let eid = self.alloc_expr(
                    parent,
                    block,
                    expr_kind,
                    callee_sym.as_deref().unwrap_or("Unknown"),
                    callee_sym.clone().map(MetaValue::Symbol),
                );
                let _ = self.visit_expr(head, Some(eid), block, false);
                let mut ctor_dst: Option<u32> = None;
                if is_ctor {
                    let dv = self.alloc_fresh_var();
                    produced_var = Some(dv);
                    self.record_ssa_def(
                        dv,
                        callee_sym.as_deref().unwrap_or("ctor"),
                        eid,
                        block,
                        "Let",
                    );
                    ctor_dst = Some(dv);
                }
                for (arg_idx, arg) in args.iter().enumerate() {
                    let (aeid, avar) = self.visit_expr(arg, Some(eid), block, false);
                    if self.demand.core_call_args {
                        let sp = self.meta_span(eid);
                        self.rows.entry("meta/core-call-args").or_default().push(vec![
                            MetaValue::Symbol(self.fn_sym.to_string()),
                            MetaValue::CoreExprId(eid),
                            MetaValue::Symbol(callee_kind.to_string()),
                            MetaValue::Option(callee_sym.clone().map(|s| Box::new(MetaValue::Symbol(s)))),
                            MetaValue::Nat(arg_idx as u128),
                            MetaValue::CoreExprId(aeid),
                            MetaValue::Bool(self.in_loop_depth > 0),
                            sp,
                        ]);
                    }
                    if let Some(dv) = ctor_dst {
                        let cs = callee_sym.as_deref().unwrap_or("Ctor");
                        let content = if cs.ends_with("/Cons") || cs.ends_with("::") {
                            flow_content_list_elem()
                        } else {
                            flow_content_ctor_arg(cs, arg_idx)
                        };
                        self.record_store(aeid, dv, content);
                    } else if let Some(cs) = callee_sym.as_deref() {
                        if cs.contains("map/insert") || cs.contains("Map/insert") {
                            let dv = self.alloc_fresh_var();
                            self.record_ssa_def(dv, "map_store", eid, block, "CallOut");
                            let content = if arg_idx == 1 {
                                flow_content_map_key()
                            } else {
                                flow_content_map_val()
                            };
                            self.record_store(aeid, dv, content);
                        } else if (cs.contains("map/lookup") || cs.contains("Map/lookup")) && arg_idx == 0 {
                            if let Some(sv) = avar {
                                let dv = self.alloc_fresh_var();
                                produced_var = Some(dv);
                                self.record_ssa_def(dv, "map_read", eid, block, "CallOut");
                                self.record_read(sv, dv, flow_content_map_val(), eid);
                            }
                        }
                    }
                }
                if produced_var.is_none() {
                    let dv = self.alloc_fresh_var();
                    produced_var = Some(dv);
                    self.record_ssa_def(
                        dv,
                        callee_sym.as_deref().unwrap_or("call"),
                        eid,
                        block,
                        "CallOut",
                    );
                }
                eid
            }
            Core::Reuse { ctor, args, .. } => {
                let ctor_s = meta_symbol(ctor.as_str());
                let eid = self.alloc_expr(
                    parent,
                    block,
                    "Ctor",
                    &ctor_s,
                    Some(MetaValue::Symbol(ctor_s.clone())),
                );
                let dv = self.alloc_fresh_var();
                produced_var = Some(dv);
                self.record_ssa_def(dv, &ctor_s, eid, block, "Let");
                for (i, arg) in args.iter().enumerate() {
                    let (aeid, _) = self.visit_expr(arg, Some(eid), block, false);
                    self.record_store(aeid, dv, flow_content_ctor_arg(&ctor_s, i));
                }
                eid
            }
            Core::RefSet(lid, val, _) => {
                let target_var = self.get_or_alloc_var(lid.0);
                let eid = self.alloc_expr(parent, block, "Alloc", "Unit", None);
                let (veid, _) = self.visit_expr(val, Some(eid), block, false);
                self.record_ssa_def(target_var, &format!("mut_{}", lid.0), eid, block, "MutWrite");
                self.record_store(veid, target_var, flow_content_mut_cell());
                eid
            }
            Core::BoxInit(lid, val, _) => {
                let target_var = self.get_or_alloc_var(lid.0);
                let eid = self.alloc_expr(parent, block, "Alloc", "Box", None);
                let (veid, _) = self.visit_expr(val, Some(eid), block, false);
                produced_var = Some(target_var);
                self.record_ssa_def(target_var, &format!("box_{}", lid.0), eid, block, "MutWrite");
                self.record_store(veid, target_var, flow_content_mut_cell());
                eid
            }
            Core::BoxGet(inner, _) | Core::Demand(inner, _) => {
                let eid = self.alloc_expr(parent, block, "FieldProj", "Unknown", None);
                let (_, ivar) = self.visit_expr(inner, Some(eid), block, false);
                let dv = self.alloc_fresh_var();
                produced_var = Some(dv);
                self.record_ssa_def(dv, "box_get", eid, block, "Let");
                if let Some(sv) = ivar {
                    self.record_read(sv, dv, flow_content_mut_cell(), eid);
                }
                eid
            }
            Core::Let(lid, _class, rhs, body) => {
                let dst_var = self.get_or_alloc_var(lid.0);
                let (rhs_eid, rhs_var) = self.visit_expr(rhs, parent, block, false);
                let def_kind = match rhs.as_ref() {
                    Core::App(..) => "CallOut",
                    _ => "Let",
                };
                self.record_ssa_def(dst_var, &format!("v{}", lid.0), rhs_eid, block, def_kind);
                // If RHS directly produced a value var, record copy/alias into dst_var
                if let Some(rv) = rhs_var {
                    if rv != dst_var {
                        self.record_read(
                            rv,
                            dst_var,
                            flow_content_field("_", "_self"),
                            rhs_eid,
                        );
                    }
                }
                let (body_eid, body_var) = self.visit_expr(body, parent, block, is_tail);
                produced_var = body_var;
                body_eid
            }
            Core::Dup(lid, _, body) | Core::Drop(lid, _, body) => {
                let _ = self.get_or_alloc_var(lid.0);
                let (beid, bvar) = self.visit_expr(body, parent, block, is_tail);
                produced_var = bvar;
                beid
            }
            Core::Release(rel) => {
                if let Some(tok) = rel.token {
                    let _ = self.get_or_alloc_var(tok.0);
                }
                let (beid, bvar) = self.visit_expr(&rel.body, parent, block, is_tail);
                produced_var = bvar;
                beid
            }
            Core::If(cond, then_br, else_br) => {
                let eid = self.alloc_expr(parent, block, "Case", "Bool", None);
                let (cond_eid, _) = self.visit_expr(cond, Some(eid), block, false);
                let tested = self.find_tested_var(cond);

                let then_blk = self.alloc_block();
                let else_blk = self.alloc_block();
                self.add_cfg_edge(block, then_blk, "TrueBranch", self.in_loop_depth > 0);
                self.add_cfg_edge(block, else_blk, "FalseBranch", self.in_loop_depth > 0);

                if self.demand.core_guards {
                    let sp = self.meta_span(cond_eid);
                    let tested_mv = MetaValue::Option(tested.map(|v| Box::new(MetaValue::CoreVarId(v))));
                    self.rows.entry("meta/core-guards").or_default().push(vec![
                        MetaValue::Symbol(self.fn_sym.to_string()),
                        MetaValue::CoreExprId(cond_eid),
                        MetaValue::CoreBlockId(block),
                        MetaValue::CoreBlockId(then_blk),
                        adt_enum("TrueBranch", 0, Vec::new()),
                        tested_mv.clone(),
                        sp.clone(),
                    ]);
                    self.rows.entry("meta/core-guards").or_default().push(vec![
                        MetaValue::Symbol(self.fn_sym.to_string()),
                        MetaValue::CoreExprId(cond_eid),
                        MetaValue::CoreBlockId(block),
                        MetaValue::CoreBlockId(else_blk),
                        adt_enum("FalseBranch", 1, Vec::new()),
                        tested_mv,
                        sp,
                    ]);
                }

                self.visit_expr(&then_br.body, Some(eid), then_blk, is_tail);
                self.visit_expr(&else_br.body, Some(eid), else_blk, is_tail);
                return (eid, None);
            }
            Core::Case { scrut, alts } => {
                let eid = self.alloc_expr(parent, block, "Case", "Case", None);
                let (scrut_eid, scrut_var) = self.visit_expr(scrut, Some(eid), block, false);
                let tested = scrut_var.or_else(|| self.find_tested_var(scrut));
                for alt in alts {
                    let arm_blk = self.alloc_block();
                    self.add_cfg_edge(block, arm_blk, "CaseBranch", self.in_loop_depth > 0);
                    let sense = match &alt.pat {
                        CPat::Con { tag, fields, .. } => {
                            if let Some(sv) = scrut_var {
                                for (idx, fl) in fields.iter().enumerate() {
                                    let fv = self.get_or_alloc_var(fl.0);
                                    self.record_ssa_def(fv, &format!("pat_{}", fl.0), eid, arm_blk, "Let");
                                    self.record_read(sv, fv, flow_content_ctor_arg(&format!("tag#{tag}"), idx), eid);
                                }
                            }
                            adt_enum("CtorBranch", 2, vec![MetaValue::Symbol(format!("tag#{tag}"))])
                        }
                        CPat::Var(vl, _) => {
                            let vv = self.get_or_alloc_var(vl.0);
                            self.record_ssa_def(vv, &format!("pat_{}", vl.0), eid, arm_blk, "Let");
                            if let Some(sv) = scrut_var {
                                self.record_read(sv, vv, flow_content_field("_", "_self"), eid);
                            }
                            adt_enum("TrueBranch", 0, Vec::new())
                        }
                        CPat::Wild => adt_enum("FalseBranch", 1, Vec::new()),
                    };
                    if self.demand.core_guards {
                        let sp = self.meta_span(scrut_eid);
                        self.rows.entry("meta/core-guards").or_default().push(vec![
                            MetaValue::Symbol(self.fn_sym.to_string()),
                            MetaValue::CoreExprId(scrut_eid),
                            MetaValue::CoreBlockId(block),
                            MetaValue::CoreBlockId(arm_blk),
                            sense,
                            MetaValue::Option(tested.map(|v| Box::new(MetaValue::CoreVarId(v)))),
                            sp,
                        ]);
                    }
                    self.visit_expr(&alt.body, Some(eid), arm_blk, is_tail);
                }
                return (eid, None);
            }
            Core::Join { id, params, body, rest } => {
                let join_blk = self.alloc_block();
                let mut phi_vars = Vec::with_capacity(params.len());
                for (p, _) in params {
                    let pv = self.get_or_alloc_var(p.0);
                    phi_vars.push(pv);
                    self.record_ssa_def(pv, &format!("phi_{}", p.0), parent.unwrap_or(0), join_blk, "Phi");
                }
                self.join_blocks.insert(id.0, (join_blk, phi_vars));
                let (reid, _) = self.visit_expr(rest, parent, block, is_tail);
                self.in_loop_depth += 1;
                self.visit_expr(body, parent, join_blk, is_tail);
                self.in_loop_depth = self.in_loop_depth.saturating_sub(1);
                return (reid, None);
            }
            Core::Jump { id, args } => {
                let eid = self.alloc_expr(parent, block, "Call", "Jump", None);
                let mut arg_vars = Vec::with_capacity(args.len());
                for a in args {
                    let (_, av) = self.visit_expr(a, Some(eid), block, false);
                    arg_vars.push(av);
                }
                if let Some((join_blk, phi_vars)) = self.join_blocks.get(&id.0).cloned() {
                    let is_back = join_blk <= block || self.in_loop_depth > 0;
                    self.add_cfg_edge(block, join_blk, if is_back { "BackEdge" } else { "Jump" }, is_back);
                    if self.demand.core_ssa_phi {
                        for (pv, av_opt) in phi_vars.into_iter().zip(arg_vars) {
                            if let Some(av) = av_opt {
                                self.rows.entry("meta/core-ssa-phi").or_default().push(vec![
                                    MetaValue::Symbol(self.fn_sym.to_string()),
                                    MetaValue::CoreVarId(pv),
                                    MetaValue::CoreBlockId(block),
                                    MetaValue::CoreVarId(av),
                                ]);
                            }
                        }
                    }
                }
                return (eid, None);
            }
            Core::LazyAlloc | Core::BoxAlloc | Core::EvAllocEntry | Core::Bubble | Core::Zero(_) => {
                self.alloc_expr(parent, block, "Alloc", "Unknown", None)
            }
            Core::LazyInit(lid, inner) => {
                let dv = self.get_or_alloc_var(lid.0);
                let eid = self.alloc_expr(parent, block, "Alloc", "Lazy", None);
                let (ieid, _) = self.visit_expr(inner, Some(eid), block, false);
                self.record_store(ieid, dv, flow_content_mut_cell());
                eid
            }
            _ => self.alloc_expr(parent, block, "Var", "Unknown", None),
        };

        if is_tail {
            self.exits.push(block);
            if self.demand.core_returns {
                let sp = self.meta_span(eid);
                self.rows.entry("meta/core-returns").or_default().push(vec![
                    MetaValue::Symbol(self.fn_sym.to_string()),
                    MetaValue::CoreExprId(eid),
                    MetaValue::CoreBlockId(block),
                    sp,
                ]);
            }
        }

        (eid, produced_var)
    }
}

pub fn extract_fn_core_facts(
    fn_def: &FnDef,
    fn_sym: &str,
    def_span: Span,
    span_sidecar: Option<&[Span]>,
    demand: &Step3Demand,
    interner: &mut TwoTierInterner,
) -> ExtractedFnCoreFacts {
    let mut cx = FnExtractCx::new(fn_sym, def_span, span_sidecar.unwrap_or(&[]), demand);

    // Parameters: dense 0..fn_def.params.len()
    for (pidx, pname) in fn_def.params.iter().enumerate() {
        let var_id = cx.get_or_alloc_var(pidx);
        let param_ty = fn_def
            .repr
            .params
            .get(pidx)
            .map(|c| format!("{c:?}"))
            .unwrap_or_else(|| "Unknown".to_string());
        let sp = MetaValue::Span(def_span.line(), def_span.col());
        if demand.core_params {
            cx.rows.entry("meta/core-params").or_default().push(vec![
                MetaValue::Symbol(fn_sym.to_string()),
                MetaValue::Nat(pidx as u128),
                MetaValue::CoreVarId(var_id),
                MetaValue::TypeExpr(param_ty),
                sp.clone(),
            ]);
        }
        cx.record_ssa_def(var_id, pname, 0, 0, "Param");
    }

    cx.visit_expr(&fn_def.body, None, 0, true);

    let num_blocks = cx.succs.len();
    let dom_tree = if demand.core_dominates || demand.materialize_all {
        Some(DomTree::from_cfg(num_blocks, 0, &cx.succs, &cx.preds))
    } else {
        None
    };
    let post_dom_tree = if demand.core_post_dominates || demand.materialize_all {
        Some(DomTree::post_dom_from_cfg(num_blocks, &cx.exits, &cx.succs))
    } else {
        None
    };

    let fn_sym_id = interner.intern_symbol(fn_sym);
    let core_slice = CoreSlice {
        fn_sym: fn_sym_id,
        expr_count: cx.next_expr_id,
        var_count: cx.next_var_id,
        block_count: num_blocks as u32,
        revision: 0,
    };
    interner.replace_core_slice(fn_sym_id, core_slice.clone());

    ExtractedFnCoreFacts {
        fn_sym: fn_sym.to_string(),
        core_slice,
        dom_tree,
        post_dom_tree,
        rows_by_table: cx.rows,
    }
}

pub fn extract_machine_graph_rows(
    reports: &[MachineReport],
    demand: &Step3Demand,
) -> (Vec<Vec<MetaValue>>, Vec<Vec<MetaValue>>) {
    if !demand.any_machine_graph() {
        return (Vec::new(), Vec::new());
    }
    let mut state_rows = Vec::new();
    let mut trans_rows = Vec::new();
    for mr in reports {
        let mr_sym = qualified_meta_symbol(&mr.module, &mr.name);
        if demand.machine_states || demand.materialize_all {
            let deadlocks: HashSet<usize> = mr.deadlocks.iter().copied().collect();
            for sid in 0..mr.states.len() {
                state_rows.push(vec![
                    MetaValue::Symbol(mr_sym.clone()),
                    MetaValue::Nat(sid as u128),
                    MetaValue::Bool(sid == 0),
                    MetaValue::Bool(deadlocks.contains(&sid)),
                ]);
            }
        }
        if demand.machine_transitions || demand.materialize_all {
            // Flat CSR order by (from_state, to_state, action_name)
            for (from_id, out_edges) in mr.edges.iter().enumerate() {
                let mut sorted_edges = out_edges.clone();
                sorted_edges.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
                for (action_name, to_id) in sorted_edges {
                    trans_rows.push(vec![
                        MetaValue::Symbol(mr_sym.clone()),
                        MetaValue::Nat(from_id as u128),
                        MetaValue::Nat(to_id as u128),
                        MetaValue::String(action_name),
                    ]);
                }
            }
        }
    }
    (state_rows, trans_rows)
}

/// Callback interface attached to `MetaEngine` for lazy per-`fn` Step 3 Core extraction.
pub trait CoreAnalysisProvider {
    /// Ensure demanded Core IR tables & DomTrees are populated for `fn_sym`.
    fn ensure_fn_facts(
        &mut self,
        fn_sym: &str,
        needed_tables: &[TableId],
        registry: &TableRegistry,
        interner: &mut TwoTierInterner,
        dom_trees: &mut HashMap<u32, DomTree>,
        post_dom_trees: &mut HashMap<u32, DomTree>,
        out_rows: &mut Vec<(TableId, Vec<Vec<MetaValue>>)>,
    );

    /// Fallback for an unbounded full-table scan over `meta/core-*` without a bound `fn` key.
    fn ensure_all_fns(
        &mut self,
        needed_tables: &[TableId],
        registry: &TableRegistry,
        interner: &mut TwoTierInterner,
        dom_trees: &mut HashMap<u32, DomTree>,
        post_dom_trees: &mut HashMap<u32, DomTree>,
        out_rows: &mut Vec<(TableId, Vec<Vec<MetaValue>>)>,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{CBranch, Class, GlobalId, JoinId, LocalId, UnitRepr};

    #[test]
    fn lengauer_tarjan_euler_tour_diamond_and_loop() {
        // Diamond CFG: 0 -> {1, 2}, 1 -> 3, 2 -> 3, 3 -> 4 (exit)
        let succs = vec![
            vec![1, 2],
            vec![3],
            vec![3],
            vec![4],
            vec![],
        ];
        let preds = vec![
            vec![],
            vec![0],
            vec![0],
            vec![1, 2],
            vec![3],
        ];
        let dt = DomTree::from_cfg(5, 0, &succs, &preds);
        assert!(dt.dominates(0, 0));
        assert!(dt.dominates(0, 3));
        assert!(dt.dominates(0, 4));
        assert!(!dt.dominates(1, 3));
        assert!(!dt.dominates(2, 3));
        assert!(dt.dominates(3, 4));
        assert_eq!(dt.dominators_of(4), vec![4, 3, 0]);
        let mut sub0 = dt.dominated_subtree(0);
        sub0.sort_unstable();
        assert_eq!(sub0, vec![0, 1, 2, 3, 4]);

        let pdt = DomTree::post_dom_from_cfg(5, &[4], &succs);
        assert!(pdt.dominates(4, 0));
        assert!(pdt.dominates(3, 0));
        assert!(pdt.dominates(3, 1));
        assert!(pdt.dominates(3, 2));
        assert!(!pdt.dominates(1, 0));
    }

    #[test]
    fn lengauer_tarjan_irreducible_cfg() {
        // Irreducible CFG: 0 -> {1, 2}, 1 -> {2, 3}, 2 -> {1, 3}, 3 -> []
        let succs = vec![vec![1, 2], vec![2, 3], vec![1, 3], vec![]];
        let preds = vec![vec![], vec![0, 2], vec![0, 1], vec![1, 2]];
        let dt = DomTree::from_cfg(4, 0, &succs, &preds);
        assert_eq!(dt.idom[1], 0);
        assert_eq!(dt.idom[2], 0);
        assert_eq!(dt.idom[3], 0);
        assert!(dt.dominates(0, 3));
        assert!(!dt.dominates(1, 2));
        assert!(!dt.dominates(2, 1));
    }

    #[test]
    fn step3_demand_zero_when_unread_and_extracts_when_demanded() {
        let reg = TableRegistry::with_builtins();
        let d_empty = Step3Demand::from_rules_and_flags(
            &[],
            &[],
            &reg,
            false,
            &BTreeSet::new(),
            &BTreeSet::new(),
        );
        assert!(!d_empty.any_core());
        assert!(!d_empty.any_machine_graph());
        assert!(!d_empty.elab_info);

        let mut demanded = BTreeSet::new();
        demanded.insert("world/meta/core-dominates".to_string());
        demanded.insert("meta/core-stores".to_string());
        let d_active = Step3Demand::from_rules_and_flags(
            &[],
            &[],
            &reg,
            false,
            &demanded,
            &BTreeSet::new(),
        );
        assert!(d_active.core_dominates);
        assert!(d_active.core_cfg);
        assert!(d_active.core_stores);
        assert!(d_active.core_ssa);
        assert!(!d_active.core_exprs);

        let fn_def = FnDef {
            id: GlobalId::new("app.test_fn"),
            params: vec!["x".to_string()],
            body: Core::If(
                Box::new(Core::App(
                    Box::new(Core::Global(GlobalId::new("check"), vec![])),
                    vec![Core::Var(LocalId(0))],
                )),
                CBranch::new(Core::Jump {
                    id: JoinId(1),
                    args: vec![Core::Var(LocalId(0))],
                }),
                CBranch::new(Core::Int(0)),
            ),
            prim: None,
            ctor: None,
            hints: Default::default(),
            meta: Default::default(),
            repr: UnitRepr {
                params: vec![Class::Obj].into(),
                ..UnitRepr::default()
            },
        };
        let mut interner = TwoTierInterner::new();
        let mut full_demand = d_active.clone();
        full_demand.core_guards = true;
        full_demand.core_returns = true;
        let extracted = extract_fn_core_facts(
            &fn_def,
            "app/test_fn",
            Span::new(10, 1),
            None,
            &full_demand,
            &mut interner,
        );
        assert!(extracted.dom_tree.is_some());
        assert!(extracted.rows_by_table.get("meta/core-guards").is_some_and(|v| v.len() == 2));
        assert!(extracted.rows_by_table.get("meta/core-cfg").is_some_and(|v| v.len() >= 2));
        assert!(!extracted.rows_by_table.contains_key("meta/core-exprs"));
    }
}
