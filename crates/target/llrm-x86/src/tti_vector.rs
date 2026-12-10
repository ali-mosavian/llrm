//! The pin's cost of the vector instructions a float loop is made of, at
//! x86-64 (`-mcpu=x86-64`, SSE2): `X86TTIImpl::getCastInstrCost`,
//! `getArithmeticInstrCost` and `getMemoryOpCost` on fixed vectors.
//!
//! # How it works
//! The pin's rows are read off its `opt -passes='print<cost-model>'` for every
//! shape the planner forms (`tti_vector_oracle.py` writes
//! `tti_vector_oracle.txt`): a cast between integer and float lanes, an integer
//! width change, `fadd`, `fsub`, `fmul`, `fdiv`, `fneg`, and a load or store of
//! float lanes, per cost kind. A type that is wider than a register is the
//! pin's own split: the rows hold the answer for it, so no splitting is redone
//! here. A shape with no row is not priced (`None`), which the planner reads as
//! "do not vectorize".
//!
//! # Example
//! `sitofp <2 x i32> to <2 x double>` is 4 at throughput, `fadd <2 x double>`
//! 2, `fdiv <2 x double>` 69: a loop of `a[j] = j * 0.5` costs the vector plan
//! 4 + 2 + 1 = 7 for two lanes, against the scalar 9 for one.
//!
//! # Runs
//! Read by the loop vectorizer's cost model through `Tti::vector_cast_cost`,
//! `vector_arithmetic_cost` and `vector_memory_op_cost`, where the target takes
//! vector values (x86-64).

use std::sync::OnceLock;

use llrm_mir::tti::{ArithOp, CastKind, Cost, CostKind, LaneOp, MemoryOp, OperandInfo, Ty, VectorTy};
use llrm_support::hash::HashMap;

pub(crate) const ORACLE: &str = include_str!("tti_vector_oracle.txt");

/// `kind op type[ type] -> cost` of the pin, `None` for `Invalid`.
fn rows() -> &'static HashMap<String, Option<i64>> {
    static ROWS: OnceLock<HashMap<String, Option<i64>>> = OnceLock::new();
    ROWS.get_or_init(|| {
        ORACLE
            .lines()
            .filter(|line| !line.starts_with('#') && !line.is_empty())
            .map(|line| {
                let (key, cost) = line.rsplit_once(' ').expect("a row ends in its cost");
                (key.to_owned(), cost.parse().ok())
            })
            .collect()
    })
}

fn kind_name(kind: CostKind) -> &'static str {
    match kind {
        CostKind::RecipThroughput => "throughput",
        CostKind::Latency => "latency",
        CostKind::CodeSize => "code-size",
        CostKind::SizeAndLatency => "size-latency",
    }
}

fn type_name(ty: VectorTy) -> Option<String> {
    let lane = match ty.lane {
        Ty::Int(bits @ (1 | 8 | 16 | 32 | 64)) => format!("i{bits}"),
        Ty::Float => "float".to_owned(),
        Ty::Pointer => "ptr".to_owned(),
        Ty::Double => "double".to_owned(),
        _ => return None,
    };
    Some(format!("{}x{lane}", ty.count))
}

/// Whether the vector costs price `ty` at all.
pub(crate) fn is_priced(ty: VectorTy) -> bool {
    type_name(ty).is_some()
}

fn lookup(key: String) -> Option<Cost> {
    rows().get(&key).copied().flatten().map(Cost::of)
}

