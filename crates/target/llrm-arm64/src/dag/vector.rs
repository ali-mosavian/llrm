//! `LowerBUILD_VECTOR` and `LowerVECTOR_SHUFFLE` for the 128-bit integer
//! vectors
//! ([L17152](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L17152),
//! [L16124](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L16124)),
//! and the modified-immediate forms of `AArch64_AM`
//! ([AArch64AddressingModes.h
//! L486](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/MCTargetDesc/AArch64AddressingModes.h#L486)).
//!
//! DEVIATE VEC1 arm64 2027-01-14 (closes when class row VEC lands; re-measure
//! by 2027-01-07, owner arm64): a `BUILD_VECTOR` that is a splat of a constant,
//! the all-zeros and all-ones vectors, a splat of one value, a value in lane 0
//! alone, or one constant in several lanes with the others inserted is lowered;
//! a constant that is no splat is declined to the legalizer's pool load unless
//! it is 64 bits and two moves make it; any other is built with
//! `INSERT_VECTOR_ELT`. A constant with
//! undefined lanes is tried only as the splat of its defined lanes (`UndefBits`
//! of `ConstantBuildVector` is not tried), and the `FNEG` forms and SVE are not
//! made. A shuffle is lowered where it is a splat of a scalar (`DUP`);
//! `DUPLANE` and the other masks are declined, and expanded lane by lane. Exit:
//! the rest of both lowerings, with reverse (`REV64`) first.

use llrm_codegen::backend::selectiondag::SDNodeFlags;
use llrm_codegen::backend::selectiondag::SDValue;
use llrm_codegen::backend::selectiondag::SelectionDAG;
use llrm_codegen::backend::selectiondag::isd::{CondCode, ISD};
use llrm_codegen::backend::selectiondag::mvt::{EVT, MVT};
use llrm_codegen::backend::selectiondag::{LoadExt, NodeData};
use llrm_dagisel::generated::aarch64::ids::isd as aarch64_isd;

/// `AArch64_AM::isAdvSIMDModImmType<n>`: whether the 64-bit pattern (two equal
/// 32-bit halves) is one a `MOVI`/`MVNI` form encodes.
mod modimm {
    use crate::mc::immediate::fp_immediate;

    fn halves_equal(imm: u64) -> bool {
        imm >> 32 == imm & 0xffff_ffff
    }
    pub fn type1(imm: u64) -> bool {
        halves_equal(imm) && imm & 0xffff_ff00_ffff_ff00 == 0
    }
    pub fn type2(imm: u64) -> bool {
        halves_equal(imm) && imm & 0xffff_00ff_ffff_00ff == 0
    }
    pub fn type3(imm: u64) -> bool {
        halves_equal(imm) && imm & 0xff00_ffff_ff00_ffff == 0
    }
    pub fn type4(imm: u64) -> bool {
        halves_equal(imm) && imm & 0x00ff_ffff_00ff_ffff == 0
    }
    pub fn type5(imm: u64) -> bool {
        halves_equal(imm) && (imm & 0x00ff_0000) >> 16 == imm & 0xff && imm & 0xff00_ff00_ff00_ff00 == 0
    }
    pub fn type6(imm: u64) -> bool {
        halves_equal(imm) && (imm & 0xff00_0000) >> 16 == imm & 0xff00 && imm & 0x00ff_00ff_00ff_00ff == 0
    }
    pub fn type7(imm: u64) -> bool {
        halves_equal(imm) && imm & 0xffff_00ff_ffff_00ff == 0x0000_00ff_0000_00ff
    }
    pub fn type8(imm: u64) -> bool {
        halves_equal(imm) && imm & 0xff00_ffff_ff00_ffff == 0x0000_ffff_0000_ffff
    }
    pub fn type9(imm: u64) -> bool {
        halves_equal(imm) && imm >> 48 == imm & 0xffff && imm >> 56 == imm & 0xff
    }
    pub fn type10(imm: u64) -> bool {
        imm.to_le_bytes().iter().all(|byte| *byte == 0 || *byte == 0xff)
    }
    /// `encodeAdvSIMDModImmType11`: the code of the single both halves are.
    pub fn encode11(imm: u64) -> Option<u8> {
        let single = f32::from_bits(imm as u32);
        fp_immediate(f64::from(single)).filter(|_| halves_equal(imm))
    }
    /// `encodeAdvSIMDModImmType12`: the code of the double.
    pub fn encode12(imm: u64) -> Option<u8> {
        fp_immediate(f64::from_bits(imm))
    }
    /// `encodeAdvSIMDModImmType10`: a bit per byte.
    pub fn encode10(imm: u64) -> u64 {
        imm.to_le_bytes().iter().rev().fold(0, |code, byte| code << 1 | u64::from(*byte != 0))
    }
}

/// `AArch64_AM::encodeAdvSIMDModImmType10`.
pub(super) fn encode_mod_imm_type10(imm: u64) -> u64 {
    modimm::encode10(imm)
}

/// The lane `operand` is, if it is a constant, at the lane's width.
fn lane_constant(
    dag: &SelectionDAG,
    operand: SDValue,
    lane_bits: u32,
) -> Option<u64> {
    // A float lane is its bits (`BuildVectorSDNode::isConstantSplat`).
    let bits = dag.constant(operand).or_else(|| dag.fp_constant(operand))?;
    Some((bits & ((1u128 << lane_bits) - 1)) as u64)
}

/// `MOVI`/`MVNI`/`NVCAST` of a splatted 64-bit pattern, the forms of
/// `ConstantBuildVector` in the pin's order; `bits` is the pattern of both
/// halves.
fn constant_build_vector(
    dag: &mut SelectionDAG,
    vt: EVT,
    bits: u64,
) -> Option<SDValue> {
    use llrm_codegen::backend::selectiondag::mvt::MVT;
    let nvcast = |dag: &mut SelectionDAG, mov: SDValue| {
        let from = dag.value_type(mov);
        if from == vt { mov } else { dag.get_node(ISD::Target(aarch64_isd::NVCAST), vt, &[mov]) }
    };
    let imm = |dag: &mut SelectionDAG, value: u64| dag.get_constant(u128::from(value), EVT::I32);
    // The modified-immediate forms make a vector of the size asked: a 64-bit
    // vector is made as one (`MOVIv2i32`), not as a 128-bit one cast down.
    let wide = vt.size_in_bits() == 128;
    let (t32, t16, t8) = if wide { (MVT::V4I32, MVT::V8I16, MVT::V16I8) } else { (MVT::V2I32, MVT::V4I16, MVT::V8I8) };
    // `tryAdvSIMDModImm64`
    let attempt = |dag: &mut SelectionDAG, bits: u64, inverted: bool| -> Option<SDValue> {
        let (opcode_shift, opcode_msl, opcode_byte) = if inverted {
            (aarch64_isd::MVNIshift, aarch64_isd::MVNImsl, None)
        } else {
            (aarch64_isd::MOVIshift, aarch64_isd::MOVImsl, Some(aarch64_isd::MOVI))
        };
        if !inverted && modimm::type10(bits) {
            let code = imm(dag, modimm::encode10(bits));
            // `tryAdvSIMDModImm64`: `MovTy` is `f64` for a 64-bit vector.
            let mov_vt = EVT::Simple(if wide { MVT::V2I64 } else { MVT::F64 });
            let mov = dag.get_node(ISD::Target(aarch64_isd::MOVIedit), mov_vt, &[code]);
            return Some(nvcast(dag, mov));
        }
        // `tryAdvSIMDModImm32`: types 1-4 shift the byte by 0, 8, 16, 24.
        let word = [
            (modimm::type1(bits), 0u64, bits & 0xff),
            (modimm::type2(bits), 8, (bits & 0xff00) >> 8),
            (modimm::type3(bits), 16, (bits & 0xff_0000) >> 16),
            (modimm::type4(bits), 24, (bits & 0xff00_0000) >> 24),
        ];
        if let Some(&(_, shift, value)) = word.iter().find(|(is, ..)| *is) {
            let (value, shift) = (imm(dag, value), imm(dag, shift));
            let mov = dag.get_node(ISD::Target(opcode_shift), EVT::Simple(t32), &[value, shift]);
            return Some(nvcast(dag, mov));
        }
        // `tryAdvSIMDModImm321s`: types 7 and 8, the shifted ones.
        let ones =
            [(modimm::type7(bits), 264u64, (bits & 0xff00) >> 8), (modimm::type8(bits), 272, (bits & 0xff_0000) >> 16)];
        if let Some(&(_, shift, value)) = ones.iter().find(|(is, ..)| *is) {
            let (value, shift) = (imm(dag, value), imm(dag, shift));
            let mov = dag.get_node(ISD::Target(opcode_msl), EVT::Simple(t32), &[value, shift]);
            return Some(nvcast(dag, mov));
        }
        // `tryAdvSIMDModImm16`: types 5 and 6.
        let half = [(modimm::type5(bits), 0u64, bits & 0xff), (modimm::type6(bits), 8, (bits & 0xff00) >> 8)];
        if let Some(&(_, shift, value)) = half.iter().find(|(is, ..)| *is) {
            let (value, shift) = (imm(dag, value), imm(dag, shift));
            let mov = dag.get_node(ISD::Target(opcode_shift), EVT::Simple(t16), &[value, shift]);
            return Some(nvcast(dag, mov));
        }
        // `tryAdvSIMDModImm8`: type 9, `MOVI` of a byte (the pin tries no
        // inverted byte form).
        if let Some(opcode) = opcode_byte
            && modimm::type9(bits)
        {
            let value = imm(dag, bits & 0xff);
            let mov = dag.get_node(ISD::Target(opcode), EVT::Simple(t8), &[value]);
            return Some(nvcast(dag, mov));
        }
        None
    };
    // `tryAdvSIMDModImmFP`: types 11 and 12, a double only in a whole register.
    let float = |dag: &mut SelectionDAG| {
        let single = modimm::encode11(bits).map(|code| (code, if wide { MVT::V4F32 } else { MVT::V2F32 }));
        let double = || modimm::encode12(bits).filter(|_| wide).map(|code| (code, MVT::V2F64));
        let (code, mov_vt) = single.or_else(double)?;
        let code = imm(dag, u64::from(code));
        let mov = dag.get_node(ISD::Target(aarch64_isd::FMOV), EVT::Simple(mov_vt), &[code]);
        Some(nvcast(dag, mov))
    };
    attempt(dag, bits, false).or_else(|| float(dag)).or_else(|| attempt(dag, !bits, true))
}

