mod common;

use std::{collections::BTreeMap, fs, io::Write, path::Path, process::Command};

use cinch::{
    core::{GlobalId, PrimOp, TargetProfile},
    driver::{CountedProgramView, DriverOptions, Mode, ProductionProofAttachment},
    prim_verify::{
        translate_val::{build_core_physical_assertion_obligation_with_production, CoreActivationContract},
        Policy, VerificationStatus, VerifierEngine,
    },
    runtime_abi::{RuntimeAbi, RuntimeForeignOperation, SelectedRuntimeArtifact},
};
use cinch_bootstrap::{bootstrap, json::{self, Json}, runtime_build::{self, RuntimeBuildReceipt}};

struct AllocatorProofProbe<'a> {
    artifact: SelectedRuntimeArtifact,
    checks: &'a [(&'static str, bool)],
    observed: bool,
}

impl ProductionProofAttachment for AllocatorProofProbe<'_> {
    fn runtime_artifact(&mut self, _source: &cinch::source_carriers::CheckedCoreAssertionContext<'_>)
        -> cinch::Result<Option<SelectedRuntimeArtifact>> {
        Ok(Some(self.artifact.clone()))
    }

    fn after_count(&mut self, view: CountedProgramView<'_>) -> cinch::Result<()> {
        self.observed = true;
        for &(unit, expected) in self.checks {
            let identity = GlobalId::from_interned(unit.into());
            let mut copies = Vec::new();
            for origin in view.origins().entries().iter().filter(|o| o.original() == &identity) {
                copies.push(view.definition(origin.residual()).expect("retained assertion definition"));
            }
            assert!(!copies.is_empty(), "collector omitted checked assertion {unit}");
            for actual in copies {
                let obligation = build_core_physical_assertion_obligation_with_production(
                    &view, &actual.id, None, CoreActivationContract::ExplicitNormalSourceCalls)
                    .unwrap_or_else(|error| panic!("{unit} / {}: {error}", actual.id.symbol()));
                let status = VerifierEngine::default_engine(Policy::jpl_strict()).verify(&obligation).status;
                if expected {
                    assert!(matches!(status, VerificationStatus::Verified { .. }), "{unit}: {status:?}");
                } else {
                    assert!(matches!(status, VerificationStatus::Disproved { .. }), "{unit}: {status:?}");
                }
            }
        }
        Err(cinch::Error::plain("runtime_producer physical observer completed"))
    }
}

