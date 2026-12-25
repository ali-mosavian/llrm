//! `LoopVectorizePass`: widens the loops the legality check accepts and the
//! planner prices, by the factors it chooses.
//!
//! # How it works
//! A translation of LLVM `d1106deb71cc` `LoopVectorize.cpp`
//! (`processLoop`,
//! [L7714](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/Vectorize/LoopVectorize.cpp#L7714))
//! over the translated parts: [`can_vectorize`] (`LoopVectorizationLegality`),
//! [`plan`] (`LoopVectorizationPlanner`) and the execution of the plan
//! (`VPlan::execute`, `InnerLoopVectorizer`). For each innermost loop of the
//! function the pass asks legality, extracts the recipes (the loop's memory
//! accesses and control), asks the planner for VF and IC and, if both agree,
//! rewrites the loop: each load becomes `IC` wide loads of `VF` lanes, each
//! store `IC` wide stores of the loaded values (the part `k` at
//! `k * VF` elements past the first), and the induction steps by `VF * IC`.
//!
//! # Example
//! ```text
//! loop: %i = phi [0, %ph], [%n, %loop]       loop: %i = phi [0, %ph], [%n, %loop]
//!       %v = load i16, gep %a, %i      =>          %wide.load = load <8 x i16>, gep %a, %i
//!       store i16 %v, gep %b, %i                   %g1 = gep (gep %a, %i), 8
//!       %n = add nuw nsw %i, 1                     %wide.load1 = load <8 x i16>, %g1 ...
//!       br (%n == 1920) ...                        %n = add nuw nsw %i, 16
//! ```
//!
//! # DEVIATE rows
//! - LVP1 the vector loop is made in place: the scalar induction is the vector
//!   loop's `index` (the pin makes `vector.ph`, `vector.body`, `middle.block`
//!   and keeps the scalar loop as the remainder). The remainder is a copy of
//!   the loop made first ([`crate::loopvectorizeskeleton`]); with a constant
//!   trip count VF x IC divides there is none, as in the pin after SimplifyCFG.
//!   Exit: the VPlan skeleton (VP1).
//! - LVP2 a loop whose induction value is used after the loop, or whose exit
//!   test is not `icmp eq`/`ne`, or an `ult`/`slt` of the stepped up-counting
//!   induction (the loop continuing while it holds) against a loop-invariant
//!   bound, is left alone (the induction may start anywhere: the pin's VPlan
//!   makes its own canonical IV). An `ult`/`slt` is taken where SCEV computes
//!   the backedge-taken count (a step that may wrap has none, as the pin's,
//!   which has no predicates here, LV-D3). Exit: the middle block's fix-ups of
//!   live-outs (LVP5) and the exit tests `ult`/`slt` of a loop that counts
//!   down.
//! - LVP3 recipes are loads and stores of consecutive addresses and the loop
//!   control (VP2 of the planner): a stored value is a loaded value or a
//!   loop-invariant one (broadcast in the preheader, as the pin's
//!   `broadcast.splat`). Exit: reverse accesses.
//! - LVP5 recipes also include integer `add`, `sub`, `mul`, `and`, `or`, `xor`
//!   and shifts by a constant, on loaded and loop-invariant operands (the pin's
//!   `VPWidenRecipe`). LVP6 a shift by anything else is left scalar. An
//!   operation of the induction is widened on a `vec.ind` phi
//!   (`VPWidenIntOrFpInductionRecipe`): the integer induction read as a value,
//!   or its `trunc`; a floating-point induction is not.
//! - LVP7 recipes also include `icmp`, `fcmp` (read only by the condition of a
//!   select) and `select` by such a compare (`VPWidenRecipe`,
//!   `VPWidenSelectRecipe`), where the backend selects vector compares
//!   (`Tti::selects_vector_compares`). A select by a loop-invariant condition
//!   (a scalar `i1` in the pin) and a compare read otherwise (an `i1` vector
//!   `and`/`zext`) stay scalar. Exit: LV-S1 (owner llrm-arm64-vec, 2026-11-24).
//! - LVP4 the new instructions carry no metadata (`!tbaa`, `!alias.scope`).
//!
//! # Runs
//! At `loop-vectorize` (l.1354 of `PassBuilderPipelines.cpp`), only where the
//! target takes vector values (`Machine::has_vector_mir`).

use llrm_analysis::aggregate::AggregateAA;
use llrm_analysis::interleavedaccess::InterleavedAccessInfo;
use llrm_analysis::ivdescriptors::{InductionKind, RecurKind};
use llrm_analysis::loopaccess::{SymbolicStrideMap, get_ptr_stride};
use llrm_analysis::loopaccessinfo::LoopAccessInfo;
use llrm_analysis::memory;
use llrm_analysis::scev::analysis::ScevSession;
use llrm_analysis::scev::{Cx, ScalarEvolution};
use llrm_mir::context::{Constant, ConstantKind, Context};
use llrm_mir::dense::IdMap;
use llrm_mir::edit::Position;
use llrm_mir::intrinsics::Intrinsic;
use llrm_mir::loopinfo::Loop;
use llrm_mir::module::{BlockId, Function, InstId, Operand, ValueId};
use llrm_mir::opcode::{BinaryOp, CallInfo, CastOp, Flags, FloatPredicate, IntPredicate, Opcode, Tail};
use llrm_mir::passes::{self, Analyses, FunctionPass, PreservedAnalyses};
use llrm_mir::tti::{ArithOp, CmpSel, ExtOperand, ExtUser, MemoryOp, Predicate, Ty};
use llrm_mir::types::{FloatKind, Type, TypeId};

use crate::lcssa::from_arms;
use crate::loopvectorizeearlyexit as early_exit;
use crate::loopvectorizeifconvert as if_convert;
use crate::loopvectorizeinterleave::{self as interleave, Extracted};
use crate::loopvectorizelegality::{Legality, can_vectorize, const_int_step, widened_intrinsic};
use crate::loopvectorizenarrow as narrow;
use crate::loopvectorizeplan::cheaper_per_lane;
use crate::loopvectorizeplan::{
    Live, LoopFacts, Plan, Pressure, Recipe, ScalarFacts, choose_interleave, epilogue_vf, pin_may_vectorize, plan,
};
use crate::loopvectorizeskeleton::{self as skeleton, Shape, Skeleton};
use crate::runtimechecks::Rewriter;

/// `LoopVectorizePass`.
#[derive(Clone, Copy, Debug, Default)]
pub struct LoopVectorize {
    /// Vectorize whatever the target says of vector values (the unit tests').
    pub always: bool,
    /// `LoopVectorizeOptions::VectorizeOnlyWhenForced`
    /// (`!PTO.LoopVectorization`, clang's -O1). The pin still widens a loop
    /// that carries `llvm.loop.vectorize.enable`; DEVIATE LV-F1: no
    /// frontend of llrm emits that hint, so a forced loop is not looked
    /// for. Owner arm64-vec, exit 2026-11-24.
    pub only_when_forced: bool,
    /// Widen compares and selects whatever the target says of its backend
    /// (the unit tests').
    pub compares: bool,
    /// Widen the loads and stores of interleave groups whatever the target
    /// says of its backend (the unit tests').
    pub interleaves: bool,
    /// gcc's `vect-cost-model=very-cheap` (VP9 of the planner): no scalar
    /// epilogue, as at `optsize`.
    pub very_cheap: bool,
}

/// What an operand of a widened instruction is.
#[derive(Clone, Copy, Debug)]
enum Source {
    /// The result of a load or binary operation of the loop: its wide parts.
    Wide(InstId),
    /// A loop-invariant value: the pin's `broadcast.splat`.
    Splat(Operand),
}

/// One load or store of the loop, by the instruction it widens.
#[derive(Clone, Copy, Debug)]
struct Access {
    inst: InstId,
    is_load: bool,
    /// The scalar element type.
    element: TypeId,
    align: u64,
    /// The elements the address moves by per iteration: 1 is consecutive;
    /// any other is scalarized (`CM_Scalarize`: a scalar access per lane).
    stride: i64,
    /// For a store, the value it stores.
    stored: Option<Source>,
    /// The loop counts down and the access moves with it: the lanes are the
    /// elements below the address, in memory order.
    reverse: bool,
    /// The address moves by a loop-invariant amount that is no constant
    /// (`a[j * stride]`): each lane's address is the address computation run
    /// again at that lane's index (`VPReplicateRecipe`), and `stride` is 0.
    replicate: bool,
}

/// A full interleave group (`InterleaveGroup`): the accesses `factor` elements
/// apart that one wide access and `factor` shuffles replace.
#[derive(Clone, Debug)]
struct Interleaved {
    /// The members in index order; every index has one (a full group).
    members: Vec<InstId>,
    /// The member the wide access is made at (`getInsertPos`): the first load
    /// or the last store of the group in program order.
    insert: InstId,
    is_load: bool,
    element: TypeId,
    align: u64,
    /// For a store, the value each member stores.
    stored: Vec<Source>,
}

/// What a widened operation computes: a binary operation, `fneg`, a cast, a
/// compare, a select, or the call of `llvm.fmuladd` or `llvm.{s,u}{max,min}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WideOp {
    Binary(BinaryOp),
    FNeg,
    FMulAdd,
    /// `llvm.{s,u}{max,min}` (`VPWidenIntrinsicRecipe`).
    IntMinMax {
        signed: bool,
        max: bool,
    },
    Cast(CastOp),
    /// `VPWidenRecipe` of a compare: a vector of `i1`.
    ICmp(IntPredicate),
    FCmp(FloatPredicate),
    /// `VPWidenSelectRecipe`: the condition is a widened compare.
    Select,
}

impl WideOp {
    fn arity(self) -> usize {
        match self {
            WideOp::Binary(_) | WideOp::ICmp(_) | WideOp::FCmp(_) | WideOp::IntMinMax { .. } => 2,
            WideOp::FNeg | WideOp::Cast(_) => 1,
            WideOp::FMulAdd | WideOp::Select => 3,
        }
    }
}

/// A binary operation, `fneg` or `fmuladd` of the loop, widened lane by lane.
#[derive(Clone, Copy, Debug)]
struct Operation {
    inst: InstId,
    op: WideOp,
    flags: Flags,
    element: TypeId,
    /// The scalar type of the operands (a cast's source; else `element`).
    operand_element: TypeId,
    /// The first `op.arity()` are read.
    operands: [Source; 3],
}

/// An instruction of the loop that is widened, in program order.
#[derive(Clone, Debug)]
enum Step {
    Access(Access),
    Interleave(Interleaved),
    Operation(Operation),
    Induction(Induction),
    /// A reduction's phi: one vector phi per part, from the identity.
    Reduction(interleave::Reduction),
}

/// A widened induction (`vec.ind`): the integer induction, or its `trunc`.
#[derive(Clone, Copy, Debug)]
struct Induction {
    /// The instruction whose value the lanes are: the induction phi or the
    /// `trunc` of it.
    inst: InstId,
    /// The scalar type of a lane.
    element: TypeId,
    /// The induction's start; the lanes begin at it (truncated to `element`).
    start: Operand,
    /// The type the induction is held in, if `inst` truncates it.
    truncated_from: Option<TypeId>,
}

/// What the transform needs to rewrite a planned loop.
struct Widening {
    steps: Vec<Step>,
    /// The `add` that steps the induction, and which of its operands is the
    /// constant step.
    step: InstId,
    step_operand: usize,
    index_ty: TypeId,
    /// The primary induction's phi: the index a replicated address is run at.
    primary_phi: Operand,
    /// Where the control flow around the vector loop is made.
    shape: Shape,
    /// The induction counts down.
    reverse: bool,
    /// The reductions, whose totals the middle block computes.
    reductions: Vec<interleave::Reduction>,
}

/// Why a loop is left alone (LV: Not vectorizing: ...).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Skipped(pub &'static str);

pub(crate) fn element_ty(
    cx: &Cx,
    ty: TypeId,
) -> Option<Ty> {
    match cx.context.types.get(ty) {
        Type::Int(bits @ (8 | 16 | 32 | 64)) => Some(Ty::Int(*bits)),
        // `v4f32`, `v2f64`: the float lanes `FPR128` holds.
        Type::Float(FloatKind::Float) => Some(Ty::Float),
        Type::Float(FloatKind::Double) => Some(Ty::Double),
        _ => None,
    }
}

/// Whether every vector of the widened loop is a whole number of registers
/// (`VF` lanes of its element type, of each operand's too). `d_registers`: an
/// integer vector of half a register is the D-register type, which the
/// backend selects where it selects vector compares. A compare's `i1` result
/// has no register: the target's compare makes it.
fn fills_registers(
    cx: &Cx,
    widening: &Widening,
    vf: u32,
    register_bits: u32,
    d_registers: bool,
) -> bool {
    let whole = |ty: TypeId| {
        let bits = u64::from(vf) * u64::from(cx.layout.size_bits(&cx.context.types, ty));
        bits % u64::from(register_bits) == 0
            || (d_registers && matches!(cx.context.types.get(ty), Type::Int(_)) && bits == u64::from(register_bits) / 2)
    };
    widening.steps.iter().all(|step| match step {
        Step::Access(access) => whole(access.element),
        Step::Interleave(group) => whole(group.element),
        Step::Operation(operation) => {
            (matches!(operation.op, WideOp::ICmp(_) | WideOp::FCmp(_)) || whole(operation.element))
                        // A mask (`<VF x i1>`) is held in the registers of its
                        // compare.
                        && (matches!(cx.context.types.get(operation.operand_element), Type::Int(1))
                            || whole(operation.operand_element))
        }
        Step::Induction(induction) => whole(induction.element),
        Step::Reduction(reduction) => element_ty(cx, reduction.ty).is_some() && whole(reduction.ty),
    })
}

/// The widened loop's values by where they live: each step that makes a value
/// to its last reader, a vector induction and a reduction's phi too. A
/// loop-invariant vector operand is counted once (`calculateRegisterUsage`).
fn register_pressure(
    cx: &Cx,
    widening: &Widening,
) -> Pressure {
    let lane_of = |ty: TypeId| element_ty(cx, ty).unwrap_or(Ty::Int(1));
    let mut made: Vec<(InstId, Ty, usize)> = Vec::new();
    for (at, step) in widening.steps.iter().enumerate() {
        match step {
            Step::Access(access) if access.is_load => made.push((access.inst, lane_of(access.element), at)),
            Step::Operation(operation) => made.push((operation.inst, lane_of(operation.element), at)),
            Step::Induction(induction) => made.push((induction.inst, lane_of(induction.element), at)),
            Step::Reduction(reduction) => made.push((reduction.phi, lane_of(reduction.ty), at)),
            _ => {}
        }
    }
    let mut last_read: Vec<usize> = made.iter().map(|(_, _, at)| *at).collect();
    let mut invariants: Vec<(Operand, Ty)> = Vec::new();
    let mut read = |source: Source, at: usize, lane: Ty, last_read: &mut Vec<usize>| match source {
        Source::Wide(def) => {
            if let Some(index) = made.iter().position(|(inst, _, _)| *inst == def) {
                last_read[index] = last_read[index].max(at);
            }
        }
        Source::Splat(operand @ Operand::Value(_)) => {
            if !invariants.iter().any(|(one, _)| *one == operand) {
                invariants.push((operand, lane));
            }
        }
        Source::Splat(_) => {}
    };
    for (at, step) in widening.steps.iter().enumerate() {
        match step {
            Step::Access(access) if !access.is_load => {
                if let Some(stored) = access.stored {
                    read(stored, at, lane_of(access.element), &mut last_read);
                }
            }
            Step::Operation(operation) => {
                for source in &operation.operands[..operation.op.arity()] {
                    read(*source, at, lane_of(operation.operand_element), &mut last_read);
                }
            }
            _ => {}
        }
    }
    // The induction's vector is read by its own step at the loop's end.
    let end = widening.steps.len();
    let live = made
        .iter()
        .zip(&last_read)
        .map(|((inst, lane, start), &read_at)| {
            let carried = widening.steps.iter().any(|step| matches!(step, Step::Induction(one) if one.inst == *inst));
            Live { lane: *lane, start: *start, end: if carried { end } else { read_at } }
        })
        .collect();
    Pressure { live, invariants: invariants.into_iter().map(|(_, lane)| lane).collect() }
}

