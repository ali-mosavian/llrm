//! `SLPCompatibilityAnalysis`: whether the scalars of a bundle are one
//! operation, each written as the operation it stands in for.
//!
//! # How it works
//! An operation with a constant can be another one: `x << 3` is `x * 8`, `x -
//! 5` is `x + -5`, and `x | 0` is any operation with its identity.
//! [`Side`] keeps the operations every lane so far can be, and those a lane is
//! already (`BinOpSameOpcodeHelper`): the bundle's operation must be both, for
//! no operation is made that no lane has. A lane that shares none of them
//! starts the one alternate operation a bundle may take. An integer compare is
//! exchanged the same way ([`compare_forms`], `CmpSamePredicateHelper`):
//! `x == 0` is `x <u 1`. [`converted`] and [`compared`] are the operands of a
//! lane written as the bundle's operation, [`converted_flags`] the flags that
//! survive it.
//!
//! DEVIATE SLP9 (owner midend, exit 2027-03-31): a `sub` that only compares
//! with zero, `abs` or `fabs` read is not commutative here (`isCommutative`),
//! so its constant left operand is not exchanged. Exit: port it with
//! `VLOperands`' use of the same rule.
//!
//! # Runs
//! Under `slptree` and `slplookahead`, for each bundle and each pair of
//! operands they match.
//!
//! # Used by
//! `slptree`, `slplookahead`.
//!
//! # Example
//! Three products and a shift are one product:
//!
//! ```text
//! [a * 3, b * 5, c << 2, d * 7]  =>  mul <4 x i32> [a, b, c, d], [3, 5, 4, 7]
//! ```

use llrm_analysis::vectorutils::is_trivially_vectorizable;
use llrm_mir::context::{Constant, ConstantKind, Context};
use llrm_mir::intrinsics::Intrinsic;
use llrm_mir::module::{Function, InstId, Operand};
use llrm_mir::opcode::{BinaryOp, Flags, IntPredicate, Opcode};
use llrm_mir::types::{FloatKind, Type, TypeId};

use crate::slpcopyable::identity;
use crate::slplookahead::Scalars;

/// A set of operations, one bit each.
type Forms = u16;

const SHL: Forms = 1;
const ASHR: Forms = 1 << 1;
const MUL: Forms = 1 << 2;
const ADD: Forms = 1 << 3;
const SUB: Forms = 1 << 4;
const FADD: Forms = 1 << 5;
const FSUB: Forms = 1 << 6;
const AND: Forms = 1 << 7;
const OR: Forms = 1 << 8;
const XOR: Forms = 1 << 9;
/// `MainOpBIT`: the operation of the side's own instruction, whichever it is.
const MAIN: Forms = 1 << 10;
/// What an integer operation with its identity can be.
const ANY_INTEGER: Forms = SHL | ASHR | MUL | ADD | SUB | AND | OR | XOR;

/// The operations that are exchanged, in the order one is chosen
/// (`InterchangeableInfo::getOpcode`).
const EXCHANGED: [(BinaryOp, Forms); 10] = [
    (BinaryOp::Shl, SHL),
    (BinaryOp::AShr, ASHR),
    (BinaryOp::Mul, MUL),
    (BinaryOp::Add, ADD),
    (BinaryOp::Sub, SUB),
    (BinaryOp::FAdd, FADD),
    (BinaryOp::FSub, FSUB),
    (BinaryOp::And, AND),
    (BinaryOp::Or, OR),
    (BinaryOp::Xor, XOR),
];

fn form_of(op: BinaryOp) -> Option<Forms> {
    EXCHANGED.iter().find(|(one, _)| *one == op).map(|(_, form)| *form)
}

/// `Instruction::isCommutative`.
pub(crate) fn commutative(op: BinaryOp) -> bool {
    matches!(
        op,
        BinaryOp::Add | BinaryOp::Mul | BinaryOp::And | BinaryOp::Or | BinaryOp::Xor | BinaryOp::FAdd | BinaryOp::FMul
    )
}

