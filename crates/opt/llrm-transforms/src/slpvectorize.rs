//! `SLPVectorizer`'s store chains: consecutive stores of one scalar type
//! become vector stores when the cost model says the vector is cheaper.
//!
//! # How it works
//! `vectorizeStores` (l.29748): the stores of a block are grouped by the
//! object they address and the type they store, each group sorted by offset,
//! and cut into runs of adjacent cells. Over a run the vectorization factor
//! falls from the widest power of two the vector register and the run hold to
//! the target's `getStoreMinimumVF`; at each factor the run is tried in
//! windows of that many stores, a window that vectorizes is not tried again.
//! A window is a tree of the stores and the vector of their values; its cost
//! is the vector store less the scalar ones, the values' own (a vector of
//! constants costs nothing), and it vectorizes when that is below the
//! `slp-threshold` of 0 (`getTreeCost` l.19795, rejection l.19079). The
//! vector store stands at the last store of the window, with the address and
//! alignment of the first.
//!
//! A window whose values are not all constants is a tree of the loads,
//! arithmetic, casts, compares, selects and `llvm.fmuladd` that make them
//! (`slptree`); the first such window that pays is made and the function is
//! looked at again, so no plan names a scalar another has gone from.
//!
//! DEVIATE SLP1 midend 2027-03-13 (row SLP1): the narrower tree `slptree`
//! states.
//!
//! # Runs
//! At the pin's `slp-vectorizer` slot (`PassBuilderPipelines.cpp` l.1455).
//!
//! # Used by
//! `pipeline` (Late).
//!
//! # Example
//! Eighty adjacent `store i16 1824` become ten `store <8 x i16>` of the
//! constant (the const_stores test).
//!
//! ```text
//! store i16 1824, ptr %p0 ... store i16 1824, ptr %p79
//!         =>
//! store <8 x i16> <i16 1824 x 8>, ptr %p0 ... ptr %p72 (ten stores)
//! ```

use llrm_analysis::aggregate::{AggregateAA, DefaultAA};
use llrm_analysis::memory::{MemRef, Unit as MemUnit};
use llrm_mir::context::{Constant, ConstantKind, Context};
use llrm_mir::datalayout::DataLayout;
use llrm_mir::edit::Position;
use llrm_mir::module::{BlockId, Function, InstId, Operand};
use llrm_mir::opcode::{Flags, Opcode};
use llrm_mir::passes::{Analyses, Declared, FunctionPass, Outer, PreservedAnalyses, Unit};
use llrm_mir::tti::{MemoryOp, Tti, Ty, VectorTy};
use llrm_mir::types::{FloatKind, Type, TypeId};

/// `-slp-threshold`: a tree is taken when its cost is below minus this.
const COST_THRESHOLD: i64 = 0;

/// One store of a chain.
#[derive(Clone)]
struct Seed {
    store: InstId,
    /// The store's place in its block.
    order: usize,
    disp: i64,
    align: Option<u64>,
    value: Operand,
}

/// The scalar `ty` as the cost hooks name it.
fn lane_of(
    context: &Context,
    ty: TypeId,
) -> Option<(Ty, u64)> {
    match context.types.get(ty) {
        Type::Int(bits @ (8 | 16 | 32 | 64)) => Some((Ty::Int(*bits), u64::from(*bits / 8))),
        Type::Float(FloatKind::Float) => Some((Ty::Float, 4)),
        Type::Float(FloatKind::Double) => Some((Ty::Double, 8)),
        _ => None,
    }
}