/// The integer induction that steps by one and its step instruction.
pub(crate) fn primary_and_step(
    se: &mut ScalarEvolution,
    legality: &Legality,
) -> Result<(InstId, InstId), Skipped> {
    let primary = legality
        .inductions
        .iter()
        .find(|(_, descriptor)| {
            descriptor.kind == InductionKind::Int && const_int_step(se, descriptor).is_some_and(|step| step.is_one())
        })
        .map(|(phi, _)| *phi)
        .ok_or(Skipped("No integer induction that steps by one"))?;
    let step = legality
        .inductions
        .iter()
        .find(|(phi, _)| *phi == primary)
        .and_then(|(_, descriptor)| descriptor.induction_bin_op)
        .ok_or(Skipped("The induction has no step instruction"))?;
    Ok((primary, step))
}

/// The largest step of a primary induction the widening takes besides one and
/// minus one (`for (o = 0; o < n; o += 2)`).
const MAX_SCALE: i128 = 64;

/// [`primary_and_step`], for a loop the widening takes: the integer induction
/// steps by one, by minus one or, counting up, by a small constant (its
/// scale). One that steps by one is the first choice. Whether it counts down
/// is the third value, the scale the fourth (1 unless the step is another).
///
/// The pin's VPlan makes its own canonical IV and derives the original one
/// from it (`VPDerivedIVRecipe`: `start + index * step`); here the original
/// induction is the counter and steps by `scale * VF * IC` per vector trip.
fn primary_step_and_direction(
    se: &mut ScalarEvolution,
    legality: &Legality,
) -> Result<(InstId, InstId, bool, u128), Skipped> {
    let inductions = || legality.inductions.iter().filter(|(_, descriptor)| descriptor.kind == InductionKind::Int);
    let unit = inductions().find_map(|(phi, descriptor)| {
        let step = const_int_step(se, descriptor)?;
        if step.is_one() {
            Some((*phi, false, 1))
        } else if step.is_all_ones() {
            Some((*phi, true, 1))
        } else {
            None
        }
    });
    let (primary, reverse, scale) = unit
        .or_else(|| {
            inductions().find_map(|(phi, descriptor)| {
                let step = const_int_step(se, descriptor)?.sext_value();
                (2..=MAX_SCALE).contains(&step).then_some((*phi, false, step as u128))
            })
        })
        .ok_or(Skipped("No integer induction that steps by a small constant"))?;
    let step = legality
        .inductions
        .iter()
        .find(|(phi, _)| *phi == primary)
        .and_then(|(_, descriptor)| descriptor.induction_bin_op)
        .ok_or(Skipped("The induction has no step instruction"))?;
    Ok((primary, step, reverse, scale))
}

