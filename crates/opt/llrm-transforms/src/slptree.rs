//! `SLPVectorizer`'s tree: a window of consecutive stores, and the loads,
//! arithmetic, casts, compares, selects and `llvm.fmuladd` calls that make
//! their values, become vector code when the cost model says the vectors are
//! cheaper.
//!
//! # How it works
//! `BoUpSLP::buildTree` (l.12052 `buildTreeRec`) starts from the stores' values
//! and goes up the operands, one entry for each bundle of one lane per store:
//! the bundle of loads of consecutive cells, of one binary operation, one cast,
//! one compare, one select, one `fneg`, one `llvm.fmuladd`, or of extracts of
//! the lanes of one vector (that vector is the bundle), each lane written as
//! the bundle's operation where it is another (`slpcompatibility`); a bundle
//! that is none of these (constants, one value in every lane, anything else) is a gather,
//! the vector built from its scalars. A bundle that repeats a lane is made once
//! over the distinct lanes and read through a shuffle (`slpgather`). The
//! operands of a commutative operation are put in the order that makes the
//! bundles alike (`VLOperands::reorder`, [`crate::slplookahead`]).
//! `getTreeCost` (l.19795) adds each entry's vector cost less its scalar ones
//! (`getEntryCost` l.16168) and, for each scalar the tree does not use, the
//! extract of its lane; the tree is taken below the `slp-threshold` of 0.
//! `vectorizeTree` makes each bundle's vector after its last scalar, and the
//! vector store at the last store.
//!
//! DEVIATE SLP1 midend 2027-03-13 (closes with row SLP1, which documents the
//! gaps and the census): the tree has no reordered or reversed loads, no
//! alternate-opcode or gather-of-loads entries. A scalar the tree uses as a
//! gather lane makes a seed, insert or reduction tree not form; in a store tree
//! its lane is read through the extract of its vector, and in a tree of phis
//! the lanes of one bundle are a shuffle of its vector. An external user placed
//! before its bundle's last scalar is moved after the bundle (`slpschedule`),
//! as `BlockScheduling` does.
//!
//! DEVIATE SLP3 midend 2027-03-13 cost +3 Ir matmul O3 x86_64 (e65cec65bb
//! 2026-12-20; re-measure by 2027-01-14) (closes with row SLP3):
//! `slpschedule`'s memory edges are the order of the writes, with no alias
//! analysis (`calculateDependencies`, `isAliased`), and the copyable elements
//! of `buildInstructionsState` (`slpcopyable`) are instruction lanes under an
//! integer operation, fewer than half of a bundle of three or more: an
//! extractelement lane (`e + 0`), a constant or argument lane, and a bundle
//! with half or more copyable lanes (`CheckOperand`, L11290-11330) are a
//! gather, so matmul O3 is 656 against the pin's 653 (`native.py`).
//! `BlockScheduling`'s dependency graph is otherwise not built: a load that
//! stands after one of the window's stores must be one that `BasicAA`,
//! scoped-noalias and TBAA say cannot read its bytes, and nothing else between
//! the first load and the last store may write memory, nor read it after the
//! first store. A load or store between the window's stores that `BasicAA`,
//! scoped-noalias and TBAA say cannot touch their bytes may stay
//! (`StoreSeparation`); a call may not.
//!
//! # Runs
//! Under `slpvectorize`, on a window of stores whose values are not all
//! constants.
//!
//! # Used by
//! `slpvectorize`.
//!
//! # Example
//! Four `fmuladd`s of one scalar and four consecutive loads, plus a constant,
//! stored to four consecutive floats, become one vector chain.
//!
//! ```text
//! 4 x (load c[i]; fmuladd a, c[i], 1.0; fadd 128.5; store out[i])
//!         =>
//! load <4 x float>; fmuladd.v4f32 (splat a, v, splat 1.0)
//! fadd <4 x float>; store <4 x float>
//! ```

use llrm_analysis::memory::{MemRef, Unit as MemUnit};
use llrm_analysis::scev::{Cx, ScalarEvolution};
use llrm_mir::context::{Constant, ConstantKind, Context};
use llrm_mir::dense::{IdMap, IdSet};
use llrm_mir::edit::Position;
use llrm_mir::intrinsics::Intrinsic;
use llrm_mir::loopinfo::Loop;
use llrm_mir::module::{BlockId, Function, InstId, Operand, ValueDef, ValueId};
use llrm_mir::opcode::{BinaryOp, CallInfo, CastOp, Flags, FloatPredicate, IntPredicate, Opcode, Tail};
use llrm_mir::passes::Declared;
use llrm_mir::tti::{
    ArithOp, CastKind, CmpSel, CostKind, LaneOp, MemoryOp, Predicate, Tti, Ty, VectorInstrContext, VectorTy,
};
use llrm_mir::types::{FloatKind, Type, TypeId};
use llrm_support::hash::HashMap;

use crate::slpcompatibility::{commutative, compared, converted, converted_flags};
use crate::slpgather::{self, constant_of};
use crate::slplookahead::{self, Scalars, look_ahead_score};

/// `MaxTreeRecursionDepth`.
const MAX_DEPTH: usize = 12;
/// `-slp-threshold`.
const COST_THRESHOLD: i64 = 0;

/// What a bundle is.
#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Store,
    Load,
    Binary(BinaryOp),
    FMulAdd,
    Cast(CastOp, TypeId),
    ICmp(IntPredicate),
    FCmp(FloatPredicate),
    Select,
    FNeg,
    /// `extractelement` of every lane of one vector, in order: the vector
    /// itself is the bundle.
    Extract(Operand),
    /// The phis of one block, one vector phi: its operands are the incoming
    /// values of every phi, one entry for each incoming block.
    Phi,
    /// The inserts of a chain of `insertelement`s: the root of a tree whose
    /// bundle is the scalars they insert.
    Insert,
    /// The operations of a horizontal reduction: the root of a tree whose
    /// bundle is the reduced values (`HorizontalReduction`, `buildTree(VL,
    /// IgnoreList)`). Its `insts` are the chain's links, which are not
    /// vectorized and whose uses of the values are not external ones.
    Reduction,
    /// A vector built from its scalars.
    Gather,
}

/// One bundle: a scalar in each lane.
struct Entry {
    kind: Kind,
    /// The lane values (a store's is its stored value; `insts` has the store).
    lanes: Vec<Operand>,
    /// The instruction of each lane, where the bundle is vectorized.
    insts: Vec<InstId>,
    /// The entry of each operand, in the order the lanes are read.
    operands: Vec<usize>,
    /// `UserTreeIndex`: the entry this one was made for (none: a root). An
    /// entry of the same scalars reads its vector too, where the pin's has a
    /// gather that costs nothing.
    user: Option<usize>,
    /// The type of one lane (a compare's is `i1`).
    lane_ty: TypeId,
    /// `ReuseShuffleIndices`: `lanes` are the distinct scalars and the entry's
    /// vector reads lane `reuse[i]` of them at `i`. Empty: none repeats.
    reuse: Vec<i32>,
    /// A phi bundle's incoming blocks, in the order of its operands.
    blocks: Vec<BlockId>,
    /// An insert root: where each scalar goes.
    insert: Option<crate::slpinsert::Inserts>,
    /// A gather whose lanes are all lanes of one entry's bundle: that entry,
    /// and the vector is a shuffle of its vector (`isGatherShuffledEntry`).
    source: Option<usize>,
    /// `InstructionsState::isCopyableElement`: the lanes that are not the
    /// bundle's operation; their scalar is not in `insts` and stays.
    copyable: Vec<usize>,
}

/// A bundle's copyable lanes (`InstructionsState::HasCopyables`): the lanes
/// that are not the bundle's operation, and the constant each reads as its
/// second operand.
#[derive(Default)]
struct Copyable {
    lanes: Vec<usize>,
    identity: Option<llrm_mir::context::ConstantId>,
}

impl Entry {
    /// `getVectorFactor`: the lanes the entry's value has, repeats counted.
    fn width(&self) -> usize {
        if self.reuse.is_empty() { self.lanes.len() } else { self.reuse.len() }
    }

    /// The lane of `insts[index]`: a copyable lane has no instruction.
    fn lane_of(
        &self,
        index: usize,
    ) -> usize {
        (0..self.lanes.len()).filter(|lane| !self.copyable.contains(lane)).nth(index).unwrap_or(index)
    }
}

/// A tree that is worth making, ready for [`emit`].
pub(crate) struct Tree {
    entries: Vec<Entry>,
    /// A reduction tree's chain.
    pub(crate) reduction: Option<ReductionInfo>,
    block: BlockId,
    /// The calls of the block that are pure computations (`llvm.fmuladd`).
    pure_calls: std::rc::Rc<IdSet<InstId>>,
    /// The vectors stand where the block's order and what they read allow
    /// (`BlockScheduling`): a root with scalar users that stand before its
    /// last lane.
    reschedule: bool,
    /// The scalars the pin keeps instead of extracting them
    /// (`ExternalUsesAsOriginalScalar`), set when the tree is priced.
    kept: std::cell::RefCell<Vec<InstId>>,
    /// A store tree: the window's memory was proved apart from what stands
    /// among its scalars (`schedulable`), so the order check adds no memory
    /// edge for the tree's own accesses.
    windowed: bool,
}

#[derive(Clone, Copy)]
enum Mode {
    Load,
    Opcode,
    Constant,
    Splat,
}

/// What `getBestOperand` looks ahead with.
struct Ahead<'a> {
    used_lanes: &'a [bool],
    main_alt: &'a [Operand],
}

struct Builder<'a, 'u, 's> {
    scaler: &'a Scaler<'s>,
    tti: &'a dyn Tti,
    unit: &'a MemUnit<'u>,
    function: &'a Function,
    block: BlockId,
    entries: Vec<Entry>,
    /// The entry that makes each scalar instruction.
    made: IdMap<InstId, usize>,
    /// Where each instruction of the block stands.
    position: std::borrow::Cow<'a, IdMap<InstId, usize>>,
    failed: bool,
    /// The caller orders the block by dependence (`slpschedule`), so a gather
    /// of a scalar the tree makes is not a failure.
    ordering: bool,
    /// A gather reads a scalar the tree makes as a vector (an extract feeds
    /// it).
    gathers_made: bool,
    /// The tree's check of the order reads what a gather reads, so a gather
    /// of lanes the tree makes is a shuffle of their entry, not a failure.
    shuffles: bool,
}

pub(crate) fn lane_ty(
    context: &Context,
    ty: TypeId,
) -> Option<Ty> {
    match context.types.get(ty) {
        Type::Int(bits @ (1 | 8 | 16 | 32 | 64)) => Some(Ty::Int(*bits)),
        Type::Float(FloatKind::Float) => Some(Ty::Float),
        Type::Float(FloatKind::Double) => Some(Ty::Double),
        _ => None,
    }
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

fn cast_kind_of(op: CastOp) -> Option<CastKind> {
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
        _ => return None,
    })
}

