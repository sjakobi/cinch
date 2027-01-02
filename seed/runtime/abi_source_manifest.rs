//! Canonical runtime implementation identity shared by native and source compilers.
//! This source identity is not proof that a selected archive contains these bytes.

pub struct RuntimeSource {
    pub relative_path: &'static str,
    pub embedded: &'static [u8],
}

pub const DOMAIN: &[u8] = b"cinch-runtime-layout-and-implementation@1\0";
pub const AUDITED_PHYSICAL_PIN: [u8; 32] = [
    0xc1, 0xcc, 0xea, 0xe4, 0x8d, 0x08, 0x73, 0x52,
    0xd9, 0x30, 0xef, 0x3d, 0xe8, 0x8e, 0xdd, 0x53,
    0x43, 0xfa, 0xfd, 0xd4, 0xb6, 0xc7, 0x42, 0xb6,
    0xfc, 0x7a, 0xad, 0x9f, 0x25, 0x01, 0xf2, 0x46,
];

pub static SOURCE_FILES: [RuntimeSource; 14] = [
    RuntimeSource { relative_path: "seed/runtime/src/block_kinds.rs", embedded: include_bytes!("src/block_kinds.rs") },
    RuntimeSource { relative_path: "seed/runtime/src/block.rs", embedded: include_bytes!("src/block.rs") },
    RuntimeSource { relative_path: "seed/runtime/src/bytes.rs", embedded: include_bytes!("src/bytes.rs") },
    RuntimeSource { relative_path: "seed/runtime/src/abi.rs", embedded: include_bytes!("src/abi.rs") },
    RuntimeSource { relative_path: "seed/runtime/src/rc.rs", embedded: include_bytes!("src/rc.rs") },
    RuntimeSource { relative_path: "seed/runtime/src/atomic.rs", embedded: include_bytes!("src/atomic.rs") },
    RuntimeSource { relative_path: "seed/runtime/src/engine_thread.rs", embedded: include_bytes!("src/engine_thread.rs") },
    RuntimeSource { relative_path: "seed/runtime/src/sys/mod.rs", embedded: include_bytes!("src/sys/mod.rs") },
    RuntimeSource { relative_path: "seed/runtime/src/sys/darwin.rs", embedded: include_bytes!("src/sys/darwin.rs") },
    RuntimeSource { relative_path: "seed/runtime/src/sys/linux.rs", embedded: include_bytes!("src/sys/linux.rs") },
    RuntimeSource { relative_path: "seed/runtime/src/heap.rs", embedded: include_bytes!("src/heap.rs") },
    RuntimeSource { relative_path: "seed/runtime/src/small.rs", embedded: include_bytes!("src/small.rs") },
    RuntimeSource { relative_path: "seed/runtime/src/task.rs", embedded: include_bytes!("src/task.rs") },
    RuntimeSource { relative_path: "seed/runtime/src/arena.rs", embedded: include_bytes!("src/arena.rs") },
];

pub fn feed<C: AsRef<[u8]>, E>(
    abi_version: u32,
    mut read: impl FnMut(&RuntimeSource) -> Result<C, E>,
    mut update: impl FnMut(&[u8]),
) -> Result<(), E> {
    update(DOMAIN);
    update(&abi_version.to_le_bytes());
    for source in &SOURCE_FILES {
        let bytes = read(source)?;
        update(bytes.as_ref());
        update(&[0]);
    }
    Ok(())
}

pub fn logical_cinch_source(abi_version: u32) -> String {
    // This logical module is a leaf even when the build selects a native artifact.
    format!(
        "-- One exact ABI per compiler build. The pinned stage builder renders this\n\
         -- module from the target library lock before hashing the complete sources.\n\
         \x20 export runtime-abi, runtime-abi-int\n\
         \x20 runtime-abi: Nat\n\
         \x20 runtime-abi = {abi_version}\n\
         \x20 runtime-abi-int: Int\n\
         \x20 runtime-abi-int = {abi_version}\n"
    )
}

pub fn cinch_identity_declarations(implementation: Option<&str>) -> String {
    use std::fmt::Write;
    let mut source = String::with_capacity(512);
    source.push_str(
        "  export runtime-implementation-hash, runtime-audited-implementation-hash\n\
         -- Source identity only: a selected archive still needs its actual build receipt.\n\
         \x20 runtime-implementation-hash: Option String\n\
         \x20 runtime-implementation-hash = "
    );
    match implementation {
        Some(hash) => write!(&mut source, "Some \"{hash}\"\n"),
        None => writeln!(&mut source, "None"),
    }.expect("writing to a String cannot fail");
    source.push_str(
        "  runtime-audited-implementation-hash: String\n\
         \x20 runtime-audited-implementation-hash = \""
    );
    for byte in AUDITED_PHYSICAL_PIN {
        write!(&mut source, "{byte:02x}").expect("writing to a String cannot fail");
    }
    source.push_str("\"\n");
    source
}

pub fn cinch_selected_runtime_declarations(
    selected: Option<(u32, &str, &str, &str)>, record: Option<&str>,
) -> String {
    let value = match selected {
        Some((abi, archive, source, triple)) =>
            format!("Some ({abi}, \"{archive}\", \"{source}\", \"{triple}\")"),
        None => "None".into(),
    };
    let mut source = format!(
        "  export runtime-selected-provider\n\
         -- The admitted producer epoch, not the current root's implementation digest.\n\
         \x20 runtime-selected-provider: Option (Nat, String, String, String)\n\
         \x20 runtime-selected-provider = {value}\n\
         \x20 runtime-selected-build-record: Option String\n\
         \x20 runtime-selected-build-record = "
    );
    match record {
        None => source.push_str("None\n"),
        Some(record) => {
            source.push_str("Some \"");
            for character in record.chars() {
                match character {
                    '\\' => source.push_str("\\\\"),
                    '\"' => source.push_str("\\\""),
                    '\n' => source.push_str("\\n"),
                    '\r' => source.push_str("\\r"),
                    '\t' => source.push_str("\\t"),
                    other => source.push(other),
                }
            }
            source.push_str("\"\n");
        }
    }
    source
}

pub fn cinch_runtime_binding_code() -> &'static str {
    include_str!("../../tools/cinch-bootstrap/src/runtime_binding.cinch")
}

/// Closed audited ordinary-foreign leaves. Identity selects a model, never a
/// writable span or lifetime; the execution consumer must prove those events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeForeignOperation { DmaAlloc, DmaFree }

pub struct RuntimeForeignDescriptor {
    pub operation: RuntimeForeignOperation,
    pub symbol: &'static str,
    pub source_constructor: &'static str,
    pub scheme: &'static str,
    pub arity: usize,
    pub parameter_width: u64,
    pub parameter_align: u64,
    pub parameter_signed: bool,
}

pub const FOREIGN_OPERATIONS: [RuntimeForeignDescriptor; 2] = [
    RuntimeForeignDescriptor { operation: RuntimeForeignOperation::DmaAlloc,
        symbol: "cinch_engine_dma_alloc", source_constructor: "RuntimeDmaAlloc",
        scheme: "I64 -> I64 ->{IO} I64", arity: 2,
        parameter_width: 8, parameter_align: 8, parameter_signed: true },
    RuntimeForeignDescriptor { operation: RuntimeForeignOperation::DmaFree,
        symbol: "cinch_engine_dma_free", source_constructor: "RuntimeDmaFree",
        scheme: "I64 -> I64 ->{IO} I64", arity: 2,
        parameter_width: 8, parameter_align: 8, parameter_signed: true },
];

pub fn foreign_descriptor(symbol: &str) -> Option<&'static RuntimeForeignDescriptor> {
    FOREIGN_OPERATIONS.iter().find(|descriptor| descriptor.symbol == symbol)
}

/// Both compiler source collectors call this renderer, so Source and native
/// operation identity and ABI metadata cannot drift into separate model tables.
pub fn cinch_foreign_operation_declarations() -> String {
    use std::fmt::Write;
    let mut source = String::from("  export RuntimeForeignOperation");
    for descriptor in &FOREIGN_OPERATIONS {
        write!(source, ", {}", descriptor.source_constructor).expect("String write");
    }
    source.push_str("\n  export selected-runtime-foreign-operation, runtime-foreign-operation-scheme\n  export runtime-foreign-operation-parameter-width, runtime-foreign-operation-parameter-align, runtime-foreign-operation-parameter-signed\n  data RuntimeForeignOperation\n");
    for descriptor in &FOREIGN_OPERATIONS {
        writeln!(source, "    | {}: RuntimeForeignOperation", descriptor.source_constructor).expect("String write");
    }
    source.push_str("\n  selected-runtime-foreign-operation: SelectedRuntimeArtifact -> TargetProfile -> String -> Option RuntimeForeignOperation\n  selected-runtime-foreign-operation artifact profile symbol =\n    if not (selected-runtime-matches-profile artifact profile) then None else\n");
    for descriptor in &FOREIGN_OPERATIONS {
        writeln!(source, "    if symbol == \"{}\" then Some {} else", descriptor.symbol, descriptor.source_constructor).expect("String write");
    }
    source.push_str("    None\n");
    for (name, ty) in [("scheme", "String"), ("parameter-width", "Nat"), ("parameter-align", "Nat"), ("parameter-signed", "Bool")] {
        writeln!(source, "\n  runtime-foreign-operation-{name}: RuntimeForeignOperation -> {ty}\n  runtime-foreign-operation-{name} operation = case operation of").expect("String write");
        for descriptor in &FOREIGN_OPERATIONS {
            let value = match name {
                "scheme" => format!("\"{}\"", descriptor.scheme),
                "parameter-width" => descriptor.parameter_width.to_string(),
                "parameter-align" => descriptor.parameter_align.to_string(),
                _ => if descriptor.parameter_signed { "True" } else { "False" }.into(),
            };
            writeln!(source, "    {} -> {value}", descriptor.source_constructor).expect("String write");
        }
    }
    source
}

/// The already-registered monomorphic Nat/Bytes intrinsic contracts, shared by
/// native registration/signature/emission and the generated Source model feed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeBuiltinType { Nat, I64, Bytes, U8, Unit }
impl RuntimeBuiltinType {
    pub fn name(self) -> &'static str {
        match self { Self::Nat => "Nat", Self::I64 => "I64", Self::Bytes => "Bytes",
            Self::U8 => "U8", Self::Unit => "Unit" }
    }
}

/// Actual exported runtime words. A NatWord is an opaque immediate/bignum
/// handle, never its mathematical low64 value; BytesWord denotes an object.
/// ReadonlyAddressWord describes the actual native64 ptrtoint/i64 ABI only;
/// it supplies no readable span, lifetime or cross-profile pointer license.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeCAbiRole {
    NatWord, BytesWord, I64, ReadonlyAddressWord, RequestedBytes, BlockKind,
    InlineShapeField, StaticShapeDescriptorPtr, PayloadPtr, RcWord, RawBlockWord, Void,
}
impl RuntimeCAbiRole {
    pub fn name(self) -> &'static str { match self {
        Self::NatWord => "NatWord", Self::BytesWord => "BytesWord", Self::I64 => "I64",
        Self::ReadonlyAddressWord => "ReadonlyAddressWord",
        Self::RequestedBytes => "RequestedBytes", Self::BlockKind => "BlockKind",
        Self::InlineShapeField => "InlineShapeField",
        Self::StaticShapeDescriptorPtr => "StaticShapeDescriptorPtr", Self::PayloadPtr => "PayloadPtr",
        Self::RcWord => "RcWord", Self::RawBlockWord => "RawBlockWord", Self::Void => "Void",
    } }
    pub const fn llvm_type(self) -> &'static str { match self {
        Self::Void => "void",
        Self::StaticShapeDescriptorPtr | Self::PayloadPtr => "ptr", _ => "i64",
    } }
}

pub struct RuntimeCAbiDescriptor {
    pub operation: RuntimeCAbiOperation,
    pub symbol: &'static str,
    pub parameters: &'static [RuntimeCAbiRole],
    pub result: RuntimeCAbiRole,
    pub llvm_declaration: &'static str,
    pub allocator: Option<RuntimeAllocatorDescriptor>,
    pub rc: Option<RuntimeRcDescriptor>,
}