/// The recipes of `header`'s loop, and what the transform rewrites (LVP3), or
/// why not.
fn extract(
    cx: &Cx,
    se: &mut ScalarEvolution,
    the_loop: Loop,
    legality: &Legality,
    widen_compares: bool,
    groups: Option<&InterleavedAccessInfo>,
) -> Result<(Vec<Recipe>, Widening), Skipped> {
    let function = cx.function;
    let header = the_loop.get_header();
    // The pin's VPlan makes its own canonical IV, so the original induction may
    // start anywhere: an integer one stepping by one is all the widening needs.
    let (primary, step, reverse, scale) = primary_step_and_direction(se, legality)?;
    let primary_phi = Operand::Value(function.instruction(primary).result.expect("a phi"));
    let index_ty = function.instruction(primary).ty;
    let primary_start = legality
        .inductions
        .iter()
        .find(|(phi, _)| *phi == primary)
        .map(|(_, descriptor)| descriptor.start_value)
        .expect("the primary induction has a descriptor");
    // DEVIATE LV-SYMSTRIDE x86-m64 2027-03-10: the pin versions a loop on its
    // symbolic strides (`collectStridedAccess`: `stride == 1` speculated, a
    // runtime check), so `tw[j * stride]` is one consecutive load on the
    // checked path and the loop runs scalar otherwise. The map is empty here:
    // the access stays strided and is scalarized (stft_single -O2: ours
    // vectorizes the m >= 8 stages, the pin only m == 256; 15.5M against
    // 21.5M instructions). Implement the speculation to match the pin.
    let strides = SymbolicStrideMap::default();
    let preheader = the_loop.get_loop_preheader(function).ok_or(Skipped("The loop has no preheader"))?;
    let exit = the_loop.get_unique_exit_block(function).ok_or(Skipped("The loop has no unique exit block"))?;

    let used_outside = |inst: InstId| -> bool {
        function
            .instruction(inst)
            .result
            .is_some_and(|value| function.users(value).iter().any(|one| function.parent(one.user) != Some(header)))
    };

    let used_after_the_loop =
        |value: ValueId| function.users(value).iter().any(|one| function.parent(one.user) != Some(header));
    // Defined before the loop (a constant, an argument, an outer value).
    let invariant = |operand: Operand| match operand {
        Operand::Value(value) => match function.value(value).def {
            llrm_mir::module::ValueDef::Instruction(def) => function.parent(def) != Some(header),
            _ => true,
        },
        _ => true,
    };
    // An operand that is a `sext` or `zext` (wherever it is computed): what
    // the pin's widening costs read of `Args`.
    let ext_of = |operand: Operand, other: Operand| -> Option<ExtOperand> {
        let Operand::Value(value) = operand else { return None };
        let llrm_mir::module::ValueDef::Instruction(def) = function.value(value).def else { return None };
        let extension = function.instruction(def);
        let Opcode::Cast(op @ (CastOp::SExt | CastOp::ZExt)) = extension.opcode else { return None };
        let src = function.operand_type(cx.context, extension.operands[0])?;
        // The `umull` form reads what the other operand's known bits leave.
        let other_zero_bits = if op == CastOp::ZExt {
            let q = llrm_mir::valuetracking::Query::bare(cx.context, function, cx.layout);
            llrm_mir::valuetracking::known::compute_known_bits(&q, other, 0).count_min_leading_zeros()
        } else {
            0
        };
        Some(ExtOperand { kind: interleave::cast_kind(op)?, src: element_ty(cx, src)?, other_zero_bits })
    };
    // Every use is a store's value or an operation of this loop: a binary
    // one, a cast, a compare or a select (the instruction itself is judged
    // where it comes).
    let widened_users = |value: ValueId| {
        function
            .users(value)
            .iter()
            .all(
                |one| function.parent(one.user) == Some(header)
                    && match function.instruction(one.user).opcode {
                        Opcode::Store { .. } => one.index == 0,
                        Opcode::Binary(_) | Opcode::FNeg => true,
                        Opcode::Call(_) => widened_intrinsic(cx, one.user).is_some(),
                        Opcode::Cast(_) | Opcode::ICmp(_) | Opcode::FCmp(_) | Opcode::Select => true,
                        _ => false,
                    },
            )
    };
    // The loop's exit test: the condition of its branch.
    let exit_condition =
        function.terminator(header).and_then(|branch| match function.instruction(branch).operands[..] {
            [Operand::Value(condition), ..] => Some(condition),
            _ => None,
        });
    // Whether `one` reads the number itself, not an address built on it or the
    // exit test of it against a bound (that arm judges it).
    let reads_a_number = |user: InstId, index: u32| match function.instruction(user).opcode {
        Opcode::GetElementPtr { .. } => false,
        Opcode::ICmp(IntPredicate::Eq | IntPredicate::Ne) if function.instruction(user).result == exit_condition => {
            !invariant(function.instruction(user).operands[1 - index as usize])
        }
        _ => !function.instruction(user).result.is_some_and(|result| address_arithmetic(function, header, result)),
    };
    // The induction's update read as a number (`a[i] = i + 1`): a widened add
    // of its own, beside the scalar step the loop counts by.
    let step_is_a_number = function
        .instruction(step)
        .result
        .is_some_and(
            |value| function.users(value).iter().any(|one| one.user != primary && reads_a_number(one.user, one.index)),
        );
    // What an operand is: a value the loop widened, or a loop-invariant one.
    let source_of = |operand: Operand, widened: &[InstId]| -> Result<Source, Skipped> {
        if let Operand::Value(value) = operand
            && let llrm_mir::module::ValueDef::Instruction(def) = function.value(value).def
            && function.parent(def) == Some(header)
        {
            return if widened.contains(&def) {
                Ok(Source::Wide(def))
            } else {
                Err(Skipped("A value the loop computes that is not widened"))
            };
        }
        if let Operand::Constant(c) = operand
            && !matches!(
                cx.context.get(c).kind,
                ConstantKind::Int(_) | ConstantKind::Float(_) | ConstantKind::Zero
            )
        {
            return Err(Skipped("An operand constant that is not an integer or a float"));
        }
        Ok(Source::Splat(operand))
    };
    let mut recipes = Vec::new();
    let mut steps: Vec<Step> = Vec::new();
    let mut widened: Vec<InstId> = Vec::new();
    let mut step_operand = None;
    let mut exit_compare = None;
    let mut tests_phi = false;
    let mut below = false;
    let mut reductions: Vec<interleave::Reduction> = Vec::new();
    // The value each member of a store group stores, until its last member.
    let mut group_stores: Vec<(InstId, Source)> = Vec::new();
    for inst in function.iter_block(header).collect::<Vec<_>>() {
        let data = function.instruction(inst);
        match data.opcode {
            Opcode::Phi => {
                if inst != primary {
                    // `VPReductionPHIRecipe`: one vector phi per part.
                    let reduction =
                        interleave::reduction_of(function, legality, header, inst, |value| used_after_the_loop(value))?;
                    element_ty(cx, reduction.ty).ok_or(Skipped("An element type the target has no vector of"))?;
                    widened.push(inst);
                    reductions.push(reduction);
                    steps.push(Step::Reduction(reduction));
                    continue;
                }
                // The widened loop leaves the last vector iteration's value:
                // the pin's middle block fixes it (LVP5: not translated).
                if used_outside(inst) {
                    return Err(Skipped("The induction variable is used after the loop"));
                }
                // `VPWidenIntOrFpInductionRecipe`: the induction read as a
                // value (not as an address, its step or a
                // `trunc` of its own recipe) is a vector of
                // consecutive numbers.
                let Operand::Value(value) = primary_phi else { unreachable!("a phi's result") };
                let read_as_value = function
                    .users(value)
                    .iter()
                    .any(
                        |one| {
                            if one.user == step {
                                return step_is_a_number;
                            }
                            !matches!(
                                function.instruction(one.user).opcode,
                                Opcode::Cast(CastOp::Trunc)
                            )
                                && reads_a_number(one.user, one.index)
                        },
                    );
                if read_as_value {
                    let lane =
                        element_ty(cx, index_ty).ok_or(Skipped("An element type the target has no vector of"))?;
                    recipes.push(Recipe::Induction { lane, truncated_from: None });
                    widened.push(inst);
                    steps.push(Step::Induction(Induction {
                        inst,
                        element: index_ty,
                        start: primary_start,
                        truncated_from: None,
                    }));
                }
            }
            Opcode::GetElementPtr { .. } => {
                // An address: every use is the pointer of a load or store of
                // this loop, or the base of another address.
                let value = data.result.expect("a gep");
                let only_addresses = function
                    .users(value)
                    .iter()
                    .all(
                        |one| {
                            let user = function.instruction(one.user);
                            function.parent(one.user) == Some(header)
                                && match user.opcode {
                                    Opcode::Load { .. } => one.index == 0,
                                    Opcode::Store { .. } => one.index == 1,
                                    // An address built on this one (the base
                                    // operand).
                                    Opcode::GetElementPtr { .. } => one.index == 0,
                                    _ => false,
                                }
                        },
                    );
                if !only_addresses {
                    return Err(Skipped("An address used other than by a load or store"));
                }
            }
            Opcode::Load { align, volatile } | Opcode::Store { align, volatile } => {
                let is_load = matches!(data.opcode, Opcode::Load { .. });
                if volatile {
                    return Err(Skipped("A volatile access"));
                }
                let (value_ty, ptr) = if is_load {
                    (data.ty, data.operands[0])
                } else {
                    let value = data.operands[0];
                    (function.operand_type(cx.context, value).ok_or(Skipped("An untyped store"))?, data.operands[1])
                };
                let lane = element_ty(cx, value_ty).ok_or(Skipped("An element type the target has no vector of"))?;
                // `CM_Interleave`: a member of a full group of two, three or
                // four is widened with the group, at its insert position; the
                // other members have no recipe of their own.
                if !reverse
                    && let Some(group) = groups
                        .and_then(|info| info.interleave_group(inst))
                        .filter(|group| !group.is_reverse() && group.is_full() && matches!(group.factor(), 2..=4))
                {
                    let members: Vec<InstId> = group.members().collect();
                    if is_load {
                        let value = data.result.expect("a load");
                        if !widened_users(value) {
                            return Err(Skipped("A loaded value used other than by a store or a binary operation"));
                        }
                        if inst != group.insert_pos() {
                            widened.push(inst);
                            continue;
                        }
                    } else {
                        group_stores.push((inst, source_of(data.operands[0], &widened)?));
                        if inst != group.insert_pos() {
                            continue;
                        }
                    }
                    let stored = if is_load {
                        Vec::new()
                    } else {
                        members
                            .iter()
                            .map(|member| group_stores.iter().find(|(one, _)| one == member).expect("stored first").1)
                            .collect()
                    };
                    if is_load {
                        widened.push(inst);
                    }
                    let op = if is_load { MemoryOp::Load } else { MemoryOp::Store };
                    recipes.push(Recipe::Interleave { op, lane, factor: group.factor(), align: group.align() });
                    steps.push(Step::Interleave(Interleaved {
                        members,
                        insert: inst,
                        is_load,
                        element: value_ty,
                        align: group.align(),
                        stored,
                    }));
                    continue;
                }
                // `getWideningDecision`: consecutive addresses widen; a stride
                // of up to 4 is an interleave group and a reversal, a uniform
                // address another decision, none translated here (the planner
                // leaves them `Unpriced`); any other stride is scalarized.
                // A loop that counts down: an access that moves down with it
                // is a reverse access (`CM_Widen_Reverse`), widened on the
                // lowest address of its lanes. The pin's reverses cancel
                // (`simplifyReverses`) when every access of the loop is one,
                // and then no lane is permuted. DEVIATE LV-R1 arm64 2027-01-14
                // (closes when class row VEC lands; re-measure by 2027-01-07,
                // owner arm64): any other access of such a loop
                // would keep a reverse `shufflevector`, which
                // the arm64 selector declines
                // (VEC1). `CM_Scalarize` of an access whose stride is no
                // constant: the address is replicated per lane,
                // so it must be arithmetic of the induction and of
                // loop-invariant values only.
                let mut replicate = false;
                // The address a lane of a scalarized access (a stride past 4)
                // reads: the pin replicates the address arithmetic per lane
                // (`VPReplicateRecipe`) rather than stepping the first lane's
                // pointer, so each lane keeps its own indexed `gep`. The stride
                // still prices it.
                let mut replicate_address = false;
                let stride = match get_ptr_stride(se, cx, value_ty, ptr, header, &strides, true) {
                    Some(1) if !reverse => 1,
                    Some(-1) if reverse => 1,
                    Some(stride) if !reverse && !(-4..=4).contains(&stride) => {
                        replicate_address = address_slice(function, header, primary_phi, ptr).is_some();
                        stride
                    }
                    _ if reverse => return Err(Skipped("An access of a loop that counts down is not a reverse one")),
                    None if address_slice(function, header, primary_phi, ptr).is_some() => {
                        replicate = true;
                        0
                    }
                    _ => return Err(Skipped("An access that is not consecutive")),
                };
                let size = cx.layout.size_bits(&cx.context.types, value_ty) / 8;
                let align = align.unwrap_or(size);
                let mut stored = None;
                if is_load {
                    // Every use of the loaded value is a store of this loop or
                    // an operation the loop widens (LVP3).
                    let value = data.result.expect("a load");
                    if !widened_users(value) {
                        return Err(Skipped("A loaded value used other than by a store or a binary operation"));
                    }
                    recipes.push(if stride == 1 {
                        Recipe::Load { lane, align }
                    } else {
                        let stride_bytes = (!replicate).then_some(stride * size as i64);
                        Recipe::Scalarized { op: MemoryOp::Load, lane, stride_bytes }
                    });
                } else {
                    stored = Some(source_of(data.operands[0], &widened)?);
                    recipes.push(if stride == 1 {
                        Recipe::Store { lane, align }
                    } else {
                        let stride_bytes = (!replicate).then_some(stride * size as i64);
                        Recipe::Scalarized { op: MemoryOp::Store, lane, stride_bytes }
                    });
                }
                if is_load {
                    widened.push(inst);
                }
                steps.push(Step::Access(Access {
                    inst,
                    is_load,
                    element: value_ty,
                    align,
                    stride,
                    stored,
                    reverse,
                    replicate: replicate || replicate_address,
                }));
            }
            Opcode::Binary(op) if inst != step => {
                let value = data.result.expect("a binary operation");
                // An index offset: only addresses use it (the accesses use the
                // gep, not the sum).
                let offsets_address = address_arithmetic(function, header, value);
                if offsets_address {
                    continue;
                }
                // `VPWidenRecipe`: an integer operation on widened values and
                // loop-invariant ones (LVP3). Integer division traps and has no
                // NEON lane form; `frem` is a libcall.
                let arith = match op {
                    BinaryOp::Add => ArithOp::Add,
                    BinaryOp::Sub => ArithOp::Sub,
                    BinaryOp::Mul => ArithOp::Mul,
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
                    // `VPWidenRecipe` of a divide: the pin widens it where the
                    // divisor is safe to speculate; a non-zero constant is.
                    BinaryOp::UDiv => ArithOp::UDiv,
                    BinaryOp::URem => ArithOp::URem,
                    BinaryOp::SDiv => ArithOp::SDiv,
                    BinaryOp::SRem => ArithOp::SRem,
                    _ => return Err(Skipped("A binary operation the vectorizer does not widen yet")),
                };
                let lane = element_ty(cx, data.ty).ok_or(Skipped("An element type the target has no vector of"))?;
                // A reduction's update is read by its phi and after the loop,
                // where the middle block's total replaces it.
                let update_of = reductions.iter().find(|one| one.latch == inst).copied();
                if let Some(reduction) = update_of {
                    if interleave::reduction_op(reduction.kind).map(|(fold, _)| fold) != Some(op) {
                        return Err(Skipped("A reduction whose update is not its kind's operation"));
                    }
                    let phi = function.instruction(reduction.phi).result.expect("a phi");
                    let only_phi_and_exit = function.users(value).iter().all(|one| {
                        function.parent(one.user) != Some(header) || function.instruction(one.user).result == Some(phi)
                    });
                    if !only_phi_and_exit {
                        return Err(Skipped("A reduction's update used other than by its phi and after the loop"));
                    }
                } else {
                    if used_outside(inst) {
                        return Err(Skipped("A binary operation used after the loop"));
                    }
                    if !widened_users(value) {
                        return Err(Skipped("A binary result used other than by a store or a binary operation"));
                    }
                }
                let operands = [source_of(data.operands[0], &widened)?, source_of(data.operands[1], &widened)?];
                // DEVIATE LVP6: a shift is widened only by a constant (a
                // `shl`/`ushr`/`sshr` of an immediate on arm64); the pin also
                // shifts by a vector or a loop-invariant amount (`ushl`).
                if matches!(op, BinaryOp::Shl | BinaryOp::LShr | BinaryOp::AShr)
                    && !matches!(operands[1], Source::Splat(Operand::Constant(_)))
                {
                    return Err(Skipped("A shift by an amount that is not a constant"));
                }
                if operands.iter().all(|one| matches!(one, Source::Splat(_))) {
                    return Err(Skipped("A binary operation of loop-invariant values"));
                }
                let second = interleave::divisor_info(cx.context, op, data.operands[1], lane);
                // `isSafeToSpeculativelyExecute`: a signed divide must not be
                // by -1 either (the minimum overflows).
                let divides = matches!(
                    op,
                    BinaryOp::UDiv | BinaryOp::URem | BinaryOp::SDiv | BinaryOp::SRem
                );
                let by_minus_one = matches!(op, BinaryOp::SDiv | BinaryOp::SRem) && second.value == Some(-1);
                if divides
                    && !(second.constant
                        && second.value != Some(0)
                        && !by_minus_one
                        && matches!(operands[1], Source::Splat(_)))
                {
                    return Err(Skipped("A division by a value that is not a safe non-zero constant"));
                }
                let ext = [ext_of(data.operands[0], data.operands[1]), ext_of(data.operands[1], data.operands[0])];
                recipes.push(Recipe::Binary { op: arith, lane, ext, second });
                widened.push(inst);
                steps.push(Step::Operation(Operation {
                    inst,
                    op: WideOp::Binary(op),
                    flags: data.flags,
                    element: data.ty,
                    operand_element: data.ty,
                    operands: [operands[0], operands[1], operands[1]],
                }));
            }
            // `VPWidenRecipe` of `fneg`: one widened or loop-invariant operand.
            Opcode::FNeg => {
                let value = data.result.expect("an fneg");
                let lane = element_ty(cx, data.ty).ok_or(Skipped("An element type the target has no vector of"))?;
                if used_outside(inst) {
                    return Err(Skipped("A binary operation used after the loop"));
                }
                if !widened_users(value) {
                    return Err(Skipped("A binary result used other than by a store or a binary operation"));
                }
                let operand = source_of(data.operands[0], &widened)?;
                if matches!(operand, Source::Splat(_)) {
                    return Err(Skipped("A binary operation of loop-invariant values"));
                }
                recipes.push(Recipe::Binary { op: ArithOp::FNeg, lane, ext: [None, None], second: Default::default() });
                widened.push(inst);
                steps.push(Step::Operation(Operation {
                    inst,
                    op: WideOp::FNeg,
                    flags: data.flags,
                    element: data.ty,
                    operand_element: data.ty,
                    operands: [operand; 3],
                }));
            }
            Opcode::Cast(CastOp::Trunc)
                if data.operands[0] == primary_phi
                    && !data.result.is_some_and(|result| address_arithmetic(function, header, result)) =>
            {
                let value = data.result.expect("a cast");
                let lane = element_ty(cx, data.ty).ok_or(Skipped("An element type the target has no vector of"))?;
                let src = element_ty(cx, index_ty).ok_or(Skipped("An element type the target has no vector of"))?;
                if used_outside(inst) {
                    return Err(Skipped("A cast used after the loop"));
                }
                if !widened_users(value) {
                    return Err(Skipped("A cast result used other than by a store or an operation"));
                }
                recipes.push(Recipe::Induction { lane, truncated_from: Some(src) });
                widened.push(inst);
                steps.push(Step::Induction(Induction {
                    inst,
                    element: data.ty,
                    start: primary_start,
                    truncated_from: Some(index_ty),
                }));
            }
            // `VPWidenCastRecipe`: an integer extension or truncation, and a
            // conversion between integer and float lanes, and a `bitcast` of a
            // lane to a number of its own width. DEVIATE LV-X4 (owner arm64,
            // exit LV-W3b): `fpext`, `fptrunc` and the pointer casts are not
            // widened.
            Opcode::Cast(op) => {
                // A cast of an address's index (`zext` of `x >> s`) is
                // replicated with the address, as the binary operations are.
                if data.result.is_some_and(|result| address_arithmetic(function, header, result)) {
                    continue;
                }
                let kind = interleave::cast_kind(op).ok_or(Skipped("A cast the cost model does not know"))?;
                let integer_cast = matches!(op, CastOp::SExt | CastOp::ZExt | CastOp::Trunc);
                if !integer_cast
                    && !matches!(
                        op,
                        CastOp::SIToFP | CastOp::UIToFP | CastOp::FPToSI | CastOp::FPToUI | CastOp::BitCast
                    )
                {
                    return Err(Skipped("A cast the target has no vector instruction for yet"));
                }
                let value = data.result.expect("a cast");
                let dst = element_ty(cx, data.ty).ok_or(Skipped("An element type the target has no vector of"))?;
                let source = function.operand_type(cx.context, data.operands[0]).ok_or(Skipped("An untyped cast"))?;
                // The mask of a compare the loop widened is a vector of `i1`.
                let mask_source = matches!(cx.context.types.get(source), Type::Int(1))
                    && matches!(op, CastOp::ZExt | CastOp::SExt)
                    && matches!(source_of(data.operands[0], &widened), Ok(Source::Wide(_)));
                let src = if mask_source {
                    Ty::Int(1)
                } else {
                    element_ty(cx, source).ok_or(Skipped("An element type the target has no vector of"))?
                };
                // `sitofp`/`uitofp` of another width: narrowing is unrolled and
                // widening is extended first by the backend
                // (`LowerVectorINT_TO_FP`); the conversions to
                // an integer take one width only (DEVIATE LV-X5,
                // exit LV-W4: `LowerVectorFP_TO_INT`).
                let changes_width =
                    cx.layout.size_bits(&cx.context.types, source) != cx.layout.size_bits(&cx.context.types, data.ty);
                if changes_width && !integer_cast && !matches!(op, CastOp::SIToFP | CastOp::UIToFP) {
                    return Err(Skipped("A conversion to an integer that changes the lane width"));
                }
                if used_outside(inst) {
                    return Err(Skipped("A cast used after the loop"));
                }
                if !widened_users(value) {
                    return Err(Skipped("A cast result used other than by a store or an operation"));
                }
                let operand = source_of(data.operands[0], &widened)?;
                if matches!(operand, Source::Splat(_)) {
                    return Err(Skipped("A cast of a loop-invariant value"));
                }
                // The scalar extension of a load is part of it (LVI1).
                let of_load = matches!(
                    data.operands[0],
                    Operand::Value(loaded) if matches!(
                        function.value(loaded).def,
                        llrm_mir::module::ValueDef::Instruction(def)
                            if matches!(function.instruction(def).opcode, Opcode::Load { .. })
                    )
                );
                let folded = of_load && matches!(op, CastOp::SExt | CastOp::ZExt);
                // What reads an extension may absorb it
                // (`GetUserAbsorbedCastCost`).
                let users = if matches!(op, CastOp::SExt | CastOp::ZExt) {
                    function
                        .users(value)
                        .iter()
                        .map(|one| {
                            let user = function.instruction(one.user);
                            let arith = match user.opcode {
                                Opcode::Binary(BinaryOp::Add) => Some(ArithOp::Add),
                                Opcode::Binary(BinaryOp::Sub) => Some(ArithOp::Sub),
                                Opcode::Binary(BinaryOp::Mul) => Some(ArithOp::Mul),
                                _ => None,
                            };
                            ExtUser {
                                op: arith,
                                operands: if arith.is_some() {
                                    [
                                        ext_of(user.operands[0], user.operands[1]),
                                        ext_of(user.operands[1], user.operands[0]),
                                    ]
                                } else {
                                    [None, None]
                                },
                                index: one.index as usize,
                            }
                        })
                        .collect()
                } else {
                    Vec::new()
                };
                recipes.push(Recipe::Cast { kind, dst, src, folded, users });
                widened.push(inst);
                steps.push(Step::Operation(Operation {
                    inst,
                    op: WideOp::Cast(op),
                    flags: data.flags,
                    element: data.ty,
                    operand_element: source,
                    operands: [operand; 3],
                }));
            }
            // `VPWidenIntrinsicRecipe` of `llvm.{s,u}{max,min}`: both arguments
            // (the callee is the last operand), widened or loop-invariant.
            Opcode::Call(_) if matches!(widened_intrinsic(cx, inst), Some(Intrinsic::MinMax { .. })) => {
                let Some(Intrinsic::MinMax { signed, max }) = widened_intrinsic(cx, inst) else { unreachable!() };
                let value = data.result.expect("a min or max");
                let lane = element_ty(cx, data.ty).ok_or(Skipped("An element type the target has no vector of"))?;
                if used_outside(inst) {
                    return Err(Skipped("A call used after the loop"));
                }
                if !widened_users(value) {
                    return Err(Skipped("A call result used other than by a store or a binary operation"));
                }
                let operands = [source_of(data.operands[0], &widened)?, source_of(data.operands[1], &widened)?];
                if operands.iter().all(|one| matches!(one, Source::Splat(_))) {
                    return Err(Skipped("A call of loop-invariant values"));
                }
                recipes.push(Recipe::IntMinMax { lane, signed, max });
                widened.push(inst);
                steps.push(Step::Operation(Operation {
                    inst,
                    op: WideOp::IntMinMax { signed, max },
                    flags: data.flags,
                    element: data.ty,
                    operand_element: data.ty,
                    operands: [operands[0], operands[1], operands[1]],
                }));
            }
            // `VPWidenIntrinsicRecipe` of `llvm.fmuladd`: the call's arguments
            // (the callee is the last operand), widened or loop-invariant.
            Opcode::Call(_) if widened_intrinsic(cx, inst) == Some(Intrinsic::FMulAdd) => {
                let value = data.result.expect("an fmuladd");
                let lane = element_ty(cx, data.ty).ok_or(Skipped("An element type the target has no vector of"))?;
                if used_outside(inst) {
                    return Err(Skipped("A call used after the loop"));
                }
                if !widened_users(value) {
                    return Err(Skipped("A call result used other than by a store or a binary operation"));
                }
                let operands = [
                    source_of(data.operands[0], &widened)?,
                    source_of(data.operands[1], &widened)?,
                    source_of(data.operands[2], &widened)?,
                ];
                if operands.iter().all(|one| matches!(one, Source::Splat(_))) {
                    return Err(Skipped("A call of loop-invariant values"));
                }
                recipes.push(Recipe::FMulAdd { lane });
                widened.push(inst);
                steps.push(Step::Operation(Operation {
                    inst,
                    op: WideOp::FMulAdd,
                    flags: data.flags,
                    element: data.ty,
                    operand_element: data.ty,
                    operands,
                }));
            }
            Opcode::Binary(BinaryOp::Add) if inst == step => {
                if used_outside(inst) {
                    return Err(Skipped("The induction is used after the loop"));
                }
                // `%i + 1`: the phi and the constant step, in either order.
                let (a, b) = (data.operands[0], data.operands[1]);
                step_operand = if a == primary_phi && matches!(b, Operand::Constant(_)) {
                    Some(1)
                } else if b == primary_phi && matches!(a, Operand::Constant(_)) {
                    Some(0)
                } else {
                    None
                };
                if step_operand.is_none() {
                    return Err(Skipped("The induction step is not a constant"));
                }
                if step_is_a_number {
                    let lane = element_ty(cx, data.ty).ok_or(Skipped("An element type the target has no vector of"))?;
                    let operands = [source_of(a, &widened)?, source_of(b, &widened)?];
                    recipes.push(Recipe::StepRead { lane });
                    widened.push(inst);
                    steps.push(Step::Operation(Operation {
                        inst,
                        op: WideOp::Binary(BinaryOp::Add),
                        flags: data.flags,
                        element: data.ty,
                        operand_element: data.ty,
                        operands: [operands[0], operands[1], operands[1]],
                    }));
                }
            }
            Opcode::ICmp(predicate) if data.result == exit_condition => {
                // The exit test: the stepped induction against a loop-invariant
                // bound (LVP2). The constant trip count (VP3) fixes where the
                // widened induction meets it.
                let stepped = function.instruction(step).result.map(Operand::Value);
                let (a, b) = (data.operands[0], data.operands[1]);
                // Or the induction before its step (`i == 0` of a loop that
                // counts down): the skeleton moves the test onto the step.
                let tested = |one: Operand| Some(one) == stepped || one == primary_phi;
                let bound_operand = if tested(a) && invariant(b) {
                    Some(1)
                } else if tested(b) && invariant(a) {
                    Some(0)
                } else {
                    None
                };
                tests_phi = bound_operand.is_some_and(|at| data.operands[1 - at] == primary_phi);
                // `ult`/`slt` of the stepped value, the loop continuing while
                // it holds, counting up: the pin's exit count
                // (SCEV, no wrap proved) is the trip count
                // (LVP2).
                let continues_on_true =
                    function.instruction(function.terminator(header).expect("a terminated loop")).operands.get(1)
                        == Some(&Operand::Block(header));
                below = matches!(predicate, IntPredicate::Ult | IntPredicate::Slt)
                    && bound_operand == Some(1)
                    && !tests_phi
                    && continues_on_true
                    && !reverse
                    && scale.is_power_of_two();
                let Some(bound_operand) =
                    bound_operand.filter(|_| matches!(predicate, IntPredicate::Eq | IntPredicate::Ne) || below)
                else {
                    return Err(Skipped("The exit test is not the stepped induction against a loop-invariant bound"));
                };
                exit_compare = Some((inst, bound_operand));
            }
            // `VPWidenRecipe` of a compare: a vector of `i1`, read by the
            // selects the loop makes of it.
            Opcode::ICmp(_) | Opcode::FCmp(_) | Opcode::Select if !widen_compares => {
                return Err(Skipped("A comparison or select the backend does not select as a vector yet"));
            }
            Opcode::ICmp(_) | Opcode::FCmp(_) => {
                let value = data.result.expect("a compare");
                let source =
                    function.operand_type(cx.context, data.operands[0]).ok_or(Skipped("An untyped comparison"))?;
                let lane = element_ty(cx, source).ok_or(Skipped("An element type the target has no vector of"))?;
                // Read by selects (as their condition) and extensions of the
                // mask (`zext i1` counts, `sext i1` masks): `VPWidenCastRecipe`
                // of a vector of `i1`.
                let only_conditions = function
                    .users(value)
                    .iter()
                    .all(
                        |one| function.parent(one.user) == Some(header)
                            && one.index == 0
                            && matches!(
                                function.instruction(one.user).opcode,
                                Opcode::Select | Opcode::Cast(CastOp::ZExt | CastOp::SExt)
                            ),
                    );
                if !only_conditions {
                    return Err(Skipped("A comparison used other than by a select or an extension"));
                }
                let operands = [source_of(data.operands[0], &widened)?, source_of(data.operands[1], &widened)?];
                if operands.iter().all(|one| matches!(one, Source::Splat(_))) {
                    return Err(Skipped("A comparison of loop-invariant values"));
                }
                let (op, predicate, wide) = match data.opcode {
                    Opcode::ICmp(p) => (CmpSel::ICmp, Predicate::Int(p), WideOp::ICmp(p)),
                    Opcode::FCmp(p) => (CmpSel::FCmp, Predicate::Float(p), WideOp::FCmp(p)),
                    _ => unreachable!("a compare"),
                };
                let second_constant = matches!(operands[1], Source::Splat(Operand::Constant(_)));
                recipes.push(Recipe::Compare { op, lane, predicate, second_constant });
                widened.push(inst);
                steps.push(Step::Operation(Operation {
                    inst,
                    op: wide,
                    flags: data.flags,
                    element: data.ty,
                    operand_element: source,
                    operands: [operands[0], operands[1], operands[1]],
                }));
            }
            // `VPWidenSelectRecipe`: the condition is a compare the loop
            // widened. DEVIATE LV-S1 (owner llrm-arm64-vec, exit LV-W4): a
            // loop-invariant condition (the pin keeps it a scalar `i1`) is
            // not widened.
            Opcode::Select => {
                let value = data.result.expect("a select");
                let lane = element_ty(cx, data.ty).ok_or(Skipped("An element type the target has no vector of"))?;
                if used_outside(inst) {
                    return Err(Skipped("A select used after the loop"));
                }
                if !widened_users(value) {
                    return Err(Skipped("A select result used other than by a store or an operation"));
                }
                let Source::Wide(condition) = source_of(data.operands[0], &widened)? else {
                    return Err(Skipped("A select by a condition the loop does not make"));
                };
                let predicate = match function.instruction(condition).opcode {
                    Opcode::ICmp(p) => Predicate::Int(p),
                    Opcode::FCmp(p) => Predicate::Float(p),
                    _ => return Err(Skipped("A select by a condition the loop does not make")),
                };
                let operands = [
                    Source::Wide(condition),
                    source_of(data.operands[1], &widened)?,
                    source_of(data.operands[2], &widened)?,
                ];
                recipes.push(Recipe::Select { lane, predicate: Some(predicate) });
                widened.push(inst);
                steps.push(Step::Operation(Operation {
                    inst,
                    op: WideOp::Select,
                    flags: data.flags,
                    element: data.ty,
                    operand_element: data.ty,
                    operands,
                }));
            }
            Opcode::Br => {}
            _ => return Err(Skipped("An instruction the vectorizer does not widen yet")),
        }
    }
    let step_operand = step_operand.ok_or(Skipped("The induction step was not found"))?;
    let (compare, bound_operand) = exit_compare.ok_or(Skipped("No exit compare"))?;
    if !steps.iter().any(|one| matches!(
        one,
        Step::Access(_) | Step::Interleave(_) | Step::Reduction(_)
    )) {
        return Err(Skipped("No memory access or reduction to widen"));
    }
    // The lanes of an induction count down in iteration order, those of a
    // reverse access in memory order: the pin reverses one of them.
    // DEVIATE LV-R1 arm64 2027-01-14 (closes when class row VEC lands;
    // re-measure by 2027-01-07, owner arm64): left scalar.
    if reverse
        && steps.iter().any(|one| matches!(one, Step::Induction(_)))
        && steps.iter().any(|one| matches!(one, Step::Access(_)))
    {
        return Err(Skipped("An induction read as a value beside the accesses of a loop that counts down"));
    }
    let shape = Shape {
        header,
        preheader,
        exit,
        primary,
        compare,
        bound_operand,
        index_ty,
        reverse,
        scale,
        tests_phi,
        below,
        trip: None,
    };
    // `VPDerivedIVRecipe`: the induction of the addresses is the canonical one
    // (from zero, by one) or `start + index * step`, an `add` of the scalar
    // type that is priced (`computeCost`).
    let starts_at_zero = matches!(
        primary_start,
        Operand::Constant(c) if matches!(cx.context.get(c).kind, ConstantKind::Int(0) | ConstantKind::Zero)
    );
    if reverse || scale != 1 || !starts_at_zero {
        let lane = element_ty(cx, index_ty).ok_or(Skipped("An element type the target has no vector of"))?;
        recipes.push(Recipe::DerivedIv { lane });
    }
    Ok((recipes, Widening { steps, step, step_operand, index_ty, primary_phi, shape, reverse, reductions }))
}