impl Builder<'_, '_, '_> {
    fn context(&self) -> &Context {
        self.unit.context
    }

    fn inst_of(
        &self,
        operand: Operand,
    ) -> Option<InstId> {
        let Operand::Value(id) = operand else { return None };
        match self.function.value(id).def {
            ValueDef::Instruction(inst) if self.function.parent(inst).is_some() => Some(inst),
            _ => None,
        }
    }

    fn intrinsic(
        &self,
        inst: InstId,
    ) -> Option<Intrinsic> {
        self.scalars().intrinsic(inst)
    }

    /// The entry whose bundle holds every lane, as wide as the gather.
    fn source_of(
        &self,
        lanes: &[Operand],
    ) -> Option<usize> {
        let entry = *self.made.get(&self.inst_of(*lanes.first()?)?)?;
        let source = &self.entries[entry];
        let vector = !matches!(
            source.kind,
            Kind::Gather | Kind::Store | Kind::Insert | Kind::Reduction
        );
        (vector
            && source.reuse.is_empty()
            && source.insts.len() == lanes.len()
            && lanes.iter().all(|lane| self.inst_of(*lane).is_some_and(|inst| self.made.get(&inst) == Some(&entry))))
        .then_some(entry)
    }

    fn gather(
        &mut self,
        lanes: Vec<Operand>,
        lane_ty: TypeId,
    ) -> usize {
        // `isGatherShuffledEntry`: lanes that are all lanes of one entry's
        // bundle are a shuffle of its vector.
        if self.shuffles
            && let Some(source) = self.source_of(&lanes)
        {
            self.entries.push(Entry {
                kind: Kind::Gather,
                lanes,
                insts: Vec::new(),
                operands: Vec::new(),
                user: None,
                lane_ty,
                reuse: Vec::new(),
                blocks: Vec::new(),
                insert: None,
                source: Some(source),
                copyable: Vec::new(),
            });
            return self.entries.len() - 1;
        }
        // A scalar the tree makes as a vector, taken again as a gather lane,
        // would wait on its own bundle (DEVIATE SLP1).
        // (A vector phi stands before everything: its lanes are extracted.)
        if lanes.iter().any(|lane| {
            self.inst_of(*lane)
                .and_then(|inst| self.made.get(&inst))
                .is_some_and(|entry| self.entries[*entry].kind != Kind::Phi)
        }) {
            self.gathers_made = true;
            self.failed |= !self.ordering;
        }
        // `tryToFindDuplicates` for a gather: the distinct lanes and a shuffle
        // that repeats them, where that costs less than inserting every lane.
        let (unique, reuse) = slpgather::unique_lanes(&lanes);
        let (lanes, reuse) = match self.pack_repeats(&lanes, &unique, &reuse, lane_ty, true) {
            Some((true, false)) => (unique, reuse),
            _ => (lanes, Vec::new()),
        };
        self.entries.push(Entry {
            kind: Kind::Gather,
            lanes,
            insts: Vec::new(),
            operands: Vec::new(),
            user: None,
            lane_ty,
            reuse,
            blocks: Vec::new(),
            insert: None,
            source: None,
            copyable: Vec::new(),
        });
        self.entries.len() - 1
    }

    /// `EstimatePackPlusShuffleVsInserts` of the bundle `lanes`, which repeats
    /// a lane: `(PackProfitable, UseOriginal)`. `None`: not priced.
    fn pack_repeats(
        &self,
        lanes: &[Operand],
        unique: &[Operand],
        reuse: &[i32],
        lane_ty: TypeId,
        gather_only: bool,
    ) -> Option<(bool, bool)> {
        if reuse.is_empty() || unique.len() < 2 {
            return Some((false, false));
        }
        let lane = lane_ty_of(self.context(), lane_ty)?;
        let instructions: Vec<InstId> = unique.iter().filter_map(|lane| self.inst_of(*lane)).collect();
        let same = instructions.len() == unique.len()
            && instructions.iter().all(|inst| {
                let (one, first) = (self.function.instruction(*inst), self.function.instruction(instructions[0]));
                std::mem::discriminant(&one.opcode) == std::mem::discriminant(&first.opcode)
                    && one.ty == first.ty
                    && one.operands.len() == first.operands.len()
            });
        let first = same.then(|| self.function.instruction(instructions[0]));
        let state = first.map(|first| matches!(first.opcode, Opcode::Load { .. }));
        // `doesNotNeedToSchedule`: every lane is used outside its block or has
        // no instruction operand.
        let home = same.then(|| self.function.parent(instructions[0])).flatten();
        let outside = |inst: InstId| {
            self.function
                .instruction(inst)
                .result
                .is_some_and(
                    |result| self.function.users(result).iter().all(|used| self.function.parent(used.user) != home),
                )
        };
        let scalar_operands = |inst: InstId| {
            self.function.instruction(inst).operands.iter().all(|operand| self.inst_of(*operand).is_none())
        };
        let require_scheduling = same
            && !(instructions.iter().all(|inst| outside(*inst))
                || instructions.iter().all(|inst| scalar_operands(*inst)));
        let arity = first.map_or(0, |first| match first.opcode {
            Opcode::Binary(_) | Opcode::ICmp(_) | Opcode::FCmp(_) => 2,
            Opcode::Select => 3,
            Opcode::Cast(_) | Opcode::Load { .. } | Opcode::FNeg => 1,
            Opcode::Call(_) => first.operands.len(),
            _ => 0,
        });
        // `HasExtraReshuffle`: the columns, past the first, whose operands
        // repeat; the callee of a call is no constant (`isConstant` leaves out
        // globals), so its column always does.
        let columns_with_repeats = (0..arity)
            .filter(|column| {
                let mut seen: Vec<Operand> = Vec::new();
                lanes
                    .iter()
                    .filter_map(|lane| self.inst_of(*lane))
                    .any(
                        |inst| {
                            let operand = self.function.instruction(inst).operands[*column];
                            let repeats = !constant_of(operand) && seen.contains(&operand);
                            seen.push(operand);
                            repeats
                        },
                    )
            })
            .count()
            + usize::from(first.is_some_and(|first| matches!(first.opcode, Opcode::Call(_))));
        let half_unique_ok = first.is_some_and(|first| matches!(first.opcode, Opcode::Cast(_)));
        let root_operand = !gather_only && self.entries.len() == 1;
        let packing = slpgather::Packing {
            kind: cost_kind(self.function),
            lanes,
            unique,
            reuse,
            state,
            gather_only,
            root_operand,
            require_scheduling,
            columns_with_repeats,
            lane,
            half_unique_ok,
        };
        slpgather::estimate_pack(self.tti, &packing)
    }

    /// Whether `value` is loop invariant in the loop of the bundle's block.
    fn invariant(
        &self,
        value: Operand,
    ) -> bool {
        self.scaler.loop_invariant(self.function, self.block, value)
    }

    fn scalars(&self) -> Scalars<'_, '_> {
        Scalars { function: self.function, unit: self.unit, made: &self.made, tti: self.tti }
    }

    /// `getSameOpcode({a, b})` finds a common or alternate operation.
    fn same_opcode(
        &self,
        a: Operand,
        b: Operand,
    ) -> bool {
        self.scalars().same_opcode(&[a, b]).is_some()
    }

    /// `VLOperands::reorder` of a commutative pair: `pairs[lane]` are the two
    /// operands of each lane; returns them in the order each column best
    /// matches the lane before it.
    fn reorder(
        &self,
        pairs: &[[Operand; 2]],
    ) -> Vec<[Operand; 2]> {
        let lanes = pairs.len();
        let mut data = pairs.to_vec();
        let mut used = vec![[false; 2]; lanes];
        let first = self.best_lane_to_start(&data);
        let mut modes = [Mode::Splat; 2];
        for (index, mode) in modes.iter_mut().enumerate() {
            let operand = data[first][index];
            *mode = if let Some(inst) = self.inst_of(operand) {
                if self.should_broadcast(&data, &mut used, operand, index, first)
                    || !self.can_be_vectorized(&data, &used, inst, first)
                {
                    Mode::Splat
                } else if matches!(self.function.instruction(inst).opcode, Opcode::Load { .. }) {
                    Mode::Load
                } else {
                    Mode::Opcode
                }
            } else if constant_of(operand) {
                Mode::Constant
            } else {
                Mode::Splat
            };
        }
        used.iter_mut().for_each(|flags| *flags = [false; 2]);
        // A perfect or shuffled diamond needs no reordering.
        let unique: Vec<Operand> = {
            let mut seen = Vec::new();
            for pair in &data {
                if !seen.contains(&pair[0]) {
                    seen.push(pair[0]);
                }
            }
            seen
        };
        if data.iter().all(|pair| unique.contains(&pair[1])) && unique.len() != 2 {
            return data;
        }
        let mut scores: HashMap<(usize, usize), i32> = HashMap::default();
        for _pass in 0..2 {
            let mut failed = false;
            used.iter_mut().for_each(|flags| *flags = [false; 2]);
            // The first operation of each column and, once seen, its alternate.
            let mut main_alt = data[first].map(|operand| vec![operand]);
            let mut used_lanes = vec![false; lanes];
            used_lanes[first] = true;
            for distance in 1..lanes {
                for direction in [1i64, -1] {
                    let lane = first as i64 + direction * distance as i64;
                    if lane < 0 || lane >= lanes as i64 {
                        continue;
                    }
                    let (lane, last) = (lane as usize, (lane - direction) as usize);
                    used_lanes[lane] = true;
                    for index in 0..2 {
                        let ahead = Ahead { used_lanes: &used_lanes, main_alt: &main_alt[index] };
                        match self.best_operand(&data, &mut used, &mut scores, &modes, index, lane, last, ahead) {
                            Some(best) => {
                                data[lane].swap(index, best);
                                used[lane].swap(index, best);
                            }
                            None => failed = true,
                        }
                        if main_alt[index].len() != 2
                            && self
                                .scalars()
                                .same_opcode(&[main_alt[index][0], data[lane][index]])
                                .is_some_and(|state| state.alternates())
                        {
                            main_alt[index].push(data[lane][index]);
                        }
                    }
                }
            }
            if !failed {
                break;
            }
        }
        data
    }

    /// `getBestLaneToStartReordering`: the lane whose operands have the
    /// fewest to match, the most common shape of operands breaking a tie.
    fn best_lane_to_start(
        &self,
        data: &[[Operand; 2]],
    ) -> usize {
        // Both operands of a commutative pair share one APO: every lane has
        // the same count of operands free to move.
        let mut same_count = usize::MAX;
        // (hash, votes, lane), in the order they were made.
        let mut votes: Vec<(u64, usize, usize)> = Vec::new();
        for lane in (0..data.len()).rev() {
            let mut majority: Option<InstId> = None;
            let mut count = 0usize;
            let mut hash = 0u64;
            for (index, operand) in data[lane].iter().enumerate() {
                if let Some(inst) = self.inst_of(*operand) {
                    let same = majority.is_some_and(|one| {
                        self.same_opcode(
                            Operand::Value(self.function.instruction(one).result.expect("a value")),
                            *operand,
                        ) && self.function.parent(one) == self.function.parent(inst)
                    });
                    if !same {
                        if count == 0 {
                            count = 1;
                            majority = Some(inst);
                        } else {
                            count -= 1;
                        }
                    } else {
                        count += 1;
                    }
                }
                let id = match self.inst_of(*operand) {
                    Some(inst) => {
                        use std::hash::{Hash, Hasher};
                        let mut hasher = std::collections::hash_map::DefaultHasher::new();
                        format!("{:?}", self.function.instruction(inst).opcode).hash(&mut hasher);
                        hasher.finish() | 4
                    }
                    None if constant_of(*operand) => 1,
                    None => 2,
                };
                hash = hash.wrapping_mul(31).wrapping_add((index as u64 + 1).wrapping_mul(id.wrapping_add(1)));
            }
            if count < same_count {
                same_count = count;
                votes.clear();
                votes.push((hash, 1, lane));
            } else if count == same_count {
                match votes.iter_mut().find(|vote| vote.0 == hash) {
                    Some(vote) => vote.1 += 1,
                    None => votes.push((hash, 1, lane)),
                }
            }
        }
        let mut best = (usize::MAX, 0);
        for (_, count, lane) in votes.iter().rev() {
            if *count < best.0 {
                best = (*count, *lane);
            }
        }
        best.1
    }

    /// `shouldBroadcast`: enough lanes read `operand`, or a constant or a loop
    /// invariant value that can stand where it does not, to fill a vector.
    fn should_broadcast(
        &self,
        data: &[[Operand; 2]],
        used: &mut [[bool; 2]],
        operand: Operand,
        index: usize,
        lane: usize,
    ) -> bool {
        let lanes = data.len();
        if matches!(
            self.inst_of(operand).map(|inst| &self.function.instruction(inst).opcode),
            Some(Opcode::Load { .. })
        ) && lanes == 2
        {
            return false;
        }
        let _ = index;
        let invariant = self.invariant(operand);
        let mut count = 0;
        let found = (0..lanes).filter(|other| *other != lane).all(|other| {
            for slot in 0..2 {
                if used[other][slot] {
                    continue;
                }
                let value = data[other][slot];
                let constant_here = constant_of(data[lane][slot]);
                let candidate = value == operand
                    || (!constant_here
                        && ((lanes > 2 && constant_of(value))
                            || (lanes == 2
                                && !self.same_opcode(operand, data[other][(slot + 1) % 2])
                                && constant_of(value))))
                    || (invariant && !constant_of(value) && !self.same_opcode(operand, value) && self.invariant(value));
                if candidate {
                    used[other][slot] = value == operand;
                    if value == operand {
                        count += 1;
                    }
                    return true;
                }
            }
            false
        });
        used.iter_mut().for_each(|flags| *flags = [false; 2]);
        found && (lanes == 2 || count > 1)
    }

    /// `canBeVectorized`: some other lane has an operand `inst` can share a
    /// vector with.
    fn can_be_vectorized(
        &self,
        data: &[[Operand; 2]],
        used: &[[bool; 2]],
        inst: InstId,
        lane: usize,
    ) -> bool {
        let operand = Operand::Value(self.function.instruction(inst).result.expect("a value"));
        (0..data.len())
            .filter(|other| *other != lane)
            .any(
                |other| (0..2).any(|slot| {
                    let value = data[other][slot];
                    used[other][slot]
                        || self.invariant(value)
                        || (self.same_opcode(operand, value)
                            && self
                                .inst_of(value)
                                .is_some_and(|there| self.function.parent(there) == self.function.parent(inst)))
                }),
            )
    }

    /// `getBestOperand`: which operand of `lane` goes to column `index`, to
    /// match the one `last` has there.
    #[allow(clippy::too_many_arguments)]
    fn best_operand(
        &self,
        data: &[[Operand; 2]],
        used: &mut [[bool; 2]],
        scores: &mut HashMap<(usize, usize), i32>,
        modes: &[Mode; 2],
        index: usize,
        lane: usize,
        last: usize,
        ahead: Ahead<'_>,
    ) -> Option<usize> {
        let previous = data[last][index];
        let mode = modes[index];
        let mut best: Option<usize> = None;
        let mut best_score = *scores.entry((index, lane)).or_insert(0);
        let mut is_used = matches!(mode, Mode::Splat | Mode::Constant | Mode::Load);
        for slot in 0..2 {
            if used[lane][slot] {
                continue;
            }
            let operand = data[lane][slot];
            match mode {
                Mode::Load | Mode::Opcode => {
                    let score = look_ahead_score(
                        &self.scalars(),
                        data,
                        ahead.used_lanes,
                        previous,
                        lane,
                        last,
                        index,
                        slot,
                        ahead.main_alt,
                    );
                    is_used |= score > 0;
                    if score > best_score || (score > 0 && score == best_score && slot == index) {
                        best = Some(slot);
                        best_score = score;
                        scores.insert((index, lane), score);
                    }
                }
                Mode::Constant => {
                    if constant_of(operand) || (best_score == 0 && self.invariant(operand)) {
                        best = Some(slot);
                        if constant_of(operand) {
                            best_score = slplookahead::CONSTANTS;
                            scores.insert((index, lane), slplookahead::CONSTANTS);
                        } else {
                            is_used = false;
                        }
                    }
                }
                Mode::Splat => {
                    if operand == previous || (best_score == 0 && constant_of(operand)) {
                        is_used = operand == previous;
                        if operand == previous {
                            best_score = slplookahead::SPLAT;
                            scores.insert((index, lane), slplookahead::SPLAT);
                        }
                        best = Some(slot);
                    }
                }
            }
        }
        if let Some(slot) = best {
            used[lane][slot] = is_used;
        }
        best
    }

    /// The operand columns of a bundle, the commutative pair put in the order
    /// `VLOperands::reorder` gives.
    fn columns(
        &self,
        insts: &[InstId],
        arity: usize,
        swappable: bool,
        skip: usize,
        copyable: &Copyable,
        kind: &Kind,
    ) -> Vec<Vec<Operand>> {
        let mut columns: Vec<Vec<Operand>> = vec![Vec::new(); arity];
        // `getOperands`: a copyable lane is the value and the operation's
        // identity; another has the operands of the bundle's operation.
        let operands_of = |lane: usize, inst: InstId| -> Vec<Operand> {
            match copyable.identity.filter(|_| copyable.lanes.contains(&lane)) {
                Some(identity) => vec![result_of(self.function, inst), Operand::Constant(identity)],
                None => operands_as(self.context(), self.function, inst, kind),
            }
        };
        let pairs: Option<Vec<[Operand; 2]>> = swappable.then(|| {
            let pairs: Vec<[Operand; 2]> = insts
                .iter()
                .enumerate()
                .map(|(lane, inst)| {
                    let operands = operands_of(lane, *inst);
                    [operands[skip], operands[skip + 1]]
                })
                .collect();
            self.reorder(&pairs)
        });
        for (lane, inst) in insts.iter().enumerate() {
            let operands = &operands_of(lane, *inst);
            for at in 0..arity {
                let operand = match (&pairs, at.checked_sub(skip)) {
                    (Some(pairs), Some(slot @ (0 | 1))) => pairs[lane][slot],
                    _ => operands[at],
                };
                columns[at].push(operand);
            }
        }
        columns
    }

    /// Whether the bundles made so far and the one of `insts` (its copyable
    /// lanes aside) can be ordered in their block (`tryScheduleBundle`).
    fn bundle_schedules(
        &self,
        insts: &[InstId],
        copyable: &Copyable,
    ) -> bool {
        let Some(block) = self.function.parent(insts[0]) else { return false };
        let mut bundles: Vec<(BlockId, Vec<InstId>, Vec<InstId>)> = self
            .entries
            .iter()
            .filter(|entry| !matches!(
                entry.kind,
                Kind::Gather | Kind::Phi | Kind::Insert | Kind::Reduction
            ))
            .filter_map(|entry| Some((self.function.parent(*entry.insts.first()?)?, entry.insts.clone(), Vec::new())))
            .collect();
        let lanes = insts
            .iter()
            .enumerate()
            .filter(|(lane, _)| !copyable.lanes.contains(lane))
            .map(|(_, inst)| *inst)
            .collect();
        bundles.push((block, lanes, Vec::new()));
        bundles_order(self.function, &bundles, &Default::default(), self.ordering)
    }

    /// `buildInstructionsState`'s copyable state (l.11087): where the lanes
    /// are not one operation, the operation most of them are
    /// (`findAndSetMainInstruction`), and the other lanes copyable, as long as
    /// fewer than half the lanes are (`CopyableNum < VL / 2`, l.11257). A
    /// bundle of two lanes and the operand checks past that rule are not
    /// translated: the lanes stay a gather.
    fn copyable_state(
        &self,
        insts: &[InstId],
        reuse: &[i32],
        lane_ty: TypeId,
        uniform: bool,
    ) -> Copyable {
        if uniform || !reuse.is_empty() || insts.len() < 3 {
            return Copyable::default();
        }
        // Two binary operations are `getSameOpcode`'s alternate-opcode state,
        // which the pin keeps where the target has the instruction (l.11118):
        // not translated, the lanes stay a gather.
        let mut binary: Vec<BinaryOp> = Vec::new();
        for inst in insts {
            if let Opcode::Binary(op) = self.function.instruction(*inst).opcode
                && !binary.contains(&op)
            {
                binary.push(op);
            }
        }
        if binary.len() == 2
            && insts.iter().all(|inst| matches!(self.function.instruction(*inst).opcode, Opcode::Binary(_)))
        {
            return Copyable::default();
        }
        // DEVIATE SLP3: an extractelement lane (`e + 0`) is not copyable here:
        // its operand column is a gather of extracts the pin shuffles from one
        // vector, which this tree prices higher (matmul O3 638 -> 666 Ir).
        if insts.iter().any(|inst| self.function.instruction(*inst).opcode == Opcode::ExtractElement) {
            return Copyable::default();
        }
        let lane_insts: Vec<Option<InstId>> = insts.iter().map(|inst| Some(*inst)).collect();
        let Some(main) = crate::slpcopyable::find_main(self.function, &lane_insts) else {
            return Copyable::default();
        };
        let lanes: Vec<usize> = insts
            .iter()
            .enumerate()
            .filter(|(_, inst)| {
                let data = self.function.instruction(**inst);
                !(data.opcode == Opcode::Binary(main) && data.ty == self.function.instruction(insts[0]).ty)
            })
            .map(|(lane, _)| lane)
            .collect();
        let main_ty = insts
            .iter()
            .find_map(
                |inst| {
                    let data = self.function.instruction(*inst);
                    (data.opcode == Opcode::Binary(main)).then_some(data.ty)
                },
            );
        let mixed_types = insts
            .iter()
            .any(|inst| self.function.operand_type(self.context(), result_of(self.function, *inst)) != Some(lane_ty));
        let Some(value) = crate::slpcopyable::identity(main) else { return Copyable::default() };
        if lanes.is_empty()
            || mixed_types
            || main_ty.is_none()
            || !crate::slpcopyable::kept_without_operand_checks(insts.len(), lanes.len())
        {
            return Copyable::default();
        }
        Copyable { lanes, identity: Some(self.context().int(lane_ty, value)) }
    }

    /// `operand` is what the root, the first entry, reads.
    fn set_root_operand(
        &mut self,
        operand: usize,
    ) {
        self.entries[0].operands = vec![operand];
        self.entries[operand].user = Some(0);
    }

    /// The operands of `user`, a bundle for each of `columns`.
    fn build_operands(
        &mut self,
        user: usize,
        columns: Vec<Vec<Operand>>,
        depth: usize,
    ) {
        let mut operands = Vec::with_capacity(columns.len());
        for column in columns {
            let made = self.entries.len();
            let operand = self.build(column, depth);
            if operand >= made {
                self.entries[operand].user = Some(user);
            }
            operands.push(operand);
        }
        self.entries[user].operands = operands;
    }

    /// `buildTreeRec`.
    fn build(
        &mut self,
        lanes: Vec<Operand>,
        depth: usize,
    ) -> usize {
        let lane_ty = self.function.operand_type(self.context(), lanes[0]).expect("a typed lane");
        let first_lane = lanes[0];
        // Constants, and one value in every lane, are gathers (a constant
        // vector costs nothing, `getGatherCost`).
        if depth >= MAX_DEPTH
            || lanes.iter().any(|lane| !matches!(lane, Operand::Value(_) | Operand::Constant(_)))
            || lanes.iter().all(|lane| *lane == first_lane)
            || lanes.iter().all(|lane| constant_of(*lane))
        {
            return self.gather(lanes, lane_ty);
        }
        // The same bundle as one made: its vector is used again.
        if let Some(inst) = self.inst_of(first_lane)
            && self.made.contains_key(&inst)
            && let Some(entry) = self
                .entries
                .iter()
                .position(|entry| entry.kind != Kind::Gather && entry.insts.contains(&inst) && entry.lanes == lanes)
        {
            return entry;
        }
        // A lane that repeats is made once and read through a shuffle, or the
        // bundle keeps its original lanes, repeats included
        // (`tryToFindDuplicates`).
        let (mut unique, mut reuse) = slpgather::unique_lanes(&lanes);
        if !reuse.is_empty() {
            match self.pack_repeats(&lanes, &unique, &reuse, lane_ty, false) {
                Some((true, false)) => {}
                Some((true, true)) => (unique, reuse) = (lanes.clone(), Vec::new()),
                _ => return self.gather(lanes, lane_ty),
            }
        }
        let mut insts = Vec::with_capacity(unique.len());
        for lane in &unique {
            match self.inst_of(*lane) {
                Some(inst) => insts.push(inst),
                None => return self.gather(lanes, lane_ty),
            }
        }
        // `getScalarsVectorizationLegality`: lanes that are all lanes of one
        // entry are a shuffle of its vector ("full overlap"); a bundle that
        // shares some lanes with entries is made, the scalar in each.
        // A phi of a loop that another entry made counts as one of its lanes
        // (`IsPHIWithLoop && isVectorized(V)`, L11715-L11731).
        let phis_in_loop = self.function.instruction(insts[0]).opcode == Opcode::Phi
            && self.function.parent(insts[0]).is_some_and(|block| self.scaler.cx.loops.get_loop_for(block).is_some());
        let overlap = |inst: &InstId, entry: &Entry| {
            entry.insts.contains(inst)
                || (phis_in_loop
                    && self.function.instruction(*inst).opcode == Opcode::Phi
                    && self.made.contains_key(inst))
        };
        if self.entries.iter().any(|entry| {
            entry.kind != Kind::Gather
                && entry.insts.contains(&insts[0])
                && insts.iter().all(|inst| overlap(inst, entry))
        }) {
            return self.gather(lanes, lane_ty);
        }
        // A bundle stands in one block; the tree may span several.
        let home = self.function.parent(insts[0]);
        if insts.iter().any(|inst| self.function.parent(*inst) != home) {
            return self.gather(lanes, lane_ty);
        }
        let same = |one: &llrm_mir::module::Instruction, two: &llrm_mir::module::Instruction| {
            one.ty == two.ty && one.opcode == two.opcode
        };
        if lane_ty_of(self.context(), lane_ty).is_none() {
            return self.gather(lanes, lane_ty);
        }
        // `buildInstructionsState`: the lanes are one operation, some of them
        // written as it, or else the one most of them are, the rest copyable.
        let state = self.scalars().same_opcode(&unique).filter(|state| !state.alternates());
        let copyable = self.copyable_state(&insts, &reuse, lane_ty, state.is_some());
        let main = match copyable.lanes.is_empty() {
            true => state.map_or(insts[0], |state| state.main),
            false => insts[(0..insts.len()).find(|lane| !copyable.lanes.contains(lane)).expect("a main lane")],
        };
        let first = self.function.instruction(main).clone();
        let (kind, arity, swappable, skip) = match &first.opcode {
            Opcode::Load { volatile: false, .. } => (Kind::Load, 0, false, 0),
            Opcode::Binary(op) => (Kind::Binary(*op), 2, commutative(*op), 0),
            Opcode::Phi => (Kind::Phi, 0, false, 0),
            Opcode::Cast(op) => {
                let Some(source) = self.function.operand_type(self.context(), first.operands[0]) else {
                    return self.gather(lanes, lane_ty);
                };
                if cast_kind_of(*op).is_none() {
                    return self.gather(lanes, lane_ty);
                }
                (Kind::Cast(*op, source), 1, false, 0)
            }
            Opcode::ICmp(predicate) => (Kind::ICmp(*predicate), 2, false, 0),
            Opcode::FCmp(predicate) => (Kind::FCmp(*predicate), 2, false, 0),
            Opcode::Select => (Kind::Select, 3, false, 0),
            Opcode::FNeg => (Kind::FNeg, 1, false, 0),
            Opcode::ExtractElement => match self.extracted_vector(&insts, &reuse) {
                Some(source) => (Kind::Extract(source), 0, false, 0),
                None => return self.gather(lanes, lane_ty),
            },
            Opcode::Call(_) if self.intrinsic(insts[0]) == Some(Intrinsic::FMulAdd) => (Kind::FMulAdd, 3, true, 0),
            _ => return self.gather(lanes, lane_ty),
        };
        for (lane, inst) in insts.iter().enumerate() {
            if copyable.lanes.contains(&lane) {
                continue;
            }
            let other = self.function.instruction(*inst);
            let alike = match (&first.opcode, &other.opcode) {
                (Opcode::Load { volatile: false, .. }, Opcode::Load { volatile: false, .. }) => other.ty == first.ty,
                (Opcode::Cast(_), Opcode::Cast(_)) => {
                    same(&first, other)
                        && self.function.operand_type(self.context(), other.operands[0])
                            == self.function.operand_type(self.context(), first.operands[0])
                }
                (Opcode::Call(_), Opcode::Call(_)) => {
                    other.ty == first.ty && self.intrinsic(*inst) == Some(Intrinsic::FMulAdd)
                }
                (Opcode::Binary(_), Opcode::Binary(_)) if state.is_some() => true,
                (Opcode::ICmp(to), Opcode::ICmp(_)) if state.is_some() => {
                    compared(self.context(), self.function, *inst, *to).is_some()
                }
                (Opcode::FCmp(to), Opcode::FCmp(one)) if state.is_some() => one == to || one.swapped() == *to,
                _ => same(&first, other),
            };
            if !alike {
                return self.gather(lanes, lane_ty);
            }
        }
        // Compares: the operands of the bundle are one type.
        if matches!(kind, Kind::ICmp(_) | Kind::FCmp(_)) {
            let operand_ty = self.function.operand_type(self.context(), first.operands[0]);
            if insts.iter().any(|inst| {
                self.function.operand_type(self.context(), self.function.instruction(*inst).operands[0]) != operand_ty
            }) || operand_ty.and_then(|ty| lane_ty_of(self.context(), ty)).is_none()
            {
                return self.gather(lanes, lane_ty);
            }
        }
        if kind == Kind::Load && !self.consecutive(&insts) {
            return self.gather(lanes, lane_ty);
        }
        // `buildTreeRec`, `Instruction::PHI`: the phis come from the same
        // edges; each edge's values are an operand.
        let phi_columns = if kind == Kind::Phi {
            match self.phi_columns(&insts) {
                Some(found) => Some(found),
                None => return self.gather(lanes, lane_ty),
            }
        } else {
            None
        };
        let entry = self.entries.len();
        // `tryScheduleBundle` (`BlockScheduling`): a bundle whose scalars wait
        // on each other, or round a bundle already made, is a gather.
        if self.ordering && !self.bundle_schedules(&insts, &copyable) {
            return self.gather(lanes, lane_ty);
        }
        // A copyable lane's scalar stays: it is no instruction of the bundle.
        let bundle: Vec<InstId> = insts
            .iter()
            .enumerate()
            .filter(|(lane, _)| !copyable.lanes.contains(lane))
            .map(|(_, inst)| *inst)
            .collect();
        self.entries.push(Entry {
            kind,
            lanes: unique,
            insts: bundle.clone(),
            operands: Vec::new(),
            user: None,
            lane_ty,
            reuse,
            blocks: Vec::new(),
            insert: None,
            source: None,
            copyable: copyable.lanes.clone(),
        });
        // The first entry of a scalar makes it (`getTreeEntries(V).front()`).
        for inst in &bundle {
            if !self.made.contains_key(inst) {
                self.made.insert(*inst, entry);
            }
        }
        if let Some((blocks, columns)) = phi_columns {
            self.entries[entry].blocks = blocks;
            self.build_operands(entry, columns, depth + 1);
        } else if arity > 0 {
            let columns = self.columns(&insts, arity, swappable, skip, &copyable, &self.entries[entry].kind);
            self.build_operands(entry, columns, depth + 1);
        }
        entry
    }

    /// `tryToVectorizeSplatGatheredScalars`: the scalars a bundle reads as a
    /// broadcast, of one operation, are roots of their own that nothing reads
    /// but the gathers, which take their lanes by a shuffle of the root.
    fn splat_roots(&mut self) {
        if self.failed {
            return;
        }
        let mut groups: Vec<(String, TypeId, Vec<InstId>)> = Vec::new();
        for at in 0..self.entries.len() {
            let gather = &self.entries[at];
            if gather.kind != Kind::Gather
                || gather.source.is_some()
                || gather.lanes.iter().any(|lane| *lane != gather.lanes[0])
                || !self.entries.iter().any(|user| user.kind != Kind::Gather && user.operands.contains(&at))
            {
                continue;
            }
            let Some(inst) = self.inst_of(gather.lanes[0]) else { continue };
            let data = self.function.instruction(inst);
            if data.result.is_none()
                || self.made.contains_key(&inst)
                || matches!(
                    data.opcode,
                    Opcode::ExtractElement | Opcode::InsertElement | Opcode::ShuffleVector(_)
                )
            {
                continue;
            }
            let key = format!("{:?}", data.opcode);
            match groups.iter_mut().find(|(one, ty, _)| *one == key && *ty == data.ty) {
                Some((_, _, insts)) => {
                    if !insts.contains(&inst) {
                        insts.push(inst);
                    }
                }
                None => groups.push((key, data.ty, vec![inst])),
            }
        }
        for (_, ty, insts) in groups {
            if insts.len() < 2 {
                continue;
            }
            let lanes: Vec<Operand> = insts.iter().map(|inst| result_of(self.function, *inst)).collect();
            let before = self.entries.len();
            let failed = self.failed;
            self.failed = false;
            let root = self.build(lanes, 0);
            llrm_support::debug!(
                "slp",
                "splat group x{}: root {} kind {:?} failed {}",
                insts.len(),
                root,
                self.entries.get(root).map(|e| e.kind.clone()),
                self.failed
            );
            // A root with an entry no one prices is a gather, as the pin's
            // failed root: it would drop the whole tree.
            let unpriced = root >= before && !self.failed && {
                let tree = Tree {
                    entries: std::mem::take(&mut self.entries),
                    block: self.block,
                    pure_calls: Default::default(),
                    reschedule: false,
                    windowed: false,
                    reduction: None,
                    kept: Default::default(),
                };
                let unpriced = (before..tree.entries.len()).any(|at| {
                    tree.entries[at].kind != Kind::Gather
                        && entry_cost(self.unit, self.function, &tree, at, &tree.entries[at], 1, self.tti).is_none()
                });
                self.entries = tree.entries;
                unpriced
            };
            if unpriced || root < before || self.entries[root].kind == Kind::Gather || self.failed {
                // The bundle is no tree: its entries go, no one reads them.
                self.entries.truncate(before);
                let kept: Vec<InstId> =
                    self.made.iter().filter(|(_, entry)| **entry < before).map(|(inst, _)| inst).collect();
                self.made = kept.into_iter().map(|inst| (inst, self.made[&inst])).collect();
            }
            self.failed = failed;
            let _ = ty;
        }
        // A broadcast of a root's scalar reads the root's vector.
        for at in 0..self.entries.len() {
            let gather = &self.entries[at];
            if gather.kind != Kind::Gather
                || gather.source.is_some()
                || gather.lanes.iter().any(|lane| *lane != gather.lanes[0])
            {
                continue;
            }
            let Some(inst) = self.inst_of(gather.lanes[0]) else { continue };
            let Some(&root) = self.made.get(&inst) else { continue };
            let reads = &self.entries[root];
            let orphan = !self.entries.iter().any(|user| user.operands.contains(&root));
            if orphan && reads.kind != Kind::Gather && reads.kind != Kind::Phi {
                self.entries[at].source = Some(root);
            }
        }
    }

    /// The incoming blocks of the first phi and, for each, the value every
    /// phi takes from it; none where the phis differ in their edges.
    fn phi_columns(
        &self,
        phis: &[InstId],
    ) -> Option<(Vec<BlockId>, Vec<Vec<Operand>>)> {
        let arms = |phi: InstId| -> Vec<(Operand, BlockId)> {
            self.function
                .instruction(phi)
                .operands
                .chunks(2)
                .filter_map(|pair| match pair {
                    [value, Operand::Block(from)] => Some((*value, *from)),
                    _ => None,
                })
                .collect()
        };
        let first = arms(phis[0]);
        let blocks: Vec<BlockId> = first.iter().map(|arm| arm.1).collect();
        // One value for each incoming block.
        let mut distinct = blocks.clone();
        distinct.sort_by_key(|block| block.0);
        distinct.dedup();
        if blocks.is_empty() || distinct.len() != blocks.len() {
            return None;
        }
        let mut columns: Vec<Vec<Operand>> = vec![Vec::new(); blocks.len()];
        for phi in phis {
            let taken = arms(*phi);
            if taken.len() != blocks.len() {
                return None;
            }
            for (at, block) in blocks.iter().enumerate() {
                columns[at].push(taken.iter().find(|arm| arm.1 == *block)?.0);
            }
        }
        Some((blocks, columns))
    }

    /// `canReuseExtract`: the `extractelement`s read lane `i` of one vector of
    /// their own count at `i`, in order (DEVIATE SLP1 midend 2027-03-13 (row
    /// SLP1): no other order, no resize, no vector the
    /// tree makes); the vector.
    fn extracted_vector(
        &self,
        insts: &[InstId],
        reuse: &[i32],
    ) -> Option<Operand> {
        if !reuse.is_empty() {
            return None;
        }
        let source = self.function.instruction(insts[0]).operands[0];
        let Operand::Value(_) = source else { return None };
        let in_tree = self.inst_of(source).is_some_and(|inst| self.made.contains_key(&inst));
        let count = match self.context().types.get(self.function.operand_type(self.context(), source)?) {
            Type::Vector { count, .. } => *count as usize,
            _ => return None,
        };
        let in_order = insts
            .iter()
            .enumerate()
            .all(
                |(at, inst)| {
                    let operands = &self.function.instruction(*inst).operands;
                    operands[0] == source
                        && matches!(
                            operands[1],
                            Operand::Constant(index) if matches!(self.context().get(index).kind, ConstantKind::Int(lane) if lane == at as u128)
                        )
                },
            );
        (!in_tree && count == insts.len() && in_order).then_some(source)
    }

    /// The loads read ascending, adjacent cells of one object.
    fn consecutive(
        &self,
        insts: &[InstId],
    ) -> bool {
        let first = self.function.instruction(insts[0]);
        let bytes = match self.context().types.get(first.ty) {
            Type::Int(bits) => u32::from(*bits / 8),
            Type::Float(FloatKind::Float) => 4,
            Type::Float(FloatKind::Double) => 8,
            _ => return false,
        };
        let refs: Vec<MemRef> = insts
            .iter()
            .map(|inst| MemRef::at(self.unit, self.function.instruction(*inst).operands[0], bytes))
            .collect();
        let Some(root) = refs[0].root else { return false };
        refs.iter().all(|one| one.root == Some(root) && one.segment.is_none() && one.base == refs[0].base)
            && refs.windows(2).all(|pair| pair[1].disp == pair[0].disp + i64::from(bytes))
    }
}