macro_rules! runtime_cabi_type {
    (StaticShapeDescriptorPtr) => { "ptr" };
    (PayloadPtr) => { "ptr" };
    (Void) => { "void" };
    ($word:ident) => { "i64" };
}
macro_rules! runtime_cabi_argument { ($role:ident) => { concat!(", ", runtime_cabi_type!($role)) }; }
macro_rules! runtime_allocator {
    () => { None };
    ($value:expr) => { Some($value) };
}
macro_rules! runtime_cabis {
    ($($operation:ident ($symbol:literal, [$first:ident $(, $rest:ident)*] -> $result:ident,
        $prefix:literal, $attributes:literal $(, allocator = $allocator:expr)? $(, rc = $rc:expr)?)),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum RuntimeCAbiOperation { $($operation),* }
        impl RuntimeCAbiOperation {
            pub const fn descriptor(self) -> &'static RuntimeCAbiDescriptor {
                match self { $(Self::$operation => {
                    const DESCRIPTOR: RuntimeCAbiDescriptor = RuntimeCAbiDescriptor {
                        operation: RuntimeCAbiOperation::$operation,
                        symbol: $symbol, parameters: &[RuntimeCAbiRole::$first $(, RuntimeCAbiRole::$rest)*],
                        result: RuntimeCAbiRole::$result,
                        llvm_declaration: concat!("declare ", $prefix, runtime_cabi_type!($result), " @", $symbol,
                            "(", runtime_cabi_type!($first) $(, runtime_cabi_argument!($rest))*, ")", $attributes),
                        allocator: runtime_allocator!($($allocator)?),
                        rc: runtime_allocator!($($rc)?),
                    };
                    &DESCRIPTOR
                }),* }
            }
            pub const fn source_constructor(self) -> &'static str {
                match self { $(Self::$operation => concat!("RuntimeCAbi", stringify!($operation))),* }
            }
        }
        pub const CABI_OPERATIONS: &[RuntimeCAbiOperation] = &[$(RuntimeCAbiOperation::$operation),*];
    };
}

// Exact declarations formerly emitted directly by native codegen, including
// every return range and memory/unwind attribute. Runtime/src/abi.rs exports
// these i64 signatures. No C symbol selects a Source operation or model.
runtime_cabis! {
    NatAdd("cinch_nat_add", [NatWord, NatWord] -> NatWord, "", " nounwind"),
    NatSub("cinch_nat_sub", [NatWord, NatWord] -> NatWord, "", " nounwind"),
    NatCmp("cinch_nat_cmp", [NatWord, NatWord] -> I64, "noundef range(i64 -1, 2) ", " nounwind willreturn memory(read)"),
    NatFromI64("cinch_nat_from_i64", [I64] -> NatWord, "", " nounwind"),
    NatToI64("cinch_nat_to_i64", [NatWord] -> I64, "", " nounwind willreturn memory(read)"),
    NatToLen("cinch_nat_to_len", [NatWord] -> I64, "noundef range(i64 0, -9223372036854775808) ", " nounwind willreturn memory(read)"),
    BytesNew("cinch_bytes_new", [I64] -> BytesWord, "", " nounwind"),
    BytesLen("cinch_bytes_len", [BytesWord] -> I64, "noundef range(i64 0, 9223372036854775807) ", " nounwind"),
    BytesGet("cinch_bytes_get", [BytesWord, I64] -> I64, "noundef range(i64 0, 256) ", " nounwind"),
    BytesSet("cinch_bytes_set", [BytesWord, I64, I64] -> I64, "", " nounwind"),
    BytesFromData("cinch_bytes_from_data", [ReadonlyAddressWord, I64] -> BytesWord, "", " nounwind"),
    MapPackageBytes("cinch_map_package_bytes", [I64, I64] -> I64, "", ""),
    AllocCtor("cinch_alloc_ctor", [RequestedBytes, InlineShapeField] -> PayloadPtr, "noalias nonnull align 8 ", " nounwind", allocator = RuntimeAllocatorDescriptor::new(None, Some(bytes_layout::block::KIND_CTOR), false)),
    AllocCtor8("cinch_alloc_ctor_8", [InlineShapeField] -> PayloadPtr, "noalias nonnull align 8 dereferenceable(8) ", " nounwind", allocator = RuntimeAllocatorDescriptor::new(Some(8), Some(bytes_layout::block::KIND_CTOR), false)),
    AllocCtor16("cinch_alloc_ctor_16", [InlineShapeField] -> PayloadPtr, "noalias nonnull align 8 dereferenceable(16) ", " nounwind", allocator = RuntimeAllocatorDescriptor::new(Some(16), Some(bytes_layout::block::KIND_CTOR), false)),
    AllocCtor24("cinch_alloc_ctor_24", [InlineShapeField] -> PayloadPtr, "noalias nonnull align 8 dereferenceable(24) ", " nounwind", allocator = RuntimeAllocatorDescriptor::new(Some(24), Some(bytes_layout::block::KIND_CTOR), false)),
    AllocShaped("cinch_alloc_shaped", [RequestedBytes, BlockKind, InlineShapeField] -> PayloadPtr, "noalias nonnull align 8 ", " nounwind", allocator = RuntimeAllocatorDescriptor::new(None, None, false)),
    AllocCtorDesc("cinch_alloc_ctor_desc", [RequestedBytes, StaticShapeDescriptorPtr] -> PayloadPtr, "noalias nonnull align 8 ", " nounwind", allocator = RuntimeAllocatorDescriptor::new(None, Some(bytes_layout::block::KIND_CTOR), true)),
    AllocShapedDesc("cinch_alloc_shaped_desc", [RequestedBytes, BlockKind, StaticShapeDescriptorPtr] -> PayloadPtr, "noalias nonnull align 8 ", " nounwind", allocator = RuntimeAllocatorDescriptor::new(None, None, true)),
    Dup("cinch_dup", [RcWord] -> Void, "", " nounwind", rc = RuntimeRcDescriptor { entry: RuntimeRcEntry::DirectDup }),
    Drop("cinch_drop", [RcWord] -> Void, "", " nounwind", rc = RuntimeRcDescriptor { entry: RuntimeRcEntry::DirectDrop }),
    DropSlow("cinch_drop_slow", [RcWord] -> Void, "", " nounwind", rc = RuntimeRcDescriptor { entry: RuntimeRcEntry::DropSlow }),
    FrameRelease("cinch_frame_release", [RcWord] -> Void, "", " nounwind", rc = RuntimeRcDescriptor { entry: RuntimeRcEntry::FrameRelease }),
    DupMt("cinch_dup_mt", [RcWord] -> Void, "", " nounwind", rc = RuntimeRcDescriptor { entry: RuntimeRcEntry::DupMt }),
    DropMt("cinch_drop_mt", [RcWord] -> Void, "", " nounwind", rc = RuntimeRcDescriptor { entry: RuntimeRcEntry::DropMt }),
    Free("cinch_free", [RawBlockWord] -> Void, "", " nounwind", rc = RuntimeRcDescriptor { entry: RuntimeRcEntry::Free }),
}

/// Exactly the selected cases of native prim_result_promise. None means no
/// extra result refinement may be inferred; it is not an arbitrary predicate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeBuiltinResultPromise {
    None,
    Range { lower: i128, upper: i128 },
    SameArgument(usize),
    BytesLengthRange { argument: usize, lower: i128, upper: i128 },
    BytesLengthEqualsArgument(usize),
}

pub struct RuntimeBuiltinDescriptor {
    pub operation: RuntimeBuiltinOperation,
    pub symbol: &'static str,
    pub runtime: RuntimeCAbiOperation,
    pub source_constructor: &'static str,
    pub parameters: &'static [RuntimeBuiltinType],
    pub result: RuntimeBuiltinType,
    pub result_promise: RuntimeBuiltinResultPromise,
}
impl RuntimeBuiltinDescriptor {
    pub fn scheme(&self) -> String {
        let mut scheme = String::new();
        for parameter in self.parameters { scheme.push_str(parameter.name()); scheme.push_str(" -> "); }
        scheme.push_str(self.result.name());
        scheme
    }
}

macro_rules! runtime_builtins {
    ($($operation:ident ($symbol:literal, $runtime:ident, [$($parameter:ident),*] -> $result:ident, $promise:expr)),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum RuntimeBuiltinOperation { $($operation),* }
        impl RuntimeBuiltinOperation {
            pub fn descriptor(self) -> &'static RuntimeBuiltinDescriptor {
                match self { $(Self::$operation => &RuntimeBuiltinDescriptor {
                    operation: Self::$operation, symbol: $symbol, runtime: RuntimeCAbiOperation::$runtime,
                    source_constructor: concat!("Runtime", stringify!($operation)),
                    parameters: &[$(RuntimeBuiltinType::$parameter),*], result: RuntimeBuiltinType::$result,
                    result_promise: $promise,
                }),* }
            }
        }
        pub const BUILTIN_OPERATIONS: &[RuntimeBuiltinOperation] = &[$(RuntimeBuiltinOperation::$operation),*];
        pub fn builtin_descriptor(symbol: &str) -> Option<&'static RuntimeBuiltinDescriptor> {
            match symbol { $($symbol => Some(RuntimeBuiltinOperation::$operation.descriptor()),)* _ => None }
        }
    };
}

runtime_builtins! {
    NatAdd("cinch.runtime.natAdd", NatAdd, [Nat, Nat] -> Nat, RuntimeBuiltinResultPromise::None),
    NatSub("cinch.runtime.natSub", NatSub, [Nat, Nat] -> Nat, RuntimeBuiltinResultPromise::None),
    NatCmp("cinch.runtime.natCmp", NatCmp, [Nat, Nat] -> I64, RuntimeBuiltinResultPromise::Range { lower: -1, upper: 1 }),
    NatFromI64("cinch.runtime.natFromI64", NatFromI64, [I64] -> Nat, RuntimeBuiltinResultPromise::SameArgument(0)),
    NatToI64("cinch.runtime.natToI64", NatToI64, [Nat] -> I64, RuntimeBuiltinResultPromise::SameArgument(0)),
    BytesNew("cinch.runtime.bytesNew", BytesNew, [Nat] -> Bytes, RuntimeBuiltinResultPromise::BytesLengthEqualsArgument(0)),
    BytesLen("cinch.runtime.bytesLen", BytesLen, [Bytes] -> Nat, RuntimeBuiltinResultPromise::Range { lower: 0, upper: i64::MAX as i128 }),
    BytesLenI64("cinch.runtime.bytesLenI64", BytesLen, [Bytes] -> I64, RuntimeBuiltinResultPromise::BytesLengthRange { argument: 0, lower: 0, upper: i64::MAX as i128 }),
    BytesGet("cinch.runtime.bytesGet", BytesGet, [Bytes, Nat] -> Nat, RuntimeBuiltinResultPromise::Range { lower: 0, upper: 255 }),
    BytesSet("cinch.runtime.bytesSet", BytesSet, [Bytes, Nat, Nat] -> Unit, RuntimeBuiltinResultPromise::None),
    BytesGetU8At("cinch.runtime.bytesGetU8At", BytesGet, [Bytes, I64] -> U8, RuntimeBuiltinResultPromise::None),
    BytesSetU8At("cinch.runtime.bytesSetU8At", BytesSet, [Bytes, I64, U8] -> Unit, RuntimeBuiltinResultPromise::None),
}