/// `getCastInstrCost` of a cast between vectors of one lane count.
pub(crate) fn cast_cost(
    kind: CastKind,
    dst: VectorTy,
    src: VectorTy,
    cost_kind: CostKind,
) -> Option<Cost> {
    // Only the conversions the selector has (`cvtdq2ps`, `cvtdq2pd`,
    // `cvtpd2ps`, `cvttps2dq`, `uitofp` of `v4i32`): a loop the planner widens
    // must compile, so a cast it cannot select is not priced. Narrower lanes
    // are converted through dwords (`combineUIntToFP`).
    let registers = matches!(dst.count, 4 | 8 | 16);
    let selected = match (kind, dst.lane, src.lane) {
        (CastKind::FPToSI, Ty::Int(32), Ty::Float) => registers || dst.count == 2,
        (CastKind::SIToFP, Ty::Float, Ty::Int(32)) => registers || dst.count == 2,
        (CastKind::SIToFP | CastKind::UIToFP, Ty::Float, Ty::Int(8 | 16)) => true,
        (CastKind::SIToFP, Ty::Double, Ty::Int(32)) => matches!(dst.count, 2 | 4),
        // `LowerINT_TO_FP` scalarizes an `i64` lane (`cvtsi2ss` each; the
        // pin's rows: 8 at 2 lanes, 16 at 4, 4 a lane).
        (CastKind::SIToFP | CastKind::UIToFP, Ty::Float, Ty::Int(64)) => matches!(dst.count, 2 | 4 | 8 | 16),
        // `LowerUINT_TO_FP`: `cvtdq2ps` for a clear sign bit, the
        // mantissa-halves sequence otherwise.
        (CastKind::UIToFP, Ty::Float, Ty::Int(32)) => registers || dst.count == 2,
        (CastKind::UIToFP, Ty::Double, Ty::Int(32)) => matches!(dst.count, 2 | 4),
        (CastKind::FPTrunc, Ty::Float, Ty::Double) => dst.count == 4,
        (CastKind::Trunc | CastKind::ZExt | CastKind::SExt, _, _) => true,
        // Between an integer and a float lane of one size (the pin's row:
        // free).
        (CastKind::BitCast, Ty::Float, Ty::Int(32)) | (CastKind::BitCast, Ty::Int(32), Ty::Float) => true,
        (CastKind::BitCast, Ty::Double, Ty::Int(64)) | (CastKind::BitCast, Ty::Int(64), Ty::Double) => true,
        _ => false,
    };
    if !selected {
        return None;
    }
    let op = match kind {
        CastKind::Trunc => "trunc",
        CastKind::ZExt => "zext",
        CastKind::SExt => "sext",
        CastKind::FPTrunc => "fptrunc",
        CastKind::FPExt => "fpext",
        CastKind::FPToUI => "fptoui",
        CastKind::FPToSI => "fptosi",
        CastKind::UIToFP => "uitofp",
        CastKind::SIToFP => "sitofp",
        CastKind::BitCast => "bitcast",
        _ => return None,
    };
    lookup(format!("{} {op} {} {}", kind_name(cost_kind), type_name(dst)?, type_name(src)?))
}

/// `getArithmeticInstrCost` of an integer divide or remainder of vectors: by a
/// splat constant the multiply-high sequence the backend makes (`LowerMULH`),
/// a shift sequence for a power of two (`sdiv-pow2`, `sdiv-neg` for the
/// negation of one, `sdiv-const`; likewise `udiv`, `srem`, `urem`); by
/// constants that differ by lane `-lane` (`-lane-pow2` where every lane is a
/// power of two, `-lane-neg` where every one is a negated one); by a variable
/// `-var`. A type under a register is priced as the register it widens to.
pub(crate) fn division_cost(
    op: ArithOp,
    ty: VectorTy,
    second: OperandInfo,
    cost_kind: CostKind,
) -> Option<Cost> {
    let op = match op {
        ArithOp::SDiv => "sdiv",
        ArithOp::UDiv => "udiv",
        ArithOp::SRem => "srem",
        ArithOp::URem => "urem",
        _ => return None,
    };
    if !matches!(ty.lane, Ty::Int(8 | 16 | 32 | 64)) {
        return None;
    }
    // A count no power of two is widened to the next one, then a type under a
    // register to the register.
    let ty = VectorTy { count: ty.count.next_power_of_two(), ..ty };
    let ty = match ty.lane {
        Ty::Int(bits) if ty.count * bits < 128 => VectorTy { count: 128 / bits, ..ty },
        _ => ty,
    };
    let class = match (second.constant, second.non_uniform, second.power_of_two, second.negated_power_of_two) {
        (false, ..) => "var",
        (true, false, true, _) => "pow2",
        (true, false, _, true) => "neg",
        (true, false, ..) => "const",
        (true, true, true, _) => "lane-pow2",
        (true, true, _, true) => "lane-neg",
        (true, true, ..) => "lane",
    };
    lookup(format!("{} {op}-{class} {}", kind_name(cost_kind), type_name(ty)?))
}