/// The width in bits of an integer lane type.
fn lane_bits(
    context: &Context,
    ty: TypeId,
) -> u32 {
    match context.types.get(ty) {
        Type::Int(bits) => u32::from(*bits),
        _ => 64,
    }
}

pub(crate) fn lane_ty_of(
    context: &Context,
    ty: TypeId,
) -> Option<Ty> {
    lane_ty(context, ty)
}

/// Whether `lanes`' instructions (stores, in a window) read as one vector
/// store of a tree that pays: the tree, if it does.
#[allow(clippy::too_many_arguments)]
pub(crate) fn try_window(
    unit: &MemUnit,
    function: &Function,
    block: BlockId,
    stores: &[InstId],
    store_ty: TypeId,
    align: u64,
    position: &IdMap<InstId, usize>,
    tti: &dyn Tti,
    scaler: &Scaler,
) -> Option<Tree> {
    let values: Vec<Operand> = stores.iter().map(|store| function.instruction(*store).operands[0]).collect();
    let mut builder = Builder {
        scaler,
        tti,
        unit,
        function,
        block,
        entries: Vec::new(),
        made: IdMap::new(),
        position: std::borrow::Cow::Borrowed(position),
        failed: false,
        ordering: true,
        gathers_made: false,
        shuffles: false,
    };
    // The root: the stores.
    builder
        .entries
        .push(
            Entry {
                kind: Kind::Store,
                lanes: values.clone(),
                insts: stores.to_vec(),
                operands: Vec::new(),
                user: None,
                lane_ty: store_ty,
                reuse: Vec::new(),
                blocks: Vec::new(),
                insert: None,
                source: None,
                copyable: Vec::new(),
            },
        );
    for store in stores {
        builder.made.insert(*store, 0);
    }
    let child = builder.build(values, 1);
    builder.splat_roots();
    builder.set_root_operand(child);
    // `isFullyVectorizableTinyTree` (SLPVectorizer.cpp L17625-17680): a root
    // of stores over one gather is a tree where `AreVectorizableGathers` holds.
    let gather = &builder.entries[child];
    let fully = gather.kind != Kind::Gather || vectorizable_gather(builder.context(), function, gather, stores.len());
    if builder.failed || builder.entries.len() < 2 || !fully {
        llrm_support::debug!(
            "slp",
            "tree x{}: {} entries, root {:?}{}",
            stores.len(),
            builder.entries.len(),
            builder.entries[child].kind,
            if builder.failed { ", a lane used as a gather" } else { "" }
        );
        return None;
    }
    let mut entries = builder.entries;
    share_gathers(&mut entries);
    let mut tree = Tree {
        entries,
        block,
        pure_calls: Default::default(),
        reschedule: false,
        windowed: true,
        reduction: None,
        kept: Default::default(),
    };
    let made = builder.made;
    let builder_position = builder.position;
    let mut late_users = false;
    if !schedulable(unit, function, &tree, &made, &builder_position, &mut late_users) {
        llrm_support::debug!("slp", "tree: not schedulable");
        return None;
    }
    // A lane read through a gather is read from the vector's extract: the
    // block is ordered by dependence.
    tree.reschedule = late_users || builder.gathers_made;
    if builder.gathers_made && !late_users && !bundles_are_acyclic(function, &tree) {
        llrm_support::debug!("slp", "tree: the bundles wait on each other");
        return None;
    }
    let (tree, cost) = trim_non_profitable(unit, function, tree, align, tti, scaler)?;
    llrm_support::debug!("slp", "tree of {} entries x{}: cost {cost}", tree.entries.len(), stores.len());
    let made = made_of(&tree);
    (cost < -COST_THRESHOLD && !inst_count_vetoes(unit, function, tti, &tree, &made, scaler, cost)).then_some(tree)
}

/// `tryToVectorizeList` for phis: the tree whose root is the vector phi of
/// `phis`, if it pays.
pub(crate) fn try_phis(
    unit: &MemUnit,
    function: &Function,
    block: BlockId,
    phis: &[InstId],
    facts: &BlockFacts,
    tti: &dyn Tti,
    scaler: &Scaler,
) -> Option<Tree> {
    let values: Vec<Operand> = phis.iter().map(|phi| result_of(function, *phi)).collect();
    let mut builder = Builder {
        scaler,
        tti,
        unit,
        function,
        block,
        entries: Vec::new(),
        made: IdMap::new(),
        position: std::borrow::Cow::Borrowed(&facts.position),
        failed: false,
        ordering: false,
        gathers_made: false,
        shuffles: true,
    };
    let root = builder.build(values, 0);
    builder.splat_roots();
    if builder.failed || root != 0 || builder.entries[0].kind != Kind::Phi {
        llrm_support::debug!(
            "slp",
            "phi tree x{}: no tree{}",
            phis.len(),
            if builder.failed { " (a lane gathered)" } else { "" }
        );
        return None;
    }
    let mut entries = builder.entries;
    share_gathers(&mut entries);
    let tree = Tree {
        entries,
        block,
        pure_calls: facts.pure_calls.clone(),
        reschedule: false,
        windowed: false,
        reduction: None,
        kept: Default::default(),
    };
    profitable(unit, function, tree, ListRoot::Phis, tti, scaler)
}

