// Included in translate_val.rs: primitive semantics extend the SAME checked
// Core evaluator and the SAME chronological DmaMem, never a body interpreter.

#[derive(Clone, Debug)]
struct ByteObject {
    reach: NodeId,
    kind: NodeId,
    metadata_epoch: u64,
    reference: NodeId,
    data: NodeId,
    length: NodeId,
    block_size: NodeId,
    allocation_serial: Option<u64>,
}

fn pod_runtime_abi<'a>(pod: PodContext<'a>) -> Result<crate::runtime_abi::RuntimeAbi<'a>, String> {
    match (pod.source, pod.production) {
        (Some(source), None) => crate::runtime_abi::RuntimeAbi::from_checked_source(source),
        (None, Some(view)) => {
            let artifact = view.source_header().runtime_artifact()
                .ok_or("Bytes producer domain has no actual selected runtime artifact")?;
            crate::runtime_abi::RuntimeAbi::from_selected_runtime(view.profile(), artifact)
        }
        _ => Err("Bytes producer domain requires one actual checked/counting Program authority".into()),
    }
}

fn require_byte_runtime(pod: PodContext<'_>, uf: &mut UfRegistry) -> Result<(), String> {
    if uf.runtime_abi_hash.is_none() {
        let abi = pod_runtime_abi(pod)?;
        uf.runtime_abi_hash = Some(*abi.implementation_hash());
    }
    Ok(())
}

fn observation_requires(g: &mut SemGraph, uf: &mut UfRegistry, reach: NodeId, requirement: NodeId) {
    let invalid = g.not(requirement);
    let fault = g.and(reach, invalid);
    uf.faults.push(fault);
}

fn byte_offset(g: &mut SemGraph, base: NodeId, offset: usize) -> NodeId {
    if offset == 0 { base } else {
        let offset = g.bv_const(64, offset as u128);
        g.bv_add(base, offset)
    }
}

fn byte_fields(g: &mut SemGraph, dma: &DmaMem, uf: &mut UfRegistry, reference: NodeId)
    -> Result<(NodeId, NodeId, NodeId), String> {
    check_physical_task_byte_observation(uf)?;
    use crate::codegen::block;
    if g.ty(reference) != SemTy::Bv(64) { return Err("Bytes reference has the wrong semantic carrier".into()); }
    if dma.induction_arenas.is_empty() {
        if let Some(object) = dma.objects.iter().rev().find(|object| object.reference == reference && object.metadata_epoch == dma.raw_epoch) {
            return Ok((object.kind, object.length, object.data));
        }
    }
    let header_size = g.bv_const(64, block::HEADER_BYTES as u128);
    let header_address = g.bv_sub(reference, header_size);
    let header = dma.load(g, uf, header_address, 64)?;
    let shift = g.bv_const(64, block::KIND_SHIFT as u128);
    let shifted = g.bv_lshr(header, shift);
    let mask = g.bv_const(64, (1u128 << block::KIND_BITS) - 1);
    let kind = g.bv_and(shifted, mask);
    let length_at = byte_offset(g, reference, block::BYTES_LEN_OFFSET);
    let data_at = byte_offset(g, reference, block::BYTES_DATA_OFFSET);
    let length = dma.load(g, uf, length_at, 64)?;
    let data = dma.load(g, uf, data_at, 64)?;
    if !dma.induction_arenas.is_empty() {
        if let Some(object) = dma.objects.iter().rev().find(|object| object.reference == reference && object.metadata_epoch == dma.raw_epoch) {
            // Forward only under a strict observation obligation. The actual
            // private-arena journal was read above; no cached field is a fact.
            let same_kind = g.bv_eq(kind, object.kind);
            let same_length = g.bv_eq(length, object.length);
            let same_data = g.bv_eq(data, object.data);
            let same = g.and(same_kind, same_length);
            let same = g.and(same, same_data);
            let reach = g.bool_const(true);
            observation_requires(g, uf, reach, same);
            return Ok((object.kind, object.length, object.data));
        }
    }
    Ok((kind, length, data))
}