pub fn cinch_builtin_operation_declarations() -> String {
    use std::fmt::Write;
    let mut source = String::from("  export RuntimeBuiltinOperation");
    for operation in BUILTIN_OPERATIONS { write!(source, ", {}", operation.descriptor().source_constructor).expect("String write"); }
    source.push_str("\n  export runtime-builtin-operation, runtime-builtin-operation-scheme, runtime-builtin-operation-runtime-symbol\n  export runtime-builtin-operation-parameters, runtime-builtin-operation-result\n  data RuntimeBuiltinOperation\n");
    for operation in BUILTIN_OPERATIONS {
        writeln!(source, "    | {}: RuntimeBuiltinOperation", operation.descriptor().source_constructor).expect("String write");
    }
    source.push_str("\n  runtime-builtin-operation: String -> Option RuntimeBuiltinOperation\n  runtime-builtin-operation symbol =\n");
    for operation in BUILTIN_OPERATIONS {
        let descriptor = operation.descriptor();
        writeln!(source, "    if symbol == \"{}\" then Some {} else", descriptor.symbol, descriptor.source_constructor).expect("String write");
    }
    source.push_str("    None\n");
    source.push_str("\n  runtime-builtin-operation-parameters: RuntimeBuiltinOperation -> List String\n  runtime-builtin-operation-parameters operation = case operation of\n");
    for operation in BUILTIN_OPERATIONS {
        let descriptor = operation.descriptor();
        let parameters = descriptor.parameters.iter().map(|ty| format!("\"{}\"", ty.name())).collect::<Vec<_>>().join(", ");
        writeln!(source, "    {} -> [{parameters}]", descriptor.source_constructor).expect("String write");
    }
    source.push_str("\n  runtime-builtin-operation-result: RuntimeBuiltinOperation -> String\n  runtime-builtin-operation-result operation = case operation of\n");
    for operation in BUILTIN_OPERATIONS {
        let descriptor = operation.descriptor();
        writeln!(source, "    {} -> \"{}\"", descriptor.source_constructor, descriptor.result.name()).expect("String write");
    }
    for name in ["scheme", "runtime-symbol"] {
        writeln!(source, "\n  runtime-builtin-operation-{name}: RuntimeBuiltinOperation -> String\n  runtime-builtin-operation-{name} operation = case operation of").expect("String write");
        for operation in BUILTIN_OPERATIONS {
            let descriptor = operation.descriptor();
            let value = if name == "scheme" { descriptor.scheme() } else { descriptor.runtime.descriptor().symbol.into() };
            writeln!(source, "    {} -> \"{value}\"", descriptor.source_constructor).expect("String write");
        }
    }
    source
}

pub fn cinch_builtin_cabi_declarations() -> String {
    use std::fmt::Write;
    let mut source = String::from("  export RuntimeBuiltinCAbi, selected-runtime-builtin-cabi, runtime-builtin-cabi-operation\n  export runtime-builtin-cabi-runtime-symbol, runtime-builtin-cabi-parameters, runtime-builtin-cabi-result\n  export runtime-builtin-cabi-parameter-llvm-types, runtime-builtin-cabi-result-llvm-type\n  data RuntimeBuiltinCAbi\n    | ActualRuntimeBuiltinCAbi: RuntimeBuiltinOperation -> RuntimeBuiltinCAbi\n\n  selected-runtime-builtin-cabi: SelectedRuntimeArtifact -> TargetProfile -> RuntimeBuiltinOperation -> Option RuntimeBuiltinCAbi\n  selected-runtime-builtin-cabi artifact profile operation =\n    if selected-runtime-matches-profile artifact profile then Some (ActualRuntimeBuiltinCAbi operation) else None\n\n  runtime-builtin-cabi-operation: RuntimeBuiltinCAbi -> RuntimeBuiltinOperation\n  runtime-builtin-cabi-operation descriptor = case descriptor of\n    ActualRuntimeBuiltinCAbi operation -> operation\n");
    for (name, ty) in [("runtime-symbol", "String"), ("parameters", "List String"), ("result", "String"),
        ("parameter-llvm-types", "List String"), ("result-llvm-type", "String")] {
        writeln!(source, "\n  runtime-builtin-cabi-{name}: RuntimeBuiltinCAbi -> {ty}\n  runtime-builtin-cabi-{name} descriptor = case runtime-builtin-cabi-operation descriptor of").expect("String write");
        for operation in BUILTIN_OPERATIONS {
            let descriptor = operation.descriptor();
            let abi = descriptor.runtime.descriptor();
            let value = match name {
                "runtime-symbol" => format!("\"{}\"", abi.symbol),
                "result" => format!("\"{}\"", abi.result.name()),
                "result-llvm-type" => format!("\"{}\"", abi.result.llvm_type()),
                _ => {
                    let parameters = abi.parameters.iter().map(|role| format!("\"{}\"",
                        if name == "parameters" { role.name() } else { role.llvm_type() }))
                        .collect::<Vec<_>>().join(", ");
                    format!("[{parameters}]")
                }
            };
            writeln!(source, "    {} -> {value}", descriptor.source_constructor).expect("String write");
        }
    }
    source
}

pub fn cinch_builtin_result_promise_declarations() -> String {
    use std::fmt::Write;
    let mut source = String::from("  export RuntimeBuiltinResultPromise, RuntimeNoResultPromise, RuntimeResultRange, RuntimeResultSameArgument, RuntimeResultBytesLengthRange, RuntimeResultBytesLengthEqualsArgument\n  export runtime-builtin-operation-result-promise\n  data RuntimeBuiltinResultPromise\n    | RuntimeNoResultPromise: RuntimeBuiltinResultPromise\n    | RuntimeResultRange: Int -> Int -> RuntimeBuiltinResultPromise\n    | RuntimeResultSameArgument: Nat -> RuntimeBuiltinResultPromise\n    | RuntimeResultBytesLengthRange: Nat -> Int -> Int -> RuntimeBuiltinResultPromise\n    | RuntimeResultBytesLengthEqualsArgument: Nat -> RuntimeBuiltinResultPromise\n\n  runtime-builtin-operation-result-promise: RuntimeBuiltinOperation -> RuntimeBuiltinResultPromise\n  runtime-builtin-operation-result-promise operation = case operation of\n");
    for operation in BUILTIN_OPERATIONS {
        let descriptor = operation.descriptor();
        let value = match descriptor.result_promise {
            RuntimeBuiltinResultPromise::None => "RuntimeNoResultPromise".into(),
            RuntimeBuiltinResultPromise::Range { lower, upper } => format!("RuntimeResultRange ({lower}) ({upper})"),
            RuntimeBuiltinResultPromise::SameArgument(argument) => format!("RuntimeResultSameArgument {argument}"),
            RuntimeBuiltinResultPromise::BytesLengthRange { argument, lower, upper } =>
                format!("RuntimeResultBytesLengthRange {argument} ({lower}) ({upper})"),
            RuntimeBuiltinResultPromise::BytesLengthEqualsArgument(argument) =>
                format!("RuntimeResultBytesLengthEqualsArgument {argument}"),
        };
        writeln!(source, "    {} -> {value}", descriptor.source_constructor).expect("String write");
    }
    source
}

/// Include the actual runtime/compiler repr(C) definition, not a layout replica.
/// These getters are also the native RuntimeAbi getters' implementation.
pub mod bytes_layout {
    #[allow(dead_code)]
    pub(super) mod block { include!("src/block_kinds.rs"); }
    pub use block::{KIND_BYTES, KIND_BYTES_MAPPED, KIND_NAT, KIND_SHIFT, KIND_BITS};
    pub const fn header_bytes() -> usize { block::HEADER_BYTES }
    pub const fn length_offset() -> usize { block::BYTES_LEN_OFFSET }
    pub const fn data_offset() -> usize { block::BYTES_DATA_OFFSET }
    pub const fn payload_size() -> usize { block::BYTES_PAYLOAD_SIZE }
    pub const fn payload_align() -> usize { block::BYTES_PAYLOAD_ALIGN }
    pub const fn view_owner_offset() -> usize { block::BYTES_VIEW_OWNER_OFFSET }
    pub const fn view_payload_size() -> usize { block::BYTES_VIEW_PAYLOAD_SIZE }
    pub const fn bytes_kind() -> u8 { block::KIND_BYTES }
    pub const fn mapped_kind() -> u8 { block::KIND_BYTES_MAPPED }

    pub const fn fresh_rc() -> u64 { block::RC_FRESH as u64 }

    /// The actual Bytes value allocator uses this unshaped payload size.
    /// These assertions make allocate's rounding and extended-size branch
    /// irrelevant without copying either allocator algorithm.
    pub const fn fresh_header_word(kind: u8) -> u64 {
        const {
            assert!(block::RC_FRESH > 0);
            assert!(block::BYTES_PAYLOAD_SIZE >= block::HEADER_BYTES);
            assert!(block::BYTES_PAYLOAD_ALIGN <= block::HEADER_BYTES);
            assert!(block::BYTES_PAYLOAD_SIZE % block::HEADER_BYTES == 0);
            assert!(block::BYTES_PAYLOAD_SIZE / block::HEADER_BYTES < block::LAYOUT_BIG as usize);
        }
        block::header(block::RC_FRESH, kind,
            (block::BYTES_PAYLOAD_SIZE / block::HEADER_BYTES) as u32)
    }
}

/// Classification of actual producers, never an object, permission or domain
/// closure witness. Consumers must select from the same captured Core event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeBytesProducerOperation { BytesNewZeroed, ConstBytesCopy, MapPackageReadonly }

pub struct RuntimeBytesProducerDescriptor {
    pub operation: RuntimeBytesProducerOperation,
    pub runtime: RuntimeCAbiOperation,
    pub result_kind: u8,
    pub zero_initialized: bool,
    pub copies_input: bool,
    pub readonly: bool,
    pub returns_error_word: bool,
    pub may_not_return: bool,
    pub length_conversion: Option<RuntimeCAbiOperation>,
}

impl RuntimeBytesProducerDescriptor {
    /// Initialization metadata only. A real successful, authenticated producer
    /// event must establish the object, generation, custody and data span.
    pub const fn fresh_header_word(&self) -> u64 {
        bytes_layout::fresh_header_word(self.result_kind)
    }
}

impl RuntimeBytesProducerOperation {
    pub const fn name(self) -> &'static str { match self {
        Self::BytesNewZeroed => "BytesNewZeroed",
        Self::ConstBytesCopy => "ConstBytesCopy",
        Self::MapPackageReadonly => "MapPackageReadonly",
    } }

    pub const fn descriptor(self) -> &'static RuntimeBytesProducerDescriptor {
        match self {
            Self::BytesNewZeroed => &RuntimeBytesProducerDescriptor {
                operation: Self::BytesNewZeroed, runtime: RuntimeCAbiOperation::BytesNew,
                result_kind: bytes_layout::KIND_BYTES, zero_initialized: true,
                copies_input: false, readonly: false, returns_error_word: false,
                may_not_return: true, length_conversion: Some(RuntimeCAbiOperation::NatToLen),
            },
            Self::ConstBytesCopy => &RuntimeBytesProducerDescriptor {
                operation: Self::ConstBytesCopy, runtime: RuntimeCAbiOperation::BytesFromData,
                result_kind: bytes_layout::KIND_BYTES, zero_initialized: false,
                copies_input: true, readonly: false, returns_error_word: false,
                may_not_return: true, length_conversion: None,
            },
            Self::MapPackageReadonly => &RuntimeBytesProducerDescriptor {
                operation: Self::MapPackageReadonly, runtime: RuntimeCAbiOperation::MapPackageBytes,
                result_kind: bytes_layout::KIND_BYTES_MAPPED, zero_initialized: false,
                copies_input: false, readonly: true, returns_error_word: true,
                may_not_return: true, length_conversion: None,
            },
        }
    }
}

pub const BYTES_PRODUCERS: &[RuntimeBytesProducerOperation] = &[
    RuntimeBytesProducerOperation::BytesNewZeroed,
    RuntimeBytesProducerOperation::ConstBytesCopy,
    RuntimeBytesProducerOperation::MapPackageReadonly,
];