/// The instructions of the function that compute from their operands alone and
/// may stand anywhere those do: the calls of a trivially vectorizable
/// intrinsic, and the divisions whose divisor is a constant that cannot trap
/// (`isSafeToSpeculativelyExecute`).
pub(crate) fn pure_instructions(
    unit: &MemUnit,
    declared: &llrm_mir::passes::Declared,
    function: &Function,
) -> IdSet<InstId> {
    let context = unit.context;
    function
        .layout()
        .iter()
        .flat_map(|block| function.iter_block(*block))
        .filter(|inst| {
            let instruction = function.instruction(*inst);
            match instruction.opcode {
                Opcode::Binary(op @ (BinaryOp::UDiv | BinaryOp::URem | BinaryOp::SDiv | BinaryOp::SRem)) => {
                    let signed = matches!(op, BinaryOp::SDiv | BinaryOp::SRem);
                    let Operand::Constant(divisor) = instruction.operands[1] else { return false };
                    let Some(bits) = context.types.int_bits(instruction.ty) else { return false };
                    match context.get(divisor).kind {
                        ConstantKind::Int(value) => {
                            let ones = if bits >= 128 { u128::MAX } else { (1u128 << bits) - 1 };
                            value & ones != 0 && !(signed && value & ones == ones)
                        }
                        _ => false,
                    }
                }
                // A callee an earlier tree of this run declared is not in the
                // module's globals yet.
                _ => llrm_mir::memory::callee(unit.context, function, *inst)
                    .and_then(|callee| match unit.globals.get(callee.0 as usize) {
                        Some(global) => global.intrinsic(),
                        None => llrm_mir::intrinsics::Intrinsic::named(declared.pending_name(callee)?),
                    })
                    .is_some_and(llrm_analysis::vectorutils::is_trivially_vectorizable),
            }
        })
        .collect()
}

/// `tryToVectorizeList` for the standalone seeds of `vectorizeSeeds`: the tree
/// whose root is the bundle of `seeds` themselves (their users stay scalar and
/// read the lanes), if it pays.
pub(crate) fn try_seeds(
    unit: &MemUnit,
    function: &Function,
    block: BlockId,
    seeds: &[InstId],
    facts: &BlockFacts,
    tti: &dyn Tti,
    scaler: &Scaler,
) -> Option<Tree> {
    let values: Vec<Operand> = seeds.iter().map(|seed| result_of(function, *seed)).collect();
    let mut builder = Builder {
        scaler,
        tti,
        unit,
        function,
        block,
        entries: Vec::new(),
        made: IdMap::new(),
        position: std::borrow::Cow::Borrowed(&facts.position),
        failed: false,
        ordering: false,
        gathers_made: false,
        shuffles: false,
    };
    let root = builder.build(values, 0);
    builder.splat_roots();
    if builder.failed || root != 0 || builder.entries[0].kind == Kind::Gather {
        llrm_support::debug!("slp", "seed tree x{}: no tree", seeds.len());
        return None;
    }
    let mut entries = builder.entries;
    share_gathers(&mut entries);
    let tree = Tree {
        entries,
        block,
        pure_calls: facts.pure_calls.clone(),
        reschedule: true,
        windowed: false,
        reduction: None,
        kept: Default::default(),
    };
    profitable(unit, function, tree, ListRoot::Seeds, tti, scaler)
}

/// `tryToVectorizeList` for the inserts of a buildvector chain: the tree whose
/// root is the inserts (ordered by the element each sets), if it pays.
pub(crate) fn try_inserts(
    unit: &MemUnit,
    function: &Function,
    block: BlockId,
    inserts: &[InstId],
    facts: &BlockFacts,
    tti: &dyn Tti,
    scaler: &Scaler,
) -> Option<Tree> {
    let context = unit.context;
    if !crate::slpinsert::connected(function, inserts) {
        return None;
    }
    let indices: Option<Vec<u32>> =
        inserts.iter().map(|insert| crate::slpinsert::element_index(context, function, *insert)).collect();
    let indices = indices?;
    let first = crate::slpinsert::first_insert(function, inserts);
    let info = crate::slpinsert::Inserts {
        indices,
        elts: crate::slpinsert::elements_of(context, function.instruction(inserts[0]).ty)?,
        base: function.instruction(first).operands[0],
    };
    let values: Vec<Operand> = inserts.iter().map(|insert| function.instruction(*insert).operands[1]).collect();
    let lane_ty = function.operand_type(context, values[0])?;
    let mut builder = Builder {
        scaler,
        tti,
        unit,
        function,
        block,
        entries: Vec::new(),
        made: IdMap::new(),
        position: std::borrow::Cow::Borrowed(&facts.position),
        failed: false,
        ordering: false,
        gathers_made: false,
        shuffles: false,
    };
    builder
        .entries
        .push(
            Entry {
                kind: Kind::Insert,
                lanes: values.clone(),
                insts: inserts.to_vec(),
                operands: Vec::new(),
                user: None,
                lane_ty,
                reuse: Vec::new(),
                blocks: Vec::new(),
                insert: Some(info),
                source: None,
                copyable: Vec::new(),
            },
        );
    for insert in inserts {
        builder.made.insert(*insert, 0);
    }
    let child = builder.build(values, 1);
    builder.splat_roots();
    builder.set_root_operand(child);
    if builder.failed || builder.entries.len() < 2 {
        llrm_support::debug!("slp", "insert tree x{}: no tree", inserts.len());
        return None;
    }
    let mut entries = builder.entries;
    share_gathers(&mut entries);
    let tree = Tree {
        entries,
        block,
        pure_calls: facts.pure_calls.clone(),
        reschedule: false,
        windowed: false,
        reduction: None,
        kept: Default::default(),
    };
    profitable(unit, function, tree, ListRoot::Inserts, tti, scaler)
}

/// `isGatherShuffledEntry`, the whole-vector case: a gather of the scalars a
/// bundle of the tree has, in its order, is that bundle's vector (the bundle
/// may have been made after the gather: the tree is walked depth first, and
/// stops at `MAX_DEPTH`). DEVIATE SLP8 (owner midend, exit 2027-03-31, checked
/// 2026-12-24, card docs/working/deviation-card-m16-unmeasured-2026-12-24.md):
/// a bundle in another order, or only some of whose scalars the gather reads,
/// stays a gather. Reusing a permuted one changed no byte of the C corpus or
/// QB on x86-64 at -O2/-O3 (2026-12-07).
fn share_gathers(entries: &mut Vec<Entry>) {
    let mut redirect: Vec<usize> = (0..entries.len()).collect();
    for at in 0..entries.len() {
        let gather = &entries[at];
        if gather.kind != Kind::Gather
            || !gather.reuse.is_empty()
            || gather.lanes.iter().all(|lane| constant_of(*lane))
            || gather.lanes.iter().all(|lane| *lane == gather.lanes[0])
        {
            continue;
        }
        let same = entries
            .iter()
            .position(
                |one| !matches!(
                    one.kind,
                    Kind::Gather | Kind::Store | Kind::Insert | Kind::Reduction
                )
                    && one.reuse.is_empty()
                    && one.lanes == gather.lanes,
            );
        if let Some(found) = same {
            redirect[at] = found;
        }
    }
    if redirect.iter().enumerate().all(|(at, to)| at == *to) {
        return;
    }
    // The gathers that are shared go; the rest are numbered again.
    let mut renumber: Vec<usize> = vec![0; entries.len()];
    let mut next = 0;
    for at in 0..entries.len() {
        if redirect[at] == at {
            renumber[at] = next;
            next += 1;
        }
    }
    for at in 0..entries.len() {
        if redirect[at] != at {
            renumber[at] = renumber[redirect[at]];
        }
    }
    let keep: Vec<bool> = redirect.iter().enumerate().map(|(at, to)| at == *to).collect();
    compact(entries, &keep, &renumber);
}

/// Drops the entries `keep` refuses and numbers every reference by `renumber`.
/// A shuffled gather whose source is no vector entry any more is a plain one.
fn compact(
    entries: &mut Vec<Entry>,
    keep: &[bool],
    renumber: &[usize],
) {
    let vector: Vec<bool> = entries.iter().zip(keep).map(|(entry, keep)| *keep && entry.kind != Kind::Gather).collect();
    let mut kept = keep.iter();
    entries.retain(|_| *kept.next().expect("one for each entry"));
    for entry in entries.iter_mut() {
        for operand in &mut entry.operands {
            *operand = renumber[*operand];
        }
        entry.source = entry.source.filter(|source| vector[*source]).map(|source| renumber[source]);
        entry.user = entry.user.filter(|user| keep[*user]).map(|user| renumber[user]);
    }
}

/// `isTreeTinyAndNotFullyVectorizable`, the rules for a tree of the shapes this
/// pass makes: a tree of phis and gathers only, one vectorized entry fed by
/// gathers that only repack scalars, and three entries of which two are
/// gathers of a few scalars.
fn tiny_and_not_fully_vectorizable(tree: &Tree) -> bool {
    tiny_entries(&tree.entries)
}

/// [`tiny_and_not_fully_vectorizable`] over the bundles of a tree (a reduction
/// tree's without its chain).
fn tiny_entries(entries: &[Entry]) -> bool {
    let gather = |entry: &Entry| entry.kind == Kind::Gather;
    let splat = |entry: &Entry| entry.lanes.iter().all(|lane| *lane == entry.lanes[0]);
    let constant = |entry: &Entry| entry.lanes.iter().all(|lane| constant_of(*lane));
    let splat_or_constant = |entry: &Entry| splat(entry) || constant(entry);
    // PHI nodes and gathers only: the vector phi costs nothing, the gathers
    // something.
    if entries.iter().all(|entry| gather(entry) || entry.kind == Kind::Phi) {
        return true;
    }
    // No need to vectorize inserts of gathered values.
    if entries[0].kind == Kind::Insert
        && entries.len() == 2
        && gather(&entries[1])
        && (entries[1].width() <= 2 || !(splat(&entries[1]) || constant(&entries[1])))
    {
        return true;
    }
    // The single vectorized node, fed by buildvectors that repack scalars.
    let vectorized = entries.iter().filter(|entry| !gather(entry)).count();
    if vectorized == 1 && entries.iter().all(|entry| !gather(entry) || !splat_or_constant(entry)) {
        return true;
    }
    // Three entries, the last two gathers of up to four scalars.
    entries.len() == 3
        && entries[1..]
            .iter()
            .all(|entry| gather(entry) && entry.width() <= 4 && !entry.lanes.iter().all(|lane| constant_of(*lane)))
}

/// A horizontal reduction's chain (`HorizontalReduction`): the operation, its
/// links (`ReductionOps`, the root first) and the values left out of the vector
/// reduction, combined with its result as `op.rdx`.
#[derive(Clone)]
pub(crate) struct ReductionInfo {
    pub(crate) op: BinaryOp,
    pub(crate) links: Vec<InstId>,
    pub(crate) leftovers: Vec<Operand>,
}

/// `tryToReduce`'s tree for the window `values` of a chain: `buildTree(VL,
/// IgnoreList)`, then `calculateTreeCostAndTrimNonProfitable`, then the
/// reduction's own cost (`getReductionCost`); the tree if the total is below
/// the `slp-threshold`.
pub(crate) fn try_reduction(
    unit: &MemUnit,
    function: &Function,
    block: BlockId,
    info: &ReductionInfo,
    values: &[Operand],
    facts: &BlockFacts,
    tti: &dyn Tti,
    scaler: &Scaler,
) -> Option<Tree> {
    let root = info.links[0];
    let mut builder = Builder {
        scaler,
        tti,
        unit,
        function,
        block,
        entries: Vec::new(),
        made: IdMap::new(),
        position: std::borrow::Cow::Borrowed(&facts.position),
        failed: false,
        ordering: false,
        gathers_made: false,
        shuffles: false,
    };
    // The root: the chain, whose uses of the values are not external ones.
    builder
        .entries
        .push(
            Entry {
                kind: Kind::Reduction,
                lanes: values.to_vec(),
                insts: info.links.clone(),
                operands: Vec::new(),
                user: None,
                lane_ty: function.instruction(root).ty,
                reuse: Vec::new(),
                blocks: Vec::new(),
                insert: None,
                source: None,
                copyable: Vec::new(),
            },
        );
    for link in &info.links {
        builder.made.insert(*link, 0);
    }
    let child = builder.build(values.to_vec(), 1);
    builder.splat_roots();
    builder.set_root_operand(child);
    if builder.failed || builder.entries.len() < 2 || builder.entries[child].kind == Kind::Gather {
        llrm_support::debug!(
            "slp",
            "reduction tree x{}: {} entries{}",
            values.len(),
            builder.entries.len(),
            if builder.failed { ", a lane used as a gather" } else { "" }
        );
        return None;
    }
    let mut entries = builder.entries;
    share_gathers(&mut entries);
    if tiny_entries(&entries[1..]) {
        llrm_support::debug!("slp", "reduction tree x{}: tiny", values.len());
        return None;
    }
    let tree = Tree {
        entries,
        block,
        pure_calls: std::rc::Rc::new(facts.divides.clone()),
        reschedule: false,
        windowed: false,
        reduction: Some(info.clone()),
        kept: Default::default(),
    };
    let (tree, total) = trim_non_profitable(unit, function, tree, 0, tti, scaler)?;
    // Scheduling is of the tree that stays: the trimmed subtrees are scalars.
    if !schedulable_phis(function, &tree) {
        llrm_support::debug!("slp", "reduction tree x{}: not schedulable", values.len());
        return None;
    }
    llrm_support::debug!("slp", "reduction tree of {} entries x{}: cost {total}", tree.entries.len() - 1, values.len());
    (total < -COST_THRESHOLD).then_some(tree)
}

/// `tree` with the chain's leftovers set (the window is known only once the
/// tree is made).
pub(crate) fn with_reduction(
    mut tree: Tree,
    info: ReductionInfo,
) -> Tree {
    tree.reduction = Some(info);
    tree
}

/// The entries that make up the tree, by the instructions they stand for.
fn made_of(tree: &Tree) -> IdMap<InstId, usize> {
    let mut made = IdMap::new();
    for (at, entry) in tree.entries.iter().enumerate() {
        if entry.kind != Kind::Gather {
            for inst in &entry.insts {
                if !made.contains_key(inst) {
                    made.insert(*inst, at);
                }
            }
        }
    }
    made
}

/// What the list `tryToVectorizeList` is given is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ListRoot {
    Phis,
    Inserts,
    Seeds,
}

impl ListRoot {
    /// Whether a subtree that costs more than its gather is dropped, or the
    /// tree pays as a whole.
    ///
    /// DEVIATE SLP-TRIM-SEEDS (owner x86-m16, exit 2027-03-31): the pin trims
    /// every list. Measured 2026-12-25, trimming the seeds too: x86-64 -Os
    /// +54 B (fpbench and nbody_single, 27 B each); no other object of the C
    /// corpus on eight targets changes size.
    fn trims(self) -> bool {
        self != Self::Seeds
    }
}

/// The end of `tryToVectorizeList`: the tree under `root`, trimmed where such a
/// tree is, if it can be scheduled and pays.
fn profitable(
    unit: &MemUnit,
    function: &Function,
    tree: Tree,
    root: ListRoot,
    tti: &dyn Tti,
    scaler: &Scaler,
) -> Option<Tree> {
    let lanes = tree.entries[0].lanes.len();
    if tiny_and_not_fully_vectorizable(&tree) {
        llrm_support::debug!("slp", "{root:?} tree x{lanes}: tiny");
        return None;
    }
    if !schedulable_phis(function, &tree) {
        llrm_support::debug!("slp", "{root:?} tree x{lanes}: not schedulable");
        return None;
    }
    let (tree, made, cost) = if root.trims() {
        let (tree, cost) = trim_non_profitable(unit, function, tree, 0, tti, scaler)?;
        let made = made_of(&tree);
        (tree, made, cost)
    } else {
        let made = made_of(&tree);
        let cost = cost_of(unit, function, &tree, &made, 0, tti, scaler)?;
        (tree, made, cost)
    };
    llrm_support::debug!("slp", "{root:?} tree of {} entries x{lanes}: cost {cost}", tree.entries.len());
    (cost < -COST_THRESHOLD && !inst_count_vetoes(unit, function, tti, &tree, &made, scaler, cost)).then_some(tree)
}

/// The entries made under each entry, itself not counted.
fn subtrees(entries: &[Entry]) -> Vec<Vec<usize>> {
    let mut under = vec![Vec::new(); entries.len()];
    for (at, entry) in entries.iter().enumerate() {
        let mut user = entry.user;
        while let Some(one) = user {
            under[one].push(at);
            user = entries[one].user;
        }
    }
    under
}

/// The `deleted` entries that one left as a vector reads: it was not the one
/// they were made for. The pin's reader has a gather of those scalars, so the
/// entry stays as one.
fn still_read(
    entries: &[Entry],
    deleted: &[bool],
    gather_of: &[Option<i64>],
) -> Vec<usize> {
    let vector = |at: usize| !deleted[at] && gather_of[at].is_none();
    let mut read: Vec<usize> =
        (0..entries.len()).filter(|at| vector(*at)).flat_map(|at| entries[at].operands.iter().copied()).collect();
    read.retain(|at| deleted[*at]);
    read.sort_unstable();
    read.dedup();
    read
}

