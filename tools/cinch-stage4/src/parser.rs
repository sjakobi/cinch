//! Parallel 18-core flat SoA recursive-descent + Pratt parser for Cinch Draft 0.3.
//!
//! Operates directly over `TokenSlab` using GPU/CPU-precomputed 64-bit FNV-1a hashes
//! (1-cycle keyword/operator dispatch, almost zero source-byte loads!), emitting flat
//! `LocalAstChunk` arenas across 72 balanced worker batches, then rebasing & scattering
//! into one global `AstSlab` in parallel.

use crate::ast_slab::*;
use crate::cpu_lex::CpuTokenSlab;
use crate::slab::*;
use rayon::prelude::*;
use std::time::Instant;

// ── Compile-time 64-bit FNV-1a token hashes (identical to GPU/CPU lexer) ────
pub const fn fnv1a(s: &[u8]) -> u64 {
    let mut h: u64 = 14695981039346656037;
    let mut i = 0;
    while i < s.len() {
        h = (h ^ (s[i] as u64)).wrapping_mul(1099511628211);
        i += 1;
    }
    h
}

pub const H_IMPORT: u64 = fnv1a(b"import");
pub const H_EXPORT: u64 = fnv1a(b"export");
pub const H_MODULE: u64 = fnv1a(b"module");
pub const H_DATA: u64 = fnv1a(b"data");
pub const H_RECORD: u64 = fnv1a(b"record");
pub const H_CODATA: u64 = fnv1a(b"codata");
pub const H_SIGNATURE: u64 = fnv1a(b"signature");
pub const H_INSTANCE: u64 = fnv1a(b"instance");
pub const H_TYPE: u64 = fnv1a(b"type");
pub const H_FAMILY: u64 = fnv1a(b"family");
pub const H_OPAQUE: u64 = fnv1a(b"opaque");
pub const H_REFINE: u64 = fnv1a(b"refine");
pub const H_EFFECT: u64 = fnv1a(b"effect");
pub const H_FOREIGN: u64 = fnv1a(b"foreign");
pub const H_INFIX: u64 = fnv1a(b"infix");
pub const H_INFIXL: u64 = fnv1a(b"infixl");
pub const H_INFIXR: u64 = fnv1a(b"infixr");
pub const H_PROOF: u64 = fnv1a(b"proof");
pub const H_SPEC: u64 = fnv1a(b"spec");
pub const H_LAW: u64 = fnv1a(b"law");
pub const H_REWRITE: u64 = fnv1a(b"rewrite");
pub const H_PRIM: u64 = fnv1a(b"prim");
pub const H_PROP: u64 = fnv1a(b"prop");
pub const H_META: u64 = fnv1a(b"meta");
pub const H_STAGE: u64 = fnv1a(b"stage");
pub const H_MACRO: u64 = fnv1a(b"macro");
pub const H_COREC: u64 = fnv1a(b"corec");
pub const H_RULE: u64 = fnv1a(b"rule");
pub const H_GENERATE: u64 = fnv1a(b"generate");
pub const H_STATIC: u64 = fnv1a(b"static");
pub const H_EMIT: u64 = fnv1a(b"emit");

pub const H_LET: u64 = fnv1a(b"let");
pub const H_IN: u64 = fnv1a(b"in");
pub const H_IF: u64 = fnv1a(b"if");
pub const H_THEN: u64 = fnv1a(b"then");
pub const H_ELSE: u64 = fnv1a(b"else");
pub const H_CASE: u64 = fnv1a(b"case");
pub const H_OF: u64 = fnv1a(b"of");
pub const H_DO: u64 = fnv1a(b"do");
pub const H_HANDLE: u64 = fnv1a(b"handle");
pub const H_WITH: u64 = fnv1a(b"with");
pub const H_WHERE: u64 = fnv1a(b"where");
pub const H_FORALL: u64 = fnv1a(b"forall");
pub const H_EXISTS: u64 = fnv1a(b"exists");
pub const H_USING: u64 = fnv1a(b"using");
pub const H_AS: u64 = fnv1a(b"as");
pub const H_VIA: u64 = fnv1a(b"via");
pub const H_HIDING: u64 = fnv1a(b"hiding");

// Punctuation & operator hashes
pub const H_LPAREN: u64 = fnv1a(b"(");
pub const H_RPAREN: u64 = fnv1a(b")");
pub const H_LBRACK: u64 = fnv1a(b"[");
pub const H_RBRACK: u64 = fnv1a(b"]");
pub const H_LBRACE: u64 = fnv1a(b"{");
pub const H_RBRACE: u64 = fnv1a(b"}");
pub const H_LQUOTE: u64 = fnv1a(b"[|");
pub const H_RQUOTE: u64 = fnv1a(b"|]");
pub const H_COMMA: u64 = fnv1a(b",");
pub const H_SEMI: u64 = fnv1a(b";");
pub const H_BSLASH: u64 = fnv1a(b"\\");
pub const H_EQ: u64 = fnv1a(b"=");
pub const H_PIPE: u64 = fnv1a(b"|");
pub const H_ARROW: u64 = fnv1a(b"->");
pub const H_FAT_ARROW: u64 = fnv1a(b"=>");
pub const H_LARROW: u64 = fnv1a(b"<-");
pub const H_AT: u64 = fnv1a(b"@");
pub const H_MINUS: u64 = fnv1a(b"-");
pub const H_DOLLAR: u64 = fnv1a(b"$");
pub const H_DOTDOT: u64 = fnv1a(b"..");
pub const H_UNDERSCORE: u64 = fnv1a(b"_");
pub const H_COLON_EQ: u64 = fnv1a(b":=");
pub const H_LIST_CONS: u64 = fnv1a(b":");
pub const H_DOUBLE_COLON: u64 = fnv1a(b"::");

// ── Node child layout table (for 100% airtight parallel chunk rebasing) ─────
pub const LAY_NONE: u8 = 0;
pub const LAY_NODE_A: u8 = 1;
pub const LAY_NODE_B: u8 = 2;
pub const LAY_NODE_AB: u8 = 3;
pub const LAY_EXTRA: u8 = 4;

pub const NODE_LAYOUT: [u8; 128] = {
    let mut t = [LAY_NONE; 128];
    // Decls
    t[AST_DECL_DATA as usize] = LAY_EXTRA;
    t[AST_DECL_RECORD as usize] = LAY_EXTRA;
    t[AST_DECL_CODATA as usize] = LAY_EXTRA;
    t[AST_DECL_SIGNATURE as usize] = LAY_EXTRA;
    t[AST_DECL_INSTANCE as usize] = LAY_EXTRA;
    t[AST_DECL_TYPE_ALIAS as usize] = LAY_NODE_AB;
    t[AST_DECL_TYPE_FAMILY as usize] = LAY_EXTRA;
    t[AST_DECL_TYPE_INSTANCE as usize] = LAY_NODE_AB;
    t[AST_DECL_EFFECT as usize] = LAY_EXTRA;
    t[AST_DECL_FOREIGN as usize] = LAY_NODE_B;
    t[AST_DECL_VAL_SIG as usize] = LAY_NODE_B;
    t[AST_DECL_VAL_DEF as usize] = LAY_NODE_AB;
    t[AST_DECL_PROOF as usize] = LAY_NODE_AB;
    t[AST_DECL_SPEC as usize] = LAY_NODE_AB;
    t[AST_DECL_LAW as usize] = LAY_NODE_AB;
    t[AST_DECL_REWRITE as usize] = LAY_NODE_AB;
    t[AST_DECL_PRIM as usize] = LAY_NODE_AB;
    t[AST_DECL_META as usize] = LAY_NODE_AB;
    t[AST_DECL_COREC as usize] = LAY_NODE_AB;

    // Exprs
    t[AST_EXPR_APP as usize] = LAY_NODE_AB;
    t[AST_EXPR_BINOP as usize] = LAY_NODE_AB;
    t[AST_EXPR_LAM as usize] = LAY_NODE_AB;
    t[AST_EXPR_LET as usize] = LAY_NODE_AB;
    t[AST_EXPR_IF as usize] = LAY_EXTRA;
    t[AST_EXPR_CASE as usize] = LAY_EXTRA;
    t[AST_EXPR_DO as usize] = LAY_EXTRA;
    t[AST_EXPR_HANDLE as usize] = LAY_EXTRA;
    t[AST_EXPR_TUPLE as usize] = LAY_EXTRA;
    t[AST_EXPR_LIST as usize] = LAY_EXTRA;
    t[AST_EXPR_RECORD as usize] = LAY_EXTRA;
    t[AST_EXPR_PROJ as usize] = LAY_NODE_A;
    t[AST_EXPR_ANN as usize] = LAY_NODE_AB;
    t[AST_EXPR_NEG as usize] = LAY_NODE_A;
    t[AST_EXPR_CASE_ALT as usize] = LAY_NODE_AB;
    t[AST_EXPR_GUARDED as usize] = LAY_NODE_AB;
    t[AST_EXPR_DO_BIND as usize] = LAY_NODE_AB;
    t[AST_EXPR_FIELD_INIT as usize] = LAY_NODE_B;
    t[AST_EXPR_SPREAD as usize] = LAY_NODE_B;

    // Types
    t[AST_TY_APP as usize] = LAY_NODE_AB;
    t[AST_TY_ARROW as usize] = LAY_NODE_AB;
    t[AST_TY_FORALL as usize] = LAY_NODE_AB;
    t[AST_TY_USING as usize] = LAY_NODE_AB;
    t[AST_TY_TUPLE as usize] = LAY_EXTRA;
    t[AST_TY_LIST as usize] = LAY_NODE_A;
    t[AST_TY_RECORD as usize] = LAY_EXTRA;
    t[AST_TY_REFINE as usize] = LAY_NODE_AB;
    t[AST_TY_MULT as usize] = LAY_NODE_A;

    // Patterns & decl helpers
    t[AST_PAT_CON as usize] = LAY_EXTRA;
    t[AST_PAT_TUPLE as usize] = LAY_EXTRA;
    t[AST_PAT_LIST as usize] = LAY_EXTRA;
    t[AST_PAT_RECORD as usize] = LAY_EXTRA;
    t[AST_PAT_FIELD as usize] = LAY_NODE_B;
    t[AST_PAT_AS as usize] = LAY_NODE_B;
    t[AST_PAT_ANN as usize] = LAY_NODE_AB;
    t[AST_DATA_CTOR as usize] = LAY_EXTRA;
    t[AST_FIELD_DECL as usize] = LAY_NODE_B;
    t
};