/// Whether every use of `value` is the index of an address (a `gep`) of the
/// loop, or an integer operation that is itself one: the scalar `shl`, `or`
/// and `add` that make `&a[i * 8 + 3]` are not widened; each lane of a
/// scalarized access has its own.
/// The in-loop instructions `ptr` is computed by, operands first, when they
/// are address arithmetic (`gep`, integer
/// `add`/`sub`/`mul`/`shl`/`lshr`/`ashr`/`or`, `sext`/`zext`/`trunc`) of
/// loop-invariant values and the primary induction `primary_phi` alone: what a
/// replicated address is made of.
fn address_slice(
    function: &Function,
    header: BlockId,
    primary_phi: Operand,
    ptr: Operand,
) -> Option<Vec<InstId>> {
    fn walk(
        function: &Function,
        header: BlockId,
        primary_phi: Operand,
        operand: Operand,
        seen: &mut Vec<InstId>,
        depth: u32,
    ) -> bool {
        let Operand::Value(value) = operand else { return true };
        let llrm_mir::module::ValueDef::Instruction(def) = function.value(value).def else { return true };
        if function.parent(def) != Some(header) {
            return true;
        }
        if operand == primary_phi || seen.contains(&def) {
            return true;
        }
        let inst = function.instruction(def);
        let arithmetic = matches!(
            inst.opcode,
            Opcode::GetElementPtr { .. }
                | Opcode::Binary(
                    BinaryOp::Add
                        | BinaryOp::Sub
                        | BinaryOp::Mul
                        | BinaryOp::Shl
                        | BinaryOp::LShr
                        | BinaryOp::AShr
                        | BinaryOp::Or,
                )
                | Opcode::Cast(CastOp::SExt | CastOp::ZExt | CastOp::Trunc)
        );
        if !arithmetic || depth > 8 {
            return false;
        }
        if !inst.operands.iter().all(|&one| walk(function, header, primary_phi, one, seen, depth + 1)) {
            return false;
        }
        seen.push(def);
        true
    }
    let mut seen = Vec::new();
    walk(function, header, primary_phi, ptr, &mut seen, 0).then_some(seen)
}

/// The address arithmetic already copied for a lane: by the original result and
/// the index. One `VPReplicateRecipe` of a `gep` serves every access that uses
/// it, so the accesses of one lane share its copies.
#[derive(Default)]
struct LaneAddresses(Vec<((Operand, i128), Operand)>);

/// `ptr`'s address at the `index`-th iteration after this one: the slice of
/// [`address_slice`] copied before `before`, with the induction read as
/// `phi + index`.
fn replicated_address(
    context: &mut llrm_mir::context::Context,
    function: &mut Function,
    widening: &Widening,
    made: &mut LaneAddresses,
    before_inst: InstId,
    pointer: Operand,
    index: i128,
) -> Operand {
    let before = Position::Before(before_inst);
    let header = function.parent(before_inst).expect("the access's block");
    let slice = address_slice(function, header, widening.primary_phi, pointer).expect("a slice made the recipe");
    if index == 0 {
        return pointer;
    }
    let phi_ty = function
        .instruction(match widening.primary_phi {
            Operand::Value(value) => match function.value(value).def {
                llrm_mir::module::ValueDef::Instruction(def) => def,
                _ => unreachable!("the induction is a phi"),
            },
            _ => unreachable!("the induction is a phi"),
        })
        .ty;
    let known = |made: &LaneAddresses, of: Operand| {
        made.0.iter().find(|((from, at), _)| *from == of && *at == index).map(|(_, to)| *to)
    };
    let shifted = match known(made, widening.primary_phi) {
        Some(shifted) => shifted,
        None => {
            let add = function.create_instruction(
                Opcode::Binary(BinaryOp::Add),
                phi_ty,
                vec![widening.primary_phi, Operand::Constant(context.int(phi_ty, index))],
                Flags::default(),
                Some("lane.index"),
            );
            function.insert(add, before).expect("the access's block");
            let shifted = Operand::Value(function.instruction(add).result.expect("an add"));
            made.0.push(((widening.primary_phi, index), shifted));
            shifted
        }
    };
    let mut moved: Vec<(Operand, Operand)> = vec![(widening.primary_phi, shifted)];
    let mut result = pointer;
    for def in slice {
        let original = function.instruction(def);
        let (opcode, ty, flags) = (original.opcode.clone(), original.ty, original.flags);
        let original_result = Operand::Value(original.result.expect("address arithmetic has a result"));
        if let Some(copy) = known(made, original_result) {
            moved.push((original_result, copy));
            result = copy;
            continue;
        }
        let operands: Vec<Operand> = original
            .operands
            .iter()
            .map(|one| moved.iter().find(|(from, _)| from == one).map_or(*one, |(_, to)| *to))
            .collect();
        let copy = function.create_instruction(opcode, ty, operands, flags, Some("lane.address"));
        function.insert(copy, before).expect("the access's block");
        let copied = Operand::Value(function.instruction(copy).result.expect("address arithmetic has a result"));
        made.0.push(((original_result, index), copied));
        moved.push((original_result, copied));
        result = copied;
    }
    result
}

fn address_arithmetic(
    function: &Function,
    header: BlockId,
    value: ValueId,
) -> bool {
    function
        .users(value)
        .iter()
        .all(
            |one| {
                let user = function.instruction(one.user);
                function.parent(one.user) == Some(header)
                    && match user.opcode {
                        Opcode::GetElementPtr { .. } => one.index > 0,
                        Opcode::Binary(
                            BinaryOp::Add
                            | BinaryOp::Sub
                            | BinaryOp::Mul
                            | BinaryOp::Shl
                            | BinaryOp::LShr
                            | BinaryOp::AShr
                            | BinaryOp::Or,
                        )
                        | Opcode::Cast(CastOp::SExt | CastOp::ZExt | CastOp::Trunc) => {
                            user.result.is_some_and(|result| address_arithmetic(function, header, result))
                        }
                        _ => false,
                    }
            },
        )
}

fn int_constant(
    context: &llrm_mir::context::Context,
    ty: TypeId,
    value: u64,
) -> Operand {
    Operand::Constant(context.int(ty, i128::from(value)))
}

/// `Builder.CreateVectorSplat(vf, scalar)` in the preheader: a constant
/// splat, or the `insertelement` + `shufflevector` the pin hoists
/// (`broadcast.splatinsert`, `broadcast.splat`).
pub(crate) fn broadcast(
    context: &mut llrm_mir::context::Context,
    function: &mut Function,
    preheader: BlockId,
    vector_ty: TypeId,
    vf: u32,
    scalar: Operand,
) -> Operand {
    if let Operand::Constant(c) = scalar {
        let kind = match context.get(c).kind.clone() {
            ConstantKind::Int(0) | ConstantKind::Float(0) | ConstantKind::Zero => ConstantKind::Zero,
            _ => ConstantKind::Aggregate(vec![c; vf as usize]),
        };
        return Operand::Constant(context.constant(Constant { ty: vector_ty, kind }));
    }
    let before = Position::Before(function.terminator(preheader).expect("a terminated preheader"));
    let poison = Operand::Constant(context.constant(Constant { ty: vector_ty, kind: ConstantKind::Poison }));
    let zero = Operand::Constant(context.int(context.types.intern(Type::Int(64)), 0));
    let inserted = function.create_instruction(
        Opcode::InsertElement,
        vector_ty,
        vec![poison, scalar, zero],
        Flags::default(),
        Some("broadcast.splatinsert"),
    );
    function.insert(inserted, before).expect("the preheader");
    let inserted = Operand::Value(function.instruction(inserted).result.expect("an insertelement"));
    let shuffled = function.create_instruction(
        Opcode::ShuffleVector(vec![0; vf as usize]),
        vector_ty,
        vec![inserted, poison],
        Flags::default(),
        Some("broadcast.splat"),
    );
    function.insert(shuffled, before).expect("the preheader");
    Operand::Value(function.instruction(shuffled).result.expect("a shufflevector"))
}