fn assert_verified_units(
    source: &str,
    profile: &TargetProfile,
    artifact: SelectedRuntimeArtifact,
    checks: &[(&'static str, bool)],
) {
    let dir = tempfile::tempdir().unwrap();
    let entry = dir.path().join("Main.cinch");
    fs::write(&entry, source).unwrap();
    let options = DriverOptions {
        core_only: true,
        opt_level: Some(0),
        emit_modules: vec!["Main".into()],
        ..DriverOptions::default()
    };
    let mut probe = AllocatorProofProbe { artifact, checks, observed: false };
    let result = common::drive_native_proof_component(
        Mode::EmitObject,
        cinch::check::StageMode::Refresh,
        dir.path(),
        "Main.cinch",
        None,
        profile,
        &options,
        &mut probe,
    );
    assert!(probe.observed, "post-count allocator proof observer did not run: {result:?}");
}

fn produce_native_runtime(profile: &TargetProfile, output_name: &str) -> (runtime_build::RuntimeArtifactAuthority,
    BTreeMap<String, Vec<u8>>, std::path::PathBuf) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let output = root.join("build").join(output_name);
    fs::create_dir_all(&output).unwrap();
    let compiler_inputs = bootstrap::collect_seed_sources(root).unwrap();
    let prefix = format!("{}/runtime/", bootstrap::SEED_TREE);
    let runtime_inputs: BTreeMap<_, _> = compiler_inputs.iter().filter(|(name, _)| name.starts_with(&prefix))
        .map(|(name, bytes)| (name.clone(), bytes.clone())).collect();
    let metadata = json::obj([
        ("runtime_abi", Json::Int(cinch::interface::RUNTIME_ABI_VERSION as i128)),
        ("target", Json::Str(profile.triple.clone())),
        ("word_size", Json::Int(profile.word_size as i128)),
        ("endian", Json::Str(profile.endian.clone())),
        ("reclaim", Json::Bool(profile.reclaim)), ("self_describing", Json::Bool(true)),
    ]);
    let authority = runtime_build::build_native_runtime(root, &runtime_inputs, &metadata,
        &output.join("libcinchruntime.a")).unwrap();
    (authority, compiler_inputs, output)
}

#[test]
fn actual_native_cabi_declaration_getter_and_consumer() {
    std::thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let profile = TargetProfile::native();
        let (authority, compiler_inputs, output) = produce_native_runtime(&profile, "runtime-shape-producer-final");
        authority.verify_unchanged().unwrap();
        assert!(authority.matches_compiler_inputs(&compiler_inputs,
            cinch::interface::RUNTIME_ABI_VERSION, &cinch_bootstrap::sys::host_json()));
        let receipt = authority.receipt().to_json();
        assert_eq!(receipt.get_str("implementation_sha256"), Some("c1cceae48d087352d930ef3de88edd5343fafdd4b6c742b6fc7aad9f2501f246"));
        assert_eq!(receipt.get_str("build_inputs_sha256"), Some("0da833201ba081c893d06a606c02df5fbf4d86eeaf759b94a5c3723628b0b728"));
        fs::write(output.join("runtime-build-record.json"), receipt.to_canonical()).unwrap();
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut collector = bootstrap::BootstrapContext::from_env();
        collector.root = root.to_path_buf();
        let source_inputs = collector.collect_compiler_sources(Some(&authority)).unwrap();
        let selected_source = source_inputs.get("cinch/runtime-artifact.cinch").unwrap();
        let rendered = std::str::from_utf8(selected_source).unwrap();
        assert!(rendered.contains(common::cinch_corpus::source("runtime_producer", "actual_native_cabi_declaration_getter_and_consumer")));
        use bootstrap::runtime_abi_manifest as shared;
        fs::write(output.join("Cinch.RuntimeAbi.selected.cinch"), selected_source).unwrap();
        let logical_inputs = collector.collect_compiler_sources(None).unwrap();
        fs::write(output.join("Cinch.RuntimeAbi.logical.cinch"),
            logical_inputs.get("cinch/runtime-artifact.cinch").unwrap()).unwrap();
        let artifact = SelectedRuntimeArtifact::from_authority_for_profile(&authority, &profile).unwrap();
        let source = common::cinch_corpus::source("runtime_producer", "actual_native_cabi_declaration_getter_and_consumer_2");
        let checked = cinch::driver::check_sources_profile_with_source(source, "NativeDecl.cinch", &profile).unwrap()
            .with_runtime_artifact(artifact.clone()).unwrap();
        let (mut program, _) = cinch::specialize::optimize(checked.program(), &profile).unwrap();
        cinch::ad::lower_program(&mut program).unwrap();
        let program = cinch::rc::insert_closed(program, &profile).unwrap();
        let emitted = cinch::codegen::emit_for(&profile, &program).unwrap();
        // Borrow a real Source fixture; only an actual frame enables the
        // existing conditional native FrameRelease declaration.
        let frame_source = common::cinch_corpus::source("stack_allocation", "local_triangle");
        let frame_entry = output.join("actual-counted-frame.cinch");
        fs::write(&frame_entry, frame_source).unwrap();
        let frame_ir_path = output.join("actual-counted-frame.ll");
        let frame_compiler = output.join("actual-native-frame-compiler");
        fs::copy(env!("CARGO_BIN_EXE_cinch"), &frame_compiler).unwrap();
        let frame_emit = Command::new(&frame_compiler)
            .args(["emit-ir", "--no-inline", "--max-simplifier-iterations", "0"])
            .arg(&frame_entry).args(["-o"]).arg(&frame_ir_path)
            .env("CINCH_BASE_ARTIFACT", "0")
            .env("CINCH_NO_PRUNE", "1").env("CINCH_NO_CPR", "1").output().unwrap();
        assert!(frame_emit.status.success(), "{}", String::from_utf8_lossy(&frame_emit.stderr));
        let frame_ir = fs::read_to_string(&frame_ir_path).unwrap();
        let mut in_local = false;
        let mut actual_frame_slots = 0;
        for line in frame_ir.lines() {
            if line.trim_start().starts_with("define ") { in_local = line.contains("@\"actual-counted-frame.local\"("); }
            if in_local && line.contains("alloca [4 x i64]") { actual_frame_slots += 1; }
        }
        assert!(actual_frame_slots > 0, "actual counted Source fixture lost its frame allocation");
        let frame_binary = output.join("actual-counted-frame");
        let frame_link = Command::new("clang").args(["-O0", "-g", "-fsanitize=address", "-o"])
            .arg(&frame_binary).arg(&frame_ir_path).arg(artifact.archive_path())
            .args(["-lpthread", "-ldl", "-lm"]).output().unwrap();
        assert!(frame_link.status.success(), "{}", String::from_utf8_lossy(&frame_link.stderr));
        let frame_run = Command::new(&frame_binary).env("CINCH_LEAK_CHECK", "1").output().unwrap();
        assert_eq!(frame_run.status.code(), Some(1), "{}", String::from_utf8_lossy(&frame_run.stderr));
        assert!(String::from_utf8_lossy(&frame_run.stderr).contains("leaked=0"));
        for operation in bootstrap::runtime_abi_manifest::CABI_OPERATIONS {
            let descriptor = operation.descriptor();
            assert!(rendered.contains(&format!("    {} -> {:?}",
                operation.source_constructor(), descriptor.llvm_declaration)));
            let actual_emission = if *operation == shared::RuntimeCAbiOperation::FrameRelease { &frame_ir } else { &emitted };
            assert!(actual_emission.lines().any(|line| line == descriptor.llvm_declaration),
                "actual native emitter omitted canonical declaration {}", descriptor.symbol);
        }
        let ir = output.join("actual-source-cabi-declarations.ll");
        fs::write(&ir, emitted).unwrap();
        let caller = output.join("declaration-caller.c");
        fs::write(&caller, format!(
            "#define HEADER_DISTANCE {}\n#define HEADER_WIDTH {}\n#define LENGTH_OFFSET {}\n#define DATA_OFFSET {}\n#define LAYOUT_SHIFT {}\n#define NEW_HEADER UINT64_C({})\n#define COPY_HEADER UINT64_C({})\n#define MAPPED_HEADER UINT64_C({})\n",
            shared::bytes_layout::header_bytes(), shared::bytes_layout::header_bytes(),
            shared::bytes_layout::length_offset(), shared::bytes_layout::data_offset(),
            shared::bytes_layout::KIND_SHIFT + shared::bytes_layout::KIND_BITS,
            shared::RuntimeBytesProducerOperation::BytesNewZeroed.descriptor().fresh_header_word(),
            shared::RuntimeBytesProducerOperation::ConstBytesCopy.descriptor().fresh_header_word(),
            shared::RuntimeBytesProducerOperation::MapPackageReadonly.descriptor().fresh_header_word()) + concat!(
            "#define INLINE_HEADER(base, len) ((base) + ((((uint64_t)(len) + (HEADER_WIDTH - 1)) / HEADER_WIDTH) << LAYOUT_SHIFT))\n",
            "#include <stdint.h>\n#include <stdio.h>\n#include <string.h>\n",
            "extern int64_t native_decl_probe(int64_t), native_bytes_probe(int64_t);\n",
            "extern int64_t cinch_bytes_new(int64_t), cinch_bytes_from_data(int64_t,int64_t);\n",
            "extern int64_t cinch_map_package_bytes(int64_t,int64_t), cinch_bytes_get(int64_t,int64_t), cinch_bytes_set(int64_t,int64_t,int64_t);\n",
            "extern void cinch_reclaim_enable(void), cinch_drop(int64_t);\n",
            "static int birth(int64_t word,uint64_t expected,int64_t length) {\n",
            " uint64_t header; int64_t actual_length; uintptr_t data; uint8_t *payload=(uint8_t *)(uintptr_t)word;\n",
            " if(!payload || HEADER_WIDTH!=sizeof(header)) return 0;\n",
            " memcpy(&header,payload-HEADER_DISTANCE,HEADER_WIDTH); memcpy(&actual_length,payload+LENGTH_OFFSET,sizeof(actual_length)); memcpy(&data,payload+DATA_OFFSET,sizeof(data));\n",
            " return header==expected && actual_length==length && (length==0 || data!=0); }\n",
            "int main(int argc,char **argv) {\n",
            " cinch_reclaim_enable();\n",
            " if(native_decl_probe(0)!=0 || native_decl_probe(1)!=1 || native_decl_probe(-1)!=-1 || native_bytes_probe(3)!=3) return 1;\n",
            " int64_t bytes=cinch_bytes_new(3); if(!birth(bytes,INLINE_HEADER(NEW_HEADER,3),3) || cinch_bytes_get(bytes,0)!=0 || cinch_bytes_get(bytes,2)!=0) return 2;\n",
            " cinch_bytes_set(bytes,1,73); if(cinch_bytes_get(bytes,1)!=73) return 3;\n",
            " uint8_t original[2]={17,29}; int64_t copied=cinch_bytes_from_data((int64_t)(uintptr_t)original,2); if(!birth(copied,INLINE_HEADER(COPY_HEADER,2),2)) return 4;\n",
            " original[0]=99; if(cinch_bytes_get(copied,0)!=17) return 5;\n",
            " FILE *file=tmpfile(); if(!file || fwrite(\"Z\",1,1,file)!=1 || fflush(file)!=0) return 6;\n",
            " int64_t mapped=cinch_map_package_bytes(fileno(file),1); if(mapped<=0 || !birth(mapped,MAPPED_HEADER,1) || cinch_bytes_get(mapped,0)!=90) return 7;\n",
            " if(argc>1) { cinch_bytes_set(mapped,0,1); return 99; }\n",
            " cinch_drop(mapped); fclose(file); cinch_drop(copied); cinch_drop(bytes); return 0; }\n")).unwrap();
        let binary = output.join("declaration-caller");
        let link = Command::new("clang").args(["-O2", "-o"]).arg(&binary).arg(&caller)
            .arg(&ir).arg(artifact.archive_path()).args(["-lpthread", "-ldl", "-lm"]).output().unwrap();
        assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
        let run = Command::new(&binary).output().unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        let readonly = Command::new(&binary).arg("readonly").output().unwrap();
        assert_eq!(readonly.status.code(), Some(71), "{}", String::from_utf8_lossy(&readonly.stderr));
        assert!(String::from_utf8_lossy(&readonly.stderr).contains("read-only buffer"));
        fs::write(output.join("actual-cabi-declaration-getter-controls.txt"),
            "genuine selected Source metadata and actual native emitters share all26 exact canonical LLVM declarations/attributes, including the conditional declaration from a real counted Source frame: PASS\nactual checked Source emitted native Nat overflow/BigNat comparison caller and counted frame caller linked against same genuine archive: PASS\ngetter classifies ABI metadata only; actual linkage/calling convention/variadic/signature/attrs and same-context body authority remain consumer obligations\n").unwrap();
        fs::write(output.join("actual-bytes-header-birth-controls.txt"),
            "actual checked Source BytesNew native caller: PASS\nactual successful native BytesNewZeroed/ConstBytesCopy/MapPackageReadonly headers at canonical payload backdistance, payload length/data offsets and zero/copy/readonly behavior: PASS\npublic generated Source getter execution is a separate Source API consumer, not established by this native component receipt\nfresh header/RC metadata alone never grants object validity, generation, custody, data-span permission or Source physical proof\n").unwrap();
    }).unwrap().join().unwrap();
}