pub fn cinch_bytes_producer_declarations() -> String {
    use std::fmt::Write;
    let mut source = String::from("  export RuntimeBytesProducerOperation");
    for operation in BYTES_PRODUCERS { write!(source, ", {}", operation.name()).expect("String write"); }
    source.push_str("\n  export RuntimeBytesProducerDescriptor, selected-runtime-bytes-producer, runtime-bytes-producer-operation\n  data RuntimeBytesProducerOperation\n");
    for operation in BYTES_PRODUCERS {
        writeln!(source, "    | {}: RuntimeBytesProducerOperation", operation.name()).expect("String write");
    }
    source.push_str("\n  -- Metadata only: select again from the actual event in the same execution context.\n  data RuntimeBytesProducerDescriptor\n    | ActualRuntimeBytesProducerDescriptor: RuntimeBytesProducerOperation -> RuntimeBytesProducerDescriptor\n\n  selected-runtime-bytes-producer: SelectedRuntimeArtifact -> TargetProfile -> RuntimeBytesProducerOperation -> Option RuntimeBytesProducerDescriptor\n  selected-runtime-bytes-producer artifact profile operation =\n    if selected-runtime-matches-profile artifact profile then Some (ActualRuntimeBytesProducerDescriptor operation) else None\n\n  runtime-bytes-producer-operation: RuntimeBytesProducerDescriptor -> RuntimeBytesProducerOperation\n  runtime-bytes-producer-operation descriptor = case descriptor of\n    ActualRuntimeBytesProducerDescriptor operation -> operation\n");
    for (name, value) in [
        ("header-bytes", bytes_layout::header_bytes()),
        ("payload-bytes", bytes_layout::payload_size()),
        ("payload-align", bytes_layout::payload_align()),
        ("length-offset", bytes_layout::length_offset()),
        ("data-offset", bytes_layout::data_offset()),
        ("header-word-distance", bytes_layout::header_bytes()),
        ("header-word-bytes", bytes_layout::header_bytes()),
    ] {
        writeln!(source, "\n  export runtime-bytes-producer-{name}\n  runtime-bytes-producer-{name}: RuntimeBytesProducerDescriptor -> Nat\n  runtime-bytes-producer-{name} _ = {value}").expect("String write");
    }
    for (name, ty) in [
        ("runtime-symbol", "String"), ("parameters", "List String"), ("result", "String"),
        ("parameter-llvm-types", "List String"), ("result-llvm-type", "String"),
        ("result-kind", "Nat"), ("zero-initialized", "Bool"), ("copies-input", "Bool"),
        ("readonly", "Bool"), ("returns-error-word", "Bool"), ("may-not-return", "Bool"),
        ("length-runtime-symbol", "Option String"),
        ("fresh-header-word", "U64"), ("fresh-rc", "Nat"),
    ] {
        writeln!(source, "\n  export runtime-bytes-producer-{name}\n  runtime-bytes-producer-{name}: RuntimeBytesProducerDescriptor -> {ty}\n  runtime-bytes-producer-{name} descriptor = case runtime-bytes-producer-operation descriptor of").expect("String write");
        for operation in BYTES_PRODUCERS {
            let descriptor = operation.descriptor();
            let abi = descriptor.runtime.descriptor();
            let boolean = |value| if value { "True" } else { "False" }.to_owned();
            let value = match name {
                "runtime-symbol" => format!("\"{}\"", abi.symbol),
                "result" => format!("\"{}\"", abi.result.name()),
                "result-llvm-type" => format!("\"{}\"", abi.result.llvm_type()),
                "parameters" | "parameter-llvm-types" => format!("[{}]",
                    abi.parameters.iter().map(|role| format!("\"{}\"",
                        if name == "parameters" { role.name() } else { role.llvm_type() }))
                        .collect::<Vec<_>>().join(", ")),
                "result-kind" => descriptor.result_kind.to_string(),
                "fresh-header-word" => descriptor.fresh_header_word().to_string(),
                "fresh-rc" => bytes_layout::fresh_rc().to_string(),
                "zero-initialized" => boolean(descriptor.zero_initialized),
                "copies-input" => boolean(descriptor.copies_input),
                "readonly" => boolean(descriptor.readonly),
                "returns-error-word" => boolean(descriptor.returns_error_word),
                "may-not-return" => boolean(descriptor.may_not_return),
                "length-runtime-symbol" => match descriptor.length_conversion {
                    Some(conversion) => format!("Some \"{}\"", conversion.descriptor().symbol),
                    None => "None".into(),
                },
                _ => unreachable!("closed descriptor accessor"),
            };
            writeln!(source, "    {} -> {value}", operation.name()).expect("String write");
        }
    }
    source
}

/// Exact C ABI classification only. The caller must separately establish the
/// actual parsed call's external canonical-runtime linkage and word validity.
/// Ambiguous declarations, unsupported signatures and unknown symbols fail closed.
pub fn cabi_leaf(symbol: &str, parameters: &[&str], result: &str)
    -> Option<&'static RuntimeCAbiDescriptor> {
    let mut selected = None;
    for operation in CABI_OPERATIONS {
        let descriptor = operation.descriptor();
        if descriptor.symbol == symbol {
            if selected.is_some() { return None; }
            selected = Some(descriptor);
        }
    }
    let descriptor = selected?;
    (descriptor.parameters.len() == parameters.len()
        && descriptor.parameters.iter().zip(parameters).all(|(role, ty)| role.llvm_type() == *ty)
        && descriptor.result.llvm_type() == result).then_some(descriptor)
}

pub fn cinch_cabi_leaf_declarations() -> String {
    use std::fmt::Write;
    let mut source = String::from("  export RuntimeCAbiOperation");
    for operation in CABI_OPERATIONS {
        write!(source, ", {}", operation.source_constructor()).expect("String write");
    }
    source.push_str("\n  export RuntimeBuiltinCAbiLeaf, selected-runtime-builtin-cabi-leaf, runtime-builtin-cabi-leaf-operation\n  data RuntimeCAbiOperation\n");
    for operation in CABI_OPERATIONS {
        writeln!(source, "    | {}: RuntimeCAbiOperation", operation.source_constructor()).expect("String write");
    }
    source.push_str("\n  -- Metadata only: no Source wrapper, scheme, promise, call linkage or permission is recovered.\n  data RuntimeBuiltinCAbiLeaf\n    | ActualRuntimeBuiltinCAbiLeaf: RuntimeCAbiOperation -> RuntimeBuiltinCAbiLeaf\n\n  selected-runtime-builtin-cabi-leaf: SelectedRuntimeArtifact -> TargetProfile -> String -> List String -> String -> Option RuntimeBuiltinCAbiLeaf\n  selected-runtime-builtin-cabi-leaf artifact profile symbol parameters result =\n    if not (selected-runtime-matches-profile artifact profile) then None else\n");
    for operation in CABI_OPERATIONS {
        let descriptor = operation.descriptor();
        if CABI_OPERATIONS.iter().any(|other|
            other != operation && other.descriptor().symbol == descriptor.symbol) { continue; }
        let parameters = descriptor.parameters.iter().map(|role| format!("\"{}\"", role.llvm_type()))
            .collect::<Vec<_>>().join(", ");
        writeln!(source, "    if symbol == \"{}\" && selected-runtime-texts-equal parameters [{parameters}] && result == \"{}\" then Some (ActualRuntimeBuiltinCAbiLeaf {}) else",
            descriptor.symbol, descriptor.result.llvm_type(), operation.source_constructor()).expect("String write");
    }
    source.push_str("    None\n\n  runtime-builtin-cabi-leaf-operation: RuntimeBuiltinCAbiLeaf -> RuntimeCAbiOperation\n  runtime-builtin-cabi-leaf-operation descriptor = case descriptor of\n    ActualRuntimeBuiltinCAbiLeaf operation -> operation\n");
    for (name, ty) in [
        ("runtime-symbol", "String"), ("parameters", "List String"), ("result", "String"),
        ("parameter-llvm-types", "List String"), ("result-llvm-type", "String"),
        ("llvm-declaration", "String"),
    ] {
        if name == "llvm-declaration" {
            source.push_str("\n  export runtime-builtin-cabi-leaf-llvm-declaration\n  runtime-builtin-cabi-leaf-llvm-declaration: RuntimeBuiltinCAbiLeaf -> String\n  runtime-builtin-cabi-leaf-llvm-declaration descriptor = runtime-cabi-operation-llvm-declaration (runtime-builtin-cabi-leaf-operation descriptor)\n");
            continue;
        }
        writeln!(source, "\n  export runtime-builtin-cabi-leaf-{name}\n  runtime-builtin-cabi-leaf-{name}: RuntimeBuiltinCAbiLeaf -> {ty}\n  runtime-builtin-cabi-leaf-{name} descriptor = case runtime-builtin-cabi-leaf-operation descriptor of").expect("String write");
        for operation in CABI_OPERATIONS {
            let descriptor = operation.descriptor();
            let value = match name {
                "runtime-symbol" => format!("\"{}\"", descriptor.symbol),
                "result" => format!("\"{}\"", descriptor.result.name()),
                "result-llvm-type" => format!("\"{}\"", descriptor.result.llvm_type()),
                "llvm-declaration" => format!("{:?}", descriptor.llvm_declaration),
                _ => format!("[{}]", descriptor.parameters.iter().map(|role| format!("\"{}\"",
                    if name == "parameters" { role.name() } else { role.llvm_type() }))
                    .collect::<Vec<_>>().join(", ")),
            };
            writeln!(source, "    {} -> {value}", operation.source_constructor()).expect("String write");
        }
    }
    source.push_str("\n  export runtime-cabi-operation-llvm-declaration\n  runtime-cabi-operation-llvm-declaration: RuntimeCAbiOperation -> String\n  runtime-cabi-operation-llvm-declaration operation = case operation of\n");
    for operation in CABI_OPERATIONS {
        writeln!(source, "    {} -> {:?}", operation.source_constructor(), operation.descriptor().llvm_declaration).expect("String write");
    }
    source.push_str("\n  -- Recognition metadata only: a known name with a wrong ABI must not fall through.\n  export runtime-cabi-operation\n  runtime-cabi-operation: String -> Option RuntimeCAbiOperation\n  runtime-cabi-operation symbol =\n");
    for operation in CABI_OPERATIONS {
        let descriptor = operation.descriptor();
        if CABI_OPERATIONS.iter().any(|other| other != operation && other.descriptor().symbol == descriptor.symbol) { continue; }
        writeln!(source, "    if symbol == {:?} then Some {} else", descriptor.symbol, operation.source_constructor()).expect("String write");
    }
    source.push_str("    None\n");
    source
}

/// One compiler TCB contract, extracted from existing codegen and audited
/// against runtime abi.rs's private encoding. Those runtime definitions remain
/// unchanged, not shared by include. Source never supplies another format.
pub mod nat_word_format {
    pub const IMMEDIATE_TAG: u64 = 1;
    pub const IMMEDIATE_MASK: u64 = IMMEDIATE_TAG;
    pub const IMMEDIATE_SHIFT: u32 = 1;

    /// Keep target width, including 32-bit/foreign codegen, exactly as before.
    pub const fn immediate_max(pointer_bytes: usize) -> u64 {
        (1u64 << (pointer_bytes * 8 - 1)) - 1
    }

    /// The compiler's actual Nat literal encoder, not a model evaluator.
    pub fn immediate_word(pointer_bytes: usize, value: u64) -> Option<i64> {
        if value <= immediate_max(pointer_bytes) {
            Some(((value << IMMEDIATE_SHIFT) | IMMEDIATE_TAG) as i64)
        } else { None }
    }

    pub struct RuntimeNatWordFormat {
        pub word_bits: u32,
        pub immediate_tag: u64,
        pub immediate_mask: u64,
        pub immediate_shift: u32,
        pub immediate_max: u64,
        pub boxed_kind: u8,
        pub boxed_alignment: usize,
        pub boxed_nonzero: bool,
    }

    /// Valid successful allocations only. Even/aligned words do not establish
    /// a Nat object, its mathematical value, a live generation or permission.
    pub const NATIVE: RuntimeNatWordFormat = RuntimeNatWordFormat {
        word_bits: usize::BITS, immediate_tag: IMMEDIATE_TAG,
        immediate_mask: IMMEDIATE_MASK, immediate_shift: IMMEDIATE_SHIFT,
        immediate_max: immediate_max(core::mem::size_of::<usize>()),
        boxed_kind: super::bytes_layout::KIND_NAT,
        boxed_alignment: core::mem::align_of::<u64>(), boxed_nonzero: true,
    };
}
pub use nat_word_format::RuntimeNatWordFormat;

pub fn cinch_nat_word_declarations() -> String {
    use std::fmt::Write;
    let format = &nat_word_format::NATIVE;
    let mut source = String::from("  export RuntimeNatWordFormat, selected-runtime-nat-word-format\n  -- Format metadata only: derive words from actual typed roots/births in the same journal.\n  data RuntimeNatWordFormat\n    | ActualNativeNatWordFormat: RuntimeNatWordFormat\n\n  selected-runtime-nat-word-format: SelectedRuntimeArtifact -> TargetProfile -> Option RuntimeNatWordFormat\n  selected-runtime-nat-word-format artifact profile =\n    if profile.word-size == 64 && selected-runtime-matches-profile artifact profile then Some ActualNativeNatWordFormat else None\n");
    for (name, value) in [
        ("bits", format.word_bits as u64),
        ("immediate-tag", format.immediate_tag),
        ("immediate-mask", format.immediate_mask),
        ("immediate-shift", format.immediate_shift as u64),
        ("immediate-max", format.immediate_max),
        ("boxed-kind", format.boxed_kind as u64),
        ("boxed-alignment", format.boxed_alignment as u64),
    ] {
        writeln!(source, "\n  export runtime-nat-word-{name}\n  runtime-nat-word-{name}: RuntimeNatWordFormat -> Nat\n  runtime-nat-word-{name} _ = {value}").expect("String write");
    }
    writeln!(source, "\n  export runtime-nat-word-boxed-nonzero\n  runtime-nat-word-boxed-nonzero: RuntimeNatWordFormat -> Bool\n  runtime-nat-word-boxed-nonzero _ = {}",
        if format.boxed_nonzero { "True" } else { "False" }).expect("String write");
    source
}