/// Part `part` of a widened operand: the wide value, or the loop-invariant
/// value broadcast once (`broadcast.splat`).
fn source_part(
    context: &mut llrm_mir::context::Context,
    function: &mut Function,
    splat_block: BlockId,
    vector_ty: TypeId,
    vf: u32,
    source: Source,
    part: usize,
    wide: &[(InstId, Vec<ValueId>)],
    splats: &mut Vec<(Operand, Operand)>,
) -> Operand {
    match source {
        Source::Wide(def) => {
            Operand::Value(wide.iter().find(|(old, _)| *old == def).expect("the definition comes first").1[part])
        }
        Source::Splat(scalar) => match splats.iter().find(|(one, _)| *one == scalar) {
            Some((_, made)) => *made,
            None => {
                let made = broadcast(context, function, splat_block, vector_ty, vf, scalar);
                splats.push((scalar, made));
                made
            }
        },
    }
}

/// `VPReplicateRecipe` of a strided access: per part, one scalar access per
/// lane at `pointer + (part * VF + lane) * stride` elements, a load's lanes
/// put together by `insertelement` and a store's taken apart by
/// `extractelement`.
fn scalarize_access(
    context: &mut llrm_mir::context::Context,
    function: &mut Function,
    widening: &Widening,
    plan: Plan,
    splat_block: BlockId,
    void_ty: TypeId,
    access: Access,
    wide: &mut Vec<(InstId, Vec<ValueId>)>,
    splats: &mut Vec<(Operand, Operand)>,
    lane_addresses: &mut LaneAddresses,
) {
    let before = Position::Before(access.inst);
    let vector_ty = context.types.intern(Type::Vector { element: access.element, count: plan.vf });
    let lane_index = context.types.intern(Type::Int(64));
    let pointer = if access.is_load {
        function.instruction(access.inst).operands[0]
    } else {
        function.instruction(access.inst).operands[1]
    };
    let ptr_ty = match pointer {
        Operand::Value(value) => function.value(value).ty,
        _ => unreachable!("an address is a gep"),
    };
    let mut parts = Vec::new();
    for part in 0..plan.ic {
        let stored = (!access.is_load).then(|| {
            source_part(
                context,
                function,
                splat_block,
                vector_ty,
                plan.vf,
                access.stored.expect("a store stores a value"),
                part as usize,
                wide,
                splats,
            )
        });
        let mut gathered = Operand::Constant(context.constant(Constant { ty: vector_ty, kind: ConstantKind::Poison }));
        for lane in 0..plan.vf {
            let moved = (i128::from(part) * i128::from(plan.vf) + i128::from(lane)) * i128::from(access.stride);
            let address = if access.replicate {
                let index = i128::from(part) * i128::from(plan.vf) + i128::from(lane);
                replicated_address(context, function, widening, lane_addresses, access.inst, pointer, index)
            } else if moved == 0 {
                pointer
            } else {
                let offset = Operand::Constant(context.int(widening.index_ty, moved));
                let gep = function.create_instruction(
                    Opcode::GetElementPtr { source: access.element },
                    ptr_ty,
                    vec![pointer, offset],
                    Flags::default(),
                    Some("gep.lane"),
                );
                function.insert(gep, before).expect("the access's block");
                Operand::Value(function.instruction(gep).result.expect("a gep"))
            };
            let at = Operand::Constant(context.int(lane_index, i128::from(lane)));
            if let Some(vector) = stored {
                let one = function.create_instruction(
                    Opcode::ExtractElement,
                    access.element,
                    vec![vector, at],
                    Flags::default(),
                    None,
                );
                function.insert(one, before).expect("the access's block");
                let value = Operand::Value(function.instruction(one).result.expect("an extractelement"));
                let store = function.create_instruction(
                    Opcode::Store { align: Some(access.align), volatile: false },
                    void_ty,
                    vec![value, address],
                    Flags::default(),
                    None,
                );
                function.insert(store, before).expect("the access's block");
            } else {
                let load = function.create_instruction(
                    Opcode::Load { align: Some(access.align), volatile: false },
                    access.element,
                    vec![address],
                    Flags::default(),
                    None,
                );
                function.insert(load, before).expect("the access's block");
                let value = Operand::Value(function.instruction(load).result.expect("a load"));
                let inserted = function.create_instruction(
                    Opcode::InsertElement,
                    vector_ty,
                    vec![gathered, value, at],
                    Flags::default(),
                    Some("wide.gather"),
                );
                function.insert(inserted, before).expect("the access's block");
                gathered = Operand::Value(function.instruction(inserted).result.expect("an insertelement"));
            }
        }
        if let Operand::Value(value) = gathered {
            parts.push(value);
        }
    }
    if access.is_load {
        wide.push((access.inst, parts));
    }
}

/// The wide loads or stores of one access: `IC` parts, part `k` at `k * VF`
/// elements past the first.
fn widen_access(
    context: &mut llrm_mir::context::Context,
    function: &mut Function,
    widening: &Widening,
    plan: Plan,
    splat_block: BlockId,
    void_ty: TypeId,
    access: Access,
    wide: &mut Vec<(InstId, Vec<ValueId>)>,
    splats: &mut Vec<(Operand, Operand)>,
    lane_addresses: &mut LaneAddresses,
) {
    let before = Position::Before(access.inst);
    let vector_ty = context.types.intern(Type::Vector { element: access.element, count: plan.vf });
    if access.stride != 1 {
        scalarize_access(context, function, widening, plan, splat_block, void_ty, access, wide, splats, lane_addresses);
        return;
    }
    let pointer = if access.is_load {
        function.instruction(access.inst).operands[0]
    } else {
        function.instruction(access.inst).operands[1]
    };
    let Operand::Value(pointer_value) = pointer else { unreachable!("an address is a gep") };
    let gep_flags = function
        .instruction(match function.value(pointer_value).def {
            llrm_mir::module::ValueDef::Instruction(def) => def,
            _ => unreachable!("an address is a gep"),
        })
        .flags;
    let ptr_ty = function.value(pointer_value).ty;
    let mut parts = Vec::new();
    for part in 0..plan.ic {
        // Part 0 uses the scalar address; part k is k x VF elements on from it
        // (`VPVectorPointerRecipe`). A reverse access is the lowest address of
        // the part's lanes: the lane 0 address less the part's offset and
        // `VF - 1` (`VPVectorEndPointerRecipe`).
        let address = if part == 0 && !access.reverse {
            pointer
        } else {
            let offset = if access.reverse {
                let below = i128::from(part) * i128::from(plan.vf) + i128::from(plan.vf) - 1;
                Operand::Constant(context.int(widening.index_ty, -below))
            } else {
                int_constant(context, widening.index_ty, u64::from(part) * u64::from(plan.vf))
            };
            let gep = function.create_instruction(
                Opcode::GetElementPtr { source: access.element },
                ptr_ty,
                vec![pointer, offset],
                gep_flags,
                Some("gep.part"),
            );
            function.insert(gep, before).expect("the access's block");
            Operand::Value(function.instruction(gep).result.expect("a gep"))
        };
        if access.is_load {
            let load = function.create_instruction(
                Opcode::Load { align: Some(access.align), volatile: false },
                vector_ty,
                vec![address],
                Flags::default(),
                Some("wide.load"),
            );
            function.insert(load, before).expect("the access's block");
            parts.push(function.instruction(load).result.expect("a load"));
        } else {
            let value = source_part(
                context,
                function,
                splat_block,
                vector_ty,
                plan.vf,
                access.stored.expect("a store stores a value"),
                part as usize,
                wide,
                splats,
            );
            let store = function.create_instruction(
                Opcode::Store { align: Some(access.align), volatile: false },
                void_ty,
                vec![value, address],
                Flags::default(),
                None,
            );
            function.insert(store, before).expect("the access's block");
        }
    }
    if access.is_load {
        wide.push((access.inst, parts));
    }
}

/// `VPInterleaveRecipe::execute`: one wide access of `factor * VF` lanes per
/// part at the group's first element, from the insert position's address. A
/// load group is one `wide.vec` and a `strided.vec` shuffle per member; a store
/// group concatenates the members' vectors, interleaves them with one shuffle
/// (`interleaved.vec`) and stores that. The members keep memory order, so the
/// access is `part * VF * factor` elements on from the first iteration's.
fn widen_interleave(
    context: &mut llrm_mir::context::Context,
    function: &mut Function,
    widening: &Widening,
    plan: Plan,
    splat_block: BlockId,
    void_ty: TypeId,
    group: &Interleaved,
    wide: &mut Vec<(InstId, Vec<ValueId>)>,
    splats: &mut Vec<(Operand, Operand)>,
) {
    let before = Position::Before(group.insert);
    let factor = group.members.len() as u32;
    let vf = plan.vf;
    let vector_ty = context.types.intern(Type::Vector { element: group.element, count: vf });
    let wide_ty = context.types.intern(Type::Vector { element: group.element, count: vf * factor });
    let insert = function.instruction(group.insert);
    let pointer = if group.is_load { insert.operands[0] } else { insert.operands[1] };
    let Operand::Value(pointer_value) = pointer else { unreachable!("an address is a gep") };
    let gep_flags = match function.value(pointer_value).def {
        llrm_mir::module::ValueDef::Instruction(def) => function.instruction(def).flags,
        _ => unreachable!("an address is a gep"),
    };
    let ptr_ty = function.value(pointer_value).ty;
    // The insert position's member index: its address is that many elements
    // past the group's first.
    let index = group.members.iter().position(|member| *member == group.insert).expect("a member") as i128;
    let mut lanes: Vec<Vec<ValueId>> = vec![Vec::new(); factor as usize];
    for part in 0..plan.ic {
        let offset = i128::from(part) * i128::from(vf) * i128::from(factor) - index;
        let address = if offset == 0 {
            pointer
        } else {
            let gep = function.create_instruction(
                Opcode::GetElementPtr { source: group.element },
                ptr_ty,
                vec![pointer, Operand::Constant(context.int(widening.index_ty, offset))],
                gep_flags,
                Some("gep.part"),
            );
            function.insert(gep, before).expect("the access's block");
            Operand::Value(function.instruction(gep).result.expect("a gep"))
        };
        let poison = Operand::Constant(context.constant(Constant { ty: wide_ty, kind: ConstantKind::Poison }));
        if group.is_load {
            let load = function.create_instruction(
                Opcode::Load { align: Some(group.align), volatile: false },
                wide_ty,
                vec![address],
                Flags::default(),
                Some("wide.vec"),
            );
            function.insert(load, before).expect("the access's block");
            let loaded = Operand::Value(function.instruction(load).result.expect("a load"));
            for (member, parts) in lanes.iter_mut().enumerate() {
                let mask = (0..vf).map(|lane| (lane * factor + member as u32) as i32).collect();
                let strided = function.create_instruction(
                    Opcode::ShuffleVector(mask),
                    vector_ty,
                    vec![loaded, poison],
                    Flags::default(),
                    Some("strided.vec"),
                );
                function.insert(strided, before).expect("the access's block");
                let mut value = function.instruction(strided).result.expect("a shufflevector");
                // `VPInterleaveRecipe::execute`: a member of another type of
                // the same size (an `i32` and a `float` of one
                // pair) is the vector cast back to its own
                // (`createBitOrPointerCast`).
                let own = function.instruction(group.members[member]).ty;
                if own != group.element {
                    let own_vector = context.types.intern(Type::Vector { element: own, count: vf });
                    let cast = function.create_instruction(
                        Opcode::Cast(CastOp::BitCast),
                        own_vector,
                        vec![Operand::Value(value)],
                        Flags::default(),
                        None,
                    );
                    function.insert(cast, before).expect("the access's block");
                    value = function.instruction(cast).result.expect("a cast");
                }
                parts.push(value);
            }
        } else {
            let mut pieces: Vec<(Operand, u32)> = Vec::new();
            for (&source, &member) in group.stored.iter().zip(&group.members) {
                // A member of another type of the same size is made in its own
                // and cast to the group's (`createBitOrPointerCast`).
                let own = function.operand_type(context, function.instruction(member).operands[0]);
                let own_vector = match own {
                    Some(own) if own != group.element => context.types.intern(Type::Vector { element: own, count: vf }),
                    _ => vector_ty,
                };
                let mut piece =
                    source_part(context, function, splat_block, own_vector, vf, source, part as usize, wide, splats);
                if own_vector != vector_ty {
                    let cast = function.create_instruction(
                        Opcode::Cast(CastOp::BitCast),
                        vector_ty,
                        vec![piece],
                        Flags::default(),
                        None,
                    );
                    function.insert(cast, before).expect("the access's block");
                    piece = Operand::Value(function.instruction(cast).result.expect("a cast"));
                }
                pieces.push((piece, vf));
            }
            // `concatenateVectors`: join the list by pairs until one vector;
            // an odd one out waits, and a shorter vector is padded with
            // poison to the length of the one it joins
            // (`concatenateTwoVectors`).
            while pieces.len() > 1 {
                let mut next = Vec::new();
                for pair in pieces.chunks(2) {
                    let [(low, count), (high, high_count)] = *pair else {
                        next.push(pair[0]);
                        continue;
                    };
                    let high = if high_count < count {
                        let extended_ty = context.types.intern(Type::Vector { element: group.element, count });
                        let padded = Operand::Constant(context.constant(Constant {
                            ty: context.types.intern(Type::Vector { element: group.element, count: high_count }),
                            kind: ConstantKind::Poison,
                        }));
                        let mask = (0..count).map(|lane| if lane < high_count { lane as i32 } else { -1 }).collect();
                        let extended = function.create_instruction(
                            Opcode::ShuffleVector(mask),
                            extended_ty,
                            vec![high, padded],
                            Flags::default(),
                            None,
                        );
                        function.insert(extended, before).expect("the access's block");
                        Operand::Value(function.instruction(extended).result.expect("a shufflevector"))
                    } else {
                        high
                    };
                    let joined_ty = context.types.intern(Type::Vector { element: group.element, count: count * 2 });
                    let mask = (0..count * 2).map(|lane| lane as i32).collect();
                    let joined = function.create_instruction(
                        Opcode::ShuffleVector(mask),
                        joined_ty,
                        vec![low, high],
                        Flags::default(),
                        None,
                    );
                    function.insert(joined, before).expect("the access's block");
                    next.push((
                        Operand::Value(function.instruction(joined).result.expect("a shufflevector")),
                        count * 2,
                    ));
                }
                pieces = next;
            }
            let mask = (0..vf).flat_map(|lane| (0..factor).map(move |member| (lane + member * vf) as i32)).collect();
            // A group of three joined to a power of two lanes: the shuffle
            // reads a vector longer than its result.
            let joined_ty = context.types.intern(Type::Vector { element: group.element, count: pieces[0].1 });
            let poison = Operand::Constant(context.constant(Constant { ty: joined_ty, kind: ConstantKind::Poison }));
            let interleaved = function.create_instruction(
                Opcode::ShuffleVector(mask),
                wide_ty,
                vec![pieces[0].0, poison],
                Flags::default(),
                Some("interleaved.vec"),
            );
            function.insert(interleaved, before).expect("the access's block");
            let value = Operand::Value(function.instruction(interleaved).result.expect("a shufflevector"));
            let store = function.create_instruction(
                Opcode::Store { align: Some(group.align), volatile: false },
                void_ty,
                vec![value, address],
                Flags::default(),
                None,
            );
            function.insert(store, before).expect("the access's block");
        }
    }
    if group.is_load {
        for (member, parts) in group.members.iter().zip(lanes) {
            wide.push((*member, parts));
        }
    }
}

