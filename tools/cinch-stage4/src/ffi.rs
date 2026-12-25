//! Cross-platform C-ABI FFI surface for embedding the Stage 4 single-process multi-core +
//! GPU compiler engine into both the self-hosted Cinch compiler and the Rust seed
//! (supports macOS arm64 Mach-O/`MAP_JIT`, Linux x86_64 ELF64/JIT, and Linux aarch64 ELF64/JIT).

use crate::aarch64::compile_aarch64_parallel;
use crate::check::check_and_lower_all;
use crate::classes::{build_and_check_classes, check_for_codegen, elaborate_for_codegen};
use crate::cpu_lex::lex_and_split_cpu;
use crate::effects::check_and_lower_effects;
use crate::elf_link::{build_elf64_aarch64_image, build_elf64_x86_64_image, write_elf_executable};
use crate::ir_slab::{lower_and_analyze_ir, lower_and_analyze_ir_with_src};
#[cfg(target_os = "macos")]
use crate::macho_link::{build_macho_arm64_image, write_macho_executable, JitSlab};
use crate::match_spec::analyze_matches_and_specialize;
use crate::parser::{fnv1a, parse_all_decls_parallel};
use crate::rewrite::extract_and_apply_rewrites;
use crate::slab::{
    discover_stdlib_modules, ingest_memory_modules, ingest_source_slab, init_stage4_threads,
};
use crate::verify::{verify_core_parallel, verify_ir_allocs_parallel};
use crate::x86_64::compile_x86_64_parallel;
use std::ffi::CStr;
use std::os::raw::c_char;
use std::path::Path;
use std::time::Instant;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct Stage4BuildStats {
    pub modules: u32,
    pub tokens: u32,
    pub decls: u32,
    pub ast_nodes: u32,
    pub core_nodes: u32,
    pub ir_insts: u32,
    pub fns: u32,
    pub code_bytes: u32,
    pub binary_bytes: u32,
    pub parse_errors: u32,
    pub ownership_errors: u32,
    pub total_ms_x100: u32, // milliseconds * 100 (fixed-point 0.01 ms precision)
}

/// Compile an entire Cinch package/stdlib directory from disk through all 5 Stage 4 phases
/// into the host's native executable format (macOS arm64 Mach-O or Linux ELF64 x86_64/aarch64).
/// Returns `0` on success, non-zero on error.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_stage4_compile_dir(
    dir_path: *const c_char,
    out_bin_path: *const c_char,
    out_stats: *mut Stage4BuildStats,
) -> i32 {
    if dir_path.is_null() {
        return -1;
    }
    init_stage4_threads();
    let t0 = Instant::now();
    let dir_str = match CStr::from_ptr(dir_path).to_str() {
        Ok(s) => s,
        Err(_) => return -2,
    };
    let modules = match discover_stdlib_modules(Path::new(dir_str)) {
        Ok(m) => m,
        Err(_) => return -3,
    };
    let slab = match ingest_source_slab(&modules) {
        Ok(s) => s,
        Err(_) => return -4,
    };
    let tok = lex_and_split_cpu(&slab);
    let ast = parse_all_decls_parallel(&tok);
    let (mut hdr, mut core) = check_and_lower_all(&slab, &tok, &ast);
    if core.byte_literal_error.is_some() { return -7; }
    let (mut cslab, _mslab) = rayon::join(
        || build_and_check_classes(&tok, &ast, &hdr),
        || analyze_matches_and_specialize(&tok, &ast, &hdr, &core),
    );
    elaborate_for_codegen(&mut cslab, &mut hdr, &mut core);
    let _eslab = check_and_lower_effects(&tok, &ast, &hdr, &mut core);
    let _rwslab = extract_and_apply_rewrites(&tok, &ast, &hdr, &mut core);
    let out_bin: Option<std::path::PathBuf> = if !out_bin_path.is_null() {
        match CStr::from_ptr(out_bin_path).to_str() {
            Ok(s) => Some(std::path::PathBuf::from(s)),
            Err(_) => return -6,
        }
    } else {
        None
    };

    // Overlap ALL Core verification (122/122 bv_decide proofs + totality)
    // with IrSlab lowering + native codegen + in-process linking!
    let ((ir, fns_count, code_bytes, binary_bytes), mut vslab) = rayon::join(
        || {
            let ir = lower_and_analyze_ir(&core);
            let (fns_count, code_bytes, binary_bytes) = {
                #[cfg(target_os = "macos")]
                {
                    let code = compile_aarch64_parallel(&ir, hdr.defs.len());
                    let bin_bytes = if let Some(ref p) = out_bin {
                        match write_macho_executable(&code, None, p, "cinch.stage4") {
                            Ok(st) => st.total_bytes,
                            Err(_) => return (ir, 0, 0, usize::MAX),
                        }
                    } else {
                        let (img, _) = build_macho_arm64_image(&code.words, None, "cinch.stage4");
                        img.len()
                    };
                    (code.fns.len(), code.words.len() * 4, bin_bytes)
                }
                #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
                {
                    let code = compile_x86_64_parallel(&ir, hdr.defs.len());
                    let (img, st) = build_elf64_x86_64_image(&code.bytes, None);
                    let bin_bytes = if let Some(ref p) = out_bin {
                        match write_elf_executable(&img, st, p) {
                            Ok(ws) => ws.total_bytes,
                            Err(_) => return (ir, 0, 0, usize::MAX),
                        }
                    } else {
                        img.len()
                    };
                    (code.fns.len(), code.bytes.len(), bin_bytes)
                }
                #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
                {
                    let code = compile_aarch64_parallel(&ir, hdr.defs.len());
                    let (img, st) = build_elf64_aarch64_image(&code.words, None);
                    let bin_bytes = if let Some(ref p) = out_bin {
                        match write_elf_executable(&img, st, p) {
                            Ok(ws) => ws.total_bytes,
                            Err(_) => return (ir, 0, 0, usize::MAX),
                        }
                    } else {
                        img.len()
                    };
                    (code.fns.len(), code.words.len() * 4, bin_bytes)
                }
                #[cfg(not(any(
                    target_os = "macos",
                    all(target_os = "linux", target_arch = "x86_64"),
                    all(target_os = "linux", target_arch = "aarch64")
                )))]
                {
                    let _ = &out_bin;
                    let code = compile_x86_64_parallel(&ir, hdr.defs.len());
                    let (img, _) = build_elf64_x86_64_image(&code.bytes, None);
                    (code.fns.len(), code.bytes.len(), img.len())
                }
            };
            (ir, fns_count, code_bytes, binary_bytes)
        },
        || verify_core_parallel(&slab, &tok, &ast, &hdr, &core),
    );
    if binary_bytes == usize::MAX {
        return -5;
    }
    verify_ir_allocs_parallel(&tok, &ast, &core, &ir, &mut vslab);

    let _ = (
        compile_aarch64_parallel as fn(&_, usize) -> _,
        compile_x86_64_parallel as fn(&_, usize) -> _,
        build_elf64_aarch64_image as fn(&[u32], Option<u32>) -> _,
        build_elf64_x86_64_image as fn(&[u8], Option<u32>) -> _,
        write_elf_executable as fn(&_, _, &Path) -> _,
    );

    if !out_stats.is_null() {
        let ms = t0.elapsed().as_secs_f64() * 1000.0;
        *out_stats = Stage4BuildStats {
            modules: slab.files.len() as u32,
            tokens: tok.kind.len() as u32,
            decls: tok.decls.len() as u32,
            ast_nodes: ast.tag.len() as u32,
            core_nodes: core.tag.len() as u32,
            ir_insts: ir.op.len() as u32,
            fns: fns_count as u32,
            code_bytes: code_bytes as u32,
            binary_bytes: binary_bytes as u32,
            parse_errors: ast.error_count as u32,
            ownership_errors: core.ownership_violations as u32,
            total_ms_x100: (ms * 100.0) as u32,
        };
    }
    0
}

