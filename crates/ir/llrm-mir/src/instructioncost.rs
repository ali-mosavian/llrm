//! `TargetTransformInfo::getInstructionCost`: what one instruction costs under
//! a cost kind, asked of the target's [`Tti`](crate::tti::Tti).
//!
//! # How it works
//! The instruction's opcode picks the query, as the switch of
//! `TargetTransformInfoImplCRTPBase::getInstructionCost` does: arithmetic,
//! casts, compares, selects, loads, stores and control flow go to the
//! per-operation costs of the target; a GEP is free where its address is a
//! legal addressing mode; a call is a basic cost per argument, or an
//! intrinsic's own price. The operands' constness and powers of two are
//! read off the instruction (`TTI::getOperandInfo`).
//!
//! A type the cost model does not hold (a vector, an aggregate: T1 of the plan
//! page) makes the cost invalid, as the target's own answer for it is.
//!
//! # Used by
//! [`CodeMetrics`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/CodeMetrics.cpp#L117)
//! readers: loop rotation's header size, the unroll cost, `peelsize`.
//!
//! # See also
//! [`getInstructionCost`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/Analysis/TargetTransformInfoImpl.h#L1464);
//! the plan page `tti-plan`.

use crate::context::{ConstantKind, Context};
use crate::datalayout::DataLayout;
use crate::intrinsics::Intrinsic;
use crate::module::{Function, GlobalValue, InstId, Linkage, Operand, ValueDef, ValueId};
use crate::opcode::{BinaryOp, CastOp, Flags, Opcode};
use crate::shufflemask::{Priced, classify};
use crate::tti::{
    AddressBase, AddressForm, ArithOp, CastKind, CmpSel, Cost, CostKind, ExtOperand, ExtUser, MemoryOp, OperandInfo,
    Predicate, Tti, Ty, VectorTy,
};
use crate::tti::{LaneOp, ShuffleKind, VectorInstrContext};
use crate::types::{Type, TypeId};

/// `TTI::getOperandInfo`: what is known of an operand's value.
fn operand_info(
    context: &Context,
    operand: Operand,
) -> OperandInfo {
    let Operand::Constant(id) = operand else { return OperandInfo::ANY };
    let constant = context.get(id);
    match (&constant.kind, context.types.get(constant.ty)) {
        (ConstantKind::Int(bits), Type::Int(width)) => OperandInfo::constant(*bits as i128, *width),
        (ConstantKind::Zero, Type::Int(width)) => OperandInfo::constant(0, *width),
        (ConstantKind::Float(_), _) => OperandInfo { constant: true, ..OperandInfo::ANY },
        _ => OperandInfo::ANY,
    }
}

/// The type of an operand; none for a block.
pub fn operand_type(
    context: &Context,
    function: &Function,
    operand: Operand,
) -> Option<TypeId> {
    match operand {
        Operand::Value(value) => Some(function.value(value).ty),
        Operand::Constant(id) => Some(context.get(id).ty),
        Operand::Block(_) => None,
    }
}

/// `llvm.scmp` or `llvm.ucmp` of any integer width.
fn is_three_way_compare(name: &str) -> bool {
    ["llvm.scmp", "llvm.ucmp"]
        .iter()
        .any(|one| name.strip_prefix(one).is_some_and(|rest| rest.is_empty() || rest.starts_with('.')))
}

/// `BasicTTIImplBase::getTypeBasedIntrinsicInstrCost` for `scmp` and `ucmp`:
/// the two compares (`>` and `<`), then two selects where the target prefers
/// them to boolean arithmetic, else two zero extensions of the compares and a
/// `sub`. A target that prices the intrinsic itself keeps its price.
/// <https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/include/llvm/CodeGen/BasicTTIImpl.h#L3072>
fn three_way_compare_cost(
    tti: &dyn Tti,
    ret: Ty,
    arg: Ty,
    kind: CostKind,
) -> Cost {
    let compares = tti.cmp_sel_cost(CmpSel::ICmp, arg, kind) * 2;
    if tti.prefers_selects_over_boolean_arithmetic() {
        compares + tti.cmp_sel_cost(CmpSel::Select, ret, kind) * 2
    } else {
        compares
            + tti.cast_cost(CastKind::ZExt, ret, Ty::Int(1), kind) * 2
            + tti.arithmetic_cost(ArithOp::Sub, ret, kind, OperandInfo::ANY, OperandInfo::ANY)
    }
}

/// `llvm.fshl` or `llvm.fshr` of any integer width.
fn is_funnel_shift(name: &str) -> bool {
    ["llvm.fshl", "llvm.fshr"]
        .iter()
        .any(|one| name.strip_prefix(one).is_some_and(|rest| rest.is_empty() || rest.starts_with('.')))
}