/// `LowerBUILD_VECTOR`.
pub fn lower_build_vector(
    dag: &mut SelectionDAG,
    op: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(op);
    let lane_bits = vt.element().size_in_bits();
    let ops = dag.node(op).ops.clone();
    let lanes: Vec<Option<SDValue>> = ops.iter().map(|&lane| (!dag.is_undef(lane)).then_some(lane)).collect();
    let defined: Vec<SDValue> = lanes.iter().flatten().copied().collect();
    let Some(&first) = defined.first() else {
        // "value undefined, creating undef node"
        return Some(dag.get_undef(vt));
    };
    // `isConstant()`: every defined lane is a constant.
    let constants: Option<Vec<u64>> = defined.iter().map(|&lane| lane_constant(dag, lane, lane_bits)).collect();
    if let Some(values) = constants {
        // Splat (the defined lanes agree): the zeros and ones pass through to
        // their patterns; the rest is `ConstantBuildVector`.
        if values.iter().all(|&value| value == values[0]) {
            let mask = (u128::MAX >> (128 - lane_bits)) as u64;
            let splat = values[0];
            if splat == 0 || splat == mask {
                return Some(op);
            }
            let unit = (0..64 / lane_bits).fold(0u64, |all, at| all | splat << (lane_bits * at));
            // "Otherwise, materialize the constant and splat it."
            return constant_build_vector(dag, vt, unit)
                .or_else(|| Some(dag.get_node(ISD::Target(aarch64_isd::DUP), vt, &[first])));
        }
        // Not a splat: a 64-bit vector is packed into an `i64` immediate where
        // that is at most two moves (`LowerBUILD_VECTOR` [L17448]: cheaper than
        // the load), else the pin's `SDValue()`, the pool load of the
        // legalizer.
        return pack_constant_vector(dag, vt, &lanes, &values);
    }
    let low_only = lanes.iter().skip(1).all(Option::is_none);
    if low_only {
        // "isOnlyLowElement && !isIntOrFPConstant(Value)"
        return Some(dag.get_node(ISD::ScalarToVector, vt, &[first]));
    }
    // `MaybeLowHalfZeroHigh`: a 128-bit vector whose low half repeats one
    // non-constant value and whose high half is zero is the low half
    // concatenated with zeros, `FMOV Dd, Dn` (the move clears the upper half).
    if let Some(done) = low_half_zero_high(dag, vt, &ops) {
        return Some(done);
    }
    let one_value = defined.iter().all(|&lane| lane == first);
    if one_value {
        // "Use DUP for non-constant splats."
        return Some(dag.get_node(ISD::Target(aarch64_isd::DUP), vt, &[first]));
    }
    // "If there was only one constant value used and for more than one lane,
    // start by splatting that value, then replace the non-constant lanes."
    // Skipped where the pin prefers a `DUP` of the common value and inserts
    // (`PreferDUPAndInsert`), a branch not translated (VEC6).
    let constant_lanes: Vec<SDValue> =
        defined.iter().copied().filter(|&lane| lane_constant(dag, lane, lane_bits).is_some()).collect();
    let different = defined.iter().filter(|&&lane| lane != first).count();
    let prefer_dup_and_insert = different >= 1 && different < defined.len() / 2 && different >= constant_lanes.len();
    if !prefer_dup_and_insert
        && let Some(&constant) = constant_lanes.first()
        && constant_lanes.iter().all(|&lane| lane == constant)
    {
        let value = lane_constant(dag, constant, lane_bits).expect("a constant lane");
        let mask = (u128::MAX >> (128 - lane_bits)) as u64;
        let mut vec = dag.get_splat_build_vector(vt, constant);
        if value != 0 && value != mask {
            let unit = (0..64 / lane_bits).fold(0u64, |all, at| all | value << (lane_bits * at));
            vec = constant_build_vector(dag, vt, unit)
                .unwrap_or_else(|| dag.get_node(ISD::Target(aarch64_isd::DUP), vt, &[constant]));
        }
        for lane in 0..ops.len() {
            if let Some(lane_value) = lanes[lane]
                && lane_constant(dag, lane_value, lane_bits).is_none()
            {
                let index = dag.get_constant(lane as u128, EVT::I64);
                vec = dag.get_node(ISD::InsertVectorElt, vt, &[vec, lane_value, index]);
            }
        }
        return Some(vec);
    }
    // "If all else fails, just use a sequence of INSERT_VECTOR_ELT": lane 0 by
    // `SCALAR_TO_VECTOR`, the others inserted. DEVIATE VEC6 arm64 2027-01-14
    // (closes when class row VEC lands; re-measure by 2027-01-07, owner arm64):
    // the branches before it in the pin (`PreferDUPAndInsert`, two `DUP`s
    // joined, `ReconstructShuffle`) are not translated.
    let index_ty = EVT::I64;
    let mut vec = dag.get_undef(vt);
    let mut at = 0;
    if lanes[0].is_some() {
        vec = dag.get_node(ISD::ScalarToVector, vt, &[ops[0]]);
        at = 1;
    }
    for lane in at..ops.len() {
        if let Some(value) = lanes[lane] {
            let index = dag.get_constant(lane as u128, index_ty);
            vec = dag.get_node(ISD::InsertVectorElt, vt, &[vec, value, index]);
        }
    }
    Some(vec)
}

/// `LowerBUILD_VECTOR`'s packing of a 64-bit constant vector into one `i64`
/// constant ([L17448]), little-endian: an undefined lane is 0, and the vector
/// is a bitcast of the scalar where `expandMOVImm` makes it in at most two
/// instructions (`MOVI`/`MVNI` forms of the whole pattern come first, as
/// `ConstantBuildVector`).
fn pack_constant_vector(
    dag: &mut SelectionDAG,
    vt: EVT,
    lanes: &[Option<SDValue>],
    values: &[u64],
) -> Option<SDValue> {
    let lane_bits = vt.element().size_in_bits();
    if lane_bits as usize * lanes.len() != 64 {
        return None;
    }
    let mut defined = values.iter();
    let packed = lanes
        .iter()
        .enumerate()
        .fold(
            0u64,
            |all, (at, lane)| match lane {
                Some(_) => all | defined.next().copied().unwrap_or(0) << (lane_bits as usize * at),
                None => all,
            },
        );
    if let Some(done) = constant_build_vector(dag, vt, packed) {
        return Some(done);
    }
    if !crate::expand_imm::cheap_move_immediate(8, packed as i64) {
        return None;
    }
    let scalar = dag.get_constant(u128::from(packed), EVT::I64);
    Some(dag.get_node(ISD::BitCast, vt, &[scalar]))
}

/// `LowerBUILD_VECTOR`'s `MaybeLowHalfZeroHigh` block.
///
/// DEVIATE VEC8-HALF arm64 2027-01-14 (closes when class row VEC lands;
/// re-measure by 2027-01-07, owner arm64): a vector of two `f64` lanes is not
/// made (the half is a `v1f64`, which is no type here); one of `i64` lanes is
/// the `FMOVDXr` the pin's pattern selects.
fn low_half_zero_high(
    dag: &mut SelectionDAG,
    vt: EVT,
    ops: &[SDValue],
) -> Option<SDValue> {
    use llrm_codegen::backend::selectiondag::mvt::MVT;
    let lane = vt.element();
    let (bits, half) = (lane.size_in_bits(), ops.len() / 2);
    if vt.size_in_bits() != 128 || ops.iter().any(|&one| dag.is_undef(one)) {
        return None;
    }
    let first = ops[0];
    let low_repeats = ops[..half].iter().all(|&one| one == first);
    let high_zero = ops[half..].iter().all(|&one| lane_constant(dag, one, bits) == Some(0));
    if !low_repeats || !high_zero || lane_constant(dag, first, bits).is_some() {
        return None;
    }
    if bits == 64 {
        // The pin's half is a `v1i64`, which is no type here: its
        // `concat_vectors (scalar_to_vector x), zeros` is selected as `fmov
        // d, x`, which clears the upper half; so is this `SCALAR_TO_VECTOR`.
        return lane.is_integer().then(|| dag.get_node(ISD::ScalarToVector, vt, &[first]));
    }
    let EVT::Simple(lane_mvt) = lane else { return None };
    let half_vt = EVT::Simple(MVT::vector(lane_mvt, half as u32)?);
    let zero_lane = if lane.is_floating_point() { dag.get_constant_fp(0, lane) } else { dag.get_constant(0, lane) };
    let zero = dag.get_splat_build_vector(half_vt, zero_lane);
    let low = dag.get_node(ISD::Target(aarch64_isd::DUP), half_vt, &[first]);
    Some(dag.get_node(ISD::ConcatVectors, vt, &[low, zero]))
}