/// Existing native JoinN emission policy, not a constructor/group identity or
/// ownership witness. The runtime's unchanged task.rs limits status masks to
/// 62 members; the compiler's existing exact-map cutoff remains four.
pub mod join_layout {
    pub const SHAPED_MAX: usize = 4;
    pub const MASK_BITS: usize = 62;
    pub const TUPLE_TAG: u64 = 0;
    pub const OK_TAG: u64 = 1;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum FieldClass { Raw, TObj, Obj }
    impl FieldClass {
        pub const fn source_constructor(self) -> &'static str { match self {
            Self::Raw => "RuntimeJoinRaw", Self::TObj => "RuntimeJoinTObj", Self::Obj => "RuntimeJoinObj",
        } }
    }
    pub const FIELD_CLASSES: &[FieldClass] = &[FieldClass::Raw, FieldClass::TObj, FieldClass::Obj];

    #[derive(Clone, Copy, Debug)]
    pub struct Layout { width: usize }
    impl Layout {
        pub const fn new(width: usize) -> Self { Self { width } }
        pub const fn width(self) -> usize { self.width }
        pub const fn tuple_tag(self) -> u64 { TUPLE_TAG }
        pub const fn ok_tag(self) -> u64 { OK_TAG }
        pub const fn ok_field_class(self) -> FieldClass { FieldClass::Obj }
        pub const fn forwards_member_result(self) -> bool { self.width == 1 }
        pub const fn failure_forwards_member_result(self) -> bool { true }
        pub const fn uses_counted_shape(self) -> bool { self.width <= SHAPED_MAX }
        pub const fn mask_reports_slot(self, slot: usize) -> bool { slot < self.width && slot < MASK_BITS }
        pub const fn tuple_field_class(self, slot: usize, mask: u64) -> Option<FieldClass> {
            if slot >= self.width { None }
            else if self.uses_counted_shape() && (mask >> slot) & 1 == 1 { Some(FieldClass::TObj) }
            else { Some(FieldClass::Raw) }
        }
    }
}

pub fn cinch_join_layout_declarations() -> String {
    use std::fmt::Write;
    use join_layout::{FieldClass, Layout, FIELD_CLASSES, MASK_BITS, SHAPED_MAX};
    let mut source = String::from("  export RuntimeJoinFieldClass");
    for class in FIELD_CLASSES { write!(source, ", {}", class.source_constructor()).expect("String write"); }
    source.push_str("\n  export RuntimeJoinLayout, selected-runtime-join-layout\n  data RuntimeJoinFieldClass\n");
    for class in FIELD_CLASSES {
        writeln!(source, "    | {}: RuntimeJoinFieldClass", class.source_constructor()).expect("String write");
    }
    source.push_str("\n  -- Metadata only: the actual emission owns its shape group and tuple identity.\n  data RuntimeJoinLayout\n    | ActualRuntimeJoinLayout: Nat -> RuntimeJoinLayout\n\n  selected-runtime-join-layout: SelectedRuntimeArtifact -> TargetProfile -> Nat -> Option RuntimeJoinLayout\n  selected-runtime-join-layout artifact profile width =\n    if selected-runtime-matches-profile artifact profile then Some (ActualRuntimeJoinLayout width) else None\n\n  export runtime-join-layout-width\n  runtime-join-layout-width: RuntimeJoinLayout -> Nat\n  runtime-join-layout-width descriptor = case descriptor of\n    ActualRuntimeJoinLayout width -> width\n");
    for (name, value) in [
        ("tuple-tag", Layout::new(2).tuple_tag()), ("ok-tag", Layout::new(2).ok_tag()),
        ("shaped-max", SHAPED_MAX as u64), ("mask-bits", MASK_BITS as u64),
    ] {
        writeln!(source, "\n  export runtime-join-layout-{name}\n  runtime-join-layout-{name}: RuntimeJoinLayout -> Nat\n  runtime-join-layout-{name} _ = {value}").expect("String write");
    }
    writeln!(source, "\n  export runtime-join-layout-ok-field-class\n  runtime-join-layout-ok-field-class: RuntimeJoinLayout -> RuntimeJoinFieldClass\n  runtime-join-layout-ok-field-class _ = {}", Layout::new(2).ok_field_class().source_constructor()).expect("String write");
    writeln!(source, "\n  export runtime-join-layout-forwards-member-result, runtime-join-layout-failure-forwards-member-result\n  runtime-join-layout-forwards-member-result: RuntimeJoinLayout -> Bool\n  runtime-join-layout-forwards-member-result descriptor = runtime-join-layout-width descriptor == 1\n  runtime-join-layout-failure-forwards-member-result: RuntimeJoinLayout -> Bool\n  runtime-join-layout-failure-forwards-member-result _ = {}\n\n  export runtime-join-layout-mask-reports-slot\n  runtime-join-layout-mask-reports-slot: RuntimeJoinLayout -> Nat -> Bool\n  runtime-join-layout-mask-reports-slot descriptor slot = slot < runtime-join-layout-width descriptor && slot < {MASK_BITS}",
        if Layout::new(2).failure_forwards_member_result() { "True" } else { "False" }).expect("String write");
    source.push_str("\n  export runtime-join-layout-tuple-field-class\n  runtime-join-layout-tuple-field-class: RuntimeJoinLayout -> Nat -> Nat -> Option RuntimeJoinFieldClass\n  runtime-join-layout-tuple-field-class descriptor slot mask =\n    let width = runtime-join-layout-width descriptor in\n    if slot >= width then None else\n");
    writeln!(source, "    if width > {SHAPED_MAX} then Some {} else", FieldClass::Raw.source_constructor()).expect("String write");
    // Generate the same bounded mask enumeration that native emission uses.
    // No Source-maintained algorithm or constructor identity enters this feed.
    for width in 1..=SHAPED_MAX {
        let layout = Layout::new(width);
        for mask in 0..1u64 << width {
            writeln!(source, "    if width == {width} && mask == {mask} then").expect("String write");
            for slot in 0..width {
                let class = layout.tuple_field_class(slot, mask).expect("actual slot");
                writeln!(source, "      if slot == {slot} then Some {} else", class.source_constructor()).expect("String write");
            }
            source.push_str("      None\n    else\n");
        }
    }
    source.push_str("    None\n");
    source
}

/// Metadata for exactly the seven existing shaped allocator ABI rows. A real
/// successful call and its storage context/descriptor establish a birth, not
/// this descriptor. Payloads are uninitialized and all rows may use an arena.
#[derive(Clone, Copy, Debug)]
pub struct RuntimeAllocatorDescriptor {
    pub fixed_bytes: Option<usize>,
    pub fixed_kind: Option<u8>,
    pub escaped: bool,
}

impl RuntimeAllocatorDescriptor {
    const fn new(fixed_bytes: Option<usize>, fixed_kind: Option<u8>, escaped: bool) -> Self {
        Self { fixed_bytes, fixed_kind, escaped }
    }

    /// Audited compiler counterpart of block::round_payload. This describes
    /// size arithmetic, not available memory or a returning allocation.
    pub fn payload_bytes(self, requested: u64) -> Option<u64> {
        if let Some(bytes) = self.fixed_bytes { return Some(bytes as u64); }
        if requested > i64::MAX as u64 { return None; }
        let word = bytes_layout::block::HEADER_BYTES as u64;
        Some((requested.checked_add(word - 1)? & !(word - 1)).max(word))
    }

    /// Structural failure is not an allocation refusal. In particular the
    /// runtime reports an impossible Layout through exit 73 too; an unbounded
    /// resource policy must retain this branch.
    pub fn request_layout(self, requested: i64) -> RuntimeAllocationRequest {
        let payload = match self.fixed_bytes {
            Some(bytes) => bytes as u64,
            None if requested < 0 => return RuntimeAllocationRequest::InvalidSize,
            None => match self.payload_bytes(requested as u64) {
                Some(payload) => payload,
                None => return RuntimeAllocationRequest::ImpossibleLayout,
            },
        };
        let prefix = bytes_layout::block::HEADER_BYTES * if self.escaped { 2 } else { 1 };
        let Some(total) = usize::try_from(payload).ok().and_then(|bytes| bytes.checked_add(prefix)) else {
            return RuntimeAllocationRequest::ImpossibleLayout;
        };
        if std::alloc::Layout::from_size_align(total, bytes_layout::block::HEADER_BYTES).is_err() {
            return RuntimeAllocationRequest::ImpossibleLayout;
        }
        RuntimeAllocationRequest::Representable { payload, total: total as u64 }
    }

    pub fn header_word(self, arena: bool, kind: u64, field: u64) -> Option<u64> {
        use bytes_layout::block as b;
        match self.fixed_kind {
            Some(fixed) if kind != u64::from(fixed) => return None,
            None if kind != u64::from(b::KIND_CLOSURE) && kind != u64::from(b::KIND_DICT) => return None,
            _ => {}
        }
        let field = field as u32; // The actual C ABI truncates this operand.
        if !self.escaped && b::shape_escaped(field) { return None; }
        let layout = if self.escaped { b::ESCAPED_FIELD } else { field };
        Some(b::header(if arena { b::RC_IMMORTAL } else { b::RC_FRESH }, kind as u8, layout))
    }
}