/// `BasicTTIImplBase::getIntrinsicInstrCost` for `fshl` and `fshr` with the
/// call's operands: `(X << (Z % BW)) | (Y >> (BW - (Z % BW)))`, so an `or`, a
/// `shl` and a `lshr`; a variable `Z` adds the `sub`, the modulo (an `and`
/// at a power-of-two width, else a `urem`) and, unless it is a rotate
/// (`X == Y`), the compare and select that guard a shift by zero. A target
/// that prices the intrinsic itself keeps its price.
/// <https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/include/llvm/CodeGen/BasicTTIImpl.h#L2112>
fn funnel_shift_cost(
    tti: &dyn Tti,
    ty: Ty,
    kind: CostKind,
    operands: &[Operand],
    info: &dyn Fn(usize) -> OperandInfo,
) -> Cost {
    let amount = info(2);
    let by_amount = OperandInfo { constant: amount.constant, ..OperandInfo::ANY };
    let width_constant = OperandInfo { constant: true, ..OperandInfo::ANY };
    let mut cost = tti.arithmetic_cost(ArithOp::Or, ty, kind, OperandInfo::ANY, OperandInfo::ANY)
        + tti.arithmetic_cost(ArithOp::Shl, ty, kind, info(0), by_amount)
        + tti.arithmetic_cost(ArithOp::LShr, ty, kind, info(1), by_amount);
    if !amount.constant {
        let power_of_two = matches!(ty, Ty::Int(bits) if bits.is_power_of_two());
        cost = cost
            + tti.arithmetic_cost(ArithOp::Sub, ty, kind, OperandInfo::ANY, OperandInfo::ANY)
            + tti.arithmetic_cost(
                if power_of_two { ArithOp::And } else { ArithOp::URem },
                ty,
                kind,
                amount,
                width_constant,
            );
        if operands[0] != operands[1] {
            cost = cost + tti.cmp_sel_cost(CmpSel::ICmp, ty, kind) + tti.cmp_sel_cost(CmpSel::Select, ty, kind);
        }
    }
    cost
}

fn arith_of(op: BinaryOp) -> ArithOp {
    match op {
        BinaryOp::Add => ArithOp::Add,
        BinaryOp::Sub => ArithOp::Sub,
        BinaryOp::Mul => ArithOp::Mul,
        BinaryOp::UDiv => ArithOp::UDiv,
        BinaryOp::SDiv => ArithOp::SDiv,
        BinaryOp::URem => ArithOp::URem,
        BinaryOp::SRem => ArithOp::SRem,
        BinaryOp::Shl => ArithOp::Shl,
        BinaryOp::LShr => ArithOp::LShr,
        BinaryOp::AShr => ArithOp::AShr,
        BinaryOp::And => ArithOp::And,
        BinaryOp::Or => ArithOp::Or,
        BinaryOp::Xor => ArithOp::Xor,
        BinaryOp::FAdd => ArithOp::FAdd,
        BinaryOp::FSub => ArithOp::FSub,
        BinaryOp::FMul => ArithOp::FMul,
        BinaryOp::FDiv => ArithOp::FDiv,
        BinaryOp::FRem => ArithOp::FRem,
    }
}

fn cast_of(op: CastOp) -> Option<CastKind> {
    Some(match op {
        CastOp::Trunc => CastKind::Trunc,
        CastOp::ZExt => CastKind::ZExt,
        CastOp::SExt => CastKind::SExt,
        CastOp::FPTrunc => CastKind::FPTrunc,
        CastOp::FPExt => CastKind::FPExt,
        CastOp::FPToUI => CastKind::FPToUI,
        CastOp::FPToSI => CastKind::FPToSI,
        CastOp::UIToFP => CastKind::UIToFP,
        CastOp::SIToFP => CastKind::SIToFP,
        CastOp::PtrToInt => CastKind::PtrToInt,
        CastOp::IntToPtr => CastKind::IntToPtr,
        CastOp::BitCast => CastKind::BitCast,
        CastOp::FPRound | CastOp::AddrSpaceCast => return None,
    })
}

/// A `select` of booleans with a constant arm is a logic operation, not a
/// choice: `select x, y, false` is `x & y` and `select x, true, y` is `x | y`.
/// The operation and the arm it takes as its second operand.
pub fn select_logic(
    context: &Context,
    ty: TypeId,
    on_true: Operand,
    on_false: Operand,
) -> Option<(ArithOp, Operand)> {
    if !matches!(context.types.get(ty), Type::Int(1)) {
        return None;
    }
    if constant_int(context, on_false) == Some(0) {
        Some((ArithOp::And, on_true))
    } else if constant_int(context, on_true) == Some(1) {
        Some((ArithOp::Or, on_false))
    } else {
        None
    }
}

/// The cost of a `select` of type `ty` between `on_true` and `on_false`.
pub fn select_cost(
    context: &Context,
    tti: &dyn Tti,
    ty: TypeId,
    condition: Operand,
    on_true: Operand,
    on_false: Operand,
    kind: CostKind,
) -> Cost {
    let Some(result) = Ty::of(&context.types, ty) else { return Cost::INVALID };
    match select_logic(context, ty, on_true, on_false) {
        Some((op, second)) => {
            tti.arithmetic_cost(op, result, kind, operand_info(context, condition), operand_info(context, second))
        }
        None => tti.cmp_sel_cost(CmpSel::Select, result, kind),
    }
}