/// Stores grouped by the object and type they write, each group in offset
/// order with the runs of adjacent cells cut apart (`collectSeedInstructions`
/// l.30007 and the chain sort of `vectorizeStoreChains` l.36033).
fn chains(
    unit: &MemUnit,
    function: &Function,
    block: BlockId,
) -> Vec<(TypeId, Vec<Seed>)> {
    // One object, one variable index (the stores of a row of an image share
    // the column), one type.
    let mut groups: Vec<((Operand, Option<llrm_mir::module::ValueId>, i64), TypeId, Vec<Seed>)> = Vec::new();
    for (order, inst) in function.iter_block(block).enumerate() {
        let instruction = function.instruction(inst);
        let Opcode::Store { align, volatile: false } = instruction.opcode else { continue };
        let value = instruction.operands[0];
        let Some(ty) = function.operand_type(unit.context, value) else { continue };
        let Some((_, bytes)) = lane_of(unit.context, ty) else { continue };
        let reference = MemRef::at(unit, instruction.operands[1], bytes as u32);
        let Some(root) = reference.root.filter(|_| reference.segment.is_none()) else { continue };
        let key = (root, reference.base, reference.scale);
        // `StoreInst::getAlign`: a store with no `align` has the ABI alignment
        // of its value, which the vector store takes (not the vector's
        // own).
        let align = align.or_else(|| Some(unit.layout.align(&unit.context.types, ty)));
        let seed = Seed { store: inst, order, disp: reference.disp, align, value };
        match groups.iter_mut().find(|group| group.0 == key && group.1 == ty) {
            Some(group) => group.2.push(seed),
            None => groups.push((key, ty, vec![seed])),
        }
    }
    let mut runs = Vec::new();
    for (_, ty, mut seeds) in groups {
        let bytes = lane_of(unit.context, ty).expect("a lane type").1 as i64;
        seeds.sort_by_key(|seed| seed.disp);
        seeds.dedup_by_key(|seed| seed.disp);
        let mut run: Vec<Seed> = Vec::new();
        for seed in seeds {
            if run.last().is_some_and(|last| seed.disp != last.disp + bytes) {
                runs.push((ty, std::mem::take(&mut run)));
            }
            run.push(seed);
        }
        runs.push((ty, run));
    }
    runs
}

/// A window of `vf` stores is one vector store: its cost below the threshold.
fn worthwhile(
    function: &Function,
    tti: &dyn Tti,
    lane: Ty,
    align: u64,
    window: &[Seed],
    context: &Context,
) -> bool {
    let vf = window.len() as u32;
    let kind = crate::slptree::cost_kind(function);
    // `getEntryCost` of the store entry (l.17322): the vector store less the
    // scalar ones.
    let Some(vector) = tti.vector_memory_op_cost(MemoryOp::Store, VectorTy { lane, count: vf }, align, kind) else {
        return false;
    };
    let scalar = tti.memory_op_cost(MemoryOp::Store, lane, kind, true);
    if !vector.valid || !scalar.valid {
        return false;
    }
    // The values: a vector of constants is a constant (`getGatherCost`,
    // l.21526).
    let constants = window
        .iter()
        .all(
            |seed| matches!(
                seed.value,
                Operand::Constant(id) if is_scalar_constant(context, id)
            ),
        );
    // The vector store of a constant also pays the load of it where the
    // target says (x86's `getMemoryOpCost` with a constant `OperandValueInfo`);
    // the scalar one already does (`memory_op_cost`'s `stored_constant`).
    let uniform = window.iter().all(|seed| seed.value == window[0].value);
    let vector_extra =
        if constants { tti.constant_store_extra_cost(VectorTy { lane, count: vf }, uniform, kind).value } else { 0 };
    constants && vector.value + vector_extra - scalar.value * i64::from(vf) < -COST_THRESHOLD
}

fn is_scalar_constant(
    context: &Context,
    id: llrm_mir::context::ConstantId,
) -> bool {
    matches!(
        context.get(id).kind,
        ConstantKind::Int(_) | ConstantKind::Float(_) | ConstantKind::Zero | ConstantKind::Null
    )
}

/// The memory dependence `BlockScheduling` finds between a window's stores and
/// an instruction standing among them (`calculateDependencies`, `BatchAA`):
/// the vector store stands at the last of the stores, so a load or store that
/// cannot alias any of them may stay where it is.
struct StoreSeparation<'a> {
    unit: &'a MemUnit<'a>,
    stores: Vec<llrm_analysis::aa::MemoryLocation>,
    aa: AggregateAA<'a, DefaultAA<'a>>,
}