/// One producer-owned Source counterpart of the frozen runtime's header and
/// round_payload functions, audited against their actual bodies. It is not a
/// claim that Source calls a Rust const fn, nor a consumer-owned second packer.
pub fn cinch_allocator_declarations() -> String {
    use std::fmt::Write;
    use bytes_layout::block as b;
    let mut source = format!(r#"
  import data/machine (bit-and-u64, bit-or-u64, wrapping-shl-u64, wrapping-shr-u64, wrapping-u64-to-u32, wrapping-i64-to-u64, u32-to-nat)
  import data/nat (rem, div, to-i64)

  -- Pure formatting metadata is also available for logical/cross-target emission.
  export runtime-header-word, runtime-header-format
  runtime-header-word: U64 -> U64 -> U64 -> U64
  runtime-header-word rc kind layout =
    bit-or-u64 (bit-or-u64 (bit-and-u64 rc {rc_mask}) (wrapping-shl-u64 (bit-and-u64 kind {kind_mask}) {kind_shift})) (wrapping-shl-u64 (bit-and-u64 layout {layout_mask}) {layout_shift})
  runtime-header-format: Nat -> Nat -> Nat -> Nat
  runtime-header-format rc kind layout =
    let r = rem rc {rc_modulus} in
    let k = rem kind {kind_modulus} in
    let l = rem layout {layout_modulus} in
    let word = runtime-header-word (wrapping-i64-to-u64 (to-i64 r)) (wrapping-i64-to-u64 (to-i64 k)) (wrapping-i64-to-u64 (to-i64 l)) in
    runtime-u64-word-to-nat word
  runtime-u64-word-to-nat: U64 -> Nat
  runtime-u64-word-to-nat word = u32-to-nat (wrapping-u64-to-u32 word) + (u32-to-nat (wrapping-u64-to-u32 (wrapping-shr-u64 word 32))) * 4294967296
"#,
        rc_mask=(1u64<<b::RC_BITS)-1, kind_mask=(1u64<<b::KIND_BITS)-1,
        layout_mask=(1u64<<b::LAYOUT_BITS)-1, kind_shift=b::KIND_SHIFT,
        layout_shift=b::LAYOUT_SHIFT, rc_modulus=1u64<<b::RC_BITS,
        kind_modulus=1u64<<b::KIND_BITS, layout_modulus=1u64<<b::LAYOUT_BITS);
    for (name, value) in [
        ("immortal-rc", b::RC_IMMORTAL), ("fresh-rc", b::RC_FRESH),
        ("frame-rc", b::RC_FRAME), ("frame-released-rc", b::RC_FRAME_RELEASED),
    ] {
        writeln!(source, "\n  export runtime-header-{name}\n  runtime-header-{name}: Nat\n  runtime-header-{name} = {value}").expect("String write");
    }
    source.push_str("\n  export RuntimeAllocatorDescriptor, runtime-builtin-cabi-leaf-allocator\n  data RuntimeAllocatorDescriptor\n    | ActualRuntimeAllocatorDescriptor: RuntimeCAbiOperation -> RuntimeAllocatorDescriptor\n  runtime-builtin-cabi-leaf-allocator: RuntimeBuiltinCAbiLeaf -> Option RuntimeAllocatorDescriptor\n  runtime-builtin-cabi-leaf-allocator leaf = case runtime-builtin-cabi-leaf-operation leaf of\n");
    for op in CABI_OPERATIONS.iter().filter(|op| op.descriptor().allocator.is_some()) {
        writeln!(source, "    {} -> Some (ActualRuntimeAllocatorDescriptor {})", op.source_constructor(), op.source_constructor()).expect("String write");
    }
    source.push_str("    other -> None\n\n  runtime-allocator-operation: RuntimeAllocatorDescriptor -> RuntimeCAbiOperation\n  runtime-allocator-operation descriptor = case descriptor of\n    ActualRuntimeAllocatorDescriptor operation -> operation\n");
    for (name, ty) in [
        ("fixed-bytes", "Option Nat"), ("fixed-kind", "Option Nat"),
        ("uses-escape-descriptor", "Bool"), ("extra-word-distance", "Option Nat"),
        ("inline-field-runtime-checked", "Bool"),
    ] {
        writeln!(source, "\n  export runtime-allocator-{name}\n  runtime-allocator-{name}: RuntimeAllocatorDescriptor -> {ty}\n  runtime-allocator-{name} descriptor = case runtime-allocator-operation descriptor of").expect("String write");
        for op in CABI_OPERATIONS {
            let Some(a) = op.descriptor().allocator else { continue };
            let value = match name {
                "fixed-bytes" => a.fixed_bytes.map(|n| format!("Some {n}")).unwrap_or("None".into()),
                "fixed-kind" => a.fixed_kind.map(|n| format!("Some {n}")).unwrap_or("None".into()),
                "extra-word-distance" if a.escaped => format!("Some {}", 2*b::HEADER_BYTES),
                "extra-word-distance" => "None".into(),
                "uses-escape-descriptor" => if a.escaped { "True" } else { "False" }.into(),
                "inline-field-runtime-checked" => if a.fixed_bytes.is_none() && !a.escaped { "True" } else { "False" }.into(),
                _ => unreachable!("closed accessor"),
            };
            writeln!(source, "    {} -> {value}", op.source_constructor()).expect("String write");
        }
        writeln!(source, "    other -> {}", if ty == "Bool" { "False" } else { "None" }).expect("String write");
    }
    for (name, value) in [
        ("payload-align", b::HEADER_BYTES as u64), ("header-word-distance", b::HEADER_BYTES as u64),
        ("header-word-bytes", b::HEADER_BYTES as u64), ("fresh-rc", b::RC_FRESH as u64),
        ("arena-rc", b::RC_IMMORTAL as u64), ("descriptor-tag-word", b::DESC_TAG_WORD as u64),
        ("descriptor-words-word", b::DESC_WORDS_WORD as u64), ("descriptor-mask-word", b::DESC_MASK_WORD as u64),
    ] {
        writeln!(source, "\n  export runtime-allocator-{name}\n  runtime-allocator-{name}: RuntimeAllocatorDescriptor -> Nat\n  runtime-allocator-{name} _ = {value}").expect("String write");
    }
    for (name, value) in [("arena-eligible", "True"), ("payload-zero-initialized", "False"), ("may-not-return", "True")] {
        writeln!(source, "\n  export runtime-allocator-{name}\n  runtime-allocator-{name}: RuntimeAllocatorDescriptor -> Bool\n  runtime-allocator-{name} _ = {value}").expect("String write");
    }
    source.push_str("\n  runtime-allocator-kind-valid: RuntimeAllocatorDescriptor -> U64 -> Bool\n  runtime-allocator-kind-valid descriptor kind = case runtime-allocator-operation descriptor of\n");
    for op in CABI_OPERATIONS {
        let Some(a) = op.descriptor().allocator else { continue };
        let condition = match a.fixed_kind {
            Some(k) => format!("kind == {k}"),
            None => format!("kind == {} || kind == {}", b::KIND_CLOSURE, b::KIND_DICT),
        };
        writeln!(source, "    {} -> {condition}", op.source_constructor()).expect("String write");
    }
    source.push_str("    other -> False\n");
    writeln!(source, r#"
  export runtime-allocator-payload-bytes
  runtime-allocator-payload-bytes: RuntimeAllocatorDescriptor -> Nat -> Option Nat
  runtime-allocator-payload-bytes descriptor requested = case runtime-allocator-fixed-bytes descriptor of
    Some fixed -> Some fixed
    None -> if requested > {max_request} then None else
      Some (if requested == 0 then {word} else (div (requested + {round_add}) {word}) * {word})

  -- Both branches describe initialization only. Actual caller journal selects
  -- heap or arena; neither this function nor the descriptor proves that choice.
  runtime-allocator-header-word: RuntimeAllocatorDescriptor -> Bool -> U64 -> U64 -> Option U64
  runtime-allocator-header-word descriptor arena kind field =
    if not (runtime-allocator-kind-valid descriptor kind) then None else
    let actual = bit-and-u64 field {u32_mask} in
    if not (runtime-allocator-uses-escape-descriptor descriptor) && bit-and-u64 actual {tag_mask} == {escaped} then None else
    let layout = if runtime-allocator-uses-escape-descriptor descriptor then {escaped_field} else actual in
    Some (runtime-header-word (if arena then {arena_rc} else {fresh_rc}) kind layout)
  export runtime-allocator-fresh-header-word, runtime-allocator-arena-header-word
  runtime-allocator-fresh-header-word: RuntimeAllocatorDescriptor -> U64 -> U64 -> Option U64
  runtime-allocator-fresh-header-word descriptor kind field = runtime-allocator-header-word descriptor False kind field
  runtime-allocator-arena-header-word: RuntimeAllocatorDescriptor -> U64 -> U64 -> Option U64
  runtime-allocator-arena-header-word descriptor kind field = runtime-allocator-header-word descriptor True kind field
"#, max_request=i64::MAX, word=b::HEADER_BYTES, round_add=b::HEADER_BYTES-1,
        u32_mask=u32::MAX, tag_mask=b::SHAPE_TAG_MASK, escaped=b::SHAPE_ESCAPED,
        escaped_field=b::ESCAPED_FIELD, arena_rc=b::RC_IMMORTAL, fresh_rc=b::RC_FRESH).expect("String write");
    source
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeAllocationRequest {
    InvalidSize,
    ImpossibleLayout,
    Representable { payload: u64, total: u64 },
}

/// One audited compiler TCB counterpart of rc.rs's actual direct and
/// heap-child branches, not a second Source wrapper model or a permission.
/// The semantic source identity includes the complete frozen rc.rs body.
#[derive(Clone, Copy, Debug)]
pub struct RuntimeRcDescriptor { pub entry: RuntimeRcEntry }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeRcEntry { DirectDup, DirectDrop, DropSlow, FrameRelease, DupMt, DropMt, Free }
pub const RC_ENTRIES: &[RuntimeRcEntry] = &[
    RuntimeRcEntry::DirectDup, RuntimeRcEntry::DirectDrop, RuntimeRcEntry::DropSlow,
    RuntimeRcEntry::FrameRelease, RuntimeRcEntry::DupMt, RuntimeRcEntry::DropMt, RuntimeRcEntry::Free,
];
#[derive(Clone, Copy, Debug)]
pub enum RuntimeRcWordContract { NullableTagged, LiveTagged, FrameTagged, NegativeTagged, DetachedUntagged }
pub const RC_WORD_CONTRACTS: &[RuntimeRcWordContract] = &[
    RuntimeRcWordContract::NullableTagged, RuntimeRcWordContract::LiveTagged,
    RuntimeRcWordContract::FrameTagged, RuntimeRcWordContract::NegativeTagged,
    RuntimeRcWordContract::DetachedUntagged,
];
impl RuntimeRcWordContract {
    pub const fn source_constructor(self) -> &'static str { match self {
        Self::NullableTagged => "RuntimeRcNullableTaggedWord",
        Self::LiveTagged => "RuntimeRcLiveTaggedWord",
        Self::FrameTagged => "RuntimeRcFrameTaggedWord",
        Self::NegativeTagged => "RuntimeRcNegativeTaggedWord",
        Self::DetachedUntagged => "RuntimeRcDetachedUntaggedWord",
    } }
}
impl RuntimeRcEntry {
    pub const fn source_constructor(self) -> &'static str { match self {
        Self::DirectDup => "RuntimeRcDirectDup", Self::DirectDrop => "RuntimeRcDirectDrop",
        Self::DropSlow => "RuntimeRcDropSlow", Self::FrameRelease => "RuntimeRcFrameRelease",
        Self::DupMt => "RuntimeRcDupMt", Self::DropMt => "RuntimeRcDropMt", Self::Free => "RuntimeRcFree",
    } }
    pub const fn word_contract(self) -> RuntimeRcWordContract { match self {
        Self::DirectDup | Self::DirectDrop => RuntimeRcWordContract::NullableTagged,
        Self::DropSlow => RuntimeRcWordContract::LiveTagged,
        Self::FrameRelease => RuntimeRcWordContract::FrameTagged,
        Self::DupMt | Self::DropMt => RuntimeRcWordContract::NegativeTagged,
        Self::Free => RuntimeRcWordContract::DetachedUntagged,
    } }
    pub const fn pointer_tag_mask(self) -> u64 { if matches!(self, Self::Free) { 0 } else { RC_POINTER_TAG_MASK } }
    pub const fn releases_graph(self) -> bool { matches!(self, Self::DirectDrop | Self::DropSlow | Self::DropMt) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeRcAction {
    Ignore, IncrementLocal, DecrementLocal, ReleaseHeap, ReleaseFrameOnce,
    IncrementAtomic, DecrementAtomic, DefinedFault, UnsafePrecondition, ReleaseDetachedStorage,
}
impl RuntimeRcAction {
    pub const fn source_constructor(self) -> &'static str { match self {
        Self::Ignore => "RuntimeRcIgnore",
        Self::IncrementLocal => "RuntimeRcIncrementLocal",
        Self::DecrementLocal => "RuntimeRcDecrementLocal",
        Self::ReleaseHeap => "RuntimeRcReleaseHeap",
        Self::ReleaseFrameOnce => "RuntimeRcReleaseFrameOnce",
        Self::IncrementAtomic => "RuntimeRcIncrementAtomic",
        Self::DecrementAtomic => "RuntimeRcDecrementAtomic",
        Self::DefinedFault => "RuntimeRcDefinedFault",
        Self::UnsafePrecondition => "RuntimeRcUnsafePrecondition",
        Self::ReleaseDetachedStorage => "RuntimeRcReleaseDetachedStorage",
    } }
}
pub const RC_ACTIONS: &[RuntimeRcAction] = &[
    RuntimeRcAction::Ignore, RuntimeRcAction::IncrementLocal, RuntimeRcAction::DecrementLocal,
    RuntimeRcAction::ReleaseHeap, RuntimeRcAction::ReleaseFrameOnce,
    RuntimeRcAction::IncrementAtomic, RuntimeRcAction::DecrementAtomic,
    RuntimeRcAction::DefinedFault, RuntimeRcAction::UnsafePrecondition, RuntimeRcAction::ReleaseDetachedStorage,
];

#[derive(Clone, Copy)]
enum RcCountPredicate { Equal(i64), Greater(i64), Less(i64), Otherwise }
struct RcRule { count: RcCountPredicate, action: RuntimeRcAction }