fn divides(op: BinaryOp) -> bool {
    matches!(
        op,
        BinaryOp::UDiv | BinaryOp::SDiv | BinaryOp::URem | BinaryOp::SRem
    )
}

fn binary_of(
    function: &Function,
    inst: InstId,
) -> Option<BinaryOp> {
    match function.instruction(inst).opcode {
        Opcode::Binary(op) => Some(op),
        _ => None,
    }
}

/// An `iN` constant: its bits and N.
#[derive(Clone, Copy)]
struct Integer {
    bits: u128,
    width: u32,
}

impl Integer {
    fn mask(self) -> u128 {
        u128::MAX >> (128 - self.width)
    }

    fn signed_min(self) -> u128 {
        1 << (self.width - 1)
    }
}

fn integer_of(
    context: &Context,
    operand: Operand,
) -> Option<Integer> {
    let Operand::Constant(id) = operand else { return None };
    let constant = context.get(id);
    match constant.kind {
        ConstantKind::Int(bits) => Some(Integer { bits, width: context.types.int_bits(constant.ty)? }),
        _ => None,
    }
}

fn is_float(
    context: &Context,
    operand: Operand,
) -> bool {
    matches!(
        operand,
        Operand::Constant(id) if matches!( context.get(id).kind, ConstantKind::Float(_) | ConstantKind::Float80(_) | ConstantKind::Float128(_) )
    )
}

/// `isBinOpWithConstant`: which operand is a number, the second one first.
fn constant_at(
    context: &Context,
    function: &Function,
    inst: InstId,
    op: BinaryOp,
) -> Option<usize> {
    let operands = &function.instruction(inst).operands;
    let number = |at: usize| integer_of(context, operands[at]).is_some() || is_float(context, operands[at]);
    [1, 0].into_iter().find(|at| (*at == 1 || commutative(op)) && number(*at))
}

/// The operations `inst` can be written as, its own (`own`) included
/// (`BinOpSameOpcodeHelper::add`).
fn forms_of(
    context: &Context,
    function: &Function,
    inst: InstId,
    op: BinaryOp,
    own: Forms,
) -> Forms {
    let Some(at) = constant_at(context, function, inst, op) else { return own };
    let Some(value) = integer_of(context, function.instruction(inst).operands[at]) else {
        // `x - c` is `x + -c` for every number `c`; `c - x` is no sum of `x`.
        return if at == 1 && matches!(op, BinaryOp::FAdd | BinaryOp::FSub) { FSUB | FADD } else { own };
    };
    match op {
        BinaryOp::Shl => {
            let forms = match value.bits {
                0 => ANY_INTEGER,
                bits if bits < u128::from(value.width) => MUL | SHL,
                _ => own,
            };
            if value.bits == 1 { forms | ADD } else { forms }
        }
        BinaryOp::Mul if value.bits == 1 => ANY_INTEGER,
        BinaryOp::Mul if value.bits.is_power_of_two() => MUL | SHL,
        BinaryOp::Add | BinaryOp::Sub if value.bits != 0 => SUB | ADD,
        BinaryOp::And if value.bits == value.mask() => ANY_INTEGER,
        BinaryOp::Mul | BinaryOp::And => own,
        BinaryOp::Xor if value.bits == 0 => XOR | OR | SUB | ADD,
        _ if value.bits == 0 => ANY_INTEGER,
        _ => own,
    }
}

/// `InterchangeableInfo`: the main or the alternate operation of a bundle.
struct Side {
    /// The first lane of the side.
    op: BinaryOp,
    /// What every lane so far can be.
    shared: Forms,
    /// What some lane is.
    seen: Forms,
}

impl Side {
    fn new(op: BinaryOp) -> Self {
        Self { op, shared: MAIN | ANY_INTEGER | FADD | FSUB, seen: 0 }
    }

