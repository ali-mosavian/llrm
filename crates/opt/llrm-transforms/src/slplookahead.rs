//! How well two operands would stand in neighbouring lanes of one vector:
//! `LookAheadHeuristics` (`getShallowScore` l.1119, `getScoreAtLevelRec`
//! l.1317).
//!
//! # Example
//!
//! The second lane adds the two products the other way round. Both are
//! `fmul`; only the loads below them say which goes in which column:
//!
//! ```text
//! r[0] = p[0]*3 + q[0]*5
//! r[1] = q[1]*5 + p[1]*3
//! ;  =>  load <2> p, load <2> q, and no gather
//! ```
//!
//! DEVIATE SLP9 (owner midend, exit 2027-03-31): masked gathers, legal on no
//! baseline target, score as they do where illegal. Exit: a target that has
//! them.

use llrm_analysis::memory::{MemRef, Unit as MemUnit};
use llrm_mir::context::ConstantKind;
use llrm_mir::dense::IdMap;
use llrm_mir::intrinsics::Intrinsic;
use llrm_mir::module::{Function, InstId, Operand, ValueDef};
use llrm_mir::opcode::{CastOp, Opcode};
use llrm_mir::tti::{Tti, VectorTy};
use llrm_mir::types::Type;

use crate::slpcompatibility::commutative;

/// `LookAheadHeuristics`' scores (l.1081).
const CONSECUTIVE_LOADS: i32 = 40;
const SPLAT_LOADS: i32 = 30;
const REVERSED_LOADS: i32 = 30;
const SAME_ENTRY: i32 = 30;
const MASKED_GATHER: i32 = 10;
const CONSECUTIVE_EXTRACTS: i32 = 40;
const REVERSED_EXTRACTS: i32 = 30;
pub(crate) const CONSTANTS: i32 = 15;
const SAME_CONSTANTS: i32 = 17;
const SAME_OPCODE: i32 = 20;
const ALT_OPCODES: i32 = 10;
pub(crate) const SPLAT: i32 = 10;
const UNDEF: i32 = 10;
const FAIL: i32 = 0;
/// `UsesLimit`.
const USES_LIMIT: usize = 64;
/// `slp-max-look-ahead-depth`.
const MAX_LEVEL: usize = 2;

/// Where the scalars stand: the function, its memory, and the entries the tree
/// has made so far.
#[derive(Clone, Copy)]
pub(crate) struct Scalars<'a, 'u> {
    pub(crate) function: &'a Function,
    pub(crate) unit: &'a MemUnit<'u>,
    pub(crate) made: &'a IdMap<InstId, usize>,
    pub(crate) tti: &'a dyn Tti,
}

impl Scalars<'_, '_> {
    pub(crate) fn inst_of(
        &self,
        operand: Operand,
    ) -> Option<InstId> {
        let Operand::Value(id) = operand else { return None };
        match self.function.value(id).def {
            ValueDef::Instruction(inst) if self.function.parent(inst).is_some() => Some(inst),
            _ => None,
        }
    }

    fn kind_of(
        &self,
        operand: Operand,
    ) -> Option<&ConstantKind> {
        let Operand::Constant(id) = operand else { return None };
        Some(&self.unit.context.get(id).kind)
    }

    fn undefined(
        &self,
        operand: Operand,
    ) -> bool {
        matches!(
            self.kind_of(operand),
            Some(ConstantKind::Undef | ConstantKind::Poison)
        )
    }

    pub(crate) fn poison(
        &self,
        operand: Operand,
    ) -> bool {
        matches!(self.kind_of(operand), Some(ConstantKind::Poison))
    }

    /// `isConstant`: a constant that names no address and no expression.
    pub(crate) fn simple_constant(
        &self,
        operand: Operand,
    ) -> bool {
        self.kind_of(operand).is_some_and(|kind| !matches!(kind, ConstantKind::Expr(_) | ConstantKind::Global(_)))
    }

    /// The intrinsic a call is of.
    pub(crate) fn intrinsic(
        &self,
        inst: InstId,
    ) -> Option<Intrinsic> {
        let callee = llrm_mir::memory::callee(self.unit.context, self.function, inst)?;
        self.unit.globals.get(callee.0 as usize)?.intrinsic()
    }

    /// `Instruction::getNumOperands`: a phi's blocks are no operands.
    fn operands(
        &self,
        inst: InstId,
    ) -> Vec<Operand> {
        let operands = &self.function.instruction(inst).operands;
        operands.iter().copied().filter(|operand| !matches!(operand, Operand::Block(_))).collect()
    }

