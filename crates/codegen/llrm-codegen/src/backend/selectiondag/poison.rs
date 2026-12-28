//! Whether a value can be undef or poison (the pin's
//! `SelectionDAG::isGuaranteedNotToBeUndefOrPoison` and
//! `canCreateUndefOrPoison`), and the two helpers they stand on:
//! `getValidMaximumShiftAmount` and `isKnownNeverZero`.
//!
//! # How it works
//! The combiner asks for undef or poison together, the one kind here.
//! [`guaranteed_not_undef_or_poison`] is the pin's switch: constants, frame
//! indexes, condition codes and `CopyFromReg` are never undef or poison; the
//! vector builders and shuffles ask the lanes they demand; the elementwise
//! nodes (and `select`, the shifts) hold when [`can_create_undef_or_poison`]
//! says the node makes none and their operands are not either. Any node the
//! tables do not name creates poison: a `load`, a target node (the target
//! hook's default). [`can_create_undef_or_poison`] lists the nodes that
//! make none on their own; a poison-generating flag (`nuw`, `nsw`, `exact`,
//! `disjoint`, `nneg`, `nnan`, `ninf`, `samesign`, `inbounds`) makes poison
//! unless the flags are not considered.
//!
//! # Runs
//! `visitFREEZE` (a `freeze` of a value that is not undef or poison is the
//! value) and the push of a `freeze` through an operation, in the combiner.
//!
//! DEVIATE SD213 (owner translate, exit 2027-03-24, checked 2026-12-24, card
//! docs/working/deviation-card-x87-structural-2026-12-24.md): the nodes this
//! DAG has no opcode for (`abd`, `fminimum` and its kin, `insert_subvector`,
//! `splat_vector`, `vector_inreg` extensions) are not in the tables, and no
//! target hook adds to them (the pin's X86 and AArch64 hooks list target
//! nodes). Exit: each opcode joins the table with the node.
//!
//! # See also
//! LLVM's
//! [`isGuaranteedNotToBeUndefOrPoison`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/SelectionDAG.cpp#L5652)
//! and
//! [`canCreateUndefOrPoison`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/SelectionDAG.cpp#L5938).

use super::dag::{NodeData, SDNodeFlags, SDValue, SelectionDAG};
use super::fold::mask;
use super::isd::ISD;
use super::known_bits::{known_bits_at, num_sign_bits, scalar_bits};

/// `MaxRecursionDepth`.
const MAX_DEPTH: u32 = 6;

/// `SDNodeFlags::PoisonGeneratingFlags`.
const POISON_GENERATING: u16 = SDNodeFlags::NO_UNSIGNED_WRAP.0
    | SDNodeFlags::NO_SIGNED_WRAP.0
    | SDNodeFlags::EXACT.0
    | SDNodeFlags::DISJOINT.0
    | SDNodeFlags::NON_NEG.0
    | SDNodeFlags::NO_NANS.0
    | SDNodeFlags::NO_INFS.0
    | SDNodeFlags::SAME_SIGN.0
    | SDNodeFlags::IN_BOUNDS.0;

/// `DemandedElts`: bit `i` is lane `i`; a scalar has the one lane 0. A
/// vector of more than 128 lanes has no mask, and is taken as it can be
/// undef or poison.
#[derive(Clone, Copy)]
pub(super) struct Lanes(pub(super) u128);

impl Lanes {
    pub(super) fn of(count: u32) -> Option<Lanes> {
        (count <= 128).then(|| Lanes(mask(count)))
    }

    /// `getDemandAllEltsMask`.
    pub(super) fn all(
        dag: &SelectionDAG,
        value: SDValue,
    ) -> Option<Lanes> {
        let vt = dag.value_type(value);
        if vt.is_vector() { Lanes::of(vt.lanes()) } else { Some(Lanes(1)) }
    }

    pub(super) fn has(
        self,
        lane: u32,
    ) -> bool {
        lane < 128 && self.0 >> lane & 1 != 0
    }

    /// `extractBits(count, from)`.
    fn extract(
        self,
        from: u32,
        count: u32,
    ) -> Lanes {
        Lanes(if from >= 128 { 0 } else { (self.0 >> from) & mask(count) })
    }
}

