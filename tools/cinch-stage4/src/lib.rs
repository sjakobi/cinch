pub mod target;
pub mod aarch64;
pub mod ast_slab;
pub mod bv_lower;
pub mod check;
mod inline_int;
mod projections;
pub mod classes;
pub mod core_slab;
pub mod cpu_lex;
pub mod daemon_bridge;
pub mod effects;
pub mod elf_link;
pub mod fast_test;
pub mod ffi;
pub mod gpu_bfs;
pub mod ir_slab;
pub mod macho_link;
pub mod match_spec;
pub mod metal_bfs;
pub mod metal_dict;
pub mod metal_gpu;
pub mod model_eval;
pub mod parser;
pub mod regalloc;
pub mod rewrite;
pub mod rt_emit;
pub mod rt_emit_x86_64;
pub mod runtime_abi;
pub mod slab;
pub mod type_slab;
pub mod verify;
pub mod vulkan_bfs;
pub mod vulkan_gpu;
pub mod x86_64;

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn stage4_e2e_cinch_recursive_fib_and_let_jit_and_native_exec() {
        let source = stage4_fixture("recursive_fib");
        let src = source.as_str();
        // fib 9 = 34 -> add3 34 = 37; factorial 4 = 24; 37 + 24 = 61
        let c_src = CString::new(src).unwrap();
        let c_entry = CString::new("main").unwrap();
        let mut out = 0i64;
        let rc = unsafe { ffi::cinch_stage4_jit_eval_i64(c_src.as_ptr(), c_entry.as_ptr(), &mut out) };
        assert_eq!(rc, 0);
        assert_eq!(out, 61);

        // On Linux, also emit a standalone ELF64 binary and execute it directly on the Linux kernel!
        #[cfg(target_os = "linux")]
        {
            let s = slab::ingest_memory_modules(&[("main", src)]).unwrap();
            let t = cpu_lex::lex_and_split_cpu(&s);
            let a = parser::parse_all_decls_parallel(&t);
            let (h, c) = check::check_and_lower_all(&s, &t, &a);
            let ir = ir_slab::lower_and_analyze_ir(&c);
            let mh = parser::fnv1a(b"main");
            let tmp_elf = std::env::temp_dir().join("cinch-stage4-test-linux-elf");
            #[cfg(target_arch = "x86_64")]
            {
                let code = x86_64::compile_x86_64_parallel(&ir, h.defs.len());
                let main_off = code.fns.iter().find(|f| f.name_hash == mh).unwrap().byte_offset;
                let (img, st) = elf_link::build_elf64_x86_64_image(&code.bytes, Some(main_off));
                let _ = elf_link::write_elf_executable(&img, st, &tmp_elf).unwrap();
            }
            #[cfg(target_arch = "aarch64")]
            {
                let code = aarch64::compile_aarch64_parallel(&ir, h.defs.len());
                let main_off = code.fns.iter().find(|f| f.name_hash == mh).unwrap().word_offset;
                let (img, st) = elf_link::build_elf64_aarch64_image(&code.words, Some(main_off));
                let _ = elf_link::write_elf_executable(&img, st, &tmp_elf).unwrap();
            }
            let status = std::process::Command::new(&tmp_elf).status().unwrap();
            let _ = std::fs::remove_file(&tmp_elf);
            assert_eq!(status.code(), Some(61), "Linux ELF64 kernel exit code mismatch");
        }
    }

    #[test]
    fn stage4_cross_target_elf64_x86_64_and_aarch64_emission_and_reflink_patch() {
        let src = "\
double : Int -> Int
double x = x + x

fib : Int -> Int
fib n = if n < 2 then n else fib (n - 1) + fib (n - 2)

main : Int
main = double (fib 8)
";
        let s = slab::ingest_memory_modules(&[("main", src)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        let (h, c) = check::check_and_lower_all(&s, &t, &a);
        let ir = ir_slab::lower_and_analyze_ir(&c);
        let mh = parser::fnv1a(b"main");

        // 1. Emit Linux x86_64 ELF64
        let x86 = x86_64::compile_x86_64_parallel(&ir, h.defs.len());
        assert!(x86.resolved_call_count >= 3, "expected resolved x86_64 call rel32s");
        let main_b = x86.fns.iter().find(|f| f.name_hash == mh).unwrap().byte_offset;
        let (elf_x86, st_x86) = elf_link::build_elf64_x86_64_image(&x86.bytes, Some(main_b));
        let bx = elf_x86.as_slice();
        assert_eq!(&bx[0..4], b"\x7fELF");
        assert_eq!(u16::from_le_bytes([bx[16], bx[17]]), 2); // ET_EXEC
        assert_eq!(u16::from_le_bytes([bx[18], bx[19]]), elf_link::EM_X86_64);
        assert_eq!(u64::from_le_bytes(bx[24..32].try_into().unwrap()), elf_link::ELF_BASE_VADDR + 128);
        assert!(st_x86.total_bytes > 160);

        // 2. Emit Linux AArch64 ELF64
        let arm = aarch64::compile_aarch64_parallel(&ir, h.defs.len());
        assert!(arm.resolved_bl_count >= 3, "expected resolved aarch64 bl relocs");
        let main_w = arm.fns.iter().find(|f| f.name_hash == mh).unwrap().word_offset;
        let (elf_arm, _st_arm) = elf_link::build_elf64_aarch64_image(&arm.words, Some(main_w));
        let ba = elf_arm.as_slice();
        assert_eq!(&ba[0..4], b"\x7fELF");
        assert_eq!(u16::from_le_bytes([ba[18], ba[19]]), elf_link::EM_AARCH64);

        // 3. Test Linux FICLONE / CoW incremental ELF patch!
        let mut simple_x86 = Vec::new();
        x86_64::emit_mov_ri64(&mut simple_x86, x86_64::RAX, 17);
        x86_64::emit_ret(&mut simple_x86);
        let (img1, st1) = elf_link::build_elf64_x86_64_image(&simple_x86, Some(0));
        let tmp_a = std::env::temp_dir().join("cinch-stage4-elf-clone-a");
        let tmp_b = std::env::temp_dir().join("cinch-stage4-elf-clone-b");
        let _ = elf_link::write_elf_executable(&img1, st1, &tmp_a).unwrap();

        let mut patched = Vec::new();
        x86_64::emit_mov_ri64(&mut patched, x86_64::RAX, 53);
        x86_64::emit_ret(&mut patched);
        let patch_ms = elf_link::reflink_patch_elf(&tmp_a, &tmp_b, elf_link::ELF64_TEXT_OFF + 32, &patched)
            .expect("ELF reflink patch");
        assert!(patch_ms < 50.0);

        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        {
            assert_eq!(std::process::Command::new(&tmp_a).status().unwrap().code(), Some(17));
            assert_eq!(std::process::Command::new(&tmp_b).status().unwrap().code(), Some(53));
        }

        let _ = std::fs::remove_file(&tmp_a);
        let _ = std::fs::remove_file(&tmp_b);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn stage4_macho_and_apfs_clonefile_incremental_patch() {
        let mut words = vec![
            aarch64::enc_movz(0, 17, 0),
            aarch64::enc_ret(),
        ];
        let code = aarch64::CodeSlab {
            words: words.clone(),
            fns: Vec::new(),
            relocs: Vec::new(),
            resolved_bl_count: 0,
            codegen_ms: 0.0,
            merge_reloc_ms: 0.0,
        };
        let tmp_a = std::env::temp_dir().join("cinch-stage4-test-clone-a");
        let tmp_b = std::env::temp_dir().join("cinch-stage4-test-clone-b");
        let _ = macho_link::write_macho_executable(&code, Some(0), &tmp_a, "cinch.clone.test")
            .expect("write initial Mach-O");

        let st1 = std::process::Command::new(&tmp_a).status().expect("run initial Mach-O");
        assert_eq!(st1.code(), Some(17));

        words[0] = aarch64::enc_movz(0, 53, 0);
        let patch_bytes = words[0].to_le_bytes();
        let patch_ms = macho_link::clonefile_patch_macho(
            &tmp_a,
            &tmp_b,
            624,
            &patch_bytes,
            16400 + 20 + 88 + "cinch.clone.test".len() + 1,
            16400,
        )
        .expect("APFS clonefile patch");
        assert!(patch_ms < 50.0, "clonefile patch should be fast, got {patch_ms} ms");

        let st2 = std::process::Command::new(&tmp_b).status().expect("run patched Mach-O");
        assert_eq!(st2.code(), Some(53));

        let _ = std::fs::remove_file(&tmp_a);
        let _ = std::fs::remove_file(&tmp_b);
    }

    #[test]
    fn stage4_cold_stdlib_524_modules_under_70ms_and_gpu_parity() {
        let prelude = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/stdlib");
        if !prelude.join("package.toml").exists() {
            return;
        }
        slab::init_stage4_threads();
        let mods = slab::discover_stdlib_modules(&prelude).expect("discover");
        assert!(mods.len() >= 500, "expected >= 500 stdlib modules");

        #[cfg(target_os = "macos")]
        {
            let gpu_slab = slab::ingest_source_slab_with_slice_size(&mods, slab::TARGET_SLICE_BYTES).expect("ingest gpu");
            let cpu_tok = cpu_lex::lex_and_split_cpu(&gpu_slab);
            let engine = metal_gpu::MetalFrontendEngine::new().expect("Metal init");
            let gpu_tok = engine.lex_and_split_batch(&gpu_slab).expect("GPU lex");
            assert_eq!(cpu_tok.kind.len(), gpu_tok.token_count);
            assert_eq!(cpu_tok.decls.len(), gpu_tok.decl_count);
            assert_eq!(&cpu_tok.kind[..], &gpu_tok.kind[..]);
            assert_eq!(&cpu_tok.hash[..], &gpu_tok.hash[..]);
            assert_eq!(&cpu_tok.decls[..], &gpu_tok.decls[..]);
        }

        let mut best_ms = f64::MAX;
        let c_dir = CString::new(prelude.to_string_lossy().as_ref()).unwrap();
        for _ in 0..2 {
            let mut stats = ffi::Stage4BuildStats::default();
            let rc = unsafe { ffi::cinch_stage4_compile_dir(c_dir.as_ptr(), std::ptr::null(), &mut stats) };
            assert_eq!(rc, 0);
            assert_eq!(stats.parse_errors, 0);
            assert_eq!(stats.ownership_errors, 0);
            assert!(stats.fns > 25_000);
            let ms = stats.total_ms_x100 as f64 / 100.0;
            if ms < best_ms {
                best_ms = ms;
            }
        }
        assert!(
            best_ms < 70.0,
            "cold stdlib recompile exceeded 70 ms target: best={best_ms:.2} ms"
        );
    }

    // Both front ends check these same packages. A global first-match lookup
    // always finds the decoy, even when the import names the second module.
    fn nominal_package(consumer: &'static str) -> [(&'static str, &'static str); 3] {
        [
            ("models/decoy", "data Item = { other: Int }\n"),
            ("models/origin", "signature C a where\n  f : a -> Int\ndata Item = { number: Int }\ninstance First: C Item\n"),
            ("consumer", consumer),
        ]
    }

    const NOMINAL_CASES: &[(&str, bool)] = &[
        ("import models/origin (C, Item as Renamed)\ninstance Second: C Renamed\n", true),
        ("import models/origin (C)\ndata Item = { local: Int }\ninstance Second: C Item\n", false),
        ("import models/origin (C)\nimport models/decoy (Item)\ninstance Second: C Item\n", false),
        ("import models/origin (C, Item)\ninstance Second: C Item\n", true),
        ("import models/origin (C)\nimport models/origin as X\ninstance Second: C X/Item\n", true),
        ("import models/origin (C)\nimport models/decoy as X\ninstance Second: C X/Item\n", false),
        ("import models/origin (Item)\nsignature C a where\n  g : a -> Int\ninstance Second: C Item\n", false),
    ];

    const RECORD_PACKAGE: [(&str, &str); 3] = [
        ("models/decoy", "data Item = { number: Int, pad: Int }\ninfixl 5 <+>\n(<+>) x y = x - y\n"),
        ("models/origin", "data Item = { pad: Int, number: Int }\ninfixl 5 <+>\n(<+>) x y = x + y\n"),
        ("consumer", "import models/decoy as D\nimport models/origin as O\nimport models/origin ((<+>))\nleft: D/Item -> Int\nleft x = x.number\nright: O/Item -> Int\nright x = x.number\nmain = let l = D/Item { pad = 7, number = 20 } in let r = O/Item { number = 22, pad = 8 } in left l <+> right r\n"),
    ];

    #[test]
    fn projections_and_operators_use_their_declaring_scope() {
        let sources = slab::ingest_memory_modules(&RECORD_PACKAGE).unwrap();
        let tokens = cpu_lex::lex_and_split_cpu(&sources);
        let ast = parser::parse_all_decls_parallel(&tokens);
        let (headers, core) = check::check_and_lower_all(&sources, &tokens, &ast);
        let slots: Vec<_> = core.tag.iter().enumerate()
            .filter(|&(_, tag)| *tag == core_slab::CORE_PROJ)
            .map(|(i, _)| core.data_b[i]).collect();
        assert_eq!(slots, [0, 1]);
        let op = headers.mod_tables[1].get(parser::fnv1a(b"<+>")).unwrap();
        assert!(core.tag.iter().enumerate().any(|(i, &tag)|
            tag == core_slab::CORE_GLOBAL && core.data_a[i] == op));
    }

    #[test]
    fn unqualified_lookup_respects_import_visibility_and_ambiguity() {
        let modules = [
            ("data/machine", "pick x = x\nsecret x = x\n"),
            ("second", "pick x = x + 1\n"),
            ("ambiguous", "import data/machine\nimport second\n"),
            ("filtered", "import data/machine hiding (secret)\nimport second as S\n"),
            ("implicit", "other = 1\n"),
        ];
        let sources = slab::ingest_memory_modules(&modules).unwrap();
        let tokens = cpu_lex::lex_and_split_cpu(&sources);
        let ast = parser::parse_all_decls_parallel(&tokens);
        let headers = check::build_header_index(&sources, &tokens, &ast);
        let pick = parser::fnv1a(b"pick");
        let secret = parser::fnv1a(b"secret");
        assert!(headers.mod_tables[0].get(pick).is_some());
        assert_eq!(headers.resolve_global(2, pick), None);
        assert_eq!(headers.resolve_global(3, secret), None);
        let scope = &headers.scopes[3];
        assert_eq!(scope.qualified(parser::fnv1a(b"machine"), secret), None);
        assert_eq!(scope.qualified(parser::fnv1a(b"machine"), pick).unwrap().module, 0);
        assert_eq!(headers.resolve_global(3, pick), headers.mod_tables[0].get(pick));
        assert_eq!(headers.resolve_global(4, pick), None);
        assert_eq!(headers.resolve_global(4, secret), headers.mod_tables[0].get(secret));
    }

    #[test]
    fn nominal_unification_tracks_declarations_through_aliases() {
        let modules = [
            ("models/decoy", "data Item = { other: Int }\n"),
            ("models/origin", "data Item = { number: Int }\n"),
            ("consumer", "import models/decoy as D\nimport models/origin as O\nimport models/origin (Item as Renamed)\nf: D/Item -> O/Item\nf x = x\ng: Renamed -> O/Item\ng x = x\n"),
        ];
        let sources = slab::ingest_memory_modules(&modules).unwrap();
        let tokens = cpu_lex::lex_and_split_cpu(&sources);
        let ast = parser::parse_all_decls_parallel(&tokens);
        let headers = check::build_header_index(&sources, &tokens, &ast);
        let types = &headers.global_types;
        for (name, same) in [(b"f", false), (b"g", true)] {
            let def = headers.mod_tables[2].get(parser::fnv1a(name)).unwrap();
            let id = headers.defs[def as usize].scheme_ty as usize;
            assert_eq!(types.tag[id], type_slab::TY_ARROW);
            let (arg, ret) = (types.data_a[id], types.data_b[id]);
            for ty in [arg, ret] {
                assert_eq!(types.tag[ty as usize], type_slab::TY_CON);
                assert_ne!(types.data_a[ty as usize], u32::MAX);
            }
            let mut cells = type_slab::LocalCellStore::new();
            assert_eq!(cells.unify(types, arg, ret, 0), same);
        }
    }

    #[test]
    fn qualified_references_preserve_definitions_and_shadowing() {
        let modules = [
            ("models/decoy", "pick x = x + 1\n"),
            ("models/origin", "pick x = x + 2\n"),
            ("consumer", "import models/decoy as D\nimport models/origin as O\nu8-to-u64 x = x + 1\nmain = let pick = 8 in D/pick 10 + O/pick 20 + u8-to-u64 pick\n"),
        ];
        let sources = slab::ingest_memory_modules(&modules).unwrap();
        let tokens = cpu_lex::lex_and_split_cpu(&sources);
        let ast = parser::parse_all_decls_parallel(&tokens);
        let (headers, core) = check::check_and_lower_all(&sources, &tokens, &ast);
        let callees: Vec<_> = core.tag.iter().enumerate()
            .filter(|&(_, tag)| *tag == core_slab::CORE_GLOBAL)
            .map(|(i, _)| headers.defs[core.data_a[i] as usize].mod_id).collect();
        assert_eq!(callees, [0, 1, 2]);
    }

    #[test]
    fn coherence_uses_nominal_owners_across_modules() {
        for &(consumer, duplicate) in NOMINAL_CASES {
            let modules = nominal_package(consumer);
            let sources = slab::ingest_memory_modules(&modules).unwrap();
            let tokens = cpu_lex::lex_and_split_cpu(&sources);
            let ast = parser::parse_all_decls_parallel(&tokens);
            let (headers, _) = check::check_and_lower_all(&sources, &tokens, &ast);
            let classes = classes::build_and_check_classes(&tokens, &ast, &headers);
            assert_eq!(classes.instances.len(), 2, "{consumer}");
            assert_eq!(classes.coherence_errors.iter()
                .any(|e| e.kind == classes::CoherenceErrorKind::OverlappingInstance), duplicate, "{consumer}");
        }
    }

    #[test]
    fn stage4_typeclasses_fundeps_assoc_types_represent_and_coherence_negative() {
        let src = "\
#[repr(unboxed)]
data UserId
  | UserId: U64 -> UserId

signature Eq a
  eq: a -> a -> Bool

signature Convert a b | a -> b
  convert: a -> b

type family AccumType a = a
type instance AccumType U8 = U32
type instance AccumType U16 = U32

eq-int : Int -> Int -> Bool
eq-int x y = x == y

instance Eq_Int: Eq Int
  eq = eq-int

instance Conv_Int_Bool: Convert Int Bool
  convert x = x == 0

instance Rep_U64_I64: Represent U64 I64

use-eq : Int -> Int -> Bool
use-eq a b = eq a b
";
        let s = slab::ingest_memory_modules(&[("cls", src)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        let (h, mut c) = check::check_and_lower_all(&s, &t, &a);
        let mut cs = classes::build_and_check_classes(&t, &a, &h);
        classes::elaborate_classes_parallel(&mut cs, &h, &mut c);

        assert_eq!(cs.coherence_errors.len(), 0, "valid classes should have 0 coherence errors");
        assert!(cs.resolve_instance(parser::fnv1a(b"Eq"), &[parser::fnv1a(b"Int")]).is_some());
        assert_eq!(
            cs.reduce_type_family(parser::fnv1a(b"AccumType"), &[parser::fnv1a(b"U8")]),
            Some(parser::fnv1a(b"U32"))
        );
        // Zero-cost Represent transitivity: UserId <-> U64 <-> I64!
        assert!(cs.lookup_represent_coercion(parser::fnv1a(b"UserId"), parser::fnv1a(b"U64")).is_some());
        assert!(cs.lookup_represent_coercion(parser::fnv1a(b"UserId"), parser::fnv1a(b"I64")).is_some());
        assert!(cs.static_devirt_calls >= 1, "expected static devirtualization of `eq`");

        // Negative test: overlapping instance + fundep violation + conflicting type instance!
        let bad = "\
signature Eq a
  eq: a -> a -> Bool

signature Convert a b | a -> b
  convert: a -> b

instance Eq_Int_1: Eq Int
  eq x y = x == y

instance Eq_Int_2: Eq Int
  eq x y = x == y

instance Conv_1: Convert Int Bool
  convert x = True

instance Conv_2: Convert Int String
  convert x = \"x\"

type instance AccumType U8 = U32
type instance AccumType U8 = U64
";
        let bs = slab::ingest_memory_modules(&[("bad_cls", bad)]).unwrap();
        let bt = cpu_lex::lex_and_split_cpu(&bs);
        let ba = parser::parse_all_decls_parallel(&bt);
        let (bh, _) = check::check_and_lower_all(&bs, &bt, &ba);
        let bcs = classes::build_and_check_classes(&bt, &ba, &bh);
        assert!(bcs.coherence_errors.iter().any(|e| e.kind == classes::CoherenceErrorKind::OverlappingInstance));
        assert!(bcs.coherence_errors.iter().any(|e| e.kind == classes::CoherenceErrorKind::FundepConflict));
        assert!(bcs.coherence_errors.iter().any(|e| e.kind == classes::CoherenceErrorKind::TypeFamilyConflict));
    }

    #[test]
    fn stage4_effect_rows_evidence_handlers_and_unhandled_negative() {
        let src = "\
effect Throw (e: Type)
  throw: e -> [Throw e] Int

effect Log (r: Region)
  log-msg: Int -> [Log r] Int

handled-ok : Int -> Int
handled-ok x = handle (throw x) with (handler Throw Int
  return v -> v
  throw err -> err)

poly-eff : Int -> [Throw Int, ..r] Int
poly-eff x = throw x

bad-pure : Int -> Int
bad-pure x = throw x
";
        let s = slab::ingest_memory_modules(&[("eff", src)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        let (h, mut c) = check::check_and_lower_all(&s, &t, &a);
        let es = effects::check_and_lower_effects(&t, &a, &h, &mut c);

        assert!(es.effects.len() >= 3); // IO + Throw + Log
        assert!(es.performs_lowered >= 3);
        assert_eq!(es.abortive_handlers, 1);
        // Exactly `bad-pure` must fail closed-row effect checking (not `handled-ok` or `poly-eff`)!
        assert_eq!(es.violations.len(), 1, "expected exactly 1 unhandled-effect violation");
        assert_eq!(
            h.defs[es.violations[0].fn_def_id as usize].name_hash,
            parser::fnv1a(b"bad-pure")
        );
    }

    #[test]
    fn stage4_maranget_nested_exhaustiveness_redundancy_and_specialization() {
        let src = "\
data Color
  | Red: Color
  | Green: Color
  | Blue: Color

data Tree
  | Leaf: Int -> Tree
  | Node: Tree -> Tree -> Tree

ok-color : Color -> Int
ok-color c = case c of
  Red -> 1
  Green -> 2
  Blue -> 3

missing-blue : Color -> Int
missing-blue c = case c of
  Red -> 1
  Green -> 2

redundant-arm : Color -> Int
redundant-arm c = case c of
  Red -> 1
  _ -> 2
  Blue -> 3

missing-nested : Tree -> Int
missing-nested t = case t of
  Leaf n -> n
  Node (Leaf a) (Leaf b) -> a + b

id-poly : forall a. a -> a
id-poly x = x

caller : Int -> Int
caller n = id-poly n
";
        let s = slab::ingest_memory_modules(&[("mtch", src)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        let (h, c) = check::check_and_lower_all(&s, &t, &a);
        let ms = match_spec::analyze_matches_and_specialize(&t, &a, &h, &c);

        let non_exh = ms.diagnostics.iter().filter(|d| d.kind == match_spec::MatchDiagKind::NonExhaustive).count();
        let red = ms.diagnostics.iter().filter(|d| d.kind == match_spec::MatchDiagKind::RedundantArm).count();
        assert_eq!(non_exh, 2, "expected 2 non-exhaustive matches (`missing-blue` and `missing-nested`)");
        assert_eq!(red, 1, "expected 1 redundant arm (`redundant-arm`)");
        assert!(ms.nested_cases >= 1);
        assert!(ms.specializations.len() >= 1, "expected polymorphic specialization of `id-poly`");
    }

    #[test]
    fn stage4_verification_bv_decide_totality_fip_and_machine_bfs_with_negative_mutations() {
        // 1. Bit-blasted CDCL `bv_decide`:
        //    (a) Poly1305 RFC 8439 clamp mask identity over all 2^64 keys
        let clamped = verify::BvExpr::And(
            Box::new(verify::BvExpr::Var(0)),
            Box::new(verify::BvExpr::Const(0x0fff_fffc_0fff_fffc)),
        );
        let poly_goal = verify::BvPred::Eq(
            verify::BvExpr::And(Box::new(clamped), Box::new(verify::BvExpr::Const(0xf000_0003_f000_0003))),
            verify::BvExpr::Const(0),
        );
        assert!(verify::prove_bv_decide(64, 1, &poly_goal).is_ok());

        //    (b) Full bit-blasted CDCL proof: 16-bit ripple-carry add commutativity `a + b == b + a`!
        let add_comm = verify::BvPred::Eq(
            verify::BvExpr::Add(Box::new(verify::BvExpr::Var(0)), Box::new(verify::BvExpr::Var(1))),
            verify::BvExpr::Add(Box::new(verify::BvExpr::Var(1)), Box::new(verify::BvExpr::Var(0))),
        );
        assert!(verify::prove_bv_decide(16, 2, &add_comm).is_ok());

        //    (c) Negative mutation: break mask bit -> CDCL MUST produce a real counterexample!
        let broken_clamp = verify::BvPred::Eq(
            verify::BvExpr::And(
                Box::new(verify::BvExpr::And(
                    Box::new(verify::BvExpr::Var(0)),
                    Box::new(verify::BvExpr::Const(0x0fff_ffff)), // bug: low 2 bits not cleared!
                )),
                Box::new(verify::BvExpr::Const(0x3)),
            ),
            verify::BvExpr::Const(0),
        );
        let cex = verify::prove_bv_decide(32, 1, &broken_clamp).expect_err("broken mask must fail bv_decide");
        assert_ne!((cex[0] & 0x0fff_ffff) & 0x3, 0, "counterexample must actually violate predicate!");

        // 2. Live `machine` + `refines` uncapped BFS + `#[total]` + `#[no-alloc]` positive & negative!
        let good_src = "\
#[total]
good-fact : Int -> Int
good-fact n = if n <= 1 then 1 else n * good-fact (n - 1)

#[no-alloc]
good-add : Int -> Int
good-add x = x + 1

ctr-init : Int
ctr-init = 0

ctr-inc : Int -> Int
ctr-inc s = if s < 5 then s + 1 else s

ctr-inv : Int -> Int
ctr-inv s = if s <= 5 then 1 else 0

ctr-measure : Int -> Int
ctr-measure s = 5 - s

machine BoundedCounter
  init = ctr-init
  actions = [ctr-inc]
  invariants = [ctr-inv]
  measure = ctr-measure
  max_states = 32
";
        let s = slab::ingest_memory_modules(&[("ver_ok", good_src)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        let (h, c) = check::check_and_lower_all(&s, &t, &a);
        let ir = ir_slab::lower_and_analyze_ir(&c);
        let vs = verify::verify_program_parallel(&s, &t, &a, &h, &c, &ir);
        assert_eq!(vs.errors.len(), 0, "valid program should have 0 verification errors: {:?}", vs.errors);
        assert_eq!(vs.machine_results.len(), 1);
        assert_eq!(vs.machine_results[0].explored_states, 6); // states 0, 1, 2, 3, 4, 5!
        assert!(!vs.machine_results[0].capped);
        assert!(vs.machine_results[0].refinement_ok);

        // Negative mutation: break guard `s < 5` -> `s < 7` AND unguarded non-terminating `#[total]`!
        let bad_src = "\
#[total]
bad-loop : Int -> Int
bad-loop n = bad-loop n

ctr-init : Int
ctr-init = 0

ctr-inc : Int -> Int
ctr-inc s = if s < 7 then s + 1 else s

ctr-inv : Int -> Int
ctr-inv s = if s <= 5 then 1 else 0

machine BrokenCounter
  init = ctr-init
  actions = [ctr-inc]
  invariants = [ctr-inv]
  max_states = 32
";
        let bs = slab::ingest_memory_modules(&[("ver_bad", bad_src)]).unwrap();
        let bt = cpu_lex::lex_and_split_cpu(&bs);
        let ba = parser::parse_all_decls_parallel(&bt);
        let (bh, bc) = check::check_and_lower_all(&bs, &bt, &ba);
        let bir = ir_slab::lower_and_analyze_ir(&bc);
        let bvs = verify::verify_program_parallel(&bs, &bt, &ba, &bh, &bc, &bir);
        assert!(bvs.errors.iter().any(|e| e.kind == verify::VerifyErrorKind::NonTerminatingTotal));
        assert!(bvs.errors.iter().any(|e| e.kind == verify::VerifyErrorKind::MachineInvariantViolation && e.detail == 6));
    }

    #[test]
    fn stage4_heap_adt_closure_perceus_rc_zero_leaks_and_dynamic_linking() {
        // 1. Live JIT execution of Heap ADT allocation + field store/load + tag load + Closure alloc + Perceus RC dup/drop!
        runtime_abi::stage4_reset_live_blocks();
        let mut ir = ir_slab::IrSlab {
            op: Vec::new(),
            rep: Vec::new(),
            dst: Vec::new(),
            src_a: Vec::new(),
            src_b: Vec::new(),
            live_after: Vec::new(),
            fns: Vec::new(),
            rodata: Vec::new(),
            total_rc_dups: 0,
            total_rc_drops: 0,
            total_dce_removed: 0,
            lower_ms: 0.0,
            dataflow_ms: 0.0,
            merge_ms: 0.0,
        };
        let mut emit = |op: u8, rep: u8, d: u32, a: u32, b: u32| {
            ir.op.push(op);
            ir.rep.push(rep);
            ir.dst.push(d);
            ir.src_a.push(a);
            ir.src_b.push(b);
            ir.live_after.push(0);
        };
        // v0 = alloc_ctor(tag=7, fields=2); store f0=25, f1=17; dup(v0); tag=load_tag(v0);
        // f0=load_field(v0,0); f1=load_field(v0,1); cl=alloc_closure(fn_ptr=0, env=1);
        // drop(cl); drop(v0); drop(v0); return tag + f0 + f1 (= 7 + 25 + 17 = 49)
        emit(ir_slab::IR_ALLOC_OBJ, type_slab::CT_PTR, 0, 7, 2);
        emit(ir_slab::IR_CONST_I64, type_slab::CT_I64, 1, 25, 0);
        emit(ir_slab::IR_CONST_I64, type_slab::CT_I64, 2, 17, 0);
        emit(ir_slab::IR_STORE_FIELD, type_slab::CT_UNIT, 0, 1, 0);
        emit(ir_slab::IR_STORE_FIELD, type_slab::CT_UNIT, 0, 2, 1);
        emit(ir_slab::IR_RC_DUP, type_slab::CT_UNIT, ir_slab::NO_VREG, 0, 0);
        emit(ir_slab::IR_LOAD_TAG, type_slab::CT_I64, 3, 0, 0);
        emit(ir_slab::IR_LOAD_FIELD, type_slab::CT_I64, 4, 0, 0);
        emit(ir_slab::IR_LOAD_FIELD, type_slab::CT_I64, 5, 0, 1);
        emit(ir_slab::IR_CONST_I64, type_slab::CT_I64, 6, 0, 0);
        emit(ir_slab::IR_ALLOC_CLOSURE, type_slab::CT_CLOSURE, 7, 6, 1);
        emit(ir_slab::IR_RC_DROP, type_slab::CT_UNIT, ir_slab::NO_VREG, 7, 0);
        emit(ir_slab::IR_RC_DROP, type_slab::CT_UNIT, ir_slab::NO_VREG, 0, 0);
        emit(ir_slab::IR_RC_DROP, type_slab::CT_UNIT, ir_slab::NO_VREG, 0, 0);
        emit(ir_slab::IR_ADD, type_slab::CT_I64, 8, 4, 5);
        emit(ir_slab::IR_ADD, type_slab::CT_I64, 9, 3, 8);
        emit(ir_slab::IR_RET, type_slab::CT_I64, ir_slab::NO_VREG, 9, 0);

        ir.fns.push(ir_slab::IrFnMeta {
            def_id: 0,
            mod_id: 0,
            name_tok: 0,
            name_hash: parser::fnv1a(b"heap_test"),
            inst_start: 0,
            inst_len: ir.op.len() as u32,
            vreg_count: 10,
            arity: 0,
            ret_rep: type_slab::CT_I64,
            max_live_regs: 10,
            is_leaf: 0,
            has_branches: 0,
            rc_dups: 1,
            rc_drops: 3,
            dce_removed: 0,
        });

        #[cfg(target_os = "macos")]
        {
            let code = aarch64::compile_aarch64_parallel(&ir, 1);
            let jit = macho_link::JitSlab::from_code_slab(&code, &ir.rodata).expect("MAP_JIT heap");
            let res = unsafe { jit.fn0_i64(code.fns[0].word_offset)() };
            assert_eq!(res, 49, "Heap ADT + closure + Perceus RC must compute 7+25+17=49");
            assert_eq!(runtime_abi::stage4_live_blocks(), 0, "Perceus RC leak detected!");
        }
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        {
            let code = x86_64::compile_x86_64_parallel(&ir, 1);
            let jit = elf_link::LinuxJitSlab::from_bytes(&code.bytes).expect("Linux JIT heap");
            let res = unsafe { jit.fn0_i64(code.fns[0].byte_offset)() };
            assert_eq!(res, 49, "Heap ADT + closure + Perceus RC must compute 7+25+17=49");
            assert_eq!(runtime_abi::stage4_live_blocks(), 0, "Perceus RC leak detected!");
        }

        // 2. Live kernel execution of IN-PROCESS DYNAMICALLY LINKED binary calling real C `strlen`!
        let mut imports = runtime_abi::DynamicImportTable::with_default_libc();
        let _strlen_sym = imports.add_import("strlen", 1);
        let msg = b"hello-cinch-stage4!"; // 19 bytes!
        let str_off = imports.intern_cstr(msg);

        #[cfg(target_os = "macos")]
        {
            // Code at __TEXT + 0x1000:
            //   stp x29, x30, [sp, #-16]!
            //   mov x29, sp
            //   adrp x0, rodata_page  (same 16 KiB page -> page_delta = 0!)
            //   add x0, x0, #rodata_page_off
            //   bl stub_0             (stub 0 sits right after our 7 words!)
            //   ldp x29, x30, [sp], #16
            //   ret                   (LC_MAIN returns w0 as process exit code!)
            let code_len_words = 7usize;
            let text_off = 0x1000usize;
            let stubs_off = text_off + code_len_words * 4;
            let rodata_off = (stubs_off + 12 + 7) & !7;
            let str_addr_off = (rodata_off + str_off as usize) & 0xfff;
            let adrp_pc_page = (text_off + 2 * 4) & !0xfff;
            let rodata_page = (rodata_off + str_off as usize) & !0xfff;
            let page_delta = ((rodata_page as i64 - adrp_pc_page as i64) >> 12) as i32;

            let words = vec![
                aarch64::enc_stp_pre(29, 30, 31, -16),
                aarch64::enc_mov_sp(29, 31),
                aarch64::enc_adrp(0, page_delta),
                aarch64::enc_add_imm(0, 0, str_addr_off as u32),
                aarch64::enc_bl((code_len_words - 4) as i32), // bl -> stub 0!
                aarch64::enc_ldp_post(29, 30, 31, 16),
                aarch64::enc_ret(),
            ];
            let (img, st) = macho_link::build_macho_arm64_dynamic_image(&words, 0, &imports, "cinch.dyn.test");
            let tmp = std::env::temp_dir().join("cinch-stage4-dyn-macho-test");
            let _ = macho_link::write_macho_image(&img, st, &tmp).expect("write dyn Mach-O");
            let status = std::process::Command::new(&tmp).status().expect("run dyn Mach-O");
            let _ = std::fs::remove_file(&tmp);
            assert_eq!(status.code(), Some(19), "Dynamic Mach-O LC_DYLD_CHAINED_FIXUPS strlen() must exit 19!");
        }

        // Cross-emit & (on Linux x86_64) EXECUTE real dynamic ELF64 calling libc.so.6 `strlen`!
        {
            // Two-pass layout: measure exact `text_vaddr`, `stubs_vaddr`, `rodata_vaddr` with dummy 32B code,
            // then emit exact `lea rdi, [rip+rodata]; call stub_0; mov rdi, rax; mov eax, 60; syscall`!
            let dummy = vec![0x90u8; 32];
            let (_, layout, _) = elf_link::build_elf64_dynamic_image(
                elf_link::ElfArch::X86_64,
                &dummy,
                0,
                &imports,
                None,
            );
            let mut code = Vec::with_capacity(32);
            // lea rdi, [rip + disp32] (48 8d 3d <disp32>) -> 7 bytes, next RIP = text_vaddr + 7
            let str_va = layout.rodata_vaddr + str_off as u64;
            let lea_disp = (str_va as i64 - (layout.text_vaddr as i64 + 7)) as i32;
            code.extend_from_slice(&[0x48, 0x8d, 0x3d]);
            code.extend_from_slice(&lea_disp.to_le_bytes());
            // call stub_0 (e8 <rel32>) -> 5 bytes, next RIP = text_vaddr + 12
            let call_disp = (layout.stubs_vaddr as i64 - (layout.text_vaddr as i64 + 12)) as i32;
            x86_64::emit_call_rel32(&mut code, call_disp);
            // mov rdi, rax; mov rax, 60 (SYS_exit); syscall
            x86_64::emit_mov_rr(&mut code, x86_64::RDI, x86_64::RAX);
            x86_64::emit_mov_ri64(&mut code, x86_64::RAX, 60);
            x86_64::emit_syscall(&mut code);
            while code.len() < 32 {
                x86_64::emit_nop(&mut code);
            }
            let (elf_img, _, st) = elf_link::build_elf64_dynamic_image(
                elf_link::ElfArch::X86_64,
                &code,
                0,
                &imports,
                None,
            );
            assert_eq!(&elf_img.as_slice()[0..4], b"\x7fELF");
            #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
            {
                let tmp = std::env::temp_dir().join("cinch-stage4-dyn-elf-test");
                let _ = elf_link::write_elf_executable(&elf_img, st, &tmp).expect("write dyn ELF");
                let status = std::process::Command::new(&tmp).status().expect("run dyn ELF");
                let _ = std::fs::remove_file(&tmp);
                assert_eq!(status.code(), Some(19), "Dynamic ELF64 DT_NEEDED libc strlen() must exit 19!");
            }
            #[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
            let _ = st;
        }
    }

    #[test]
    fn stage4_rewrite_rules_and_algebraic_simplification_jit_e2e() {
        let src = "\
align32 : Int -> Int
align32 n = n + 31

#[rewrite]
proof align-idem: (n: Int) -> align32 (align32 n) == align32 n
align-idem n = by bv_decide

calc : Int -> Int
calc x = align32 (align32 x) + (x - x) + (x * 0) + (0 + (-(-x)) * 1)
";
        let s = slab::ingest_memory_modules(&[("rw", src)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        let (h, mut c) = check::check_and_lower_all(&s, &t, &a);
        let rw = rewrite::extract_and_apply_rewrites(&t, &a, &h, &mut c);
        assert_eq!(rw.rules_indexed, 1, "expected 1 #[rewrite] rule indexed");
        assert!(rw.user_rewrites_applied >= 1, "expected align32 (align32 x) -> align32 x rewrite");
        assert!(rw.algebraic_rewrites_applied >= 3, "expected algebraic simplifications (x-x, x*0, -(-x), *1, +0)");

        // JIT-compile & execute rewritten `calc(10)`:
        // align32(10) + 0 + 0 + 10 = (10 + 31) + 10 = 51!
        let ir = ir_slab::lower_and_analyze_ir(&c);
        let ch = parser::fnv1a(b"calc");
        #[cfg(target_os = "macos")]
        {
            let code = aarch64::compile_aarch64_parallel(&ir, h.defs.len());
            let off = code.fns.iter().find(|f| f.name_hash == ch).unwrap().word_offset;
            let jit = macho_link::JitSlab::from_words(&code.words).unwrap();
            assert_eq!(unsafe { jit.fn1_i64(off)(10) }, 51);
        }
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        {
            let code = x86_64::compile_x86_64_parallel(&ir, h.defs.len());
            let off = code.fns.iter().find(|f| f.name_hash == ch).unwrap().byte_offset;
            let jit = elf_link::LinuxJitSlab::from_bytes(&code.bytes).unwrap();
            assert_eq!(unsafe { jit.fn1_i64(off)(10) }, 51);
        }
    }

    #[test]
    fn stage4_live_cinch_bv_decide_helper_inlining_and_mutation_counterexample() {
        let good = "\
align32 : U32 -> U32
align32 n = bit-and-u32 (wrapping-add-u32 n 31) 4294967264

proof align32-aligned: (n: U32) -> bit-and-u32 (align32 n) 31 == 0
align32-aligned n = by bv_decide

proof align32-idem: (n: U32) -> align32 (align32 n) == align32 n
align32-idem n = by bv_decide
";
        let s = slab::ingest_memory_modules(&[("bv_live", good)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        let (h, c) = check::check_and_lower_all(&s, &t, &a);
        let ir = ir_slab::lower_and_analyze_ir(&c);
        let vs = verify::verify_program_parallel(&s, &t, &a, &h, &c, &ir);
        assert_eq!(vs.errors.len(), 0, "valid live bv_decide proofs failed: {:?}", vs.errors);
        assert_eq!(vs.bv_proved_live + vs.bv_cache_hits, 2, "expected both Cinch proofs proved/cached live!");

        // Negative mutation: flip bit 0 in align32's mask (`4294967264` -> `4294967265`) -> MUST fail with counterexample!
        let broken = "\
align32 : U32 -> U32
align32 n = bit-and-u32 (wrapping-add-u32 n 31) 4294967265

proof align32-aligned: (n: U32) -> bit-and-u32 (align32 n) 31 == 0
align32-aligned n = by bv_decide
";
        let bs = slab::ingest_memory_modules(&[("bv_bad", broken)]).unwrap();
        let bt = cpu_lex::lex_and_split_cpu(&bs);
        let ba = parser::parse_all_decls_parallel(&bt);
        let (bh, bc) = check::check_and_lower_all(&bs, &bt, &ba);
        let bir = ir_slab::lower_and_analyze_ir(&bc);
        let bvs = verify::verify_program_parallel(&bs, &bt, &ba, &bh, &bc, &bir);
        assert!(
            bvs.errors.iter().any(|e| e.kind == verify::VerifyErrorKind::BvDecideCounterexample),
            "mutated Cinch align32 mask MUST fail live bv_decide with counterexample!"
        );
    }

    #[test]
    fn stage4_multifield_record_machine_and_external_invariant_bfs_with_mutation() {
        let good = "\
data WalState = {
  appended: Int,
  durable: Int,
}

wal-init : WalState
wal-init = WalState { appended = 0, durable = 0 }

wal-append : WalState -> WalState
wal-append s =
  if s.appended < 3 then WalState { appended = s.appended + 1, durable = s.durable }
  else s

wal-fsync : WalState -> WalState
wal-fsync s =
  if s.durable < s.appended then WalState { appended = s.appended, durable = s.durable + 1 }
  else s

machine MiniWal
  state = WalState
  init = wal-init
  actions = [wal-append, wal-fsync]
  max_states = 64

#[invariant(MiniWal)]
wal-safe : WalState -> Int
wal-safe s = if s.durable <= s.appended then 1 else 0
";
        let s = slab::ingest_memory_modules(&[("wal_ok", good)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        let (h, c) = check::check_and_lower_all(&s, &t, &a);
        let ir = ir_slab::lower_and_analyze_ir(&c);
        let vs = verify::verify_program_parallel(&s, &t, &a, &h, &c, &ir);
        assert_eq!(vs.errors.len(), 0, "valid multi-field MiniWal failed: {:?}", vs.errors);
        assert_eq!(vs.machine_results.len(), 1);
        // Reachable (appended, durable) pairs with 0 <= durable <= appended <= 3: 1+2+3+4 = 10 states!
        assert_eq!(vs.machine_results[0].explored_states, 10, "expected exact 10 reachable (appended, durable) states!");
        assert!(!vs.machine_results[0].capped);

        // Negative mutation: break `wal-fsync` to allow `durable = s.appended + 1` -> MUST violate `#[invariant(MiniWal)]`!
        let bad = good.replace("durable = s.durable + 1", "durable = s.appended + 1").replace("if s.durable < s.appended", "if s.durable <= s.appended");
        let bs = slab::ingest_memory_modules(&[("wal_bad", &bad)]).unwrap();
        let bt = cpu_lex::lex_and_split_cpu(&bs);
        let ba = parser::parse_all_decls_parallel(&bt);
        let (bh, bc) = check::check_and_lower_all(&bs, &bt, &ba);
        let bir = ir_slab::lower_and_analyze_ir(&bc);
        let bvs = verify::verify_program_parallel(&bs, &bt, &ba, &bh, &bc, &bir);
        assert!(
            bvs.errors.iter().any(|e| e.kind == verify::VerifyErrorKind::MachineInvariantViolation),
            "broken multi-field WalState fsync guard MUST fail BFS invariant!"
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn stage4_standalone_macho_full_language_tco_closures_adts_io_sha256() {
        let src = r#"
data Opt a
  | MyNone: Opt a
  | MySome: a -> Opt a

data Pair = {
  left: Int,
  right: Int,
}

add5 : Int -> Int -> Int -> Int -> Int -> Int
add5 a b c d e = a + b + c + d + e

sum-loop : Int -> Int -> Int
sum-loop n acc =
  if n == 0 then acc
  else sum-loop (n - 1) (acc + n)

apply1 : (Int -> Int) -> Int -> Int
apply1 f x = f x

unwrap-pair : Opt Pair -> Int
unwrap-pair o = case o of
  MyNone -> 0
  MySome p -> p.left * 10 + p.right

main : Int
main =
  let
    -- 1. Multi-arg call: 1+2+3+4+5 = 15
    s5 = add5 1 2 3 4 5
    -- 2. 1,000,000-iteration self-TCO loop (O(1) stack!): 1000000*1000001/2 = 500000500000
    big = sum-loop 1000000 0
    -- 3. ADT + Record + nested destructuring + projection: 3*10 + 7 = 37
    p = Pair { right = 7, left = 3 }
    adtv = unwrap-pair (MySome p)
    -- 4. Closure with free-variable capture: 6 * 7 + 1 = 43
    k = 7
    clv = apply1 (\x -> x * k + 1) 6
    -- 5. Bitwise + shifts + ByteBuf + FNV-1a
    bw = bor-u64 (shl-u64 1 8) (band-u64 255 15)
    b = buf-new 64
    b1 = buf-push-str b "hello-cinch"
    h = buf-fnv1a b1 0 (buf-len b1)
    -- 6. CLI argv + POSIX file read + write + Apple hardware CC_SHA256!
    in-path = cli-argv 1
    out-path = cli-argv 2
    content = fs-read-file in-path
    sha-buf = buf-resize-zero (buf-new 32) 32
    _ = crypto-sha256-page content 0 (buf-len content) sha-buf 0
    _ = fs-write-file out-path sha-buf
    _ = io-print-int big
    _ = io-print-int s5
    _ = io-print-int adtv
    _ = io-print-int clv
    _ = io-print-int bw
    _ = io-print-int (buf-len content)
    _ = io-print-int h
    _ = buf-free b1
    _ = buf-free sha-buf
    _ = buf-free content
  in 42
"#;
        let s = slab::ingest_memory_modules(&[("e2e_full", src)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        assert_eq!(a.error_count, 0, "parse errors in standalone full test");
        let (h, c) = check::check_and_lower_all(&s, &t, &a);
        let ir = ir_slab::lower_and_analyze_ir_with_src(&c, s.bytes.as_slice());
        let code = aarch64::compile_aarch64_parallel(&ir, h.defs.len());
        let main_h = parser::fnv1a(b"main");
        let main_fn = code.fns.iter().find(|f| f.name_hash == main_h).expect("main fn");
        let (img, st) = macho_link::build_standalone_macho_arm64(
            &code,
            &ir.rodata,
            main_fn.word_offset,
            "cinch.e2e.full",
        );

        let tmp_dir = std::env::temp_dir().join("cinch-stage4-m1-e2e");
        let _ = std::fs::create_dir_all(&tmp_dir);
        let exe_path = tmp_dir.join("e2e_full_bin");
        let in_path = tmp_dir.join("input.txt");
        let out_path = tmp_dir.join("sha256.bin");
        std::fs::write(&in_path, b"abc").unwrap();
        let _ = macho_link::write_macho_image(&img, st, &exe_path).expect("write standalone Mach-O");

        let output = std::process::Command::new(&exe_path)
            .arg(&in_path)
            .arg(&out_path)
            .output()
            .expect("exec standalone Mach-O");
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            output.status.code(),
            Some(42),
            "exit mismatch; stdout={stdout}, stderr={stderr}"
        );
        let lines: Vec<&str> = stdout.lines().collect();
        assert_eq!(lines.len(), 7, "expected 7 printed lines, got: {lines:?}");
        assert_eq!(lines[0], "500000500000"); // 1M-iter TCO loop!
        assert_eq!(lines[1], "15");           // add5
        assert_eq!(lines[2], "37");           // ADT + Record + nested destructuring
        assert_eq!(lines[3], "43");           // closure with free-var capture
        assert_eq!(lines[4], "271");          // (1 << 8) | (255 & 15) = 256 | 15 = 271
        assert_eq!(lines[5], "3");            // len("abc")
        let expected_fnv = parser::fnv1a(b"hello-cinch") as i64;
        assert_eq!(lines[6], expected_fnv.to_string());

        // Verify SHA-256("abc") written by the standalone Cinch executable!
        let sha_bytes = std::fs::read(&out_path).expect("read sha256 output");
        assert_eq!(sha_bytes.len(), 32);
        // Official NIST SHA-256("abc") = ba7816bf 8f01cfea 414140de 5dae2223 b00361a3 96177a9c b410ff61 f20015ad
        let expected_sha: [u8; 32] = [
            0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea,
            0x41, 0x41, 0x40, 0xde, 0x5d, 0xae, 0x22, 0x23,
            0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c,
            0xb4, 0x10, 0xff, 0x61, 0xf2, 0x00, 0x15, 0xad,
        ];
        assert_eq!(&sha_bytes[..], &expected_sha[..], "hardware CC_SHA256 mismatch!");
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn stage4_selfhost_s1_s2_s3_ragreedy_sub100ms_fixed_point_and_e2e_user_compile() {
        let repo_root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("canonical repo root");
        let selfhost_dir = repo_root.join("compiler/selfhost");
        assert!(selfhost_dir.join("package.toml").exists(), "missing compiler/selfhost/package.toml");

        let tmp_dir = std::env::temp_dir().join("cinch-stage4-selfhost-fixpoint-test");
        let _ = std::fs::remove_dir_all(&tmp_dir);
        std::fs::create_dir_all(&tmp_dir).unwrap();
        let s1_path = tmp_dir.join("cinch-s1");
        let s2_path = tmp_dir.join("cinch-s2");
        let s3_path = tmp_dir.join("cinch-s3");

        // Stage 0 -> Stage 1 (Rust Stage 4 RAGreedy compiles pure-Cinch compiler/selfhost -> S1)
        let manifest = std::fs::read_to_string(selfhost_dir.join("package.toml"))
            .expect("read compiler/selfhost/package.toml");
        let mod_paths: Vec<(String, std::path::PathBuf)> = manifest
            .lines()
            .filter_map(|line| {
                let idx = line.find("path = \"")?;
                let rest = &line[idx + 8..];
                let end = rest.find('"')?;
                let rel = &rest[..end];
                Some((rel.trim_end_matches(".cinch").to_owned(), selfhost_dir.join(rel)))
            })
            .collect();
        assert!(mod_paths.len() >= 17, "expected >= 17 selfhost modules in package.toml");
        let s = slab::ingest_source_slab_with_slice_size(&mod_paths, slab::CPU_SLICE_BYTES)
            .expect("ingest selfhost");
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        assert_eq!(a.error_count, 0, "parse errors in compiler/selfhost");
        let (h, c) = check::check_and_lower_all(&s, &t, &a);
        let ir = ir_slab::lower_and_analyze_ir_with_src(&c, s.bytes.as_slice());
        let code = aarch64::compile_aarch64_parallel(&ir, h.defs.len());
        let main_h = parser::fnv1a(b"main");
        let main_fn = code.fns.iter().find(|f| f.name_hash == main_h).expect("selfhost main");
        let (img_s1, st_s1) = macho_link::build_standalone_macho_arm64(
            &code,
            &ir.rodata,
            main_fn.word_offset,
            "cinch.selfhost",
        );
        let _ = macho_link::write_macho_image(&img_s1, st_s1, &s1_path).expect("write S1");

        // Stage 1 -> Stage 2 (pure-Cinch S1 compiles compiler/selfhost -> S2)
        let out_s1 = std::process::Command::new(&s1_path)
            .arg("build")
            .arg(&selfhost_dir)
            .arg("-o")
            .arg(&s2_path)
            .output()
            .expect("exec S1");
        assert!(
            out_s1.status.success(),
            "S1 -> S2 failed: status={:?} stdout={} stderr={}",
            out_s1.status,
            String::from_utf8_lossy(&out_s1.stdout),
            String::from_utf8_lossy(&out_s1.stderr)
        );

        // Stage 2 -> Stage 3 (pure-Cinch S2 compiled by S1 compiles compiler/selfhost -> S3)
        let t_s2 = std::time::Instant::now();
        let out_s2 = std::process::Command::new(&s2_path)
            .arg("build")
            .arg(&selfhost_dir)
            .arg("-o")
            .arg(&s3_path)
            .output()
            .expect("exec S2");
        let s2_wall_ms = t_s2.elapsed().as_secs_f64() * 1000.0;
        let s2_stdout = String::from_utf8_lossy(&out_s2.stdout);
        assert!(
            out_s2.status.success(),
            "S2 -> S3 failed: status={:?} stdout={s2_stdout} stderr={}",
            out_s2.status,
            String::from_utf8_lossy(&out_s2.stderr)
        );

        // Parse internal compiler `total_us=...` reported by S2 itself and assert sub-100ms!
        let total_us: u64 = s2_stdout
            .lines()
            .find_map(|l| l.strip_prefix("total_us=").and_then(|v| v.trim().parse().ok()))
            .expect("S2 should report total_us=");
        eprintln!(
            "selfhost S2->S3 RAGreedy fixed point: internal={:.2}ms wall={:.2}ms",
            total_us as f64 / 1000.0,
            s2_wall_ms
        );
        assert!(
            total_us < 100_000,
            "S2 -> S3 self-compilation exceeded 100ms budget: {total_us} us"
        );

        // Bit-for-bit deterministic fixed point: bytes(S2) == bytes(S3)!
        let bytes_s2 = std::fs::read(&s2_path).expect("read S2");
        let bytes_s3 = std::fs::read(&s3_path).expect("read S3");
        assert_eq!(bytes_s2.len(), bytes_s3.len(), "S2/S3 byte length mismatch");
        assert_eq!(bytes_s2, bytes_s3, "S2 != S3: self-hosting fixed point diverged!");

        // Prove S3 compiles & executes a real full-language Cinch user program!
        let user_src = "\
data Tree =
  | Leaf : Int -> Tree
  | Node : Tree -> Int -> Tree -> Tree

data Pair = {
  p-a: Int,
  p-b: Int,
}

sum5 : Int -> Int -> Int -> Int -> Int -> Int
sum5 a b c d e = a + b * 2 + c * 3 + d * 4 + e * 5

loop-sum : Int -> Int -> Int
loop-sum n acc =
  if n <= 0 then acc
  else loop-sum (n - 1) (acc + n)

tree-sum : Tree -> Int
tree-sum t =
  case t of
    Leaf x -> x
    Node l v r -> tree-sum l + v + tree-sum r

make-adder : Int -> Int -> Int
make-adder base = \\x -> base + x

main : Int
main =
  let
    s5 = sum5 1 2 3 4 5
    tco = loop-sum 1000000 0
    tr = Node (Leaf 10) 20 (Node (Leaf 30) 40 (Leaf 50))
    ts = tree-sum tr
    pr = Pair { p-a = 100, p-b = 23 }
    pv = pr.p-a + pr.p-b
    add7 = make-adder 7
    cl = add7 35
    src = str-to-buf \"abc\"
    dig = buf-resize-zero (buf-new 32) 32
    _ = crypto-sha256-page src 0 (buf-len src) dig 0
    d0 = buf-get-u32 dig 0
    _ = io-print-int s5
    _ = io-print-int tco
    _ = io-print-int ts
    _ = io-print-int pv
    _ = io-print-int cl
    _ = io-print-int d0
    _ = io-print-int (cli-argc)
  in if s5 == 55 && tco == 500000500000 && ts == 150 && pv == 123 && cl == 42 && d0 == 0xbf1678ba then 0 else 1
";
        // Build `prelude.cpk` from ALL 525 modules of `packages/stdlib/` using pure-Cinch `S3`!
        let prelude_dir = repo_root.join("packages/stdlib");
        let prelude_cpk = tmp_dir.join("prelude.cpk");
        let out_pre = std::process::Command::new(&s3_path)
            .args([
                "build",
                "--check-only",
                prelude_dir.to_str().unwrap(),
                "--emit-cpk",
                prelude_cpk.to_str().unwrap(),
            ])
            .output()
            .expect("S3 check 525 prelude modules");
        assert!(
            out_pre.status.success(),
            "S3 failed to check 525-module packages/stdlib: stdout={} stderr={}",
            String::from_utf8_lossy(&out_pre.stdout),
            String::from_utf8_lossy(&out_pre.stderr)
        );
        let pre_cpk_bytes = std::fs::read(&prelude_cpk).expect("read prelude.cpk");
        assert!(pre_cpk_bytes.starts_with(b"CINCHPK1") && pre_cpk_bytes.len() > 100_000);

        // Check the range of a single qualified constructor. Give
        // the malformed variant a valid digest to exercise range checking.
        #[cfg(target_os = "macos")]
        for start in [0u32, 1] {
            let mut fixture = b"CINCHPK1".to_vec();
            for value in [2, 1, 0, 1, 0, 0, start, 1] {
                fixture.extend_from_slice(&value.to_le_bytes());
            }
            fixture.extend_from_slice(&parser::fnv1a(b"example").to_le_bytes());
            fixture.extend_from_slice(&parser::fnv1a(b"Item").to_le_bytes());
            fixture.extend_from_slice(&macho_link::sha256_hardware(&fixture));
            let path = tmp_dir.join("fixture.cpk");
            std::fs::write(&path, fixture).unwrap();
            let output = std::process::Command::new(&s3_path)
                .args(["build", "--check-only", "--import-cpk"]).arg(&path).arg(&prelude_dir)
                .output().unwrap();
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.success(), start == 0, "{stderr}");
            assert_eq!(stderr.contains("invalid or corrupted CINCHPK1"), start != 0);
        }

        let user_src_path = tmp_dir.join("user_e2e.cinch");
        let user_exe_path = tmp_dir.join("user_e2e_bin");
        std::fs::write(&user_src_path, user_src).unwrap();

        let out_s3 = std::process::Command::new(&s3_path)
            .arg("build")
            .arg("--import-cpk")
            .arg(&prelude_cpk)
            .arg(&user_src_path)
            .arg("-o")
            .arg(&user_exe_path)
            .output()
            .expect("exec S3");
        assert!(
            out_s3.status.success(),
            "S3 user build failed: {}",
            String::from_utf8_lossy(&out_s3.stderr)
        );

        let user_run = std::process::Command::new(&user_exe_path)
            .arg("alpha")
            .arg("beta")
            .output()
            .expect("exec S3-built user binary");
        let user_out = String::from_utf8_lossy(&user_run.stdout);
        assert_eq!(user_run.status.code(), Some(0), "user binary failed; stdout={user_out}");
        let lines: Vec<&str> = user_out.lines().collect();
        assert_eq!(
            lines,
            vec!["55", "500000500000", "150", "123", "42", "3205920954", "3"]
        );

        // Verify pure-Cinch S3 full-language & formal verification parity (positive + .cpk + negative mutations)!
        let verified_ok_src = "\
data Color = Red | Green | Blue
signature Eq a where
  eq-val : a -> a -> Bool
instance Eq Int where
  eq-val x y = x == y
signature Conv a b | a -> b where
  conv : a -> b
instance Conv Int Bool where
  conv x = x /= 0
effect Log where
  log-msg : Int -> Int
#[fip]
fast-add : Int -> Int -> Int
fast-add x y = (x + 0) + (y * 1)
#[decreases(n)]
count-down : (n: Int) -> Int
count-down n = if n <= 0 then 0 else count-down (n - 1)
double-u4 : Int -> Int
double-u4 x = x + x
proof double-even : (x: U4) -> (double-u4 x) % 2 == 0 by bv_decide
m-init : Int
m-init = 0
m-inc : Int -> Int
m-inc s = if s < 5 then s + 1 else s
m-inv : Int -> Bool
m-inv s = s >= 0 && s <= 5
machine Counter where
  init = m-init
  action = m-inc
  invariant = m-inv
color-code : Color -> Int
color-code c = case c of
  Red -> 1
  Green -> 2
  Blue -> 3
main : Int
main = if fast-add 20 22 == 42 && count-down 10 == 0 && color-code Blue == 3 then 0 else 1
";
        let vok_path = tmp_dir.join("verified_ok.cinch");
        let vok_bin = tmp_dir.join("verified_ok_bin");
        let vok_cpk = tmp_dir.join("verified_ok.cpk");
        std::fs::write(&vok_path, verified_ok_src).unwrap();
        let out_vok = std::process::Command::new(&s3_path)
            .args([
                "build",
                "--import-cpk",
                prelude_cpk.to_str().unwrap(),
                vok_path.to_str().unwrap(),
                "-o",
                vok_bin.to_str().unwrap(),
                "--emit-cpk",
                vok_cpk.to_str().unwrap(),
            ])
            .output()
            .expect("S3 compile verified_ok");
        assert!(
            out_vok.status.success(),
            "S3 should accept valid verified program: stdout={} stderr={}",
            String::from_utf8_lossy(&out_vok.stdout),
            String::from_utf8_lossy(&out_vok.stderr)
        );
        let cpk_bytes = std::fs::read(&vok_cpk).expect("read emitted CINCHPK1 .cpk");
        assert!(cpk_bytes.starts_with(b"CINCHPK1"), "CPK magic mismatch");
        assert!(cpk_bytes.len() >= 64, "CPK too small");
        let run_vok = std::process::Command::new(&vok_bin).output().expect("exec verified_ok");
        assert!(run_vok.status.success(), "verified_ok execution failed");

        // Full 221-module `compiler/cinch` + `Run.Pipeline.cinch` check via pure-Cinch S3!
        let mut compiler_files: Vec<String> = Vec::new();
        let compiler_root = repo_root.join("compiler/cinch");
        fn collect_cinch_files(dir: &std::path::Path, out: &mut Vec<String>) {
            let mut entries: Vec<_> = std::fs::read_dir(dir)
                .unwrap()
                .filter_map(|e| e.ok())
                .collect();
            entries.sort_by_key(|e| e.path());
            for e in entries {
                let p = e.path();
                if p.is_dir() {
                    collect_cinch_files(&p, out);
                } else if p.extension().and_then(|s| s.to_str()) == Some("cinch") {
                    out.push(p.to_string_lossy().into_owned());
                }
            }
        }
        collect_cinch_files(&compiler_root, &mut compiler_files);
        let run_pipeline = repo_root.join("compiler/programs/Run.Pipeline.cinch");
        if run_pipeline.exists() {
            compiler_files.push(run_pipeline.to_string_lossy().into_owned());
        }
        assert!(
            compiler_files.len() >= 200,
            "expected >= 200 compiler/cinch modules, found {}",
            compiler_files.len()
        );
        let compiler_cpk = tmp_dir.join("compiler.cpk");
        let mut comp_args: Vec<String> = vec![
            "build".into(),
            "--check-only".into(),
            "--import-cpk".into(),
            prelude_cpk.to_string_lossy().into_owned(),
            "--emit-cpk".into(),
            compiler_cpk.to_string_lossy().into_owned(),
        ];
        comp_args.extend(compiler_files.iter().cloned());
        let t_comp_chk = std::time::Instant::now();
        let out_comp_chk = std::process::Command::new(&s3_path)
            .args(&comp_args)
            .output()
            .expect("S3 check 221-module compiler/cinch");
        let comp_chk_ms = t_comp_chk.elapsed().as_secs_f64() * 1000.0;
        assert!(
            out_comp_chk.status.success(),
            "S3 MUST check all {} compiler/cinch modules with 0 errors: stdout={} stderr={}",
            compiler_files.len(),
            String::from_utf8_lossy(&out_comp_chk.stdout),
            String::from_utf8_lossy(&out_comp_chk.stderr)
        );
        let comp_cpk_bytes = std::fs::read(&compiler_cpk).expect("read compiler.cpk");
        assert!(comp_cpk_bytes.starts_with(b"CINCHPK1"), "compiler.cpk magic mismatch");
        assert!(comp_cpk_bytes.len() > 100_000, "compiler.cpk too small: {}", comp_cpk_bytes.len());
        eprintln!(
            "S3 checked ALL {} compiler/cinch modules in {:.1}ms -> compiler.cpk ({} KiB)",
            compiler_files.len(),
            comp_chk_ms,
            comp_cpk_bytes.len() / 1024
        );

        // Full Milestone 2 E2E: instance method lowering + lexical handle/perform + where + do + foreign import + --link-dylib!
        let m2_c = tmp_dir.join("m2test.c");
        let m2_dylib = tmp_dir.join("libm2test.dylib");
        std::fs::write(&m2_c, "long m2_add_seven(long x) { return x + 7; }\n").unwrap();
        let cc_st = std::process::Command::new("clang")
            .args([
                "-shared",
                "-fPIC",
                m2_c.to_str().unwrap(),
                "-o",
                m2_dylib.to_str().unwrap(),
            ])
            .status()
            .expect("build libm2test.dylib");
        assert!(cc_st.success(), "clang failed to build libm2test.dylib");

        let m2_src = "\
module M2E2E

signature Bump a where
  bump : a -> Int

instance Bump Int where
  bump x = x + 3

effect Ask where
  ask : Int -> Int

use-where : Int -> Int
use-where n = res
  where
    res = n + 4

use-do : Int -> Int
use-do n = do
  a <- n + 5
  b <- a + 6
  b

foreign import \"abs\" c-abs : Int -> Int
foreign import \"m2_add_seven\" c-add7 : Int -> Int

main : Int
main =
  let a = bump 7 in
  let b = handle (perform ask 10 + perform ask 11) with
    ask x -> x * 2
  in
  let c = use-where 7 in
  let d = use-do 6 in
  let e = c-abs (0 - 20) in
  let f = c-add7 14 in
  a + b + c + d + e + f
";
        let m2_path = tmp_dir.join("m2_e2e.cinch");
        let m2_bin = tmp_dir.join("m2_e2e_bin");
        std::fs::write(&m2_path, m2_src).unwrap();
        let out_m2 = std::process::Command::new(&s3_path)
            .args([
                "build",
                "--import-cpk",
                prelude_cpk.to_str().unwrap(),
                "--link-dylib",
                m2_dylib.to_str().unwrap(),
                m2_path.to_str().unwrap(),
                "-o",
                m2_bin.to_str().unwrap(),
            ])
            .output()
            .expect("S3 compile M2 E2E");
        assert!(
            out_m2.status.success(),
            "S3 failed to compile M2 E2E: stdout={} stderr={}",
            String::from_utf8_lossy(&out_m2.stdout),
            String::from_utf8_lossy(&out_m2.stderr)
        );
        let run_m2 = std::process::Command::new(&m2_bin)
            .status()
            .expect("exec M2 E2E binary");
        // 10 + 42 + 11 + 17 + 20 + 21 = 121
        assert_eq!(run_m2.code(), Some(121), "M2 E2E exit code mismatch");

        let package = tmp_dir.join("nominal");
        std::fs::create_dir_all(package.join("models")).unwrap();
        for &(consumer, duplicate) in NOMINAL_CASES {
            let mut manifest = String::from("modules = [\n");
            for (name, source) in nominal_package(consumer) {
                std::fs::write(package.join(format!("{name}.cinch")), source).unwrap();
                manifest.push_str(&format!("  {{ path = \"{name}.cinch\" }},\n"));
            }
            std::fs::write(package.join("package.toml"), manifest + "]\n").unwrap();
            let output = std::process::Command::new(&s3_path)
                .args(["build", "--check-only"]).arg(&package).output().unwrap();
            let errors = String::from_utf8_lossy(&output.stderr);
            assert_eq!(errors.contains("error[coherence]"), duplicate, "{consumer} {errors}");
            assert_eq!(output.status.success(), !duplicate, "{consumer} {errors}");
        }

        for (name, source) in RECORD_PACKAGE {
            std::fs::write(package.join(format!("{name}.cinch")), source).unwrap();
        }
        let executable = package.join("record-slots");
        let records = package.join("records.cpk");
        let output = std::process::Command::new(&s3_path).args(["build", "--import-cpk"]).arg(&prelude_cpk)
            .arg("--emit-cpk").arg(&records).arg(&package)
            .arg("-o").arg(&executable).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(std::process::Command::new(&executable).status().unwrap().code(), Some(42));

        let bytes = std::fs::read(&records).unwrap();
        let word = |i: usize| u32::from_le_bytes(bytes[i..i+4].try_into().unwrap());
        let hash = |i: usize| u64::from_le_bytes(bytes[i..i+8].try_into().unwrap());
        assert_eq!(word(8), 2);
        let mut owners = Vec::new();
        let mut signatures = 0;
        for i in 0..word(16) as usize {
            let pos = 32 + 24 * i;
            let name = hash(pos + 8);
            if name == parser::fnv1a(b"<+>") {
                owners.push(hash(pos));
            }
            if name == parser::fnv1a(b"left") || name == parser::fnv1a(b"right") {
                assert_ne!(word(pos + 20), u32::MAX);
                signatures += 1;
            }
        }
        assert_eq!(owners, [parser::fnv1a(b"models/decoy"), parser::fnv1a(b"models/origin")]);
        assert_eq!(signatures, 2);

        std::fs::write(package.join("consumer.cinch"),
            "import models/decoy as D\nimport models/origin as O\nread-number x = x.number\nmain = read-number (O/Item { number = 42, pad = 8 })\n").unwrap();
        let ambiguous = package.join("ambiguous");
        let output = std::process::Command::new(&s3_path).args(["build", "--import-cpk"]).arg(&prelude_cpk)
            .arg(&package).arg("-o").arg(&ambiguous).output().unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("ambiguous record field"));
        assert!(!ambiguous.exists());

        // A lexical binder and two modules all provide the same spelling.
        // Each qualified call must use the named module, regardless of order.
        std::fs::write(package.join("models/decoy.cinch"), "pick x = x + 1\n").unwrap();
        std::fs::write(package.join("models/origin.cinch"), "pick x = x + 2\n").unwrap();
        std::fs::write(package.join("consumer.cinch"),
            "import models/decoy as D\nimport models/origin as O\nu8-to-u64 x = x + 1\nmain = let pick = 8 in D/pick 10 + O/pick 20 + u8-to-u64 pick\n").unwrap();
        let executable = package.join("qualified");
        let output = std::process::Command::new(&s3_path).args(["build", "--import-cpk"]).arg(&prelude_cpk).arg(&package)
            .arg("-o").arg(&executable).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        assert_eq!(std::process::Command::new(&executable).status().unwrap().code(), Some(42));

        std::fs::write(package.join("consumer.cinch"),
            "import models/decoy as D\nmain = D/missing 42\n").unwrap();
        let missing = package.join("missing");
        let output = std::process::Command::new(&s3_path).args(["build", "--import-cpk"]).arg(&prelude_cpk)
            .arg(&package).arg("-o").arg(&missing).output().unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("unresolved function target"));
        assert!(!missing.exists());

        // Negative mutation tests: EVERY broken invariant MUST be rejected by S3!
        let neg_cases: &[(&str, &str)] = &[
            (
                "neg_coherence",
                "signature S a where\n  f : a -> Int\ninstance S Int where\n  f x = x\ninstance S Int where\n  f x = x + 1\nmain : Int\nmain = 0\n",
            ),
            (
                "neg_named_coherence",
                "signature S a where\n  f : a -> Int\ninstance A: S Int where\n  f x = x\ninstance B: S Int where\n  f x = x + 1\nmain : Int\nmain = 0\n",
            ),
            (
                "neg_fundep",
                "signature C a b | a -> b where\n  g : a -> b\ninstance C Int Bool where\n  g x = True\ninstance C Int Char where\n  g x = 'a'\nmain : Int\nmain = 0\n",
            ),
            (
                "neg_effect",
                "effect Fail where\n  boom : Int -> Int\npure-fn : Int -> Int\npure-fn x = boom x\nmain : Int\nmain = pure-fn 1\n",
            ),
            (
                "neg_match",
                "data Three = A | B | C\nf : Three -> Int\nf x = case x of\n  A -> 1\n  B -> 2\nmain : Int\nmain = f A\n",
            ),
            (
                "neg_fip_alloc",
                "data Box = { bx: Int }\n#[fip]\nbad-fip : Int -> Box\nbad-fip x = Box { bx = x }\nmain : Int\nmain = 0\n",
            ),
            (
                "neg_bv_decide",
                "proof false-bv : (x: U4) -> x + 1 == x by bv_decide\nmain : Int\nmain = 0\n",
            ),
            (
                "neg_machine",
                "m-init : Int\nm-init = 0\nm-bad-step : Int -> Int\nm-bad-step s = if s < 10 then s + 1 else s\nm-inv : Int -> Bool\nm-inv s = s <= 5\nmachine Broken where\n  init = m-init\n  action = m-bad-step\n  invariant = m-inv\nmain : Int\nmain = 0\n",
            ),
        ];
        for (name, src) in neg_cases {
            let np = tmp_dir.join(format!("{name}.cinch"));
            let nb = tmp_dir.join(format!("{name}_bin"));
            std::fs::write(&np, src).unwrap();
            let o = std::process::Command::new(&s3_path)
                .args([
                    "build",
                    "--import-cpk",
                    prelude_cpk.to_str().unwrap(),
                    np.to_str().unwrap(),
                    "-o",
                    nb.to_str().unwrap(),
                ])
                .output()
                .expect("S3 negative mutation run");
            assert!(
                !o.status.success(),
                "S3 MUST reject negative mutation `{name}`, but it succeeded!"
            );
        }

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn stage4_irslab1_llvm_daemon_o2_compile_and_exec() {
        let src = "\
double : Int -> Int
double x = x + x

fib : Int -> Int
fib n = if n < 2 then n else fib (n - 1) + fib (n - 2)

main : Int
main = fib 10 + double 12
";
        let s = slab::ingest_memory_modules(&[("main", src)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        assert_eq!(a.error_count, 0);
        let (_h, c) = check::check_and_lower_all(&s, &t, &a);
        let ir = ir_slab::lower_and_analyze_ir_with_src(&c, s.bytes.as_slice());
        let main_h = parser::fnv1a(b"main");
        let entry_idx = ir
            .fns
            .iter()
            .position(|f| f.name_hash == main_h)
            .expect("main fn in IrSlab") as u32;

        let sock = std::env::temp_dir().join(format!(
            "cinch-stage4-llvm-daemon-test-{}.sock",
            std::process::id()
        ));
        let sock_srv = sock.clone();
        let srv = std::thread::spawn(move || {
            let _ = cinch_llvm_daemon::daemon::run_daemon(&sock_srv);
        });
        for _ in 0..80 {
            if sock.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        // First call: daemon cache miss -> IRSLAB1 -> LLVM -O2 executable
        let (exe1, used1) =
            daemon_bridge::compile_ir_slab_release(&ir, entry_idx, 2, Some(&sock))
                .expect("IRSLAB1 -O2 compile via daemon");
        assert!(used1, "expected live cinch-llvm-daemon hit");
        // Second call: daemon in-RAM content-addressed cache hit!
        let (exe2, used2) =
            daemon_bridge::compile_ir_slab_release(&ir, entry_idx, 2, Some(&sock))
                .expect("IRSLAB1 -O2 cached compile via daemon");
        assert!(used2);
        assert_eq!(exe1, exe2);

        let ping = cinch_llvm_daemon::daemon::ping_daemon(&sock).expect("ping llvm daemon");
        assert!(ping.contains("cached=1"), "unexpected ping: {ping}");
        cinch_llvm_daemon::daemon::shutdown_daemon(&sock).expect("shutdown llvm daemon");
        let _ = srv.join();

        let bin = std::env::temp_dir().join(format!("cinch-stage4-irslab1-o2-{}", std::process::id()));
        std::fs::write(&bin, &exe1).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755));
        }
        let st = std::process::Command::new(&bin).status().expect("exec IRSLAB1 -O2 binary");
        let _ = std::fs::remove_file(&bin);
        // fib 10 (55) + double 12 (24) = 79
        assert_eq!(st.code(), Some(79));
    }

    #[test]
    fn stage4_resident_frontend_serve_daemon_ping_check_shutdown() {
        let tmp_dir = std::env::temp_dir().join(format!(
            "cinch-stage4-serve-test-{}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&tmp_dir);
        let src_file = tmp_dir.join("hello.cinch");
        std::fs::write(&src_file, "add : Int -> Int -> Int\nadd a b = a + b\nmain : Int\nmain = add 20 22\n").unwrap();
        let sock = tmp_dir.join("serve.sock");
        let sock_srv = sock.clone();
        let srv = std::thread::spawn(move || {
            let _ = daemon_bridge::run_stage4_frontend_daemon(None, &sock_srv);
        });
        for _ in 0..80 {
            if sock.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }

        let p1 = daemon_bridge::ping_frontend_daemon(&sock).expect("ping frontend daemon");
        assert!(p1.contains("cached=0"), "unexpected ping: {p1}");

        let c1 = daemon_bridge::check_file_via_frontend_daemon(&sock, &src_file).expect("first check");
        assert!(c1.starts_with("ok ") && !c1.contains("cache_hit"), "unexpected c1: {c1}");

        let c2 = daemon_bridge::check_file_via_frontend_daemon(&sock, &src_file).expect("cached check");
        assert!(c2.contains("cache_hit"), "expected RAM cache_hit, got: {c2}");

        daemon_bridge::shutdown_frontend_daemon(&sock).expect("shutdown frontend daemon");
        let _ = srv.join();
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn stage4_map_jit_fast_tests_and_meta_eval_under_5ms() {
        let mut src = String::from(
            "fib : Int -> Int\nfib n = if n < 2 then n else fib (n - 1) + fib (n - 2)\n\n",
        );
        for k in 0..16 {
            src.push_str(&format!(
                "#[test]\ntest_case_{k} : Bool\ntest_case_{k} = fib 10 == 55 && ({k} + 1) > {k}\n\n"
            ));
        }
        src.push_str("#[test]\ntest_zero_ok : Int\ntest_zero_ok = fib 8 - 21\n\n");
        src.push_str("#[test]\ntest_expected_fail : Bool\ntest_expected_fail = fib 10 == 99\n");

        let rep = fast_test::run_fast_tests_memory(&src, None).expect("MAP_JIT fast tests");
        assert_eq!(rep.passed, 17, "expected 17 passing MAP_JIT tests: {:?}", rep);
        assert_eq!(rep.failed, 1, "expected 1 failing MAP_JIT test");
        assert!(
            rep.results
                .iter()
                .any(|r| r.name == "test_expected_fail" && !r.passed),
            "expected test_expected_fail to fail"
        );
        eprintln!(
            "MAP_JIT fast tests: {}/{} passed (compile={:.2}ms, exec={:.3}ms)",
            rep.passed,
            rep.results.len(),
            rep.compile_ms,
            rep.exec_ms
        );

        // Compile-time `meta` native MAP_JIT evaluation (0, 1, and 2 arguments!)
        let meta_src = "\
fib : Int -> Int
fib n = if n < 2 then n else fib (n - 1) + fib (n - 2)
combine : Int -> Int -> Int
combine a b = fib a * 10 + b
";
        assert_eq!(fast_test::eval_meta_fn_jit(meta_src, "fib", &[12]).unwrap(), 144);
        assert_eq!(fast_test::eval_meta_fn_jit(meta_src, "combine", &[10, 7]).unwrap(), 557);
    }

    #[test]
    fn stage4_gpu_metal_and_vulkan_machine_bfs_parity_and_counterexample() {
        // Real 4-field flow-control protocol kernel (credit window + inflight + acked + epoch):
        // 16 x 11 x 11 x 3 -> ~2,500+ reachable states across 4 actions + 2 invariants!
        let proto_src = "\
module ProtoGpuBfs

record ConnState where
  phase: Int
  inflight: Int
  credits: Int
  epoch: Int

init-state : ConnState
init-state = ConnState { phase = 0, inflight = 0, credits = 12, epoch = 0 }

act-open : ConnState -> ConnState
act-open s =
  if s.phase == 0 then
    ConnState { phase = 1, inflight = s.inflight, credits = s.credits, epoch = s.epoch }
  else s

act-send : ConnState -> ConnState
act-send s =
  if s.phase == 1 && s.credits > 0 && s.inflight < 12 then
    ConnState { phase = 1, inflight = s.inflight + 1, credits = s.credits - 1, epoch = s.epoch }
  else s

act-ack : ConnState -> ConnState
act-ack s =
  if s.phase == 1 && s.inflight > 0 then
    ConnState { phase = 1, inflight = s.inflight - 1, credits = s.credits + 1, epoch = s.epoch }
  else s

act-rekey : ConnState -> ConnState
act-rekey s =
  if s.phase == 1 && s.epoch < 8 then
    ConnState { phase = 1, inflight = s.inflight, credits = s.credits, epoch = s.epoch + 1 }
  else s

act-close : ConnState -> ConnState
act-close s =
  if s.phase == 1 && s.inflight == 0 then
    ConnState { phase = 2, inflight = 0, credits = s.credits, epoch = s.epoch }
  else s

inv-conservation : ConnState -> Bool
inv-conservation s = s.inflight + s.credits == 12 && s.inflight >= 0 && s.credits >= 0

inv-epoch-bound : ConnState -> Bool
inv-epoch-bound s = s.epoch >= 0 && s.epoch <= 8

inv-broken : ConnState -> Bool
inv-broken s = s.epoch < 5 || s.inflight < 6
";
        let slab = slab::ingest_memory_modules(&[("proto", proto_src)]).unwrap();
        let tok = cpu_lex::lex_and_split_cpu(&slab);
        let ast = parser::parse_all_decls_parallel(&tok);
        assert_eq!(ast.error_count, 0);
        let (hdr, core) = check::check_and_lower_all(&slab, &tok, &ast);
        let field_map = model_eval::build_record_field_index_map(&tok, &ast);
        let mut def_to_fn = vec![u32::MAX; hdr.defs.len()];
        for (fi, f) in core.fns.iter().enumerate() {
            if (f.def_id as usize) < def_to_fn.len() {
                def_to_fn[f.def_id as usize] = fi as u32;
            }
        }
        let lookup = |name: &str| -> u32 {
            hdr.global_syms
                .get(parser::fnv1a(name.as_bytes()))
                .unwrap_or_else(|| panic!("missing def `{name}`"))
        };
        let init_d = lookup("init-state");
        let acts = vec![
            lookup("act-open"),
            lookup("act-send"),
            lookup("act-ack"),
            lookup("act-rekey"),
            lookup("act-close"),
        ];
        let invs_ok = vec![lookup("inv-conservation"), lookup("inv-epoch-bound")];
        let invs_bad = vec![lookup("inv-conservation"), lookup("inv-broken")];

        // 1. Safe protocol: CPU BFS vs Rayon Bytecode vs Apple Silicon Metal / Linux Vulkan GPU BFS!
        let t_cpu = std::time::Instant::now();
        let cpu_res = model_eval::check_machine_bfs_records(
            &core,
            &def_to_fn,
            &field_map,
            parser::fnv1a(b"ProtoGpuBfs"),
            init_d,
            &acts,
            &invs_ok,
            None,
            50_000,
        );
        let cpu_ms = t_cpu.elapsed().as_secs_f64() * 1000.0;
        assert!(cpu_res.explored_states >= 100, "expected nontrivial state graph, got {}", cpu_res.explored_states);
        assert_eq!(cpu_res.invariant_violations, 0);
        assert!(!cpu_res.capped);

        let prog_ok = gpu_bfs::try_compile_machine_gpu(
            &core,
            &def_to_fn,
            &field_map,
            parser::fnv1a(b"ProtoGpuBfs"),
            init_d,
            &acts,
            &invs_ok,
        )
        .expect("compile ProtoGpuBfs to flat GPU bytecode");
        let gpu_stats = gpu_bfs::run_machine_bfs_gpu(&prog_ok, 50_000).expect("GPU BFS run");
        assert_eq!(
            gpu_stats.result.explored_states, cpu_res.explored_states,
            "GPU vs CPU explored_states mismatch!"
        );
        assert_eq!(
            gpu_stats.result.transitions, cpu_res.transitions,
            "GPU vs CPU transitions mismatch!"
        );
        assert_eq!(gpu_stats.result.invariant_violations, 0);
        assert!(!gpu_stats.result.capped);
        eprintln!(
            "GPU BFS [{}]: states={} transitions={} depth={} gpu={:.2}ms vs cpu={:.2}ms",
            gpu_stats.backend,
            gpu_stats.result.explored_states,
            gpu_stats.result.transitions,
            gpu_stats.depth,
            gpu_stats.elapsed_ms,
            cpu_ms
        );

        // 2. Broken invariant: BOTH CPU and GPU MUST detect exact same violation count + counterexample!
        let cpu_bad = model_eval::check_machine_bfs_records(
            &core,
            &def_to_fn,
            &field_map,
            parser::fnv1a(b"ProtoGpuBfsBad"),
            init_d,
            &acts,
            &invs_bad,
            None,
            50_000,
        );
        let prog_bad = gpu_bfs::try_compile_machine_gpu(
            &core,
            &def_to_fn,
            &field_map,
            parser::fnv1a(b"ProtoGpuBfsBad"),
            init_d,
            &acts,
            &invs_bad,
        )
        .expect("compile broken ProtoGpuBfs to GPU bytecode");
        let gpu_bad = gpu_bfs::run_machine_bfs_gpu(&prog_bad, 50_000).expect("GPU BFS broken run");
        assert!(cpu_bad.invariant_violations > 0, "CPU must catch broken invariant");
        assert_eq!(
            gpu_bad.result.invariant_violations, cpu_bad.invariant_violations,
            "GPU vs CPU invariant violation count mismatch!"
        );
        let cex = gpu_bad.cex_fields.expect("GPU must record counterexample state");
        assert!(cex[3] >= 5 && cex[1] >= 6, "unexpected GPU counterexample fields: {cex:?}");

        // 3. Large state space (10,000+ reachable states, 40,000+ transitions) showing Metal GPU scale!
        let large_src = "\
module LargeProtoGpu

record GridState where
  x: Int
  y: Int
  z: Int
  epoch: Int

init-g : GridState
init-g = GridState { x = 0, y = 0, z = 0, epoch = 0 }

step-x : GridState -> GridState
step-x s = if s.x < 19 then GridState { x = s.x + 1, y = s.y, z = s.z, epoch = s.epoch } else s

step-y : GridState -> GridState
step-y s = if s.y < 19 then GridState { x = s.x, y = s.y + 1, z = s.z, epoch = s.epoch } else s

step-z : GridState -> GridState
step-z s = if s.z < 9 then GridState { x = s.x, y = s.y, z = s.z + 1, epoch = s.epoch } else s

step-e : GridState -> GridState
step-e s = if s.epoch < 2 then GridState { x = s.x, y = s.y, z = s.z, epoch = s.epoch + 1 } else s

inv-grid : GridState -> Bool
inv-grid s = s.x >= 0 && s.x <= 19 && s.y >= 0 && s.y <= 19 && s.z >= 0 && s.z <= 9 && s.epoch <= 2
";
        let ls = slab::ingest_memory_modules(&[("large", large_src)]).unwrap();
        let lt = cpu_lex::lex_and_split_cpu(&ls);
        let la = parser::parse_all_decls_parallel(&lt);
        let (lh, lc) = check::check_and_lower_all(&ls, &lt, &la);
        let lfm = model_eval::build_record_field_index_map(&lt, &la);
        let mut ldef = vec![u32::MAX; lh.defs.len()];
        for (fi, f) in lc.fns.iter().enumerate() {
            if (f.def_id as usize) < ldef.len() {
                ldef[f.def_id as usize] = fi as u32;
            }
        }
        let ll = |n: &str| lh.global_syms.get(parser::fnv1a(n.as_bytes())).unwrap();
        let lacts = vec![ll("step-x"), ll("step-y"), ll("step-z"), ll("step-e")];
        let linvs = vec![ll("inv-grid")];
        let t_lcpu = std::time::Instant::now();
        let lcpu = model_eval::check_machine_bfs_records(
            &lc, &ldef, &lfm, parser::fnv1a(b"LargeProtoGpu"), ll("init-g"), &lacts, &linvs, None, 20_000,
        );
        let lcpu_ms = t_lcpu.elapsed().as_secs_f64() * 1000.0;
        let lprog = gpu_bfs::try_compile_machine_gpu(
            &lc, &ldef, &lfm, parser::fnv1a(b"LargeProtoGpu"), ll("init-g"), &lacts, &linvs,
        )
        .expect("compile LargeProtoGpu to GPU bytecode");
        let lgpu = gpu_bfs::run_machine_bfs_gpu(&lprog, 20_000).expect("GPU large BFS");
        assert_eq!(lcpu.explored_states, 12_000);
        assert_eq!(lgpu.result.explored_states, lcpu.explored_states);
        assert_eq!(lgpu.result.transitions, lcpu.transitions);
        assert_eq!(lgpu.result.invariant_violations, 0);
        eprintln!(
            "GPU BFS LARGE [{}]: states={} transitions={} depth={} gpu={:.2}ms vs cpu={:.2}ms ({:.2}x speedup!)",
            lgpu.backend,
            lgpu.result.explored_states,
            lgpu.result.transitions,
            lgpu.depth,
            lgpu.elapsed_ms,
            lcpu_ms,
            lcpu_ms / lgpu.elapsed_ms.max(0.001)
        );
    }

    fn stage4_fixture(name: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../seed/tests/cinch/cinch_stage4").join(format!("{name}.cinch"));
        std::fs::read_to_string(path).unwrap()
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    fn build_fixture(name: &str) -> std::path::PathBuf {
        let src = stage4_fixture(name);
        build_modules(name, &[("Main", &src)])
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    fn fixture_ir(modules: &[(&str, &str)]) -> (check::HeaderIndex, ir_slab::IrSlab) {
        let s = slab::ingest_memory_modules(modules).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        assert_eq!(a.error_count, 0);
        let (h, c) = classes::check_for_codegen(&s, &t, &a);
        let ir = ir_slab::lower_and_analyze_ir_with_src(&c, s.bytes.as_slice());
        (h, ir)
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    fn build_modules(name: &str, modules: &[(&str, &str)]) -> std::path::PathBuf {
        let (h, ir) = fixture_ir(modules);
        let code = aarch64::compile_aarch64_parallel(&ir, h.defs.len());
        let main = code.fns.iter().find(|f| f.name_hash == parser::fnv1a(b"main")).unwrap();
        let (img, st) = macho_link::build_standalone_macho_arm64(
            &code, &ir.rodata, main.word_offset, "cinch.runtime.test",
        );
        let exe = std::env::temp_dir().join(format!("cinch-{name}-{}", std::process::id()));
        macho_link::write_macho_image(&img, st, &exe).unwrap();
        exe
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn mapped_input_preserves_bytes_and_checks_native_argument_ranges() {
        let exe = build_fixture("package_mapping");
        run_with_file(exe, &[65, 0, 128, 255]);
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    fn build_stdlib_fixture(case: &str) -> std::path::PathBuf {
        build_stdlib_client(case, stage4_fixture(case))
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    fn build_stdlib_client(case: &str, source: String) -> std::path::PathBuf {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packages/stdlib");
        let mut sources: Vec<_> = slab::discover_stdlib_modules(&root).unwrap().into_iter()
            .map(|(name, path)| (name, std::fs::read_to_string(path).unwrap())).collect();
        sources.push(("Main".to_owned(), source));
        let modules: Vec<_> = sources.iter().map(|(name, text)| (name.as_str(), text.as_str())).collect();
        build_modules(case, &modules)
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn json_tape_clients_run_with_the_shared_stdlib() {
        let corpus = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../seed/tests/cinch");
        for (suite, case) in [
            ("lib_json_value", "project_keys"),
            ("lib_json_value", "on_demand_folds"),
            ("lib_json_value", "wide_tape"),
            ("lib_json_codec", "stream_members"),
        ] {
            let source = std::fs::read_to_string(corpus.join(suite).join(format!("{case}.cinch"))).unwrap();
            let exe = build_stdlib_client(case, source);
            let status = std::process::Command::new(&exe).status().unwrap();
            std::fs::remove_file(exe).unwrap();
            assert_eq!(status.code(), Some(0), "{case}");
        }
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn region_returns_the_evaluated_result_and_final_state() {
        let exe = build_stdlib_fixture("region_result");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn checked_division_matches_erased_decisions() {
        let exe = build_stdlib_fixture("checked_division");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn unsigned_comparisons_and_magnitude_limbs_preserve_high_bits() {
        let exe = build_stdlib_fixture("unsigned_words");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn substring_scans_use_wide_values_across_calls() {
        let exe = build_stdlib_fixture("substring");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn package_text_checks_utf8_bounds_and_mutable_ownership() {
        let exe = build_stdlib_fixture("package_text");
        // ASCII, é, overlong NUL, surrogate, above U+10FFFF.
        run_with_file(exe, &[65, 0xc3, 0xa9, 0xc0, 0x80, 0xed, 0xa0, 0x80, 0xf4, 0x90, 0x80, 0x80]);
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    fn run_with_file(exe: std::path::PathBuf, bytes: &[u8]) {
        let file = exe.with_extension("bytes");
        std::fs::write(&file, bytes).unwrap();
        let status = std::process::Command::new(&exe)
            .stdin(std::fs::File::open(&file).unwrap())
            .status().unwrap();
        std::fs::remove_file(file).unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn packed_masks_preserve_byte_order_signedness_and_both_words() {
        let exe = build_fixture("vector_masks");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn inline_loads_preserve_width_and_byte_offsets() {
        let exe = build_fixture("inline_loads");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn nested_arenas_grow_restore_parents_and_enforce_exit_order() {
        use std::os::unix::process::ExitStatusExt;
        let exe = build_fixture("arenas");
        let mut cmd = std::process::Command::new(&exe);
        assert_eq!(cmd.env_remove("CINCH_ARENA").status().unwrap().code(), Some(42));
        assert_eq!(cmd.env("CINCH_ARENA", "1").arg("nested").status().unwrap().code(), Some(42));
        assert_eq!(cmd.env("CINCH_ARENA", "0").arg("off").status().unwrap().code(), Some(42));
        assert_eq!(cmd.env("CINCH_ARENA", "1").arg("bad").status().unwrap().signal(), Some(5));
        std::fs::remove_file(exe).unwrap();
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn platform_paths_preserve_symlink_targets_and_report_errors() {
        let exe = build_fixture("platform_paths");
        let work = exe.with_extension("work");
        std::fs::create_dir(&work).unwrap();
        std::fs::create_dir(work.join("target")).unwrap();
        std::fs::write(work.join("target/keep"), b"keep").unwrap();
        std::os::unix::fs::symlink("target", work.join("link")).unwrap();
        let out = std::process::Command::new(&exe)
            .current_dir(&work).arg("link").output().unwrap();
        let kept = work.join("target/keep").is_file();
        let removed = !work.join("tree").exists() && !work.join("link").is_symlink();
        std::fs::remove_dir_all(work).unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(out.status.code(), Some(42), "{out:?}");
        assert!(kept && removed);
        assert_eq!(out.stdout.len(), 64);
        assert_ne!(out.stdout[..32], out.stdout[32..]);
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn stdin_preserves_partial_reads_and_reports_eof() {
        run_with_file(build_fixture("io_read"), &[255, 0, 65]);
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn bytes_digest_returns_exact_binary_hashes() {
        let exe = build_fixture("sha256_bytes");
        let input = "digest".repeat(37);
        let output = std::process::Command::new(&exe).arg(&input).output().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(output.status.code(), Some(42));
        let mut expected = macho_link::sha256_hardware(b"").to_vec();
        expected.extend_from_slice(&macho_link::sha256_hardware(input.as_bytes()));
        assert_eq!(output.stdout, expected);
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn io_write_emits_all_bytes_in_order_and_continues() {
        let exe = build_fixture("io_write");
        let output = std::process::Command::new(&exe).output().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(output.status.code(), Some(42));
        assert_eq!(output.stdout, "ready\ncaféé💡!\n".as_bytes());
        assert!(output.stderr.is_empty());
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn suspended_bool_selectors_only_force_the_selected_arm() {
        let exe = build_fixture("short_circuit");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn aligned_let_bindings_can_start_on_the_keyword_line() {
        let exe = build_fixture("let_layout");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn refinement_projection_erases_to_the_carrier() {
        let source = include_str!("../../../seed/tests/cinch/bootstrap_source_projection/source_projection_preserves_carriers_and_kernel_authority_11.cinch");
        let (_, ir) = fixture_ir(&[("Main", source)]);
        let project = ir.fns.iter().find(|f| f.name_hash == parser::fnv1a(b"project")).unwrap();
        let ops = &ir.op[project.inst_start as usize..][..project.inst_len as usize];
        assert!(!ops.contains(&ir_slab::IR_CALL_DIRECT));
        assert!(!ops.contains(&ir_slab::IR_CALL_DIRECT_N));
        assert!(ops.contains(&ir_slab::IR_RET));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn mutual_tail_calls_reuse_the_callers_stack() {
        let exe = build_fixture("mutual_tail");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn partial_function_parameters_capture_the_callee() {
        let exe = build_fixture("partial_parameter");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn single_worker_par_map_preserves_list_order() {
        let src = stage4_fixture("par_map");
        let exe = build_modules("par_map", &[
            ("data/core", include_str!("../../../packages/stdlib/data/core.cinch")),
            ("data/list", include_str!("../../../packages/stdlib/data/list.cinch")),
            ("Main", &src),
        ]);
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn sequencing_providers_unwrap_success_and_short_circuit_failure() {
        let src = stage4_fixture("sequencing");
        let exe = build_modules("sequencing", &[
            ("data/core", include_str!("../../../packages/stdlib/data/core.cinch")),
            ("effect/sequencing", include_str!("../../../packages/stdlib/effect/sequencing.cinch")),
            ("Main", &src),
        ]);
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[test]
    fn indented_module_uses_first_token_column_across_slices() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../seed/tests/cinch/cinch_stage4/indented.cinch");
        let s = slab::ingest_source_slab_with_slice_size(&[("Main".into(), path)], 32).unwrap();
        assert!(s.slices.len() > 1);
        let cpu = cpu_lex::lex_and_split_cpu(&s);
        assert_eq!(cpu.decls.len(), 5);
        #[cfg(target_os = "macos")]
        {
            let engine = metal_gpu::MetalFrontendEngine::new().unwrap();
            let gpu = engine.lex_and_split_batch(&s).unwrap();
            assert_eq!(&cpu.decls[..], &gpu.decls[..]);
        }
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn nested_closures_forward_grandparent_captures() {
        let exe = build_fixture("nested_capture");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn sigils_distinguish_functions_with_the_same_prefix() {
        let exe = build_fixture("sigils");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn point_free_definitions_forward_missing_arguments() {
        let exe = build_fixture("partial");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn partial_values_capture_supplied_constructor_and_function_arguments() {
        let exe = build_fixture("partial_value");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn applied_instances_prefer_exact_heads_and_project_higher_kinded_arguments() {
        let methods = stage4_fixture("methods");
        let client = stage4_fixture("applied_instance");
        let exe = build_modules("applied-instance", &[("methods", &methods), ("Main", &client)]);
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn constrained_calls_keep_distinct_receiver_instances_across_field_projections() {
        let exe = build_fixture("constrained");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn typed_function_arguments_accept_named_functions_and_constructors() {
        let exe = build_fixture("function_argument");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn exact_list_patterns_and_nested_inline_alternatives_preserve_fallthrough() {
        let exe = build_fixture("list_pattern");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn record_updates_preserve_untouched_slots_through_constructor_patterns() {
        let exe = build_fixture("record_spread");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn captured_callbacks_specialize_by_result_across_forwarders() {
        let exe = build_fixture("captured_receiver");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn nested_methods_preserve_the_concrete_result_parameter() {
        let exe = build_fixture("method_result");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn where_functions_capture_outer_arguments_and_local_values() {
        let exe = build_fixture("where_closure");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn other_arguments_can_identify_a_generic_receiver() {
        let exe = build_fixture("receiver_evidence");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn inline_and_foreign_results_supply_class_receivers() {
        let exe = build_fixture("import_receiver");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn constructor_patterns_preserve_variant_specific_receiver_types() {
        let exe = build_fixture("variant_receiver");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn tuple_result_fields_keep_separate_receiver_instances() {
        let exe = build_fixture("tuple_receiver");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn contextual_words_remain_ordinary_pattern_variables() {
        let exe = build_fixture("contextual");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn lifted_callback_parameters_do_not_alias_enclosing_slots() {
        let exe = build_fixture("callback_input");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn named_record_patterns_use_declared_slots_for_tests_and_bindings() {
        let exe = build_fixture("record_pattern");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn generic_results_resolve_ambiguous_record_fields_by_owner() {
        let exe = build_fixture("generic_record");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn callback_results_specialize_chained_and_return_only_methods() {
        let exe = build_fixture("constructor_callback");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn captured_generic_equality_uses_the_selected_instance() {
        let exe = build_fixture("captured_equality");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn constructor_payload_preserves_record_fields_across_branches() {
        let exe = build_fixture("branch_payload");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn branch_result_projections_are_inferred_independently() {
        let exe = build_fixture("branch_fields");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn case_guards_run_after_nested_tests_and_fall_through_on_false() {
        let exe = build_fixture("guards");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn array_imports_preserve_order_and_use_the_resolved_option_layout() {
        let exe = build_fixture("array");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn darwin_word_imports_preserve_file_offsets_and_negative_errors() {
        let exe = build_fixture("native_file");
        let input = exe.with_extension("data");
        std::fs::write(&input, [3, 42]).unwrap();
        let run = || std::process::Command::new(&exe).arg(&input).status().unwrap().code();
        let present = run();
        std::fs::remove_file(input.as_path()).unwrap();
        let absent = run();
        std::fs::remove_file(exe).unwrap();
        assert_eq!((present, absent), (Some(42), Some(13)));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn character_literals_and_patterns_preserve_escaped_quotes_and_unicode() {
        let exe = build_fixture("char_literals");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn equations_dispatch_in_order_across_all_arguments() {
        let exe = build_fixture("equations");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn returned_lambdas_keep_parameter_types_and_receive_extra_arguments() {
        let exe = build_fixture("returned_lambda");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn effect_result_projection() {
        let exe = build_fixture("effect_result_projection");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn application_keeps_the_declared_result_record_for_projection() {
        let exe = build_fixture("record_result");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn layout_keeps_nested_arms_and_do_bindings_in_scope() {
        let exe = build_fixture("layout");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn stack_arguments_survive_nested_calls_and_tail_recursion() {
        let exe = build_fixture("stack_args");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn string_patterns_compare_contents_in_both_literal_representations() {
        let main = stage4_fixture("string_patterns");
        let home = stage4_fixture("string");
        for exe in [
            build_modules("raw_patterns", &[("Main", &main)]),
            build_modules("wrapped_patterns", &[("Main", &main), ("prelude", &home)]),
        ] {
            let status = std::process::Command::new(&exe).status().unwrap();
            std::fs::remove_file(exe).unwrap();
            assert_eq!(status.code(), Some(42));
        }
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn literals_use_the_resolved_private_string_constructor() {
        let home = stage4_fixture("string");
        let main = stage4_fixture("literal");
        let exe = build_modules("literal", &[("Main", &main), ("prelude", &home)]);
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn list_cons_and_tight_type_annotations_are_distinct() {
        let exe = build_fixture("cons");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn inline_integer_fragments_observe_operand_width_and_signedness() {
        let exe = build_fixture("integers");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn signed_word_imports_check_overflow_and_division() {
        use std::os::unix::process::ExitStatusExt;
        let exe = build_fixture("signed_words");
        let mut cmd = std::process::Command::new(&exe);
        assert_eq!(cmd.status().unwrap().code(), Some(42));
        for n in 1..=6 {
            assert_eq!(cmd.arg("x").status().unwrap().signal(), Some(5), "case {n}");
        }
        std::fs::remove_file(exe).unwrap();
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn word_comparison_and_natural_division_check_the_divisor() {
        use std::os::unix::process::ExitStatusExt;
        let exe = build_fixture("naturals");
        let valid = std::process::Command::new(&exe).args(["a", "b"]).status().unwrap();
        let zero = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(valid.code(), Some(42));
        assert_eq!(zero.signal(), Some(5));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn wide_comparisons_use_both_words_and_only_sign_the_high_word() {
        let exe = build_fixture("wide_compare");
        let status = std::process::Command::new(&exe).status().unwrap();
        std::fs::remove_file(exe).unwrap();
        assert_eq!(status.code(), Some(42));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn wide_reads_capture_both_words_and_check_the_full_range() {
        use std::os::unix::process::ExitStatusExt;
        let (_, ir) = fixture_ir(&[("Main", &stage4_fixture("wide"))]);
        let main = ir.fns.iter().find(|f| f.name_hash == parser::fnv1a(b"main")).unwrap();
        let ops = &ir.op[main.inst_start as usize..][..main.inst_len as usize];
        assert!(!ops.contains(&ir_slab::IR_ALLOC_OBJ));
        let exe = build_fixture("wide");
        let run = |arg| std::process::Command::new(&exe).arg(arg).status().unwrap();
        let valid = run("a");
        let overrun = run("ab");
        let negative = run("abc");
        std::fs::remove_file(exe).unwrap();
        assert_eq!(valid.code(), Some(42));
        assert_eq!(overrun.signal(), Some(5));
        assert_eq!(negative.signal(), Some(5));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn word_slots_check_both_accesses_and_byte_size_overflow() {
        use std::os::unix::process::ExitStatusExt;
        let exe = build_fixture("slots");
        let run = |arg| std::process::Command::new(&exe).arg(arg).status().unwrap();
        let valid = run("a");
        let write_overrun = run("ab");
        let read_overrun = run("abc");
        let overflow = run("abcd");
        let take_overrun = run("abcde");
        assert_eq!(take_overrun.signal(), Some(5));
        std::fs::remove_file(exe).unwrap();
        assert_eq!(overflow.signal(), Some(5));
        assert_eq!(valid.code(), Some(42));
        assert_eq!(write_overrun.signal(), Some(5));
        assert_eq!(read_overrun.signal(), Some(5));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn slot_copy_checks_word_ranges_and_preserves_overlap() {
        use std::os::unix::process::ExitStatusExt;
        let exe = build_fixture("slot_copy");
        let run = |arg| std::process::Command::new(&exe).arg(arg).status().unwrap();
        assert_eq!(run("a").code(), Some(42));
        for arg in ["ab", "abc", "abcd", "abcde", "abcdef"] {
            assert_eq!(run(arg).signal(), Some(5), "{arg}");
        }
        std::fs::remove_file(exe).unwrap();
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn detached_slot_slices_preserve_aliases_and_validate_capacity() {
        use std::os::unix::process::ExitStatusExt;
        let exe = build_fixture("slot_slice");
        let run = |arg| std::process::Command::new(&exe).arg(arg).status().unwrap();
        let valid = run("a");
        let invalid_slice = run("ab");
        let overflow = run("abc");
        std::fs::remove_file(exe).unwrap();
        assert_eq!(valid.code(), Some(42));
        assert_eq!(invalid_slice.signal(), Some(5));
        assert_eq!(overflow.signal(), Some(5));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn copy_range_preserves_overlap_and_checks_both_ranges() {
        use std::os::unix::process::ExitStatusExt;
        let exe = build_fixture("copy");
        let run = |arg| std::process::Command::new(&exe).arg(arg).status().unwrap();
        let valid = run("a");
        let dst_overrun = run("ab");
        let src_overrun = run("abc");
        std::fs::remove_file(exe).unwrap();
        assert_eq!(valid.code(), Some(42));
        assert_eq!(dst_overrun.signal(), Some(5));
        assert_eq!(src_overrun.signal(), Some(5));
    }

    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    #[test]
    fn runtime_imports_use_link_symbols_and_check_the_entire_access() {
        use std::os::unix::process::ExitStatusExt;
        let exe = build_fixture("runtime");
        let run = |arg| std::process::Command::new(&exe).arg(arg).status().unwrap();
        let valid = run("a");
        let overrun = run("ab");
        std::fs::remove_file(exe).unwrap();
        assert_eq!(valid.code(), Some(232));
        assert_eq!(overrun.signal(), Some(5)); // BRK raises SIGTRAP on Darwin
    }

    #[test]
    fn target_conditions_select_declarations_and_reexports_before_resolution() {
        use target::TargetKind::*;
        let main = stage4_fixture("target_main");
        let facade = stage4_fixture("target_facade");
        let apple = stage4_fixture("target_apple");
        let penguin = stage4_fixture("target_penguin");
        let slab = slab::ingest_memory_modules(&[
            ("Main", &main), ("system", &facade), ("apple", &apple), ("penguin", &penguin),
        ]).unwrap();
        let tok = cpu_lex::lex_and_split_cpu(&slab);
        let platform = parser::fnv1a(b"platform");
        for (target, provider, selected) in [(MacosArm64, 2, 1), (LinuxX86_64, 3, 1), (LinuxArm64, 3, 2)] {
            let ast = parser::parse_all_decls_for_target(&tok, target);
            assert_eq!(ast.error_count, 0);
            let hdr = check::build_header_index(&slab, &tok, &ast);
            assert_eq!(hdr.resolve_global(0, platform), Some(hdr.mod_tables[provider].get(platform).unwrap()));
            let mut defs = hdr.defs.iter().filter(|d| d.name_hash == parser::fnv1a(b"selected"));
            let body = defs.next().unwrap().body_node as usize;
            assert!(defs.next().is_none());
            assert_eq!(tok.hash[ast.tok[body] as usize], parser::fnv1a(selected.to_string().as_bytes()));
        }
    }

    #[test]
    fn prelude_and_qualified_reexports_retain_definition_identity() {
        let home = stage4_fixture("home");
        let facade = stage4_fixture("facade");
        let prelude = stage4_fixture("prelude");
        let consumer = stage4_fixture("consumer");
        let local = stage4_fixture("local");
        let s = slab::ingest_memory_modules(&[
            ("Main", &consumer), ("prelude", &prelude), ("facade", &facade),
            ("data/home", &home), ("shadow", &local),
        ]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        assert_eq!(a.error_count, 0);
        let h = check::build_header_index(&s, &t, &a);
        let chosen = parser::fnv1a(b"chosen");
        let pick = parser::fnv1a(b"pick");
        let expected = h.mod_tables[3].get(pick).unwrap();
        assert_eq!(h.resolve_global(0, chosen), Some(expected));
        assert_eq!(h.scopes[0].qualified(parser::fnv1a(b"F"), chosen),
                   Some(check::GlobalId { module: 3, member: pick }));
        // A re-export of an imported family preserves its defining identity
        // and cannot reintroduce a constructor omitted by the import.
        let first = parser::fnv1a(b"First");
        assert_eq!(h.resolve_global(0, first), Some(h.mod_tables[3].get(first).unwrap()));
        assert_eq!(h.resolve_global(0, parser::fnv1a(b"Second")), None);
        assert_eq!(h.resolve_global(0, pick), None);
        assert_eq!(h.resolve_global(4, parser::fnv1a(b"secret")), None);
        assert!(h.resolve_global(4, parser::fnv1a(b"First")).is_some());
        assert_eq!(h.resolve_global(4, chosen), Some(h.mod_tables[4].get(chosen).unwrap()));
    }

    fn dict_fixture(name: &str) -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../seed/tests/cinch/tabled_dict").join(format!("{name}.cinch"));
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn stage4_tabled_graphs_terminate_and_follow_reverse_edges() {
        let src = dict_fixture("stage4_graphs");
        let s = slab::ingest_memory_modules(&[("Main", &src)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        let (h, _) = check::check_and_lower_all(&s, &t, &a);
        let cs = classes::build_and_check_classes(&t, &a, &h);
        let hash = parser::fnv1a;
        assert_eq!(cs.reduce_type_family(hash(b"Start"), &[]), Some(hash(b"U32")));
        assert_eq!(cs.reduce_type_family(hash(b"LeftCycle"), &[]), None);
        assert_eq!(cs.reduce_type_family(hash(b"Wrap"), &[hash(b"Int")]), Some(hash(b"U64")));
        assert_eq!(cs.reduce_type_family(hash(b"Int"), &[hash(b"Wrap")]), Some(hash(b"U8")));
        let args = [b"A", b"B", b"C", b"D"].map(|v| hash(v));
        assert_eq!(cs.reduce_type_family(hash(b"Wide"), &args), None);
        for name in [b"Int", b"U32", b"Int"] {
            assert_eq!(cs.reduce_type_family(hash(b"Double"), &[hash(name)]), Some(hash(name)));
        }
        assert_eq!(cs.reduce_type_family(hash(b"Same"), &args[..2]), None);
        assert_eq!(cs.reduce_type_family(hash(b"Spin"), &args[..2]), None);
        assert_eq!(cs.reduce_type_family(hash(b"Bridge"), &[hash(b"U16")]), Some(hash(b"U32")));
        assert_eq!(cs.reduce_type_family(hash(b"ToGround"), &[hash(b"Int")]), Some(hash(b"U64")));
        assert_eq!(cs.reduce_type_family(hash(b"Free"), &args[..1]), None);
        let edge = |from, to| cs.lookup_represent_coercion(hash(from), hash(to));
        assert_eq!(edge(b"A", b"E"), Some(1));
        assert!(edge(b"E", b"A").is_some());
        assert_eq!(edge(b"B", b"B"), Some(0));
        assert_eq!(edge(b"A", b"G"), None);
    }

    #[test]
    fn stage4_batch_follows_applied_families_and_leaves_cycles_indirect() {
        let src = dict_fixture("stage4_graphs");
        let s = slab::ingest_memory_modules(&[("Main", &src)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        let (h, mut core) = check::check_and_lower_all(&s, &t, &a);
        let mut cs = classes::build_and_check_classes(&t, &a, &h);
        let id = |name| h.global_syms.get(parser::fnv1a(name)).unwrap();
        let sites: Vec<_> = (0..core.tag.len()).filter(|&n| {
            core.tag[n] == core_slab::CORE_GLOBAL && core.data_a[n] == id(b"unpack")
        }).collect();
        assert_eq!(sites.len(), 2);
        classes::elaborate_classes_parallel(&mut cs, &h, &mut core);
        assert_eq!(core.data_a[sites[0]], id(b"packed-int"));
        assert_eq!(core.data_a[sites[1]], id(b"unpack"));
        assert_eq!((cs.static_devirt_calls, cs.dicts_elaborated), (1, 1));
    }

    #[test]
    fn stage4_batch_directs_calls_to_private_instance_bodies() {
        let src = dict_fixture("instance_bodies");
        let s = slab::ingest_memory_modules(&[("Main", &src)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        let (h, mut core) = check::check_and_lower_all(&s, &t, &a);
        let mut cs = classes::build_and_check_classes(&t, &a, &h);
        let hash = parser::fnv1a;
        let method = h.global_syms.get(hash(b"score")).unwrap();
        assert_eq!(h.defs[method as usize].decl_tag, ast_slab::AST_DECL_SIGNATURE);
        let sites: Vec<_> = (0..core.tag.len()).filter(|&n| {
            core.tag[n] == core_slab::CORE_GLOBAL && core.data_a[n] == method
        }).collect();
        assert_eq!(sites.len(), 3);
        let basis = h.global_syms.get(hash(b"basis")).unwrap();
        let nested = (0..core.tag.len()).find(|&n| {
            core.tag[n] == core_slab::CORE_GLOBAL && core.data_a[n] == basis
        }).unwrap();
        classes::elaborate_classes_parallel(&mut cs, &h, &mut core);
        let targets: Vec<_> = sites.iter().map(|&n| core.data_a[n]).collect();
        assert_eq!(cs.static_devirt_calls, 4, "{targets:?}");
        let inner = h.defs[core.data_a[nested] as usize];
        assert_eq!(inner.decl_tag, ast_slab::AST_DECL_INSTANCE);
        assert_eq!(t.hash[inner.name_tok as usize], hash(b"basis"));
        assert_eq!(targets[0], targets[1]);
        assert_ne!(targets[1], targets[2]);
        for id in targets {
            let def = h.defs[id as usize];
            assert_eq!(def.decl_tag, ast_slab::AST_DECL_INSTANCE);
            assert!(core.fns.iter().any(|f| f.def_id == id && f.arity == 1));
            assert_eq!(h.global_syms.get(def.name_hash), None);
        }
        // An unresolved dependency makes the Int body unavailable, even
        // though dictionary resolution for the outer call still succeeds.
        core.data_a[nested] = u32::MAX;
        for &n in &sites { core.data_a[n] = method; }
        classes::elaborate_classes_parallel(&mut cs, &h, &mut core);
        assert_eq!(cs.static_devirt_calls, 1);
        assert_eq!(core.data_a[sites[0]], method);
        assert_eq!(core.data_a[sites[1]], method);
        assert_ne!(core.data_a[sites[2]], method);
    }

    #[test]
    #[cfg(any(target_os = "macos", all(target_os = "linux", target_arch = "x86_64")))]
    fn stage4_batch_executes_private_methods_in_the_jit() {
        let src = CString::new(dict_fixture("instance_bodies")).unwrap();
        let entry = CString::new("main").unwrap();
        let mut out = 0i64;
        let rc = unsafe { ffi::cinch_stage4_jit_eval_i64(src.as_ptr(), entry.as_ptr(), &mut out) };
        assert_eq!(rc, 0);
        assert_eq!(out, 42);
    }

    #[test]
    fn stage4_batch_preserves_module_ids_for_forwarders_and_private_methods() {
        let forwarded = dict_fixture("batched_methods");
        let bodies = dict_fixture("instance_bodies");
        let s = slab::ingest_memory_modules(&[("helpers", &forwarded), ("main", &bodies)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        let (h, mut core) = check::check_and_lower_all(&s, &t, &a);
        let mut cs = classes::build_and_check_classes(&t, &a, &h);
        let original = core.data_a.clone();
        classes::elaborate_classes_parallel(&mut cs, &h, &mut core);
        let mut counts = [0; 2];
        for (n, &source) in original.iter().enumerate() {
            if core.tag[n] != core_slab::CORE_GLOBAL || core.data_a[n] == source { continue; }
            let method = &h.defs[source as usize];
            let target = &h.defs[core.data_a[n] as usize];
            assert_eq!(method.decl_tag, ast_slab::AST_DECL_SIGNATURE);
            assert_eq!(method.mod_id, target.mod_id);
            counts[target.mod_id as usize] += 1;
        }
        assert_eq!(counts, [3, 4]);
    }

    #[test]
    fn stage4_batch_picks_the_proven_instance_only() {
        let src = dict_fixture("batched_methods");
        let s = slab::ingest_memory_modules(&[("Main", &src)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        let (h, mut core) = check::check_and_lower_all(&s, &t, &a);
        let mut cs = classes::build_and_check_classes(&t, &a, &h);
        let original = core.data_a.clone();
        let id = |name| h.global_syms.get(parser::fnv1a(name)).unwrap();
        let value = id(b"value");
        let sites: Vec<_> = original.iter().enumerate().filter(|(i, v)| {
            core.tag[*i] == core_slab::CORE_GLOBAL && **v == value
        }).map(|(i, _)| i).collect();
        assert_eq!(sites.len(), 3);
        classes::elaborate_classes_parallel(&mut cs, &h, &mut core);
        assert_eq!(cs.static_devirt_calls, 3);
        assert_eq!(core.data_a[sites[0]], id(b"int-value"));
        assert_eq!(core.data_a[sites[1]], id(b"int-value"));
        assert_eq!(core.data_a[sites[2]], id(b"bool-value"));
        core.data_a = original;
        assert!(!cs.inst_ctxs.is_empty());
        for ctx in &mut cs.inst_ctxs { ctx.class_id = u32::MAX; }
        classes::elaborate_classes_parallel(&mut cs, &h, &mut core);
        assert_eq!(cs.static_devirt_calls, 0);
        assert_eq!(cs.dicts_elaborated, 3);
        assert!(sites.iter().all(|&i| core.data_a[i] == value));
    }

    #[test]
    fn stage4_tabled_dict_soa_simd_cycle_and_batch_gpu_or_cpu_parity() {
        let src = dict_fixture("stage4_batch");
        let s = slab::ingest_memory_modules(&[("Main", &src)]).unwrap();
        let t = cpu_lex::lex_and_split_cpu(&s);
        let a = parser::parse_all_decls_parallel(&t);
        let (h, _core) = check::check_and_lower_all(&s, &t, &a);
        let cs = classes::build_and_check_classes(&t, &a, &h);

        let cid_d16 = cs.class_by_hash.get(parser::fnv1a(b"D16")).expect("D16");
        let cid_ca = cs.class_by_hash.get(parser::fnv1a(b"CycA")).expect("CycA");
        let h_int = parser::fnv1a(b"Int");
        let h_missing = parser::fnv1a(b"Missing");

        // 1. 16-level diamond (2^16 = 65,536 untabled paths) resolves in 17 tabled entries + 16 hits!
        let mut table = classes::SoaDictTable::with_capacity(64);
        let q_diamond = classes::DictGoalQuery {
            class_id: cid_d16,
            arity: 1,
            _pad: [0; 3],
            arg_hashes: [h_int, 0, 0, 0],
        };
        let res = cs.resolve_goal_tabled(q_diamond, &mut table);
        assert!(matches!(res, classes::DictResolveResult::Solved(_)), "D16 Int must solve: {res:?}");
        assert_eq!(table.len, 17, "D0..D16 tabled exactly once");
        assert_eq!(table.hits, 16, "each D1..D16 reuses D(k-1) from SoaDictTable");

        // 2. Mutual branching cycle is caught immediately
        let q_cycle = classes::DictGoalQuery {
            class_id: cid_ca,
            arity: 1,
            _pad: [0; 3],
            arg_hashes: [h_int, 0, 0, 0],
        };
        assert_eq!(cs.resolve_goal_tabled(q_cycle, &mut table), classes::DictResolveResult::Cycle);

        // 3. Missing leaf tables negative result
        let q_miss = classes::DictGoalQuery {
            class_id: cid_d16,
            arity: 1,
            _pad: [0; 3],
            arg_hashes: [h_missing, 0, 0, 0],
        };
        assert_eq!(cs.resolve_goal_tabled(q_miss, &mut table), classes::DictResolveResult::NoInstance);

        // 4. Batch GPU-or-CPU parity across 2,048 mixed diamond/cycle/missing queries
        let mut queries = Vec::with_capacity(2048);
        for i in 0..2048 {
            queries.push(match i % 3 {
                0 => q_diamond,
                1 => q_cycle,
                _ => q_miss,
            });
        }
        let cpu_res = cs.resolve_batch_parallel(&queries);
        let (disp_res, backend) = metal_dict::resolve_batch_gpu_or_cpu(&cs, &queries);
        assert_eq!(cpu_res.len(), disp_res.len());
        for (i, (cpu, actual)) in cpu_res.iter().zip(&disp_res).enumerate() {
            assert_eq!(cpu, actual, "query {i} on {backend}");
        }
        #[cfg(target_os = "macos")]
        {
            assert_eq!(backend, "cpu-simd-rayon");
            let sweep = std::env::var_os("CINCH_DICT_METAL_SWEEP").is_some();
            match metal_dict::macos_impl::resolve_batch_metal(&cs, &queries) {
                Ok(actual) => assert!(actual == cpu_res, "Metal mixed batch disagreed with CPU"),
                Err(e) if !sweep && (e == "no Metal GPU device available" || e == "Metal.framework unavailable") => return,
                Err(e) => panic!("Metal dictionary kernel failed: {e}"),
            }
            // Give D0 a generic leaf as well, so every distinct root can
            // exercise both branches all the way down and return a solution.
            let mut cs = cs;
            let leaf = cs.class_by_hash.get(parser::fnv1a(b"D0")).unwrap();
            let index = cs.class_inst_offsets[leaf as usize] as usize;
            let n = metal_dict::GPU_DICT_MIN_BATCH;
            let varied: Vec<_> = (0..n).map(|i| classes::DictGoalQuery {
                arg_hashes: [i as u64 + 1, 0, 0, 0], ..q_diamond
            }).collect();
            for workload in ["mixed", "missing", "solved"] {
                if workload == "solved" {
                    cs.csr_instances[index].var_mask = 1;
                    let (actual, selected) = metal_dict::resolve_batch_gpu_or_cpu(&cs, &varied);
                    assert_eq!(selected, "metal-gpu");
                    assert!(actual.iter().all(|v| *v == res));
                }
                if !sweep { continue; }
                for power in 8..=16 {
                    let batch: Vec<_> = (0..1 << power).map(|i| {
                        if workload == "mixed" { queries[i % 3] } else {
                            classes::DictGoalQuery { arg_hashes: [i as u64 + 1, 0, 0, 0], ..q_diamond }
                        }
                    }).collect();
                    let mut cpu = Vec::new();
                    let mut gpu = Vec::new();
                    for _ in 0..11 {
                        let start = std::time::Instant::now();
                        let expected = cs.resolve_batch_parallel(&batch);
                        cpu.push(start.elapsed().as_micros());
                        let start = std::time::Instant::now();
                        let actual = metal_dict::macos_impl::resolve_batch_metal(&cs, &batch).unwrap();
                        gpu.push(start.elapsed().as_micros());
                        assert!(actual == expected, "Metal mismatch at {}", batch.len());
                    }
                    cpu.sort_unstable();
                    gpu.sort_unstable();
                    eprintln!("{workload} {} queries: CPU {}us Metal {}us (median)", batch.len(), cpu[5], gpu[5]);
                }
            }
        }
        eprintln!("stage4_tabled_dict_batch: 2048 queries resolved via {backend}");
    }
}