    fn arity(
        &self,
        inst: InstId,
    ) -> usize {
        let operands = &self.function.instruction(inst).operands;
        operands.iter().filter(|operand| !matches!(operand, Operand::Block(_))).count()
    }

    /// `isCommutative`.
    fn commutative(
        &self,
        inst: InstId,
    ) -> bool {
        match &self.function.instruction(inst).opcode {
            Opcode::Binary(op) => commutative(*op),
            Opcode::ICmp(predicate) => predicate.swapped() == *predicate,
            Opcode::FCmp(predicate) => predicate.swapped() == *predicate,
            _ => false,
        }
    }

    /// `getShallowScore` of `a` in the lane before `b`'s, in vectors of
    /// `lanes`, read by `users`; `main_alt` are the operations the column has
    /// taken.
    fn shallow(
        &self,
        a: Operand,
        b: Operand,
        users: [Option<InstId>; 2],
        lanes: usize,
        main_alt: &[Operand],
    ) -> i32 {
        let element = |operand| {
            self.function
                .operand_type(self.unit.context, operand)
                .is_some_and(
                    |ty| matches!(
                        self.unit.context.types.get(ty),
                        Type::Int(_) | Type::Float(_) | Type::Pointer(_)
                    ),
                )
        };
        if !element(a) || !element(b) {
            return FAIL;
        }
        if a == b {
            return match a {
                _ if self.undefined(a) => UNDEF,
                Operand::Constant(_) => SAME_CONSTANTS,
                _ if self.inst_of(a).is_some_and(|inst| self.broadcasts(inst, users, lanes)) => SPLAT_LOADS,
                _ => SPLAT,
            };
        }
        let (first, second) = (self.inst_of(a), self.inst_of(b));
        let same_entry = || match (first.and_then(|i| self.made.get(&i)), second.and_then(|i| self.made.get(&i))) {
            (Some(one), Some(two)) if one == two => SAME_ENTRY,
            _ => FAIL,
        };
        let opcode = |inst: Option<InstId>| inst.map(|inst| &self.function.instruction(inst).opcode);
        if let (Some(Opcode::Load { volatile: one, .. }), Some(Opcode::Load { volatile: two, .. })) =
            (opcode(first), opcode(second))
        {
            let (x, y) = (first.expect("a load"), second.expect("a load"));
            if self.function.parent(x) != self.function.parent(y) || *one || *two {
                return same_entry();
            }
            return match self.distance(x, y) {
                None | Some(0) => same_entry(),
                Some(distance) if distance.unsigned_abs() > lanes as u64 / 2 => MASKED_GATHER,
                Some(distance) if distance > 0 => CONSECUTIVE_LOADS,
                Some(_) => REVERSED_LOADS,
            };
        }
        let constant = |operand| matches!(operand, Operand::Constant(_));
        if constant(a) && constant(b) {
            return CONSTANTS;
        }
        let inserts = |inst| matches!(opcode(inst), Some(Opcode::InsertElement));
        if (constant(a) && inserts(second)) || (constant(b) && inserts(first)) {
            return SAME_OPCODE;
        }
        if let Some((from, at)) = first.and_then(|inst| self.extracted(inst)) {
            if self.undefined(b) {
                return if self.poison(b) || self.undefined(from) { CONSECUTIVE_EXTRACTS } else { SAME_OPCODE };
            }
            if let Some(y) = second.filter(|_| matches!(opcode(second), Some(Opcode::ExtractElement))) {
                let operands = &self.function.instruction(y).operands;
                if self.undefined(operands[1]) {
                    return CONSECUTIVE_EXTRACTS;
                }
                if let Some((other, there)) = self.extracted(y) {
                    if self.undefined(other) {
                        return CONSECUTIVE_EXTRACTS;
                    }
                    if other != from {
                        return ALT_OPCODES;
                    }
                    return match there - at {
                        0 => SPLAT,
                        distance if distance.unsigned_abs() > lanes as u128 / 2 => SAME_OPCODE,
                        distance if distance > 0 => CONSECUTIVE_EXTRACTS,
                        _ => REVERSED_EXTRACTS,
                    };
                }
            }
            return same_entry();
        }
        if let (Some(x), Some(y)) = (first, second) {
            if self.function.parent(x) != self.function.parent(y) {
                return same_entry();
            }
            let selects = |zext: InstId, select: InstId| {
                let (one, two) = (self.function.instruction(zext), self.function.instruction(select));
                matches!(one.opcode, Opcode::Cast(CastOp::ZExt))
                    && matches!(two.opcode, Opcode::Select)
                    && self.function.operand_type(self.unit.context, one.operands[0])
                        == self.function.operand_type(self.unit.context, two.operands[0])
            };
            if selects(x, y) || selects(y, x) {
                return SAME_OPCODE;
            }
            let ops = [main_alt, &[a, b]].concat();
            if let Some(alternate) = self.same_opcode(&ops).map(|state| state.alternates()) {
                let arity = |value| self.inst_of(value).map(|inst| self.arity(inst));
                let main = ops.iter().find_map(|value| arity(*value)).expect("an instruction");
                if (main <= 2 || !main_alt.is_empty() || !alternate)
                    && ops.iter().all(|value| self.poison(*value) || arity(*value) == Some(main))
                {
                    return if alternate { ALT_OPCODES } else { SAME_OPCODE };
                }
            }
        }
        if first.is_some() && self.poison(b) {
            return SAME_OPCODE;
        }
        if self.undefined(b) {
            return UNDEF;
        }
        same_entry()
    }