fn byte_kind_valid(g: &mut SemGraph, kind: NodeId, writable: bool) -> NodeId {
    use crate::codegen::block;
    let mut valid = g.bool_const(false);
    for tag in [block::KIND_BYTES, block::KIND_BYTES_STATIC, block::KIND_BYTES_MAPPED, block::KIND_BYTES_VIEW] {
        if writable && tag != block::KIND_BYTES { continue }
        let tag = g.bv_const(64, tag as u128);
        let matches = g.bv_eq(kind, tag);
        valid = g.or(valid, matches);
    }
    valid
}

fn byte_extent_valid(g: &mut SemGraph, data: NodeId, length: NodeId) -> NodeId {
    let zero = g.bv_const(64, 0);
    let max = g.bv_const(64, i64::MAX as u128);
    let representable = g.bv_ule(length, max);
    let empty = g.bv_eq(length, zero);
    let null = g.bv_eq(data, zero);
    let nonnull = g.not(null);
    let payload = g.or(empty, nonnull);
    let upper = g.bv_const(64, u64::MAX as u128);
    let room = g.bv_sub(upper, data);
    let no_wrap = g.bv_ule(length, room);
    let valid = g.and(representable, payload);
    g.and(valid, no_wrap)
}

fn disjoint_byte_extents(g: &mut SemGraph, a: NodeId, n: NodeId, b: NodeId, m: NodeId) -> NodeId {
    let zero = g.bv_const(64, 0);
    let empty_a = g.bv_eq(n, zero);
    let empty_b = g.bv_eq(m, zero);
    let a_end = g.bv_add(a, n);
    let b_end = g.bv_add(b, m);
    let left = g.bv_ule(a_end, b);
    let right = g.bv_ule(b_end, a);
    let separated = g.or(left, right);
    let empty = g.or(empty_a, empty_b);
    g.or(empty, separated)
}

fn fresh_object_separation(g: &mut SemGraph, uf: &mut UfRegistry, object: &ByteObject, prior: &ByteObject) {
    use crate::codegen::block;
    if object.allocation_serial.is_none() && prior.allocation_serial.is_none() { return }
    let header = g.bv_const(64, block::HEADER_BYTES as u128);
    let object_header = g.bv_sub(object.reference, header);
    let prior_header = g.bv_sub(prior.reference, header);
    let a_size = object.block_size;
    let b_size = prior.block_size;
    let mut separated = disjoint_byte_extents(g, object_header, a_size, prior_header, b_size);
    for (a, n, b, m) in [
        (object_header, a_size, prior.data, prior.length),
        (object.data, object.length, prior_header, b_size),
        (object.data, object.length, prior.data, prior.length),
    ] {
        let pair = disjoint_byte_extents(g, a, n, b, m);
        separated = g.and(separated, pair);
    }
    let both = g.and(object.reach, prior.reach);
    let fact = g.implies(both, separated);
    uf.world_facts.push(fact);
}


fn actual_byte_reference(value: &CoreVal) -> Result<NodeId, String> {
    if let CoreVal::Bytes(reference) = value { Ok(*reference) }
    else { Err("Bytes primitive operand has no authenticated source Bytes carrier".into()) }
}

fn mathematical_node(value: &CoreVal, natural: bool) -> Result<NodeId, String> {
    match value {
        CoreVal::Mathematical { node, natural: actual } if *actual == natural => Ok(*node),
        _ => Err("mathematical primitive operand has a different actual carrier".into()),
    }
}

fn byte_index(g: &mut SemGraph, uf: &mut UfRegistry, value: &CoreVal, machine: bool, reach: NodeId) -> Result<NodeId, String> {
    if machine { value.as_scalar() } else { require_small_natural(g, uf, value, reach) }
}

fn byte_range_valid(g: &mut SemGraph, at: NodeId, count: NodeId, length: NodeId) -> NodeId {
    let fits_at = g.bv_ule(at, length);
    let room = g.bv_sub(length, at);
    let fits_count = g.bv_ule(count, room);
    g.and(fits_at, fits_count)
}