/// `VPWidenIntOrFpInductionRecipe::execute`: a `vec.ind` phi in the header that
/// starts at `start + step * <0, 1, .., VF-1>` and steps by `step * VF` per
/// part (`step.add`, `vec.ind.next`); part `k` is the phi plus `k * step * VF`.
/// The step is -1 where the loop counts down.
fn widen_induction(
    context: &mut llrm_mir::context::Context,
    function: &mut Function,
    widening: &Widening,
    plan: Plan,
    splat_block: BlockId,
    induction: Induction,
    wide: &mut Vec<(InstId, Vec<ValueId>)>,
) {
    let header = widening.shape.header;
    let direction: i128 = if widening.shape.reverse { -1 } else { widening.shape.scale as i128 };
    let vector_ty = context.types.intern(Type::Vector { element: induction.element, count: plan.vf });
    let first =
        function.iter_block(header).find(|&inst| function.instruction(inst).opcode != Opcode::Phi).expect("a body");
    let phi = function.create_instruction(Opcode::Phi, vector_ty, Vec::new(), Flags::default(), Some("vec.ind"));
    function.insert(phi, Position::Before(first)).expect("the header");
    let phi_value = function.instruction(phi).result.expect("a phi");

    // The first lanes: constants where the start is one, else the start
    // (truncated) broadcast plus the lane numbers, in the vector preheader.
    let iota = |context: &mut llrm_mir::context::Context, base: i128| {
        let lanes =
            (0..plan.vf).map(|lane| context.int(induction.element, base + direction * i128::from(lane))).collect();
        Operand::Constant(context.constant(Constant { ty: vector_ty, kind: ConstantKind::Aggregate(lanes) }))
    };
    let start = match induction.start {
        // `Context::int` wraps to the lane type, so a wider start truncates.
        Operand::Constant(c) => match context.get(c).kind {
            ConstantKind::Int(value) => iota(context, value as i128),
            _ => unreachable!("an integer induction starts at an integer"),
        },
        scalar => {
            let before = Position::Before(function.terminator(splat_block).expect("a terminated preheader"));
            let scalar = match induction.truncated_from {
                None => scalar,
                Some(_) => {
                    let cut = function.create_instruction(
                        Opcode::Cast(CastOp::Trunc),
                        induction.element,
                        vec![scalar],
                        Flags::default(),
                        None,
                    );
                    function.insert(cut, before).expect("the preheader");
                    Operand::Value(function.instruction(cut).result.expect("a trunc"))
                }
            };
            let splat = broadcast(context, function, splat_block, vector_ty, plan.vf, scalar);
            let lanes = iota(context, 0);
            let sum = function.create_instruction(
                Opcode::Binary(BinaryOp::Add),
                vector_ty,
                vec![splat, lanes],
                Flags::default(),
                Some("induction"),
            );
            function.insert(sum, before).expect("the preheader");
            Operand::Value(function.instruction(sum).result.expect("an add"))
        }
    };

    // `Context::int` wraps -VF to the lane type.
    let by_vf = Operand::Constant(context.int(induction.element, direction * i128::from(plan.vf)));
    let by_vf = broadcast(context, function, splat_block, vector_ty, plan.vf, by_vf);
    let mut parts = vec![phi_value];
    let mut last = phi_value;
    for _ in 1..plan.ic {
        let next = function.create_instruction(
            Opcode::Binary(BinaryOp::Add),
            vector_ty,
            vec![Operand::Value(last), by_vf],
            Flags::default(),
            Some("step.add"),
        );
        function.insert(next, Position::Before(first)).expect("the header");
        last = function.instruction(next).result.expect("an add");
        parts.push(last);
    }
    let next = function.create_instruction(
        Opcode::Binary(BinaryOp::Add),
        vector_ty,
        vec![Operand::Value(last), by_vf],
        Flags::default(),
        Some("vec.ind.next"),
    );
    function
        .insert(next, Position::Before(function.terminator(header).expect("a terminated loop")))
        .expect("the header");
    let next = Operand::Value(function.instruction(next).result.expect("an add"));
    function.set_operands(phi, from_arms(&[(start, splat_block), (next, header)]));
    wide.push((induction.inst, parts));
}

/// `VPlan::execute` for the plan: IC parts of each access, the induction
/// stepped by VF x IC.
/// The reductions of a widened loop, once the parts' updates exist: the phis'
/// arms (the start in lane 0 of part 0, the identity elsewhere, the part's
/// update on the back edge) and the middle block's total
/// (`VPInstruction::ComputeReductionResult`: the parts folded with the
/// reduction's operation, then `llvm.vector.reduce.*`).
#[allow(clippy::too_many_arguments)]
fn close_reductions(
    context: &mut llrm_mir::context::Context,
    function: &mut Function,
    declared: &mut llrm_mir::passes::Declared,
    widening: &Widening,
    plan: Plan,
    skeleton: &Skeleton,
    wide: &[(InstId, Vec<ValueId>)],
    reduction_phis: &[Vec<InstId>],
) {
    let header = widening.shape.header;
    let enter = skeleton.vector_ph;
    let mut totals = Vec::new();
    let mut updates_of = Vec::new();
    for (reduction, phis) in widening.reductions.iter().zip(reduction_phis) {
        let vector_ty = context.types.intern(Type::Vector { element: reduction.ty, count: plan.vf });
        let (fold, neutral) = interleave::reduction_op(reduction.kind).expect("a kind with an identity");
        let identity = interleave::identity(context, reduction, neutral);
        let updates = &wide.iter().find(|(inst, _)| *inst == reduction.latch).expect("the widened update").1;
        let splat = broadcast(context, function, enter, vector_ty, plan.vf, identity);
        // The start in lane 0: the pin's `ReductionStartVector`.
        let start = match reduction.start {
            start if start == identity => splat,
            Operand::Constant(c) => {
                let mut start_lanes = vec![
                    match identity {
                        Operand::Constant(id) => id,
                        _ => unreachable!("an integer identity"),
                    };
                    plan.vf as usize
                ];
                start_lanes[0] = c;
                Operand::Constant(
                    context.constant(Constant { ty: vector_ty, kind: ConstantKind::Aggregate(start_lanes) }),
                )
            }
            value => {
                let lane = context.int(context.types.intern(Type::Int(64)), 0);
                let made = function.create_instruction(
                    Opcode::InsertElement,
                    vector_ty,
                    vec![splat, value, Operand::Constant(lane)],
                    Flags::default(),
                    Some("rdx.start"),
                );
                let before = Position::Before(function.terminator(enter).expect("a terminated preheader"));
                function.insert(made, before).expect("the preheader");
                Operand::Value(function.instruction(made).result.expect("an insertelement"))
            }
        };
        for (part, &phi) in phis.iter().enumerate() {
            let entry = if part == 0 { start } else { splat };
            function.set_operands(phi, from_arms(&[(entry, enter), (Operand::Value(updates[part]), header)]));
        }
        updates_of.push((vector_ty, fold, updates.clone()));
        totals.push(reduction);
    }
    // middle.block: fold the parts, then the lanes.
    let Some(middle) = skeleton.middle else { unreachable!("reductions need a middle block") };
    let before = Position::Before(function.terminator(middle).expect("a terminated middle block"));
    let mut scalars = Vec::new();
    for (reduction, (vector_ty, fold, updates)) in totals.iter().zip(&updates_of) {
        let mut total = Operand::Value(updates[0]);
        for &part in &updates[1..] {
            let made = function.create_instruction(
                Opcode::Binary(*fold),
                *vector_ty,
                vec![Operand::Value(part), total],
                Flags::default(),
                Some("bin.rdx"),
            );
            function.insert(made, before).expect("the middle block");
            total = Operand::Value(function.instruction(made).result.expect("a binary operation"));
        }
        let function_type = context
            .types
            .intern(
                Type::Function {
                    returns: reduction.ty,
                    parameters: vec![*vector_ty],
                    variadic: false,
                },
            );
        let kind = match reduction.kind {
            RecurKind::Add => "add",
            RecurKind::Mul => "mul",
            RecurKind::And => "and",
            RecurKind::Or => "or",
            RecurKind::Xor => "xor",
            other => unreachable!("a reduction of kind {other:?}"),
        };
        let name = format!("llvm.vector.reduce.{kind}.{}", llrm_mir::intrinsics::mangle(&context.types, *vector_ty));
        let callee = declared.declare(&name, function_type);
        let pointer = context.types.ptr(0);
        let callee = Operand::Constant(context.constant(Constant { ty: pointer, kind: ConstantKind::Global(callee) }));
        let call = function.create_instruction(
            Opcode::Call(llrm_mir::opcode::Shared::new(CallInfo {
                function_type,
                calling_convention: 0,
                return_attrs: Vec::new(),
                argument_attrs: vec![Vec::new()],
                attrs: Vec::new(),
                tail: Tail::default(),
            })),
            reduction.ty,
            vec![total, callee],
            Flags::default(),
            Some("rdx"),
        );
        function.insert(call, before).expect("the middle block");
        scalars.push(Operand::Value(function.instruction(call).result.expect("a call")));
    }
    interleave::hand_on(function, &widening.shape, skeleton, middle, &widening.reductions, &scalars);
    // The scalar phis' arms read the updates they are about to lose.
    for reduction in &widening.reductions {
        function.set_operands(reduction.phi, Vec::new());
    }
}

fn execute(
    context: &mut llrm_mir::context::Context,
    function: &mut Function,
    declared: &mut llrm_mir::passes::Declared,
    widening: &Widening,
    plan: Plan,
    skeleton: &Skeleton,
) {
    let splat_block = skeleton.vector_ph;
    let vector_of = |context: &llrm_mir::context::Context, element: TypeId| {
        context.types.intern(Type::Vector { element, count: plan.vf })
    };
    let mut wide: Vec<(InstId, Vec<ValueId>)> = Vec::new();
    let mut erased: Vec<InstId> = Vec::new();
    let mut splats: Vec<(Operand, Operand)> = Vec::new();
    let mut lane_addresses = LaneAddresses::default();
    let mut made_before: llrm_support::hash::HashMap<(Opcode, TypeId, Vec<Operand>), InstId> = Default::default();
    let mut reduction_phis: Vec<Vec<InstId>> = Vec::new();
    // A loop of reductions has no store to take the type from.
    let void_ty = widening
        .steps
        .iter()
        .find_map(|one| match one {
            Step::Access(access) if !access.is_load => Some(function.instruction(access.inst).ty),
            Step::Interleave(group) if !group.is_load => Some(function.instruction(group.insert).ty),
            _ => None,
        })
        .unwrap_or_else(|| context.types.intern(Type::Void));
    for step in &widening.steps {
        match step {
            &Step::Access(access) => {
                widen_access(
                    context,
                    function,
                    widening,
                    plan,
                    splat_block,
                    void_ty,
                    access,
                    &mut wide,
                    &mut splats,
                    &mut lane_addresses,
                );
                erased.push(access.inst);
            }
            Step::Interleave(group) => {
                widen_interleave(
                    context,
                    function,
                    widening,
                    plan,
                    splat_block,
                    void_ty,
                    group,
                    &mut wide,
                    &mut splats,
                );
                erased.extend(group.members.iter().copied());
            }
            &Step::Induction(induction) => {
                widen_induction(context, function, widening, plan, splat_block, induction, &mut wide);
                if induction.truncated_from.is_some() {
                    erased.push(induction.inst);
                }
            }
            // `VPReductionPHIRecipe`: one vector phi per part, closed below
            // once the updates exist.
            &Step::Reduction(reduction) => {
                let vector_ty = vector_of(context, reduction.ty);
                let first = function
                    .iter_block(widening.shape.header)
                    .find(|&inst| function.instruction(inst).opcode != Opcode::Phi)
                    .expect("a body");
                let mut phis = Vec::new();
                for _ in 0..plan.ic {
                    let phi = function.create_instruction(
                        Opcode::Phi,
                        vector_ty,
                        Vec::new(),
                        Flags::default(),
                        Some("vec.phi"),
                    );
                    function.insert(phi, Position::Before(first)).expect("the header");
                    phis.push(phi);
                }
                wide.push((
                    reduction.phi,
                    phis.iter().map(|&phi| function.instruction(phi).result.expect("a phi")).collect(),
                ));
                reduction_phis.push(phis);
                erased.push(reduction.phi);
            }
            &Step::Operation(operation) => {
                let before = Position::Before(operation.inst);
                let vector_ty = vector_of(context, operation.element);
                let operand_ty = vector_of(context, operation.operand_element);
                let mut parts = Vec::new();
                for part in 0..plan.ic as usize {
                    let arity = operation.op.arity();
                    let operands = operation
                        .operands
                        .map(
                            |source| source_part(
                                context,
                                function,
                                splat_block,
                                operand_ty,
                                plan.vf,
                                source,
                                part,
                                &wide,
                                &mut splats,
                            ),
                        );
                    let mut operands = operands[..arity].to_vec();
                    let opcode = match operation.op {
                        WideOp::Binary(op) => Opcode::Binary(op),
                        WideOp::FNeg => Opcode::FNeg,
                        WideOp::Cast(op) => Opcode::Cast(op),
                        WideOp::ICmp(predicate) => Opcode::ICmp(predicate),
                        WideOp::FCmp(predicate) => Opcode::FCmp(predicate),
                        WideOp::Select => Opcode::Select,
                        WideOp::IntMinMax { signed, max } => {
                            // `llvm.smax.v4i32` of the widened arguments.
                            let function_type = context
                                .types
                                .intern(
                                    Type::Function {
                                        returns: vector_ty,
                                        parameters: vec![vector_ty; 2],
                                        variadic: false,
                                    },
                                );
                            let name = format!(
                                "llvm.{}{}.{}",
                                if signed { 's' } else { 'u' },
                                if max { "max" } else { "min" },
                                llrm_mir::intrinsics::mangle(&context.types, vector_ty),
                            );
                            let callee = declared.declare(&name, function_type);
                            let pointer = context.types.ptr(0);
                            operands.push(Operand::Constant(
                                context.constant(Constant { ty: pointer, kind: ConstantKind::Global(callee) }),
                            ));
                            Opcode::Call(llrm_mir::opcode::Shared::new(CallInfo {
                                function_type,
                                calling_convention: 0,
                                return_attrs: Vec::new(),
                                argument_attrs: vec![Vec::new(); 2],
                                attrs: Vec::new(),
                                tail: Tail::default(),
                            }))
                        }
                        WideOp::FMulAdd => {
                            // `llvm.fmuladd.v4f32` of the widened arguments.
                            let function_type = context
                                .types
                                .intern(
                                    Type::Function {
                                        returns: vector_ty,
                                        parameters: vec![vector_ty; 3],
                                        variadic: false,
                                    },
                                );
                            let name =
                                format!("llvm.fmuladd.{}", llrm_mir::intrinsics::mangle(&context.types, vector_ty));
                            let callee = declared.declare(&name, function_type);
                            let pointer = context.types.ptr(0);
                            operands.push(Operand::Constant(
                                context.constant(Constant { ty: pointer, kind: ConstantKind::Global(callee) }),
                            ));
                            Opcode::Call(llrm_mir::opcode::Shared::new(CallInfo {
                                function_type,
                                calling_convention: 0,
                                return_attrs: Vec::new(),
                                argument_attrs: vec![Vec::new(); 3],
                                attrs: Vec::new(),
                                tail: Tail::default(),
                            }))
                        }
                    };
                    // `VPlanTransforms::cse`: two widened operations of one
                    // opcode, type and operands (the scalar loop's `trunc`
                    // twice) are one, keeping the flags both have. The steps
                    // run in the order of one block: a loop with an if is
                    // flattened into one first (LV-D2), so the earlier
                    // operation dominates the later one.
                    if let Some(&earlier) = made_before.get(&(opcode.clone(), vector_ty, operands.clone())) {
                        let flags = function.instruction(earlier).flags.intersect(operation.flags);
                        function.set_flags(earlier, flags);
                        parts.push(function.instruction(earlier).result.expect("a binary operation"));
                        continue;
                    }
                    let made =
                        function.create_instruction(opcode.clone(), vector_ty, operands.clone(), operation.flags, None);
                    function.insert(made, before).expect("the operation's block");
                    made_before.insert((opcode, vector_ty, operands), made);
                    parts.push(function.instruction(made).result.expect("a binary operation"));
                }
                wide.push((operation.inst, parts));
                // The update stays: the loop counts by it.
                if operation.inst != widening.step {
                    erased.push(operation.inst);
                }
            }
        }
    }
    if !widening.reductions.is_empty() {
        close_reductions(context, function, declared, widening, plan, skeleton, &wide, &reduction_phis);
    }
    // The stores first (they use the loads and operations), then the rest.
    for inst in erased.iter().rev() {
        function.erase(*inst).expect("an instruction nothing uses");
    }
    keep_scalar_step_for_addresses(function, widening);
    // The induction steps by VF x IC (down, if it counts down).
    let lanes = i128::from(plan.vf) * i128::from(plan.ic);
    let step = Operand::Constant(
        context.int(widening.index_ty, if widening.reverse { -lanes } else { lanes * widening.shape.scale as i128 }),
    );
    function.set_operand(widening.step, widening.step_operand, step);
}