/// `isa<Constant>`-and-a-small-integer: the value of an integer constant.
fn constant_int(
    context: &Context,
    operand: Operand,
) -> Option<u128> {
    let Operand::Constant(id) = operand else { return None };
    match context.get(id).kind {
        ConstantKind::Int(bits) => Some(bits),
        ConstantKind::Zero => Some(0),
        _ => None,
    }
}

/// `AllocaInst::isStaticAlloca`: a constant size, in the entry block.
pub fn is_static_alloca(
    function: &Function,
    inst: InstId,
) -> bool {
    let sized = function.instruction(inst).operands.first().is_none_or(|count| matches!(count, Operand::Constant(_)));
    sized && function.layout().first().is_some_and(|&entry| function.parent(inst) == Some(entry))
}

/// `getGEPCost` of `TargetTransformInfoImplCRTPBase`: free where the address
/// is a legal addressing mode, a basic cost where it is not.
fn gep_cost(
    tti: &dyn Tti,
    context: &Context,
    layout: &DataLayout,
    function: &Function,
    operands: &[Operand],
    source: TypeId,
    access_bytes: Option<u64>,
    kind: CostKind,
) -> Cost {
    let base_global = matches!(
        operands[0],
        Operand::Constant(id) if matches!(context.get(id).kind, ConstantKind::Global(_))
    );
    if operands.len() == 1 {
        return if base_global { tti.address_computation_cost(kind) } else { Cost::FREE };
    }
    let indices: Vec<Option<i128>> = operands[1..]
        .iter()
        .map(|&index| {
            constant_int(context, index).map(|bits| {
                let width = operand_type(context, function, index)
                    .and_then(|ty| match context.types.get(ty) {
                        Type::Int(width) => Some(*width),
                        _ => None,
                    })
                    .unwrap_or(64);
                // `sextOrTrunc` of the index to the pointer's width.
                let shift = 128 - width.min(128);
                ((bits << shift) as i128) >> shift
            })
        })
        .collect();
    let (offset, variable, target) = layout.collect_offset_typed(&context.types, source, &indices);
    // No addressing mode takes two scale registers.
    if variable.len() > 1 {
        return tti.address_computation_cost(kind);
    }
    let scale = variable.first().map_or(0, |&(_, scale)| scale as i64);
    // A scaled index that costs instructions of its own (real mode's prefixed
    // form) is not free in the address.
    let folds = scale <= 1 || tti.scaled_index_insns() == 0;
    // `if (!AccessType) AccessType = TargetType`: without a load or store to
    // ask about, the type the last index selects stands in for it.
    let bytes = access_bytes.unwrap_or_else(|| layout.alloc_size(&context.types, target));
    let legal = tti.is_legal_addressing_mode_for(bytes, base_global, offset as i64, !base_global, scale);
    if folds && legal { Cost::FREE } else { tti.address_computation_cost(kind) }
}

/// How the load or store through `pointer` names its memory: a global by its
/// own address, a stack slot, or a register; a GEP of constant indices is its
/// displacement, a variable one a scaled index.
fn address_form(
    context: &Context,
    layout: &DataLayout,
    function: &Function,
    pointer: Operand,
) -> AddressForm {
    let global = |operand: Operand| {
        matches!(
            operand,
            Operand::Constant(id) if matches!(context.get(id).kind, ConstantKind::Global(_))
        )
    };
    let slot = |operand: Operand| {
        let Operand::Value(value) = operand else { return false };
        matches!(
            function.value(value).def,
            ValueDef::Instruction(def) if matches!(function.instruction(def).opcode, Opcode::Alloca { .. })
        )
    };
    let base_of = |operand: Operand| {
        if global(operand) {
            AddressBase::Global
        } else if slot(operand) {
            AddressBase::Frame
        } else {
            AddressBase::Register
        }
    };
    if global(pointer) {
        return AddressForm { base: AddressBase::Global, displacement_bytes: 0, indexed: false };
    }
    let Operand::Value(value) = pointer else {
        return AddressForm { base: AddressBase::Register, displacement_bytes: 0, indexed: false };
    };
    let ValueDef::Instruction(def) = function.value(value).def else {
        return AddressForm { base: AddressBase::Register, displacement_bytes: 0, indexed: false };
    };
    let gep = function.instruction(def);
    let Opcode::GetElementPtr { source } = gep.opcode else {
        return AddressForm { base: base_of(pointer), displacement_bytes: 0, indexed: false };
    };
    let indices: Vec<Option<i128>> = gep.operands[1..]
        .iter()
        .map(|&index| {
            constant_int(context, index).map(|bits| {
                let width = operand_type(context, function, index)
                    .and_then(|ty| match context.types.get(ty) {
                        Type::Int(width) => Some(*width),
                        _ => None,
                    })
                    .unwrap_or(64);
                let shift = 128 - width.min(128);
                ((bits << shift) as i128) >> shift
            })
        })
        .collect();
    let (offset, variable, _) = layout.collect_offset_typed(&context.types, source, &indices);
    let displacement_bytes = match offset {
        0 => 0,
        -128..=127 => 1,
        _ => 4,
    };
    AddressForm { base: base_of(gep.operands[0]), displacement_bytes, indexed: !variable.is_empty() }
}