/// Operator precedence table (hash-based, standard Cinch/Haskell precedence 1..9).
#[inline(always)]
fn op_prec(h: u64) -> (u8, bool) {
    // returns (precedence 1..10, is_right_assoc)
    const H_OR: u64 = fnv1a(b"||");
    const H_AND: u64 = fnv1a(b"&&");
    const H_EQEQ: u64 = fnv1a(b"==");
    const H_NEQ: u64 = fnv1a(b"/=");
    const H_LT: u64 = fnv1a(b"<");
    const H_LE: u64 = fnv1a(b"<=");
    const H_GT: u64 = fnv1a(b">");
    const H_GE: u64 = fnv1a(b">=");
    const H_CONS: u64 = fnv1a(b"::");
    const H_APPEND: u64 = fnv1a(b"++");
    const H_SEMI_OP: u64 = fnv1a(b"<>");
    const H_PLUS: u64 = fnv1a(b"+");
    const H_STAR: u64 = fnv1a(b"*");
    const H_SLASH: u64 = fnv1a(b"/");
    const H_MOD: u64 = fnv1a(b"%");
    const H_BIND: u64 = fnv1a(b">>=");
    const H_THEN_OP: u64 = fnv1a(b">>");
    const H_PIPE_R: u64 = fnv1a(b"|>");
    const H_FMAP: u64 = fnv1a(b"<$>");
    const H_AP: u64 = fnv1a(b"<*>");
    const H_COMP: u64 = fnv1a(b".");

    match h {
        H_DOLLAR => (1, true),
        H_PIPE_R | H_BIND | H_THEN_OP => (2, false),
        H_OR => (3, true),
        H_AND => (4, true),
        H_EQEQ | H_NEQ | H_LT | H_LE | H_GT | H_GE => (5, false),
        H_LIST_CONS | H_CONS | H_APPEND | H_SEMI_OP => (6, true),
        H_FMAP | H_AP => (6, false),
        H_PLUS | H_MINUS => (7, false),
        H_STAR | H_SLASH | H_MOD => (8, false),
        H_COMP => (9, true),
        _ => (6, false),
    }
}

// Shared with dependency discovery so aliases and selection lists never
// become part of the requested module path.
pub(crate) fn import_hash(kind: &[u8], hash: &[u64], mut pos: usize, end: usize) -> u64 {
    let mut result = 14695981039346656037u64;
    while pos < end && matches!(kind[pos], TOK_CON | TOK_VAR | TOK_WORD) {
        result = (result ^ hash[pos]).wrapping_mul(1099511628211);
        pos += 1;
        if pos == end || !matches!(kind[pos], TOK_PROJ_DOT | TOK_QUAL_SLASH) {
            break;
        }
        pos += 1;
    }
    result
}

struct DeclParser<'a> {
    kind: &'a [u8],
    flags: &'a [u8],
    col: &'a [u16],
    off: &'a [u32],
    len: &'a [u16],
    hash: &'a [u64],
    pos: usize,
    end: usize,
    chunk: &'a mut LocalAstChunk,
    scratch: Vec<u32>,
}

impl<'a> DeclParser<'a> {
    #[inline(always)]
    fn at_end(&self) -> bool {
        self.pos >= self.end
    }

    #[inline(always)]
    fn peek_kind(&self) -> u8 {
        if self.pos < self.end {
            unsafe { *self.kind.get_unchecked(self.pos) }
        } else {
            TOK_EOF
        }
    }

    #[inline(always)]
    fn peek_hash(&self) -> u64 {
        if self.pos < self.end {
            unsafe { *self.hash.get_unchecked(self.pos) }
        } else {
            0
        }
    }

    #[inline(always)]
    fn peek_col(&self) -> u16 {
        if self.pos < self.end {
            unsafe { *self.col.get_unchecked(self.pos) }
        } else {
            0
        }
    }

    #[inline(always)]
    fn peek_flags(&self) -> u8 {
        if self.pos < self.end {
            unsafe { *self.flags.get_unchecked(self.pos) }
        } else {
            0
        }
    }

    #[inline(always)]
    fn peek_kind_at(&self, delta: usize) -> u8 {
        let p = self.pos + delta;
        if p < self.end {
            unsafe { *self.kind.get_unchecked(p) }
        } else {
            TOK_EOF
        }
    }

    #[inline(always)]
    fn peek_hash_at(&self, delta: usize) -> u64 {
        let p = self.pos + delta;
        if p < self.end {
            unsafe { *self.hash.get_unchecked(p) }
        } else {
            0
        }
    }

    #[inline(always)]
    fn bump(&mut self) -> u32 {
        let p = self.pos as u32;
        if self.pos < self.end {
            self.pos += 1;
        }
        p
    }

    #[inline(always)]
    fn is_word(&self, h: u64) -> bool {
        matches!(self.peek_kind(), TOK_WORD | TOK_VAR) && self.peek_hash() == h
    }

    #[inline(always)]
    fn is_op(&self, h: u64) -> bool {
        self.peek_kind() == TOK_OP && self.peek_hash() == h
    }

    #[inline(always)]
    fn is_punct(&self, h: u64) -> bool {
        self.peek_kind() == TOK_PUNCT && self.peek_hash() == h
    }