#[test]
fn actual_native_runtime_allocator_caller_and_fail_closed_authority() {
    std::thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let profile = TargetProfile::native();
        let (authority, compiler_inputs, output) = produce_native_runtime(&profile, "runtime-join-layout-producer");
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let prefix = format!("{}/runtime/", bootstrap::SEED_TREE);
        assert_eq!(authority.origin(), runtime_build::RuntimeArtifactOrigin::FreshBuild);
        authority.verify_unchanged().unwrap();
        let receipt = authority.receipt().to_json();
        assert_eq!(receipt.get_str("implementation_sha256"), Some("c1cceae48d087352d930ef3de88edd5343fafdd4b6c742b6fc7aad9f2501f246"));
        assert_eq!(receipt.get_str("build_inputs_sha256"), Some("0da833201ba081c893d06a606c02df5fbf4d86eeaf759b94a5c3723628b0b728"));
        assert!(authority.matches_compiler_inputs(&compiler_inputs,
            cinch::interface::RUNTIME_ABI_VERSION, &cinch_bootstrap::sys::host_json()));
        fs::write(output.join("runtime-build-record.json"), receipt.to_canonical()).unwrap();
        let mut collector = bootstrap::BootstrapContext::from_env();
        collector.root = root.to_path_buf();
        let source_inputs = collector.collect_compiler_sources(Some(&authority)).unwrap();
        let selected_source = source_inputs.get("cinch/runtime-artifact.cinch").unwrap();
        assert!(String::from_utf8_lossy(selected_source).contains("runtime-selected-provider = Some"));
        fs::write(output.join("Cinch.RuntimeAbi.selected.cinch"), selected_source).unwrap();

        for field in ["profile", "host", "target_cfg", "inputs", "toolchain", "environment", "command"] {
            assert!(receipt.get(field).is_some(), "missing complete build record field {field}");
        }
        let artifact = SelectedRuntimeArtifact::from_authority_for_profile(&authority, &profile).unwrap();
        let abi = RuntimeAbi::from_selected_runtime(&profile, &artifact).unwrap();
        for operation in bootstrap::runtime_abi_manifest::BUILTIN_OPERATIONS {
            let descriptor = abi.builtin_cabi(*operation).unwrap();
            assert_eq!(descriptor.symbol, operation.descriptor().runtime.descriptor().symbol);
            assert!(descriptor.parameters.iter().all(|role| role.llvm_type() == "i64"));
            assert_eq!(descriptor.result.llvm_type(), "i64");
        }
        use bootstrap::runtime_abi_manifest as shared;
        for operation in shared::BYTES_PRODUCERS {
            let descriptor = abi.bytes_producer(*operation).unwrap();
            assert_eq!(descriptor.operation, *operation);
            assert!(String::from_utf8_lossy(selected_source).contains(operation.name()));
            assert!(descriptor.may_not_return);
        }
        assert_eq!(abi.bytes_producer(shared::RuntimeBytesProducerOperation::MapPackageReadonly).unwrap().result_kind,
            shared::bytes_layout::mapped_kind());
        assert!(!abi.writable_bytes_kind(shared::bytes_layout::mapped_kind()));
        assert_eq!(abi.cabi_leaf("cinch_nat_add", &["i64", "i64"], "i64").unwrap().unwrap().operation,
            shared::RuntimeCAbiOperation::NatAdd);
        assert!(abi.cabi_leaf("cinch_nat_add", &["ptr", "i64"], "i64").unwrap().is_none());
        assert!(abi.cabi_leaf("cinch_nat_add", &["i64"], "i64").unwrap().is_none());
        assert!(abi.cabi_leaf("cinch_nat_add", &["i64", "i64"], "i32").unwrap().is_none());
        assert!(abi.cabi_leaf("cinch_nat_add_unknown", &["i64", "i64"], "i64").unwrap().is_none());
        let format = abi.nat_word_format().unwrap();
        assert_eq!(format.word_bits, 64);
        assert_eq!(shared::nat_word_format::immediate_max(4), u32::MAX as u64 >> 1);
        assert_eq!(shared::nat_word_format::immediate_word(4, i32::MAX as u64), Some(u32::MAX as i64));
        assert_eq!(shared::nat_word_format::immediate_word(4, i32::MAX as u64 + 1), None);
        let fast_source = common::cinch_corpus::source("runtime_producer", "actual_native_runtime_allocator_caller_and_fail_closed_authority");
        let checked = cinch::driver::check_sources_profile_with_source(fast_source, "NativeWords.cinch", &profile).unwrap()
            .with_runtime_artifact(artifact.clone()).unwrap();
        let (mut program, _) = cinch::specialize::optimize(checked.program(), &profile).unwrap();
        cinch::ad::lower_program(&mut program).unwrap();
        let program = cinch::rc::insert_closed(program, &profile).unwrap();
        // These real Source calls are Core::Prim occurrences, not fabricated
        // foreign FnDefs. The actual native caller below exercises their
        // canonical emitter shapes; metadata alone is not occurrence authority.
        for width in [1, 2, 5] {
            let layout = shared::join_layout::Layout::new(width);
            assert_eq!(layout.width(), width);
            assert_eq!(layout.forwards_member_result(), width == 1);
            assert!(layout.failure_forwards_member_result());
            assert_eq!(layout.tuple_field_class(0, 3),
                Some(if width <= 4 { shared::join_layout::FieldClass::TObj }
                     else { shared::join_layout::FieldClass::Raw }));
        }
        let emitted = cinch::codegen::emit_for(&profile, &program).unwrap();
        assert!(emitted.contains(" = shl i64 ") && emitted.contains(" = lshr i64 "));
        let fast_ir = output.join("actual-source-nat-fastpath.ll");
        fs::write(&fast_ir, emitted).unwrap();
        // A genuine native C caller executes both exact audited foreign leaves
        // against the same archive the checked allocator obligation selected.
        let caller = output.join("dma-caller.c");
        fs::write(&caller, format!("#define NAT_BOX_ALIGN {}\n#define NAT_BOX_KIND {}\n#define HEADER_KIND_SHIFT {}\n#define HEADER_KIND_MASK {}\n",
            format.boxed_alignment, format.boxed_kind, shared::bytes_layout::KIND_SHIFT,
            (1u64 << shared::bytes_layout::KIND_BITS) - 1) + concat!(
            "#include <stdint.h>\n#include <stdio.h>\n",
            "extern int64_t cinch_engine_dma_alloc(int64_t, int64_t);\n",
            "extern int64_t cinch_engine_dma_free(int64_t, int64_t);\n",
            "extern int64_t cinch_nat_from_i64(int64_t), cinch_nat_to_i64(int64_t);\n",
            "extern int64_t native_nat_roundtrip(int64_t);\n",
            "extern int64_t native_join_probe(void);\n",
            "extern int64_t cinch_nat_add(int64_t,int64_t), cinch_nat_sub(int64_t,int64_t), cinch_nat_cmp(int64_t,int64_t);\n",
            "extern int64_t cinch_bytes_new(int64_t), cinch_bytes_len(int64_t), cinch_bytes_get(int64_t,int64_t), cinch_bytes_set(int64_t,int64_t,int64_t);\n",
            "extern int64_t cinch_nat_to_len(int64_t), cinch_bytes_from_data(const uint8_t*,int64_t);\n",
            "extern int64_t cinch_map_package_bytes(int64_t,int64_t);\n",
            "extern void cinch_reclaim_enable(void), cinch_drop(int64_t);\n",
            "int main(int argc, char **argv) {\n",
            " if(argc>1 && argv[1][0]=='e') { int64_t huge=cinch_nat_add(cinch_nat_from_i64(INT64_MAX),cinch_nat_from_i64(1)); cinch_bytes_new(cinch_nat_to_len(huge)); return 99; }\n",
            " if(argc>1 && argv[1][0]=='z') { cinch_nat_to_i64(0); return 99; }\n",
            " if(argc>1 && argv[1][0]=='b') { cinch_nat_to_i64(cinch_nat_add(cinch_nat_from_i64(INT64_MAX),cinch_nat_from_i64(1))); return 99; }\n",
            " if (cinch_engine_dma_alloc(0,4096)!=0 || cinch_engine_dma_alloc(4096,3)!=0) return 1;\n",
            " int64_t a=cinch_engine_dma_alloc(4096,4096); if (a<=0 || ((uint64_t)a & 4095)) return 2;\n",
            " volatile uint8_t *p=(volatile uint8_t *)(uintptr_t)a; p[0]=73; p[4095]=91;\n",
            " if (p[0]!=73 || p[4095]!=91) return 3;\n",
            " if (cinch_engine_dma_free(a,4096)!=0 || cinch_engine_dma_free(0,4096)!=-1) return 4;\n",

            " cinch_reclaim_enable();\n",
            " if(cinch_nat_from_i64(0)!=1 || cinch_nat_from_i64(1)!=3 || (uint64_t)cinch_nat_from_i64(INT64_MAX)!=UINT64_MAX) return 14;\n",
            " if(native_nat_roundtrip(0)!=0 || native_nat_roundtrip(1)!=1 || native_nat_roundtrip(INT64_MAX)!=INT64_MAX || native_nat_roundtrip(-1)!=-1) return 15;\n",
            " if(native_join_probe()!=1) return 18;\n",
            " int64_t n=cinch_nat_from_i64(41), one=cinch_nat_from_i64(1), sum=cinch_nat_add(n,one);\n",
            " if (cinch_nat_to_i64(sum)!=42 || cinch_nat_cmp(sum,n)!=1 || cinch_nat_cmp(cinch_nat_sub(sum,one),n)!=0) return 5;\n",
            " int64_t bytes=cinch_bytes_new(cinch_nat_to_len(cinch_nat_from_i64(4)));\n",
            " if (cinch_bytes_len(bytes)!=4 || cinch_bytes_get(bytes,0)!=0 || cinch_bytes_get(bytes,3)!=0) return 6;\n",
            " if (cinch_bytes_set(bytes,1,73)!=0 || cinch_bytes_get(bytes,1)!=73) return 6;\n",
            " int64_t index=cinch_nat_to_i64(one), value=cinch_nat_from_i64(cinch_bytes_get(bytes,index));\n",
            " if (cinch_nat_to_i64(value)!=73) return 7; cinch_drop(bytes);\n",
            " uint8_t source[3]={3,5,7}; int64_t copied=cinch_bytes_from_data(source,3); source[0]=99;\n",
            " if (cinch_bytes_len(copied)!=3 || cinch_bytes_get(copied,0)!=3 || cinch_bytes_get(copied,2)!=7) return 8; cinch_drop(copied);\n",
            " int64_t largest=cinch_nat_from_i64(INT64_MAX), huge=cinch_nat_add(largest,one);\n",
            " if (cinch_nat_to_len(huge)!=INT64_MAX || cinch_nat_to_len(one)!=1) return 9;\n",
            " if(huge==0 || ((uint64_t)huge % NAT_BOX_ALIGN)!=0 || cinch_nat_cmp(huge,largest)!=1) return 16;\n",
            " if(((*((uint64_t*)(uintptr_t)huge-1) >> HEADER_KIND_SHIFT)&HEADER_KIND_MASK)!=NAT_BOX_KIND) return 17;\n",
            " cinch_drop(largest); cinch_drop(huge);\n",
            " FILE *file=tmpfile(); if(!file || fwrite(source,1,3,file)!=3 || fflush(file)) return 10;\n",
            " int64_t mapped=cinch_map_package_bytes(fileno(file),3); if(mapped<=0 || cinch_map_package_bytes(-1,3)>=0) return 11;\n",
            " if(cinch_bytes_len(mapped)!=3 || cinch_bytes_get(mapped,0)!=99 || cinch_bytes_get(mapped,2)!=7) return 12;\n",
            " if(argc>1) { cinch_bytes_set(mapped,0,9); return 99; }\n",
            " fclose(file); if(cinch_bytes_get(mapped,1)!=5) return 13; cinch_drop(mapped);\n",
            " puts(\"actual DMA alloc/write/read/free: PASS\"); return 0; }\n",
        )).unwrap();
        let binary = output.join("dma-caller");
        let link = Command::new("clang").args(["-O2", "-o"]).arg(&binary).arg(&caller)
            .arg(&fast_ir).arg(artifact.archive_path()).args(["-lpthread", "-ldl", "-lm"]).output().unwrap();
        assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
        let run = Command::new(&binary).output().unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        assert_eq!(String::from_utf8_lossy(&run.stdout).trim(), "actual DMA alloc/write/read/free: PASS");
        let exhausted = Command::new(&binary).arg("exhausted").env("CINCH_HEAP_LIMIT", "4096").output().unwrap();
        assert_eq!(exhausted.status.code(), Some(73), "{}", String::from_utf8_lossy(&exhausted.stderr));
        assert!(String::from_utf8_lossy(&exhausted.stderr).contains("exhausted: heap"));
        let readonly = Command::new(&binary).arg("readonly").output().unwrap();
        assert_eq!(readonly.status.code(), Some(71), "{}", String::from_utf8_lossy(&readonly.stderr));
        assert!(String::from_utf8_lossy(&readonly.stderr).contains("read-only buffer"));
        for (argument, message) in [("zero-word", "null or wrong-kind"), ("big-word", "does not fit in i64")] {
            let failed = Command::new(&binary).arg(argument).output().unwrap();
            assert_eq!(failed.status.code(), Some(71), "{}", String::from_utf8_lossy(&failed.stderr));
            assert!(String::from_utf8_lossy(&failed.stderr).contains(message));
        }
        fs::write(output.join("actual-nat-word-fastpath-controls.txt"),
            "actual runtime words: 0 -> 1, 1 -> 3, MAX small -> unsigned UINT64_MAX (signed negative): PASS\nactual checked Source -> production native emitted shl/or/lshr C-export roundtrip 0/1/MAX/negative branch: PASS\nactual first big Nat: nonzero/aligned/KIND_NAT and mathematical Cmp: PASS\nactual zero-word and big-to-I64 conversion faults: PASS\n32-bit immediate boundary preserved\nformat metadata is not object/math/generation/lifetime/permission authority\n").unwrap();
        fs::write(output.join("actual-join-layout-caller-controls.txt"),
            "actual checked Source callbacks: JoinN2 tagged Bytes/first-big-Nat tuple, JoinN1 member forwarding, failure Err forwarding, wide5 raw I64 tuple: PASS\ncanonical metadata/native emitter share map/tag algorithm; wide63 mask reporting stops before slot62 and remains Raw\nactual shape group/result identity still belongs to emission, not metadata\nno universal wide-join NoLeak or Server claim\n").unwrap();
        fs::write(output.join("bytes-producer-native-controls.txt"),
            "actual BytesNew zero init via NatToLen: PASS\nactual ConstBytes ABI copy, source mutation does not alias result: PASS\nactual above-I64MAX Nat clamps then allocation Exhausted (heap cap 4096): PASS\nactual MapPackageBytes success/error and defined readonly-write fault: PASS\nclassification metadata grants no writable span or Source domain closure\n").unwrap();
        fs::write(output.join("dma-caller.stdout"), &run.stdout).unwrap();
        fs::write(output.join("native-cabi-controls.txt"),
            "actual exported NatFromI64/ToI64/Add/Sub/Cmp and BytesLen/Get/Set caller: PASS\nNat words used only through runtime factories; Bytes Nat-index/result wrapper conversions executed\n").unwrap();
        let mut wrong_profile = profile.clone(); wrong_profile.features.push("not-the-selected-profile".into());
        assert!(RuntimeAbi::from_selected_runtime(&wrong_profile, &artifact).is_err());
        let mut changed = compiler_inputs.clone();
        changed.get_mut(&format!("{prefix}src/engine_thread.rs")).unwrap().extend_from_slice(b"\n");
        assert!(!authority.matches_compiler_inputs(&changed,
            cinch::interface::RUNTIME_ABI_VERSION, &cinch_bootstrap::sys::host_json()));
        let mut wrong_record = receipt.clone();
        wrong_record.as_object_mut().unwrap().insert("recipe".into(), Json::Str("uncontrolled-recipe".into()));
        assert!(RuntimeBuildReceipt::from_json(&wrong_record).is_err());
        let len = fs::metadata(artifact.archive_path()).unwrap().len();
        fs::OpenOptions::new().append(true).open(artifact.archive_path()).unwrap().write_all(b"tamper").unwrap();
        assert!(authority.verify_unchanged().is_err());
        assert!(RuntimeAbi::from_selected_runtime(&profile, &artifact).is_err());
        assert!(abi.cabi_leaf("cinch_nat_add", &["i64", "i64"], "i64").is_err());
        assert!(abi.bytes_producer(shared::RuntimeBytesProducerOperation::BytesNewZeroed).is_err());
        assert!(abi.nat_word_format().is_err());
        fs::OpenOptions::new().write(true).open(artifact.archive_path()).unwrap().set_len(len).unwrap();
        authority.verify_unchanged().unwrap();
        fs::write(output.join("producer-native-caller-and-authority-controls.txt"),
            "actual native DMA caller: PASS\nfull profile, captured source, recipe and archive tamper: fail closed\ncanonical selected Source RuntimeABI generated from SAME opaque fresh-build authority\n").unwrap();
        authority.verify_unchanged().unwrap();
    }).unwrap().join().unwrap();
}