/// `APIntOps::ScaleBitMask`: the lanes of `from` lanes as `to` lanes (each
/// lane split into, or the lanes joined into, one).
fn scale_mask(
    lanes: Lanes,
    from: u32,
    to: u32,
) -> Lanes {
    let mut scaled = 0u128;
    if to >= from {
        let by = to / from;
        for lane in (0..from).filter(|&lane| lanes.has(lane)) {
            scaled |= mask(by) << (lane * by);
        }
    } else {
        let by = from / to;
        for lane in 0..to {
            if lanes.extract(lane * by, by).0 != 0 {
                scaled |= 1 << lane;
            }
        }
    }
    Lanes(scaled)
}

/// `getShuffleDemandedElts` without undef lanes: the lanes of each shuffle
/// operand the demanded result lanes read, or `None` when one reads an undef
/// mask element.
pub(super) fn shuffle_demanded(
    mask: &[i32],
    demanded: Lanes,
) -> Option<(Lanes, Lanes)> {
    let width = mask.len() as i32;
    let (mut lhs, mut rhs) = (0u128, 0u128);
    for (lane, &element) in mask.iter().enumerate() {
        if !demanded.has(lane as u32) {
            continue;
        }
        match element {
            ..0 => return None,
            at if at < width => lhs |= 1 << at,
            at => rhs |= 1 << (at - width),
        }
    }
    Some((Lanes(lhs), Lanes(rhs)))
}

/// `peekThroughInsertVectorElt`: past the lanes a constant-index insert sets
/// and nobody demands.
fn peek_through_inserts(
    dag: &SelectionDAG,
    mut vector: SDValue,
    demanded: Lanes,
) -> SDValue {
    while dag.opcode(vector) == ISD::InsertVectorElt {
        let source = dag.operand(vector, 0);
        let lanes = dag.value_type(source).lanes();
        match dag.constant(dag.operand(vector, 2)) {
            Some(at) if at < u128::from(lanes) && !demanded.has(at as u32) => vector = source,
            _ => break,
        }
    }
    vector
}

/// What a caller takes as defined beyond the pin's table.
///
/// DEVIATE SD213-OS (owner translate, exit 2027-03-24, checked 2026-12-24): at
/// `-Os` the combiner takes a load through a defined pointer as defined, as the
/// list before the translation did (`wrapv_overflow_check`: +3 B at x86_16, +1
/// B at x86_32 with the pin's table, which has no `LOAD`). Exit: re-measure on
/// the 230-EXE gate at every pin move; closes when the translated form is no
/// larger on the gate.
#[derive(Clone, Copy, Default)]
pub struct Assume {
    pub loads: bool,
}

/// `isGuaranteedNotToBeUndefOrPoison(Op, UndefOrPoison, Depth)`: the kind the
/// combiner asks for.
pub fn guaranteed_not_undef_or_poison(
    dag: &SelectionDAG,
    assume: Assume,
    op: SDValue,
    depth: u32,
) -> bool {
    if dag.opcode(op) == ISD::Freeze {
        return true;
    }
    Lanes::all(dag, op).is_some_and(|lanes| guaranteed_lanes(dag, assume, op, lanes, depth))
}