/// `calculateTreeCostAndTrimNonProfitable`: the subtree under an entry whose
/// cost, with the extracts of its lanes, is more than the buildvector of the
/// entry's own scalars is dropped for that gather (DEVIATE SLP-RDX2: no
/// splat subtrees, gathered loads, `MinBWs` or combined nodes). The trimmed
/// tree is kept when it costs less than the restored one, or the same when a
/// subtree cost as much as its gather. The tree and its cost, the reduction's
/// included.
fn trim_non_profitable(
    unit: &MemUnit,
    function: &Function,
    tree: Tree,
    store_align: u64,
    tti: &dyn Tti,
    scaler: &Scaler,
) -> Option<(Tree, i64)> {
    let made = made_of(&tree);
    let costs = entry_costs(unit, function, &tree, &made, store_align, tti, scaler)?;
    let n = tree.entries.len();
    let subtrees = subtrees(&tree.entries);
    let own = |at: usize| costs[at].0 + costs[at].1;
    let total = |at: usize| own(at) + subtrees[at].iter().map(|child| own(*child)).sum::<i64>();
    // `calculateTreeCostAndTrimNonProfitable`'s early exit: nothing to trim
    // when the tree already pays.
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by_key(|at| std::cmp::Reverse((total(*at), *at)));
    let gather_price = |at: usize| -> Option<i64> {
        let entry = &tree.entries[at];
        let lane = lane_ty_of(unit.context, entry.lane_ty)?;
        let price = slpgather::gather_cost(tti, cost_kind(function), lane, &entry.lanes, &entry.reuse)?;
        Some(price * entry_scale(function, &tree, at, scaler) as i64)
    };
    let mut gather_of: Vec<Option<i64>> = vec![None; n];
    let mut deleted = vec![false; n];
    let mut prefer_trimmed = false;
    for at in order {
        if total(at) <= 0 {
            break;
        }
        let entry = &tree.entries[at];
        // The root of the pin's tree (its entry 0) is never trimmed: for a
        // reduction it is the bundle of the reduced values, here under ours.
        if entry.kind == Kind::Gather
            || at == 0
            || (tree.reduction.is_some() && at == tree.entries[0].operands[0])
            || deleted[at]
            || gather_of[at].is_some()
        {
            continue;
        }
        // The costs of the subtrees already turned into gathers stand in for
        // their own.
        let mut subtree_total = total(at);
        for child in &subtrees[at] {
            if let Some(gather) = gather_of[*child] {
                subtree_total -= total(*child);
                subtree_total += gather;
            }
        }
        if subtree_total < 0 || subtree_total < entry.lanes.len() as i64 {
            continue;
        }
        let gather = gather_price(at)?;
        // Non-power-of-2 entries may have inflated costs: a margin of 1.
        let margin =
            i64::from(subtrees[at].iter().chain([&at]).any(|one| !tree.entries[*one].lanes.len().is_power_of_two()));
        if subtree_total > gather + margin {
            prefer_trimmed |= subtree_total == gather;
            llrm_support::debug!("slp", "trim #{at}: subtree {subtree_total} against its gather {gather}");
            gather_of[at] = Some(gather);
            for child in &subtrees[at] {
                deleted[*child] = true;
                gather_of[*child] = None;
            }
        }
    }
    for at in still_read(&tree.entries, &deleted, &gather_of) {
        deleted[at] = false;
        gather_of[at] = Some(if tree.entries[at].kind == Kind::Gather { own(at) } else { gather_price(at)? });
    }
    let trimmed_cost: i64 = (0..n)
        .filter(|at| !deleted[*at])
        .map(|at| match gather_of[at] {
            Some(gather) => gather,
            None => own(at),
        })
        .sum();
    let restored_cost: i64 = (0..n).map(own).sum();
    let reverted = gather_of.iter().all(Option::is_none)
        || trimmed_cost > restored_cost
        || (!prefer_trimmed && trimmed_cost == restored_cost);
    if reverted {
        return Some((tree, restored_cost));
    }
    // The trimmed tree: the gathers in place of their subtrees, the rest
    // renumbered.
    let mut entries = tree.entries;
    for (at, gather) in gather_of.iter().enumerate() {
        if gather.is_some() {
            let entry = &mut entries[at];
            entry.kind = Kind::Gather;
            entry.insts = Vec::new();
            entry.operands = Vec::new();
        }
    }
    let renumber: Vec<usize> = {
        let mut next = 0;
        (0..n)
            .map(|at| {
                let now = next;
                if !deleted[at] {
                    next += 1;
                }
                now
            })
            .collect()
    };
    let keep: Vec<bool> = deleted.iter().map(|deleted| !deleted).collect();
    compact(&mut entries, &keep, &renumber);
    let tree = Tree {
        entries,
        block: tree.block,
        pure_calls: tree.pure_calls,
        reschedule: tree.reschedule,
        windowed: tree.windowed,
        reduction: tree.reduction,
        kept: Default::default(),
    };
    let made = made_of(&tree);
    let total = cost_of(unit, function, &tree, &made, store_align, tti, scaler)?;
    Some((tree, total))
}

/// DEVIATE SLP6 (owner midend, exit 2027-03-31): the scalars of a tree of phis
/// stand as vectors where the last of each bundle is (`BlockScheduling` would
/// move them, and any scalar between): no bundle stores or calls, a bundle of
/// loads has no write among them (no alias analysis), and no lane depends on
/// another of its bundle. The bundles of each block are scheduled in that
/// block, as `BlocksSchedules` keeps one region per block. Exit: the
/// alias-analysis edges of `calculateDependencies` (`slpschedule`).
fn schedulable_phis(
    function: &Function,
    tree: &Tree,
) -> bool {
    for entry in &tree.entries {
        if matches!(entry.kind, Kind::Gather) {
            continue;
        }
        if !matches!(
            entry.kind,
            Kind::Phi
                | Kind::Insert
                | Kind::Reduction
                | Kind::Load
                | Kind::Binary(_)
                | Kind::FMulAdd
                | Kind::Cast(..)
                | Kind::ICmp(_)
                | Kind::FCmp(_)
                | Kind::Select
                | Kind::FNeg
                | Kind::Extract(_)
        ) {
            llrm_support::debug!("slp", "phi tree: a {:?} bundle", entry.kind);
            return false;
        }
    }
    bundles_are_acyclic(function, tree)
}