/// Erased proof evaluation may initialize its own fresh objects, but cannot
/// make a phantom mutation of a pre-existing runtime buffer into evidence.
fn proof_byte_write_domain(g: &mut SemGraph, dma: &DmaMem, uf: &UfRegistry,
    reference: NodeId) -> Option<NodeId> {
    let floor = uf.proof_allocation_floor?;
    let mut permitted = g.bool_const(false);
    for object in &dma.objects {
        if object.metadata_epoch != dma.raw_epoch
            || !object.allocation_serial.is_some_and(|serial| serial >= floor) { continue; }
        let same = g.bv_eq(reference, object.reference);
        let live = g.and(object.reach, same);
        permitted = g.or(permitted, live);
    }
    Some(permitted)
}

fn lower_byte_primitive(g: &mut SemGraph, operation: crate::core::BytesOp, args: &[CoreVal],
    reach: NodeId, dma: &mut DmaMem, pod: PodContext<'_>, uf: &mut UfRegistry) -> Result<CoreVal, String> {
    use crate::core::BytesOp as B;
    use crate::codegen::block;
    require_byte_runtime(pod, uf)?;
    if operation == B::New {
        if args.len() != 1 { return Err("bytesNew actual argument arity mismatch".into()); }
        let length = require_small_natural(g, uf, &args[0], reach)?;
        let maximum = g.bv_const(64, i64::MAX as u128);
        let fits = g.bv_ule(length, maximum);
        observation_requires(g, uf, reach, fits);
        let serial = uf.allocation_serial;
        uf.allocation_serial = serial.checked_add(1).ok_or("byte allocation event supply exhausted")?;
        let event = g.bv_const(64, serial as u128);
        let reference = uf.record(g, "__runtime_bytes_new_header", &[length, event], SemTy::Bv(64));
        let data = uf.record(g, "__runtime_bytes_new_payload", &[length, event], SemTy::Bv(64));
        let valid = byte_extent_valid(g, data, length);
        uf.world_facts.push(g.implies(reach, valid));
        let header_size = g.bv_const(64, block::HEADER_BYTES as u128);
        let minimum = g.bv_ule(header_size, reference);
        let upper = g.bv_const(64, (u64::MAX - block::BYTES_PAYLOAD_SIZE as u64) as u128);
        let bounded = g.bv_ule(reference, upper);
        let valid_header = g.and(minimum, bounded);
        uf.world_facts.push(g.implies(reach, valid_header));
        let block_size = g.bv_const(64, (block::HEADER_BYTES + block::BYTES_PAYLOAD_SIZE) as u128);
        let header_address = g.bv_sub(reference, header_size);
        let separate_payload = disjoint_byte_extents(g, header_address, block_size, data, length);
        uf.world_facts.push(g.implies(reach, separate_payload));
        let kind = g.bv_const(64, block::KIND_BYTES as u128);
        let object = ByteObject { reach, kind, metadata_epoch: dma.raw_epoch, reference, data, length, block_size, allocation_serial: Some(serial) };
        for prior in &dma.objects { fresh_object_separation(g, uf, &object, prior); }
        dma.objects.push(object);
        let header_address = g.bv_sub(reference, header_size);
        let header = g.bv_const(64, block::header(block::RC_FRESH, block::KIND_BYTES, (block::BYTES_PAYLOAD_SIZE / 8) as u32) as u128);
        dma.store_byte_payload(g, reach, header_address, header, 64)?;
        let length_address = byte_offset(g, reference, block::BYTES_LEN_OFFSET);
        dma.store_byte_payload(g, reach, length_address, length, 64)?;
        let data_address = byte_offset(g, reference, block::BYTES_DATA_OFFSET);
        dma.store_byte_payload(g, reach, data_address, data, 64)?;
        let zero = g.bv_const(8, 0);
        dma.fill(g, reach, data, length, zero)?;
        record_actual_byte_producer(g, dma, uf, pod, reference, reach)?;
        return Ok(CoreVal::Bytes(reference));
    }
    let reference = actual_byte_reference(args.first().ok_or("missing actual Bytes operand")?)?;
    let (kind, length, data) = byte_fields(g, dma, uf, reference)?;
    let writable = matches!(operation, B::Set | B::SetU8 | B::SetU8At | B::Copy | B::StoreLe32 | B::StoreLe32At | B::StoreLe64 | B::StoreLe64At | B::StoreU128 | B::StoreU128At);
    if writable {
        if let Some(permitted) = proof_byte_write_domain(g, dma, uf, reference) {
            observation_requires(g, uf, reach, permitted);
        }
    }
    let kind_valid = byte_kind_valid(g, kind, writable);
    observation_requires(g, uf, reach, kind_valid);
    match operation {
        B::Len => Ok(CoreVal::Mathematical { node: length, natural: true }),
        B::LenI64 => Ok(CoreVal::Scalar(length)),
        B::Data => Ok(CoreVal::Scalar(data)),
        B::Get | B::GetU8 | B::GetU8At | B::LoadLe32 | B::LoadLe32At | B::LoadLe64 | B::LoadLe64At | B::LoadU128 | B::LoadU128At => {
            if args.len() != 2 { return Err("Bytes read actual argument arity mismatch".into()); }
            let machine = matches!(operation, B::GetU8At | B::LoadLe32At | B::LoadLe64At | B::LoadU128At);
            let index = byte_index(g, uf, &args[1], machine, reach)?;
            let bits = match operation { B::LoadLe32 | B::LoadLe32At => 32, B::LoadLe64 | B::LoadLe64At => 64, B::LoadU128 | B::LoadU128At => 128, _ => 8 };
            let count = g.bv_const(64, (bits / 8) as u128);
            let bounds = byte_range_valid(g, index, count, length);
            observation_requires(g, uf, reach, bounds);
            let address = g.bv_add(data, index);
            let read = dma.load(g, uf, address, bits)?;
            let node = if bits < 64 { g.bv_zext(read, 64) } else { read };
            if operation == B::Get { Ok(CoreVal::Mathematical { node, natural: true }) }
            else { Ok(CoreVal::Scalar(node)) }
        }
        B::Set | B::SetU8 | B::SetU8At | B::StoreLe32 | B::StoreLe32At | B::StoreLe64 | B::StoreLe64At | B::StoreU128 | B::StoreU128At => {
            if args.len() != 3 { return Err("Bytes write actual argument arity mismatch".into()); }
            let machine = matches!(operation, B::SetU8At | B::StoreLe32At | B::StoreLe64At | B::StoreU128At);
            let index = byte_index(g, uf, &args[1], machine, reach)?;
            let bits = match operation { B::StoreLe32 | B::StoreLe32At => 32, B::StoreLe64 | B::StoreLe64At => 64, B::StoreU128 | B::StoreU128At => 128, _ => 8 };
            let value = if operation == B::Set { require_small_natural(g, uf, &args[2], reach)? } else { args[2].as_scalar()? };
            if operation == B::Set {
                let maximum = g.bv_const(64, 255);
                let valid_byte = g.bv_ule(value, maximum);
                observation_requires(g, uf, reach, valid_byte);
            }
            let count = g.bv_const(64, (bits / 8) as u128);
            let bounds = byte_range_valid(g, index, count, length);
            observation_requires(g, uf, reach, bounds);
            let address = g.bv_add(data, index);
            dma.store_byte_payload(g, reach, address, value, bits)?;
            Ok(CoreVal::Scalar(g.bv_const(64, 0)))
        }
        B::Copy => {
            if args.len() != 5 { return Err("bytesCopy actual argument arity mismatch".into()); }
            let source = actual_byte_reference(&args[1])?;
            let (source_kind, source_length, source_data) = byte_fields(g, dma, uf, source)?;
            let readable = byte_kind_valid(g, source_kind, false);
            observation_requires(g, uf, reach, readable);
            let destination_index = require_small_natural(g, uf, &args[2], reach)?;
            let source_index = require_small_natural(g, uf, &args[3], reach)?;
            let count = require_small_natural(g, uf, &args[4], reach)?;
            let dst_bounds = byte_range_valid(g, destination_index, count, length);
            let src_bounds = byte_range_valid(g, source_index, count, source_length);
            observation_requires(g, uf, reach, dst_bounds);
            observation_requires(g, uf, reach, src_bounds);
            let destination = g.bv_add(data, destination_index);
            let source = g.bv_add(source_data, source_index);
            dma.copy(g, reach, destination, source, count)?;
            Ok(CoreVal::Scalar(g.bv_const(64, 0)))
        }
        B::Compare | B::Eq => {
            if args.len() != 2 {
                return Err(if operation == B::Eq {
                    "bytesEq actual argument arity mismatch"
                } else {
                    "bytesCompare actual argument arity mismatch"
                }
                .into());
            }
            let right = actual_byte_reference(&args[1])?;
            let (right_kind, right_length, right_data) = byte_fields(g, dma, uf, right)?;
            let readable = byte_kind_valid(g, right_kind, false);
            observation_requires(g, uf, reach, readable);
            let prestate = dma.writes.len();
            let epoch = g.bv_const(64, prestate as u128);
            let is_eq = operation == B::Eq;
            let op_sym = if is_eq { "__runtime_bytes_eq" } else { "__runtime_bytes_compare" };
            let result = uf.record(g, op_sym, &[reference, right, epoch], SemTy::Bv(64));
            let witness = uf.record(g, "__runtime_bytes_compare_difference_index", &[reference, right, epoch], SemTy::Bv(64));
            uf.byte_comparisons.push(ByteComparison {
                reach, left_data: data, right_data, left_length: length, right_length,
                prestate, result, witness, is_eq,
            });
            Ok(CoreVal::Scalar(result))
        }
        B::New => unreachable!(),
        B::Grow | B::NewAligned | B::TryNew | B::TryNewAligned => {
            Err("unsupported Bytes allocation operation in byte-world verifier".into())
        }
    }
}