/// `isGuaranteedNotToBeUndefOrPoison(Op, DemandedElts, UndefOrPoison, Depth)`.
fn guaranteed_lanes(
    dag: &SelectionDAG,
    assume: Assume,
    op: SDValue,
    demanded: Lanes,
    depth: u32,
) -> bool {
    let opcode = dag.opcode(op);
    if opcode == ISD::Freeze {
        return true;
    }
    if depth >= MAX_DEPTH {
        return false;
    }
    if dag.constant(op).is_some() || dag.fp_constant(op).is_some() {
        return true;
    }
    // An operand asked as a whole: every lane it has.
    let whole = |operand: SDValue| guaranteed_not_undef_or_poison(dag, assume, operand, depth + 1);
    let lanes_of = |operand: SDValue, lanes: Lanes| guaranteed_lanes(dag, assume, operand, lanes, depth + 1);
    let creates = |lanes: Lanes| can_create_lanes(dag, op, lanes, true, depth);
    match opcode {
        // A `Register` leaf stands for the `CopyFromReg` of a built DAG: the
        // pin's table has no `Register` (it is only a copy's operand there).
        ISD::CondCodeNode
        | ISD::ValueType
        | ISD::FrameIndex
        | ISD::TargetFrameIndex
        | ISD::CopyFromReg
        | ISD::Register => true,
        ISD::Poison | ISD::Undef => false,
        ISD::BitCast => {
            let (source, from, to) = (dag.operand(op, 0), dag.value_type(dag.operand(op, 0)), dag.value_type(op));
            if !from.is_vector() || !to.is_vector() {
                return whole(source);
            }
            let (source_bits, dest_bits) = (from.element().size_in_bits(), to.element().size_in_bits());
            if source_bits == dest_bits {
                return lanes_of(source, demanded);
            }
            let (wide, narrow) = (source_bits.max(dest_bits), source_bits.min(dest_bits));
            if wide % narrow != 0 {
                return whole(source);
            }
            lanes_of(source, scale_mask(demanded, to.lanes(), from.lanes()))
        }
        ISD::BuildVector => {
            (0..dag.node(op).ops.len()).all(|at| !demanded.has(at as u32) || whole(dag.operand(op, at)))
        }
        ISD::ConcatVectors => {
            let sub = dag.value_type(dag.operand(op, 0)).lanes();
            (0..dag.node(op).ops.len()).all(|at| {
                let part = demanded.extract(at as u32 * sub, sub);
                part.0 == 0 || lanes_of(dag.operand(op, at), part)
            })
        }
        ISD::ExtractSubvector => {
            let source = dag.operand(op, 0);
            let total = dag.value_type(source).lanes();
            match dag.constant(dag.operand(op, 1)) {
                Some(at) if total <= 128 => {
                    let moved = if at >= 128 { 0 } else { demanded.0 << at };
                    lanes_of(source, Lanes(moved & mask(total)))
                }
                _ => false,
            }
        }
        ISD::ExtractElement => {
            let source = dag.operand(op, 0);
            let lanes = dag.value_type(source).lanes();
            match dag.constant(dag.operand(op, 1)) {
                Some(at) if at < u128::from(lanes) && lanes <= 128 => lanes_of(source, Lanes(1 << at)),
                _ => creates_nothing_from_operands(dag, assume, op, depth),
            }
        }
        ISD::InsertVectorElt => {
            let (vector, value) = (dag.operand(op, 0), dag.operand(op, 1));
            let lanes = dag.value_type(vector).lanes();
            match dag.constant(dag.operand(op, 2)) {
                Some(at) if at < u128::from(lanes) && lanes <= 128 => {
                    if demanded.has(at as u32) && !whole(value) {
                        return false;
                    }
                    let rest = Lanes(demanded.0 & !(1 << at));
                    rest.0 == 0 || lanes_of(peek_through_inserts(dag, vector, rest), rest)
                }
                _ => creates_nothing_from_operands(dag, assume, op, depth),
            }
        }
        ISD::ScalarToVector => {
            if demanded.0 > 1 {
                return false;
            }
            !demanded.has(0) || whole(dag.operand(op, 0))
        }
        // The load's value (not its chain) is defined where its pointer is.
        ISD::Load if assume.loads && op.res == 0 => whole(dag.operand(op, 1)),
        ISD::Select => {
            !creates(demanded)
                && whole(dag.operand(op, 0))
                && lanes_of(dag.operand(op, 1), demanded)
                && lanes_of(dag.operand(op, 2), demanded)
        }
        ISD::VectorShuffle => {
            let Some((lhs, rhs)) = shuffle_demanded(dag.shuffle_mask(op), demanded) else {
                return false;
            };
            (lhs.0 == 0 || lanes_of(dag.operand(op, 0), lhs)) && (rhs.0 == 0 || lanes_of(dag.operand(op, 1), rhs))
        }
        // The amount is checked by `can_create`, so the value is enough.
        ISD::Shl | ISD::Srl | ISD::Sra => !creates(demanded) && lanes_of(dag.operand(op, 0), demanded),
        ISD::BSwap
        | ISD::CtPop
        | ISD::BitReverse
        | ISD::And
        | ISD::Or
        | ISD::Xor
        | ISD::Add
        | ISD::Sub
        | ISD::Mul
        | ISD::SAddSat
        | ISD::UAddSat
        | ISD::SSubSat
        | ISD::USubSat
        | ISD::SShlSat
        | ISD::UShlSat
        | ISD::SMin
        | ISD::SMax
        | ISD::UMin
        | ISD::UMax
        | ISD::ZeroExtend
        | ISD::SignExtend
        | ISD::AnyExtend
        | ISD::Truncate
        | ISD::VSelect => {
            !creates(demanded) && (0..dag.node(op).ops.len()).all(|at| lanes_of(dag.operand(op, at), demanded))
        }
        _ => creates_nothing_from_operands(dag, assume, op, depth),
    }
}