impl RuntimeRcDescriptor {
    fn rules(self, heap_child: bool, debug: bool) -> Option<&'static [RcRule]> {
        use bytes_layout::block as b;
        use RcCountPredicate::{Equal, Greater, Less, Otherwise};
        use RuntimeRcAction::*;
        const DUP: &[RcRule] = &[
            RcRule { count: Equal(b::RC_IMMORTAL), action: Ignore },
            RcRule { count: Equal(b::RC_FRAME), action: Ignore },
            RcRule { count: Equal(b::RC_FRAME_RELEASED), action: Ignore },
            RcRule { count: Greater(0), action: IncrementLocal },
            RcRule { count: Otherwise, action: IncrementAtomic },
        ];
        const DROP: &[RcRule] = &[
            RcRule { count: Equal(b::RC_IMMORTAL), action: Ignore },
            RcRule { count: Equal(b::RC_FRAME_RELEASED), action: Ignore },
            RcRule { count: Equal(b::RC_FRAME), action: ReleaseFrameOnce },
            RcRule { count: Equal(b::RC_FRESH), action: ReleaseHeap },
            RcRule { count: Greater(b::RC_FRESH), action: DecrementLocal },
            RcRule { count: Otherwise, action: DecrementAtomic },
        ];
        // release_graph skips frame children; frame/arena release_children
        // instead calls direct cinch_drop on each child. Do not conflate them.
        const HEAP_CHILD: &[RcRule] = &[
            RcRule { count: Equal(b::RC_IMMORTAL), action: Ignore },
            RcRule { count: Equal(b::RC_FRAME), action: Ignore },
            RcRule { count: Equal(b::RC_FRAME_RELEASED), action: Ignore },
            RcRule { count: Equal(b::RC_FRESH), action: ReleaseHeap },
            RcRule { count: Greater(b::RC_FRESH), action: DecrementLocal },
            RcRule { count: Otherwise, action: DecrementAtomic },
        ];
        const SLOW: &[RcRule] = &[
            RcRule { count: Equal(b::RC_FRAME), action: ReleaseFrameOnce },
            RcRule { count: Equal(b::RC_FRAME_RELEASED), action: Ignore },
            RcRule { count: Equal(b::RC_FRESH), action: ReleaseHeap },
            RcRule { count: Otherwise, action: DefinedFault },
        ];
        const SLOW_DEBUG: &[RcRule] = &[
            RcRule { count: Equal(b::RC_FRESH), action: ReleaseHeap },
            RcRule { count: Otherwise, action: DefinedFault },
        ];
        const FRAME: &[RcRule] = &[
            RcRule { count: Equal(b::RC_FRAME_RELEASED), action: Ignore },
            RcRule { count: Equal(b::RC_FRAME), action: ReleaseFrameOnce },
            RcRule { count: Otherwise, action: UnsafePrecondition },
        ];
        const FRAME_DEBUG: &[RcRule] = &[
            RcRule { count: Equal(b::RC_FRAME_RELEASED), action: Ignore },
            RcRule { count: Equal(b::RC_FRAME), action: ReleaseFrameOnce },
            RcRule { count: Otherwise, action: DefinedFault },
        ];
        const DUP_MT: &[RcRule] = &[
            RcRule { count: Less(0), action: IncrementAtomic },
            RcRule { count: Otherwise, action: UnsafePrecondition },
        ];
        const DUP_MT_DEBUG: &[RcRule] = &[
            RcRule { count: Less(0), action: IncrementAtomic },
            RcRule { count: Otherwise, action: DefinedFault },
        ];
        const DROP_MT: &[RcRule] = &[
            RcRule { count: Less(0), action: DecrementAtomic },
            RcRule { count: Otherwise, action: UnsafePrecondition },
        ];
        const DROP_MT_DEBUG: &[RcRule] = &[
            RcRule { count: Less(0), action: DecrementAtomic },
            RcRule { count: Otherwise, action: DefinedFault },
        ];
        const FREE: &[RcRule] = &[
            RcRule { count: Equal(b::RC_IMMORTAL), action: Ignore },
            RcRule { count: Equal(b::RC_FRAME), action: Ignore },
            RcRule { count: Equal(b::RC_FRAME_RELEASED), action: Ignore },
            RcRule { count: Otherwise, action: ReleaseDetachedStorage },
        ];
        if heap_child { return self.entry.releases_graph().then_some(HEAP_CHILD); }
        Some(match self.entry {
            RuntimeRcEntry::DirectDup => DUP, RuntimeRcEntry::DirectDrop => DROP,
            RuntimeRcEntry::DropSlow => if debug { SLOW_DEBUG } else { SLOW },
            RuntimeRcEntry::FrameRelease => if debug { FRAME_DEBUG } else { FRAME },
            RuntimeRcEntry::DupMt => if debug { DUP_MT_DEBUG } else { DUP_MT },
            RuntimeRcEntry::DropMt => if debug { DROP_MT_DEBUG } else { DROP_MT },
            RuntimeRcEntry::Free => FREE,
        })
    }

    pub fn action(self, count: i64, heap_child: bool, debug: bool) -> Option<RuntimeRcAction> {
        use bytes_layout::block as b;
        if !(b::RC_MIN..=b::RC_MAX).contains(&count) { return None; }
        self.rules(heap_child, debug)?.iter().find_map(|rule| {
            let applies = match rule.count {
                RcCountPredicate::Equal(n) => count == n,
                RcCountPredicate::Greater(n) => count > n,
                RcCountPredicate::Less(n) => count < n,
                RcCountPredicate::Otherwise => true,
            };
            applies.then_some(rule.action)
        })
    }
}

/// Private runtime constants cannot be included with their whole module.
/// This is explicitly an audited compiler counterpart of rc.rs:139, not a
/// claim that the private Rust definition is shared. Only candidate decoding
/// is described; an even/aligned word never establishes a live block.
pub const RC_POINTER_TAG_MASK: u64 = 6;

pub fn cinch_rc_declarations() -> String {
    use std::fmt::Write;
    use bytes_layout::block as b;
    let mut source = String::from("\n  import data/list (nth, drop, length-nat)\n  import data/nat (from-i64)\n\n  -- Metadata only: current header, lifetime/generation, custody, storage and\n  -- every scanned descriptor/payload byte require the same-world journal.\n  export RuntimeRcDescriptor, runtime-builtin-cabi-leaf-rc\n  data RuntimeRcDescriptor\n    | ActualRuntimeRcDescriptor: RuntimeRcEntry -> RuntimeRcDescriptor\n  runtime-builtin-cabi-leaf-rc: RuntimeBuiltinCAbiLeaf -> Option RuntimeRcDescriptor\n  runtime-builtin-cabi-leaf-rc leaf = case runtime-builtin-cabi-leaf-operation leaf of\n");
    for op in CABI_OPERATIONS {
        let Some(rc) = op.descriptor().rc else { continue };
        writeln!(source, "    {} -> Some (ActualRuntimeRcDescriptor {})", op.source_constructor(), rc.entry.source_constructor()).expect("String write");
    }
    source.push_str("    other -> None\n  export runtime-rc-entry\n  runtime-rc-entry: RuntimeRcDescriptor -> RuntimeRcEntry\n  runtime-rc-entry descriptor = case descriptor of\n    ActualRuntimeRcDescriptor entry -> entry\n\n  export RuntimeRcAction");
    for action in RC_ACTIONS { write!(source, ", {}", action.source_constructor()).expect("String write"); }
    source.push_str("\n  data RuntimeRcAction\n");
    for action in RC_ACTIONS {
        writeln!(source, "    | {}: RuntimeRcAction", action.source_constructor()).expect("String write");
    }
    fn enumeration(source: &mut String, name: &str,
        constructors: impl Iterator<Item = &'static str> + Clone) {
        write!(source, "\n  export {name}").expect("String write");
        for constructor in constructors.clone() { write!(source, ", {constructor}").expect("String write"); }
        writeln!(source, "\n  data {name}").expect("String write");
        for constructor in constructors { writeln!(source, "    | {constructor}: {name}").expect("String write"); }
    }
    enumeration(&mut source, "RuntimeRcEntry", RC_ENTRIES.iter().map(|entry| entry.source_constructor()));
    enumeration(&mut source, "RuntimeRcWordContract", RC_WORD_CONTRACTS.iter().map(|contract| contract.source_constructor()));
    for (name, ty) in [
        ("word-contract", "RuntimeRcWordContract"),
        ("pointer-tag-mask", "Nat"), ("requires-detached-children", "Bool"),
    ] {
        writeln!(source, "\n  export runtime-rc-{name}\n  runtime-rc-{name}: RuntimeRcDescriptor -> {ty}\n  runtime-rc-{name} descriptor = case runtime-rc-entry descriptor of").expect("String write");
        for entry in RC_ENTRIES {
            let value = match name {
                "word-contract" => entry.word_contract().source_constructor().into(),
                "pointer-tag-mask" => entry.pointer_tag_mask().to_string(),
                _ => if *entry == RuntimeRcEntry::Free { "True" } else { "False" }.into(),
            };
            writeln!(source, "    {} -> {value}", entry.source_constructor()).expect("String write");
        }
    }
    for (name, value) in [
        ("count-bits", b::RC_BITS as u64), ("count-byte-offset", (b::RC_SHIFT / 8) as u64),
        ("count-mask", (1u64 << b::RC_BITS) - 1), ("count-shift", b::RC_SHIFT as u64),
        ("count-field-max", b::RC_MAX as u64), ("frame", b::RC_FRAME as u64),
        ("frame-released", b::RC_FRAME_RELEASED as u64),
        ("local-live-count-max", (b::RC_FRAME_RELEASED - 1) as u64),
        ("shared-magnitude-max", b::RC_MIN.unsigned_abs()),
        ("immediate-mask", nat_word_format::IMMEDIATE_MASK), ("immediate-tag", nat_word_format::IMMEDIATE_TAG),
        ("null-word", 0), ("header-word-bytes", b::HEADER_BYTES as u64),
        ("closure-prefix-words", b::CLOSURE_PREFIX_WORDS), ("closure-filled-word", b::CLOSURE_FILLED_WORD),
        ("dictionary-prefix-words", b::DICT_PREFIX_WORDS),
        ("descriptor-tag-word", b::DESC_TAG_WORD as u64), ("descriptor-words-word", b::DESC_WORDS_WORD as u64),
        ("descriptor-mask-word", b::DESC_MASK_WORD as u64),
    ] {
        writeln!(source, "\n  export runtime-rc-{name}\n  runtime-rc-{name}: RuntimeRcDescriptor -> Nat\n  runtime-rc-{name} _ = {value}").expect("String write");
    }
    writeln!(source, "\n  export runtime-rc-count-field-min\n  runtime-rc-count-field-min: RuntimeRcDescriptor -> Int\n  runtime-rc-count-field-min _ = ({})", b::RC_MIN).expect("String write");
    for (name, value) in [
        ("direct-ignores-reclaim-flag", true), ("local-increment-runtime-checked", false),
        ("atomic-increment-runtime-checked", false),
        ("frame-mark-before-children", true), ("children-before-free", true),
        ("reverse-counted-slots", true),
    ] {
        writeln!(source, "\n  export runtime-rc-{name}\n  runtime-rc-{name}: RuntimeRcDescriptor -> Bool\n  runtime-rc-{name} _ = {}", if value { "True" } else { "False" }).expect("String write");
    }
    source.push_str("\n  export runtime-rc-direct-action\n  runtime-rc-direct-action: RuntimeRcDescriptor -> Bool -> Int -> Option RuntimeRcAction\n  runtime-rc-direct-action descriptor debug count = if debug then runtime-rc-direct-action-debug descriptor count else runtime-rc-direct-action-normal descriptor count\n");
    for (name, heap_child, debug) in [
        ("direct-action-normal", false, false), ("direct-action-debug", false, true),
        ("heap-child-action", true, false),
    ] {
        if heap_child { source.push_str("\n  export runtime-rc-heap-child-action\n"); }
        writeln!(source, "\n  runtime-rc-{name}: RuntimeRcDescriptor -> Int -> Option RuntimeRcAction\n  runtime-rc-{name} descriptor count =\n    if count < ({}) || count > {} then None else\n    case runtime-rc-entry descriptor of", b::RC_MIN, b::RC_MAX).expect("String write");
        for entry in RC_ENTRIES {
            let rc = RuntimeRcDescriptor { entry: *entry };
            writeln!(source, "      {} ->", entry.source_constructor()).expect("String write");
            let Some(rules) = rc.rules(heap_child, debug) else { source.push_str("        None\n"); continue };
            for rule in rules {
                match rule.count {
                    RcCountPredicate::Equal(n) => writeln!(source, "        if count == ({n}) then Some {} else", rule.action.source_constructor()),
                    RcCountPredicate::Greater(n) => writeln!(source, "        if count > ({n}) then Some {} else", rule.action.source_constructor()),
                    RcCountPredicate::Less(n) => writeln!(source, "        if count < ({n}) then Some {} else", rule.action.source_constructor()),
                    RcCountPredicate::Otherwise => writeln!(source, "        Some {}", rule.action.source_constructor()),
                }.expect("String write");
            }
        }
    }
    writeln!(source, r#"
  export RuntimeAllocationRequest, RuntimeAllocationInvalidSize, RuntimeAllocationImpossibleLayout, RuntimeAllocationRepresentable
  data RuntimeAllocationRequest
    | RuntimeAllocationInvalidSize: RuntimeAllocationRequest
    | RuntimeAllocationImpossibleLayout: RuntimeAllocationRequest
    | RuntimeAllocationRepresentable: Nat -> Nat -> RuntimeAllocationRequest
  export runtime-allocator-request-layout
  runtime-allocator-request-layout: RuntimeAllocatorDescriptor -> I64 -> RuntimeAllocationRequest
  runtime-allocator-request-layout descriptor requested = case runtime-allocator-fixed-bytes descriptor of
    Some fixed -> runtime-allocator-representable-layout descriptor fixed
    None -> if requested < 0 then RuntimeAllocationInvalidSize else
      case runtime-allocator-payload-bytes descriptor (from-i64 requested) of
        None -> RuntimeAllocationImpossibleLayout
        Some payload -> runtime-allocator-representable-layout descriptor payload
  runtime-allocator-representable-layout: RuntimeAllocatorDescriptor -> Nat -> RuntimeAllocationRequest
  runtime-allocator-representable-layout descriptor payload =
    let prefix = if runtime-allocator-uses-escape-descriptor descriptor then {escape_prefix} else {word} in
    if payload + prefix > {layout_max} then RuntimeAllocationImpossibleLayout else
    RuntimeAllocationRepresentable payload (payload + prefix)
"#, escape_prefix=2*b::HEADER_BYTES, word=b::HEADER_BYTES,
        layout_max=(isize::MAX as usize / b::HEADER_BYTES)*b::HEADER_BYTES).expect("String write");
    source.push_str(&cinch_rc_scan_declarations());
    source
}