/// A comparison captures immutable scalar content observations at execution,
/// not a proposition that may be reinterpreted in a later mutable world.
#[derive(Clone, Debug)]
struct ByteComparison {
    reach: NodeId,
    left_data: NodeId,
    right_data: NodeId,
    left_length: NodeId,
    right_length: NodeId,
    prestate: usize,
    result: NodeId,
    witness: NodeId,
    is_eq: bool,
}

#[crate::grows_stack]
fn relative_byte_address(g: &mut SemGraph, address: NodeId, base: NodeId) -> Option<NodeId> {
    if address == base { return Some(g.bv_const(64, 0)) }
    match g.op(address).clone() {
        super::sem::SemOp::BvAdd(a, b) => {
            if let Some(offset) = relative_byte_address(g, a, base) { Some(g.bv_add(offset, b)) }
            else { relative_byte_address(g, b, base).map(|offset| g.bv_add(a, offset)) }
        }
        super::sem::SemOp::BvSub(a, b) =>
            relative_byte_address(g, a, base).map(|offset| g.bv_sub(offset, b)),
        _ => None,
    }
}

fn add_byte_observer_axioms(g: &mut SemGraph, dma: &DmaMem, uf: &mut UfRegistry) -> Result<(), String> {
    let comparisons = std::mem::take(&mut uf.byte_comparisons);
    if comparisons.is_empty() { return Ok(()) }
    let mut addresses = Vec::new();
    for comparison in &comparisons {
        addresses.push(g.bv_add(comparison.left_data, comparison.witness));
        addresses.push(g.bv_add(comparison.right_data, comparison.witness));
    }
    for event in &dma.writes {
        if let DmaWrite::Byte { address, .. } = event {
            if !addresses.contains(address) { addresses.push(*address); }
        }
    }
    // Propagate arbitrary witnesses and actual point-write observations through
    // finite actual copy events. This does not enumerate payload bytes or bound
    // the input domain: each witness is a universally quantified fresh index.
    for event in &dma.writes {
        if let DmaWrite::Copy { destination, source, .. } = event {
            let prior = addresses.len();
            for index in 0..prior {
                if let Some(offset) = relative_byte_address(g, addresses[index], *source) {
                    let copied = g.bv_add(*destination, offset);
                    if !addresses.contains(&copied) { addresses.push(copied); }
                }
            }
        }
    }
    let zero = g.bv_const(64, 0);
    let minus_one = g.bv_const(64, u64::MAX as u128);
    let one = g.bv_const(64, 1);
    for comparison in &comparisons {
        let (equal, unequal) = if comparison.is_eq {
            (g.bv_eq(comparison.result, one), g.bv_eq(comparison.result, zero))
        } else {
            let less = g.bv_eq(comparison.result, minus_one);
            let greater = g.bv_eq(comparison.result, one);
            (g.bv_eq(comparison.result, zero), g.or(less, greater))
        };
        let result_valid = g.or(equal, unequal);
        uf.world_facts.push(g.implies(comparison.reach, result_valid));
        let lengths_equal = g.bv_eq(comparison.left_length, comparison.right_length);
        let zero_reach = g.and(comparison.reach, equal);
        uf.world_facts.push(g.implies(zero_reach, lengths_equal));
        let witness_in_left = g.bv_ult(comparison.witness, comparison.left_length);
        let witness_in_right = g.bv_ult(comparison.witness, comparison.right_length);
        let witness_valid = g.and(witness_in_left, witness_in_right);
        let left_at = g.bv_add(comparison.left_data, comparison.witness);
        let right_at = g.bv_add(comparison.right_data, comparison.witness);
        let left = dma.read_byte_before(g, uf, left_at, comparison.prestate)?;
        let right = dma.read_byte_before(g, uf, right_at, comparison.prestate)?;
        let same_byte = g.bv_eq(left, right);
        let different_byte = g.not(same_byte);
        let difference = g.and(witness_valid, different_byte);
        let lengths_differ = g.not(lengths_equal);
        let actual_difference = g.or(lengths_differ, difference);
        let nonzero_reach = g.and(comparison.reach, unequal);
        // A nonzero result has a real length or byte difference. Skolemizing
        // that existential witness preserves every real counterexample.
        uf.world_facts.push(g.implies(nonzero_reach, actual_difference));
        let mut indices = vec![comparison.witness];
        for &address in &addresses {
            for base in [comparison.left_data, comparison.right_data] {
                if let Some(index) = relative_byte_address(g, address, base) {
                    if !indices.contains(&index) { indices.push(index); }
                }
            }
        }
        for index in indices {
            let in_left = g.bv_ult(index, comparison.left_length);
            let in_right = g.bv_ult(index, comparison.right_length);
            let in_both = g.and(in_left, in_right);
            let observed = g.and(zero_reach, in_both);
            let left_at = g.bv_add(comparison.left_data, index);
            let right_at = g.bv_add(comparison.right_data, index);
            let left = dma.read_byte_before(g, uf, left_at, comparison.prestate)?;
            let right = dma.read_byte_before(g, uf, right_at, comparison.prestate)?;
            let bytes_equal = g.bv_eq(left, right);
            uf.world_facts.push(g.implies(observed, bytes_equal));
        }
    }
    uf.byte_comparisons = comparisons;
    Ok(())
}