    /// `trySet`.
    fn take(
        &mut self,
        own: Forms,
        forms: Forms,
    ) -> bool {
        let fits = self.shared & forms != 0;
        if fits {
            self.seen |= own;
            self.shared &= forms;
        }
        fits
    }

    /// `getOpcode`, none where no lane is an operation all of them can be.
    fn operation(&self) -> Option<BinaryOp> {
        let found = self.shared & self.seen;
        if found & MAIN != 0 {
            return Some(self.op);
        }
        EXCHANGED.iter().find(|(_, form)| found & form != 0).map(|(op, _)| *op)
    }
}

/// `BinOpSameOpcodeHelper`.
struct Sides {
    main: Side,
    alternate: Option<Side>,
}

impl Sides {
    /// Whether `inst`, a lane of operation `op`, joins the bundle.
    fn add(
        &mut self,
        context: &Context,
        function: &Function,
        inst: InstId,
        op: BinaryOp,
    ) -> bool {
        let may_alternate = !divides(self.main.op) && !divides(op);
        match form_of(op) {
            Some(own) => {
                let forms = forms_of(context, function, inst, op, own);
                self.main.take(own, forms)
                    || (self.alternate.is_some() || may_alternate)
                        && self.alternate.get_or_insert_with(|| Side::new(op)).take(own, forms)
            }
            // An operation nothing is exchanged with stands for itself.
            None => {
                let itself = |side: &mut Side| side.op == op && side.take(MAIN, MAIN);
                itself(&mut self.main)
                    || (self.alternate.is_some() || may_alternate)
                        && itself(self.alternate.get_or_insert_with(|| Side::new(op)))
            }
        }
    }
}

/// `InstructionsState`: the lanes that stand for a bundle's operation and for
/// its alternate one, the same lane where there is none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct State {
    pub(crate) main: InstId,
    alternate: InstId,
}

impl State {
    /// `isAltShuffle`.
    pub(crate) fn alternates(&self) -> bool {
        self.main != self.alternate
    }
}

/// `convertTo` of a binary operation: the operands `inst` has as a `to`, an
/// operation [`Scalars::same_opcode`] found it can be.
pub(crate) fn converted(
    context: &Context,
    function: &Function,
    inst: InstId,
    to: BinaryOp,
) -> [Operand; 2] {
    let instruction = function.instruction(inst);
    let operands = [instruction.operands[0], instruction.operands[1]];
    let from = binary_of(function, inst).expect("a binary operation");
    if from == to {
        return operands;
    }
    let at = constant_at(context, function, inst, from).expect("a lane that is exchanged has a constant");
    let (value, constant) = (operands[1 - at], operands[at]);
    let ty = function.operand_type(context, constant).expect("a typed constant");
    let neutral = || identity(to).expect("an exchanged operation has an identity");
    let number = match integer_of(context, constant) {
        None => negated(context, ty, constant),
        Some(one) => {
            let number = match (from, to) {
                (BinaryOp::Shl, BinaryOp::Add) if one.bits == 1 => return [value, value],
                (BinaryOp::Shl, BinaryOp::Mul) => (1u128 << one.bits) as i128,
                (BinaryOp::Mul, BinaryOp::Shl) => i128::from(one.bits.trailing_zeros()),
                (BinaryOp::Add, BinaryOp::Sub) | (BinaryOp::Sub, BinaryOp::Add) => one.bits.wrapping_neg() as i128,
                _ => neutral(),
            };
            Operand::Constant(context.int(ty, number))
        }
    };
    if at == 1 || !commutative(to) { [value, number] } else { [number, value] }
}