/// `getIntrinsicInstrCost` of `llvm.{s,u}{max,min}` of a vector of 8- to 32-bit
/// lanes (SSE2: `pmaxsw`/`pmaxub` or a compare and a select).
pub(crate) fn int_min_max_cost(
    signed: bool,
    max: bool,
    ty: VectorTy,
    cost_kind: CostKind,
) -> Option<Cost> {
    if !matches!(ty.lane, Ty::Int(8 | 16 | 32)) {
        return None;
    }
    let op = match (signed, max) {
        (true, true) => "smax",
        (true, false) => "smin",
        (false, true) => "umax",
        (false, false) => "umin",
    };
    lookup(format!("{} {op} {}", kind_name(cost_kind), type_name(ty)?))
}

/// `getCmpSelInstrCost` of an `icmp` of 64-bit lanes: SSE2 has no `pcmpgtq`, so
/// the pin prices the expansion (`eq` 5 for two lanes, `ult` 7; a constant
/// second operand, `CmpWithConstant`, one less for `ne`, `ult`).
pub(crate) fn i64_compare_cost(
    predicate: llrm_mir::opcode::IntPredicate,
    ty: VectorTy,
    second_constant: bool,
    cost_kind: CostKind,
) -> Option<Cost> {
    use llrm_mir::opcode::IntPredicate as P;
    if ty.lane != Ty::Int(64) {
        return None;
    }
    let name = match predicate {
        P::Eq => "eq",
        P::Ne => "ne",
        P::Sgt => "sgt",
        P::Sge => "sge",
        P::Slt => "slt",
        P::Sle => "sle",
        P::Ugt => "ugt",
        P::Uge => "uge",
        P::Ult => "ult",
        P::Ule => "ule",
    };
    let constant = if second_constant { "-const" } else { "" };
    lookup(format!("{} icmp-{name}{constant} {}", kind_name(cost_kind), type_name(ty)?))
}

/// `getArithmeticInstrCost` of a float operation on vectors (`fneg`: an `xorps`
/// of the sign mask).
pub(crate) fn float_arithmetic_cost(
    op: ArithOp,
    ty: VectorTy,
    cost_kind: CostKind,
) -> Option<Cost> {
    let op = match op {
        ArithOp::FAdd => "fadd",
        ArithOp::FSub => "fsub",
        ArithOp::FMul => "fmul",
        ArithOp::FDiv => "fdiv",
        ArithOp::FNeg => "fneg",
        _ => return None,
    };
    // Type legalization widens a count no power of two to the next one.
    let ty = VectorTy { count: ty.count.next_power_of_two(), ..ty };
    lookup(format!("{} {op} {}", kind_name(cost_kind), type_name(ty)?))
}