fn lower_mathematical_primitive(g: &mut SemGraph, natural: Option<crate::core::NatOp>, integer: Option<crate::core::IntOp>,
    args: &[CoreVal], reach: NodeId, uf: &mut UfRegistry) -> Result<CoreVal, String> {
    use crate::core::{NatOp as N, IntOp as I};
    if let Some(operation) = natural {
        return lower_natural_observation(g, operation, args, reach, uf);
    }
    let nat = natural.is_some();
    let unary = matches!(natural, Some(N::FromI64 | N::ToI64)) || matches!(integer, Some(I::FromI64 | I::ToI64 | I::FromNat | I::ToNat | I::Neg));
    if args.len() != if unary { 1 } else { 2 } { return Err("mathematical primitive actual arity mismatch".into()); }
    if matches!(natural, Some(N::FromI64)) || matches!(integer, Some(I::FromI64)) {
        let node = args[0].as_scalar()?;
        if nat {
            let zero = g.bv_const(64, 0);
            let valid = g.bv_sle(zero, node);
            observation_requires(g, uf, reach, valid);
        }
        return Ok(CoreVal::Mathematical { node, natural: nat });
    }
    if matches!(natural, Some(N::ToI64)) || matches!(integer, Some(I::ToI64)) {
        return Ok(CoreVal::Scalar(mathematical_node(&args[0], nat)?));
    }
    if integer == Some(I::FromNat) {
        let value = natural_observation(g, uf, &args[0])?;
        let small = g.not(value.beyond);
        let maximum = g.bv_const(64, i64::MAX as u128);
        let bounded = g.bv_ule(value.word, maximum);
        let exact = g.and(small, bounded);
        natural_requirement(g, uf, reach, exact);
        return Ok(CoreVal::Mathematical { node: value.word, natural: false });
    }
    if integer == Some(I::ToNat) {
        let node = mathematical_node(&args[0], false)?;
        let zero = g.bv_const(64, 0);
        let valid = g.bv_sle(zero, node);
        observation_requires(g, uf, reach, valid);
        return Ok(CoreVal::Mathematical { node, natural: true });
    }
    let a = mathematical_node(&args[0], nat)?;
    if integer == Some(I::Neg) {
        let minimum = g.bv_const(64, i64::MIN as u64 as u128);
        let overflow = g.bv_eq(a, minimum);
        let valid = g.not(overflow);
        observation_requires(g, uf, reach, valid);
        return Ok(CoreVal::Mathematical { node: g.bv_neg(a), natural: false });
    }
    let b = mathematical_node(&args[1], nat)?;
    if natural == Some(N::Cmp) || integer == Some(I::Cmp) {
        let less = if nat { g.bv_ult(a, b) } else { g.bv_slt(a, b) };
        let equal = g.bv_eq(a, b);
        let minus_one = g.bv_const(64, u64::MAX as u128);
        let zero = g.bv_const(64, 0);
        let one = g.bv_const(64, 1);
        let nonless = g.ite(equal, zero, one);
        return Ok(CoreVal::Scalar(g.ite(less, minus_one, nonless)));
    }
    if matches!(natural, Some(N::Div | N::Rem)) || matches!(integer, Some(I::Div | I::Rem)) {
        let zero = g.bv_const(64, 0);
        let is_zero = g.bv_eq(b, zero);
        let nonzero = g.not(is_zero);
        observation_requires(g, uf, reach, nonzero);
        let remainder = natural == Some(N::Rem) || integer == Some(I::Rem);
        let node = if nat {
            if let super::sem::SemOp::BvConst { bits, .. } = g.op(b).clone() {
                if bits.is_power_of_two() {
                    if remainder {
                        let mask = g.bv_const(64, bits - 1);
                        g.bv_and(a, mask)
                    } else {
                        let shift = g.bv_const(64, bits.trailing_zeros() as u128);
                        g.bv_lshr(a, shift)
                    }
                } else if remainder { g.bv_urem(a, b) } else { g.bv_udiv(a, b) }
            } else if remainder { g.bv_urem(a, b) } else { g.bv_udiv(a, b) }
        } else {
            let minimum = g.bv_const(64, i64::MIN as u64 as u128);
            let minus_one = g.bv_const(64, u64::MAX as u128);
            let min_a = g.bv_eq(a, minimum);
            let neg_b = g.bv_eq(b, minus_one);
            let overflow = g.and(min_a, neg_b);
            let exact = g.not(overflow);
            observation_requires(g, uf, reach, exact);
            if remainder { g.bv_srem(a, b) } else { g.bv_sdiv(a, b) }
        };
        return Ok(CoreVal::Mathematical { node, natural: nat });
    }
    // The model must prove representability, rather than wrapping mathematical
    // arithmetic or assuming that a finite source scalar inhabits every Nat.
    let a128 = if nat { g.bv_zext(a, 128) } else { g.bv_sext(a, 128) };
    let b128 = if nat { g.bv_zext(b, 128) } else { g.bv_sext(b, 128) };
    let wide = match (natural, integer) {
        (Some(N::Add), _) | (_, Some(I::Add)) => g.bv_add(a128, b128),
        (Some(N::Sub), _) | (_, Some(I::Sub)) => g.bv_sub(a128, b128),
        (Some(N::Mul), _) | (_, Some(I::Mul)) => g.bv_mul(a128, b128),
        _ => return Err("mathematical operation has no exact bounded observation model".into()),
    };
    let low = g.bv_trunc(wide, 64);
    let roundtrip = if nat { g.bv_zext(low, 128) } else { g.bv_sext(low, 128) };
    let exact = g.bv_eq(wide, roundtrip);
    let representable = if nat {
        let maximum = g.bv_const(64, i64::MAX as u128);
        let bound = g.bv_ule(low, maximum);
        g.and(exact, bound)
    } else { exact };
    observation_requires(g, uf, reach, representable);
    Ok(CoreVal::Mathematical { node: low, natural: nat })
}