/// The bytes the load or store that is the only user of the GEP `inst`
/// accesses, as the `AccessType` `getInstructionCost` gives `getGEPCost` ("only
/// in the simple case where the GEP has one user"); none for any other user.
fn sole_access_bytes(
    context: &Context,
    layout: &DataLayout,
    function: &Function,
    inst: InstId,
) -> Option<u64> {
    let value = function.instruction(inst).result?;
    let user = function.users(value).only()?.user;
    let reader = function.instruction(user);
    let accessed = match reader.opcode {
        Opcode::Load { .. } if reader.operands[0] == Operand::Value(value) => reader.ty,
        Opcode::Store { .. } if reader.operands[1] == Operand::Value(value) => {
            operand_type(context, function, reader.operands[0])?
        }
        _ => return None,
    };
    Some(layout.store_size(&context.types, accessed))
}

/// Whether `pointer` is a GEP with an index that is not a constant.
fn stores_through_index(
    function: &Function,
    pointer: Operand,
) -> bool {
    let Operand::Value(value) = pointer else { return false };
    let ValueDef::Instruction(def) = function.value(value).def else { return false };
    let gep = function.instruction(def);
    matches!(gep.opcode, Opcode::GetElementPtr { .. })
        && !gep.operands[1..].iter().all(|operand| matches!(operand, Operand::Constant(_)))
}

/// The fixed vector the cost hooks see: `count` lanes of a scalar type.
fn vector_of(
    context: &Context,
    ty: TypeId,
) -> Option<VectorTy> {
    match context.types.get(ty) {
        Type::Vector { element, count } => Some(VectorTy { lane: Ty::of(&context.types, *element)?, count: *count }),
        _ => None,
    }
}

/// The predicate of a compare, which is what the target prices a vector
/// compare, or the select it feeds, by.
fn compare_predicate(opcode: &Opcode) -> Option<Predicate> {
    match opcode {
        Opcode::ICmp(predicate) => Some(Predicate::Int(*predicate)),
        Opcode::FCmp(predicate) => Some(Predicate::Float(*predicate)),
        _ => None,
    }
}

/// `getCmpSelInstrCost` of a `select` of vectors: the type the select chooses
/// between and the predicate of the compare that feeds it
/// (`BasicTTIImplBase::getInstructionCost` matches `m_Cmp` on the condition).
/// Invalid where the target prices no such select.
fn vector_select_cost(
    function: &Function,
    tti: &dyn Tti,
    vector: VectorTy,
    condition: Operand,
    kind: CostKind,
) -> Cost {
    let predicate = match condition {
        Operand::Value(value) => match function.value(value).def {
            ValueDef::Instruction(def) => compare_predicate(&function.instruction(def).opcode),
            _ => None,
        },
        _ => None,
    };
    tti.vector_cmp_sel_cost(CmpSel::Select, vector, predicate, kind).unwrap_or(Cost::INVALID)
}

/// `llvm.fmuladd` of a vector: one `fmul` where the target fuses
/// (`isFMAFasterThanFMulAndFAdd`), else a multiply and an add
/// (`BasicTTIImpl::getIntrinsicInstrCost`).
pub fn vector_fmuladd_cost(
    tti: &dyn Tti,
    vector: VectorTy,
    kind: CostKind,
) -> Option<Cost> {
    let fmul = tti.vector_arithmetic_cost(ArithOp::FMul, vector, kind)?;
    Some(if tti.fmuladd_is_fused() { fmul } else { fmul + tti.vector_arithmetic_cost(ArithOp::FAdd, vector, kind)? })
}

