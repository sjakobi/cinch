//! Flat Structure-of-Arrays (SoA) `AstSlab` — zero pointers, zero `Box`, zero per-node heap allocs!
//!
//! Aligned with `compiler/cinch/ast/soa.cinch` (`AstNodeId = u32`), every node is stored
//! across 5 cache-friendly parallel arrays (`tag`, `flags`, `data_a`, `data_b`, `tok`) plus a
//! flat `extra: Vec<u32>` index pool for variable-arity children (args, alts, fields, params).

pub const NO_NODE: u32 = u32::MAX;

// ── Top-level declaration tags (1..31) ──────────────────────────────────────
pub const AST_DECL_IMPORT: u8 = 1;
pub const AST_DECL_EXPORT: u8 = 2;
pub const AST_DECL_DATA: u8 = 3;
pub const AST_DECL_RECORD: u8 = 4;
pub const AST_DECL_CODATA: u8 = 5;
pub const AST_DECL_SIGNATURE: u8 = 6;
pub const AST_DECL_INSTANCE: u8 = 7;
pub const AST_DECL_TYPE_ALIAS: u8 = 8;
pub const AST_DECL_TYPE_FAMILY: u8 = 9;
pub const AST_DECL_TYPE_INSTANCE: u8 = 10;
pub const AST_DECL_EFFECT: u8 = 11;
pub const AST_DECL_FOREIGN: u8 = 12;
pub const AST_DECL_FIXITY: u8 = 13;
pub const AST_DECL_VAL_SIG: u8 = 14;
pub const AST_DECL_VAL_DEF: u8 = 15;
pub const AST_DECL_PROOF: u8 = 16;
pub const AST_DECL_SPEC: u8 = 17;
pub const AST_DECL_LAW: u8 = 18;
pub const AST_DECL_REWRITE: u8 = 19;
pub const AST_DECL_PRIM: u8 = 20;
pub const AST_DECL_META: u8 = 24;
pub const AST_DECL_ATTR: u8 = 25;
pub const AST_DECL_COREC: u8 = 26;
pub const AST_DECL_MODULE_HDR: u8 = 27;

// ── Expression tags (32..63) ────────────────────────────────────────────────
pub const AST_EXPR_VAR: u8 = 32;
pub const AST_EXPR_CON: u8 = 33;
pub const AST_EXPR_QUAL: u8 = 34;
pub const AST_EXPR_LIT_INT: u8 = 35;
pub const AST_EXPR_LIT_FLOAT: u8 = 36;
pub const AST_EXPR_LIT_STR: u8 = 37;
pub const AST_EXPR_LIT_CHAR: u8 = 38;
pub const AST_EXPR_APP: u8 = 39;
pub const AST_EXPR_BINOP: u8 = 40;
pub const AST_EXPR_LAM: u8 = 41;
pub const AST_EXPR_LET: u8 = 42;
pub const AST_EXPR_IF: u8 = 43;
pub const AST_EXPR_CASE: u8 = 44;
pub const AST_EXPR_DO: u8 = 45;
pub const AST_EXPR_HANDLE: u8 = 46;
pub const AST_EXPR_TUPLE: u8 = 47;
pub const AST_EXPR_LIST: u8 = 48;
pub const AST_EXPR_RECORD: u8 = 49;
pub const AST_EXPR_PROJ: u8 = 50;
pub const AST_EXPR_ANN: u8 = 51;
pub const AST_EXPR_QUOTE: u8 = 53;
pub const AST_EXPR_NEG: u8 = 54;
pub const AST_EXPR_CASE_ALT: u8 = 55;
pub const AST_EXPR_DO_BIND: u8 = 56;
pub const AST_EXPR_FIELD_INIT: u8 = 57;
pub const AST_EXPR_SPREAD: u8 = 59; // record update source
pub const AST_EXPR_GUARDED: u8 = 58; // condition and arm body

// ── Type tags (64..95) ──────────────────────────────────────────────────────
pub const AST_TY_VAR: u8 = 64;
pub const AST_TY_CON: u8 = 65;
pub const AST_TY_QUAL: u8 = 66;
pub const AST_TY_APP: u8 = 67;
pub const AST_TY_ARROW: u8 = 68;
pub const AST_TY_FORALL: u8 = 69;
pub const AST_TY_USING: u8 = 70;
pub const AST_TY_TUPLE: u8 = 71;
pub const AST_TY_LIST: u8 = 72;
pub const AST_TY_RECORD: u8 = 73;
pub const AST_TY_REFINE: u8 = 74;
pub const AST_TY_MULT: u8 = 75;
pub const AST_TY_LIT: u8 = 76;