/// Compile a Cinch source buffer in memory through all 5 Stage 4 phases, load it into
/// native host JIT memory (`MAP_JIT` on macOS arm64, `mmap`+`mprotect` on Linux x86_64/aarch64),
/// call zero-arg `entry_name`, and write its `i64` result into `out_val`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cinch_stage4_jit_eval_i64(
    source_utf8: *const c_char,
    entry_name: *const c_char,
    out_val: *mut i64,
) -> i32 {
    if source_utf8.is_null() || entry_name.is_null() || out_val.is_null() {
        return -1;
    }
    let src = match CStr::from_ptr(source_utf8).to_str() {
        Ok(s) => s,
        Err(_) => return -2,
    };
    let entry = match CStr::from_ptr(entry_name).to_str() {
        Ok(s) => s,
        Err(_) => return -3,
    };
    let slab = match ingest_memory_modules(&[("main", src)]) {
        Ok(s) => s,
        Err(_) => return -4,
    };
    let tok = lex_and_split_cpu(&slab);
    let ast = parse_all_decls_parallel(&tok);
    let (hdr, core) = check_for_codegen(&slab, &tok, &ast);
    if core.byte_literal_error.is_some() { return -7; }
    let ir = lower_and_analyze_ir_with_src(&core, slab.bytes.as_slice());
    let h = fnv1a(entry.as_bytes());

    #[cfg(target_os = "macos")]
    {
        let code = compile_aarch64_parallel(&ir, hdr.defs.len());
        let jit = match JitSlab::from_code_slab(&code, &ir.rodata) {
            Ok(j) => j,
            Err(_) => return -5,
        };
        let Some(f) = code.fns.iter().find(|f| f.name_hash == h) else {
            return -6;
        };
        *out_val = jit.fn0_i64(f.word_offset)();
        0
    }
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    {
        let code = compile_x86_64_parallel(&ir, hdr.defs.len());
        let jit = match crate::elf_link::LinuxJitSlab::from_bytes(&code.bytes) {
            Ok(j) => j,
            Err(_) => return -5,
        };
        let Some(f) = code.fns.iter().find(|f| f.name_hash == h) else {
            return -6;
        };
        *out_val = jit.fn0_i64(f.byte_offset)();
        0
    }
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    {
        let code = compile_aarch64_parallel(&ir, hdr.defs.len());
        let bytes = std::slice::from_raw_parts(code.words.as_ptr() as *const u8, code.words.len() * 4);
        let jit = match crate::elf_link::LinuxJitSlab::from_bytes(bytes) {
            Ok(j) => j,
            Err(_) => return -5,
        };
        let Some(f) = code.fns.iter().find(|f| f.name_hash == h) else {
            return -6;
        };
        *out_val = jit.fn0_i64(f.word_offset * 4)();
        0
    }
    #[cfg(not(any(
        target_os = "macos",
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64")
    )))]
    {
        let _ = (ir, hdr, h);
        -7
    }
}