/// Audited Source counterpart of the actual shaped Scan::of, not a consumer
/// packer. Fixed scans are deliberately restricted to the required native
/// Bytes/Nat/Int leaves; arrays and Rust-owned mutable boxes are unsupported.
fn cinch_rc_scan_declarations() -> String {
    use bytes_layout::block as b;
    format!(r#"
  export RuntimeRcChildRole, RuntimeRcPlainChild, RuntimeRcTaggedChild
  data RuntimeRcChildRole
    | RuntimeRcPlainChild: RuntimeRcChildRole
    | RuntimeRcTaggedChild: RuntimeRcChildRole
  export RuntimeRcReleaseStorage, RuntimeRcReleaseShapedStorage, RuntimeRcReleaseBytesStorage, RuntimeRcReleaseNatStorage, RuntimeRcReleaseIntStorage
  data RuntimeRcReleaseStorage
    | RuntimeRcReleaseShapedStorage: RuntimeRcReleaseStorage
    | RuntimeRcReleaseBytesStorage: RuntimeRcReleaseStorage
    | RuntimeRcReleaseNatStorage: RuntimeRcReleaseStorage
    | RuntimeRcReleaseIntStorage: RuntimeRcReleaseStorage
  export RuntimeRcScanPlan, runtime-rc-scan-plan, runtime-rc-scan-children, runtime-rc-scan-release-storage
  data RuntimeRcScanPlan
    | ActualRuntimeRcScanPlan: Nat -> Nat -> List Nat -> Bool -> RuntimeRcReleaseStorage -> RuntimeRcScanPlan
  runtime-rc-pow2: Nat -> Nat
  runtime-rc-pow2 exponent = if exponent == 0 then 1 else 2 * runtime-rc-pow2 (exponent - 1)
  runtime-rc-mask-words: Nat -> Nat
  runtime-rc-mask-words mask = if mask == 0 then 0 else 1 + runtime-rc-mask-words (div mask 2)
  runtime-rc-words-valid: List Nat -> Bool
  runtime-rc-words-valid words = case words of
    Nil -> True
    Cons word rest -> word <= {u64_max} && runtime-rc-words-valid rest
  data RuntimeShapeFormat
    | ActualRuntimeShapeFormat: Nat -> Nat -> Nat -> Nat -> List Nat -> Bool -> RuntimeShapeFormat
  runtime-shape-format: Nat -> Nat -> Nat -> List Nat -> Option RuntimeShapeFormat
  runtime-shape-format kind field payload-bytes escape-words =
    if payload-bytes == 0 || rem payload-bytes {word} /= 0 || payload-bytes > {layout_max} || field > {layout_mask} then None else
    if kind /= {ctor} && kind /= {closure} && kind /= {dict} then None else
    let payload-words = div payload-bytes {word} in
    let prefix = if kind == {closure} then {closure_prefix} else if kind == {dict} then {dict_prefix} else 0 in
    if prefix > payload-words then None else
    if rem field {tag_modulus} == {escaped} then
      if not (runtime-rc-words-valid escape-words) then None else
      case nth {desc_words_word} escape-words of
        None -> None
        Some described ->
          if length-nat escape-words < {desc_mask_word} + div (described + {mask_round}) {mask_bits} then None else
          Some (ActualRuntimeShapeFormat prefix payload-words described 0 (drop {desc_mask_word} escape-words) True)
    else
      let mask = (div field {tag_modulus}) * runtime-rc-pow2 prefix in
      let limit = runtime-rc-pow2 (if payload-words < {mask_bits} then payload-words else {mask_bits}) in
      if limit == 0 then None else
      if payload-words < {mask_bits} && div mask limit /= 0 then None else
      Some (ActualRuntimeShapeFormat prefix payload-words payload-words mask Nil False)
  runtime-rc-scan-plan: RuntimeRcDescriptor -> Nat -> Nat -> Nat -> List Nat -> Nat -> Option RuntimeRcScanPlan
  runtime-rc-scan-plan descriptor kind field payload-bytes escape-words saved-count =
    if kind == {ctor} || kind == {closure} || kind == {dict} then
      case runtime-shape-format kind field payload-bytes escape-words of
        None -> None
        Some (ActualRuntimeShapeFormat prefix payload-words described mask masks escaped) ->
          let words = if kind == {closure} then prefix + saved-count else described in
          if words > payload-words || words > described then None else
          let counted-bound = runtime-rc-mask-words mask in
          Some (ActualRuntimeRcScanPlan (if escaped then words else if words > counted-bound then counted-bound else words) mask masks escaped RuntimeRcReleaseShapedStorage)
    else if payload-bytes == 0 || rem payload-bytes {word} /= 0 || payload-bytes > {layout_max} || field > {layout_mask} then None else
    let payload-words = div payload-bytes {word} in
    if field == {layout_big} || field /= payload-words then None else
    if kind == {bytes} then Some (ActualRuntimeRcScanPlan 0 0 Nil False RuntimeRcReleaseBytesStorage) else
    if kind == {nat} then Some (ActualRuntimeRcScanPlan 0 0 Nil False RuntimeRcReleaseNatStorage) else
    if kind == {int} then Some (ActualRuntimeRcScanPlan 0 0 Nil False RuntimeRcReleaseIntStorage) else None
  runtime-rc-scan-release-storage: RuntimeRcScanPlan -> RuntimeRcReleaseStorage
  runtime-rc-scan-release-storage plan = case plan of
    ActualRuntimeRcScanPlan words mask escape-words escaped storage -> storage
  runtime-rc-scan-children: RuntimeRcScanPlan -> Option (List (Nat, RuntimeRcChildRole))
  runtime-rc-scan-children plan = case plan of
    ActualRuntimeRcScanPlan words mask escape-words escaped storage -> runtime-rc-scan-below words mask escape-words escaped
  runtime-rc-scan-below: Nat -> Nat -> List Nat -> Bool -> Option (List (Nat, RuntimeRcChildRole))
  runtime-rc-scan-below below mask escape-words escaped =
    if below == 0 then Some Nil else
    let slot = below - 1 in
    let code = if escaped then nth (div slot {mask_bits}) escape-words else Some mask in
    case code of
      None -> None
      Some bits ->
        -- Inline plans are bounded to one mask word; both forms use its bit index.
        let bit = rem slot {mask_bits} in
        let divisor = runtime-rc-pow2 bit in
        if divisor == 0 then None else
        case runtime-rc-scan-below slot mask escape-words escaped of
          None -> None
          Some rest ->
            if rem (div bits divisor) 2 == 0 then Some rest else
            Some (Cons (slot * {word}, RuntimeRcTaggedChild) rest)

  export RuntimeAllocatorShapeStatus, RuntimeAllocatorCheckedShapeFault, RuntimeAllocatorUnsafeShapeMismatch, RuntimeAllocatorShapeCompatible
  data RuntimeAllocatorShapeStatus
    | RuntimeAllocatorCheckedShapeFault: RuntimeAllocatorShapeStatus
    | RuntimeAllocatorUnsafeShapeMismatch: RuntimeAllocatorShapeStatus
    | RuntimeAllocatorShapeCompatible: RuntimeAllocatorShapeStatus
  export runtime-allocator-checked-shape-fault
  runtime-allocator-checked-shape-fault: RuntimeAllocatorDescriptor -> U64 -> U64 -> Bool
  runtime-allocator-checked-shape-fault descriptor kind field =
    let bad-kind = case runtime-allocator-fixed-kind descriptor of
          None -> not (runtime-allocator-kind-valid descriptor kind)
          Some fixed -> False in
    bad-kind || (runtime-allocator-inline-field-runtime-checked descriptor && bit-and-u64 field {tag_mask} == {escaped})
  export runtime-allocator-shape-status
  runtime-allocator-shape-status: RuntimeAllocatorDescriptor -> Nat -> U64 -> U64 -> List Nat -> RuntimeAllocatorShapeStatus
  runtime-allocator-shape-status descriptor payload-bytes kind field escape-words =
    if runtime-allocator-checked-shape-fault descriptor kind field then RuntimeAllocatorCheckedShapeFault else
    if not (runtime-allocator-kind-valid descriptor kind) then RuntimeAllocatorUnsafeShapeMismatch else
    let fixed-valid = case runtime-allocator-fixed-bytes descriptor of
          None -> True
          Some fixed -> payload-bytes == fixed in
    if not fixed-valid then RuntimeAllocatorUnsafeShapeMismatch else
    case runtime-allocator-representable-layout descriptor payload-bytes of
      RuntimeAllocationRepresentable payload total ->
        let escaped = runtime-allocator-uses-escape-descriptor descriptor in
        let actual-field = if escaped then {escaped} else rem (runtime-u64-word-to-nat field) {layout_modulus} in
        if not escaped && rem actual-field {tag_modulus} == {escaped} then RuntimeAllocatorUnsafeShapeMismatch else
        let actual-kind = runtime-u64-word-to-nat kind in
        case runtime-shape-format actual-kind actual-field payload-bytes escape-words of
          None -> RuntimeAllocatorUnsafeShapeMismatch
          Some (ActualRuntimeShapeFormat prefix payload-words described mask masks is-escaped) ->
            if escaped && actual-kind == {closure} && described < prefix then RuntimeAllocatorUnsafeShapeMismatch else
            if escaped && actual-kind /= {closure} && (if described == 0 then 1 else described) /= payload-words then RuntimeAllocatorUnsafeShapeMismatch else
            RuntimeAllocatorShapeCompatible
      other -> RuntimeAllocatorUnsafeShapeMismatch
"#, u64_max=u64::MAX, word=b::HEADER_BYTES, layout_mask=(1u64<<b::LAYOUT_BITS)-1, layout_big=b::LAYOUT_BIG,
        layout_max=(isize::MAX as usize / b::HEADER_BYTES)*b::HEADER_BYTES,
        ctor=b::KIND_CTOR, closure=b::KIND_CLOSURE, dict=b::KIND_DICT,
        closure_prefix=b::CLOSURE_PREFIX_WORDS, dict_prefix=b::DICT_PREFIX_WORDS,
        tag_modulus=1u64<<b::SHAPE_TAG_BITS, tag_mask=b::SHAPE_TAG_MASK, escaped=b::SHAPE_ESCAPED,
        layout_modulus=1u64<<b::LAYOUT_BITS,
        desc_words_word=b::DESC_WORDS_WORD, desc_mask_word=b::DESC_MASK_WORD,
        mask_round=u64::BITS-1, mask_bits=u64::BITS, bytes=b::KIND_BYTES,
        nat=b::KIND_NAT, int=b::KIND_INT)
}