/// `getVectorInstrCost` of an `insertelement` or `extractelement`, with
/// `getVectorInstrContextHint`: an insert of a load, an extract only stored.
fn lane_cost(
    tti: &dyn Tti,
    context: &Context,
    function: &Function,
    inst: InstId,
    operands: &[Operand],
    kind: CostKind,
) -> Option<Cost> {
    let operation = function.instruction(inst);
    let (op, ty, at) = match operation.opcode {
        Opcode::ExtractElement => (LaneOp::Extract, operand_type(context, function, operands[0])?, operands[1]),
        _ => (LaneOp::Insert, operation.ty, operands[2]),
    };
    let index = constant_int(context, at).and_then(|index| u32::try_from(index).ok());
    let loads = |operand: Operand| {
        matches!(
            operand,
            Operand::Value(value) if matches!(function.value(value).def, ValueDef::Instruction(def) if matches!(function.instruction(def).opcode, Opcode::Load { .. }))
        )
    };
    let stored = || {
        operation
            .result
            .is_some_and(
                |value| {
                    let users: Vec<_> = function.users(value).iter().collect();
                    matches!(
                        users[..],
                        [one] if one.index == 0 && matches!(function.instruction(one.user).opcode, Opcode::Store { .. })
                    )
                },
            )
    };
    let hint = match op {
        LaneOp::Insert if loads(operands[1]) => VectorInstrContext::Load,
        LaneOp::Extract if stored() => VectorInstrContext::Store,
        _ => VectorInstrContext::None,
    };
    let into_poison = op == LaneOp::Insert
        && matches!(
            operands[0],
            Operand::Constant(c) if matches!(context.get(c).kind, ConstantKind::Poison)
        );
    tti.vector_instr_cost(op, vector_of(context, ty)?, index, into_poison, hint, kind)
}

/// An operand that is a `sext` or `zext` of lanes of `src` (wherever it is
/// computed): what the widening forms of `getArithmeticInstrCost` and
/// `getCastInstrCost` read of the pin's `Args`.
fn extended_operand(
    context: &Context,
    layout: &DataLayout,
    function: &Function,
    operand: Operand,
    other: Operand,
) -> Option<ExtOperand> {
    let Operand::Value(value) = operand else { return None };
    let ValueDef::Instruction(def) = function.value(value).def else { return None };
    let extension = function.instruction(def);
    let Opcode::Cast(op @ (CastOp::SExt | CastOp::ZExt)) = extension.opcode else { return None };
    let source = operand_type(context, function, extension.operands[0])?;
    let src = match context.types.get(source) {
        Type::Vector { element, .. } => Ty::of(&context.types, *element)?,
        _ => Ty::of(&context.types, source)?,
    };
    let other_zero_bits = if op == CastOp::ZExt {
        let q = crate::valuetracking::Query::bare(context, function, layout);
        crate::valuetracking::known::compute_known_bits(&q, other, 0).count_min_leading_zeros()
    } else {
        0
    };
    Some(ExtOperand { kind: cast_of(op)?, src, other_zero_bits })
}

/// What reads the extension `value`, for `GetUserAbsorbedCastCost`: an `add`,
/// `sub` or `mul` shows the extensions among its operands to the widening
/// rules (`isBinExtWideningInstruction`).
fn ext_users(
    context: &Context,
    layout: &DataLayout,
    function: &Function,
    value: ValueId,
) -> Vec<ExtUser> {
    function
        .users(value)
        .iter()
        .map(|one| {
            let user = function.instruction(one.user);
            let op = match user.opcode {
                Opcode::Binary(BinaryOp::Add) => Some(ArithOp::Add),
                Opcode::Binary(BinaryOp::Sub) => Some(ArithOp::Sub),
                Opcode::Binary(BinaryOp::Mul) => Some(ArithOp::Mul),
                _ => None,
            };
            let operands = if op.is_some() {
                [
                    extended_operand(context, layout, function, user.operands[0], user.operands[1]),
                    extended_operand(context, layout, function, user.operands[1], user.operands[0]),
                ]
            } else {
                [None, None]
            };
            ExtUser { op, operands, index: one.index as usize }
        })
        .collect()
}

/// `getInstructionCost(inst, kind)`.
#[allow(clippy::too_many_arguments)]
pub fn instruction_cost(
    tti: &dyn Tti,
    context: &Context,
    layout: &DataLayout,
    globals: &[GlobalValue],
    function: &Function,
    inst: InstId,
    kind: CostKind,
) -> Cost {
    instruction_cost_with(tti, context, layout, globals, function, inst, &function.instruction(inst).operands, kind)
}

/// `getInstructionCost(inst, Operands, kind)`: the cost of `inst` as if its
/// operands were `operands`, which a caller that has simplified some of them
/// to constants asks (`LoopUnrollPass`'s `analyzeLoopUnrollCost`).
#[allow(clippy::too_many_arguments)]
pub fn instruction_cost_with(
    tti: &dyn Tti,
    context: &Context,
    layout: &DataLayout,
    globals: &[GlobalValue],
    function: &Function,
    inst: InstId,
    operands: &[Operand],
    kind: CostKind,
) -> Cost {
    instruction_cost_known(tti, context, layout, globals, function, inst, operands, kind, &|_| None)
}