    /// Whether `inst` is a load the target broadcasts to `lanes` in one
    /// instruction (`isLegalBroadcastLoad`), and no reader but the lanes and
    /// `users` needs it as a scalar.
    fn broadcasts(
        &self,
        inst: InstId,
        users: [Option<InstId>; 2],
        lanes: usize,
    ) -> bool {
        let instruction = self.function.instruction(inst);
        let (Opcode::Load { .. }, Some(result)) = (&instruction.opcode, instruction.result) else { return false };
        let Some(lane) = crate::slptree::lane_ty_of(self.unit.context, instruction.ty) else { return false };
        if !self.tti.legal_broadcast_load(VectorTy { lane, count: lanes as u32 }) {
            return false;
        }
        let readers = self.function.users(result);
        let count = readers.iter().count();
        count == lanes
            || (count < USES_LIMIT
                && readers.iter().all(|used| users.contains(&Some(used.user)) || self.made.contains_key(&used.user)))
    }

    /// The vector and the constant lane an `extractelement` reads.
    fn extracted(
        &self,
        inst: InstId,
    ) -> Option<(Operand, i128)> {
        let instruction = self.function.instruction(inst);
        if !matches!(instruction.opcode, Opcode::ExtractElement) {
            return None;
        }
        match self.kind_of(instruction.operands[1])? {
            ConstantKind::Int(lane) => Some((instruction.operands[0], i128::try_from(*lane).ok()?)),
            _ => None,
        }
    }

    /// `getPointersDiff`: the elements from `one`'s address to `two`'s.
    fn distance(
        &self,
        one: InstId,
        two: InstId,
    ) -> Option<i64> {
        let (one, two) = (self.function.instruction(one), self.function.instruction(two));
        let layout = self.unit.context.types.get(one.ty);
        let bytes: i64 = match layout {
            Type::Int(bits) => i64::from(*bits / 8),
            Type::Float(llrm_mir::types::FloatKind::Float) => 4,
            Type::Float(llrm_mir::types::FloatKind::Double) => 8,
            _ => return None,
        };
        if bytes == 0 || one.ty != two.ty {
            return None;
        }
        let (x, y) = (
            MemRef::at(self.unit, one.operands[0], bytes as u32),
            MemRef::at(self.unit, two.operands[0], bytes as u32),
        );
        let comparable = x.root.is_some() && x.root == y.root && x.base == y.base && x.scale == y.scale;
        (comparable && (y.disp - x.disp) % bytes == 0).then(|| (y.disp - x.disp) / bytes)
    }

    /// `getScoreAtLevelRec`: the shallow score and, below it, the best pairing
    /// of the two instructions' operands.
    pub(crate) fn score_at_level(
        &self,
        a: Operand,
        b: Operand,
        users: [Option<InstId>; 2],
        level: usize,
        lanes: usize,
        main_alt: &[Operand],
    ) -> i32 {
        let mut score = self.shallow(a, b, users, lanes, main_alt);
        let (Some(first), Some(second)) = (self.inst_of(a), self.inst_of(b)) else { return score };
        let (one, two) = (self.operands(first), self.operands(second));
        let opcode = |inst: InstId| &self.function.instruction(inst).opcode;
        let stops = matches!(
            (opcode(first), opcode(second)),
            (Opcode::Load { .. }, Opcode::Load { .. })
        )
            || (one.len() > 2 && two.len() > 2)
            || matches!(
                (opcode(first), opcode(second)),
                (Opcode::ExtractElement, Opcode::ExtractElement)
            );
        if level == MAX_LEVEL || first == second || score == FAIL || stops {
            return score;
        }
        if one.len() != two.len() {
            return SAME_OPCODE;
        }
        let commutes = self.commutative(second);
        let mut used = vec![false; two.len()];
        for (index, operand) in one.iter().enumerate() {
            let range = if commutes { 0..two.len() } else { index..two.len().min(index + 1) };
            let mut best: Option<(i32, usize)> = None;
            for other in range {
                if used[other] {
                    continue;
                }
                let found =
                    self.score_at_level(*operand, two[other], [Some(first), Some(second)], level + 1, lanes, &[]);
                if found > FAIL && best.is_none_or(|(most, _)| found > most) {
                    best = Some((found, other));
                }
            }
            if let Some((most, other)) = best {
                used[other] = true;
                score += most;
            }
        }
        score
    }