    #[inline(always)]
    fn eat_punct(&mut self, h: u64) -> bool {
        if self.is_punct(h) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    #[inline(always)]
    fn eat_op(&mut self, h: u64) -> bool {
        if self.is_op(h) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    #[inline(always)]
    fn eat_word(&mut self, h: u64) -> bool {
        if self.is_word(h) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn skip_balanced(&mut self) {
        let mut depth = 0i32;
        while self.pos < self.end {
            let fl = self.peek_flags();
            if (fl & FLAG_OPEN_DELIM) != 0 {
                depth += 1;
            } else if (fl & FLAG_CLOSE_DELIM) != 0 {
                depth -= 1;
                self.pos += 1;
                if depth <= 0 {
                    return;
                }
                continue;
            }
            self.pos += 1;
            if depth <= 0 {
                return;
            }
        }
    }

    /// Parse one top-level declaration `[pos, end)` and emit its `ParsedDeclMeta` + AST nodes!
    fn parse_top_decl(&mut self, mod_id: u32, decl_idx: u32) -> ParsedDeclMeta {
        let start_tok = self.pos as u32;
        if self.at_end() {
            let n = self.chunk.push_node(AST_ERROR, 0, NO_NODE, NO_NODE, start_tok);
            return ParsedDeclMeta {
                mod_id,
                decl_idx,
                root_node: n,
                name_tok: NO_NODE,
                name_hash: 0,
                decl_tag: AST_ERROR,
                flags: 0,
                arity: 0,
                body_node: NO_NODE,
                sig_node: NO_NODE,
            };
        }

        let k0 = self.peek_kind();
        let h0 = self.peek_hash();

        // Attributes `#[...]` / `#![...]`
        if k0 == TOK_ATTR || k0 == TOK_INNER_ATTR {
            let tok = self.bump();
            let mut depth = 1i32;
            let name_tok = if !self.at_end() { self.pos as u32 } else { NO_NODE };
            let name_hash = if !self.at_end() { self.peek_hash() } else { 0 };
            while !self.at_end() && depth > 0 {
                let fl = self.peek_flags();
                if (fl & FLAG_OPEN_DELIM) != 0 {
                    depth += 1;
                } else if (fl & FLAG_CLOSE_DELIM) != 0 {
                    depth -= 1;
                }
                self.pos += 1;
            }
            let root = self.chunk.push_node(AST_DECL_ATTR, 0, name_tok, self.pos as u32, tok);
            return ParsedDeclMeta {
                mod_id,
                decl_idx,
                root_node: root,
                name_tok,
                name_hash,
                decl_tag: AST_DECL_ATTR,
                flags: 0,
                arity: 0,
                body_node: NO_NODE,
                sig_node: NO_NODE,
            };
        }

        // Keyword-headed declarations
        // Contextual declaration heads remain identifiers in bodies.
        if k0 == TOK_WORD || (k0 == TOK_VAR && !matches!(self.peek_kind_at(1), TOK_COLON | TOK_OP)) {
            match h0 {
                H_IMPORT => return self.parse_import_decl(mod_id, decl_idx),
                H_EXPORT => return self.parse_export_decl(mod_id, decl_idx),
                H_MODULE => return self.parse_module_hdr(mod_id, decl_idx),
                H_DATA => return self.parse_data_decl(mod_id, decl_idx, AST_DECL_DATA),
                H_CODATA => return self.parse_data_decl(mod_id, decl_idx, AST_DECL_CODATA),
                H_RECORD => return self.parse_record_decl(mod_id, decl_idx),
                H_SIGNATURE => return self.parse_block_decl(mod_id, decl_idx, AST_DECL_SIGNATURE),
                H_INSTANCE => return self.parse_block_decl(mod_id, decl_idx, AST_DECL_INSTANCE),
                H_EFFECT => return self.parse_block_decl(mod_id, decl_idx, AST_DECL_EFFECT),
                H_TYPE | H_OPAQUE | H_REFINE => return self.parse_type_decl(mod_id, decl_idx),
                H_FOREIGN => return self.parse_foreign_decl(mod_id, decl_idx),
                H_INFIX | H_INFIXL | H_INFIXR => return self.parse_fixity_decl(mod_id, decl_idx),
                H_PROOF => return self.parse_named_body_decl(mod_id, decl_idx, AST_DECL_PROOF),
                H_SPEC => return self.parse_named_body_decl(mod_id, decl_idx, AST_DECL_SPEC),
                H_LAW => return self.parse_named_body_decl(mod_id, decl_idx, AST_DECL_LAW),
                H_REWRITE => return self.parse_named_body_decl(mod_id, decl_idx, AST_DECL_REWRITE),
                H_PRIM => return self.parse_named_body_decl(mod_id, decl_idx, AST_DECL_PRIM),
                H_PROP => return self.parse_named_body_decl(mod_id, decl_idx, AST_DECL_SPEC),
                H_COREC => return self.parse_named_body_decl(mod_id, decl_idx, AST_DECL_COREC),
                H_META | H_STAGE | H_MACRO | H_RULE | H_GENERATE | H_STATIC | H_EMIT => {
                    return self.parse_named_body_decl(mod_id, decl_idx, AST_DECL_META);
                }
                _ => {}
            }
        }

        // Otherwise: value type signature (`name : Type`) or function/value definition (`name pats = body`)
        self.parse_value_decl(mod_id, decl_idx)
    }

    fn parse_import_decl(&mut self, mod_id: u32, decl_idx: u32) -> ParsedDeclMeta {
        let kw = self.bump();
        let name_tok = if !self.at_end() { self.pos as u32 } else { NO_NODE };
        let mod_hash = import_hash(self.kind, self.hash, self.pos, self.end);
        let end_tok = self.end as u32;
        self.pos = self.end;
        let root = self.chunk.push_node(AST_DECL_IMPORT, 0, name_tok, end_tok, kw);
        ParsedDeclMeta {
            mod_id,
            decl_idx,
            root_node: root,
            name_tok,
            name_hash: mod_hash,
            decl_tag: AST_DECL_IMPORT,
            flags: 0,
            arity: 0,
            body_node: NO_NODE,
            sig_node: NO_NODE,
        }
    }

    fn parse_export_decl(&mut self, mod_id: u32, decl_idx: u32) -> ParsedDeclMeta {
        let kw = self.bump();
        let name_tok = if !self.at_end() { self.pos as u32 } else { NO_NODE };
        let name_hash = if !self.at_end() { self.peek_hash() } else { 0 };
        let end_tok = self.end as u32;
        self.pos = self.end;
        let root = self.chunk.push_node(AST_DECL_EXPORT, AST_FLAG_EXPORTED, name_tok, end_tok, kw);
        ParsedDeclMeta {
            mod_id,
            decl_idx,
            root_node: root,
            name_tok,
            name_hash,
            decl_tag: AST_DECL_EXPORT,
            flags: AST_FLAG_EXPORTED,
            arity: 0,
            body_node: NO_NODE,
            sig_node: NO_NODE,
        }
    }

    fn parse_module_hdr(&mut self, mod_id: u32, decl_idx: u32) -> ParsedDeclMeta {
        let kw = self.bump();
        let name_tok = if !self.at_end() { self.pos as u32 } else { NO_NODE };
        let name_hash = if !self.at_end() { self.peek_hash() } else { 0 };
        self.pos = self.end;
        let root = self.chunk.push_node(AST_DECL_MODULE_HDR, 0, name_tok, self.end as u32, kw);
        ParsedDeclMeta {
            mod_id,
            decl_idx,
            root_node: root,
            name_tok,
            name_hash,
            decl_tag: AST_DECL_MODULE_HDR,
            flags: 0,
            arity: 0,
            body_node: NO_NODE,
            sig_node: NO_NODE,
        }
    }

    fn parse_fixity_decl(&mut self, mod_id: u32, decl_idx: u32) -> ParsedDeclMeta {
        let kw = self.bump();
        let prec_tok = if self.peek_kind() == TOK_INT { self.bump() } else { NO_NODE };
        let name_tok = if !self.at_end() { self.pos as u32 } else { NO_NODE };
        let name_hash = if !self.at_end() { self.peek_hash() } else { 0 };
        self.pos = self.end;
        let root = self.chunk.push_node(AST_DECL_FIXITY, AST_FLAG_INFIX, prec_tok, name_tok, kw);
        ParsedDeclMeta {
            mod_id,
            decl_idx,
            root_node: root,
            name_tok,
            name_hash,
            decl_tag: AST_DECL_FIXITY,
            flags: AST_FLAG_INFIX,
            arity: 0,
            body_node: NO_NODE,
            sig_node: NO_NODE,
        }
    }

    fn parse_data_decl(&mut self, mod_id: u32, decl_idx: u32, tag: u8) -> ParsedDeclMeta {
        let kw = self.bump();
        let name_tok = if !self.at_end() { self.bump() } else { NO_NODE };
        let name_hash = if name_tok != NO_NODE { self.hash[name_tok as usize] } else { 0 };
        let mut arity: u16 = 0;

        // Skip type parameters until `=`, `where`, `:`, `|`, or indented body on next line!
        while !self.at_end() {
            if self.is_op(H_EQ) || self.is_word(H_WHERE) {
                self.pos += 1;
                break;
            }
            if self.is_op(H_PIPE) || (self.pos > kw as usize + 1 && (self.peek_flags() & FLAG_LINE_START) != 0) {
                break;
            }
            if self.peek_kind() == TOK_COLON {
                self.pos += 1;
                let _ = self.parse_type_until_kw(H_WHERE);
                self.eat_word(H_WHERE);
                break;
            }
            if (self.peek_flags() & FLAG_OPEN_DELIM) != 0 {
                self.skip_balanced();
                arity = arity.saturating_add(1);
            } else {
                self.pos += 1;
                arity = arity.saturating_add(1);
            }
        }

        // Both `data Foo = Foo { ... }` and `data Foo = { ... }`
        // introduce the same record and constructor.
        if self.peek_kind() == TOK_CON && self.peek_hash() == name_hash
            && self.pos + 1 < self.end && self.hash[self.pos + 1] == H_LBRACE {
            self.pos += 1;
        }
        if self.eat_punct(H_LBRACE) {
            let base_scratch = self.scratch.len();
            while !self.at_end() {
                if self.eat_punct(H_RBRACE) || self.eat_punct(H_COMMA) || self.eat_punct(H_SEMI) {
                    continue;
                }
                if self.peek_kind() == TOK_VAR || self.peek_kind() == TOK_CON {
                    let ftok = self.bump();
                    let fty = if self.peek_kind() == TOK_COLON {
                        self.pos += 1;
                        self.parse_type_field()
                    } else {
                        NO_NODE
                    };
                    let fnode = self.chunk.push_node(AST_FIELD_DECL, 0, NO_NODE, fty, ftok);
                    self.scratch.push(fnode);
                } else {
                    self.pos += 1;
                }
            }
            let (es, el) = self.chunk.push_extra_slice(&self.scratch[base_scratch..]);
            self.scratch.truncate(base_scratch);
            let root = self.chunk.push_node(AST_DECL_RECORD, 0, es, el, kw);
            return ParsedDeclMeta {
                mod_id,
                decl_idx,
                root_node: root,
                name_tok,
                name_hash,
                decl_tag: AST_DECL_RECORD,
                flags: 0,
                arity: el.min(u16::MAX as u32) as u16,
                body_node: NO_NODE,
                sig_node: NO_NODE,
            };
        }

        // Parse constructors (separated by `|` or line starts in GADT `where`)
        let base_scratch = self.scratch.len();
        while !self.at_end() {
            self.eat_op(H_PIPE);
            if self.at_end() {
                break;
            }
            if self.peek_kind() == TOK_CON || self.peek_kind() == TOK_VAR {
                let ctok = self.bump();
                let c_scratch = self.scratch.len();
                if self.peek_kind() == TOK_COLON {
                    self.pos += 1;
                    let ty = self.parse_type_line_or_bar();
                    self.scratch.push(ty);
                } else {
                    while !self.at_end()
                        && !self.is_op(H_PIPE)
                        && (self.peek_flags() & FLAG_LINE_START) == 0
                    {
                        if self.is_word(H_WHERE) {
                            break;
                        }
                        let arg = self.parse_type_atom();
                        if arg == NO_NODE {
                            self.pos += 1;
                        } else {
                            self.scratch.push(arg);
                        }
                    }
                }
                let (es, el) = self.chunk.push_extra_slice(&self.scratch[c_scratch..]);
                self.scratch.truncate(c_scratch);
                let ctor = self.chunk.push_node(AST_DATA_CTOR, 0, es, el, ctok);
                self.scratch.push(ctor);
            } else {
                self.pos += 1;
            }
        }
        let (es, el) = self.chunk.push_extra_slice(&self.scratch[base_scratch..]);
        self.scratch.truncate(base_scratch);
        let root = self.chunk.push_node(tag, 0, es, el, kw);
        ParsedDeclMeta {
            mod_id,
            decl_idx,
            root_node: root,
            name_tok,
            name_hash,
            decl_tag: tag,
            flags: 0,
            arity: el.min(u16::MAX as u32) as u16,
            body_node: NO_NODE,
            sig_node: NO_NODE,
        }
    }

    fn parse_record_decl(&mut self, mod_id: u32, decl_idx: u32) -> ParsedDeclMeta {
        let kw = self.bump();
        let name_tok = if !self.at_end() { self.bump() } else { NO_NODE };
        let name_hash = if name_tok != NO_NODE { self.hash[name_tok as usize] } else { 0 };
        while !self.at_end() && !self.is_word(H_WHERE) && !self.is_op(H_EQ) && !self.is_punct(H_LBRACE) {
            self.pos += 1;
        }
        let _ = self.eat_word(H_WHERE) || self.eat_op(H_EQ);
        let _ = self.eat_punct(H_LBRACE);

        let base_scratch = self.scratch.len();
        while !self.at_end() {
            if self.eat_punct(H_RBRACE) || self.eat_punct(H_COMMA) || self.eat_punct(H_SEMI) {
                continue;
            }
            if self.peek_kind() == TOK_VAR || self.peek_kind() == TOK_CON {
                let ftok = self.bump();
                let fty = if self.peek_kind() == TOK_COLON {
                    self.pos += 1;
                    self.parse_type_field()
                } else {
                    NO_NODE
                };
                let fnode = self.chunk.push_node(AST_FIELD_DECL, 0, NO_NODE, fty, ftok);
                self.scratch.push(fnode);
            } else {
                self.pos += 1;
            }
        }
        let (es, el) = self.chunk.push_extra_slice(&self.scratch[base_scratch..]);
        self.scratch.truncate(base_scratch);
        let root = self.chunk.push_node(AST_DECL_RECORD, 0, es, el, kw);
        ParsedDeclMeta {
            mod_id,
            decl_idx,
            root_node: root,
            name_tok,
            name_hash,
            decl_tag: AST_DECL_RECORD,
            flags: 0,
            arity: el.min(u16::MAX as u32) as u16,
            body_node: NO_NODE,
            sig_node: NO_NODE,
        }
    }

    fn parse_type_decl(&mut self, mod_id: u32, decl_idx: u32) -> ParsedDeclMeta {
        let mut flags = 0u8;
        let kw = self.bump();
        let h0 = self.hash[kw as usize];
        let mut tag = AST_DECL_TYPE_ALIAS;
        if h0 == H_OPAQUE {
            flags |= AST_FLAG_OPAQUE;
            let _ = self.eat_word(H_TYPE);
        } else if h0 == H_REFINE {
            let _ = self.eat_word(H_TYPE);
        } else if self.eat_word(H_FAMILY) {
            tag = AST_DECL_TYPE_FAMILY;
        } else if self.eat_word(H_INSTANCE) {
            tag = AST_DECL_TYPE_INSTANCE;
        }

        let name_tok = if !self.at_end() { self.bump() } else { NO_NODE };
        let name_hash = if name_tok != NO_NODE { self.hash[name_tok as usize] } else { 0 };

        // Scan header to `=` or `where`
        let mut arity: u16 = 0;
        while !self.at_end() && !self.is_op(H_EQ) && !self.is_word(H_WHERE) {
            if self.peek_kind() == TOK_COLON {
                self.pos += 1;
                let _ = self.parse_type_until_kw(H_WHERE);
                break;
            }
            if (self.peek_flags() & FLAG_OPEN_DELIM) != 0 {
                self.skip_balanced();
            } else {
                self.pos += 1;
            }
            arity = arity.saturating_add(1);
        }

        if tag == AST_DECL_TYPE_FAMILY {
            let _ = self.eat_word(H_WHERE);
            let base = self.scratch.len();
            while !self.at_end() {
                let eq_tok = self.pos as u32;
                let lhs = self.parse_type_until_op(H_EQ);
                let rhs = if self.eat_op(H_EQ) {
                    self.parse_type_line_or_bar()
                } else {
                    NO_NODE
                };
                if lhs == NO_NODE && rhs == NO_NODE {
                    self.pos += 1;
                    continue;
                }
                let eq_node = self.chunk.push_node(AST_DECL_TYPE_INSTANCE, 0, lhs, rhs, eq_tok);
                self.scratch.push(eq_node);
            }
            let (es, el) = self.chunk.push_extra_slice(&self.scratch[base..]);
            self.scratch.truncate(base);
            let root = self.chunk.push_node(AST_DECL_TYPE_FAMILY, flags, es, el, kw);
            return ParsedDeclMeta {
                mod_id,
                decl_idx,
                root_node: root,
                name_tok,
                name_hash,
                decl_tag: AST_DECL_TYPE_FAMILY,
                flags,
                arity,
                body_node: NO_NODE,
                sig_node: NO_NODE,
            };
        }

        let rhs = if self.eat_op(H_EQ) {
            self.parse_type_full()
        } else {
            NO_NODE
        };
        self.pos = self.end;
        let root = self.chunk.push_node(tag, flags, NO_NODE, rhs, kw);
        ParsedDeclMeta {
            mod_id,
            decl_idx,
            root_node: root,
            name_tok,
            name_hash,
            decl_tag: tag,
            flags,
            arity,
            body_node: rhs,
            sig_node: NO_NODE,
        }
    }

    fn parse_foreign_decl(&mut self, mod_id: u32, decl_idx: u32) -> ParsedDeclMeta {
        let kw = self.bump();
        let imported = self.eat_word(H_IMPORT);
        if !imported {
            self.eat_word(H_EXPORT);
        }
        // Keep the link name separate from the local binding. Token indices
        // are already global, so only the signature is rebased (LAY_NODE_B).
        let symbol = if imported && self.is_word(fnv1a(b"ccall"))
            && self.peek_kind_at(1) == TOK_STR
        {
            self.pos as u32 + 1
        } else {
            NO_NODE
        };
        self.eat_word(fnv1a(b"ccall"));
        // Optional ABI/calling convention / symbol string
        while !self.at_end() && (self.peek_kind() == TOK_STR || self.peek_kind() == TOK_VAR) {
            if self.peek_kind() == TOK_VAR && self.peek_kind_at(1) == TOK_COLON {
                break;
            }
            self.pos += 1;
        }
        let name_tok = if !self.at_end() { self.bump() } else { NO_NODE };
        let name_hash = if name_tok != NO_NODE { self.hash[name_tok as usize] } else { 0 };
        let ty = if self.peek_kind() == TOK_COLON {
            self.pos += 1;
            self.parse_type_full()
        } else {
            NO_NODE
        };
        self.pos = self.end;
        let root = self.chunk.push_node(AST_DECL_FOREIGN, 0, symbol, ty, kw);
        ParsedDeclMeta {
            mod_id,
            decl_idx,
            root_node: root,
            name_tok,
            name_hash,
            decl_tag: AST_DECL_FOREIGN,
            flags: 0,
            arity: 0,
            body_node: NO_NODE,
            sig_node: ty,
        }
    }

    /// Parse block declarations (`signature`, `instance`, `effect`)
    /// preserving all nested method signatures & definitions in flat SoA form!
    fn parse_block_decl(&mut self, mod_id: u32, decl_idx: u32, tag: u8) -> ParsedDeclMeta {
        let kw = self.bump();
        let mut name_tok = NO_NODE;
        let mut name_hash = 0u64;
        // Scan header to `where` OR first newline at delim depth 0 (Cinch offside blocks!),
        // recording first CON (or VAR) as primary name.
        let mut hdepth = 0i32;
        while !self.at_end() && !self.is_word(H_WHERE) {
            let fl = self.peek_flags();
            if hdepth == 0 && self.pos > kw as usize && (fl & FLAG_LINE_START) != 0 {
                break;
            }
            if (fl & FLAG_OPEN_DELIM) != 0 {
                hdepth += 1;
            } else if (fl & FLAG_CLOSE_DELIM) != 0 && hdepth > 0 {
                hdepth -= 1;
            }
            let k = self.peek_kind();
            if name_tok == NO_NODE && (k == TOK_CON || k == TOK_VAR) {
                name_tok = self.pos as u32;
                name_hash = self.peek_hash();
            }
            self.pos += 1;
        }
        let _ = self.eat_word(H_WHERE);

        // Parse indented body items by column alignment!
        let base = self.scratch.len();
        if !self.at_end() {
            let item_col = self.peek_col();
            while !self.at_end() {
                let item_start = self.pos;
                // Find next token at `<= item_col` on a new line at delim depth 0
                let mut depth = 0i32;
                let mut scan = item_start;
                while scan < self.end {
                    let fl = unsafe { *self.flags.get_unchecked(scan) };
                    if scan > item_start && depth == 0 && (fl & FLAG_LINE_START) != 0 {
                        if unsafe { *self.col.get_unchecked(scan) } <= item_col {
                            break;
                        }
                    }
                    if (fl & FLAG_OPEN_DELIM) != 0 {
                        depth += 1;
                    } else if (fl & FLAG_CLOSE_DELIM) != 0 && depth > 0 {
                        depth -= 1;
                    }
                    scan += 1;
                }
                let saved_end = self.end;
                self.end = scan;
                let sub = self.parse_value_decl_node();
                self.scratch.push(sub);
                self.pos = scan;
                self.end = saved_end;
            }
        }
        let (es, el) = self.chunk.push_extra_slice(&self.scratch[base..]);
        self.scratch.truncate(base);
        let root = self.chunk.push_node(tag, 0, es, el, kw);
        ParsedDeclMeta {
            mod_id,
            decl_idx,
            root_node: root,
            name_tok,
            name_hash,
            decl_tag: tag,
            flags: 0,
            arity: el.min(u16::MAX as u32) as u16,
            body_node: NO_NODE,
            sig_node: NO_NODE,
        }
    }

    fn parse_named_body_decl(&mut self, mod_id: u32, decl_idx: u32, tag: u8) -> ParsedDeclMeta {
        let kw = self.bump();
        let name_tok = if !self.at_end() && matches!(self.peek_kind(), TOK_VAR | TOK_CON) {
            self.bump()
        } else {
            NO_NODE
        };
        let name_hash = if name_tok != NO_NODE { self.hash[name_tok as usize] } else { 0 };

        let mut sig_node = NO_NODE;
        let mut body_node = NO_NODE;
        while !self.at_end() && !self.is_op(H_EQ) && self.peek_kind() != TOK_COLON {
            if (self.peek_flags() & FLAG_OPEN_DELIM) != 0 {
                self.skip_balanced();
            } else {
                self.pos += 1;
            }
        }
        if self.peek_kind() == TOK_COLON {
            self.pos += 1;
            sig_node = self.parse_type_until(|kind, hash| {
                (kind == TOK_OP && hash == H_EQ) ||
                    (tag == AST_DECL_PRIM && (hash == fnv1a(b"llvm") || hash == fnv1a(b"unsafe")))
            });
        }
        if self.eat_op(H_EQ) {
            body_node = self.parse_expr(0);
        }
        self.pos = self.end;
        let root = self.chunk.push_node(tag, 0, sig_node, body_node, kw);
        ParsedDeclMeta {
            mod_id,
            decl_idx,
            root_node: root,
            name_tok,
            name_hash,
            decl_tag: tag,
            flags: 0,
            arity: 0,
            body_node,
            sig_node,
        }
    }

    fn parse_value_decl(&mut self, mod_id: u32, decl_idx: u32) -> ParsedDeclMeta {
        let start_tok = self.pos as u32;
        let mut name_tok = start_tok;
        let mut name_hash = self.peek_hash();

        // Operator signature/definition `(+) : ...` or `(+)`
        if self.is_punct(H_LPAREN) && self.peek_kind_at(1) == TOK_OP && self.peek_hash_at(2) == H_RPAREN {
            name_tok = (self.pos + 1) as u32;
            name_hash = self.peek_hash_at(1);
            self.pos += 3;
        } else if matches!(self.peek_kind(), TOK_VAR | TOK_CON) {
            self.pos += 1;
        }

        // Case 1: Type signature `foo : Type`
        if self.peek_kind() == TOK_COLON {
            self.pos += 1;
            let ty = self.parse_type_full();
            self.pos = self.end;
            let root = self.chunk.push_node(AST_DECL_VAL_SIG, 0, NO_NODE, ty, name_tok);
            return ParsedDeclMeta {
                mod_id,
                decl_idx,
                root_node: root,
                name_tok,
                name_hash,
                decl_tag: AST_DECL_VAL_SIG,
                flags: 0,
                arity: 0,
                body_node: NO_NODE,
                sig_node: ty,
            };
        }

        // Case 2: Function / value equation `foo p1 p2 ... = expr [where ...]`
        let pat_base = self.scratch.len();
        let mut arity: u16 = 0;
        let mut sig_node = NO_NODE;
        while !self.at_end() && !self.is_op(H_EQ) && !self.is_op(H_PIPE) {
            if self.peek_kind() == TOK_COLON {
                self.pos += 1;
                sig_node = self.parse_type_until_op(H_EQ);
                break;
            }
            let p = self.parse_pat_atom();
            if p == NO_NODE {
                self.pos += 1;
            } else {
                self.scratch.push(p);
                arity = arity.saturating_add(1);
            }
        }
        let pat_node = if self.scratch.len() > pat_base {
            let (es, el) = self.chunk.push_extra_slice(&self.scratch[pat_base..]);
            self.scratch.truncate(pat_base);
            self.chunk.push_node(AST_PAT_TUPLE, 0, es, el, name_tok)
        } else {
            NO_NODE
        };

        let body = if self.eat_op(H_EQ) {
            self.parse_expr_with_where()
        } else if self.is_op(H_PIPE) {
            // Guarded RHS `| cond = e1 | otherwise = e2`
            self.parse_guarded_rhs()
        } else {
            NO_NODE
        };
        self.pos = self.end;
        let root = self.chunk.push_node(AST_DECL_VAL_DEF, 0, pat_node, body, name_tok);
        ParsedDeclMeta {
            mod_id,
            decl_idx,
            root_node: root,
            name_tok,
            name_hash,
            decl_tag: AST_DECL_VAL_DEF,
            flags: 0,
            arity,
            body_node: body,
            sig_node,
        }
    }

    fn parse_value_decl_node(&mut self) -> u32 {
        if self.at_end() {
            return NO_NODE;
        }
        let m = self.parse_value_decl(0, 0);
        m.root_node
    }

    fn parse_guarded_rhs(&mut self) -> u32 {
        let start_tok = self.pos as u32;
        let base = self.scratch.len();
        while self.eat_op(H_PIPE) {
            let guard_tok = self.pos as u32;
            let cond = self.parse_expr_until_eq();
            let rhs = if self.eat_op(H_EQ) {
                self.parse_expr_with_where()
            } else {
                NO_NODE
            };
            let alt = self.chunk.push_node(AST_EXPR_CASE_ALT, 0, cond, rhs, guard_tok);
            self.scratch.push(alt);
        }
        let (es, el) = self.chunk.push_extra_slice(&self.scratch[base..]);
        self.scratch.truncate(base);
        self.chunk.push_node(AST_EXPR_CASE, 0, es, el, start_tok)
    }

    // ── Expression parser (Pratt precedence + offside-aware blocks) ─────────

    fn parse_expr_with_where(&mut self) -> u32 {
        let e = self.parse_expr(0);
        if self.is_word(H_WHERE) {
            let wtok = self.bump();
            let base = self.scratch.len();
            if !self.at_end() {
                let wcol = self.peek_col();
                while !self.at_end() {
                    if (self.peek_flags() & FLAG_LINE_START) != 0 && self.peek_col() < wcol {
                        break;
                    }
                    let item_start = self.pos;
                    let mut depth = 0i32;
                    let mut scan = item_start;
                    while scan < self.end {
                        let fl = unsafe { *self.flags.get_unchecked(scan) };
                        if scan > item_start && depth == 0 && (fl & FLAG_LINE_START) != 0 {
                            if unsafe { *self.col.get_unchecked(scan) } <= wcol {
                                break;
                            }
                        }
                        if (fl & FLAG_OPEN_DELIM) != 0 {
                            depth += 1;
                        } else if (fl & FLAG_CLOSE_DELIM) != 0 && depth > 0 {
                            depth -= 1;
                        }
                        scan += 1;
                    }
                    let saved_end = self.end;
                    self.end = scan;
                    let decl = self.parse_value_decl(0, 0);
                    if decl.decl_tag == AST_DECL_VAL_DEF && decl.body_node != NO_NODE {
                        // Lower local equations through the same bindings and
                        // closure conversion as explicit let-bound lambdas.
                        let tok = decl.name_tok;
                        let params = self.chunk.data_a[decl.root_node as usize];
                        let mut rhs = decl.body_node;
                        if params != NO_NODE {
                            let start = self.chunk.data_a[params as usize];
                            let count = self.chunk.data_b[params as usize];
                            for i in (start..start + count).rev() {
                                let arg = self.chunk.extra[i as usize];
                                rhs = self.chunk.push_node(AST_EXPR_LAM, 0, arg, rhs, tok);
                            }
                        }
                        let pat = self.chunk.push_node(AST_PAT_VAR, 0, NO_NODE, NO_NODE, tok);
                        let bind = self.chunk.push_node(AST_EXPR_DO_BIND, 0, pat, rhs, tok);
                        self.scratch.push(bind);
                    }
                    self.pos = scan;
                    self.end = saved_end;
                }
            }
            let (es, el) = self.chunk.push_extra_slice(&self.scratch[base..]);
            self.scratch.truncate(base);
            let wlist = self.chunk.push_node(AST_EXPR_DO, 0, es, el, wtok);
            return self.chunk.push_node(AST_EXPR_LET, AST_FLAG_HAS_WHERE, wlist, e, wtok);
        }
        e
    }

    fn parse_expr_until_eq(&mut self) -> u32 {
        // Parse expression stopping at `=` (used in guard conditions / let bindings)
        let mut lhs = self.parse_app_expr();
        while !self.at_end() {
            if self.peek_kind() == TOK_OP {
                let h = self.peek_hash();
                if h == H_EQ || h == H_PIPE || h == H_ARROW || h == H_LARROW {
                    break;
                }
                let op_tok = self.bump();
                let rhs = self.parse_app_expr();
                lhs = self.chunk.push_node(AST_EXPR_BINOP, 0, lhs, rhs, op_tok);
            } else {
                break;
            }
        }
        lhs
    }

    // A type annotation touches the preceding token. The same colon after
    // whitespace is right-associative list construction in terms and patterns.
    fn list_cons(&self) -> bool {
        self.peek_kind() == TOK_COLON && self.pos > 0
            && self.off[self.pos - 1] + u32::from(self.len[self.pos - 1]) < self.off[self.pos]
    }

    fn parse_expr(&mut self, min_prec: u8) -> u32 {
        let mut lhs = self.parse_app_expr();
        if lhs == NO_NODE {
            return NO_NODE;
        }
        loop {
            if self.at_end() {
                break;
            }
            // Type annotation `e: T`
            if self.peek_kind() == TOK_COLON && !self.list_cons() && min_prec == 0 {
                let ctok = self.bump();
                let ty = self.parse_type_full();
                lhs = self.chunk.push_node(AST_EXPR_ANN, 0, lhs, ty, ctok);
                continue;
            }
            if self.peek_kind() != TOK_OP && self.peek_kind() != TOK_QUAL_SLASH && !self.list_cons() {
                break;
            }
            let h = self.peek_hash();
            if h == H_EQ || h == H_PIPE || h == H_ARROW || h == H_FAT_ARROW || h == H_LARROW {
                break;
            }
            let (prec, right_assoc) = op_prec(h);
            if prec < min_prec {
                break;
            }
            let op_tok = self.bump();
            let next_min = if right_assoc { prec } else { prec + 1 };
            let rhs = self.parse_expr(next_min);
            lhs = self.chunk.push_node(AST_EXPR_BINOP, 0, lhs, rhs, op_tok);
        }
        lhs
    }

    fn parse_app_expr(&mut self) -> u32 {
        if self.at_end() {
            return NO_NODE;
        }
        // Prefix forms: `\`, `let`, `if`, `case`, `do`, `handle`, unary `-`
        if self.is_punct(H_BSLASH) {
            return self.parse_lam_expr();
        }
        if self.peek_kind() == TOK_WORD {
            match self.peek_hash() {
                H_LET => return self.parse_let_expr(),
                H_IF => return self.parse_if_expr(),
                H_CASE => return self.parse_case_expr(),
                H_DO => return self.parse_do_expr(),
                H_HANDLE => return self.parse_handle_expr(),
                _ => {}
            }
        }
        if self.is_op(H_MINUS) {
            let mtok = self.bump();
            let inner = self.parse_app_expr();
            return self.chunk.push_node(AST_EXPR_NEG, 0, inner, NO_NODE, mtok);
        }

        let mut head = self.parse_postfix_expr();
        if head == NO_NODE {
            return NO_NODE;
        }
        while !self.at_end() {
            // Stop juxtaposition at closing delims, keywords, commas, semicolons, ops, or `|`
            if !self.starts_atom_expr() {
                break;
            }
            let atok = self.pos as u32;
            let arg = self.parse_postfix_expr();
            if arg == NO_NODE {
                break;
            }
            head = self.chunk.push_node(AST_EXPR_APP, 0, head, arg, atok);
        }
        head
    }

    #[inline(always)]
    fn starts_atom_expr(&self) -> bool {
        if self.at_end() {
            return false;
        }
        match self.peek_kind() {
            TOK_VAR | TOK_CON | TOK_INT | TOK_FLOAT | TOK_STR | TOK_CHAR | TOK_TICK_NAME
            | TOK_TICK_TYPE | TOK_PRIM_FRAG => true,
            TOK_PUNCT => {
                let h = self.peek_hash();
                h == H_LPAREN || h == H_LBRACK || h == H_LBRACE || h == H_LQUOTE || h == H_BSLASH
            }
            TOK_WORD => {
                let h = self.peek_hash();
                h == H_LET || h == H_IF || h == H_CASE || h == H_DO || h == H_HANDLE
            }
            _ => false,
        }
    }

    fn parse_postfix_expr(&mut self) -> u32 {
        let mut base = self.parse_atom_expr();
        if base == NO_NODE {
            return NO_NODE;
        }
        while !self.at_end() {
            if self.peek_kind() == TOK_PROJ_DOT || self.peek_kind() == TOK_OPTIC_DOT {
                let _dot = self.bump();
                if !self.at_end() {
                    let ftok = self.bump();
                    base = self.chunk.push_node(AST_EXPR_PROJ, 0, base, NO_NODE, ftok);
                }
            } else {
                break;
            }
        }
        base
    }

    fn parse_atom_expr(&mut self) -> u32 {
        if self.at_end() {
            return NO_NODE;
        }
        let k = self.peek_kind();
        match k {
            TOK_VAR => {
                let t = self.bump();
                self.chunk.push_node(AST_EXPR_VAR, 0, NO_NODE, NO_NODE, t)
            }
            TOK_CON => {
                let t = self.bump();
                // Qualified name `Mod/ident` or `A.B/ident`
                if self.peek_kind() == TOK_QUAL_SLASH {
                    self.pos += 1;
                    let member = if !self.at_end() { self.bump() } else { NO_NODE };
                    return self.chunk.push_node(AST_EXPR_QUAL, 0, t, member, t);
                }
                self.chunk.push_node(AST_EXPR_CON, 0, NO_NODE, NO_NODE, t)
            }
            TOK_INT => {
                let t = self.bump();
                self.chunk.push_node(AST_EXPR_LIT_INT, 0, NO_NODE, NO_NODE, t)
            }
            TOK_FLOAT => {
                let t = self.bump();
                self.chunk.push_node(AST_EXPR_LIT_FLOAT, 0, NO_NODE, NO_NODE, t)
            }
            TOK_STR => {
                let t = self.bump();
                self.chunk.push_node(AST_EXPR_LIT_STR, 0, NO_NODE, NO_NODE, t)
            }
            TOK_CHAR => {
                let t = self.bump();
                self.chunk.push_node(AST_EXPR_LIT_CHAR, 0, NO_NODE, NO_NODE, t)
            }
            TOK_TICK_NAME | TOK_TICK_TYPE | TOK_PRIM_FRAG => {
                let t = self.bump();
                self.chunk.push_node(AST_EXPR_VAR, 0, NO_NODE, NO_NODE, t)
            }
            TOK_PUNCT => {
                let h = self.peek_hash();
                if h == H_LPAREN {
                    let lp = self.bump();
                    if self.eat_punct(H_RPAREN) {
                        return self.chunk.push_node(AST_EXPR_TUPLE, 0, 0, 0, lp);
                    }
                    // Operator section `(+)` or `(+ 1)`
                    if self.peek_kind() == TOK_OP && self.peek_hash_at(1) == H_RPAREN {
                        let ot = self.bump();
                        self.pos += 1;
                        return self.chunk.push_node(AST_EXPR_VAR, AST_FLAG_INFIX, NO_NODE, NO_NODE, ot);
                    }
                    let first = self.parse_expr(0);
                    if !self.is_punct(H_COMMA) {
                        let _ = self.eat_punct(H_RPAREN);
                        return first;
                    }
                    let base = self.scratch.len();
                    self.scratch.push(first);
                    while self.eat_punct(H_COMMA) {
                        if self.is_punct(H_RPAREN) {
                            break;
                        }
                        let elem = self.parse_expr(0);
                        if elem != NO_NODE {
                            self.scratch.push(elem);
                        }
                    }
                    let _ = self.eat_punct(H_RPAREN);
                    let (es, el) = self.chunk.push_extra_slice(&self.scratch[base..]);
                    self.scratch.truncate(base);
                    return self.chunk.push_node(AST_EXPR_TUPLE, 0, es, el, lp);
                }
                if h == H_LBRACK {
                    let lb = self.bump();
                    let base = self.scratch.len();
                    while !self.at_end() && !self.is_punct(H_RBRACK) {
                        let elem = self.parse_expr(0);
                        if elem != NO_NODE {
                            self.scratch.push(elem);
                        } else {
                            self.pos += 1;
                        }
                        let _ = self.eat_punct(H_COMMA);
                    }
                    let _ = self.eat_punct(H_RBRACK);
                    let (es, el) = self.chunk.push_extra_slice(&self.scratch[base..]);
                    self.scratch.truncate(base);
                    return self.chunk.push_node(AST_EXPR_LIST, 0, es, el, lb);
                }
                if h == H_LBRACE {
                    let lb = self.bump();
                    let base = self.scratch.len();
                    while !self.at_end() && !self.is_punct(H_RBRACE) {
                        let ftok = self.pos as u32;
                        if self.eat_op(H_DOTDOT) {
                            let value = self.parse_expr(0);
                            let spread = self.chunk.push_node(AST_EXPR_SPREAD, 0, NO_NODE, value, ftok);
                            self.scratch.push(spread);
                        } else if matches!(self.peek_kind(), TOK_VAR | TOK_CON) && self.peek_hash_at(1) == H_EQ {
                            self.pos += 2;
                            let val = self.parse_expr(0);
                            let finit = self.chunk.push_node(AST_EXPR_FIELD_INIT, 0, NO_NODE, val, ftok);
                            self.scratch.push(finit);
                        } else {
                            let e = self.parse_expr(0);
                            if e != NO_NODE {
                                self.scratch.push(e);
                            } else {
                                self.pos += 1;
                            }
                        }
                        let _ = self.eat_punct(H_COMMA) || self.eat_op(H_PIPE);
                    }
                    let _ = self.eat_punct(H_RBRACE);
                    let (es, el) = self.chunk.push_extra_slice(&self.scratch[base..]);
                    self.scratch.truncate(base);
                    return self.chunk.push_node(AST_EXPR_RECORD, 0, es, el, lb);
                }
                if h == H_LQUOTE {
                    let lq = self.bump();
                    let mut depth = 1i32;
                    while !self.at_end() && depth > 0 {
                        if self.is_punct(H_LQUOTE) {
                            depth += 1;
                        } else if self.is_punct(H_RQUOTE) {
                            depth -= 1;
                        }
                        self.pos += 1;
                    }
                    return self.chunk.push_node(AST_EXPR_QUOTE, 0, lq, self.pos as u32, lq);
                }
                if h == H_BSLASH {
                    return self.parse_lam_expr();
                }
                NO_NODE
            }
            TOK_WORD => match self.peek_hash() {
                H_LET => self.parse_let_expr(),
                H_IF => self.parse_if_expr(),
                H_CASE => self.parse_case_expr(),
                H_DO => self.parse_do_expr(),
                H_HANDLE => self.parse_handle_expr(),
                _ => NO_NODE,
            },
            _ => NO_NODE,
        }
    }

    fn parse_lam_expr(&mut self) -> u32 {
        let bs = self.bump();
        let base = self.scratch.len();
        while !self.at_end() && !self.is_op(H_ARROW) {
            let p = self.parse_pat_atom();
            if p == NO_NODE {
                self.pos += 1;
            } else {
                self.scratch.push(p);
            }
        }
        let _ = self.eat_op(H_ARROW);
        // A sequence of parameters is curried. Only an explicit tuple
        // pattern destructures one argument.
        if self.scratch.len() == base {
            let unit = self.chunk.push_node(AST_PAT_TUPLE, 0, 0, 0, bs);
            self.scratch.push(unit);
        }
        let body = self.parse_expr(0);
        self.curry_parameters(base, body, bs)
    }

    fn curry_parameters(&mut self, base: usize, mut body: u32, bs: u32) -> u32 {
        while self.scratch.len() > base {
            let pat = self.scratch.pop().unwrap();
            body = self.chunk.push_node(AST_EXPR_LAM, 0, pat, body, bs);
        }
        body
    }

    // Both expression lets and pure groups in do blocks establish
    // layout at the first pattern. Append every binding to the caller's
    // scratch range so a do block keeps its flat statement array.
    fn parse_let_bindings(&mut self, in_do: bool) {
        // A first binding on the same line as `let` establishes layout
        // just like one on the following line.
        let block_col = self.peek_col();
        while !self.at_end() && !self.is_word(H_IN) {
            let btok = self.pos as u32;
            let pat = self.parse_pat_atom();
            // A named local function binds the name to a lambda. The
            // parameters belong to that lambda, not the surrounding let.
            let params = self.scratch.len();
            if self.chunk.tag.get(pat as usize) == Some(&AST_PAT_VAR) {
                while self.starts_pat_atom() && !self.is_word(H_IN)
                    && (self.peek_flags() & FLAG_LINE_START == 0 || self.peek_col() > block_col) {
                    let arg = self.parse_pat_atom();
                    if arg == NO_NODE { break; }
                    self.scratch.push(arg);
                }
            }
            if self.peek_kind() == TOK_COLON {
                self.pos += 1;
                let _ = self.parse_type_until_op(H_EQ);
            }
            if self.eat_op(H_EQ) {
                let (scan, _) = self.layout_end(block_col, false);
                let saved_end = self.end;
                self.end = scan;
                let rhs = self.parse_expr(0);
                let rhs = self.curry_parameters(params, rhs, btok);
                // Nested cases consume their own semicolons. Leave a
                // separator between bindings for the enclosing loop.
                self.end = saved_end;
                let bind = self.chunk.push_node(AST_EXPR_DO_BIND, u8::from(in_do), pat, rhs, btok);
                self.scratch.push(bind);
            } else if pat != NO_NODE {
                self.scratch.truncate(params);
                self.scratch.push(pat);
            } else {
                self.pos += 1;
            }
            let _ = self.eat_punct(H_SEMI);
        }
    }

    fn parse_let_expr(&mut self) -> u32 {
        let kw = self.bump();
        let base = self.scratch.len();
        self.parse_let_bindings(false);
        let _ = self.eat_word(H_IN);
        let (es, el) = self.chunk.push_extra_slice(&self.scratch[base..]);
        self.scratch.truncate(base);
        let binds = self.chunk.push_node(AST_EXPR_DO, 0, es, el, kw);
        let body = self.parse_expr(0);
        self.chunk.push_node(AST_EXPR_LET, 0, binds, body, kw)
    }

    fn parse_if_expr(&mut self) -> u32 {
        let kw = self.bump();
        let cond = self.parse_expr(0);
        let _ = self.eat_word(H_THEN);
        let t_br = self.parse_expr(0);
        let _ = self.eat_word(H_ELSE);
        let e_br = self.parse_expr(0);
        let (es, el) = self.chunk.push_extra_slice(&[cond, t_br, e_br]);
        self.chunk.push_node(AST_EXPR_IF, 0, es, el, kw)
    }

    // Bound a let binding, case arm or do statement at its enclosing layout. A semicolon
    // inside a let RHS belongs to that expression until the matching "in".
    fn layout_end(&self, column: u16, stop_at_semi: bool) -> (usize, Option<usize>) {
        let mut bind = None;
        let mut pattern_prefix = true;
        let mut nested_block = false;
        let rhs_start = self.pos;
        let mut scan = rhs_start;
        let mut depth = 0i32;
        let mut if_depth = 0i32;
        let mut let_depth = 0i32;
        while scan < self.end {
            let fl = unsafe { *self.flags.get_unchecked(scan) };
            let h = unsafe { *self.hash.get_unchecked(scan) };
            let k = unsafe { *self.kind.get_unchecked(scan) };
            if depth == 0 {
                if k == TOK_PUNCT && (h == H_RPAREN || h == H_RBRACK || h == H_RBRACE || (stop_at_semi && !nested_block && h == H_SEMI && let_depth == 0)) {
                    break;
                }
                if k == TOK_WORD && h == H_IN && let_depth == 0 {
                    break;
                }
                if (fl & FLAG_LINE_START) != 0 && scan > rhs_start && if_depth == 0 && let_depth == 0 {
                    if unsafe { *self.col.get_unchecked(scan) } <= column {
                        break;
                    }
                }
                // An inline case or do owns its separators up to the
                // enclosing layout boundary. Its parser splits the arms.
                if k == TOK_WORD && let_depth == 0 && matches!(h, H_CASE | H_DO) {
                    nested_block = true;
                }
                // Only a pattern prefix may introduce a bind. An arrow in
                // a nested case arm or do block belongs to that expression.
                if pattern_prefix && k == TOK_OP && h == H_LARROW {
                    bind = Some(scan);
                    pattern_prefix = false;
                } else if k == TOK_WORD || (k == TOK_OP && h == H_ARROW) {
                    pattern_prefix = false;
                }
                if k == TOK_WORD {
                    if h == H_IF {
                        if_depth += 1;
                    } else if h == H_ELSE && if_depth > 0 {
                        if_depth -= 1;
                    } else if h == H_LET {
                        let_depth += 1;
                    } else if h == H_IN && let_depth > 0 {
                        let_depth -= 1;
                    }
                }
            }
            if (fl & FLAG_OPEN_DELIM) != 0 {
                depth += 1;
            } else if (fl & FLAG_CLOSE_DELIM) != 0 && depth > 0 {
                depth -= 1;
            }
            scan += 1;
        }
        (scan, bind)
    }

    fn parse_case_expr(&mut self) -> u32 {
        let kw = self.bump();
        let scrut = self.parse_expr(0);
        let _ = self.eat_word(H_OF);
        let base = self.scratch.len();
        self.scratch.push(scrut);
        if !self.at_end() {
            let alt_col = self.peek_col();
            while !self.at_end() {
                if (self.peek_flags() & FLAG_LINE_START) != 0 && self.peek_col() < alt_col {
                    break;
                }
                if self.is_punct(H_RPAREN) || self.is_punct(H_RBRACK) || self.is_punct(H_RBRACE) || self.is_word(H_IN) || self.is_word(H_ELSE) || self.is_word(H_WHERE) {
                    break;
                }
                let atok = self.pos as u32;
                let pat = self.parse_pat_full();
                let guard = if self.eat_op(H_PIPE) { self.parse_expr(0) } else { NO_NODE };
                if self.eat_op(H_ARROW) {
                    let (scan, _) = self.layout_end(alt_col, true);
                    let saved_end = self.end;
                    self.end = scan;
                    let rhs = self.parse_expr(0);
                    self.pos = scan;
                    self.end = saved_end;
                    let rhs = if guard == NO_NODE { rhs } else {
                        self.chunk.push_node(AST_EXPR_GUARDED, 0, guard, rhs, atok)
                    };
                    let alt = self.chunk.push_node(AST_EXPR_CASE_ALT, 0, pat, rhs, atok);
                    self.scratch.push(alt);
                } else if pat == NO_NODE {
                    break;
                }
                let _ = self.eat_punct(H_SEMI);
            }
        }
        let (es, el) = self.chunk.push_extra_slice(&self.scratch[base..]);
        self.scratch.truncate(base);
        self.chunk.push_node(AST_EXPR_CASE, 0, es, el, kw)
    }

    fn parse_do_expr(&mut self) -> u32 {
        let kw = self.bump();
        let base = self.scratch.len();
        if !self.at_end() {
            let stmt_col = self.peek_col();
            while !self.at_end() {
                if (self.peek_flags() & FLAG_LINE_START) != 0 && self.peek_col() < stmt_col {
                    break;
                }
                if self.is_punct(H_RPAREN) || self.is_punct(H_RBRACK) || self.is_punct(H_RBRACE) || self.is_word(H_ELSE) || self.is_word(H_IN) || self.is_word(H_WHERE) {
                    break;
                }
                let stok = self.pos as u32;
                let is_let = self.eat_word(H_LET);
                let (end, bind) = self.layout_end(stmt_col, true);
                if self.pos >= end { break; }
                let saved_end = self.end;
                self.end = end;
                let stmt = if is_let {
                    self.parse_let_bindings(true);
                    NO_NODE
                } else if let Some(arrow) = bind {
                    self.end = arrow;
                    let pat = self.parse_pat_full();
                    self.end = end;
                    self.pos = arrow + 1;
                    let rhs = self.parse_expr(0);
                    self.chunk.push_node(AST_EXPR_DO_BIND, 0, pat, rhs, stok)
                } else {
                    self.parse_expr(0)
                };
                self.end = saved_end;
                self.pos = end;
                if stmt != NO_NODE { self.scratch.push(stmt); }
                let _ = self.eat_punct(H_SEMI);
            }
        }
        let (es, el) = self.chunk.push_extra_slice(&self.scratch[base..]);
        self.scratch.truncate(base);
        self.chunk.push_node(AST_EXPR_DO, 0, es, el, kw)
    }

    fn parse_handle_expr(&mut self) -> u32 {
        let kw = self.bump();
        let body = self.parse_expr(0);
        let _ = self.eat_word(H_WITH);
        let handler = self.parse_expr(0);
        let (es, el) = self.chunk.push_extra_slice(&[body, handler]);
        self.chunk.push_node(AST_EXPR_HANDLE, 0, es, el, kw)
    }

    // ── Type parser ─────────────────────────────────────────────────────────

    fn parse_type_full(&mut self) -> u32 {
        self.parse_type_arrow()
    }

    fn parse_type_until_op(&mut self, stop_op: u64) -> u32 {
        self.parse_type_until(|kind, hash| kind == TOK_OP && hash == stop_op)
    }

    fn parse_type_until_kw(&mut self, stop_kw: u64) -> u32 {
        self.parse_type_until(|kind, hash| kind == TOK_WORD && hash == stop_kw)
    }

    fn parse_type_until(&mut self, stop: impl Fn(u8, u64) -> bool) -> u32 {
        let saved_end = self.end;
        let mut depth = 0i32;
        let mut scan = self.pos;
        while scan < saved_end {
            let fl = self.flags[scan];
            if depth == 0 && stop(self.kind[scan], self.hash[scan]) { break; }
            if (fl & FLAG_OPEN_DELIM) != 0 {
                depth += 1;
            } else if (fl & FLAG_CLOSE_DELIM) != 0 && depth > 0 {
                depth -= 1;
            }
            scan += 1;
        }
        self.end = scan;
        let ty = self.parse_type_full();
        self.pos = scan;
        self.end = saved_end;
        ty
    }

    fn parse_type_line_or_bar(&mut self) -> u32 {
        let saved_end = self.end;
        let mut depth = 0i32;
        let mut scan = self.pos;
        while scan < saved_end {
            let fl = unsafe { *self.flags.get_unchecked(scan) };
            if depth == 0 {
                if scan > self.pos && (fl & FLAG_LINE_START) != 0 {
                    break;
                }
                if unsafe { *self.kind.get_unchecked(scan) } == TOK_OP
                    && unsafe { *self.hash.get_unchecked(scan) } == H_PIPE
                {
                    break;
                }
            }
            if (fl & FLAG_OPEN_DELIM) != 0 {
                depth += 1;
            } else if (fl & FLAG_CLOSE_DELIM) != 0 && depth > 0 {
                depth -= 1;
            }
            scan += 1;
        }
        self.end = scan;
        let ty = self.parse_type_full();
        self.pos = scan;
        self.end = saved_end;
        ty
    }

    fn parse_type_field(&mut self) -> u32 {
        let saved_end = self.end;
        let mut depth = 0i32;
        let mut scan = self.pos;
        while scan < saved_end {
            let fl = unsafe { *self.flags.get_unchecked(scan) };
            if depth == 0 {
                if scan > self.pos && (fl & FLAG_LINE_START) != 0 {
                    break;
                }
                let k = unsafe { *self.kind.get_unchecked(scan) };
                let h = unsafe { *self.hash.get_unchecked(scan) };
                if k == TOK_PUNCT && (h == H_COMMA || h == H_RBRACE || h == H_SEMI) {
                    break;
                }
            }
            if (fl & FLAG_OPEN_DELIM) != 0 {
                depth += 1;
            } else if (fl & FLAG_CLOSE_DELIM) != 0 && depth > 0 {
                depth -= 1;
            }
            scan += 1;
        }
        self.end = scan;
        let ty = self.parse_type_full();
        self.pos = scan;
        self.end = saved_end;
        ty
    }

    fn parse_type_arrow(&mut self) -> u32 {
        if self.at_end() {
            return NO_NODE;
        }
        if self.is_word(H_FORALL) || self.is_word(H_EXISTS) {
            let kw = self.bump();
            while !self.at_end() && self.peek_kind() != TOK_PROJ_DOT && !self.is_op(H_ARROW) {
                if (self.peek_flags() & FLAG_OPEN_DELIM) != 0 {
                    self.skip_balanced();
                } else {
                    self.pos += 1;
                }
            }
            let _ = self.peek_kind() == TOK_PROJ_DOT && { self.pos += 1; true };
            let body = self.parse_type_arrow();
            return self.chunk.push_node(AST_TY_FORALL, 0, NO_NODE, body, kw);
        }
        let lhs = self.parse_type_app();
        if lhs == NO_NODE {
            return NO_NODE;
        }
        if self.is_op(H_ARROW) || self.is_op(H_FAT_ARROW) {
            let atok = self.bump();
            let rhs = self.parse_type_arrow();
            if self.hash[atok as usize] == H_FAT_ARROW {
                return self.chunk.push_node(AST_TY_USING, 0, rhs, lhs, atok);
            }
            return self.chunk.push_node(AST_TY_ARROW, 0, lhs, rhs, atok);
        }
        if self.is_word(H_USING) {
            let utok = self.bump();
            let ctx = self.parse_type_arrow();
            return self.chunk.push_node(AST_TY_USING, 0, lhs, ctx, utok);
        }
        lhs
    }

    fn parse_type_app(&mut self) -> u32 {
        let mut head = self.parse_type_atom();
        if head == NO_NODE {
            return NO_NODE;
        }
        // [E] F a is a suspended (F a), never ([E] F) a. Keep the
        // bracket node for effect checks and group the entire application
        // so constructor projections see the original type arguments.
        if self.chunk.tag[head as usize] == AST_TY_LIST && !self.at_end()
            && (matches!(self.peek_kind(), TOK_CON | TOK_VAR | TOK_INT | TOK_STR)
                || self.is_punct(H_LPAREN) || self.is_punct(H_LBRACE) || self.is_punct(H_LBRACK))
            && !self.is_word(H_USING) && !self.is_word(H_WHERE)
        {
            let atok = self.pos as u32;
            let result = self.parse_type_app();
            return self.chunk.push_node(AST_TY_APP, AST_FLAG_EFFECTFUL, head, result, atok);
        }
        while !self.at_end() {
            if self.is_op(H_ARROW)
                || self.is_op(H_FAT_ARROW)
                || self.is_op(H_EQ)
                || self.is_op(H_PIPE)
                || self.is_word(H_USING)
                || self.is_word(H_WHERE)
            {
                break;
            }
            let atok = self.pos as u32;
            let arg = self.parse_type_atom();
            if arg == NO_NODE {
                break;
            }
            head = self.chunk.push_node(AST_TY_APP, 0, head, arg, atok);
        }
        head
    }

    // Each named domain (x: T) contributes its type, including every
    // element of a tuple of constraints.
    fn parse_domain(&mut self) -> u32 {
        if self.peek_kind() == TOK_VAR && self.peek_kind_at(1) == TOK_COLON {
            self.pos += 2;
        }
        self.parse_type_arrow()
    }

    fn parse_type_atom(&mut self) -> u32 {
        if self.at_end() {
            return NO_NODE;
        }
        match self.peek_kind() {
            TOK_VAR => {
                let t = self.bump();
                self.chunk.push_node(AST_TY_VAR, 0, NO_NODE, NO_NODE, t)
            }
            TOK_CON => {
                let t = self.bump();
                if self.peek_kind() == TOK_QUAL_SLASH {
                    self.pos += 1;
                    let member = if !self.at_end() { self.bump() } else { NO_NODE };
                    return self.chunk.push_node(AST_TY_QUAL, 0, t, member, t);
                }
                self.chunk.push_node(AST_TY_CON, 0, NO_NODE, NO_NODE, t)
            }
            TOK_INT | TOK_STR => {
                let t = self.bump();
                self.chunk.push_node(AST_TY_LIT, 0, NO_NODE, NO_NODE, t)
            }
            TOK_PUNCT => {
                let h = self.peek_hash();
                if h == H_LPAREN {
                    let lp = self.bump();
                    if self.eat_punct(H_RPAREN) {
                        return self.chunk.push_node(AST_TY_TUPLE, 0, 0, 0, lp);
                    }
                    let first = self.parse_domain();
                    if !self.is_punct(H_COMMA) {
                        let _ = self.eat_punct(H_RPAREN);
                        return first;
                    }
                    let base = self.scratch.len();
                    self.scratch.push(first);
                    while self.eat_punct(H_COMMA) {
                        if self.is_punct(H_RPAREN) {
                            break;
                        }
                        let elem = self.parse_domain();
                        if elem != NO_NODE {
                            self.scratch.push(elem);
                        }
                    }
                    let _ = self.eat_punct(H_RPAREN);
                    let (es, el) = self.chunk.push_extra_slice(&self.scratch[base..]);
                    self.scratch.truncate(base);
                    return self.chunk.push_node(AST_TY_TUPLE, 0, es, el, lp);
                }
                if h == H_LBRACK {
                    let lb = self.bump();
                    let elem = self.parse_type_arrow();
                    if !self.eat_punct(H_RBRACK) {
                        // Consume additional labels and open row tails.
                        self.pos = lb as usize;
                        self.skip_balanced();
                    }
                    return self.chunk.push_node(AST_TY_LIST, 0, elem, NO_NODE, lb);
                }
                if h == H_LBRACE {
                    // Preserve the carrier of { x: T | predicate }. Skip
                    // the predicate from the opening brace so nested groups
                    // cannot leak into the rest of the signature.
                    let lb = self.pos;
                    self.skip_balanced();
                    let after = self.pos;
                    let saved_end = self.end;
                    self.pos = lb + 1;
                    self.end = after.saturating_sub(1);
                    let carrier = self.parse_domain();
                    self.pos = after;
                    self.end = saved_end;
                    return self.chunk.push_node(AST_TY_REFINE, 0, carrier, NO_NODE, lb as u32);
                }
                NO_NODE
            }
            TOK_OP => {
                // Linear/multiplicity prefix `%0`, `%1`, `%aff`, `%many`
                let ot = self.pos;
                if ot + 1 < self.end && self.hash[ot] == fnv1a(b"%") {
                    let mtok = self.bump();
                    let _ = self.bump(); // `0` / `1` / `aff` / `many`
                    let inner = self.parse_type_atom();
                    return self.chunk.push_node(AST_TY_MULT, AST_FLAG_LINEAR, inner, NO_NODE, mtok);
                }
                NO_NODE
            }
            _ => NO_NODE,
        }
    }

    // ── Pattern parser ──────────────────────────────────────────────────────

    fn parse_pat_full(&mut self) -> u32 {
        let mut p = self.parse_pat_atom();
        if p == NO_NODE {
            return NO_NODE;
        }
        // Constructor application pattern `Cons x xs`
        if self.chunk.tag[p as usize] == AST_PAT_CON && self.starts_pat_atom() {
            let ctok = self.chunk.tok[p as usize];
            let base = self.scratch.len();
            while self.starts_pat_atom() {
                let arg = self.parse_pat_atom();
                if arg == NO_NODE {
                    break;
                }
                self.scratch.push(arg);
            }
            let (es, el) = self.chunk.push_extra_slice(&self.scratch[base..]);
            self.scratch.truncate(base);
            p = self.chunk.push_node(AST_PAT_CON, 0, es, el, ctok);
        }
        // Infix cons pattern `x :: xs`
        if self.is_op(H_DOUBLE_COLON) || self.list_cons() {
            let ctok = self.bump();
            let rhs = self.parse_pat_full();
            let (es, el) = self.chunk.push_extra_slice(&[p, rhs]);
            p = self.chunk.push_node(AST_PAT_CON, AST_FLAG_INFIX, es, el, ctok);
        }
        p
    }

    #[inline(always)]
    fn starts_pat_atom(&self) -> bool {
        if self.at_end() {
            return false;
        }
        match self.peek_kind() {
            TOK_VAR | TOK_CON | TOK_INT | TOK_FLOAT | TOK_STR | TOK_CHAR => true,
            TOK_PUNCT => {
                let h = self.peek_hash();
                h == H_LPAREN || h == H_LBRACK || h == H_LBRACE
            }
            _ => false,
        }
    }

    // A named record pattern selects fields of the record itself. The
    // braces do not introduce a second constructor or a payload slot.
    fn parse_record_pattern(&mut self, owner: u32) -> u32 {
        self.bump(); // {
        let base = self.scratch.len();
        while !self.at_end() && !self.is_punct(H_RBRACE) {
            let label = self.bump();
            if self.kind[label as usize] != TOK_VAR { continue; }
            let sub = if self.eat_op(H_EQ) {
                self.parse_pat_full()
            } else {
                self.chunk.push_node(AST_PAT_VAR, 0, NO_NODE, NO_NODE, label)
            };
            if sub != NO_NODE {
                self.scratch.push(self.chunk.push_node(AST_PAT_FIELD, 0, NO_NODE, sub, label));
            }
            self.eat_punct(H_COMMA);
        }
        self.eat_punct(H_RBRACE);
        let (es, el) = self.chunk.push_extra_slice(&self.scratch[base..]);
        self.scratch.truncate(base);
        self.chunk.push_node(AST_PAT_RECORD, 0, es, el, owner)
    }

    fn parse_pat_atom(&mut self) -> u32 {
        if self.at_end() {
            return NO_NODE;
        }
        match self.peek_kind() {
            TOK_VAR => {
                let t = self.bump();
                if self.hash[t as usize] == H_UNDERSCORE {
                    return self.chunk.push_node(AST_PAT_WILD, 0, NO_NODE, NO_NODE, t);
                }
                if self.eat_op(H_AT) {
                    let sub = self.parse_pat_atom();
                    return self.chunk.push_node(AST_PAT_AS, 0, NO_NODE, sub, t);
                }
                self.chunk.push_node(AST_PAT_VAR, 0, NO_NODE, NO_NODE, t)
            }
            TOK_CON => {
                let mut t = self.bump();
                if self.peek_kind() == TOK_QUAL_SLASH {
                    self.pos += 1;
                    if !self.at_end() { t = self.bump(); }
                }
                if self.is_punct(H_LBRACE) {
                    return self.parse_record_pattern(t);
                }
                self.chunk.push_node(AST_PAT_CON, 0, 0, 0, t)
            }
            TOK_INT | TOK_FLOAT | TOK_STR | TOK_CHAR => {
                let t = self.bump();
                self.chunk.push_node(AST_PAT_LIT, 0, NO_NODE, NO_NODE, t)
            }
            TOK_PUNCT => {
                let h = self.peek_hash();
                if h == H_LPAREN {
                    let lp = self.bump();
                    let base = self.scratch.len();
                    while !self.at_end() && !self.is_punct(H_RPAREN) {
                        let p = self.parse_pat_full();
                        if p != NO_NODE {
                            self.scratch.push(p);
                        } else {
                            self.pos += 1;
                        }
                        if self.peek_kind() == TOK_COLON {
                            self.pos += 1;
                            let ty = self.parse_type_until_op(H_EQ);
                            if let Some(last) = self.scratch.pop() {
                                let ann = self.chunk.push_node(AST_PAT_ANN, 0, last, ty, lp);
                                self.scratch.push(ann);
                            }
                        }
                        let _ = self.eat_punct(H_COMMA);
                    }
                    let _ = self.eat_punct(H_RPAREN);
                    if self.scratch.len() == base + 1 {
                        return self.scratch.pop().unwrap();
                    }
                    let (es, el) = self.chunk.push_extra_slice(&self.scratch[base..]);
                    self.scratch.truncate(base);
                    return self.chunk.push_node(AST_PAT_TUPLE, 0, es, el, lp);
                }
                if h == H_LBRACK {
                    let lb = self.bump();
                    let base = self.scratch.len();
                    while !self.at_end() && !self.is_punct(H_RBRACK) {
                        let p = self.parse_pat_full();
                        if p != NO_NODE {
                            self.scratch.push(p);
                        } else {
                            self.pos += 1;
                        }
                        let _ = self.eat_punct(H_COMMA);
                    }
                    let _ = self.eat_punct(H_RBRACK);
                    // Match each cell before accessing its payload, including
                    // the final Nil. Reuse the same projection path as cons.
                    let mut tail = self.chunk.push_node(AST_PAT_LIST, 0, 0, 0, lb);
                    for &head in self.scratch[base..].iter().rev() {
                        let (es, el) = self.chunk.push_extra_slice(&[head, tail]);
                        tail = self.chunk.push_node(AST_PAT_LIST, 0, es, el, lb);
                    }
                    self.scratch.truncate(base);
                    return tail;
                }
                if h == H_LBRACE {
                    return self.parse_record_pattern(self.pos as u32);
                }
                NO_NODE
            }
            _ => NO_NODE,
        }
    }
}

/// Parse ALL ~82,033 declarations of all 524 stdlib modules in parallel across 18 cores
/// into ONE flat SoA `AstSlab` (zero pointers, zero `Box`, zero String allocations!).
pub fn parse_all_decls_parallel(tokens: &CpuTokenSlab) -> AstSlab {
    parse_all_decls_for_target(tokens, crate::target::TargetKind::host_default())
}

pub fn parse_all_decls_for_target(tokens: &CpuTokenSlab, target: crate::target::TargetKind) -> AstSlab {
    let t_parse = Instant::now();
    let (active, condition_errors) = target.select_declarations(tokens);
    let total_decls = tokens.decls.len();
    let num_groups = 72usize.min(total_decls.max(1));
    let decls_per_group = (total_decls + num_groups - 1) / num_groups;

    let chunks: Vec<LocalAstChunk> = (0..num_groups)
        .into_par_iter()
        .map(|g| {
            let d0 = g * decls_per_group;
            let d1 = ((g + 1) * decls_per_group).min(total_decls);
            if d0 >= d1 {
                return LocalAstChunk::with_capacity(0, 0);
            }
            let est_toks: usize = tokens.decls[d0..d1]
                .iter()
                .map(|d| d.tok_len as usize)
                .sum();
            let mut chunk = LocalAstChunk::with_capacity(est_toks, d1 - d0);
            let mut scratch = Vec::with_capacity(64);
            for d_idx in d0..d1 {
                let d = tokens.decls[d_idx];
                if !active[d_idx] {
                    // Preserve source declaration IDs, including across worker boundaries.
                    chunk.decl_metas.push(ParsedDeclMeta {
                        mod_id: d.mod_id, decl_idx: d_idx as u32, decl_tag: AST_INACTIVE,
                        root_node: NO_NODE, name_tok: NO_NODE, body_node: NO_NODE, sig_node: NO_NODE,
                        ..Default::default()
                    });
                    continue;
                }
                let mut parser = DeclParser {
                    kind: &tokens.kind,
                    flags: &tokens.flags,
                    col: &tokens.col,
                    off: &tokens.off,
                    len: &tokens.len,
                    hash: &tokens.hash,
                    pos: d.tok_start as usize,
                    end: (d.tok_start + d.tok_len) as usize,
                    chunk: &mut chunk,
                    scratch: std::mem::take(&mut scratch),
                };
                let meta = parser.parse_top_decl(d.mod_id, d_idx as u32);
                scratch = parser.scratch;
                scratch.clear();
                chunk.decl_metas.push(meta);
            }
            chunk
        })
        .collect();
    let parse_ms = t_parse.elapsed().as_secs_f64() * 1000.0;

    // Parallel offset-rebase & scatter into one global flat `AstSlab`!
    let t_merge = Instant::now();
    let mut node_bases = Vec::with_capacity(chunks.len());
    let mut extra_bases = Vec::with_capacity(chunks.len());
    let mut decl_bases = Vec::with_capacity(chunks.len());
    let mut total_nodes = 0usize;
    let mut total_extra = 0usize;
    let mut total_metas = 0usize;
    let mut error_count = condition_errors;
    for ch in &chunks {
        node_bases.push(total_nodes as u32);
        extra_bases.push(total_extra as u32);
        decl_bases.push(total_metas);
        total_nodes += ch.tag.len();
        total_extra += ch.extra.len();
        total_metas += ch.decl_metas.len();
        error_count += ch.error_count;
    }

    let mut tag: Vec<u8> = Vec::with_capacity(total_nodes);
    let mut flags: Vec<u8> = Vec::with_capacity(total_nodes);
    let mut data_a: Vec<u32> = Vec::with_capacity(total_nodes);
    let mut data_b: Vec<u32> = Vec::with_capacity(total_nodes);
    let mut tok: Vec<u32> = Vec::with_capacity(total_nodes);
    let mut extra: Vec<u32> = Vec::with_capacity(total_extra);
    let mut decl_metas: Vec<ParsedDeclMeta> = Vec::with_capacity(total_metas);
    unsafe {
        tag.set_len(total_nodes);
        flags.set_len(total_nodes);
        data_a.set_len(total_nodes);
        data_b.set_len(total_nodes);
        tok.set_len(total_nodes);
        extra.set_len(total_extra);
        decl_metas.set_len(total_metas);
    }

    let pt = tag.as_mut_ptr() as usize;
    let pf = flags.as_mut_ptr() as usize;
    let pa = data_a.as_mut_ptr() as usize;
    let pb = data_b.as_mut_ptr() as usize;
    let pk = tok.as_mut_ptr() as usize;
    let pe = extra.as_mut_ptr() as usize;
    let pm = decl_metas.as_mut_ptr() as usize;

    chunks.par_iter().enumerate().for_each(|(i, ch)| {
        let nb = node_bases[i];
        let eb = extra_bases[i];
        let db = decl_bases[i];
        let nn = ch.tag.len();
        if nn > 0 {
            unsafe {
                std::ptr::copy_nonoverlapping(ch.tag.as_ptr(), (pt as *mut u8).add(nb as usize), nn);
                std::ptr::copy_nonoverlapping(ch.flags.as_ptr(), (pf as *mut u8).add(nb as usize), nn);
                std::ptr::copy_nonoverlapping(ch.tok.as_ptr(), (pk as *mut u32).add(nb as usize), nn);
                let da_out = (pa as *mut u32).add(nb as usize);
                let db_out = (pb as *mut u32).add(nb as usize);
                for k in 0..nn {
                    let t = *ch.tag.get_unchecked(k);
                    let mut a = *ch.data_a.get_unchecked(k);
                    let mut b = *ch.data_b.get_unchecked(k);
                    match NODE_LAYOUT[t as usize] {
                        LAY_NODE_A => {
                            if a != NO_NODE { a += nb; }
                        }
                        LAY_NODE_B => {
                            if b != NO_NODE { b += nb; }
                        }
                        LAY_NODE_AB => {
                            if a != NO_NODE { a += nb; }
                            if b != NO_NODE { b += nb; }
                        }
                        LAY_EXTRA => {
                            if b > 0 { a += eb; }
                        }
                        _ => {}
                    }
                    *da_out.add(k) = a;
                    *db_out.add(k) = b;
                }
            }
        }
        let ne = ch.extra.len();
        if ne > 0 {
            unsafe {
                let e_out = (pe as *mut u32).add(eb as usize);
                for k in 0..ne {
                    let v = *ch.extra.get_unchecked(k);
                    *e_out.add(k) = if v == NO_NODE { NO_NODE } else { v + nb };
                }
            }
        }
        let nm = ch.decl_metas.len();
        if nm > 0 {
            unsafe {
                let m_out = (pm as *mut ParsedDeclMeta).add(db);
                for k in 0..nm {
                    let mut m = *ch.decl_metas.get_unchecked(k);
                    if m.root_node != NO_NODE { m.root_node += nb; }
                    if m.body_node != NO_NODE { m.body_node += nb; }
                    if m.sig_node != NO_NODE { m.sig_node += nb; }
                    *m_out.add(k) = m;
                }
            }
        }
    });
    let merge_ms = t_merge.elapsed().as_secs_f64() * 1000.0;

    AstSlab {
        target,
        tag,
        flags,
        data_a,
        data_b,
        tok,
        extra,
        decl_metas,
        mod_decl_ranges: tokens.mod_decl_ranges.clone(),
        error_count,
        parse_ms,
        merge_ms,
    }
}