impl<'a> StoreSeparation<'a> {
    fn new(
        unit: &'a MemUnit<'a>,
        stores: impl Iterator<Item = InstId>,
    ) -> Self {
        let stores = stores.filter_map(|store| llrm_analysis::aa::MemoryLocation::get(unit, store)).collect();
        Self { unit, stores, aa: AggregateAA::default_pipeline(unit) }
    }

    /// Whether `inst` is a plain load or store that touches none of the stores'
    /// bytes. A call, a volatile or atomic access, and a store whose place is
    /// unknown are dependences.
    fn clear(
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

/// Nothing between the window's first and last store reads or writes the bytes
/// the window's own stores write (`BlockScheduling`, [`StoreSeparation`]): the
/// vector store may stand at the last.
fn movable(
    unit: &MemUnit,
    function: &Function,
    block: BlockId,
    window: &[Seed],
) -> bool {
    let first = window.iter().map(|seed| seed.order).min().expect("a window");
    let last = window.iter().map(|seed| seed.order).max().expect("a window");
    let mut separation = StoreSeparation::new(unit, window.iter().map(|seed| seed.store));
    function
        .iter_block(block)
        .enumerate()
        .skip(first)
        .take(last - first + 1)
        .all(
            |(order, inst)| {
                let own = window.iter().any(|seed| seed.order == order);
                own || !matches!(
                    function.instruction(inst).opcode,
                    Opcode::Load { .. }
                        | Opcode::Store { .. }
                        | Opcode::Call(_)
                        | Opcode::Invoke(_)
                        | Opcode::Atomic(_)
                        | Opcode::VaArg
                ) || separation.clear(function, inst)
            },
        )
}

/// The vector store in place of `window`'s stores.
fn vectorize(
    context: &mut Context,
    function: &mut Function,
    ty: TypeId,
    window: &[Seed],
) {
    let vf = window.len();
    let vector_ty = context.types.intern(Type::Vector { element: ty, count: vf as u32 });
    let first = &window[0];
    let last = window.iter().max_by_key(|seed| seed.order).expect("a window");
    let pointer = function.instruction(first.store).operands[1];
    let Operand::Constant(lane) = first.value else { unreachable!("a window of constants") };
    let zero = |seed: &Seed| match seed.value {
        Operand::Constant(one) => {
            matches!(
                context.get(one).kind,
                ConstantKind::Int(0) | ConstantKind::Float(0) | ConstantKind::Zero
            )
        }
        _ => false,
    };
    let kind = match context.get(lane).kind.clone() {
        _ if window.iter().all(zero) => ConstantKind::Zero,
        _ if window.iter().all(|seed| seed.value == first.value) => ConstantKind::Aggregate(vec![lane; vf]),
        _ => ConstantKind::Aggregate(
            window
                .iter()
                .map(|seed| match seed.value {
                    Operand::Constant(one) => one,
                    _ => unreachable!("a window of constants"),
                })
                .collect(),
        ),
    };
    let value = Operand::Constant(context.constant(Constant { ty: vector_ty, kind }));
    let void = context.types.void();
    let store = function.create_instruction(
        Opcode::Store { align: first.align, volatile: false },
        void,
        vec![value, pointer],
        Flags::default(),
        None,
    );
    function.insert(store, Position::After(last.store)).expect("the stores' block");
    for seed in window {
        function.erase(seed.store).expect("a store");
    }
}

/// Store chains to vector stores in `function`; whether any was made.
fn run_function(
    context: &mut Context,
    layout: &DataLayout,
    declared: &mut Declared,
    function: &mut Function,
    outer: &Outer,
    tti: &dyn Tti,
) -> bool {
    // `runImpl` vectorizes a block's store chains (`vectorizeStoreChains`)
    // before `vectorizeChainsInBlock` looks at its phis and inserts.
    let mut plan: Vec<(TypeId, Vec<Seed>)> = Vec::new();
    {
        let unit = MemUnit::within(context, layout, function, outer);
        for block in llrm_mir::blockorder::post_order_traversal(function) {
            for (ty, run) in chains(&unit, function, block) {
                let (lane, bytes) = lane_of(unit.context, ty).expect("a lane type");
                let widest = (u64::from(tti.vector_register_bits()) / (bytes * 8)).max(1);
                let mut vf = (widest.min(run.len() as u64)).next_power_of_two();
                if vf > widest.min(run.len() as u64) {
                    vf /= 2;
                }
                let floor = tti
                    .store_minimum_vf(((tti.min_vector_register_bits() as u64 / (bytes * 8)).max(2)) as u32, lane, lane)
                    .max(2);
                let mut taken = vec![false; run.len()];
                // `StoreChainContext::vectorizeOneVF`'s `TryWideSlice`: where a
                // register holds two lanes, a window of two that does not pay
                // is tried again as a window of four, and once a wide window
                // paid the next ones are tried wide first.
                let wide_slices = widest == 2;
                while vf >= u64::from(floor).max(2) {
                    let mut at = 0;
                    let mut prefer_wide = false;
                    let take = |at: usize, len: usize, taken: &mut Vec<bool>, plan: &mut Vec<(TypeId, Vec<Seed>)>| {
                        let window = &run[at..at + len];
                        let align = window[0].align.unwrap_or(bytes);
                        if taken[at..at + len].iter().any(|&one| one)
                            || !worthwhile(unit.function, tti, lane, align, window, unit.context)
                            || !movable(&unit, function, block, window)
                        {
                            return false;
                        }
                        taken[at..at + len].fill(true);
                        plan.push((ty, window.to_vec()));
                        true
                    };
                    while at + vf as usize <= run.len() {
                        let wide = wide_slices && vf == 2 && at + 4 <= run.len();
                        if prefer_wide && wide && take(at, 4, &mut taken, &mut plan) {
                            at += 4;
                            continue;
                        }
                        prefer_wide = false;
                        if take(at, vf as usize, &mut taken, &mut plan) {
                            at += vf as usize;
                        } else if wide
                            && at == taken.iter().position(|&one| !one).unwrap_or(run.len())
                            && take(at, 4, &mut taken, &mut plan)
                        {
                            prefer_wide = true;
                            at += 4;
                        } else {
                            at += 1;
                        }
                    }
                    vf /= 2;
                }
            }
        }
    }
    for (ty, window) in &plan {
        vectorize(context, function, *ty, window);
    }
    let mut changed = !plan.is_empty();
    // One tree at a time, the function read again after each.
    // The scan resumes where the last tree was found: windows before it did not
    // pay and their stores are untouched. When the rest has nothing, one scan
    // from the first window decides whether the emitted trees made any pay.
    let mut resume: Option<Cursor> = None;
    loop {
        match next_tree(context, layout, declared, function, outer, tti, resume) {
            Some((tree, align, at)) => {
                crate::slptree::emit(context, layout, declared, function, &tree, align);
                changed = true;
                resume = Some(at);
            }
            None if resume.is_some() => resume = None,
            None => break,
        }
    }
    // `runImpl` takes a block's phis and inserts before the next block's.
    let mut scevs = crate::slpphi::Scevs::default();
    for block in llrm_mir::blockorder::post_order_traversal(function) {
        changed |= crate::slpphi::run_block(context, layout, declared, function, outer, tti, block, &mut scevs);
        changed |= crate::slpinsert::run_block(context, layout, declared, function, outer, tti, block, &mut scevs);
    }
    changed
}

/// Where a scan stands: block, chain, width (widest first) and window, in the
/// order the scan visits them.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Cursor {
    block: usize,
    chain: usize,
    vf: std::cmp::Reverse<u64>,
    window: usize,
}

thread_local! {
    static TRIES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Windows tried on this thread, for the tests.
#[cfg(test)]
pub(crate) fn tries() -> usize {
    TRIES.with(std::cell::Cell::get)
}

/// The first window of stores, by `vectorizeStores`' order, whose values make a
/// tree that pays.
fn next_tree(
    context: &Context,
    layout: &DataLayout,
    declared: &Declared,
    function: &Function,
    outer: &Outer,
    tti: &dyn Tti,
    from: Option<Cursor>,
) -> Option<(crate::slptree::Tree, Option<u64>, Cursor)> {
    let unit = MemUnit::within(context, layout, function, outer);
    let mut session = llrm_analysis::scev::analysis::ScevSession::of(context, function, outer);
    let facts = crate::slptree::BlockFacts::of(&unit, declared, function);
    session.ask_within(context, layout, &outer.globals, &outer.metadata, function, |se, cx| {
        let scaler = crate::slptree::Scaler::new(se, cx);
        for (block_at, block) in llrm_mir::blockorder::post_order_traversal(function).into_iter().enumerate() {
            for (chain_at, (ty, run)) in chains(&unit, function, block).into_iter().enumerate() {
                let (lane, bytes) = lane_of(unit.context, ty).expect("a lane type");
                let widest = (u64::from(tti.vector_register_bits()) / (bytes * 8)).max(1);
                let mut vf = (widest.min(run.len() as u64)).next_power_of_two();
                if vf > widest.min(run.len() as u64) {
                    vf /= 2;
                }
                let floor = tti
                    .store_minimum_vf(((tti.min_vector_register_bits() as u64 / (bytes * 8)).max(2)) as u32, lane, lane)
                    .max(2);
                while vf >= u64::from(floor).max(2) {
                    for (window_at, window) in run.windows(vf as usize).enumerate() {
                        let here =
                            Cursor { block: block_at, chain: chain_at, vf: std::cmp::Reverse(vf), window: window_at };
                        if from.is_some_and(|from| here < from) {
                            continue;
                        }
                        if window.iter().all(|seed| matches!(seed.value, Operand::Constant(_))) {
                            continue;
                        }
                        TRIES.with(|tries| tries.set(tries.get() + 1));
                        let stores: Vec<InstId> = window.iter().map(|seed| seed.store).collect();
                        let align = window[0].align;
                        if let Some(tree) = crate::slptree::try_window(
                            &unit,
                            function,
                            block,
                            &stores,
                            ty,
                            align.unwrap_or(bytes),
                            &facts,
                            tti,
                            &scaler,
                        ) {
                            return Some((tree, align, here));
                        }
                    }
                    vf /= 2;
                }
            }
        }
        None
    })
}

/// Store chains to vector stores, on a target with vector registers.
pub struct SlpVectorize;

impl FunctionPass for SlpVectorize {
    fn name(&self) -> &'static str {
        "slpvectorize"
    }

    fn translation(&self) -> Option<&'static str> {
        Some("slp-vectorizer")
    }