/// `UnrollVectorOp`: one scalar operation per lane, put together by a
/// `BUILD_VECTOR`.
fn unroll_vector_op(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let vt = dag.value_type(node);
    let opcode = dag.opcode(node);
    let operand = dag.operand(node, 0);
    let (from, to) = (dag.value_type(operand).element(), vt.element());
    let lanes = (0..vt.lanes())
        .map(|lane| {
            let index = dag.get_constant(u128::from(lane), EVT::I64);
            let element = dag.get_node(ISD::ExtractElement, from, &[operand, index]);
            dag.get_node(opcode, to, &[element])
        })
        .collect::<Vec<_>>();
    dag.get_build_vector(vt, &lanes)
}

/// `LowerVectorINT_TO_FP`. A conversion to a narrower float is unrolled when
/// the target is `f32` (the pin: a conversion through `f64` rounds twice) and
/// goes through the wider float otherwise; to a wider float the operand is
/// extended first; one of the same size is as it is.
///
/// DEVIATE VEC7 arm64 2027-01-14 (closes when class row VEC lands; re-measure
/// by 2027-01-07, owner arm64): the `f16` target of a split conversion, a
/// conversion of a one-lane vector and the SVE forms are not translated.
pub fn lower_vector_int_to_fp(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (vt, operand) = (dag.value_type(node), dag.operand(node, 0));
    let from = dag.value_type(operand);
    let opcode = dag.opcode(node);
    if vt.size_in_bits() < from.size_in_bits() {
        if vt.element() == EVT::Simple(MVT::F32) {
            return Some(unroll_vector_op(dag, node));
        }
        let wide = MVT::vector(MVT::F64, from.lanes())?;
        let converted = dag.get_node(opcode, EVT::Simple(wide), &[operand]);
        let exact = dag.get_constant(0, EVT::I64);
        return Some(dag.get_node(ISD::FpRound, vt, &[converted, exact]));
    }
    if vt.size_in_bits() > from.size_in_bits() {
        let extend = if opcode == ISD::SIntToFp { ISD::SignExtend } else { ISD::ZeroExtend };
        let int = MVT::vector(MVT::integer(vt.element().size_in_bits())?, vt.lanes())?;
        let extended = dag.get_node(extend, EVT::Simple(int), &[operand]);
        return Some(dag.get_node(opcode, vt, &[extended]));
    }
    Some(node)
}

/// `LowerVectorFP_TO_INT`, the conversions of one size and to a wider integer
/// the pin does with one instruction or a `fcvtl` first; anything else is
/// declined.
pub fn lower_vector_fp_to_int(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (vt, operand) = (dag.value_type(node), dag.operand(node, 0));
    (vt.size_in_bits() == dag.value_type(operand).size_in_bits()).then_some(node)
}

/// `LowerMUL`, the NEON path
/// ([L6202](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L6202)):
/// a multiply of extended operands is `SMULL`/`UMULL` of the narrow ones. A
/// multiply of another kind is as it is (legal) except `v2i64`, which is a
/// shift and add (`convertMulToShlAdd`) or declined (`None`), so that the
/// legalizer unrolls it.
pub fn lower_mul(
    dag: &mut SelectionDAG,
    op: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(op);
    let (mut n0, mut n1) = (dag.operand(op, 0), dag.operand(op, 1));
    let mut multiplied = vt;
    if vt.size_in_bits() == 64 {
        // The low halves of two 128-bit operands: multiply those and take the
        // low half.
        let low_half = |dag: &SelectionDAG, n: SDValue| {
            dag.opcode(n) == ISD::ExtractSubvector
                && dag.constant(dag.operand(n, 1)) == Some(0)
                && dag.value_type(dag.operand(n, 0)).size_in_bits() == 128
        };
        if !(low_half(dag, n0) && low_half(dag, n1)) {
            // "Other vector multiplications are legal."
            return Some(op);
        }
        n0 = dag.operand(n0, 0);
        n1 = dag.operand(n1, 0);
        multiplied = dag.value_type(n0);
    }
    let Some((opcode, is_mla)) = select_umull_smull(dag, &mut n0, &mut n1) else {
        return if vt == EVT::Simple(MVT::V2I64) { convert_mul_to_shl_add(dag, op) } else { Some(op) };
    };
    let op1 = skip_extension_for_vector_mull(dag, n1);
    let take_low = |dag: &mut SelectionDAG, wide: SDValue| {
        if multiplied == vt {
            wide
        } else {
            let zero = dag.get_constant(0, EVT::I64);
            dag.get_node(ISD::ExtractSubvector, vt, &[wide, zero])
        }
    };
    if !is_mla {
        let op0 = skip_extension_for_vector_mull(dag, n0);
        let product = dag.get_node(ISD::Target(opcode), multiplied, &[op0, op1]);
        return Some(take_low(dag, product));
    }
    // "(zext A + zext B) * C, to (S/UMULL A, C) + (S/UMULL B, C)": the
    // multiplies then accumulate back to back.
    let n00 = skip_extension_for_vector_mull(dag, dag.operand(n0, 0));
    let n01 = skip_extension_for_vector_mull(dag, dag.operand(n0, 1));
    let op1_vt = dag.value_type(op1);
    let a = dag.get_node(ISD::BitCast, op1_vt, &[n00]);
    let b = dag.get_node(ISD::BitCast, op1_vt, &[n01]);
    let first = dag.get_node(ISD::Target(opcode), multiplied, &[a, op1]);
    let second = dag.get_node(ISD::Target(opcode), multiplied, &[b, op1]);
    let sum = dag.get_node(dag.opcode(n0), multiplied, &[first, second]);
    let zero = dag.get_constant(0, EVT::I64);
    Some(dag.get_node(ISD::ExtractSubvector, vt, &[sum, zero]))
}

/// `selectUmullSmull`: the multiply `N0 * N1` is a `SMULL` or a `UMULL` when
/// both operands are extended alike or the other is known to fit; the flag
/// says it is the `(A + B) * C` form, which `n0` is the sum of.
fn select_umull_smull(
    dag: &mut SelectionDAG,
    n0: &mut SDValue,
    n1: &mut SDValue,
) -> Option<(u16, bool)> {
    use llrm_codegen::backend::selectiondag::known_bits::{masked_value_is_zero, num_sign_bits};
    let (is_n0_sext, is_n1_sext) = (is_sign_extended(dag, *n0), is_sign_extended(dag, *n1));
    if is_n0_sext && is_n1_sext {
        return Some((aarch64_isd::SMULL, false));
    }
    let (is_n0_zext, is_n1_zext) = (is_zero_extended(dag, *n0), is_zero_extended(dag, *n1));
    if is_n0_zext && is_n1_zext {
        return Some((aarch64_isd::UMULL, false));
    }
    // "Select UMULL if we can replace the other operand with an extend."
    let vt = dag.value_type(*n0);
    let elt_size = vt.element().size_in_bits();
    let high_half = (u128::MAX >> (128 - elt_size)) & !(u128::MAX >> (128 - elt_size / 2));
    if is_n0_zext || is_n1_zext {
        if masked_value_is_zero(dag, if is_n0_zext { *n1 } else { *n0 }, high_half) {
            return Some((aarch64_isd::UMULL, false));
        }
    } else if vt == EVT::Simple(MVT::V2I64)
        && masked_value_is_zero(dag, *n0, high_half)
        && masked_value_is_zero(dag, *n1, high_half)
    {
        // "For v2i64 we look more aggressively at both operands being zero, to
        // avoid scalarization."
        return Some((aarch64_isd::UMULL, false));
    }
    if is_n0_sext || is_n1_sext {
        if num_sign_bits(dag, if is_n0_sext { *n1 } else { *n0 }) > elt_size / 2 {
            return Some((aarch64_isd::SMULL, false));
        }
    } else if vt == EVT::Simple(MVT::V2I64)
        && num_sign_bits(dag, *n0) > elt_size / 2
        && num_sign_bits(dag, *n1) > elt_size / 2
    {
        return Some((aarch64_isd::SMULL, false));
    }
    if !is_n1_sext && !is_n1_zext {
        return None;
    }
    // "Look for (s/zext A + s/zext B) * (s/zext C)."
    if is_n1_sext && is_add_sub_extended(dag, *n0, is_sign_extended) {
        return Some((aarch64_isd::SMULL, true));
    }
    if is_n1_zext && is_add_sub_extended(dag, *n0, is_zero_extended) {
        return Some((aarch64_isd::UMULL, true));
    }
    if is_n0_zext && is_add_sub_extended(dag, *n1, is_zero_extended) {
        std::mem::swap(n0, n1);
        return Some((aarch64_isd::UMULL, true));
    }
    None
}