/// The number `-constant`.
fn negated(
    context: &Context,
    ty: TypeId,
    constant: Operand,
) -> Operand {
    let Operand::Constant(id) = constant else { unreachable!("a number is a constant") };
    let single = matches!(context.types.get(ty), Type::Float(FloatKind::Float));
    let kind = match context.get(id).kind {
        ConstantKind::Float(bits) => ConstantKind::Float(bits ^ if single { 1 << 31 } else { 1 << 63 }),
        ConstantKind::Float80(bits) => ConstantKind::Float80(bits ^ 1 << 79),
        ConstantKind::Float128(bits) => ConstantKind::Float128(bits ^ 1 << 127),
        _ => unreachable!("a float constant"),
    };
    Operand::Constant(context.constant(Constant { ty, kind }))
}

/// The flags of `inst` that hold of it written as `to` (`PropagateIRFlags`).
/// Negating the constant of a sum turns the values that do not wrap unsigned
/// into those that do, and the most negative number is its own negation; `x *
/// INT_MIN` and `x << width - 1` wrap signed for different `x`.
pub(crate) fn converted_flags(
    context: &Context,
    function: &Function,
    inst: InstId,
    to: BinaryOp,
) -> Flags {
    let instruction = function.instruction(inst);
    let flags = instruction.flags;
    let from = binary_of(function, inst).expect("a binary operation");
    let number = instruction.operands.iter().find_map(|operand| integer_of(context, *operand));
    let Some(number) = number.filter(|_| from != to) else { return flags };
    let lost = match (from, to) {
        (BinaryOp::Add, BinaryOp::Sub) | (BinaryOp::Sub, BinaryOp::Add) if number.bits != 0 => {
            if number.bits == number.signed_min() { Flags::NUW.union(Flags::NSW) } else { Flags::NUW }
        }
        (BinaryOp::Mul, BinaryOp::Shl) if number.bits == number.signed_min() => Flags::NSW,
        (BinaryOp::Shl, BinaryOp::Mul) if number.bits == u128::from(number.width - 1) => Flags::NSW,
        _ => Flags::default(),
    };
    flags.without(lost)
}

/// The predicates in the order of `CmpInst::Predicate`, which one is chosen
/// in.
const PREDICATES: [IntPredicate; 10] = [
    IntPredicate::Eq,
    IntPredicate::Ne,
    IntPredicate::Ugt,
    IntPredicate::Uge,
    IntPredicate::Ult,
    IntPredicate::Ule,
    IntPredicate::Sgt,
    IntPredicate::Sge,
    IntPredicate::Slt,
    IntPredicate::Sle,
];

/// The compares `(predicate, constant)` that hold for the same `x` as `x
/// predicate value`, its own included (`getCmpBoundaryFamily`,
/// `getFormsMask`): one that holds for a single number, or for all but one, is
/// an equality, and an order where the number is the least or the greatest.
fn compare_forms(
    predicate: IntPredicate,
    value: Integer,
) -> Vec<(IntPredicate, u128)> {
    let mask = value.mask();
    let ends = |predicate: IntPredicate| match predicate.is_signed() {
        true => (value.signed_min(), value.signed_min() - 1),
        false => (0, mask),
    };
    let after = |bits: u128| bits.wrapping_add(1) & mask;
    let before = |bits: u128| bits.wrapping_sub(1) & mask;
    // What `x predicate bits` singles out, and whether by leaving it out.
    let singled = |predicate: IntPredicate, bits: u128| {
        use IntPredicate::*;
        let (least, most) = ends(predicate);
        match predicate {
            Eq => Some((false, bits)),
            Ne => Some((true, bits)),
            Ult | Slt if bits == after(least) => Some((false, least)),
            Ult | Slt if bits == most => Some((true, most)),
            Ule | Sle if bits == least => Some((false, least)),
            Ule | Sle if bits == before(most) => Some((true, most)),
            Ugt | Sgt if bits == least => Some((true, least)),
            Ugt | Sgt if bits == before(most) => Some((false, most)),
            Uge | Sge if bits == after(least) => Some((true, least)),
            Uge | Sge if bits == most => Some((false, most)),
            _ => None,
        }
    };
    let own = singled(predicate, value.bits);
    PREDICATES
        .into_iter()
        .filter_map(|other| {
            if other == predicate {
                return Some((other, value.bits));
            }
            let (_, number) = own?;
            [number, after(number), before(number)]
                .into_iter()
                .find(|bits| singled(other, *bits) == own)
                .map(|bits| (other, bits))
        })
        .collect()
}