// ── Pattern & auxiliary tags (96..115) ──────────────────────────────────────
pub const AST_PAT_VAR: u8 = 96;
pub const AST_PAT_WILD: u8 = 97;
pub const AST_PAT_CON: u8 = 98;
pub const AST_PAT_LIT: u8 = 99;
pub const AST_PAT_TUPLE: u8 = 100;
pub const AST_PAT_LIST: u8 = 101;
pub const AST_PAT_RECORD: u8 = 102;
pub const AST_PAT_AS: u8 = 103;
pub const AST_PAT_ANN: u8 = 104;
pub const AST_DATA_CTOR: u8 = 105;
pub const AST_FIELD_DECL: u8 = 106;
pub const AST_PAT_FIELD: u8 = 107; // tok = label, b = bound pattern
pub const AST_INACTIVE: u8 = 126; // excluded by a target condition
pub const AST_ERROR: u8 = 127;

// ── Node flags ──────────────────────────────────────────────────────────────
pub const AST_FLAG_HAS_WHERE: u8 = 1 << 0;
pub const AST_FLAG_LINEAR: u8 = 1 << 1;
pub const AST_FLAG_ERASED: u8 = 1 << 2;
pub const AST_FLAG_AFFINE: u8 = 1 << 3;
pub const AST_FLAG_EFFECTFUL: u8 = 1 << 4;
pub const AST_FLAG_INFIX: u8 = 1 << 5;
pub const AST_FLAG_OPAQUE: u8 = 1 << 6;
pub const AST_FLAG_EXPORTED: u8 = 1 << 7;

/// Per-decl summary metadata for instant Phase 3 global header indexing (zero AST re-walk!).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ParsedDeclMeta {
    pub mod_id: u32,
    pub decl_idx: u32,
    pub root_node: u32,
    pub name_tok: u32,     // token index of primary defined identifier/type/class (or NO_NODE)
    pub name_hash: u64,    // GPU/CPU precomputed 64-bit FNV-1a hash of name_tok
    pub decl_tag: u8,
    pub flags: u8,
    pub arity: u16,        // param count / ctor count / field count
    pub body_node: u32,    // RHS expr / type node for instant Wave-1 body checking
    pub sig_node: u32,     // type scheme node if DSig / inline annotation
}

pub struct AstSlab {
    pub target: crate::target::TargetKind,
    pub tag: Vec<u8>,
    pub flags: Vec<u8>,
    pub data_a: Vec<u32>,
    pub data_b: Vec<u32>,
    pub tok: Vec<u32>,
    pub extra: Vec<u32>,
    pub decl_metas: Vec<ParsedDeclMeta>,
    pub mod_decl_ranges: Vec<(u32, u32)>,
    pub error_count: usize,
    pub parse_ms: f64,
    pub merge_ms: f64,
}

/// Thread-local chunked arena used by each worker batch (zero lock contention!).
pub struct LocalAstChunk {
    pub tag: Vec<u8>,
    pub flags: Vec<u8>,
    pub data_a: Vec<u32>,
    pub data_b: Vec<u32>,
    pub tok: Vec<u32>,
    pub extra: Vec<u32>,
    pub decl_metas: Vec<ParsedDeclMeta>,
    pub error_count: usize,
}

impl LocalAstChunk {
    pub fn with_capacity(nodes: usize, decls: usize) -> Self {
        Self {
            tag: Vec::with_capacity(nodes),
            flags: Vec::with_capacity(nodes),
            data_a: Vec::with_capacity(nodes),
            data_b: Vec::with_capacity(nodes),
            tok: Vec::with_capacity(nodes),
            extra: Vec::with_capacity(nodes / 2),
            decl_metas: Vec::with_capacity(decls),
            error_count: 0,
        }
    }

    #[inline(always)]
    pub fn push_node(&mut self, tag: u8, flags: u8, data_a: u32, data_b: u32, tok: u32) -> u32 {
        let id = self.tag.len() as u32;
        self.tag.push(tag);
        self.flags.push(flags);
        self.data_a.push(data_a);
        self.data_b.push(data_b);
        self.tok.push(tok);
        id
    }

    #[inline(always)]
    pub fn push_extra_slice(&mut self, items: &[u32]) -> (u32, u32) {
        let start = self.extra.len() as u32;
        self.extra.extend_from_slice(items);
        (start, items.len() as u32)
    }
}

impl AstSlab {
    pub(crate) fn computation_result(&self, node: usize) -> usize {
        if self.tag.get(node) == Some(&AST_TY_APP) && self.flags[node] & AST_FLAG_EFFECTFUL != 0 {
            self.data_b[node] as usize
        } else {
            node
        }
    }

    /// Quantifiers and constraints do not occupy value argument slots.
    pub(crate) fn value_type(&self, mut node: usize) -> usize {
        loop {
            node = match self.tag.get(node) {
                Some(&AST_TY_FORALL) => self.data_b[node] as usize,
                Some(&AST_TY_USING) | Some(&AST_TY_REFINE) => self.data_a[node] as usize,
                _ => return node,
            };
        }
    }
}