/// The bundles are one instruction each: they must not wait on each other.
fn bundles_are_acyclic(
    function: &Function,
    tree: &Tree,
) -> bool {
    let mut bundles: Vec<(BlockId, Vec<InstId>, Vec<InstId>)> = Vec::new();
    for entry in &tree.entries {
        if matches!(
            entry.kind,
            Kind::Gather | Kind::Phi | Kind::Insert | Kind::Reduction
        ) {
            continue;
        }
        let gathered = entry
            .operands
            .iter()
            .filter(|child| tree.entries[**child].kind == Kind::Gather)
            .flat_map(|child| tree.entries[*child].lanes.iter())
            .filter_map(|lane| match lane {
                Operand::Value(value) => match function.value(*value).def {
                    ValueDef::Instruction(def) => Some(def),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        let Some(block) = function.parent(entry.insts[0]) else { return false };
        if entry.insts.iter().any(|inst| function.parent(*inst) != Some(block)) {
            llrm_support::debug!("slp", "phi tree: a bundle in two blocks");
            return false;
        }
        bundles.push((block, entry.insts.clone(), gathered));
    }
    if !bundles_order(function, &bundles, &*tree.pure_calls, tree.windowed) {
        llrm_support::debug!("slp", "phi tree: the bundles wait on each other");
        return false;
    }
    true
}

/// Whether `bundles` (a block, the scalars of the bundle, what it reads
/// through a gather), each one instruction, can be ordered in their blocks.
fn bundles_order(
    function: &Function,
    bundles: &[(BlockId, Vec<InstId>, Vec<InstId>)],
    pure_calls: &IdSet<InstId>,
    lanes_apart: bool,
) -> bool {
    let mut blocks: Vec<BlockId> = bundles.iter().map(|(block, ..)| *block).collect();
    blocks.sort_by_key(|one| one.0);
    blocks.dedup();
    blocks
        .into_iter()
        .all(
            |block| {
                let here: Vec<(Vec<InstId>, Vec<InstId>)> = bundles
                    .iter()
                    .filter(|(one, ..)| *one == block)
                    .map(|(_, lanes, gathered)| (lanes.clone(), gathered.clone()))
                    .collect();
                crate::slpschedule::acyclic(function, block, &here, pure_calls, lanes_apart)
            },
        )
}

/// The memory dependence `BlockScheduling` finds between a window's stores and
/// an instruction standing among them (`calculateDependencies`, `BatchAA`):
/// the vector store stands at the last of the stores, so a load or store that
/// cannot alias any of them may stay where it is.
pub(crate) struct StoreSeparation<'a> {
    unit: &'a MemUnit<'a>,
    stores: Vec<llrm_analysis::aa::MemoryLocation>,
    aa: llrm_analysis::aggregate::AggregateAA<'a>,
}

impl<'a> StoreSeparation<'a> {
    pub(crate) fn new(
        unit: &'a MemUnit<'a>,
        stores: impl Iterator<Item = InstId>,
    ) -> Self {
        let mut aa = llrm_analysis::aggregate::AggregateAA::new();
        aa.add_aa_result(llrm_analysis::basicaa::BasicAA::new(unit));
        aa.add_aa_result(llrm_analysis::scopednoaliasaa::ScopedNoAliasAA::new(unit));
        aa.add_aa_result(llrm_analysis::typebasedaa::TypeBasedAA::new(unit));
        let stores = stores.filter_map(|store| llrm_analysis::aa::MemoryLocation::get(unit, store)).collect();
        Self { unit, stores, aa }
    }

    /// Whether `inst` is a plain load or store that touches none of the stores'
    /// bytes. A call, a volatile or atomic access, and a store whose place is
    /// unknown are dependences.
    pub(crate) fn clear(
        &mut self,
        function: &Function,
        inst: InstId,
    ) -> bool {
        let plain = match function.instruction(inst).opcode {
            Opcode::Load { volatile, .. } | Opcode::Store { volatile, .. } => !volatile,
            _ => false,
        };
        let Some(here) = llrm_analysis::aa::MemoryLocation::get(self.unit, inst).filter(|_| plain) else {
            return false;
        };
        let mut batch = llrm_analysis::aa::BatchAAResults::new(&mut self.aa);
        self.stores.iter().all(|store| batch.is_no_alias(&here, store))
    }
}

/// DEVIATE SLP3: see the module header. The scalars of the tree can stand as
/// vectors where the last of each bundle is.
fn schedulable(
    unit: &MemUnit,
    function: &Function,
    tree: &Tree,
    made: &IdMap<InstId, usize>,
    position: &IdMap<InstId, usize>,
    late_users: &mut bool,
) -> bool {
    let at = |inst: &InstId| position[inst];
    let root = &tree.entries[0];
    let seed = function.parent(root.insts[0]).expect("a placed store");
    let (first_store, last_store) =
        (root.insts.iter().map(at).min().expect("stores"), root.insts.iter().map(at).max().expect("stores"));
    // A call of an intrinsic that computes each lane from its arguments
    // (`isTriviallyVectorizable`) touches no memory.
    let pure_call = |inst: InstId| {
        llrm_mir::memory::callee(unit.context, function, inst)
            .and_then(|callee| unit.globals.get(callee.0 as usize)?.intrinsic())
            .is_some_and(llrm_analysis::vectorutils::is_trivially_vectorizable)
    };
    let touches = |inst: InstId| match function.instruction(inst).opcode {
        Opcode::Call(_) => !pure_call(inst),
        Opcode::Store { .. } | Opcode::Invoke(_) | Opcode::Atomic(_) | Opcode::VaArg | Opcode::Load { .. } => true,
        _ => false,
    };
    // The stores move to the last: nothing else between them touches their
    // bytes.
    let mut separation = StoreSeparation::new(unit, root.insts.iter().copied());
    for (order, inst) in function.iter_block(seed).enumerate() {
        if order > first_store
            && order < last_store
            && !made.contains_key(&inst)
            && touches(inst)
            && !separation.clear(function, inst)
        {
            llrm_support::debug!("slp", "tree: {:?} stands between the stores", function.instruction(inst).opcode);
            return false;
        }
    }
    for entry in &tree.entries {
        if matches!(entry.kind, Kind::Gather | Kind::Store) {
            continue;
        }
        let block = function.parent(entry.insts[0]).expect("a placed bundle");
        let (first, last) =
            (entry.insts.iter().map(at).min().expect("a bundle"), entry.insts.iter().map(at).max().expect("a bundle"));
        if entry.kind == Kind::Load {
            // The loads move to the first, before every store of the window: a
            // load that stands after a store it may read the bytes of would
            // read the old ones (`BlockScheduling`'s memory dependence,
            // `BatchAA`).
            if block == seed && last > first_store {
                for load in entry.insts.iter().filter(|load| at(load) > first_store) {
                    let mut earlier =
                        StoreSeparation::new(unit, root.insts.iter().copied().filter(|store| at(store) < at(load)));
                    if !earlier.clear(function, *load) {
                        llrm_support::debug!("slp", "tree: a load stands after a store it may read");
                        return false;
                    }
                }
            }
            for (order, inst) in function.iter_block(block).enumerate() {
                let writes = match function.instruction(inst).opcode {
                    Opcode::Call(_) => !pure_call(inst),
                    Opcode::Store { .. } | Opcode::Invoke(_) | Opcode::Atomic(_) | Opcode::VaArg => true,
                    _ => false,
                };
                if order > first && order < last && !made.contains_key(&inst) && writes {
                    // The loads move to the first: a plain store that touches
                    // none of the loads after it may stay (`BlockScheduling`'s
                    // memory dependence, `BatchAA`).
                    let apart = matches!(function.instruction(inst).opcode, Opcode::Store { .. }) && {
                        let mut separation = StoreSeparation::new(unit, std::iter::once(inst));
                        entry
                            .insts
                            .iter()
                            .filter(|load| at(load) > position[&inst])
                            .all(|load| separation.clear(function, *load))
                    };
                    if !apart {
                        llrm_support::debug!("slp", "tree: a write stands among the loads");
                        return false;
                    }
                }
            }
        }
        // A user outside the tree stands after its bundle's last scalar.
        for inst in &entry.insts {
            let Some(result) = function.instruction(*inst).result else { continue };
            for used in function.users(result).iter() {
                if made.contains_key(&used.user) {
                    continue;
                }
                match function.parent(used.user) {
                    Some(user_block) if user_block == block => {
                        if matches!(function.instruction(used.user).opcode, Opcode::Phi) {
                            llrm_support::debug!("slp", "tree: a phi reads its bundle");
                            return false;
                        }
                        // `BlockScheduling` moves the user after the bundle:
                        // checked below, done by `reschedule`.
                        *late_users |= position[&used.user] <= last;
                    }
                    Some(_) => {}
                    None => return false,
                }
            }
        }
    }
    !*late_users || bundles_are_acyclic(function, tree)
}

/// `getScaleToLoopIterations`: how often an entry's cost is paid
/// (`-slp-cost-loop-trip-count` 2). DEVIATE SLP4 arm64 2027-01-14 (closes when
/// class row SLP lands; re-measure by 2027-01-07, owner arm64):
/// `getLoopEstimatedTripCount` (profile weights) is not read; a loop without a
/// constant trip count counts 2.
pub(crate) struct Scaler<'a> {
    se: std::cell::RefCell<&'a mut ScalarEvolution>,
    cx: &'a Cx<'a>,
}

const LOOP_TRIP_COUNT: u64 = 2;

impl<'a> Scaler<'a> {
    pub(crate) fn new(
        se: &'a mut ScalarEvolution,
        cx: &'a Cx<'a>,
    ) -> Self {
        Self { se: std::cell::RefCell::new(se), cx }
    }

    /// `getLoopTripCount`.
    fn trip_count(
        &self,
        function: &Function,
        one: &Loop<'_>,
    ) -> u64 {
        let counted = u64::from(self.se.borrow_mut().get_small_constant_trip_count(self.cx, one.get_header()));
        match counted {
            0 => LOOP_TRIP_COUNT,
            count if one.get_exiting_block(function).is_none() => count.min(LOOP_TRIP_COUNT),
            count => count,
        }
    }

    /// `getLoopNestScale`: the trip counts of the loop and those around it.
    fn nest_scale(
        &self,
        function: &Function,
        innermost: Option<Loop<'_>>,
    ) -> u64 {
        let mut scale = 1u64;
        let mut at = innermost;
        while let Some(one) = at {
            scale = scale.saturating_mul(self.trip_count(function, &one).max(1));
            at = one.get_parent_loop();
        }
        scale
    }

    /// Whether `value` is loop invariant in the innermost loop of `block`.
    fn loop_invariant(
        &self,
        function: &Function,
        block: BlockId,
        value: Operand,
    ) -> bool {
        self.cx.loops.get_loop_for(block).is_some_and(|one| one.is_loop_invariant(function, value))
    }

    /// The scale of an instruction standing in `block`: the nest of the
    /// innermost loop around it.
    fn block_scale(
        &self,
        function: &Function,
        block: BlockId,
    ) -> u64 {
        self.nest_scale(function, self.cx.loops.get_loop_for(block))
    }

    /// The scale of what `scalars` make at `block`: the innermost loop around
    /// it in which one of them varies (`findInnermostNonInvariantLoop`).
    fn scale_at(
        &self,
        function: &Function,
        block: BlockId,
        scalars: &[Operand],
    ) -> u64 {
        let mut at = self.cx.loops.get_loop_for(block);
        while let Some(one) = at {
            if scalars.iter().any(|scalar| !one.is_loop_invariant(function, *scalar)) {
                break;
            }
            at = one.get_parent_loop();
        }
        self.nest_scale(function, at)
    }
}

/// `getScaleToLoopIterations(TE)`: a bundle's cost by the block it stands in; a
/// gather by the block of the bundle that reads it.
fn entry_scale(
    function: &Function,
    tree: &Tree,
    at: usize,
    scaler: &Scaler,
) -> u64 {
    let entry = &tree.entries[at];
    match entry.kind {
        Kind::Gather => {
            // The bundle that reads it, past gathers.
            let mut user = tree.entries.iter().position(|one| one.operands.contains(&at));
            while let Some(found) = user {
                if tree.entries[found].kind != Kind::Gather {
                    let block = function.parent(tree.entries[found].insts[0]).expect("a placed bundle");
                    return scaler.scale_at(function, block, &entry.lanes);
                }
                user = tree.entries.iter().position(|one| one.operands.contains(&found));
            }
            1
        }
        // The scalars are instructions of the block: not invariant in the
        // innermost loop around it, whose nest is the scale.
        Kind::Store | Kind::Reduction => {
            let block = function.parent(entry.insts[0]).expect("a placed store");
            scaler.block_scale(function, block)
        }
        // `findInnermostNonInvariantLoop` over the inserts themselves: they
        // stand in the loop.
        Kind::Insert => {
            let block = function.parent(entry.insts[0]).expect("a placed insert");
            let inserts: Vec<Operand> = entry.insts.iter().map(|insert| result_of(function, *insert)).collect();
            scaler.scale_at(function, block, &inserts)
        }
        _ => {
            let block = function.parent(entry.insts[0]).expect("a placed bundle");
            scaler.scale_at(function, block, &entry.lanes)
        }
    }
}

/// `getTreeCost`: the entries' vector costs less their scalars', and the
/// extracts of the lanes used outside. `None`: a price the target lacks.
/// `getSLPCostKind`: code size at `optsize`, else reciprocal throughput.
pub(crate) fn cost_kind(function: &Function) -> CostKind {
    if function.optimizes_for_size() { CostKind::CodeSize } else { CostKind::RecipThroughput }
}

/// `getTreeCost`'s `SLPInstCountCheck`: a tree of two lanes whose vector code
/// has more instructions than its scalars (each counted as often as its loop
/// runs) is rejected, the cost model being blind to shuffles and extracts. A
/// tree with a poor-throughput operation (`fdiv`, `sdiv`:
/// `bypassesInstCountCheck`) stands where it is profitable.
///
/// DEVIATE SLP-INSTCOUNT (owner anyisa, exit 2027-03-31, checked 2026-12-24,
/// card docs/working/deviation-card-m16-unmeasured-2026-12-24.md): no
/// fused-multiply-add, min/max or non-vectorizable call adjustments of the
/// scalar count, no reversed-gather or copyable counts, and no trim of the
/// subtrees the pin drops to fit the budget.
fn is_divide_op(op: BinaryOp) -> bool {
    matches!(
        op,
        BinaryOp::FDiv | BinaryOp::FRem | BinaryOp::SDiv | BinaryOp::UDiv | BinaryOp::SRem | BinaryOp::URem
    )
}

fn inst_count_vetoes(
    unit: &MemUnit,
    function: &Function,
    tti: &dyn Tti,
    tree: &Tree,
    made: &IdMap<InstId, usize>,
    scaler: &Scaler,
    cost: i64,
) -> bool {
    let root = &tree.entries[0];
    if cost_kind(function) == CostKind::CodeSize || root.width() != 2 {
        return false;
    }
    let in_loop = root
        .insts
        .first()
        .is_some_and(|inst| function.parent(*inst).is_some_and(|block| scaler.block_scale(function, block) > 1));
    // `isPoorThroughputOp`: a scalar costing `TCC_Expensive` or more whose two
    // lanes cost less than two scalars (an `fdiv`, and `fmuladd` at 4 and 4).
    let poor_throughput = |entry: &Entry| -> bool {
        let ops: Vec<ArithOp> = match entry.kind {
            Kind::Binary(op) => vec![arith_of(op)],
            Kind::FMulAdd if tti.fused_multiply_add() => vec![ArithOp::FMul],
            Kind::FMulAdd => vec![ArithOp::FMul, ArithOp::FAdd],
            _ => return false,
        };
        let Some(lane) = lane_ty_of(unit.context, entry.lane_ty) else { return false };
        let kind = cost_kind(function);
        let (mut one, mut two) = (0i64, 0i64);
        for op in ops {
            let scalar = tti.arithmetic_cost(op, lane, kind, Default::default(), Default::default());
            let wide = tti.vector_arithmetic_cost(op, VectorTy { lane, count: 2 }, kind);
            match (scalar.valid, wide) {
                (true, Some(wide)) if wide.valid => {
                    one += scalar.value;
                    two += wide.value;
                }
                _ => return false,
            }
        }
        one >= 4 && two < 2 * one
    };
    let (mut scalar, mut vector) = (0u64, 0u64);
    let mut sources: Vec<(Operand, u64)> = Vec::new();
    let mut extracted: Vec<InstId> = Vec::new();
    // A scalar kept beside the vector reads its operands: an external use.
    let kept = tree.kept.borrow().clone();
    let mut poor = false;
    for (at, entry) in tree.entries.iter().enumerate() {
        let scale = entry_scale(function, tree, at, scaler);
        if in_loop && scale <= 1 {
            continue;
        }
        if entry.kind == Kind::Gather {
            let extract_of = |lane: &Operand| match lane {
                Operand::Value(value) => match function.value(*value).def {
                    llrm_mir::module::ValueDef::Instruction(def)
                        if function.instruction(def).opcode == Opcode::ExtractElement =>
                    {
                        Some(function.instruction(def).operands[0])
                    }
                    _ => None,
                },
                _ => None,
            };
            let extracts = entry.lanes.iter().filter(|lane| extract_of(lane).is_some()).count() as u64;
            scalar += extracts * scale;
            let constant = |lane: &Operand| !matches!(lane, Operand::Value(_));
            if entry.lanes.iter().all(|lane| constant(lane) || extract_of(lane).is_some()) {
                for source in entry.lanes.iter().filter_map(extract_of) {
                    match sources.iter_mut().find(|(one, _)| *one == source) {
                        Some((_, seen)) => *seen = (*seen).max(scale),
                        None => sources.push((source, scale)),
                    }
                }
            } else if !entry.source.is_some_and(|source| {
                let source = &tree.entries[source];
                source.lanes.len() == entry.lanes.len() && entry.lanes.iter().all(|lane| source.lanes.contains(lane))
            }) {
                vector += entry.lanes.iter().filter(|lane| !constant(lane)).count() as u64 * scale;
            }
            continue;
        }
        let mut count = 0u64;
        for inst in &entry.insts {
            count += 1 + u64::from(matches!(
                function.instruction(*inst).opcode,
                Opcode::Binary(op) if is_divide_op(op)
            ));
        }
        poor |= poor_throughput(entry);
        scalar += count * scale;
        if !matches!(entry.kind, Kind::Insert | Kind::Extract(_)) {
            vector += (1 + u64::from(!entry.reuse.is_empty())) * scale;
        }
        if !matches!(entry.kind, Kind::Store | Kind::Insert | Kind::Reduction) {
            for inst in &entry.insts {
                let Some(result) = function.instruction(*inst).result else { continue };
                let read_outside = function
                    .users(result)
                    .iter()
                    .any(
                        |used| (!made.contains_key(&used.user) || kept.contains(&used.user))
                            && function.instruction(used.user).opcode != Opcode::InsertElement,
                    );
                if read_outside && !extracted.contains(inst) {
                    extracted.push(*inst);
                }
            }
        }
    }
    vector += sources.iter().map(|(_, scale)| *scale).sum::<u64>() + extracted.len() as u64;
    llrm_support::debug!("slp", "inst count check: vector={vector} scalar={scalar}");
    vector > scalar && !(cost < 0 && poor)
}

thread_local! {
    /// `AnalyzedScalars` of the function being vectorized.
    static ANALYZED: std::cell::RefCell<llrm_mir::dense::IdSet<InstId>> = Default::default();
}

/// A new function: no scalar is analyzed yet.
pub(crate) fn forget_analyzed() {
    ANALYZED.with(|set| set.borrow_mut().clear());
}

/// `isAnalyzedScalar`: `inst` was in a narrow node of a tree that was priced.
pub(crate) fn is_analyzed(inst: InstId) -> bool {
    ANALYZED.with(|set| set.borrow().contains(&inst))
}

/// `getTreeCost`: the tree is priced, so its minimal vector nodes are analyzed,
/// whatever the verdict (SLPVectorizer.cpp L18885); the once-used seeds do not
/// retry them. An insert-rooted tree registers none.
fn mark_analyzed(tree: &Tree) {
    if tree.entries.first().is_some_and(|root| root.kind == Kind::Insert) {
        return;
    }
    ANALYZED.with(|set| {
        let mut set = set.borrow_mut();
        for entry in tree.entries.iter().filter(|entry| entry.kind != Kind::Gather && entry.insts.len() <= 2) {
            set.extend(entry.insts.iter().copied());
        }
    });
}

fn cost_of(
    unit: &MemUnit,
    function: &Function,
    tree: &Tree,
    made: &IdMap<InstId, usize>,
    store_align: u64,
    tti: &dyn Tti,
    scaler: &Scaler,
) -> Option<i64> {
    mark_analyzed(tree);
    let costs = entry_costs(unit, function, tree, made, store_align, tti, scaler)?;
    Some(costs.iter().map(|(priced, extracts)| priced + extracts).sum())
}

/// Each entry's cost (the vector less the scalars, by the entry's scale) and
/// the extracts of its lanes some user outside the tree reads.
fn entry_costs(
    unit: &MemUnit,
    function: &Function,
    tree: &Tree,
    made: &IdMap<InstId, usize>,
    store_align: u64,
    tti: &dyn Tti,
    scaler: &Scaler,
) -> Option<Vec<(i64, i64)>> {
    let kind = cost_kind(function);
    let context = unit.context;
    let mut costs: Vec<(i64, i64)> = Vec::with_capacity(tree.entries.len());
    // `ValueToExtUses` (SLPVectorizer.cpp L20134-20143): the scalars of the
    // tree some user outside it reads, a phi in their loop not counted.
    let phi_in_loop = |user: InstId, inst: InstId| {
        if function.instruction(user).opcode != Opcode::Phi {
            return false;
        }
        let (Some(phi_block), Some(block)) = (function.parent(user), function.parent(inst)) else { return false };
        scaler
            .cx
            .loops
            .get_loop_for(phi_block)
            .is_some_and(|one| phi_block == block || scaler.cx.loops.get_loop_for(block).is_some_and(|l| l == one))
    };
    tree.kept.borrow_mut().clear();
    let mut ext_uses: IdSet<InstId> = IdSet::default();
    for entry in &tree.entries {
        if matches!(
            entry.kind,
            Kind::Gather | Kind::Store | Kind::Insert | Kind::Reduction
        ) {
            continue;
        }
        for inst in &entry.insts {
            let Some(result) = function.instruction(*inst).result else { continue };
            if function
                .users(result)
                .iter()
                .any(|used| !made.contains_key(&used.user) && !phi_in_loop(used.user, *inst))
            {
                ext_uses.insert(*inst);
            }
        }
    }
    for (at, entry) in tree.entries.iter().enumerate() {
        let mut kept: Vec<InstId> = Vec::new();
        let Some(priced) = entry_cost(unit, function, tree, at, entry, store_align, tti) else {
            llrm_support::debug!("slp", "entry {:?} x{}: not priced", entry.kind, entry.lanes.len());
            return None;
        };
        let scale = entry_scale(function, tree, at, scaler) as i64;
        llrm_support::debug!(
            "slp",
            "  #{at} {:?} x{} w{} reuse{:?} ops{:?}: {priced} * {scale}",
            entry.kind,
            entry.lanes.len(),
            entry.width(),
            entry.reuse,
            entry.operands
        );
        let at_entry = at;
        let mut here = (priced * scale, 0i64);
        // The lanes some user outside the tree reads are extracted.
        if !matches!(
            entry.kind,
            Kind::Gather | Kind::Store | Kind::Insert | Kind::Reduction
        ) {
            let lane = lane_ty_of(context, entry.lane_ty)?;
            let vector = VectorTy { lane, count: entry.width() as u32 };
            for (index, inst) in entry.insts.iter().enumerate() {
                let index = entry.lane_of(index);
                let Some(result) = function.instruction(*inst).result else { continue };
                // The first user outside fixes the scale
                // (`ExtractCostCalculated`).
                // A gather reads the scalar of a vector phi through an extract.
                let gathered = tree.entries.iter().any(|one| {
                    one.kind == Kind::Gather && one.source.is_none() && one.lanes.contains(&Operand::Value(result))
                });
                let outside = function.users(result).iter().find(|used| !made.contains_key(&used.user));
                let place = match outside {
                    Some(used) => Some(function.parent(used.user)?),
                    None => gathered.then_some(tree.block),
                };
                if let Some(block) = place {
                    // DEVIATE SLP1 midend 2027-03-13 (row SLP1): the extract
                    // of an extract (the
                    // pin keeps the scalar when it costs less) is not made.
                    if matches!(entry.kind, Kind::Extract(_)) {
                        return None;
                    }
                    // `findLaneForValue`: the first place the lane is read.
                    let at = entry.reuse.iter().position(|&lane| lane == index as i32).unwrap_or(index);
                    let extract = tti.vector_instr_cost(
                        LaneOp::Extract,
                        vector,
                        Some(at as u32),
                        false,
                        VectorInstrContext::None,
                        kind,
                    )?;
                    let scale = scaler.scale_at(function, block, &[Operand::Value(result)]);
                    let mut extract_cost = extract.valid.then_some(extract.value)?;
                    // "Leave the scalar instructions as is if they are cheaper
                    // than extracts" (SLPVectorizer.cpp L20125-20250).
                    if (at_entry != 0 || entry.kind == Kind::Load) && !gathered {
                        let operand_is_scalar = |operand: &Operand| match operand {
                            Operand::Value(value) => match function.value(*value).def {
                                ValueDef::Instruction(def) if made.contains_key(&def) => ext_uses.contains(&def),
                                _ => true,
                            },
                            _ => true,
                        };
                        let scalar_cost = if function.instruction(*inst).opcode == Opcode::Phi {
                            Some(0)
                        } else {
                            let cost = llrm_mir::instructioncost::instruction_cost(
                                tti,
                                unit.context,
                                unit.layout,
                                unit.globals,
                                function,
                                *inst,
                                kind,
                            );
                            cost.valid.then_some(cost.value)
                        };
                        if let Some(scalar_cost) = scalar_cost
                            && function.instruction(*inst).operands.iter().all(operand_is_scalar)
                        {
                            let mut keep = scalar_cost <= extract_cost;
                            if keep && scalar_cost != 0 && extract_cost - scalar_cost <= 1 {
                                let uses = entry.insts.iter().filter(|one| ext_uses.contains(one)).count()
                                    - kept.len().min(entry.insts.iter().filter(|one| ext_uses.contains(one)).count());
                                keep = uses <= 1 || !uses.is_power_of_two();
                            }
                            if keep {
                                extract_cost = scalar_cost;
                                tree.kept.borrow_mut().push(*inst);
                                if !outside.is_some_and(|used| phi_in_loop(used.user, *inst)) {
                                    kept.push(*inst);
                                }
                            }
                        }
                    }
                    here.1 += extract_cost * scale as i64;
                }
            }
        }
        costs.push(here);
    }
    Some(costs)
}

/// The lane of its source entry's bundle that each lane of a shuffled gather
/// reads.
fn source_mask(
    function: &Function,
    tree: &Tree,
    entry: &Entry,
) -> Vec<i32> {
    let source = &tree.entries[entry.source.expect("a shuffled gather")];
    let place = |lane: &Operand| {
        source
            .insts
            .iter()
            .position(|inst| function.instruction(*inst).result.map(Operand::Value) == Some(*lane))
            .expect("a lane of the source bundle") as i32
    };
    if entry.reuse.is_empty() {
        entry.lanes.iter().map(place).collect()
    } else {
        entry.reuse.iter().map(|at| place(&entry.lanes[*at as usize])).collect()
    }
}

/// `getEntryCost`: the vector of `entry` less its scalars.
/// The scalar cast of one lane, priced with its instruction as the pin does
/// (`getCastInstrCost(.., VL0)`).
fn scalar_cast_cost(
    tti: &dyn Tti,
    function: &Function,
    inst: InstId,
    cast: llrm_mir::tti::CastKind,
    lane: Ty,
    from: Ty,
    kind: CostKind,
) -> Option<i64> {
    // A `sext` or `zext` of a load is the extending load, free where the
    // target has it (`BasicTTIImplBase::getCastInstrCost`, L1298).
    let instruction = function.instruction(inst);
    if let Some(&Operand::Value(source)) = instruction.operands.first()
        && let llrm_mir::module::ValueDef::Instruction(def) = function.value(source).def
        && matches!(function.instruction(def).opcode, Opcode::Load { .. })
        && tti.ext_load_free(cast, lane, from)
    {
        return Some(0);
    }
    let cost = tti.cast_cost(cast, lane, from, kind);
    cost.valid.then_some(cost.value)
}

fn entry_cost(
    unit: &MemUnit,
    function: &Function,
    tree: &Tree,
    at: usize,
    entry: &Entry,
    store_align: u64,
    tti: &dyn Tti,
) -> Option<i64> {
    let kind = cost_kind(function);
    let context = unit.context;
    {
        let lane = lane_ty_of(context, entry.lane_ty)?;
        let count = entry.lanes.len() as u32;
        let vector = VectorTy { lane, count };
        // `getEntryCost`'s `UsedScalars`: a scalar in several entries saves
        // its cost in the first only.
        let counted: Vec<InstId> = entry
            .insts
            .iter()
            .copied()
            .filter(|inst| {
                !tree.entries[..at].iter().any(|before| before.kind != Kind::Gather && before.insts.contains(inst))
            })
            .collect();
        let n = counted.len() as i64;
        let valid = |cost: llrm_mir::tti::Cost| cost.valid.then_some(cost.value);
        let entry_cost = match &entry.kind {
            Kind::Store => {
                let wide = valid(tti.vector_memory_op_cost(MemoryOp::Store, vector, store_align, kind)?)?;
                wide - n * valid(tti.memory_op_cost(MemoryOp::Store, lane, kind, false))?
            }
            Kind::Load => {
                let align = match function.instruction(entry.insts[0]).opcode {
                    Opcode::Load { align, .. } => align.unwrap_or(1),
                    _ => 1,
                };
                let wide = valid(tti.vector_memory_op_cost(MemoryOp::Load, vector, align, kind)?)?;
                wide - n * valid(tti.memory_op_cost(MemoryOp::Load, lane, kind, false))?
            }
            Kind::Binary(op) => {
                // `getEntryCost`'s `Op2Info`: the second operands of the lanes
                // as constants, and as powers of two where every one is.
                let second = |inst: InstId| {
                    let [_, operand] = converted(context, function, inst, *op);
                    let Operand::Constant(constant) = operand else { return None };
                    let ConstantKind::Int(value) = context.get(constant).kind else { return None };
                    let bits = lane_bits(context, entry.lane_ty);
                    Some(llrm_mir::tti::OperandInfo::constant(value as i128, bits))
                };
                // A copyable lane's second operand is the operation's identity.
                let identity = crate::slpcopyable::identity(*op)
                    .map(|value| llrm_mir::tti::OperandInfo::constant(value, lane_bits(context, entry.lane_ty)));
                let lanes: Option<Vec<_>> = (0..entry.lanes.len())
                    .map(|lane| match entry.copyable.contains(&lane) {
                        true => identity,
                        false => second(entry.insts[lane - entry.copyable.iter().filter(|c| **c < lane).count()]),
                    })
                    .collect();
                let vector_second = match lanes {
                    Some(lanes) => llrm_mir::tti::OperandInfo {
                        constant: true,
                        power_of_two: lanes.iter().all(|one| one.power_of_two),
                        negated_power_of_two: lanes.iter().all(|one| one.negated_power_of_two),
                        non_uniform: lanes.iter().any(|one| one.value != lanes[0].value),
                        value: None,
                    },
                    None => llrm_mir::tti::OperandInfo::ANY,
                };
                let wide = valid(tti.vector_arithmetic_cost_op2(arith_of(*op), vector, vector_second, kind)?)?;
                let mut scalars = 0;
                for &inst in &counted {
                    let second = second(inst).unwrap_or(llrm_mir::tti::OperandInfo::ANY);
                    scalars += valid(tti.arithmetic_cost(arith_of(*op), lane, kind, Default::default(), second))?;
                }
                wide - scalars
            }
            // `getIntrinsicInstrCost` of `fmuladd`: an `fmul` where `FMA` is
            // legal (AArch64), else its `fmul` and its `fadd` (BasicTTIImpl.h).
            Kind::FMulAdd => {
                let mut cost = 0;
                let ops: &[ArithOp] =
                    if tti.fused_multiply_add() { &[ArithOp::FMul] } else { &[ArithOp::FMul, ArithOp::FAdd] };
                for &op in ops {
                    let wide = valid(tti.vector_arithmetic_cost(op, vector, kind)?)?;
                    cost +=
                        wide - n * valid(tti.arithmetic_cost(op, lane, kind, Default::default(), Default::default()))?;
                }
                cost
            }
            Kind::Cast(op, source) => {
                let cast = cast_kind_of(*op)?;
                let from = lane_ty_of(context, *source)?;
                let wide = valid(tti.vector_cast_cost(cast, vector, VectorTy { lane: from, count }, kind)?)?;
                let mut scalars = 0;
                for &inst in &counted {
                    scalars += scalar_cast_cost(tti, function, inst, cast, lane, from, kind)?;
                }
                wide - scalars
            }
            Kind::ICmp(_) | Kind::FCmp(_) => {
                let (op, predicate) = match entry.kind {
                    Kind::ICmp(predicate) => (CmpSel::ICmp, Predicate::Int(predicate)),
                    Kind::FCmp(predicate) => (CmpSel::FCmp, Predicate::Float(predicate)),
                    _ => unreachable!(),
                };
                // A compare's lane type is its operands'.
                let operand = function.operand_type(context, function.instruction(entry.insts[0]).operands[0])?;
                let operand = lane_ty_of(context, operand)?;
                let wide =
                    valid(tti.vector_cmp_sel_cost(op, VectorTy { lane: operand, count }, Some(predicate), kind)?)?;
                wide - n * valid(tti.cmp_sel_cost_for(op, operand, kind, Some(predicate)))?
            }
            Kind::Select => {
                let predicate = predicate_of(function, tree, entry);
                let wide = valid(tti.vector_cmp_sel_cost(CmpSel::Select, vector, predicate, kind)?)?;
                wide - n * valid(tti.cmp_sel_cost(CmpSel::Select, lane, kind))?
            }
            Kind::FNeg => {
                let wide = valid(tti.vector_arithmetic_cost(ArithOp::FNeg, vector, kind)?)?;
                wide - n * valid(tti.arithmetic_cost(
                    ArithOp::FNeg,
                    lane,
                    kind,
                    Default::default(),
                    Default::default(),
                ))?
            }
            // The vector is the source's: what the scalar extracts cost is
            // saved.
            Kind::Extract(_) => {
                let mut extracts = 0;
                for index in 0..count {
                    extracts += valid(tti.vector_instr_cost(
                        LaneOp::Extract,
                        vector,
                        Some(index),
                        false,
                        VectorInstrContext::None,
                        kind,
                    )?)?;
                }
                -extracts
            }
            Kind::Gather if entry.source.is_some() => {
                let mask = source_mask(function, tree, entry);
                let source = &tree.entries[entry.source.expect("a source")];
                if source.width() == entry.width() {
                    slpgather::shuffle_cost(tti, kind, vector, &mask)?
                } else {
                    // A lane of a wider vector, repeated: a broadcast.
                    let wide = VectorTy { lane, count: entry.width() as u32 };
                    slpgather::shuffle_cost(tti, kind, wide, &vec![0; entry.width()])?
                }
            }
            // An `ExtractElement` entry of one or two vectors: the shuffle that
            // reads their lanes, less the extracts it replaces
            // (`getEntryCost`, `Instruction::ExtractElement`).
            Kind::Gather if extracts_of_vectors(context, function, entry).is_some() => {
                let (first, second, mask) = extracts_of_vectors(context, function, entry)?;
                let source = function.operand_type(context, first)?;
                let Type::Vector { count: width, .. } = context.types.get(source) else { return None };
                let wide = VectorTy { lane, count: *width };
                let shuffle = if second.is_some() {
                    valid(tti.shuffle_cost(llrm_mir::tti::ShuffleKind::PermuteTwoSrc, wide, &mask, kind)?)?
                } else {
                    slpgather::shuffle_cost(tti, kind, wide, &mask)?
                };
                let mut extracts = 0;
                for index in mask.iter().map(|lane| lane % *width as i32) {
                    extracts += valid(tti.vector_instr_cost(
                        LaneOp::Extract,
                        wide,
                        Some(index as u32),
                        false,
                        VectorInstrContext::None,
                        kind,
                    )?)?;
                }
                shuffle - extracts
            }
            Kind::Gather => slpgather::gather_cost(tti, kind, lane, &entry.lanes, &entry.reuse)?,
            // `getEntryCost`, `Instruction::PHI`: the vector phi costs what the
            // scalar ones did.
            Kind::Phi => 0,
            Kind::Insert => crate::slpinsert::cost(context, function, tti, &entry.insts, entry.insert.as_ref()?)?,
            Kind::Reduction => crate::slpreduction::tree_reduction_cost(
                tti,
                kind,
                tree.reduction.as_ref()?.op,
                lane,
                entry.lanes.len(),
            )?,
        };
        // The lanes that repeat are read through a shuffle of the bundle.
        let reuse_cost = match entry.kind {
            Kind::Gather | Kind::Store | Kind::Insert | Kind::Reduction => 0,
            _ => slpgather::shuffle_cost(tti, kind, VectorTy { lane, count: entry.width() as u32 }, &entry.reuse)?,
        };
        let entry_cost = entry_cost + reuse_cost;
        llrm_support::debug!("slp", "entry {:?} x{}: {}", entry.kind, count, entry_cost);
        Some(entry_cost)
    }
}

/// The predicate of the compare that feeds the lanes of a select.
fn predicate_of(
    function: &Function,
    tree: &Tree,
    entry: &Entry,
) -> Option<Predicate> {
    let condition = &tree.entries[entry.operands[0]];
    match condition.kind {
        Kind::ICmp(predicate) => Some(Predicate::Int(predicate)),
        Kind::FCmp(predicate) => Some(Predicate::Float(predicate)),
        _ => {
            let _ = function;
            None
        }
    }
}

/// Where the next vector made for an anchor goes: after the last one made for
/// it, so a gather stands before the bundle that reads it.
#[derive(Default)]
struct Placer {
    cursor: IdMap<InstId, InstId>,
}

impl Placer {
    fn after(
        &mut self,
        function: &mut Function,
        anchor: InstId,
        made: InstId,
    ) {
        let at = self.cursor.get(&anchor).copied().unwrap_or(anchor);
        function.insert(made, Position::After(at)).expect("the anchor's block");
        self.cursor.insert(anchor, made);
    }

    fn put(
        &mut self,
        function: &mut Function,
        place: Where,
        made: InstId,
    ) {
        match place {
            Where::After(anchor) => self.after(function, anchor, made),
            // Before the block's terminator: the ones made earlier stand
            // before the ones made later.
            Where::End(terminator) => function.insert(made, Position::Before(terminator)).expect("a block's end"),
        }
    }
}

/// Where a gather is built: after an instruction, or at the end of a block.
#[derive(Clone, Copy)]
enum Where {
    After(InstId),
    End(InstId),
}

impl Where {
    fn inst(self) -> InstId {
        match self {
            Where::After(inst) | Where::End(inst) => inst,
        }
    }
}

/// The scalar of `entry` that stands last.
fn last_scalar(
    entry: &Entry,
    position: &IdMap<InstId, usize>,
) -> InstId {
    *entry.insts.iter().max_by_key(|inst| position[*inst]).expect("a bundle")
}

/// Where the gather `at` is built: right before the first bundle that reads
/// it. An entry trimmed to a gather can have several, in more than one block:
/// then the first in the block of its lanes, which comes before the others, or
/// the end of that block.
fn gather_place(
    function: &Function,
    tree: &Tree,
    at: usize,
    position: &IdMap<InstId, usize>,
) -> Where {
    let mut places: Vec<Where> = Vec::new();
    for user in tree.entries.iter().filter(|one| one.operands.contains(&at)) {
        if user.kind == Kind::Phi {
            // A phi's operand is made at the end of its edge's block.
            let edges = user.operands.iter().zip(&user.blocks).filter(|(one, _)| **one == at);
            places.extend(edges.map(|(_, block)| Where::End(function.terminator(*block).expect("a terminated block"))));
        } else {
            // A user's vector stands after its last scalar: the gather stands
            // there too, before the user, after every lane it reads.
            places.push(Where::After(last_scalar(user, position)));
        }
    }
    let block = |place: &Where| function.parent(place.inst()).expect("a placed reader");
    if places.iter().any(|place| block(place) != block(&places[0])) {
        let mut homes = tree
            .entries[at]
            .lanes
            .iter()
            .filter_map(
                |lane| match lane {
                    Operand::Value(value) => match function.value(*value).def {
                        ValueDef::Instruction(inst) => function.parent(inst),
                        _ => None,
                    },
                    _ => None,
                },
            );
        let home = homes.next().expect("a trimmed bundle's lanes are instructions");
        assert!(homes.all(|block| block == home), "a bundle's lanes, the copyable ones too, stand in one block");
        places.retain(|place| block(place) == home);
        places.push(Where::End(function.terminator(home).expect("a terminated block")));
    }
    places.into_iter().min_by_key(|place| position[&place.inst()]).expect("a user")
}

/// The last phi of `block`: where the instructions that read the vector phis
/// begin.
fn last_phi(
    function: &Function,
    block: BlockId,
) -> InstId {
    function
        .iter_block(block)
        .take_while(|inst| function.instruction(*inst).opcode == Opcode::Phi)
        .last()
        .expect("a block with a phi")
}

/// What the attempts at one block read of a function that does not change
/// between them: where each instruction stands, the instructions that may stand
/// anywhere their operands do, and the divides among them. `BlockScheduling`
/// keeps a block's data across the bundles it tries; an attempt that made no
/// tree leaves the function as it was, so these stand until one is emitted.
pub(crate) struct BlockFacts {
    pub(crate) position: std::rc::Rc<IdMap<InstId, usize>>,
    pub(crate) pure_calls: std::rc::Rc<IdSet<InstId>>,
    pub(crate) divides: IdSet<InstId>,
}

impl BlockFacts {
    pub(crate) fn of(
        unit: &MemUnit,
        declared: &llrm_mir::passes::Declared,
        function: &Function,
        block: BlockId,
    ) -> Self {
        Self {
            position: standing(function, 0, || positions(function)),
            pure_calls: standing(function, declared.declared_count(), || pure_instructions(unit, declared, function)),
            divides: crate::slpschedule::safe_divides(unit.context, function, block),
        }
    }
}

type Standing = (llrm_mir::module::Mark, usize, std::rc::Rc<dyn std::any::Any>);

thread_local! {
    /// The function-wide facts of the last function asked, by kind.
    static STANDING: std::cell::RefCell<Vec<(std::any::TypeId, Standing)>> = const { std::cell::RefCell::new(Vec::new()) };
    static STANDING_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// `build`'s result for `function` as it stands now (its change mark and the
/// names declared so far), made once for every block that asks: each block's
/// facts rebuilt every instruction of the function, so a function of many
/// blocks paid blocks x instructions.
pub(crate) fn standing<T: 'static>(
    function: &Function,
    declared: usize,
    build: impl FnOnce() -> T,
) -> std::rc::Rc<T> {
    let (mark, kind) = (function.mark(), std::any::TypeId::of::<T>());
    let held = STANDING.with(|held| {
        held.borrow()
            .iter()
            .find(|(what, (at, count, _))| *what == kind && *at == mark && *count == declared)
            .map(|(_, (.., value))| value.clone())
    });
    if let Some(value) = held {
        return value.downcast::<T>().expect("the type asked");
    }
    STANDING_BUILDS.with(|c| c.set(c.get() + 1));
    let made = std::rc::Rc::new(build());
    STANDING.with(|held| {
        let mut held = held.borrow_mut();
        held.retain(|(what, _)| *what != kind);
        held.push((kind, (mark, declared, made.clone())));
    });
    made
}

/// The facts built on this thread, for the tests.
#[cfg(test)]
pub(crate) fn standing_builds() -> usize {
    STANDING_BUILDS.with(std::cell::Cell::get)
}

/// Where each instruction stands in its block.
pub(crate) fn positions(function: &Function) -> IdMap<InstId, usize> {
    let mut places = IdMap::new();
    for block in function.layout().to_vec() {
        for (at, inst) in function.iter_block(block).enumerate() {
            places.insert(inst, at);
        }
    }
    places
}

fn vector_of(
    context: &mut Context,
    element: TypeId,
    count: usize,
) -> TypeId {
    context.types.intern(Type::Vector { element, count: count as u32 })
}

fn result_of(
    function: &Function,
    inst: InstId,
) -> Operand {
    Operand::Value(function.instruction(inst).result.expect("a value"))
}

/// The operands of `inst` in a bundle of `kind` (`convertTo`).
fn operands_as(
    context: &Context,
    function: &Function,
    inst: InstId,
    kind: &Kind,
) -> Vec<Operand> {
    let own = function.instruction(inst);
    match (kind, &own.opcode) {
        (Kind::Binary(op), _) => converted(context, function, inst, *op).to_vec(),
        (Kind::ICmp(to), _) => compared(context, function, inst, *to).expect("a lane of the bundle").0.to_vec(),
        (Kind::FCmp(to), Opcode::FCmp(one)) if one != to => vec![own.operands[1], own.operands[0]],
        _ => own.operands.clone(),
    }
}

/// The flags of `inst` that hold in a bundle of `kind`.
fn flags_as(
    context: &Context,
    function: &Function,
    inst: InstId,
    kind: &Kind,
) -> Flags {
    let own = function.instruction(inst).flags;
    match kind {
        Kind::Binary(op) => converted_flags(context, function, inst, *op),
        Kind::ICmp(to) if compared(context, function, inst, *to).is_some_and(|(_, sign_changed)| sign_changed) => {
            own.without(Flags::SAMESIGN)
        }
        _ => own,
    }
}

/// `vectorizeTree`: the tree as vectors, its scalars gone.
pub(crate) fn emit(
    context: &mut Context,
    layout: &llrm_mir::datalayout::DataLayout,
    declared: &mut Declared,
    function: &mut Function,
    tree: &Tree,
    store_align: Option<u64>,
) {
    let standing_position = standing(function, 0, || positions(function));
    let position = &*standing_position;
    let last_of = |entry: &Entry| last_scalar(entry, position);
    let mut placer = Placer::default();
    // The vector of each entry, children first.
    let mut vectors: Vec<Option<Operand>> = vec![None; tree.entries.len()];
    let mut phis: Vec<(usize, InstId)> = Vec::new();
    let mut order: Vec<usize> = Vec::new();
    fn visit(
        tree: &Tree,
        at: usize,
        order: &mut Vec<usize>,
    ) {
        // A vector phi is made before its operands: they read it in turn.
        if tree.entries[at].kind == Kind::Phi {
            if order.contains(&at) {
                return;
            }
            order.push(at);
        }
        // A shuffled gather reads the vector of its source.
        if let Some(source) = tree.entries[at].source
            && !order.contains(&source)
        {
            visit(tree, source, order);
        }
        for child in &tree.entries[at].operands {
            if !order.contains(child) {
                visit(tree, *child, order);
            }
        }
        if !order.contains(&at) {
            order.push(at);
        }
    }
    visit(tree, 0, &mut order);
    // The roots of the splat scalars: no entry reads them but a shuffled
    // gather.
    for at in 1..tree.entries.len() {
        let read = tree.entries.iter().any(|one| one.operands.contains(&at));
        if !read && tree.entries[at].kind != Kind::Gather && !order.contains(&at) {
            visit(tree, at, &mut order);
        }
    }
    // Read before any scalar is replaced.
    let masks: Vec<Vec<i32>> = tree
        .entries
        .iter()
        .map(|entry| if entry.source.is_some() { source_mask(function, tree, entry) } else { Vec::new() })
        .collect();
    for at in order {
        let entry = &tree.entries[at];
        let count = entry.lanes.len();
        let vector_ty = vector_of(context, entry.lane_ty, count);
        // A vector phi's operands are made after it.
        let operands: Vec<Operand> = if entry.kind == Kind::Phi {
            Vec::new()
        } else {
            entry.operands.iter().map(|child| vectors[*child].expect("an operand made first")).collect()
        };
        let made = match &entry.kind {
            Kind::Extract(source) => Some(reused(context, function, &mut placer, last_of(entry), entry, *source)),
            Kind::Gather => {
                let source = entry.source.map(|source| vectors[source].expect("a source made first"));
                let place = gather_place(function, tree, at, position);
                match source {
                    Some(source) => {
                        Some(shuffled(context, function, &mut placer, place, entry, source, None, &masks[at]))
                    }
                    None => match extracts_of_vectors(context, function, entry) {
                        // `vectorizeTree` of a gather of extracts: one shuffle
                        // of the vectors they read, not a build of their lanes.
                        Some((vector, other, mask)) => {
                            Some(shuffled(context, function, &mut placer, place, entry, vector, other, &mask))
                        }
                        None => Some(build_vector(context, function, &mut placer, place, entry)),
                    },
                }
            }
            Kind::Phi => {
                let home = function.parent(entry.insts[0]).expect("a placed phi");
                let first = function.iter_block(home).next().expect("a block");
                let phi = function.create_instruction(Opcode::Phi, vector_ty, Vec::new(), Flags::default(), None);
                function.insert(phi, Position::Before(first)).expect("the phis' block");
                phis.push((at, phi));
                let value = result_of(function, phi);
                Some(reused(context, function, &mut placer, last_phi(function, home), entry, value))
            }
            Kind::Store | Kind::Insert | Kind::Reduction => None,
            kind => {
                let lead = function.instruction(entry.insts[0]).clone();
                let flags = entry
                    .insts
                    .iter()
                    .map(|inst| flags_as(context, function, *inst, kind))
                    .reduce(Flags::intersect)
                    .expect("a bundle has a lane");
                let opcode = match kind {
                    Kind::Load => Opcode::Load {
                        // `LoadInst::getAlign`: no `align` is the scalar's ABI
                        // alignment.
                        align: match lead.opcode {
                            Opcode::Load { align, .. } => align.or_else(|| Some(layout.align(&context.types, lead.ty))),
                            _ => None,
                        },
                        volatile: false,
                    },
                    Kind::Binary(op) => Opcode::Binary(*op),
                    Kind::Cast(op, _) => Opcode::Cast(*op),
                    Kind::ICmp(predicate) => Opcode::ICmp(*predicate),
                    Kind::FCmp(predicate) => Opcode::FCmp(*predicate),
                    Kind::Select => Opcode::Select,
                    Kind::FNeg => Opcode::FNeg,
                    Kind::FMulAdd => {
                        let function_type = context
                            .types
                            .intern(
                                Type::Function {
                                    returns: vector_ty,
                                    parameters: vec![vector_ty; 3],
                                    variadic: false,
                                },
                            );
                        let name = format!("llvm.fmuladd.{}", llrm_mir::intrinsics::mangle(&context.types, vector_ty));
                        let callee = declared.declare(&name, function_type);
                        let pointer = context.types.ptr(0);
                        let mut with_callee = operands.clone();
                        with_callee.push(Operand::Constant(
                            context.constant(Constant { ty: pointer, kind: ConstantKind::Global(callee) }),
                        ));
                        let made = function.create_instruction(
                            Opcode::Call(llrm_mir::opcode::Shared::new(CallInfo {
                                function_type,
                                calling_convention: 0,
                                return_attrs: Vec::new(),
                                argument_attrs: vec![Vec::new(); 3],
                                attrs: Vec::new(),
                                tail: Tail::default(),
                            })),
                            vector_ty,
                            with_callee,
                            flags,
                            None,
                        );
                        placer.after(function, last_of(entry), made);
                        let value = result_of(function, made);
                        vectors[at] = Some(reused(context, function, &mut placer, last_of(entry), entry, value));
                        continue;
                    }
                    Kind::Store | Kind::Insert | Kind::Reduction | Kind::Gather | Kind::Extract(_) | Kind::Phi => {
                        unreachable!()
                    }
                };
                let ops = if matches!(kind, Kind::Load) {
                    vec![function.instruction(entry.insts[0]).operands[0]]
                } else {
                    operands.clone()
                };
                let made = function.create_instruction(opcode, vector_ty, ops, flags, None);
                placer.after(function, last_of(entry), made);
                let value = result_of(function, made);
                Some(reused(context, function, &mut placer, last_of(entry), entry, value))
            }
        };
        vectors[at] = made;
    }
    // The vector phis' operands, now that the vectors are made.
    for (at, phi) in &phis {
        let entry = &tree.entries[*at];
        let mut arms = Vec::new();
        for (child, block) in entry.operands.iter().zip(&entry.blocks) {
            arms.push(vectors[*child].expect("an operand made"));
            arms.push(Operand::Block(*block));
        }
        function.set_operands(*phi, arms);
    }
    // The vector store, at the last store.
    let root = &tree.entries[0];
    if root.kind == Kind::Store {
        let last = last_of(root);
        let vector = vectors[root.operands[0]].expect("the stored vector");
        let pointer = function.instruction(root.insts[0]).operands[1];
        let void = context.types.void();
        let store = function.create_instruction(
            Opcode::Store { align: store_align, volatile: false },
            void,
            vec![vector, pointer],
            Flags::default(),
            None,
        );
        placer.after(function, last, store);
    }
    // The reduction: the root vector reduced where the chain's root stood.
    if root.kind == Kind::Reduction {
        let info = tree.reduction.as_ref().expect("a reduction root");
        let vector = vectors[root.operands[0]].expect("the reduced vector");
        let width = tree.entries[root.operands[0]].width();
        crate::slpreduction::emit_tree_reduction(context, declared, function, info, vector, width);
    }
    // The chain's vector: the bundle's vector shuffled into what the chain's
    // first insert inserts into, read where the chain's last insert was.
    if root.kind == Kind::Insert {
        let info = root.insert.as_ref().expect("an insert root");
        let last = crate::slpinsert::last_insert(function, &root.insts);
        let child = vectors[root.operands[0]].expect("the inserted vector");
        let non_poisonous = !constant_of(child)
            && llrm_mir::valuetracking::guarantee::is_guaranteed_not_to_be_poison(
                &llrm_mir::valuetracking::Query::bare(context, function, layout),
                child,
                0,
            );
        let lane_ty = root.lane_ty;
        let mut shuffle = |context: &mut Context, function: &mut Function, mask: Vec<i32>, a: Operand, b: Operand| {
            let ty = vector_of(context, lane_ty, mask.len());
            let made = function.create_instruction(Opcode::ShuffleVector(mask), ty, vec![a, b], Flags::default(), None);
            function.insert(made, Position::Before(last)).expect("the chain's block");
            result_of(function, made)
        };
        let value =
            crate::slpinsert::placed_vector(context, function, non_poisonous, &root.insts, info, child, &mut shuffle);
        let result = function.instruction(last).result.expect("a value");
        let users: Vec<(InstId, u32)> = function.users(result).iter().map(|used| (used.user, used.index)).collect();
        for (user, at) in users {
            let mut operands = function.instruction(user).operands.clone();
            operands[at as usize] = value;
            function.set_operands(user, operands);
        }
    }
    // The lanes some user outside the tree reads.
    // The scalars the pin keeps stay, reading the vectors' extracts as any
    // outside user does (`ExternalUsesAsOriginalScalar`).
    let kept = tree.kept.borrow().clone();
    let tree_insts: Vec<InstId> =
        tree.entries.iter().flat_map(|entry| entry.insts.iter().copied()).filter(|inst| !kept.contains(inst)).collect();
    // The blocks to put in order afterwards: the home block and each one a
    // bundle stands in (a phi tree's bundles may stand in any block).
    let mut blocks = vec![tree.block];
    for entry in tree.entries.iter().filter(|entry| entry.kind != Kind::Gather) {
        for inst in &entry.insts {
            if let Some(block) = function.parent(*inst) {
                if !blocks.contains(&block) {
                    blocks.push(block);
                }
            }
        }
    }
    let i32_ty = context.types.int(64);
    for (at, entry) in tree.entries.iter().enumerate() {
        if matches!(
            entry.kind,
            Kind::Gather | Kind::Store | Kind::Insert | Kind::Reduction | Kind::Extract(_)
        ) {
            continue;
        }
        let vector = vectors[at].expect("a vector");
        for (lane, inst) in entry.insts.iter().enumerate() {
            let lane = entry.lane_of(lane);
            let Some(result) = function.instruction(*inst).result else { continue };
            if kept.contains(inst) {
                continue;
            }
            let outside: Vec<_> = function
                .users(result)
                .iter()
                .filter(|used| !tree_insts.contains(&used.user))
                .map(|used| (used.user, used.index))
                .collect();
            if outside.is_empty() {
                continue;
            }
            // `findLaneForValue`: the first place the lane is read.
            let place = entry.reuse.iter().position(|&one| one == lane as i32).unwrap_or(lane);
            let index =
                Operand::Constant(context.constant(Constant { ty: i32_ty, kind: ConstantKind::Int(place as u128) }));
            let Operand::Value(vector_value) = vector else { continue };
            let ValueDef::Instruction(defined) = function.value(vector_value).def else { continue };
            let extract = function.create_instruction(
                Opcode::ExtractElement,
                entry.lane_ty,
                vec![vector, index],
                Flags::default(),
                None,
            );
            // Among phis nothing else may stand: after the last of them.
            let anchor = match function.instruction(defined).opcode {
                Opcode::Phi => last_phi(function, function.parent(defined).expect("a placed phi")),
                _ => defined,
            };
            function.insert(extract, Position::After(anchor)).expect("the vector's block");
            let value = result_of(function, extract);
            for (user, operand) in outside {
                let mut operands = function.instruction(user).operands.clone();
                operands[operand as usize] = value;
                function.set_operands(user, operands);
            }
        }
    }
    // The scalars of a tree of phis read each other around the loop: the phis
    // let go first, then the rest go last to first, the phis at the end.
    if tree.entries[0].kind == Kind::Phi {
        let mut scalars: Vec<InstId> = tree_insts;
        scalars.sort_by_key(|inst| std::cmp::Reverse(position[inst]));
        let phi_insts: Vec<InstId> =
            scalars.iter().copied().filter(|inst| function.instruction(*inst).opcode == Opcode::Phi).collect();
        for inst in &phi_insts {
            let ty = function.instruction(*inst).ty;
            let poison = Operand::Constant(context.constant(Constant { ty, kind: ConstantKind::Poison }));
            let arms: Vec<Operand> = function
                .instruction(*inst)
                .operands
                .iter()
                .map(|operand| if matches!(operand, Operand::Block(_)) { *operand } else { poison })
                .collect();
            function.set_operands(*inst, arms);
        }
        erase_unread(function, scalars);
        reschedule(function, tree, &blocks, &position);
        return;
    }
    // The phis of a tree that is no phi tree read their values around the loop
    // as the scalars they feed read them: let go first, the cycle is dead.
    let phis: Vec<InstId> =
        tree_insts.iter().copied().filter(|inst| function.instruction(*inst).opcode == Opcode::Phi).collect();
    for inst in &phis {
        let ty = function.instruction(*inst).ty;
        let poison = Operand::Constant(context.constant(Constant { ty, kind: ConstantKind::Poison }));
        let arms: Vec<Operand> = function
            .instruction(*inst)
            .operands
            .iter()
            .map(|operand| if matches!(operand, Operand::Block(_)) { *operand } else { poison })
            .collect();
        function.set_operands(*inst, arms);
    }
    // The scalars: each goes where nothing reads it; a user may stand in a
    // block after its operand's, so the rest are taken again.
    erase_unread(function, tree_insts);
    // The vectors stand where the block's order and what they read allow.
    let roots_apart = (1..tree.entries.len())
        .any(|at| tree.entries[at].kind != Kind::Gather && !tree.entries.iter().any(|one| one.operands.contains(&at)));
    if tree.entries[0].kind == Kind::Insert || tree.reschedule || roots_apart {
        reschedule(function, tree, &blocks, &position);
    }
    let _ = ValueId(0);
}

/// Erases the scalars nothing reads, again and again: a user may stand in a
/// block laid out before its operand's, so no one order of the list is safe.
fn erase_unread(
    function: &mut Function,
    mut doomed: Vec<InstId>,
) {
    // A scalar in two entries is listed twice.
    let mut seen = IdSet::new();
    doomed.retain(|inst| seen.insert(*inst));
    loop {
        let before = doomed.len();
        doomed.retain(|inst| {
            let used =
                function.instruction(*inst).result.is_some_and(|result| function.users(result).iter().next().is_some());
            if !used {
                function.erase(*inst).expect("a tree scalar");
            }
            used
        });
        if doomed.is_empty() || doomed.len() == before {
            break;
        }
    }
}

/// The block's instructions in the order its bundles' vectors need
/// (`BlockScheduling`).
fn reschedule(
    function: &mut Function,
    tree: &Tree,
    blocks: &[BlockId],
    position: &IdMap<InstId, usize>,
) {
    for &home in blocks {
        let mut pure_calls = (*tree.pure_calls).clone();
        pure_calls.extend(function.iter_block(home).filter(|inst| {
            matches!(function.instruction(*inst).opcode, Opcode::Call(_)) && !position.contains_key(inst)
        }));
        // A vector division is made only of scalar ones `pure_calls` has: it
        // cannot trap either, so it is not a write.
        pure_calls.extend(function.iter_block(home).filter(|inst| {
            !position.contains_key(inst)
                && matches!(
                    function.instruction(*inst).opcode,
                    Opcode::Binary(
                        llrm_mir::opcode::BinaryOp::UDiv
                            | llrm_mir::opcode::BinaryOp::SDiv
                            | llrm_mir::opcode::BinaryOp::URem
                            | llrm_mir::opcode::BinaryOp::SRem
                    )
                )
        }));
        let original: IdMap<InstId, usize> =
            function.iter_block(home).filter_map(|inst| position.get(&inst).map(|at| (inst, *at))).collect();
        let scheduled = crate::slpschedule::schedule(function, home, &pure_calls, &original, tree.windowed);
        debug_assert!(scheduled, "a checked tree is schedulable");
    }
}

/// The entry's vector read through its reuse mask (`FinalShuffle`).
fn reused(
    context: &mut Context,
    function: &mut Function,
    placer: &mut Placer,
    anchor: InstId,
    entry: &Entry,
    vector: Operand,
) -> Operand {
    if entry.reuse.is_empty() || (slpgather::identity(&entry.reuse) && entry.reuse.len() == entry.lanes.len()) {
        return vector;
    }
    let from = vector_of(context, entry.lane_ty, entry.lanes.len());
    let to = vector_of(context, entry.lane_ty, entry.width());
    let poison = Operand::Constant(context.constant(Constant { ty: from, kind: ConstantKind::Poison }));
    let made = function.create_instruction(
        Opcode::ShuffleVector(entry.reuse.clone()),
        to,
        vec![vector, poison],
        Flags::default(),
        None,
    );
    placer.after(function, anchor, made);
    result_of(function, made)
}

/// `AreVectorizableGathers`: a gather under a root of `root` lanes that a tree
/// of two nodes may take: constants, one value repeated, fewer lanes than the
/// root, extracts of one or two vectors (a shuffle), or a lane that is a load.
fn vectorizable_gather(
    context: &Context,
    function: &Function,
    gather: &Entry,
    root: usize,
) -> bool {
    let lane_is_load = |lane: &Operand| match lane {
        Operand::Value(id) => match function.value(*id).def {
            ValueDef::Instruction(inst) => matches!(function.instruction(inst).opcode, Opcode::Load { .. }),
            _ => false,
        },
        _ => false,
    };
    gather.lanes.iter().all(|lane| constant_of(*lane))
        || gather.lanes.iter().all(|lane| *lane == gather.lanes[0])
        || gather.lanes.len() < root
        || extracts_of_vectors(context, function, gather).is_some()
        || gather.lanes.iter().any(lane_is_load)
}

/// The (one or two) vectors of one type every lane of a gather extracts a
/// constant lane of, and the mask that reads the lanes in order (a second
/// vector's lanes follow the first's). `None`: a lane is anything else, more
/// than two vectors are read, or the lanes repeat.
fn extracts_of_vectors(
    context: &Context,
    function: &Function,
    entry: &Entry,
) -> Option<(Operand, Option<Operand>, Vec<i32>)> {
    if !entry.reuse.is_empty() || entry.lanes.len() < 2 {
        return None;
    }
    let mut vectors: Vec<Operand> = Vec::new();
    let mut picks = Vec::with_capacity(entry.lanes.len());
    for lane in &entry.lanes {
        let Operand::Value(id) = lane else { return None };
        let ValueDef::Instruction(inst) = function.value(*id).def else { return None };
        let extract = function.instruction(inst);
        if !matches!(extract.opcode, Opcode::ExtractElement) {
            return None;
        }
        let Operand::Constant(index) = extract.operands[1] else { return None };
        let ConstantKind::Int(index) = context.get(index).kind else { return None };
        let which = match vectors.iter().position(|one| *one == extract.operands[0]) {
            Some(which) => which,
            None => {
                vectors.push(extract.operands[0]);
                vectors.len() - 1
            }
        };
        if which > 1 {
            return None;
        }
        picks.push((which, i32::try_from(index).ok()?));
    }
    let types: Vec<_> = vectors.iter().map(|one| function.operand_type(context, *one)).collect();
    if types.iter().any(|ty| *ty != types[0]) {
        return None;
    }
    let width = match context.types.get(types[0]?) {
        Type::Vector { count, .. } => *count as i32,
        _ => return None,
    };
    let mask = picks.iter().map(|(which, index)| index + *which as i32 * width).collect();
    Some((vectors[0], vectors.get(1).copied(), mask))
}

/// A gather that is a shuffle of one entry's vector.
fn shuffled(
    context: &mut Context,
    function: &mut Function,
    placer: &mut Placer,
    place: Where,
    entry: &Entry,
    source: Operand,
    other: Option<Operand>,
    mask: &[i32],
) -> Operand {
    let ty = vector_of(context, entry.lane_ty, mask.len());
    let source_ty = function.operand_type(context, source).expect("a typed source");
    let poison = Operand::Constant(context.constant(Constant { ty: source_ty, kind: ConstantKind::Poison }));
    let made = function.create_instruction(
        Opcode::ShuffleVector(mask.to_vec()),
        ty,
        vec![source, other.unwrap_or(poison)],
        Flags::default(),
        None,
    );
    placer.put(function, place, made);
    result_of(function, made)
}

/// The vector of a gather: constants as a constant, any other as inserts of
/// the scalars `TryPackScalars` leaves and the shuffle that reads them (a value
/// in every lane is one insert and a broadcast).
fn build_vector(
    context: &mut Context,
    function: &mut Function,
    placer: &mut Placer,
    place: Where,
    entry: &Entry,
) -> Operand {
    let width = entry.width();
    let vector_ty = vector_of(context, entry.lane_ty, width);
    if entry.lanes.iter().all(|lane| constant_of(*lane)) {
        let lanes: Vec<_> = entry
            .lanes
            .iter()
            .map(|lane| match lane {
                Operand::Constant(id) => *id,
                _ => unreachable!(),
            })
            .collect();
        let kind = if lanes.iter().all(|id| lanes[0] == *id) && is_zero(context, lanes[0]) {
            ConstantKind::Zero
        } else {
            ConstantKind::Aggregate(lanes)
        };
        return Operand::Constant(context.constant(Constant { ty: vector_ty, kind }));
    }
    let i32_ty = context.types.int(64);
    let mut insert = |function: &mut Function, opcode: Opcode, operands: Vec<Operand>| {
        let made = function.create_instruction(opcode, vector_ty, operands, Flags::default(), None);
        placer.put(function, place, made);
        result_of(function, made)
    };
    let poison = Operand::Constant(context.constant(Constant { ty: vector_ty, kind: ConstantKind::Poison }));
    let (packed, mask) = slpgather::gather_plan(&entry.lanes, &entry.reuse, width);
    let mut vector = poison;
    for (lane, value) in packed.iter().enumerate() {
        let Some(value) = value else { continue };
        let index = Operand::Constant(context.constant(Constant { ty: i32_ty, kind: ConstantKind::Int(lane as u128) }));
        vector = insert(function, Opcode::InsertElement, vec![vector, *value, index]);
    }
    if slpgather::identity(&mask) {
        return vector;
    }
    insert(function, Opcode::ShuffleVector(mask), vec![vector, poison])
}

fn is_zero(
    context: &Context,
    id: llrm_mir::context::ConstantId,
) -> bool {
    matches!(
        context.get(id).kind,
        ConstantKind::Int(0) | ConstantKind::Float(0) | ConstantKind::Zero | ConstantKind::Null
    )
}

#[cfg(test)]
#[path = "slptree_tests.rs"]
mod tests;