/// `getAdjustedConstant`: the constant `inst` compares with as a `to`, where
/// it can be one.
fn adjusted(
    context: &Context,
    function: &Function,
    inst: InstId,
    to: IntPredicate,
) -> Option<u128> {
    let instruction = function.instruction(inst);
    let Opcode::ICmp(predicate) = instruction.opcode else { return None };
    let value = integer_of(context, instruction.operands[1])?;
    compare_forms(predicate, value).into_iter().find(|(one, _)| *one == to).map(|(_, bits)| bits)
}

/// The operands of the compare `inst` written as an `icmp to`, and whether the
/// sign of its constant changed (`samesign` does not survive that): its own,
/// with an adjusted constant, or swapped.
pub(crate) fn compared(
    context: &Context,
    function: &Function,
    inst: InstId,
    to: IntPredicate,
) -> Option<([Operand; 2], bool)> {
    let instruction = function.instruction(inst);
    let Opcode::ICmp(predicate) = instruction.opcode else { return None };
    let [left, right] = [instruction.operands[0], instruction.operands[1]];
    if predicate == to {
        return Some(([left, right], false));
    }
    if let Some(bits) = adjusted(context, function, inst, to) {
        let value = integer_of(context, right)?;
        let ty = function.operand_type(context, right)?;
        let sign = value.signed_min();
        let number = Operand::Constant(context.int(ty, bits as i128));
        return Some(([left, number], bits & sign != value.bits & sign));
    }
    (predicate.swapped() == to).then_some(([right, left], false))
}

impl Scalars<'_, '_> {
    /// `getSharedPredicate`: the predicate every lane can have and one has,
    /// `main`'s where it is one.
    fn shared_predicate(
        &self,
        insts: &[InstId],
        main: IntPredicate,
    ) -> Option<IntPredicate> {
        let mut shared = PREDICATES.to_vec();
        let mut seen = Vec::new();
        for inst in insts {
            let instruction = self.function.instruction(*inst);
            let Opcode::ICmp(predicate) = instruction.opcode else { return None };
            match integer_of(self.unit.context, instruction.operands[1]) {
                Some(value) => {
                    let forms = compare_forms(predicate, value);
                    shared.retain(|one| forms.iter().any(|(form, _)| form == one));
                }
                None => shared.retain(|one| *one == predicate),
            }
            seen.push(predicate);
        }
        shared.retain(|one| seen.contains(one));
        shared.iter().copied().find(|one| *one == main).or_else(|| shared.first().copied())
    }

    /// `areCompatibleCmpOps`: a pair of operands is alike in the two compares.
    fn compatible_operands(
        &self,
        base: [Operand; 2],
        other: [Operand; 2],
    ) -> bool {
        let instruction = |operand: &Operand| self.inst_of(*operand).is_some();
        base.iter().zip(&other).any(|(one, two)| self.simple_constant(*one) && self.simple_constant(*two))
            || !base.iter().chain(&other).any(instruction)
            || base.iter().zip(&other).any(|(one, two)| one == two)
            || base.iter().zip(&other).any(|(one, two)| self.same_opcode(&[*one, *two]).is_some())
    }