/// `isAddSubSExt` and `isAddSubZExt`: an add or a sub of two extended
/// operands, each used once.
fn is_add_sub_extended(
    dag: &SelectionDAG,
    n: SDValue,
    extended: fn(&SelectionDAG, SDValue) -> bool,
) -> bool {
    matches!(dag.opcode(n), ISD::Add | ISD::Sub)
        && [dag.operand(n, 0), dag.operand(n, 1)].into_iter().all(|one| dag.has_one_use(one.node) && extended(dag, one))
}

/// `isExtendedBUILD_VECTOR`: every lane a constant that fits half the lane.
fn is_extended_build_vector(
    dag: &SelectionDAG,
    n: SDValue,
    signed: bool,
) -> bool {
    if dag.opcode(n) != ISD::BuildVector {
        return false;
    }
    let lane_bits = dag.value_type(n).element().size_in_bits();
    let half = lane_bits / 2;
    (0..dag.node(n).ops.len()).all(|at| {
        let Some(bits) = dag.constant(dag.operand(n, at)) else { return false };
        let bits = bits & (u128::MAX >> (128 - lane_bits));
        if signed {
            // `isIntN(HalfSize, C->getSExtValue())`
            let value = ((bits << (128 - lane_bits)) as i128) >> (128 - lane_bits);
            -(1i128 << (half - 1)) <= value && value < 1i128 << (half - 1)
        } else {
            bits < 1u128 << half
        }
    })
}

fn is_sign_extended(
    dag: &SelectionDAG,
    n: SDValue,
) -> bool {
    matches!(dag.opcode(n), ISD::SignExtend | ISD::AnyExtend) || is_extended_build_vector(dag, n, true)
}

fn is_zero_extended(
    dag: &SelectionDAG,
    n: SDValue,
) -> bool {
    matches!(dag.opcode(n), ISD::ZeroExtend | ISD::AnyExtend) || is_extended_build_vector(dag, n, false)
}

/// `skipExtensionForVectorMULL`: the operand truncated to half the lane (the
/// combiner folds the extension away).
fn skip_extension_for_vector_mull(
    dag: &mut SelectionDAG,
    n: SDValue,
) -> SDValue {
    let half = match dag.value_type(n) {
        EVT::Simple(MVT::V8I16) => MVT::V8I8,
        EVT::Simple(MVT::V4I32) => MVT::V4I16,
        EVT::Simple(MVT::V2I64) => MVT::V2I32,
        vt => unreachable!("{vt:?} is not a vector MULL operand"),
    };
    dag.get_node(ISD::Truncate, EVT::Simple(half), &[n])
}

/// `performTruncateCombine`, the `DUP` arm
/// ([L23964](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L23964)):
/// a 64-bit truncate of a splat is the splat of the truncated scalar. DEVIATE
/// MUL2 arm64 2027-01-14 (closes when class row VEC lands; re-measure by
/// 2027-01-07, owner arm64): the `ADDHN` and the `extract_vector_elt` arms are
/// not translated.
pub fn truncate_combine(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (vt, n0) = (dag.value_type(node), dag.operand(node, 0));
    if !(vt.is_vector() && vt.size_in_bits() == 64)
        || !dag.has_one_use(n0.node)
        || dag.opcode(n0) != ISD::Target(aarch64_isd::DUP)
    {
        return None;
    }
    let mut op = dag.operand(n0, 0);
    if vt.element() == EVT::I32 && dag.value_type(op) == EVT::I64 {
        op = dag.get_node(ISD::Truncate, EVT::I32, &[op]);
    }
    Some(dag.get_node(ISD::Target(aarch64_isd::DUP), vt, &[op]))
}

/// `performDUPCombine`, the first arm
/// ([L22164](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L22164)):
/// "If "v2i32 DUP(x)" and "v4i32 DUP(x)" both exist, use an extract from the
/// 128bit vector version." DEVIATE MUL3 arm64 2027-01-14 (closes when class row
/// VEC lands; re-measure by 2027-01-07, owner arm64): the `DUP` of a float
/// compare or of an extracted lane, and `performPostLD1Combine`, are not
/// translated.
pub fn dup_combine(
    dag: &mut SelectionDAG,
    node: SDValue,
    after_legalize: bool,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    if let Some(done) = dup_of_extload(dag, node, vt) {
        return Some(done);
    }
    if !(after_legalize && vt.is_vector() && vt.size_in_bits() == 64) {
        return None;
    }
    let doubled = double_lanes(vt)?;
    let ops = dag.node(node).ops.clone();
    let wide = dag.find_node(dag.opcode(node), doubled, &ops)?;
    let zero = dag.get_constant(0, EVT::I64);
    Some(dag.get_node(ISD::ExtractSubvector, vt, &[wide, zero]))
}

/// `performDUPCombine`'s extload arm
/// ([L30325](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L30325)):
/// `DUP (zextloadi8 addr)` is `DUPLANE (SCALAR_TO_VECTOR (zextloadi8 addr)),
/// 0`, which selects `ldr b0` and no transfer from a general register. The SVE
/// arm before it needs SVE, which no arm64 CPU here has.
fn dup_of_extload(
    dag: &mut SelectionDAG,
    node: SDValue,
    vt: EVT,
) -> Option<SDValue> {
    let load = dag.operand(node, 0);
    if !vt.is_vector() || dag.opcode(load) != ISD::Load || !dag.has_one_use(load.node) {
        return None;
    }
    let NodeData::Mem(info) = dag.node(load).data else { return None };
    let element = vt.element();
    if !matches!(info.ext, Some(LoadExt::ExtLoad | LoadExt::ZExtLoad))
        || !matches!(info.mem_vt, EVT::Simple(MVT::I8 | MVT::I16 | MVT::I32))
        || info.mem_vt == element
    {
        return None;
    }
    let EVT::Simple(lane) = element else { return None };
    let wide = EVT::vector(lane, 128 / element.size_in_bits());
    let scalar = dag.get_node(ISD::ScalarToVector, wide, &[load]);
    let opcode = match element.size_in_bits() {
        8 => aarch64_isd::DUPLANE8,
        16 => aarch64_isd::DUPLANE16,
        32 => aarch64_isd::DUPLANE32,
        _ => aarch64_isd::DUPLANE64,
    };
    let zero = dag.get_constant(0, EVT::I64);
    Some(dag.get_node(ISD::Target(opcode), vt, &[scalar, zero]))
}

/// `LowerEXTRACT_VECTOR_ELT`: a constant lane in range of a 128-bit vector is
/// as it is (`UMOV`, `DUP`); a 64-bit vector is widened to 128 bits first
/// (`WidenVector`) and the lane taken from that, in the same lane. Any other
/// index is declined: the legalizer goes through the stack.
pub fn lower_extract_vector_elt(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vector = dag.operand(node, 0);
    let vt = dag.value_type(vector);
    dag.constant(dag.operand(node, 1)).filter(|&lane| lane < u128::from(vt.lanes()))?;
    if vt.size_in_bits() == 128 {
        return Some(node);
    }
    let wide_vt = double_lanes(vt)?;
    let undef = dag.get_poison(vt.element());
    let rest = dag.get_node(ISD::BuildVector, vt, &vec![undef; vt.lanes() as usize]);
    let wide = dag.get_node(ISD::ConcatVectors, wide_vt, &[vector, rest]);
    Some(dag.get_node(ISD::ExtractElement, dag.value_type(node), &[wide, dag.operand(node, 1)]))
}

/// `getDoubleNumVectorElementsVT`: the 128-bit vector of a 64-bit one's lanes.
fn double_lanes(vt: EVT) -> Option<EVT> {
    Some(EVT::Simple(match vt {
        EVT::Simple(MVT::V8I8) => MVT::V16I8,
        EVT::Simple(MVT::V4I16) => MVT::V8I16,
        EVT::Simple(MVT::V2I32) => MVT::V4I32,
        EVT::Simple(MVT::V2F32) => MVT::V4F32,
        _ => return None,
    }))
}