/// The widened accesses keep the scalar loop's addresses, which may be built on
/// the induction's update (`dst[i - 1]` of a loop that counts down: the update
/// `i - 1` is the index). The update is about to step by VF x IC, so an address
/// that reads it would sit VF x IC - 1 elements off the lane-0 address the
/// parts count from. Those users read a copy that keeps the scalar step
/// (`InnerLoopVectorizer` makes the widened pointer from the scalar index, not
/// from the stepped induction); the phi and the exit test read the stepped one.
fn keep_scalar_step_for_addresses(
    function: &mut Function,
    widening: &Widening,
) {
    let step = function.instruction(widening.step);
    let Some(updated) = step.result else { return };
    let (opcode, operands, flags) = (step.opcode.clone(), step.operands.clone(), step.flags);
    let ty = function.value(updated).ty;
    let others: Vec<(InstId, u32)> = function
        .users(updated)
        .iter()
        .filter(|one| {
            one.user != widening.shape.primary
                && one.user != widening.shape.compare
                && function.parent(one.user) == Some(widening.shape.header)
        })
        .map(|one| (one.user, one.index))
        .collect();
    if others.is_empty() {
        return;
    }
    let scalar = function.create_instruction(opcode, ty, operands, flags, Some("scalar.step"));
    function.insert(scalar, Position::Before(widening.step)).expect("the update's block");
    let scalar = Operand::Value(function.instruction(scalar).result.expect("an update"));
    for (user, index) in others {
        function.set_operand(user, index as usize, scalar);
    }
}

impl FunctionPass for LoopVectorize {
    fn name(&self) -> &'static str {
        "loop-vectorize"
    }

    fn translation(&self) -> Option<&'static str> {
        Some("loop-vectorize")
    }

    fn run(
        &mut self,
        unit: &mut passes::Unit,
        analyses: &mut Analyses,
    ) -> PreservedAnalyses {
        if self.only_when_forced {
            return PreservedAnalyses::all();
        }
        let outer = std::rc::Rc::clone(analyses.outer());
        let target = outer.target();
        let Some(tti) = target.tti() else { return PreservedAnalyses::all() };
        // A target whose word is a vector register (`Tti::word_vectors`) widens
        // too: its vectors are lowered to integers before selection.
        if !self.always && !target.has_vector_mir() && !tti.word_vectors() {
            return PreservedAnalyses::all();
        }
        if tti.vector_register_bits() == 0 {
            return PreservedAnalyses::all();
        }
        if llrm_support::debug::enabled("loop-vectorize-ir") {
            eprintln!("{}", llrm_mir::print::body(unit.context, unit.function));
        }
        let opt_size = has_opt_size(unit.function);
        let very_cheap = self.very_cheap;
        if opt_size && !tti.vectorizes_at_size() {
            return PreservedAnalyses::all();
        }
        let (mut changed, held) = crate::loopsimplify::simplified_keeping(
            crate::loopsimplify::Env {
                context: &*unit.context,
                globals: &outer.globals,
                metadata: &outer.metadata,
                layout: unit.layout,
            },
            unit.function,
        );
        let mut session = crate::loopsimplify::session_over(unit.context, unit.function, &outer, held);
        let inner: Vec<BlockId> = {
            let (_, env) = session.split(unit.layout, &outer.globals, &outer.metadata);
            let loops = env.loops.get_loops_in_preorder();
            loops.into_iter().filter(|one| one.is_innermost()).flat_map(|one| one.get_blocks().to_vec()).collect()
        };
        if folded_one_incoming_phis(unit.context, unit.function, &inner) {
            changed = true;
            session = ScevSession::of(unit.context, unit.function, &outer);
        }
        // The loops, and the vector factor an epilogue loop is forced to (the
        // remainder of a main loop widened in turn, pushed as it is made).
        let mut worklist: Vec<(BlockId, Option<u32>)> = {
            let (_, env) = session.split(unit.layout, &outer.globals, &outer.metadata);
            env.loops
                .get_loops_in_preorder()
                .into_iter()
                .filter(|one| one.is_innermost())
                .map(|one| (one.get_header(), None))
                .collect()
        };
        let mut next = 0;
        // Loops whose chains were narrowed: the function before, and the price
        // of the plan before; `None` once settled.
        let mut narrowing: IdMap<BlockId, Option<(Function, Option<(i64, u32)>)>> = IdMap::new();
        // Loops flattened by if-conversion (LV-D2): the function before, kept
        // until the loop is widened and put back where it is not.
        let mut converting: IdMap<BlockId, Function> = IdMap::new();
        'worklist: while let Some(&(header, forced)) = worklist.get(next) {
            next += 1;
            let mut restored = restore_unplanned(&mut narrowing, Some(header), unit.function);
            restored |= restore_unconverted(&mut converting, Some(header), unit.function);
            if restored {
                session = ScevSession::of(unit.context, unit.function, &outer);
            }
            let mut convert_here = false;
            let mut price: Option<(i64, u32)> = None;
            let planned = 'plan: {
                let (se, env) = session.split(unit.layout, &outer.globals, &outer.metadata);
                let cx = env.cx(&*unit.context, &*unit.function);
                let Some(found) = cx.loops.get_loop_for(header) else { continue 'worklist };
                // The product of an earlier run (the vector loop, or its
                // remainder) is left alone.
                if forced.is_none()
                    && let Some(latch) =
                        found.get_loop_latch(cx.function).and_then(|latch| cx.function.terminator(latch))
                    && skeleton::already_vectorized(unit.metadata, cx.function, latch)
                {
                    why(unit, &outer, header, "already vectorized");
                    continue 'worklist;
                }
                // LV-D2: a loop with a block that runs on some trips only is
                // made one block first (below), and planned again.
                if found.get_num_blocks() != 1
                    && forced.is_none()
                    && !converting.contains_key(&header)
                    && if_convert::is_convertible(&cx, found)
                {
                    convert_here = true;
                    break 'plan None;
                }
                let memory_unit = memory::Unit::within(&*unit.context, unit.layout, &*unit.function, &outer);
                let mut aa = AggregateAA::default_pipeline(&memory_unit);
                let max_width = tti.vector_register_bits() * 2;
                let lai = LoopAccessInfo::new(se, &cx, header, &mut aa, false, max_width);
                let legality = match can_vectorize(&cx, se, &lai, found) {
                    Ok(legality) => legality,
                    Err(refusal) => {
                        why(unit, &outer, header, &format!("legality: {refusal:?}"));
                        continue 'worklist;
                    }
                };
                // A loop that leaves early is planned as several blocks
                // (VPEE, `loopvectorizeearlyexit`); any other loop of several
                // blocks is not (LV-D2).
                if let Some(early) = &legality.early_exit {
                    if !self.always && !tti.vectorizes_early_exit() {
                        why(unit, &outer, header, "plan: The target does not vectorize an early-exit loop");
                        continue 'worklist;
                    }
                    let lanes_plan = match early_exit::extract(&cx, se, found, &legality, early) {
                        Ok(early_plan) => {
                            let dep = lai.dep_checker();
                            let facts = LoopFacts {
                                recipes: Vec::new(),
                                trip_count: u64::from(se.get_small_constant_trip_count(&cx, header)),
                                max_safe_width_in_bits: dep.max_safe_vector_width_in_bits(),
                                safe_for_any_vector_width: dep.is_safe_for_any_vector_width(),
                                store_load_forward_bits: (!dep.is_safe_for_any_store_load_forward_distances())
                                    .then(|| dep.store_load_forward_safe_distance_in_bits()),
                                widest_induction_bits: legality.widest_induction_bits.unwrap_or(64),
                                opt_size,
                                // An early-exit loop has a scalar remainder by
                                // construction (its trip count is unknown), so
                                // gcc's `very-cheap` would refuse every one;
                                // the pin's rule stands for them
                                // (memfuncs_runtime
                                // -O2: 102.3 M instructions against 14.4 M).
                                very_cheap: false,
                                // `early_exit::choose` prices the plan,
                                // not `iteration_cost`; the pin adds no outside
                                // work for it.
                                size_priced: false,
                                runtime_checks: false,
                                has_reductions: false,
                                reduction_bits: Vec::new(),
                                pressure: None,
                            };
                            early_exit::choose(&*tti, &early_plan, facts).map(|chosen| (early_plan, chosen))
                        }
                        Err(Skipped(reason)) => {
                            why(unit, &outer, header, &format!("recipes: {reason}"));
                            continue 'worklist;
                        }
                    };
                    match lanes_plan {
                        Ok((early_plan, chosen)) => break 'plan Some((Planned::EarlyExit(early_plan, chosen), None)),
                        Err(not) => {
                            why(unit, &outer, header, &format!("plan: {not:?}"));
                            continue 'worklist;
                        }
                    }
                }
                if found.get_num_blocks() != 1 {
                    why(unit, &outer, header, "plan: a loop of several blocks needs the VPlan CFG (VP1)");
                    continue 'worklist;
                }
                // Hard cutoff on the checks one loop may need
                // (`VectorizeMemoryCheckThreshold`,
                // `GeneratedRTChecks::create`).
                let rtc = lai.runtime_pointer_checking();
                if rtc.need && rtc.number_of_checks() > VECTORIZE_MEMORY_CHECK_THRESHOLD {
                    why(unit, &outer, header, "legality: too many memory checks needed");
                    continue 'worklist;
                }
                let memory_checks = rtc.need.then(|| rtc.clone());
                let trip_count = u64::from(se.get_small_constant_trip_count(&cx, header));
                let dep = lai.dep_checker();
                let widen_compares = self.compares || tti.selects_vector_compares();
                // The groups; a gapped load group needs a scalar epilogue,
                // which the skeleton does not keep (DEVIATE LV-I3 arm64
                // 2027-01-14 (closes when class row VEC lands; re-measure by
                // 2027-01-07, owner arm64)): released.
                let groups = (self.interleaves || tti.selects_interleaved_accesses()).then(|| {
                    let mut groups = InterleavedAccessInfo::analyze(se, &cx, header, &lai, false);
                    groups.invalidate_groups_requiring_scalar_epilogue();
                    groups
                });
                let vector = match extract(&cx, se, found, &legality, widen_compares, groups.as_ref()) {
                    Ok((recipes, widening)) => {
                        let facts = LoopFacts {
                            recipes,
                            trip_count,
                            max_safe_width_in_bits: dep.max_safe_vector_width_in_bits(),
                            safe_for_any_vector_width: dep.is_safe_for_any_vector_width(),
                            store_load_forward_bits: (!dep.is_safe_for_any_store_load_forward_distances())
                                .then(|| dep.store_load_forward_safe_distance_in_bits()),
                            widest_induction_bits: legality.widest_induction_bits.unwrap_or(64),
                            opt_size,
                            very_cheap,
                            size_priced: opt_size && tti.vectorizes_size_priced(),
                            runtime_checks: memory_checks.is_some(),
                            has_reductions: !legality.reductions.is_empty(),
                            reduction_bits: widening
                                .reductions
                                .iter()
                                .map(|one| cx.layout.size_bits(&cx.context.types, one.ty) as u32)
                                .collect(),
                            pressure: Some(register_pressure(&cx, &widening)),
                        };
                        let chosen = match forced {
                            Some(vf) => Ok(Plan { vf, ic: 1 }),
                            None => plan(&*tti, &facts),
                        };
                        match chosen {
                            // A target whose backend selects no vector
                            // reduction keeps the loop scalar.
                            Ok(_) if !widening.reductions.is_empty() && !tti.lowers_vector_reductions() => {
                                why(unit, &outer, header, "plan: The target does not lower a vector reduction");
                                None
                            }
                            Ok(chosen)
                                if !tti.selects_sub_register_vectors()
                                    && !fills_registers(
                                        &cx,
                                        &widening,
                                        chosen.vf,
                                        tti.vector_register_bits(),
                                        widen_compares,
                                    ) =>
                            {
                                // DEVIATE LV-D6 (owner llrm-arm64-vec, exit
                                // LV-W4): a
                                // vector of lanes of two widths has one of them
                                // under a
                                // register, which the backend takes as no type
                                // yet.
                                why(unit, &outer, header, "plan: A vector narrower than a register");
                                None
                            }
                            Ok(chosen) => {
                                price = crate::loopvectorizeplan::chosen_price(&*tti, &facts, chosen);
                                // `selectBestEpiloguePlan`: not where a memory
                                // check guards the main loop (the epilogue
                                // would make its own).
                                let epilogue = (forced.is_none() && memory_checks.is_none())
                                    .then(|| epilogue_vf(&*tti, &facts, chosen))
                                    .flatten();
                                Some(Planned::Vector(chosen, widening, epilogue))
                            }
                            Err(not) => {
                                why(unit, &outer, header, &format!("plan: {not:?}"));
                                None
                            }
                        }
                    }
                    Err(Skipped(reason)) => {
                        why(unit, &outer, header, &format!("recipes: {reason}"));
                        None
                    }
                };
                // `computeBestVF` chose VF 1 (or the widening is not
                // translated): the loop may still be
                // interleaved (L8067).
                let planned = vector.or_else(|| {
                    let (primary, step) = primary_and_step(se, &legality).ok()?;
                    let extracted = match interleave::extract(se, &cx, found, &legality, &*tti, primary, step) {
                        Ok(extracted) => extracted,
                        Err(Skipped(reason)) => {
                            why(unit, &outer, header, &format!("interleave: {reason}"));
                            return None;
                        }
                    };
                    // LVI4: where a vector factor takes the loop, the pin
                    // vectorizes it; the widening is not translated here.
                    let priced = LoopFacts {
                        recipes: extracted.priced.clone(),
                        trip_count,
                        max_safe_width_in_bits: dep.max_safe_vector_width_in_bits(),
                        safe_for_any_vector_width: dep.is_safe_for_any_vector_width(),
                        store_load_forward_bits: (!dep.is_safe_for_any_store_load_forward_distances())
                            .then(|| dep.store_load_forward_safe_distance_in_bits()),
                        widest_induction_bits: legality.widest_induction_bits.unwrap_or(64),
                        opt_size,
                        very_cheap,
                        size_priced: opt_size && tti.vectorizes_size_priced(),
                        runtime_checks: memory_checks.is_some(),
                        has_reductions: !extracted.interleaving.reductions.is_empty(),
                        reduction_bits: extracted
                            .interleaving
                            .reductions
                            .iter()
                            .map(|one| cx.layout.size_bits(&cx.context.types, one.ty) as u32)
                            .collect(),
                        pressure: None,
                    };
                    if extracted.widening_mul || pin_may_vectorize(&*tti, &priced) {
                        why(
                            unit,
                            &outer,
                            header,
                            &format!(
                                "interleave: the pin may vectorize this loop ({}; casts, reductions and some operations are not widened yet)",
                                crate::loopvectorizeplan::describe_costs(&*tti, &priced)
                            ),
                        );
                        return None;
                    }
                    let facts = ScalarFacts {
                        cost: extracted.cost,
                        loads: extracted.loads,
                        stores: extracted.stores,
                        users: extracted.users,
                        invariants: extracted.invariants,
                        has_reductions: !extracted.interleaving.reductions.is_empty(),
                        nested: found.get_loop_depth() > 1,
                        trip_count,
                        safe_for_any_vector_width: dep.is_safe_for_any_vector_width(),
                        opt_size,
                    };
                    match choose_interleave(&*tti, &facts) {
                        Ok(ic) => {
                            why(unit, &outer, header, &format!("scalar loop costs: {}", facts.cost));
                            Some(Planned::Interleave(ic, extracted))
                        }
                        Err(not) => {
                            why(unit, &outer, header, &format!("interleave plan: {not:?}"));
                            None
                        }
                    }
                });
                planned.map(|planned| (planned, memory_checks))
            };
            if convert_here {
                let backup = unit.function.clone();
                let converted = {
                    let (_, env) = session.split(unit.layout, &outer.globals, &outer.metadata);
                    let the_loop = env.loops.get_loop_for(header).expect("the loop just checked");
                    if_convert::convert(unit.context, unit.function, the_loop)
                };
                if converted {
                    why(unit, &outer, header, "if-converted to one block");
                    converting.insert(header, backup);
                    session = ScevSession::of(unit.context, unit.function, &outer);
                    worklist.insert(next, (header, None));
                } else {
                    *unit.function = backup;
                }
                continue;
            }
            let Some((planned, memory_checks)) = planned else { continue };
            let planned = match planned {
                Planned::EarlyExit(early_plan, chosen) => {
                    why(unit, &outer, header, &format!("vectorized early exit VF {}", chosen.vf));
                    early_exit::execute(
                        unit.context,
                        unit.function,
                        unit.declared,
                        unit.metadata,
                        &early_plan,
                        chosen.vf,
                    );
                    changed = true;
                    session = ScevSession::of(unit.context, unit.function, &outer);
                    continue;
                }
                other => other,
            };
            // DEVIATE LV-NARROW-IV: the narrowed loop is planned again and kept
            // where it is cheaper per lane.
            if let Planned::Vector(chosen, widening, _) = &planned
                && forced.is_none()
                && tti.narrows_induction_chains()
            {
                match narrowing.remove(&header) {
                    None => {
                        let backup = unit.function.clone();
                        if narrow::narrow_induction_chains(unit.context, unit.function, header, widening.primary_phi) {
                            why(unit, &outer, header, "chains of the counter narrowed");
                            narrowing.insert(header, Some((backup, price)));
                            session = ScevSession::of(unit.context, unit.function, &outer);
                            worklist.insert(next, (header, None));
                            continue;
                        }
                        narrowing.insert(header, None);
                    }
                    Some(Some((backup, before))) => {
                        let better = matches!(
                            (price, before),
                            (Some(new), Some(old)) if cheaper_per_lane(new, old)
                        );
                        if !better {
                            why(unit, &outer, header, "chains of the counter kept wide: not cheaper per lane");
                            *unit.function = backup;
                            narrowing.insert(header, None);
                            session = ScevSession::of(unit.context, unit.function, &outer);
                            worklist.insert(next, (header, None));
                            continue;
                        }
                        changed = true;
                        narrowing.insert(header, None);
                        let _ = chosen;
                    }
                    Some(None) => {
                        narrowing.insert(header, None);
                    }
                }
            }
            let (vf, ic, shape, reduced) = match &planned {
                Planned::Vector(chosen, widening, _) => {
                    (chosen.vf, chosen.ic, widening.shape, widening.reductions.iter().map(|one| one.latch).collect())
                }
                Planned::EarlyExit(..) => unreachable!("executed above"),
                Planned::Interleave(ic, extracted) => {
                    let latches: Vec<InstId> = extracted.interleaving.reductions.iter().map(|one| one.latch).collect();
                    (1, *ic, extracted.interleaving.shape, latches)
                }
            };
            let lanes = u64::from(vf) * u64::from(ic);
            let trip_count = {
                let (se, env) = session.split(unit.layout, &outer.globals, &outer.metadata);
                let cx = env.cx(&*unit.context, &*unit.function);
                u64::from(se.get_small_constant_trip_count(&cx, header))
            };
            if trip_count != 0 && trip_count < lanes {
                why(unit, &outer, header, "plan: The loop runs fewer iterations than one vector iteration");
                continue;
            }
            // The memory checks, in the preheader: the skeleton moves them to
            // `vector.memcheck`.
            let memory = match memory_checks {
                None => None,
                Some(rtc) => {
                    let (se, env) = session.split(unit.layout, &outer.globals, &outer.metadata);
                    let mut rw = Rewriter {
                        context: &mut *unit.context,
                        declared: &mut *unit.declared,
                        function: &mut *unit.function,
                        se,
                        env,
                        callees: outer.callees(),
                    };
                    match skeleton::add_memory_checks(&mut rw, &rtc, header, shape.preheader, vf, ic) {
                        Ok(checks) => checks,
                        Err(reason) => {
                            why(unit, &outer, header, &format!("plan: {reason}"));
                            continue;
                        }
                    }
                }
            };
            // A constant trip count the lanes divide needs no remainder (LVP1),
            // but for the one a memory conflict runs.
            let with_middle = !reduced.is_empty();
            let divisible = trip_count != 0 && trip_count % lanes == 0 && memory.is_none();
            if !divisible && !exit_phis_are_invariant(unit.function, shape, &reduced) {
                why(unit, &outer, header, "recipes: An exit phi of a value the loop defines");
                continue;
            }
            // A `below` loop's trip count: the SCEV one, before the memory
            // checks (`getOrCreateTripCount`).
            let mut shape = shape;
            if shape.below {
                let before = memory
                    .as_ref()
                    .map(|checks| checks.first)
                    .unwrap_or_else(|| unit.function.terminator(shape.preheader).expect("a terminated preheader"));
                let (se, env) = session.split(unit.layout, &outer.globals, &outer.metadata);
                let mut rw = Rewriter {
                    context: &mut *unit.context,
                    declared: &mut *unit.declared,
                    function: &mut *unit.function,
                    se,
                    env,
                    callees: outer.callees(),
                };
                let bits = skeleton::bits_of(rw.context, shape.index_ty);
                shape.trip = skeleton::add_trip_count(&mut rw, header, bits, before);
                if shape.trip.is_none() {
                    why(unit, &outer, header, "plan: The trip count is not computable");
                    continue;
                }
            }
            // An exit test on the phi moves onto the step (before the
            // remainder is copied from the loop).
            let shape = skeleton::stepped_exit_test(
                unit.context,
                unit.function,
                shape,
                memory.as_ref().map(|checks| checks.first),
            );
            let skeleton = if divisible {
                let branch = unit.function.terminator(header).expect("a terminated loop");
                skeleton::mark_vectorized(unit.context, unit.declared, unit.metadata, unit.function, branch);
                let middle = with_middle.then(|| skeleton::add_middle(unit.function, shape));
                Skeleton { vector_ph: shape.preheader, middle, scalar_ph: None, remainder: None }
            } else {
                match skeleton::add_remainder(
                    unit.context,
                    unit.function,
                    unit.declared,
                    unit.metadata,
                    shape,
                    lanes,
                    with_middle,
                    memory,
                ) {
                    Some(skeleton) => skeleton,
                    None => {
                        why(unit, &outer, header, "plan: The loop runs fewer iterations than one vector iteration");
                        continue;
                    }
                }
            };
            match planned {
                Planned::Vector(chosen, widening, epilogue) => {
                    let kind = if forced.is_some() { "epilogue vectorized" } else { "vectorized" };
                    why(unit, &outer, header, &format!("{kind} VF {} IC {}", chosen.vf, chosen.ic));
                    execute(unit.context, unit.function, unit.declared, &widening, chosen, &skeleton);
                    if forced.is_none() && trip_count == lanes {
                        skeleton::exit_on_first_iteration(unit.context, unit.function, header);
                    }
                    if forced.is_some() {
                        skeleton::check_epilogue_first(unit.context, unit.function, shape.preheader, header, &skeleton);
                    }
                    if let (Some(vf), Some((remainder, _))) = (epilogue, &skeleton.remainder) {
                        // With both bounds known the main loop leaves into
                        // the remainder itself: the pin's `scalar.ph` is
                        // where the epilogue's checks go.
                        let outside: Vec<BlockId> = unit
                            .function
                            .predecessors(*remainder)
                            .into_iter()
                            .filter(|block| block != remainder)
                            .collect();
                        if let [from] = outside[..]
                            && unit.function.successors(from).len() > 1
                        {
                            let ph = llrm_analysis::edges::split_edge(unit.function, from, *remainder);
                            unit.function.set_block_name(ph, "scalar.ph");
                        }
                        worklist.push((*remainder, Some(vf)));
                    }
                }
                Planned::EarlyExit(..) => unreachable!("executed above"),
                Planned::Interleave(ic, extracted) => {
                    why(unit, &outer, header, &format!("interleaved IC {ic}"));
                    interleave::execute(unit.context, unit.function, &extracted.interleaving, ic, &skeleton);
                }
            }
            changed = true;
            converting.remove(&header);
            // The loop's body is new: the expressions are stale.
            session = ScevSession::of(unit.context, unit.function, &outer);
        }
        restore_unplanned(&mut narrowing, None, unit.function);
        restore_unconverted(&mut converting, None, unit.function);
        if changed && llrm_support::debug::enabled("loop-vectorize-ir-after") {
            eprintln!("{}", llrm_mir::print::body(unit.context, unit.function));
        }
        if changed { PreservedAnalyses::none() } else { PreservedAnalyses::all() }
    }
}