    /// `isCmpSameOrSwapped`: one predicate and compatible operands, as the
    /// compares stand or with one swapped.
    fn same_or_swapped<P: PartialEq + Copy>(
        &self,
        (base, base_predicate): (InstId, P),
        (inst, predicate, swapped): (InstId, P, P),
    ) -> bool {
        let operands = |inst: InstId| {
            let operands = &self.function.instruction(inst).operands;
            [operands[0], operands[1]]
        };
        let (base, [left, right]) = (operands(base), operands(inst));
        (base_predicate == predicate && self.compatible_operands(base, [left, right]))
            || (base_predicate == swapped && self.compatible_operands(base, [right, left]))
    }

    /// The compares of `getSameOpcode`; `predicate` gives a lane's and its
    /// swapped one.
    fn same_compare<P: PartialEq + Copy>(
        &self,
        insts: &[InstId],
        lanes: usize,
        predicate: impl Fn(InstId) -> Option<(P, P)>,
        shared: impl Fn(InstId) -> bool,
    ) -> Option<State> {
        let main = insts[0];
        let (base, _) = predicate(main)?;
        // `SwappedPredsCompatible`: more than two predicates, two where a
        // swapped one is the same.
        let (mut distinct, mut unswapped) = (vec![base], vec![base]);
        for inst in insts {
            let (one, swapped) = predicate(*inst)?;
            if !unswapped.contains(&one) {
                unswapped.push(one);
            }
            if !distinct.contains(&one) && !distinct.contains(&swapped) {
                distinct.push(one);
            }
        }
        let swaps = lanes == 2 || (insts.len() == lanes && unswapped.len() > 2 && distinct.len() == 2);
        let source =
            |inst: InstId| self.function.operand_type(self.unit.context, self.function.instruction(inst).operands[0]);
        let mut alternate = main;
        for &inst in insts {
            if source(inst) != source(main) {
                return None;
            }
            let (one, swapped) = predicate(inst)?;
            let of_base = base == one || base == swapped;
            if (swaps && of_base) || self.same_or_swapped((main, base), (inst, one, swapped)) || shared(inst) {
                continue;
            }
            let (other, _) = predicate(alternate)?;
            if main != alternate {
                if self.same_or_swapped((alternate, other), (inst, one, swapped)) {
                    continue;
                }
            } else if base != one {
                alternate = inst;
                continue;
            }
            if !of_base && other != one && other != swapped {
                return None;
            }
        }
        Some(State { main, alternate })
    }

    /// Whether `inst` can stand in a bundle of `main`'s, neither of them a
    /// binary operation, a cast or a compare.
    fn same_other(
        &self,
        main: InstId,
        inst: InstId,
    ) -> bool {
        let (first, other) = (self.function.instruction(main), self.function.instruction(inst));
        let base =
            |inst: InstId| self.function.operand_type(self.unit.context, self.function.instruction(inst).operands[0]);
        match (&first.opcode, &other.opcode) {
            (Opcode::Load { volatile: one, .. }, Opcode::Load { volatile: two, .. }) => !one && !two,
            (Opcode::GetElementPtr { .. }, Opcode::GetElementPtr { .. }) => {
                other.operands.len() == 2 && base(main) == base(inst)
            }
            (Opcode::ExtractElement, Opcode::ExtractElement) => self.simple_constant(other.operands[1]),
            (Opcode::Call(_), Opcode::Call(_)) => {
                let fused = |inst| matches!(
                    self.intrinsic(inst),
                    Some(Intrinsic::Fma | Intrinsic::FMulAdd)
                );
                first.operands.last() == other.operands.last() || (fused(main) && fused(inst))
            }
            (one, two) => std::mem::discriminant(one) == std::mem::discriminant(two),
        }
    }