/// `performMULLCombine`, `tryCombineLongOpWithDup`
/// ([L24761](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L24761)):
/// a long multiply of the high half of a vector and a splat takes the high
/// half of a wider splat, so that `SMULL2` matches. DEVIATE MUL4 arm64
/// 2027-01-14 (closes when class row VEC lands; re-measure by 2027-01-07, owner
/// arm64): `tryCombineMULLWithUZP1` is not translated.
pub fn mull_combine(
    dag: &mut SelectionDAG,
    node: SDValue,
    before_legalize_ops: bool,
) -> Option<SDValue> {
    if before_legalize_ops {
        return None;
    }
    let (lhs, rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    let (lhs, rhs) = if is_essentially_extract_high_subvector(dag, lhs) {
        (lhs, try_extend_dup_to_extract_high(dag, rhs)?)
    } else if is_essentially_extract_high_subvector(dag, rhs) {
        (try_extend_dup_to_extract_high(dag, lhs)?, rhs)
    } else {
        return None;
    };
    let vt = dag.value_type(node);
    Some(dag.get_node(dag.opcode(node), vt, &[lhs, rhs]))
}

/// `isEssentiallyExtractHighSubvector`.
fn is_essentially_extract_high_subvector(
    dag: &SelectionDAG,
    mut n: SDValue,
) -> bool {
    if dag.opcode(n) == ISD::BitCast {
        n = dag.operand(n, 0);
    }
    dag.opcode(n) == ISD::ExtractSubvector
        && dag.constant(dag.operand(n, 1)) == Some(u128::from(dag.value_type(dag.operand(n, 0)).lanes() / 2))
}

/// `tryExtendDUPToExtractHigh`: a splat (or an immediate vector) of 64 bits
/// is the high half of the one of 128 bits.
fn try_extend_dup_to_extract_high(
    dag: &mut SelectionDAG,
    mut n: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(n);
    if dag.opcode(n) == ISD::ExtractSubvector && dag.constant(dag.operand(n, 1)) == Some(0) {
        n = dag.operand(n, 0);
    }
    use aarch64_isd::{
        DUP, DUPLANE8, DUPLANE16, DUPLANE32, DUPLANE64, MOVI, MOVIedit, MOVImsl, MOVIshift, MVNImsl, MVNIshift,
    };
    let ISD::Target(opcode) = dag.opcode(n) else { return None };
    if ![DUP, DUPLANE8, DUPLANE16, DUPLANE32, DUPLANE64, MOVI, MOVIshift, MOVIedit, MOVImsl, MVNIshift, MVNImsl]
        .contains(&opcode)
        || vt.size_in_bits() != 64
    {
        return None;
    }
    let lanes = vt.lanes();
    if dag.value_type(n).size_in_bits() == 64 {
        let wide = double_lanes(vt)?;
        let ops = dag.node(n).ops.clone();
        n = dag.get_node(ISD::Target(opcode), wide, &ops);
    }
    let at = dag.get_constant(u128::from(lanes), EVT::I64);
    Some(dag.get_node(ISD::ExtractSubvector, vt, &[n, at]))
}

/// `LowerVECTOR_SHUFFLE`, as far as a splat of a scalar.
pub fn lower_vector_shuffle(
    dag: &mut SelectionDAG,
    op: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(op);
    let mask = dag.shuffle_mask(op).to_vec();
    let v1 = dag.operand(op, 0);
    // `SVN->isSplat()`: every defined lane picks the one lane.
    let lane = mask.iter().copied().find(|&lane| lane >= 0).unwrap_or(0);
    if !mask.iter().all(|&one| one < 0 || one == lane) {
        return super::permute::lower(dag, op);
    }
    // "If this is undef splat, generate it via "just" vdup, if possible."
    if lane == 0 && dag.opcode(v1) == ISD::ScalarToVector {
        return Some(dag.get_node(ISD::Target(aarch64_isd::DUP), vt, &[dag.operand(v1, 0)]));
    }
    // "V1 is a BUILD_VECTOR and the lane being referenced is a non-constant."
    if dag.opcode(v1) == ISD::BuildVector && dag.constant(dag.operand(v1, lane as usize)).is_none() {
        return Some(dag.get_node(ISD::Target(aarch64_isd::DUP), vt, &[dag.operand(v1, lane as usize)]));
    }
    // `constructDup`: `DUPLANE` of the lane of the vector. DEVIATE VEC1 arm64
    // 2027-01-14 (closes when class row VEC lands; re-measure by 2027-01-07,
    // owner arm64): only a 128-bit source of the result's own type; the pin
    // also widens a 64-bit one and extracts a lane from a wider one.
    if dag.value_type(v1) != vt || vt.size_in_bits() != 128 {
        return None;
    }
    let opcode = match vt.element().size_in_bits() {
        8 => aarch64_isd::DUPLANE8,
        16 => aarch64_isd::DUPLANE16,
        32 => aarch64_isd::DUPLANE32,
        _ => aarch64_isd::DUPLANE64,
    };
    let index = dag.get_constant(lane as u128, EVT::I64);
    Some(dag.get_node(ISD::Target(opcode), vt, &[v1, index]))
}

/// The constant every lane of `operand` is, at the lane's width
/// (`isConstantSplatVector`): a `BUILD_VECTOR` of equal constants.
fn splat_constant(
    dag: &SelectionDAG,
    operand: SDValue,
) -> Option<u64> {
    if dag.opcode(operand) != ISD::BuildVector {
        return None;
    }
    let bits = dag.value_type(operand).element().size_in_bits();
    let lanes = dag.node(operand).ops.clone();
    let first = lane_constant(dag, *lanes.first()?, bits)?;
    lanes.iter().all(|&lane| lane_constant(dag, lane, bits) == Some(first)).then_some(first)
}

/// `LowerVectorSRA_SRL_SHL`
/// ([L18181](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L18181)):
/// a shift by a constant splat is `VSHL`, `VLSHR` or `VASHR` of the immediate
/// (`isVShiftLImm`: `0 <= n < esize`; `isVShiftRImm`: `1 <= n <= esize`).
///
/// DEVIATE VEC4: a shift by a vector that is no constant splat is the pin's
/// `ushl`/`sshl` intrinsic (and, to the right, of the negated amount), which
/// the DAG here has no node for; it is declined and unrolled lane by lane. The
/// loop vectorizer widens only shifts by a constant. Exit: LV-X3, 2026-11-20.
pub fn lower_vector_shift(
    dag: &mut SelectionDAG,
    op: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(op);
    if !dag.value_type(dag.operand(op, 1)).is_vector() {
        return Some(op);
    }
    let esize = u64::from(vt.element().size_in_bits());
    let amount = splat_constant(dag, dag.operand(op, 1))?;
    let value = dag.operand(op, 0);
    let (opcode, valid) = match dag.opcode(op) {
        ISD::Shl => (aarch64_isd::VSHL, amount < esize),
        ISD::Srl => (aarch64_isd::VLSHR, (1..=esize).contains(&amount)),
        ISD::Sra => (aarch64_isd::VASHR, (1..=esize).contains(&amount)),
        _ => return None,
    };
    if !valid {
        return None;
    }
    let count = dag.get_constant_with(u128::from(amount), EVT::I32, true, false);
    let flags = dag.node(op).flags;
    Some(dag.get_node_flags(ISD::Target(opcode), vt, &[value, count], flags))
}

/// `performVectorExtCombine`
/// ([L21463](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L21463)):
/// an operation on two extensions of one narrow type, in a vector wider than a
/// register, is made at half the width and extended.
pub fn perform_vector_ext_combine(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    if !vt.is_vector() || vt.size_in_bits() <= 128 {
        return None;
    }
    let (op0, op1) = (dag.operand(node, 0), dag.operand(node, 1));
    let is_extend = |dag: &SelectionDAG, op: SDValue| matches!(dag.opcode(op), ISD::ZeroExtend | ISD::SignExtend);
    if !is_extend(dag, op0) || !is_extend(dag, op1) {
        return None;
    }
    let (n0, n1) = (dag.operand(op0, 0), dag.operand(op1, 0));
    if dag.value_type(n0) != dag.value_type(n1) {
        return None;
    }
    let opcode = dag.opcode(node);
    if opcode == ISD::Mul && dag.opcode(op0) != dag.opcode(op1) {
        return None;
    }
    let (from, to) = (dag.value_type(n0).element().size_in_bits(), vt.element().size_in_bits());
    if !((to == 32 && from == 8) || (to == 64 && (from == 8 || from == 16))) {
        return None;
    }
    let half = EVT::Simple(MVT::vector(MVT::integer(to / 2)?, vt.lanes())?);
    let new0 = dag.get_node(dag.opcode(op0), half, &[n0]);
    let new1 = dag.get_node(dag.opcode(op1), half, &[n1]);
    let narrow = dag.get_node(opcode, half, &[new0, new1]);
    let extend = if opcode == ISD::Mul { dag.opcode(op0) } else { ISD::SignExtend };
    Some(dag.get_node(extend, vt, &[narrow]))
}

/// `convertMulToShlAdd`
/// ([L6164](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L6164)):
/// a multiply of a `v2i64` by a splat of `2^n` plus or minus `2^m` is shifts
/// and an add or subtract.
fn convert_mul_to_shl_add(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    let splat = splat_constant(dag, dag.operand(node, 1))? as i64;
    let negative = splat < 0;
    let mut value = splat.unsigned_abs();
    if value == 0 {
        return None;
    }
    let zeros = value.trailing_zeros();
    value >>= zeros;
    let (math, shift) = if (value - 1).is_power_of_two() {
        (ISD::Add, (value - 1).ilog2())
    } else if (value + 1).is_power_of_two() {
        (ISD::Sub, (value + 1).ilog2())
    } else {
        return None;
    };
    let lhs = dag.operand(node, 0);
    let amount = dag.get_constant(u128::from(shift + zeros), vt);
    let shifted = dag.get_node(ISD::Shl, vt, &[lhs, amount]);
    let low = if zeros != 0 {
        let amount = dag.get_constant(u128::from(zeros), vt);
        dag.get_node(ISD::Shl, vt, &[lhs, amount])
    } else {
        lhs
    };
    let combined = dag.get_node(math, vt, &[shifted, low]);
    Some(if negative { dag.get_negative(combined, vt) } else { combined })
}

/// `getReductionSDNode`
/// ([L18320](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L18320)):
/// the across-lanes node on the vector, then its lane 0.
fn reduction_node(
    dag: &mut SelectionDAG,
    opcode: u16,
    node: SDValue,
) -> SDValue {
    let vector = dag.operand(node, 0);
    let reduced = dag.get_node(ISD::Target(opcode), dag.value_type(vector), &[vector]);
    // DEVIATE VEC9 arm64 2027-01-14 (closes when class row VEC lands;
    // re-measure by 2027-01-07, owner arm64): the pin takes lane 0 of a
    // 64-bit result by `EXTRACT_VECTOR_ELT` of the widened vector; no
    // 64-bit vector is extracted from here, so the register is read whole
    // (`fmov`), the same instruction the pin ends on.
    if dag.value_type(vector).size_in_bits() == 64 {
        let whole = dag.get_node(ISD::BitCast, EVT::I64, &[reduced]);
        return dag.get_any_ext_or_trunc(whole, dag.value_type(node));
    }
    let lane = dag.get_constant(0, EVT::I64);
    dag.get_node(ISD::ExtractElement, dag.value_type(node), &[reduced, lane])
}

/// `getVectorBitwiseReduce`
/// ([L18327](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L18327)):
/// the halves combined as one 64-bit value, whose own halves are then
/// combined by shifts until one lane is left.
///
/// DEVIATE VEC8-REDUCE arm64 2027-01-14 (closes when class row VEC lands;
/// re-measure by 2027-01-07, owner arm64): the pin splits a 128-bit vector into
/// two 64-bit vectors (`and v0.8b`); there are none here, so the two `i64`
/// lanes are taken and combined as scalars. The same instructions, in another
/// order and register file.
fn bitwise_reduce(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let base = dag.opcode(node).vec_reduce_base_opcode()?;
    let vector = dag.operand(node, 0);
    let vector_vt = dag.value_type(vector);
    let element = vector_vt.element();
    let lanes = vector_vt.lanes();
    // A 64-bit vector is the one `i64` already; a 128-bit one is two, combined.
    let (mut scalar, mut shift) = if vector_vt.size_in_bits() == 64 {
        (dag.get_node(ISD::BitCast, EVT::I64, &[vector]), lanes / 2)
    } else {
        let wide = EVT::Simple(MVT::V2I64);
        let quad = if vector_vt == wide { vector } else { dag.get_node(ISD::BitCast, wide, &[vector]) };
        let lane = |dag: &mut SelectionDAG, at: u128| {
            let index = dag.get_constant(at, EVT::I64);
            dag.get_node(ISD::ExtractElement, EVT::I64, &[quad, index])
        };
        let (low, high) = (lane(dag, 0), lane(dag, 1));
        // `NumElems / 2` of the 64-bit half.
        (dag.get_node(base, EVT::I64, &[low, high]), lanes / 4)
    };
    while shift > 0 {
        let amount = dag.get_constant(u128::from(shift * element.size_in_bits()), EVT::I64);
        let shifted = dag.get_node(ISD::Srl, EVT::I64, &[scalar, amount]);
        scalar = dag.get_node(base, EVT::I64, &[scalar, shifted]);
        shift /= 2;
    }
    let result = dag.get_any_ext_or_trunc(scalar, element);
    Some(dag.get_any_ext_or_trunc(result, dag.value_type(node)))
}

/// A `v2i32` reduction: the register read whole, its two lanes combined as
/// scalars.
///
/// DEVIATE VEC10 arm64 2027-01-14 (closes when class row VEC lands; re-measure
/// by 2027-01-07, owner arm64): the pin selects `ADDPv2i32`/`SMAXPv2i32` and
/// reads lane 0; the pairwise forms of a 64-bit vector are not here, so `fmov`,
/// `lsr` and the scalar operation take their place (the same result, more
/// instructions).
fn pair_reduce(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> SDValue {
    let base = dag.opcode(node).vec_reduce_base_opcode().expect("a reduction");
    let whole = dag.get_node(ISD::BitCast, EVT::I64, &[dag.operand(node, 0)]);
    let low = dag.get_node(ISD::Truncate, EVT::I32, &[whole]);
    let amount = dag.get_constant(32, EVT::I64);
    let shifted = dag.get_node(ISD::Srl, EVT::I64, &[whole, amount]);
    let high = dag.get_node(ISD::Truncate, EVT::I32, &[shifted]);
    let both = dag.get_node(base, EVT::I32, &[low, high]);
    dag.get_any_ext_or_trunc(both, dag.value_type(node))
}

/// `AArch64TargetLowering::LowerVECREDUCE`
/// ([L18443](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L18443)),
/// the NEON arm: `LowerReductionToSVE` answers none with SVE off, and there
/// are no float reductions.
pub fn lower_vec_reduce(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let across_lanes = match dag.opcode(node) {
        ISD::VecReduceAnd | ISD::VecReduceOr | ISD::VecReduceXor => return bitwise_reduce(dag, node),
        _ if dag.value_type(dag.operand(node, 0)) == EVT::Simple(MVT::V2I32) => return Some(pair_reduce(dag, node)),
        ISD::VecReduceAdd => aarch64_isd::UADDV,
        ISD::VecReduceSMax => aarch64_isd::SMAXV,
        ISD::VecReduceSMin => aarch64_isd::SMINV,
        ISD::VecReduceUMax => aarch64_isd::UMAXV,
        ISD::VecReduceUMin => aarch64_isd::UMINV,
        _ => return None,
    };
    Some(reduction_node(dag, across_lanes, node))
}

/// `LowerMinMax` for the NEON `v2i64` (no `smax.2d`): "`setcc`, then `select`".
pub fn lower_min_max(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let code = match dag.opcode(node) {
        ISD::SMax => CondCode::SetGt,
        ISD::SMin => CondCode::SetLt,
        ISD::UMax => CondCode::SetUGt,
        ISD::UMin => CondCode::SetULt,
        _ => return None,
    };
    let vt = dag.value_type(node);
    let (lhs, rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    let cond = dag.get_setcc(vt.change_vector_element_type_to_integer(), lhs, rhs, code);
    // `DAG.getSelect` makes a `VSELECT` of a vector condition.
    Some(dag.get_node(ISD::VSelect, vt, &[cond, lhs, rhs]))
}

/// `changeVectorFPCCToAArch64CC`: the condition, a second one to OR with it,
/// and whether the mask is inverted at the end.
fn vector_fp_cc(code: CondCode) -> (u128, Option<u128>, bool) {
    use super::lowering::cc;
    match code {
        CondCode::SetUo => (cc::MI, Some(cc::GE), true),
        CondCode::SetO => (cc::MI, Some(cc::GE), false),
        CondCode::SetLe => (cc::LS, None, false),
        CondCode::SetLt => (cc::MI, None, false),
        // "All of the compare-mask comparisons are ordered, but we can switch
        // between the two by a double inversion. E.g. ULE == !OGT."
        CondCode::SetUEq | CondCode::SetULt | CondCode::SetULe | CondCode::SetUGt | CondCode::SetUGe => {
            let (first, second) = super::lowering::fp_cc(code.inverse_float());
            (first, second, true)
        }
        _ => {
            let (first, second) = super::lowering::fp_cc(code);
            (first, second, false)
        }
    }
}

/// `emitVectorComparison`: the mask of one natural condition, if the compare
/// instructions have it.
fn emit_vector_comparison(
    dag: &mut SelectionDAG,
    lhs: SDValue,
    rhs: SDValue,
    code: u128,
    no_nans: bool,
    vt: EVT,
) -> Option<SDValue> {
    use super::lowering::cc;
    let compare = |dag: &mut SelectionDAG, opcode: u16, a: SDValue, b: SDValue| {
        Some(dag.get_node(ISD::Target(opcode), vt, &[a, b]))
    };
    match code {
        cc::NE => {
            let equal = dag.get_node(ISD::Target(aarch64_isd::FCMEQ), vt, &[lhs, rhs]);
            Some(dag.get_not(equal, vt))
        }
        cc::EQ => compare(dag, aarch64_isd::FCMEQ, lhs, rhs),
        cc::GE => compare(dag, aarch64_isd::FCMGE, lhs, rhs),
        cc::GT => compare(dag, aarch64_isd::FCMGT, lhs, rhs),
        // "If we ignore NaNs then we can use the LS (MI) implementation."
        cc::LE if !no_nans => None,
        cc::LE | cc::LS => compare(dag, aarch64_isd::FCMGE, rhs, lhs),
        cc::LT if !no_nans => None,
        cc::LT | cc::MI => compare(dag, aarch64_isd::FCMGT, rhs, lhs),
        _ => None,
    }
}

/// `LowerVSETCC`: an integer compare is selected as it is, by the `CMEQ`,
/// `CMGT`, ... fragments over `SETCC`; a float one is the `FCMEQ`, `FCMGE`,
/// `FCMGT` masks of its condition, OR-ed and inverted as the condition needs.
pub fn lower_vsetcc(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (mut lhs, mut rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    if dag.value_type(lhs).element().is_integer() {
        return Some(node);
    }
    let mut code = super::lowering::cond_of(dag, dag.operand(node, 2));
    let vt = dag.value_type(node);
    let compare_vt = dag.value_type(lhs).change_vector_element_type_to_integer();
    // "Lower isnan(x) | isnan(never-nan) to x != x. Lower !isnan(x) &
    // !isnan(never-nan) to x == x."
    if matches!(code, CondCode::SetUo | CondCode::SetO) {
        let one_nan = if lhs == rhs {
            true
        } else if dag.is_known_never_nan(rhs, false) {
            rhs = lhs;
            true
        } else if dag.is_known_never_nan(lhs, false) {
            lhs = rhs;
            true
        } else {
            false
        };
        if one_nan {
            code = if code == CondCode::SetUo { CondCode::SetUNe } else { CondCode::SetOEq };
        }
    }
    let (first, second, invert) = vector_fp_cc(code);
    let no_nans = dag.node(node).flags.has(SDNodeFlags::NO_NANS);
    let mut mask = emit_vector_comparison(dag, lhs, rhs, first, no_nans, compare_vt)?;
    if let Some(second) = second {
        let other = emit_vector_comparison(dag, lhs, rhs, second, no_nans, compare_vt)?;
        mask = dag.get_node(ISD::Or, compare_vt, &[mask, other]);
    }
    let mask = dag.get_sext_or_trunc(mask, vt);
    Some(if invert { dag.get_not(mask, vt) } else { mask })
}

/// `tryLowerSmallVectorExtLoad`
/// ([L8126](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L8126)):
/// an extending load of a vector that is 16 or 32 bits wide in memory (`v2i8`,
/// `v4i8`, `v2i16`) is one scalar load into a vector register, then widened by
/// extensions in registers. DEVIATE VEC12 arm64 2027-01-14 (closes when class
/// row VEC lands; re-measure by 2027-01-07, owner arm64): there is no `f16`
/// here, so `v2i8` is a halfword integer load. A volatile access is declined as
/// the pin's `isEligibleForSmallVectorLoadOpt` does.
pub fn lower_small_vector_ext_load(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let NodeData::Mem(info) = dag.node(node).data else { return None };
    let (result, mem) = (dag.value_type(node), info.mem_vt);
    if info.volatile || info.ordering.is_some() || !mem.is_vector() || !matches!(mem.size_in_bits(), 16 | 32) {
        return None;
    }
    let extend = match info.ext? {
        LoadExt::ExtLoad | LoadExt::ZExtLoad => ISD::ZeroExtend,
        LoadExt::SExtLoad => ISD::SignExtend,
    };
    let (chain, ptr) = (dag.operand(node, 0), dag.operand(node, 1));
    let scalar_info = llrm_codegen::backend::selectiondag::dag::MemInfo { ext: None, ..info };
    let (scalar, into) = if mem.size_in_bits() == 16 {
        let halfword = llrm_codegen::backend::selectiondag::dag::MemInfo { mem_vt: EVT::I16, ..scalar_info };
        (dag.get_ext_load(LoadExt::ExtLoad, EVT::I32, chain, ptr, halfword), MVT::V8I16)
    } else {
        let word = EVT::Simple(MVT::F32);
        let word_info = llrm_codegen::backend::selectiondag::dag::MemInfo { mem_vt: word, ..scalar_info };
        (dag.get_load(word, chain, ptr, word_info), MVT::V4F32)
    };
    let to_vector = dag.get_node(ISD::ScalarToVector, EVT::Simple(into), &[scalar]);
    let source_bits = mem.element().size_in_bits();
    let mut current_bits = source_bits;
    let mut lanes = 128 / source_bits;
    let integer = |bits: u32, lanes: u32| MVT::integer(bits).and_then(|lane| MVT::vector(lane, lanes)).map(EVT::Simple);
    let mut res = dag.get_node(ISD::BitCast, integer(source_bits, lanes)?, &[to_vector]);
    let zero = dag.get_constant(0, EVT::I64);
    let destination_bits = result.element().size_in_bits();
    while current_bits < destination_bits {
        if dag.value_type(res).size_in_bits() >= 128 {
            lanes /= 2;
            res = dag.get_node(ISD::ExtractSubvector, integer(current_bits, lanes)?, &[res, zero]);
        }
        current_bits *= 2;
        res = dag.get_node(extend, integer(current_bits, lanes)?, &[res]);
    }
    if lanes != result.lanes() {
        res = dag.get_node(ISD::ExtractSubvector, integer(current_bits, result.lanes())?, &[res, zero]);
    }
    let chain_out = SDValue { node: scalar.node, res: 1 };
    Some(dag.get_node_multi(ISD::MergeValues, &[result, EVT::OTHER], &[res, chain_out]))
}

/// `LowerTruncateVectorStore`
/// ([L7774](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L7774)):
/// `v4i16` stored as `v4i8` is widened to `v8i16`, narrowed to `v8i8` (`xtn`),
/// and its low word stored.
pub fn lower_truncate_vector_store(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    use llrm_codegen::backend::selectiondag::NodeData;
    let NodeData::Mem(info) = dag.node(node).data else { return None };
    let (chain, value, ptr) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    if info.volatile
        || info.ordering.is_some()
        || dag.value_type(value) != EVT::Simple(MVT::V4I16)
        || info.mem_vt != EVT::Simple(MVT::V4I8)
    {
        return None;
    }
    let poison = dag.get_poison(EVT::I16);
    let poison_vec = dag.get_node(ISD::BuildVector, EVT::Simple(MVT::V4I16), &[poison; 4]);
    let wide = dag.get_node(ISD::ConcatVectors, EVT::Simple(MVT::V8I16), &[value, poison_vec]);
    let narrow = dag.get_node(ISD::Truncate, EVT::Simple(MVT::V8I8), &[wide]);
    let words = dag.get_node(ISD::BitCast, EVT::Simple(MVT::V2I32), &[narrow]);
    let zero = dag.get_constant(0, EVT::I64);
    let word = dag.get_node(ISD::ExtractElement, EVT::I32, &[words, zero]);
    Some(dag.get_store(
        chain,
        word,
        ptr,
        llrm_codegen::backend::selectiondag::dag::MemInfo { mem_vt: EVT::I32, ..info },
    ))
}

/// `combineToExtendBoolVectorInReg`
/// ([L25986](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L25986)):
/// an extension of a `vXi1` that is a bitcast of the scalar `bits` is the
/// scalar broadcast to the lanes, each lane masked to its bit and compared.
fn extend_bool_vector_in_reg(
    dag: &mut SelectionDAG,
    opcode: ISD,
    vt: EVT,
    bits: SDValue,
) -> Option<SDValue> {
    let lane = vt.element();
    let (lane_bits, lanes) = (lane.size_in_bits(), vt.lanes());
    if !matches!(lane_bits, 8 | 16 | 32 | 64) {
        return None;
    }
    let scalar = dag.value_type(bits);
    if !scalar.is_integer() || scalar.size_in_bits() != lanes {
        return None;
    }
    let vec = if lanes > lane_bits {
        // the scalar is wider than a lane: split into sections, each section
        // broadcast to the lanes it holds
        if lanes % lane_bits != 0 {
            return None;
        }
        let scale = (lanes / lane_bits) as usize;
        let lane_mvt = MVT::integer(scalar.size_in_bits())?;
        let broadcast = EVT::vector(lane_mvt, lane_bits);
        let vec = dag.get_node(ISD::ScalarToVector, broadcast, &[bits]);
        let vec = dag.get_node(ISD::BitCast, vt, &[vec]);
        let mask: Vec<i32> = (0..scale as i32).flat_map(|section| vec![section; lane_bits as usize]).collect();
        dag.get_vector_shuffle(vt, vec, vec, &mask)
    } else {
        // a narrower scalar is any-extended: its upper bits are not looked at
        let widened = dag.get_any_ext_or_trunc(bits, lane);
        dag.get_splat_build_vector(vt, widened)
    };
    let masks: Vec<SDValue> = (0..lanes).map(|at| dag.get_constant(1u128 << (at % lane_bits), lane)).collect();
    let bit_mask = dag.get_build_vector(vt, &masks);
    let vec = dag.get_node(ISD::And, vt, &[vec, bit_mask]);
    let condition = EVT::vector(MVT::I1, lanes);
    let vec = dag.get_setcc(condition, vec, bit_mask, CondCode::SetEq);
    let vec = dag.get_sext_or_trunc(vec, vt);
    if opcode == ISD::SignExtend {
        return Some(vec);
    }
    let shift = dag.get_constant(u128::from(lane_bits - 1), lane);
    let shifts = dag.get_splat_build_vector(vt, shift);
    Some(dag.get_node(ISD::Srl, vt, &[vec, shifts]))
}

/// `performExtendToBoolVectorLoadCombine`
/// ([L26112](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L26112)):
/// an extension of a `vXi1` load is a load of the bits as one integer,
/// bitcast back, then `extend_bool_vector_in_reg`.
fn extend_bool_vector_load(
    dag: &mut SelectionDAG,
    node: SDValue,
    vt: EVT,
) -> Option<SDValue> {
    use llrm_codegen::backend::selectiondag::NodeData;
    let load = dag.operand(node, 0);
    let NodeData::Mem(info) = dag.node(load).data else { return None };
    if dag.opcode(load) != ISD::Load
        || info.ext.is_some()
        || !dag.value_type(load).is_vector()
        || dag.value_type(load).element() != EVT::I1
        || !vt.is_vector()
        || !dag.has_one_use_of_value(load)
        || !info.is_simple()
    {
        return None;
    }
    let (lanes, lane_bits) = (vt.lanes(), vt.element().size_in_bits());
    if !(lanes <= lane_bits || lanes % lane_bits == 0) {
        return None;
    }
    let scalar_vt = EVT::integer(lanes);
    let (chain, ptr) = (dag.operand(load, 0), dag.operand(load, 1));
    let scalar = dag.get_load(
        scalar_vt,
        chain,
        ptr,
        llrm_codegen::backend::selectiondag::dag::MemInfo { mem_vt: scalar_vt, ..info },
    );
    let result = extend_bool_vector_in_reg(dag, dag.opcode(node), vt, scalar)?;
    dag.replace_all_uses_with(SDValue { node: load.node, res: 1 }, SDValue { node: scalar.node, res: 1 });
    Some(result)
}

/// The extension combines of `performExtendCombine`
/// ([L26172](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L26172))
/// for a `vXi1` operand, before the operations are legalized.
pub fn extend_bool_vector_combine(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    if !vt.is_vector() {
        return None;
    }
    let operand = dag.operand(node, 0);
    let from = dag.value_type(operand);
    if !from.is_vector() || from.element() != EVT::I1 {
        return None;
    }
    if dag.opcode(operand) == ISD::BitCast {
        let bits = dag.operand(operand, 0);
        return extend_bool_vector_in_reg(dag, dag.opcode(node), vt, bits);
    }
    extend_bool_vector_load(dag, node, vt)
}

/// `isZerosVector`
/// ([L3796](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L3796)).
fn is_zeros_vector(
    dag: &SelectionDAG,
    value: SDValue,
) -> bool {
    if dag.is_build_vector_all(value, false) {
        return true;
    }
    let mut value = value;
    while dag.opcode(value) == ISD::BitCast {
        value = dag.operand(value, 0);
    }
    dag.opcode(value) == ISD::Target(aarch64_isd::DUP) && dag.is_null_constant(dag.operand(value, 0))
}

/// The `CMTST` fold of `performSETCCCombine`
/// ([L29633](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L29633)):
/// `setcc (and X, Y), 0, seteq` is `not (cmtst X, Y)`, after the operations are
/// legalized (a `setne` is a `seteq` by then).
pub fn cmtst_combine(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (lhs, rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    let compare_vt = dag.value_type(lhs);
    if !compare_vt.is_vector()
        || !compare_vt.element().is_integer()
        || super::lowering::cond_of(dag, dag.operand(node, 2)) != CondCode::SetEq
        || dag.opcode(lhs) != ISD::And
        || !is_zeros_vector(dag, rhs)
    {
        return None;
    }
    let (x, y) = (dag.operand(lhs, 0), dag.operand(lhs, 1));
    let test = dag.get_node(ISD::Target(aarch64_isd::CMTST), compare_vt, &[x, y]);
    Some(dag.get_not(test, compare_vt))
}

/// `tryGetOriginalBoolVectorType`
/// ([L27430](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L27430)):
/// the type a `vXi1` was compared or truncated from, if one type is found.
fn original_bool_vector_type(
    dag: &SelectionDAG,
    op: SDValue,
    depth: u32,
) -> Option<EVT> {
    if depth > 3 {
        return None;
    }
    if matches!(dag.opcode(op), ISD::SetCC | ISD::Truncate) {
        return Some(dag.value_type(dag.operand(op, 0)));
    }
    let vt = dag.value_type(op);
    let mut base = None;
    for at in 0..dag.node(op).ops.len() {
        let operand = dag.operand(op, at);
        if dag.value_type(operand) != vt {
            continue;
        }
        let found = original_bool_vector_type(dag, operand, depth + 1);
        match base {
            None => base = found,
            Some(_) if found != base => return None,
            Some(_) => {}
        }
    }
    base
}

/// `vectorToScalarBitmask`
/// ([L27523](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L27523)):
/// the `vXi1` as the scalar of its bits: each lane's bit, added across the
/// lanes. Little-endian only.
fn vector_to_scalar_bitmask(
    dag: &mut SelectionDAG,
    comparison: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(comparison);
    let lanes = vt.lanes();
    if !matches!(lanes, 2 | 4 | 8 | 16) || vt.element() != EVT::I1 {
        return None;
    }
    let canonical = |lanes: u32| EVT::vector(MVT::integer((64 / lanes).max(8)).unwrap(), lanes);
    let mut wide = match original_bool_vector_type(dag, comparison, 0) {
        Some(original @ EVT::Simple(_)) => original,
        _ => canonical(lanes),
    }
    .change_vector_element_type_to_integer();
    // the bitmask depends on the lane count only: lanes narrowed to fill one
    // 128-bit register rather than spilled
    if wide.size_in_bits() > 128 {
        let narrowed = 128 / lanes;
        if narrowed < 8 {
            return None;
        }
        wide = EVT::vector(MVT::integer(narrowed)?, lanes);
    }
    let comparison = dag.get_sext_or_trunc(comparison, wide);
    if wide == EVT::Simple(MVT::V16I8) {
        // 16 lanes, 8 positional bits per halfword of the result: the
        // pairwise adds of a mask holding 1..128 in each half cannot carry
        let masks: Vec<SDValue> = (0..16).map(|at| dag.get_constant(1u128 << (at % 8), EVT::I32)).collect();
        let mask = dag.get_build_vector(wide, &masks);
        let mut bits = dag.get_node(ISD::And, wide, &[comparison, mask]);
        for _ in 0..3 {
            bits = dag.get_node(ISD::Target(aarch64_isd::ADDP), wide, &[bits, bits]);
        }
        let halves = dag.get_node(ISD::BitCast, EVT::Simple(MVT::V8I16), &[bits]);
        let zero = dag.get_constant(0, EVT::I64);
        return Some(dag.get_node(ISD::ExtractElement, EVT::I32, &[halves, zero]));
    }
    let masks: Vec<SDValue> = (0..lanes).map(|at| dag.get_constant(1u128 << at, EVT::I64)).collect();
    let mask = dag.get_build_vector(wide, &masks);
    let bits = dag.get_node(ISD::And, wide, &[comparison, mask]);
    let result = EVT::integer(lanes.max(wide.element().size_in_bits()));
    Some(dag.get_node(ISD::VecReduceAdd, result, &[bits]))
}

/// `combineBoolVectorAndTruncateStore`
/// ([L27733](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L27733)):
/// a vector stored to `vXi1` memory is stored as the integer of its bits.
/// DEVIATE VEC13 arm64 2027-01-14 (closes when class row VEC lands; re-measure
/// by 2027-01-07, owner arm64): the sum is moved to a general register to be
/// stored (`fmov`, `strb`), not stored from its lane (`str b`):
/// `performSTORECombine`'s extract-subreg arm
/// ([L27990](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L27990))
/// needs `MVT::aarch64mfp8` and `EXTRACT_SUBREG`, which this DAG has not.
pub fn store_bool_vector_combine(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    use llrm_codegen::backend::selectiondag::NodeData;
    let NodeData::Mem(info) = dag.node(node).data else { return None };
    let (chain, value, ptr) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    let vt = dag.value_type(value);
    if !vt.is_vector()
        || vt == info.mem_vt
        || !info.mem_vt.is_vector()
        || info.mem_vt.element() != EVT::I1
        || dag.opcode(value) == ISD::BuildVector
    {
        return None;
    }
    let truncated = dag.get_node(ISD::Truncate, info.mem_vt, &[value]);
    let bits = vector_to_scalar_bitmask(dag, truncated)?;
    let store_vt = EVT::integer(info.mem_vt.size_in_bits().next_multiple_of(8));
    let extended = dag.get_zext_or_trunc(bits, store_vt);
    Some(dag.get_store(
        chain,
        extended,
        ptr,
        llrm_codegen::backend::selectiondag::dag::MemInfo { mem_vt: store_vt, ..info },
    ))
}