/// [`instruction_cost_with`] where `known` says what an operand is worth at the
/// call site being priced (`CallAnalyzer::isGEPFree` prices a GEP "respecting
/// any simplified values known during the analysis of this callsite", with a
/// constant in place of the callee's argument).
/// <https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/Analysis/InlineCost.cpp#L1560-L1572>
#[allow(clippy::too_many_arguments)]
pub fn instruction_cost_known(
    tti: &dyn Tti,
    context: &Context,
    layout: &DataLayout,
    globals: &[GlobalValue],
    function: &Function,
    inst: InstId,
    operands: &[Operand],
    kind: CostKind,
    known: &dyn Fn(Operand) -> Option<OperandInfo>,
) -> Cost {
    let operation = function.instruction(inst);
    let modelled =
        |operand: Operand| operand_type(context, function, operand).and_then(|ty| Ty::of(&context.types, ty));
    let result = Ty::of(&context.types, operation.ty);
    let info = |at: usize| known(operands[at]).unwrap_or_else(|| operand_info(context, operands[at]));
    // What the address adds to the bytes of a load or store (code size only).
    let address_cost = |pointer: Operand| {
        if kind == CostKind::CodeSize {
            tti.access_address_cost(address_form(context, layout, function, pointer), kind)
        } else {
            Cost::FREE
        }
    };
    match &operation.opcode {
        Opcode::Call(call) | Opcode::Invoke(call) => {
            let arguments = operands.len().saturating_sub(1) as i64;
            let callee = crate::memory::callee(context, function, inst).and_then(|id| globals.get(id.0 as usize));
            let Some(callee) = callee else { return Cost::BASIC * (arguments + 1) };
            let name = callee.name.as_deref();
            if let Some(family) = name
                .and_then(|name| name.strip_prefix("llvm."))
                .and_then(|rest| rest.split('.').next())
                .filter(|family| matches!(*family, "memcpy" | "memmove" | "memset"))
                && let Some(length) = operands.get(2)
                && let Some(cost) = tti.memory_intrinsic_cost(
                    family,
                    constant_int(context, *length).and_then(|bits| u64::try_from(bits).ok()),
                    kind,
                )
            {
                return cost;
            }
            // `llvm.vector.reduce.*`: the target's price of the horizontal step
            // (`getArithmeticReductionCost`, `getMinMaxReductionCost`); a float
            // add or multiply without `reassoc` is the ordered one.
            if let Some(Intrinsic::VectorReduce(reduce)) = callee.intrinsic() {
                let vector = operands
                    .get(usize::from(reduce.is_float()))
                    .and_then(|&one| operand_type(context, function, one))
                    .and_then(|ty| vector_of(context, ty));
                let ordered = reduce.is_float() && !operation.flags.contains(Flags::REASSOC);
                return vector
                    .and_then(|vector| tti.vector_reduction_cost(reduce, vector, ordered, kind))
                    .unwrap_or(Cost::INVALID);
            }
            if name.is_some_and(|name| name.starts_with("llvm.fmuladd."))
                && let Some(vector) = vector_of(context, operation.ty)
            {
                return vector_fmuladd_cost(tti, vector, kind).unwrap_or(Cost::INVALID);
            }
            if name.is_some_and(|name| name.starts_with("llvm.")) {
                let arguments: Option<Vec<Ty>> =
                    operands[..operands.len() - 1].iter().map(|&one| modelled(one)).collect();
                let ret = result;
                return match arguments {
                    Some(arguments) => {
                        let name = name.unwrap_or("");
                        let zero_poison = (name.starts_with("llvm.ctlz.") || name.starts_with("llvm.cttz."))
                            && operands.get(1).and_then(|&flag| constant_int(context, flag)) == Some(1);
                        let priced = match zero_poison {
                            true => tti.zero_poison_intrinsic_cost(name, ret, &arguments, kind),
                            false => tti.intrinsic_cost(name, ret, &arguments, kind),
                        };
                        match ret {
                            Some(ty @ Ty::Int(_)) if !priced.valid && is_funnel_shift(name) => {
                                funnel_shift_cost(tti, ty, kind, operands, &|at| info(at))
                            }
                            Some(ty @ Ty::Int(_)) if !priced.valid && is_three_way_compare(name) => {
                                three_way_compare_cost(tti, ty, arguments[0], kind)
                            }
                            _ => priced,
                        }
                    }
                    None => Cost::INVALID,
                };
            }
            let local = matches!(callee.linkage, Linkage::Internal | Linkage::Private);
            if !tti.is_lowered_to_call(name, local) {
                return Cost::BASIC;
            }
            let parameters = match context.types.get(call.function_type) {
                Type::Function { parameters, .. } => parameters.len() as i64,
                _ => arguments,
            };
            tti.direct_call_cost(parameters, kind)
        }
        Opcode::Br | Opcode::Ret | Opcode::Switch | Opcode::IndirectBr => tti.cf_instr_cost(false, kind),
        Opcode::Phi => tti.cf_instr_cost(true, kind),
        Opcode::Freeze => Cost::FREE,
        Opcode::ExtractValue(_) | Opcode::InsertValue(_) => {
            if matches!(operation.opcode, Opcode::InsertValue(_)) && kind != CostKind::RecipThroughput {
                Cost::BASIC
            } else {
                Cost::FREE
            }
        }
        // BasicTTIImpl::getInstructionCost; where the target has no price they
        // are invalid, never cheap.
        Opcode::ExtractElement | Opcode::InsertElement => {
            lane_cost(tti, context, function, inst, operands, kind).unwrap_or(Cost::INVALID)
        }
        Opcode::ShuffleVector(mask) => shuffle_cost(tti, context, function, operands, operation.ty, mask, kind),
        Opcode::Alloca { .. } => {
            if is_static_alloca(function, inst) {
                Cost::FREE
            } else {
                Cost::BASIC
            }
        }
        Opcode::GetElementPtr { source } => {
            let access = sole_access_bytes(context, layout, function, inst);
            gep_cost(tti, context, layout, function, operands, *source, access, kind)
        }
        Opcode::Binary(op) => match result {
            Some(ty) => tti.arithmetic_cost(arith_of(*op), ty, kind, info(0), info(1)),
            // A vector operation; operands that are extensions are shown to
            // the widening forms (`smull`, `uaddl`, ...) as the pin's `Args`
            // are.
            None => vector_of(context, operation.ty)
                .and_then(|vector| {
                    let args = [
                        extended_operand(context, layout, function, operands[0], operands[1]),
                        extended_operand(context, layout, function, operands[1], operands[0]),
                    ];
                    if args.iter().any(Option::is_some) {
                        tti.vector_arithmetic_cost_ext(arith_of(*op), vector, args, kind).ok().flatten()
                    } else {
                        tti.vector_arithmetic_cost(arith_of(*op), vector, kind)
                    }
                })
                .unwrap_or(Cost::INVALID),
        },
        Opcode::FNeg => match result {
            Some(ty) => tti.arithmetic_cost(ArithOp::FNeg, ty, kind, info(0), OperandInfo::ANY),
            None => Cost::INVALID,
        },
        // An address space cast between spaces below 256 makes no code on x86.
        Opcode::Cast(CastOp::AddrSpaceCast) => Cost::FREE,
        Opcode::Cast(op) => match (cast_of(*op), result, modelled(operands[0])) {
            (Some(op), Some(dst), Some(src)) => {
                let of_load = matches!(
                    operands[0],
                    Operand::Value(value) if matches!(function.value(value).def, ValueDef::Instruction(def) if matches!(function.instruction(def).opcode, Opcode::Load { .. }))
                );
                if of_load && let Some(cost) = tti.cast_of_load_cost(op, dst, src, kind) {
                    return cost;
                }
                tti.cast_cost(op, dst, src, kind)
            }
            (None, ..) => Cost::BASIC,
            (Some(op), None, None) => match (
                vector_of(context, operation.ty),
                operand_type(context, function, operands[0]).and_then(|ty| vector_of(context, ty)),
            ) {
                // An extension is judged with what reads it
                // (`GetUserAbsorbedCastCost`).
                (Some(dst), Some(src)) if matches!(op, CastKind::SExt | CastKind::ZExt) => {
                    let users =
                        operation.result.map(|value| ext_users(context, layout, function, value)).unwrap_or_default();
                    tti.vector_ext_cost(op, dst, src, &users, kind).unwrap_or(Cost::INVALID)
                }
                (Some(dst), Some(src)) => tti.vector_cast_cost(op, dst, src, kind).unwrap_or(Cost::INVALID),
                _ => Cost::INVALID,
            },
            _ => Cost::INVALID,
        },
        Opcode::Store { .. }
            if stores_through_index(function, operands[1]) && tti.indexed_store_cost(kind).is_some() =>
        {
            tti.indexed_store_cost(kind).expect("a price")
        }
        // BasicTTIImpl prices the other instructions at one unit.
        Opcode::Atomic(_) => Cost::BASIC,
        Opcode::Store { align, .. } => match modelled(operands[0]) {
            Some(ty) => tti.memory_op_cost(MemoryOp::Store, ty, kind, info(0).constant) + address_cost(operands[1]),
            // A vector store: the target's price, or none.
            None => operand_type(context, function, operands[0])
                .and_then(|stored| {
                    let vector = vector_of(context, stored)?;
                    let align = align.unwrap_or_else(|| layout.align(&context.types, stored));
                    tti.vector_memory_op_cost(MemoryOp::Store, vector, align, kind)
                })
                .map_or(Cost::INVALID, |cost| cost + address_cost(operands[1])),
        },
        Opcode::Load { align, .. } => {
            let mut loaded = operation.ty;
            // A load whose only use is a trunc is priced as the narrower load,
            // for code size.
            if kind == CostKind::CodeSize
                && let Some(value) = operation.result
                && let Some(only) = function.users(value).only()
                && let Opcode::Cast(CastOp::Trunc) = function.instruction(only.user).opcode
            {
                loaded = function.instruction(only.user).ty;
            }
            match Ty::of(&context.types, loaded) {
                Some(ty) => tti.memory_op_cost(MemoryOp::Load, ty, kind, false) + address_cost(operands[0]),
                // A vector load: the target's price, or none.
                None => {
                    let align = align.unwrap_or_else(|| layout.align(&context.types, loaded));
                    vector_of(context, loaded)
                        .and_then(|vector| tti.vector_memory_op_cost(MemoryOp::Load, vector, align, kind))
                        .map_or(Cost::INVALID, |cost| cost + address_cost(operands[0]))
                }
            }
        }
        Opcode::Select => match vector_of(context, operation.ty) {
            Some(vector) => vector_select_cost(function, tti, vector, operands[0], kind),
            None => select_cost(context, tti, operation.ty, operands[0], operands[1], operands[2], kind),
        },
        Opcode::ICmp(_) | Opcode::FCmp(_) => {
            let op = if matches!(operation.opcode, Opcode::ICmp(_)) { CmpSel::ICmp } else { CmpSel::FCmp };
            match modelled(operands[0]) {
                Some(ty) => tti.cmp_sel_cost(op, ty, kind),
                // A compare of vectors: `getCmpSelInstrCost` of the operand
                // type, with the predicate.
                None => {
                    let predicate = compare_predicate(&operation.opcode);
                    operand_type(context, function, operands[0])
                        .and_then(|ty| vector_of(context, ty))
                        .and_then(|vector| tti.vector_cmp_sel_cost(op, vector, predicate, kind))
                        .unwrap_or(Cost::INVALID)
                }
            }
        }
        Opcode::Unreachable | Opcode::Resume | Opcode::LandingPad { .. } | Opcode::VaArg => Cost::BASIC,
    }
}