/// `getVectorInstrCost` of one `insertelement` or `extractelement` of float
/// lanes at a constant index.
pub(crate) fn lane_cost(
    op: LaneOp,
    ty: VectorTy,
    index: u32,
    into_poison: bool,
    cost_kind: CostKind,
) -> Option<Cost> {
    // The table's integer rows are the vectors of one register. A byte lane is
    // read (`pextrw` and a shift) but not written: a byte splat is built
    // through the stack.
    if op == LaneOp::Extract && ty.lane == Ty::Int(8) {
        return register_lane_cost(op, ty.lane, index, cost_kind);
    }
    if !matches!(ty.lane, Ty::Float | Ty::Double | Ty::Int(16 | 32 | 64)) {
        return None;
    }
    // A count that is no power of two widens, and the lane is priced by the
    // row of the register it falls in (`X86TTIImpl::getVectorInstrCost`,
    // X86TargetTransformInfo.cpp L5426-5428: `Index % NumElts`; `<5 x
    // float>` is two `<4 x float>`).
    let (ty, index) = match ty.count {
        3 | 5..=7 => {
            let per_register = 128 / lane_bits(ty.lane)?;
            (VectorTy { count: per_register, ..ty }, index % per_register)
        }
        _ => (ty, index),
    };
    let kind = kind_name(cost_kind);
    let ty = type_name(ty)?;
    match op {
        LaneOp::Insert => {
            lookup(format!("{kind} insert {ty} {index} {}", if into_poison { "poison" } else { "vector" }))
        }
        LaneOp::Extract => lookup(format!("{kind} extract {ty} {index}")),
    }
}

/// `getVectorInstrCost` of an `extractelement` of a float or pointer lane at a
/// constant index.
fn lane_extract_cost(
    ty: VectorTy,
    index: u32,
    cost_kind: CostKind,
) -> Option<Cost> {
    if ty.lane == Ty::Pointer {
        return lookup(format!("{} extract {} {index}", kind_name(cost_kind), type_name(ty)?));
    }
    lane_cost(LaneOp::Extract, ty, index, false, cost_kind)
}

/// `getScalarizationOverhead` of every lane of a vector of floats or 8- to
/// 64-bit integers (`ForPoisonSrc`:
/// the inserts start from poison, so lane 0 is free): the lanes' inserts that
/// build it, the extracts that take it apart.
pub(crate) fn lane_scalarization_overhead(
    ty: VectorTy,
    insert: bool,
    extract: bool,
    cost_kind: CostKind,
) -> Option<Cost> {
    let mut total = 0;
    let built_whole = poison_insert_overhead(ty);
    if insert {
        total += built_whole.unwrap_or(0);
    }
    for index in 0..ty.count {
        if insert && built_whole.is_none() {
            total += lane_cost(LaneOp::Insert, ty, index, true, cost_kind)?.value;
        }
        if extract {
            total += lane_extract_cost(ty, index, cost_kind)?.value;
        }
    }
    Some(Cost::of(total))
}

/// `X86TTIImpl::getScalarizationOverhead` of the inserts into a poison vector
/// where SSE2 has no `pinsr` for the lane (L5558-5640): a `movd` per integer
/// lane, and the unpacks that build each register, one fewer than a register's
/// lanes, or than the vector's where it is smaller (`<4 x i32>`: 4 + 3 = 7,
/// where the lane rows sum to 10: they price each insert alone). The rows of
/// `tti_lv_oracle.txt` (a scalarized load, the lanes' loads and these inserts)
/// are the check.
fn poison_insert_overhead(ty: VectorTy) -> Option<i64> {
    // `i8` at 2 and 4 lanes only: the pin's replicated `i8` load is 5, 11, 23
    // and 47 at 2, 4, 8 and 16 lanes (`tti_lv_oracle.txt`), but pricing 8 and
    // 16 made QB's `indent.c` +885/+1245 B with no instruction gained (the
    // `indt_enter` SLP tree widens through a punpck ladder: 155 xmm
    // instructions against the pin's 33). Not `i16` (`pinsrw`: the pin sums
    // the lane rows; `<4 x i16>` trees fail `CannotSelect("AnyExtend")`). The
    // oracle keeps every width: unwired, not wrong.
    let bits = match ty.lane {
        Ty::Int(8) if ty.count <= 4 => 8,
        Ty::Float | Ty::Int(32) => 32,
        Ty::Double | Ty::Int(64) => 64,
        _ => return None,
    };
    if !ty.count.is_power_of_two() || ty.count < 2 {
        return None;
    }
    let per_register = 128 / bits;
    let registers = ty.count.div_ceil(per_register);
    let moves = if matches!(ty.lane, Ty::Int(_)) { i64::from(ty.count) } else { 0 };
    Some(moves + i64::from(per_register.min(ty.count) - 1) * i64::from(registers))
}