#[test]
fn actual_checked_allocator_and_retained_foreign_abi() {
    std::thread::Builder::new().stack_size(64 * 1024 * 1024).spawn(|| {
        let profile = TargetProfile::native();
        let (authority, _, output) = produce_native_runtime(&profile, "runtime-producer-final-proof");
        let artifact = SelectedRuntimeArtifact::from_authority_for_profile(&authority, &profile).unwrap();
        let abi = RuntimeAbi::from_selected_runtime(&profile, &artifact).unwrap();
        let source = common::cinch_corpus::source("runtime_producer", "actual_checked_allocator_and_retained_foreign_abi");
        let checked = cinch::driver::check_sources_profile_with_source(source, "Main.cinch", &profile).unwrap();
        assert!(RuntimeAbi::from_checked_source(&checked.context()).unwrap().physical_runtime().is_err());
        for (symbol, operation) in [("cinch_engine_dma_alloc", RuntimeForeignOperation::DmaAlloc),
            ("cinch_engine_dma_free", RuntimeForeignOperation::DmaFree)] {
            let (unit, plan) = checked.program().foreigns.iter().find(|(_, plan)| plan.symbol == symbol).unwrap();
            assert_eq!(abi.foreign_operation(unit, plan).unwrap(), Some(operation));
            for mutate in 0..7 {
                let mut wrong = plan.clone();
                match mutate {
                    0 => wrong.params[0].width = 4,
                    1 => wrong.params[0].align = 1,
                    2 => wrong.params[0].signed = false,
                    3 => wrong.result.nullable = true,
                    4 => wrong.convention = "stdcall".into(),
                    5 => wrong.export = true,
                    _ => wrong.unit.push_str("-other"),
                }
                assert!(abi.foreign_operation(unit, &wrong).is_err(), "accepted altered ABI {symbol}/{mutate}");
            }
            let mut unrelated = plan.clone(); unrelated.symbol.push_str("_unknown");
            assert!(abi.foreign_operation(unit, &unrelated).unwrap().is_none());
        }
        let _checked = checked.with_runtime_artifact(artifact.clone()).unwrap();
        assert_verified_units(source, &profile, artifact, &[
            ("Main.roundtrip", true),
            ("Main.stale", false),
            ("Main.forged", false),
        ]);

        fs::write(output.join("allocator-proof-and-negative-controls.txt"),
            "source-only checked allocator roundtrip: Verified\nuse-after-free: Disproved\nforged pointer: Disproved\n14 retained foreign ABI mutations and unknown symbols: fail closed\nNot a full Server, counted-program or full MASK proof\n").unwrap();
    }).unwrap().join().unwrap();
}