/// The `ShuffleVector` arm of `TargetTransformInfoImplBase::getInstructionCost`
/// (`shufflemask::classify`); where the target has no price it is invalid,
/// never cheap.
fn shuffle_cost(
    tti: &dyn Tti,
    context: &Context,
    function: &Function,
    operands: &[Operand],
    ty: TypeId,
    mask: &[i32],
    kind: CostKind,
) -> Cost {
    let (Some(source), Some(result)) =
        (operand_type(context, function, operands[0]).and_then(|ty| vector_of(context, ty)), vector_of(context, ty))
    else {
        return Cost::INVALID;
    };
    let undef = |operand: Operand| {
        matches!(
            operand,
            Operand::Constant(c) if matches!(context.get(c).kind, ConstantKind::Undef | ConstantKind::Poison)
        )
    };
    let from_load = |operand: Operand| {
        matches!(
            operand,
            Operand::Value(value) if matches!(function.value(value).def, ValueDef::Instruction(def) if matches!(function.instruction(def).opcode, Opcode::Load { .. }))
        )
    };
    let at = |ty: VectorTy, kind_of_shuffle, mask: &[i32]| tti.shuffle_cost(kind_of_shuffle, ty, mask, kind);
    let classified = classify(mask, source.count as i32, undef(operands[1]));
    // AArch64TTIImpl::getShuffleCost (L7150): at `CodeSize` the splat of a
    // load folds into one `ld1r`, so it is free where the target's
    // `Tti::legal_broadcast_load` says the load can broadcast.
    if kind == CostKind::CodeSize
        && matches!(
            classified,
            Priced::Shuffle { kind: ShuffleKind::Broadcast, .. }
        )
        && from_load(operands[0])
        && tti.legal_broadcast_load(source)
    {
        return Cost::FREE;
    }
    // L7160: a mask the target prices itself comes before the kinds.
    if let Some(price) = tti.mask_shuffle_cost(source, mask) {
        return price;
    }
    let folded = tti.shuffle_of_constants_is_free() && operands.iter().all(|one| matches!(one, Operand::Constant(_)));
    match classified {
        Priced::Free => Cost::FREE,
        Priced::Unpriced => Cost::INVALID,
        // AArch64TTIImpl::getShuffleCost (L7150): at `CodeSize` the splat of a
        // load folds into one `ld1r`, so it is free where the target's
        // `Tti::legal_broadcast_load` says the load can broadcast.
        Priced::Shuffle { kind: ShuffleKind::Broadcast, .. }
            if kind == CostKind::CodeSize && from_load(operands[0]) && tti.legal_broadcast_load(source) =>
        {
            Cost::FREE
        }
        Priced::Shuffle { .. } if folded => Cost::FREE,
        Priced::Shuffle { kind: shuffle, mask, wide } => {
            at(if wide { result } else { source }, shuffle, &mask).unwrap_or(Cost::INVALID)
        }
        // The widened shuffle is asked with the operands, the extract of its
        // low lanes without.
        Priced::Narrowing { mask: _, extract, .. } if folded => {
            at(source, ShuffleKind::ExtractSubvector, &extract).unwrap_or(Cost::INVALID)
        }
        Priced::Narrowing { first, mask: widened, extract } => {
            match (at(source, first, &widened), at(source, ShuffleKind::ExtractSubvector, &extract)) {
                (Some(one), Some(two)) => one + two,
                _ => Cost::INVALID,
            }
        }
    }
}