/// `getVectorInstrCost` of an `insertelement` into a zero vector (`BaseT`'s
/// scalarization passes the null constant) or an `extractelement` at a constant
/// `index` of an integer or float vector: SSE2 legalizes any such vector to
/// registers of 128 bits, so the row is the one register's, at the index in it.
fn register_lane_cost(
    op: LaneOp,
    lane: Ty,
    index: u32,
    cost_kind: CostKind,
) -> Option<Cost> {
    let (bits, name, source) = match lane {
        Ty::Int(bits @ (8 | 16 | 32 | 64)) => (bits, format!("i{bits}"), "null"),
        Ty::Float => (32, "float".to_owned(), "vector"),
        Ty::Double => (64, "double".to_owned(), "vector"),
        _ => return None,
    };
    let count = 128 / bits;
    let (kind, index) = (kind_name(cost_kind), index % count);
    match op {
        LaneOp::Insert => lookup(format!("{kind} insert {count}x{name} {index} {source}")),
        LaneOp::Extract => lookup(format!("{kind} extract {count}x{name} {index}")),
    }
}

/// `getScalarizationOverhead` of every lane of a `count`-lane vector of `lane`s
/// that is not poison to start with (`BaseT::getInterleavedMemoryOpCost`'s):
/// each lane's insert or extract.
pub(crate) fn lanes_overhead(
    lane: Ty,
    count: u32,
    insert: bool,
    cost_kind: CostKind,
) -> Option<Cost> {
    let op = if insert { LaneOp::Insert } else { LaneOp::Extract };
    let mut total = 0;
    for index in 0..count {
        total += register_lane_cost(op, lane, index, cost_kind)?.value;
    }
    Some(Cost::of(total))
}

/// `getMemoryOpCost` at throughput of a contiguous vector of 8- to 64-bit
/// integer lanes whose count is no power of two: the pin walks it in
/// pieces by the alignment (`align` bytes, taken as the largest power of two
/// at or under 16 and at least the lane's), so the rows hold one per such
/// alignment. A shape past 1024 bits has no row.
pub(crate) fn odd_count_memory_op_cost(
    op: MemoryOp,
    ty: VectorTy,
    align: u64,
) -> Option<Cost> {
    let Ty::Int(bits) = ty.lane else { return None };
    let lane_bytes = u64::from(bits / 8);
    let align = align.clamp(1, 16).checked_ilog2().map(|power| 1u64 << power)?.max(lane_bytes);
    let op = if op == MemoryOp::Load { "load" } else { "store" };
    lookup(format!("throughput {op} {}x{} align {align}", ty.count, format_args!("i{bits}")))
}

/// `getMemoryOpCost` of a contiguous vector of float lanes.
pub(crate) fn float_memory_op_cost(
    op: MemoryOp,
    ty: VectorTy,
    cost_kind: CostKind,
) -> Option<Cost> {
    if !matches!(ty.lane, Ty::Float | Ty::Double) {
        return None;
    }
    let op = if op == MemoryOp::Load { "load" } else { "store" };
    lookup(format!("{} {op} {}", kind_name(cost_kind), type_name(ty)?))
}

fn lane_bits(lane: Ty) -> Option<u32> {
    match lane {
        Ty::Int(bits @ (16 | 32 | 64)) => Some(u32::from(bits)),
        Ty::Float => Some(32),
        Ty::Double => Some(64),
        _ => None,
    }
}
