//! Cinch bootstrap compiler.
//!
//! Pipeline: source -> [`lexer`] -> [`layout`] -> [`parser`] -> [`check`] ->
//! [`core`] -> [`codegen`] (LLVM IR text) -> clang (native binary).
//!
//! Scope of this bootstrap slice is documented in `seed/README.md`.

#[cfg(test)]
#[allow(dead_code)]
#[path = "../tests/common/cinch_corpus.rs"]
pub(crate) mod cinch_corpus;
pub mod ad;
pub mod base_artifact;
mod applications;
pub mod arrays;
pub mod array_ir;
pub mod ast;
pub mod cabi;
pub(crate) mod cancellable;
pub mod check;
pub mod coalesce;
pub mod codegen;
pub mod core_facts;
pub mod coretext;
pub mod discr_tree;
pub mod grind;
pub mod core;
pub mod source_carriers;
pub mod driver;
pub mod ifaceopt;
pub mod instantiate;
pub mod interface;
mod package_interfaces;
pub mod intern;
pub mod isa;
pub mod island;
mod syntax_island;
#[cfg(feature = "jit")]
pub mod jit;
pub mod jit_specialize;
#[cfg(all(feature = "jit", any(target_os = "macos", target_os = "linux")))]
pub mod native_jit;
pub mod json_util;
pub mod multiversion;
pub mod known;
pub mod lambda_set;
pub mod layout;
pub mod lexer;
pub mod loopmeta;
pub mod manifest;
pub mod meta_dataflow;
pub mod meta_driver;
pub mod wrap_fn;
pub mod mutate;
mod property_laws;
mod native_wire;
pub mod omega;
pub mod parser;
pub mod mvar;
pub mod pkg;
pub mod prim_verify;
pub mod promote;
pub mod provenance;
pub mod production_provenance;
pub mod query_cache;
pub mod rc;
pub mod managed;
pub mod runtime_abi;
pub mod sct;
pub mod sarif;
pub mod repr;
pub mod simp;
pub mod tactics_math;
pub mod simplify;
pub mod specialize;
pub mod spelling;
pub mod stack;
pub mod stack_growth;
pub(crate) use cinch_seed_macros::{grows_stack, StackClone};
pub mod structural;
pub mod stm;
pub mod slots;
pub mod store;
pub mod meta_tables;
pub mod meta_stratify;
pub mod meta_plan;
pub mod meta_eval;
pub mod rel_engine;
pub mod sync_prim;
pub mod types;
pub(crate) mod type_expr;
pub mod wide;
pub mod total;
pub mod syntax;

use std::fmt;

/// A compile-time diagnostic with an optional source position.
#[derive(Clone, Debug)]
pub struct Error {
    pub span: Option<lexer::Span>,
    pub message: String,
}

impl Error {
    pub fn at(span: lexer::Span, message: impl Into<String>) -> Self {
        Error { span: Some(span), message: message.into() }
    }

    pub fn plain(message: impl Into<String>) -> Self {
        Error { span: None, message: message.into() }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.span {
            Some(span) => write!(f, "{}: {}", span, self.message),
            None => write!(f, "{}", self.message),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T, E = Error> = std::result::Result<T, E>;

mod dictionary_values;