/// The pin's closing `return`: the node makes none itself and no operand is
/// undef or poison (every lane of each).
fn creates_nothing_from_operands(
    dag: &SelectionDAG,
    assume: Assume,
    op: SDValue,
    depth: u32,
) -> bool {
    !can_create_undef_or_poison(dag, op, true, depth)
        && (0..dag.node(op).ops.len())
            .all(|at| guaranteed_not_undef_or_poison(dag, assume, dag.operand(op, at), depth + 1))
}

/// `canCreateUndefOrPoison(Op, UndefOrPoison, ConsiderFlags, Depth)`.
pub fn can_create_undef_or_poison(
    dag: &SelectionDAG,
    op: SDValue,
    consider_flags: bool,
    depth: u32,
) -> bool {
    Lanes::all(dag, op).is_none_or(|lanes| can_create_lanes(dag, op, lanes, consider_flags, depth))
}

/// `canCreateUndefOrPoison(Op, DemandedElts, UndefOrPoison, ConsiderFlags,
/// Depth)`.
fn can_create_lanes(
    dag: &SelectionDAG,
    op: SDValue,
    demanded: Lanes,
    consider_flags: bool,
    depth: u32,
) -> bool {
    if consider_flags && dag.node(op).flags.0 & POISON_GENERATING != 0 {
        return true;
    }
    match dag.opcode(op) {
        // An assertion makes poison where it fails.
        ISD::AssertSext | ISD::AssertZext => true,
        ISD::Freeze
        | ISD::ConcatVectors
        | ISD::ExtractSubvector
        | ISD::SAddSat
        | ISD::UAddSat
        | ISD::SSubSat
        | ISD::USubSat
        | ISD::MulHU
        | ISD::MulHS
        | ISD::AvgFloorS
        | ISD::AvgFloorU
        | ISD::AvgCeilS
        | ISD::AvgCeilU
        | ISD::SMin
        | ISD::SMax
        | ISD::SCmp
        | ISD::UMin
        | ISD::UMax
        | ISD::UCmp
        | ISD::And
        | ISD::Xor
        | ISD::Rotl
        | ISD::Rotr
        | ISD::FShl
        | ISD::FShr
        | ISD::BSwap
        | ISD::CtTz
        | ISD::CtLz
        | ISD::CtLs
        | ISD::CtPop
        | ISD::BitReverse
        | ISD::Parity
        | ISD::SignExtend
        | ISD::Truncate
        | ISD::SignExtendInReg
        | ISD::BitCast
        | ISD::BuildVector
        | ISD::BuildPair
        | ISD::FAbs
        | ISD::FRint
        | ISD::FCeil
        | ISD::FFloor
        | ISD::FTrunc
        | ISD::FNearbyInt
        | ISD::FRoundEven
        | ISD::FRound => false,
        // `abs(INT_MIN)` is `INT_MIN`.
        ISD::Abs => false,
        ISD::AbsMinPoison => num_sign_bits(dag, dag.operand(op, 0)) <= 1,
        // No poison on the result or the overflow flags.
        ISD::AddC
        | ISD::SubC
        | ISD::AddE
        | ISD::SubE
        | ISD::SAddO
        | ISD::SSubO
        | ISD::SMulO
        | ISD::SAddOCarry
        | ISD::SSubOCarry
        | ISD::UAddO
        | ISD::USubO
        | ISD::UMulO
        | ISD::UAddOCarry
        | ISD::USubOCarry => false,
        ISD::SelectCC | ISD::SetCC => {
            if dag.value_type(dag.operand(op, 0)).is_integer() {
                return false;
            }
            // An FP compare makes poison for a NaN or an infinity by its flags;
            // the codes with bit 4 set are the ones that do not care.
            let at = if dag.opcode(op) == ISD::SetCC { 2 } else { 4 };
            let NodeData::CondCode(code) = dag.node(dag.operand(op, at)).data else { return true };
            code as u32 & 0x10 != 0
        }
        // No poison except from the flags, handled above.
        ISD::Or
        | ISD::ZeroExtend
        | ISD::Select
        | ISD::VSelect
        | ISD::Add
        | ISD::Sub
        | ISD::Mul
        | ISD::FNeg
        | ISD::FAdd
        | ISD::FSub
        | ISD::FMul
        | ISD::FDiv
        | ISD::FRem
        | ISD::FCopySign
        | ISD::FMA
        | ISD::FpExtend
        | ISD::FMinNum
        | ISD::FMaxNum => false,
        // A shift by an amount that may be out of range makes poison.
        ISD::Shl | ISD::Srl | ISD::Sra => valid_maximum_shift_amount(dag, op, demanded, depth + 1).is_none(),
        ISD::CtTzZeroPoison | ISD::CtLzZeroPoison => {
            !known_never_zero(dag, dag.operand(op, 0), Lanes::all(dag, dag.operand(op, 0)), depth + 1)
        }
        // The upper lanes are poison.
        ISD::ScalarToVector => demanded.0 > 1,
        ISD::InsertVectorElt | ISD::ExtractElement => {
            let vector = dag.value_type(dag.operand(op, 0));
            let index = dag.operand(op, if dag.opcode(op) == ISD::InsertVectorElt { 2 } else { 1 });
            // `uge`: the index may be past the last lane.
            known_bits_at(dag, index, depth + 1).max_value() >= u128::from(vector.lanes())
        }
        ISD::VectorShuffle => {
            dag.shuffle_mask(op).iter().enumerate().any(|(lane, &element)| element < 0 && demanded.has(lane as u32))
        }
        _ => true,
    }
}