#[test]
fn canonical_builtin_registry_drives_native_registration_and_source_generation() {
    use bootstrap::runtime_abi_manifest as shared;
    let generated = shared::cinch_builtin_operation_declarations();
    for operation in shared::BUILTIN_OPERATIONS {
        let descriptor = operation.descriptor();
        let native = PrimOp::from_symbol(descriptor.symbol).unwrap();
        assert_eq!(native.runtime_builtin_descriptor().unwrap().operation, *operation);
        assert_eq!(native.symbol(), descriptor.symbol);
        let (parameters, result) = native.sig();
        assert_eq!(parameters.iter().map(ToString::to_string).collect::<Vec<_>>(),
            descriptor.parameters.iter().map(|ty| ty.name().to_owned()).collect::<Vec<_>>());
        assert_eq!(result.to_string(), descriptor.result.name());
        let extern_name = match native { PrimOp::Nat(op) => op.extern_name(), PrimOp::Bytes(op) => op.extern_name(), _ => unreachable!() };
        assert_eq!(extern_name, descriptor.runtime.descriptor().symbol);
        assert!(generated.contains(&format!("if symbol == \"{}\" then Some {} else", descriptor.symbol, descriptor.source_constructor)));
        assert!(generated.contains(&format!("{} -> \"{}\"", descriptor.source_constructor, descriptor.scheme())));
    }
    for (operation, exact_original) in [
        (shared::RuntimeCAbiOperation::NatFromI64, "declare i64 @cinch_nat_from_i64(i64) nounwind"),
        (shared::RuntimeCAbiOperation::NatToI64, "declare i64 @cinch_nat_to_i64(i64) nounwind willreturn memory(read)"),
        (shared::RuntimeCAbiOperation::NatAdd, "declare i64 @cinch_nat_add(i64, i64) nounwind"),
        (shared::RuntimeCAbiOperation::NatSub, "declare i64 @cinch_nat_sub(i64, i64) nounwind"),
        (shared::RuntimeCAbiOperation::NatCmp, "declare noundef range(i64 -1, 2) i64 @cinch_nat_cmp(i64, i64) nounwind willreturn memory(read)"),
        (shared::RuntimeCAbiOperation::BytesLen, "declare noundef range(i64 0, 9223372036854775807) i64 @cinch_bytes_len(i64) nounwind"),
        (shared::RuntimeCAbiOperation::BytesGet, "declare noundef range(i64 0, 256) i64 @cinch_bytes_get(i64, i64) nounwind"),
        (shared::RuntimeCAbiOperation::BytesSet, "declare i64 @cinch_bytes_set(i64, i64, i64) nounwind"),
        (shared::RuntimeCAbiOperation::BytesNew, "declare i64 @cinch_bytes_new(i64) nounwind"),
        (shared::RuntimeCAbiOperation::NatToLen, "declare noundef range(i64 0, -9223372036854775808) i64 @cinch_nat_to_len(i64) nounwind willreturn memory(read)"),
        (shared::RuntimeCAbiOperation::BytesFromData, "declare i64 @cinch_bytes_from_data(i64, i64) nounwind"),
        (shared::RuntimeCAbiOperation::MapPackageBytes, "declare i64 @cinch_map_package_bytes(i64, i64)"),
        (shared::RuntimeCAbiOperation::Dup, "declare void @cinch_dup(i64) nounwind"),
        (shared::RuntimeCAbiOperation::Drop, "declare void @cinch_drop(i64) nounwind"),
        (shared::RuntimeCAbiOperation::DropSlow, "declare void @cinch_drop_slow(i64) nounwind"),
        (shared::RuntimeCAbiOperation::FrameRelease, "declare void @cinch_frame_release(i64) nounwind"),
        (shared::RuntimeCAbiOperation::DupMt, "declare void @cinch_dup_mt(i64) nounwind"),
        (shared::RuntimeCAbiOperation::DropMt, "declare void @cinch_drop_mt(i64) nounwind"),
        (shared::RuntimeCAbiOperation::Free, "declare void @cinch_free(i64) nounwind"),
    ] {
        assert_eq!(operation.descriptor().llvm_declaration, exact_original);
    }
    assert!(shared::builtin_descriptor("cinch.runtime.natSubtractUnknown").is_none());
    assert!(shared::foreign_descriptor("cinch_engine_dma_alloc_unknown").is_none());
    assert!(shared::builtin_descriptor("cinch.runtime.bytesNewUnknown").is_none());
}