    /// `getSameOpcode`: the operation `values` are, and the alternate one some
    /// of them are; none where they are more than two or no operations.
    pub(crate) fn same_opcode(
        &self,
        values: &[Operand],
    ) -> Option<State> {
        let mut insts = Vec::with_capacity(values.len());
        for value in values {
            match self.inst_of(*value) {
                Some(inst) => insts.push(inst),
                None if self.poison(*value) => {}
                None => return None,
            }
        }
        let main = *insts.first()?;
        let (function, context) = (self.function, self.unit.context);
        let opcode = |inst: InstId| &function.instruction(inst).opcode;
        let (lanes, count) = (values.len(), insts.len());
        if (lanes > 2 && !matches!(opcode(main), Opcode::Phi) && count < lanes / 2) || (lanes == 2 && count < 2) {
            return None;
        }
        // A division or a call of poison may be undefined.
        let traps = |inst: &InstId| match opcode(*inst) {
            Opcode::Binary(op) => divides(*op) || matches!(op, BinaryOp::FDiv | BinaryOp::FRem),
            Opcode::Call(_) => true,
            _ => false,
        };
        if count != lanes && insts.iter().any(traps) {
            return None;
        }
        match opcode(main) {
            // One operation in every lane is that operation: no constant is
            // read.
            Opcode::Binary(first) if insts.iter().all(|inst| binary_of(function, *inst) == Some(*first)) => {
                Some(State { main, alternate: main })
            }
            Opcode::Binary(first) => {
                let mut sides = Sides { main: Side::new(*first), alternate: None };
                for &inst in &insts {
                    if !sides.add(context, function, inst, binary_of(function, inst)?) {
                        return None;
                    }
                }
                let lane = |op: BinaryOp| insts.iter().copied().find(|inst| binary_of(function, *inst) == Some(op));
                let main = lane(sides.main.operation()?)?;
                let alternate = match sides.alternate {
                    Some(side) => lane(side.operation()?)?,
                    None => main,
                };
                Some(State { main, alternate })
            }
            Opcode::Cast(first) => {
                let source = |inst: InstId| function.operand_type(context, function.instruction(inst).operands[0]);
                let mut alternate = main;
                for &inst in &insts {
                    let Opcode::Cast(op) = opcode(inst) else { return None };
                    if source(inst) != source(main) {
                        return None;
                    }
                    if op != first && opcode(inst) != opcode(alternate) {
                        if alternate != main {
                            return None;
                        }
                        alternate = inst;
                    }
                }
                Some(State { main, alternate })
            }
            Opcode::ICmp(first) => {
                let of = |inst: InstId| match opcode(inst) {
                    Opcode::ICmp(one) => Some((*one, one.swapped())),
                    _ => None,
                };
                let shared = (count == lanes).then(|| self.shared_predicate(&insts, *first)).flatten();
                let fits = |inst: InstId| {
                    shared.is_some_and(|to| {
                        of(inst).is_some_and(|(one, _)| one == to) || adjusted(context, function, inst, to).is_some()
                    })
                };
                let state = self.same_compare(&insts, lanes, of, fits)?;
                match shared.filter(|to| to != first) {
                    Some(to) => {
                        let main = insts.iter().copied().find(|inst| of(*inst).is_some_and(|(one, _)| one == to))?;
                        Some(State { main, alternate: main })
                    }
                    None => Some(state),
                }
            }
            Opcode::FCmp(_) => {
                let of = |inst: InstId| match opcode(inst) {
                    Opcode::FCmp(one) => Some((*one, one.swapped())),
                    _ => None,
                };
                self.same_compare(&insts, lanes, of, |_| false)
            }
            Opcode::Call(_) if !self.intrinsic(main).is_some_and(is_trivially_vectorizable) => None,
            _ if !insts.iter().all(|inst| self.same_other(main, *inst)) => None,
            Opcode::Call(_) => {
                // `fma` and `fmuladd` make one vector `fma`.
                let fused = insts.iter().copied().find(|inst| self.intrinsic(*inst) == Some(Intrinsic::Fma));
                let main = fused.unwrap_or(main);
                Some(State { main, alternate: main })
            }
            _ => Some(State { main, alternate: main }),
        }
    }
}

#[cfg(test)]
#[path = "slpcompatibility_tests.rs"]
mod tests;