/// `getValidMaximumShiftAmount` through `getValidShiftAmountRange`: the
/// largest amount a shift's amount can take, when every amount it can take is
/// below the width; a constant, a build vector of constants (the demanded
/// lanes), or an amount whose known bits bound it.
fn valid_maximum_shift_amount(
    dag: &SelectionDAG,
    shift: SDValue,
    demanded: Lanes,
    depth: u32,
) -> Option<u128> {
    let width = u128::from(scalar_bits(dag.value_type(shift)));
    let amount = dag.operand(shift, 1);
    if let Some(constant) = dag.constant(amount) {
        return (constant < width).then_some(constant);
    }
    if dag.opcode(amount) == ISD::BuildVector {
        let mut largest = None;
        for at in (0..dag.node(amount).ops.len()).filter(|&at| demanded.has(at as u32)) {
            let Some(lane) = dag.constant(dag.operand(amount, at)) else {
                largest = None;
                break;
            };
            if lane >= width {
                return None;
            }
            largest = largest.max(Some(lane));
        }
        if largest.is_some() {
            return largest;
        }
    }
    let largest = known_bits_at(dag, amount, depth).max_value();
    (largest < width).then_some(largest)
}

/// `isKnownNeverZero(Op)`.
pub(super) fn is_known_never_zero(
    dag: &SelectionDAG,
    op: SDValue,
) -> bool {
    known_never_zero(dag, op, Lanes::all(dag, op), 0)
}