#[test]
fn canonical_rc_and_layout_protocol_preserves_finite_machine_failures() {
    use bootstrap::runtime_abi_manifest as shared;
    use shared::{RuntimeAllocationRequest as Allocation, RuntimeCAbiOperation as Op, RuntimeRcAction as Rc};
    let duplicate = Op::Dup.descriptor().rc.unwrap();
    let drop = Op::Drop.descriptor().rc.unwrap();
    assert_eq!(duplicate.action(1, false, false), Some(Rc::IncrementLocal));
    assert_eq!(duplicate.action(-1, false, false), Some(Rc::IncrementAtomic));
    assert_eq!(drop.action(1, false, false), Some(Rc::ReleaseHeap));
    assert_eq!(drop.action(2, false, false), Some(Rc::DecrementLocal));
    assert_eq!(drop.action(-1, false, false), Some(Rc::DecrementAtomic));
    assert_eq!(drop.action(i64::MAX, false, false), None);
    assert_eq!(duplicate.action(1, true, false), None);
    assert_eq!(Op::DropSlow.descriptor().rc.unwrap().action(2, false, false), Some(Rc::DefinedFault));
    assert_eq!(Op::DupMt.descriptor().rc.unwrap().action(1, false, false), Some(Rc::UnsafePrecondition));
    assert_eq!(Op::DupMt.descriptor().rc.unwrap().action(1, false, true), Some(Rc::DefinedFault));
    assert_eq!(Op::Free.descriptor().rc.unwrap().action(1, false, false), Some(Rc::ReleaseDetachedStorage));
    for operation in shared::CABI_OPERATIONS {
        let Some(allocator) = operation.descriptor().allocator else { continue };
        if let Some(fixed) = allocator.fixed_bytes {
            assert!(matches!(allocator.request_layout(-1), Allocation::Representable { payload, .. } if payload == fixed as u64));
        } else {
            assert_eq!(allocator.request_layout(-1), Allocation::InvalidSize);
            assert_eq!(allocator.request_layout(i64::MAX), Allocation::ImpossibleLayout);
        }
        let word = shared::bytes_layout::header_bytes() as u64;
        let prefix = word * if allocator.escaped { 2 } else { 1 };
        assert!(matches!(allocator.request_layout(0), Allocation::Representable { payload, total }
            if payload >= word && total == payload + prefix));
    }
}