    /// `areAllUsersVectorized`.
    pub(crate) fn all_users_vectorized(
        &self,
        inst: InstId,
    ) -> bool {
        let Some(result) = self.function.instruction(inst).result else { return true };
        let users = self.function.users(result);
        users.iter().count() == 1 || users.iter().all(|used| self.made.contains_key(&used.user))
    }
}

/// `getSplatScore`: how much taking `data[lane][candidate]` into column
/// `column` helps or hurts the number of distinct scalars the column holds
/// reaching a power of two.
fn splat_score(
    scalars: &Scalars<'_, '_>,
    data: &[[Operand; 2]],
    used_lanes: &[bool],
    lane: usize,
    column: usize,
    candidate: usize,
) -> i32 {
    let taken = data[lane][candidate];
    let instruction = |operand| scalars.inst_of(operand);
    let Some(inst) = instruction(taken) else { return 0 };
    if taken == data[lane][column] || matches!(
        scalars.function.instruction(inst).opcode,
        Opcode::ExtractElement
    ) {
        return 0;
    }
    // (scalar, the first lane that holds it)
    let mut uniques: Vec<(Operand, usize)> = Vec::new();
    for (other, pair) in data.iter().enumerate() {
        if other == lane {
            continue;
        }
        if instruction(pair[column]).is_none() {
            return 0;
        }
        if !uniques.iter().any(|(value, _)| *value == pair[column]) {
            uniques.push((pair[column], other));
        }
    }
    let with = |value: Operand| uniques.len() as i32 + i32::from(!uniques.iter().any(|(unique, _)| *unique == value));
    let (with_taken, with_kept) = (with(taken), with(data[lane][column]));
    if with_taken == with_kept {
        return 0;
    }
    let ceil = |count: i32| (count as u32).next_power_of_two() as i32;
    let floor = |count: i32| 1i32 << (count as u32).ilog2();
    let shared = uniques.iter().find(|(unique, _)| *unique == taken).is_some_and(|(_, at)| used_lanes[*at]);
    (ceil(with_kept) - with_kept).min(with_kept - floor(with_kept))
        - if shared { with_taken - floor(with_taken) } else { ceil(with_taken) - with_taken }
}

/// `getLookAheadScore` of `data[lane][candidate]` for column `column`, whose
/// operand in the neighbouring lane is `previous`; 0 where it fails.
#[allow(clippy::too_many_arguments)]
pub(crate) fn look_ahead_score(
    scalars: &Scalars<'_, '_>,
    data: &[[Operand; 2]],
    used_lanes: &[bool],
    previous: Operand,
    lane: usize,
    last: usize,
    column: usize,
    candidate: usize,
    main_alt: &[Operand],
) -> i32 {
    /// `ScoreScaleFactor` and `ScoreConstantScaleFactor`.
    const SCALE: i32 = 10;
    const CONSTANT_SCALE: i32 = 6;
    /// `ScoreAllUserVectorized`.
    const ALL_USERS_VECTORIZED: i32 = 10;
    let operand = data[lane][candidate];
    let (left, right) = if lane > last { (previous, operand) } else { (operand, previous) };
    let score = scalars.score_at_level(left, right, [None, None], 1, data.len(), main_alt);
    if score == FAIL {
        return FAIL;
    }
    let splat = splat_score(scalars, data, used_lanes, lane, column, candidate) * SCALE;
    if score <= -splat {
        return FAIL;
    }
    let scale = if left == right && matches!(left, Operand::Constant(_)) { CONSTANT_SCALE } else { SCALE };
    let internal = match (scalars.inst_of(operand), scalars.inst_of(data[lane][column])) {
        (Some(inst), Some(_)) if scalars.all_users_vectorized(inst) => ALL_USERS_VECTORIZED,
        _ => 0,
    };
    (score + splat) * scale + internal
}