/// `isKnownNeverZero(Op, DemandedElts, Depth)`. `lanes` is `None` for a vector
/// of more lanes than a mask holds.
pub(super) fn known_never_zero(
    dag: &SelectionDAG,
    op: SDValue,
    lanes: Option<Lanes>,
    depth: u32,
) -> bool {
    let Some(demanded) = lanes else { return false };
    if depth >= MAX_DEPTH {
        return false;
    }
    let width = scalar_bits(dag.value_type(op));
    let nonzero_constant = |constant: u128| constant & mask(width) != 0;
    // `matchUnaryPredicate`: a constant, or a build vector of them.
    if let Some(constant) = dag.constant(op) {
        if nonzero_constant(constant) {
            return true;
        }
    } else if dag.opcode(op) == ISD::BuildVector
        && (0..dag.node(op).ops.len())
            .all(|at| !demanded.has(at as u32) || dag.constant(dag.operand(op, at)).is_some_and(nonzero_constant))
    {
        return true;
    }
    let again = |operand: SDValue, lanes: Lanes| known_never_zero(dag, operand, Some(lanes), depth + 1);
    let both = |a: usize, b: usize| again(dag.operand(op, a), demanded) && again(dag.operand(op, b), demanded);
    let either = |a: usize, b: usize| again(dag.operand(op, a), demanded) || again(dag.operand(op, b), demanded);
    let bits = |operand: SDValue| known_bits_at(dag, operand, depth + 1);
    let flags = dag.node(op).flags.0;
    let has = |flag: SDNodeFlags| flags & flag.0 != 0;
    match dag.opcode(op) {
        ISD::ExtractElement => {
            let source = dag.operand(op, 0);
            let vector = dag.value_type(source);
            if vector.element().size_in_bits() == width {
                let count = vector.lanes();
                let lanes = match dag.constant(dag.operand(op, 1)) {
                    Some(at) if at < u128::from(count) && count <= 128 => Some(Lanes(1 << at)),
                    _ => Lanes::of(count),
                };
                if known_never_zero(dag, source, lanes, depth + 1) {
                    return true;
                }
            }
        }
        ISD::Or => {
            if either(1, 0) {
                return true;
            }
        }
        ISD::VSelect | ISD::Select => {
            if again(dag.operand(op, 1), demanded) && again(dag.operand(op, 2), demanded) {
                return true;
            }
        }
        ISD::Shl => {
            if has(SDNodeFlags::NO_SIGNED_WRAP) || has(SDNodeFlags::NO_UNSIGNED_WRAP) {
                return again(dag.operand(op, 0), demanded);
            }
            let value = bits(dag.operand(op, 0));
            // `1 << x` is never zero.
            if value.one & 1 != 0 {
                return true;
            }
            let largest = bits(dag.operand(op, 1)).max_value();
            if largest < u128::from(value.width) && (value.one << largest) & mask(value.width) != 0 {
                return true;
            }
        }
        ISD::VectorShuffle => {
            return shuffle_demanded(dag.shuffle_mask(op), demanded).is_some_and(|(lhs, rhs)| {
                (lhs.0 == 0 || again(dag.operand(op, 0), lhs)) && (rhs.0 == 0 || again(dag.operand(op, 1), rhs))
            });
        }
        ISD::UAddSat | ISD::UMax => {
            if either(1, 0) {
                return true;
            }
        }
        ISD::UMin => {
            if both(1, 0) {
                return true;
            }
        }
        // For smin/smax one operand known negative/positive decides.
        ISD::SMax => {
            let (rhs, lhs) = (bits(dag.operand(op, 1)), bits(dag.operand(op, 0)));
            if rhs.is_strictly_positive() || lhs.is_strictly_positive() || (rhs.is_non_zero() && lhs.is_non_zero()) {
                return true;
            }
            if both(1, 0) {
                return true;
            }
        }
        ISD::SMin => {
            let (rhs, lhs) = (bits(dag.operand(op, 1)), bits(dag.operand(op, 0)));
            if rhs.is_negative() || lhs.is_negative() || (rhs.is_non_zero() && lhs.is_non_zero()) {
                return true;
            }
            if both(1, 0) {
                return true;
            }
        }
        ISD::Rotl | ISD::Rotr | ISD::BitReverse | ISD::BSwap | ISD::CtPop | ISD::Abs | ISD::AbsMinPoison => {
            return again(dag.operand(op, 0), demanded);
        }
        ISD::Sra | ISD::Srl => {
            if has(SDNodeFlags::EXACT) {
                return again(dag.operand(op, 0), demanded);
            }
            let value = bits(dag.operand(op, 0));
            if value.is_negative() {
                return true;
            }
            let largest = bits(dag.operand(op, 1)).max_value();
            if largest < u128::from(value.width) && (value.one >> largest) != 0 {
                return true;
            }
        }
        ISD::UDiv | ISD::SDiv => {
            // An exact division is zero only from a zero dividend.
            if has(SDNodeFlags::EXACT) {
                return again(dag.operand(op, 0), demanded);
            }
        }
        ISD::Add => {
            if has(SDNodeFlags::NO_UNSIGNED_WRAP) && either(1, 0) {
                return true;
            }
        }
        ISD::Sub => {
            if dag.is_null_constant(dag.operand(op, 0)) {
                return again(dag.operand(op, 1), demanded);
            }
            return bits(dag.operand(op, 0)).differs_from(bits(dag.operand(op, 1)));
        }
        ISD::Mul => {
            // The pin asks these two of every lane, not the demanded ones.
            if (has(SDNodeFlags::NO_SIGNED_WRAP) || has(SDNodeFlags::NO_UNSIGNED_WRAP))
                && Lanes::all(dag, dag.operand(op, 1)).is_some_and(|all| again(dag.operand(op, 1), all))
                && Lanes::all(dag, dag.operand(op, 0)).is_some_and(|all| again(dag.operand(op, 0), all))
            {
                return true;
            }
        }
        ISD::ZeroExtend | ISD::SignExtend => return again(dag.operand(op, 0), demanded),
        _ => {}
    }
    known_bits_at(dag, op, depth).is_non_zero()
}