/// A narrowed loop whose plan came to nothing (the next loop is being planned,
/// or the pass ends) goes back to its wide chains; whether any did.
fn restore_unplanned(
    narrowing: &mut IdMap<BlockId, Option<(Function, Option<(i64, u32)>)>>,
    planning: Option<BlockId>,
    function: &mut Function,
) -> bool {
    let stale: Vec<BlockId> = narrowing
        .iter()
        .filter(|(header, state)| state.is_some() && Some(*header) != planning)
        .map(|(header, _)| header)
        .collect();
    let mut restored = false;
    for header in stale {
        if let Some(Some((backup, _))) = narrowing.insert(header, None) {
            *function = backup;
            restored = true;
        }
    }
    restored
}

/// A flattened loop whose plan came to nothing (the next loop is being
/// planned, or the pass ends) goes back to its blocks; whether any did.
fn restore_unconverted(
    converting: &mut IdMap<BlockId, Function>,
    planning: Option<BlockId>,
    function: &mut Function,
) -> bool {
    let stale: Vec<BlockId> =
        converting.iter().map(|(header, _)| header).filter(|&header| Some(header) != planning).collect();
    let mut restored = false;
    for header in stale {
        if let Some(backup) = converting.remove(&header) {
            *function = backup;
            restored = true;
        }
    }
    restored
}

/// `VectorizeMemoryCheckThreshold`: the most runtime memory checks a loop may
/// need.
const VECTORIZE_MEMORY_CHECK_THRESHOLD: usize = 128;

/// What the pass does to a loop.
enum Planned {
    /// Widen by VF lanes, interleaved IC times.
    Vector(Plan, Widening, Option<u32>),
    /// Copy the body IC times (VF 1).
    Interleave(u32, Extracted),
    /// A loop of several blocks that leaves early, widened by VF lanes.
    EarlyExit(early_exit::EarlyExitPlan, Plan),
}

/// The exit block's phis read values the loop does not define (LVS3): a
/// remainder adds an arm from the middle block, which has no iteration's value
/// to give, but for the last value of a reduction (`reductions`, the updates)
/// that block computes.
fn exit_phis_are_invariant(
    function: &Function,
    shape: Shape,
    reductions: &[InstId],
) -> bool {
    crate::edges::phis(function, shape.exit)
        .into_iter()
        .all(
            |phi| crate::lcssa::arms(function, phi)
                .into_iter()
                .all(
                    |(value, from)| from != shape.header
                        || match value {
                            Operand::Value(value) => match function.value(value).def {
                                llrm_mir::module::ValueDef::Instruction(def) => {
                                    function.parent(def) != Some(shape.header) || reductions.contains(&def)
                                }
                                _ => true,
                            },
                            _ => true,
                        },
                ),
        )
}

/// `LLVM_DEBUG` of LoopVectorize (D3), on `LLRM_DEBUG=loop-vectorize`: the
/// verdict on the loop.
fn why(
    unit: &passes::Unit,
    outer: &passes::Outer,
    header: BlockId,
    verdict: &str,
) {
    if llrm_support::debug::enabled("loop-vectorize") {
        let owner = unit.id.and_then(|id| (*outer.globals[id.0 as usize].name).clone()).unwrap_or_default();
        let labels = llrm_mir::print::block_labels(unit.function);
        eprintln!("LV: @{owner} %{}: {verdict}", labels[&header]);
    }
}

/// A phi of one incoming value is that value. The planners look for the
/// instruction that makes a value, which such a phi hides (the step of an
/// induction, when rotation could not merge the latch). `blocks` are of
/// innermost loops, so no phi here is an inner loop's LCSSA phi.
///
/// DEVIATE LV-PHI1 (owner x86-m64, exit 2027-03-10, row LV-PHI1): the pin
/// keeps the phi and VPlan reads through it (`simplifyBlends`); our planners
/// read the IR, so it is folded before planning.
fn folded_one_incoming_phis(
    context: &Context,
    function: &mut Function,
    blocks: &[BlockId],
) -> bool {
    let mut folded = false;
    for &block in blocks {
        if function.predecessors(block).len() == 1 {
            folded |= crate::local::fold_single_entry_phi_nodes(context, function, block);
        }
    }
    folded
}

/// `Function::hasOptSize`.
fn has_opt_size(function: &Function) -> bool {
    use llrm_mir::opcode::Attribute;
    function
        .attrs
        .iter()
        .any(
            |attr| matches!(
                attr,
                Attribute::Flag(name) if name == "optsize" || name == "minsize"
            ),
        )
}

#[cfg(test)]
#[path = "loopvectorize_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "loopvectorize_below_tests.rs"]
mod below_tests;