    fn run(
        &mut self,
        unit: &mut Unit,
        analyses: &mut Analyses,
    ) -> PreservedAnalyses {
        crate::slptree::forget_analyzed();
        let outer = analyses.outer().clone();
        let chains = outer
            .target()
            .tti()
            .is_some_and(
                |tti| tti.slp_priced() && tti.vector_register_bits() > 0 && outer.target().has_vector_mir() && {
                    let stores = run_function(unit.context, unit.layout, unit.declared, unit.function, &outer, &*tti);
                    let reductions = crate::slpreduction::run_function(
                        unit.context,
                        unit.layout,
                        unit.function,
                        unit.declared,
                        &outer,
                        &*tti,
                    );
                    stores || reductions
                },
            );
        // The pin's one pass also makes the wide compare of an `and` chain; it
        // runs wherever it did before this pass held the store chains.
        let compares = crate::slpcompares::SlpCompares.run(unit, analyses);
        // `vectorizeOnceUsedSeeds` is the very last attempt, after every other
        // root of the function.
        let seeds = outer.target().tti().is_some_and(|tti| {
            tti.slp_priced()
                && tti.vector_register_bits() > 0
                && outer.target().has_vector_mir()
                && crate::slpseeds::run_function(unit.context, unit.layout, unit.declared, unit.function, &outer, &*tti)
        });
        if chains || seeds { PreservedAnalyses::none() } else { compares }
    }
}

#[cfg(test)]
#[path = "slpvectorize_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "slpsubregister_tests.rs"]
mod subregister_tests;
