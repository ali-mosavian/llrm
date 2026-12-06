//! `InstCostVisitor` of the function specializer: STUB, the interface only.
//!
//! Translate `InstCostVisitor` from the pin
//! (`~/scratch/llvm-src/llvm/lib/Transforms/IPO/FunctionSpecialization.cpp`
//! L60-L514 and `include/llvm/Transforms/IPO/FunctionSpecialization.h`): the
//! code size and latency a specialisation saves when a formal argument is a
//! known constant. Ports of the pin's tests
//! (`llvm/test/Transforms/FunctionSpecialization/*.ll`) go with it; each
//! expected output comes from running the pin's `opt` with the test's flags.
//!
//! Not in this module: `FunctionSpecializer` (candidates, cloning, call
//! sites), which calls the three `get_*` methods below from
//! `findSpecializations`.

use llrm_mir::context::{ConstantId, Context};
use llrm_mir::datalayout::DataLayout;
use llrm_mir::module::{BlockId, Function, GlobalValue, ValueId};
use llrm_mir::tti::{Cost, Tti};
use llrm_mir::valuelattice::ValueLatticeElement;

/// What the visitor reads of the SCCP solve of the function's module
/// (`SCCPSolver &Solver`): which blocks it found executable and the lattice
/// of a value of the function.
pub trait SolverView {
    /// `Solver.isBlockExecutable(BB)`.
    fn is_block_executable(
        &self,
        block: BlockId,
    ) -> bool;

    /// `Solver.getLatticeValueFor(V)`, for a non-struct value.
    fn lattice_value(
        &self,
        value: ValueId,
    ) -> ValueLatticeElement;
}

/// `BlockFrequencyInfo` of the function, as `getBlockFreq` and `getEntryFreq`
/// give it (a function of a block, no profile: the static estimate).
pub trait BlockFrequencies {
    /// `BFI.getBlockFreq(BB).getFrequency()`.
    fn block_freq(
        &self,
        block: BlockId,
    ) -> u64;
    /// `BFI.getEntryFreq().getFrequency()`.
    fn entry_freq(&self) -> u64;
}

/// The pass's `funcspec-*` limits the visitor reads
/// (`MaxBlockPredecessors`, `MaxIncomingPhiValues`, `MaxDiscoveryIterations`).
#[derive(Clone, Copy, Debug)]
pub struct VisitorLimits {
    pub max_block_predecessors: u32,
    pub max_incoming_phi_values: u32,
    pub max_discovery_iterations: u32,
}

/// What `InstCostVisitor`'s constructor takes besides the solver and BFI:
/// `DL`, `TTI` and the function.
pub struct VisitorEnv<'a> {
    pub context: &'a Context,
    pub layout: &'a DataLayout,
    pub globals: &'a [GlobalValue],
    pub tti: &'a dyn Tti,
    pub function: &'a Function,
    pub limits: VisitorLimits,
}

/// `InstCostVisitor`: one per candidate function and specialisation;
/// `KnownConstants`, `DeadBlocks` and `PendingPHIs` accumulate across the
/// arguments of one specialisation, in the order they are asked.
pub struct InstCostVisitor<'a> {
    env: VisitorEnv<'a>,
    solver: &'a dyn SolverView,
    bfi: &'a dyn BlockFrequencies,
}

impl<'a> InstCostVisitor<'a> {
    pub fn new(
        env: VisitorEnv<'a>,
        solver: &'a dyn SolverView,
        bfi: &'a dyn BlockFrequencies,
    ) -> Self {
        Self { env, solver, bfi }
    }

    /// `getCodeSizeSavingsForArg(A, C)`: `TCK_CodeSize` saved by the
    /// instructions and blocks that fold once formal `formal` is `actual`;
    /// records them in the visitor.
    pub fn get_code_size_savings_for_arg(
        &mut self,
        formal: ValueId,
        actual: ConstantId,
    ) -> Cost {
        let _ = (&self.env, self.solver, self.bfi, formal, actual);
        todo!("translate InstCostVisitor::getCodeSizeSavingsForArg")
    }

    /// `getCodeSizeSavingsFromPendingPHIs()`: after all arguments are given.
    pub fn get_code_size_savings_from_pending_phis(&mut self) -> Cost {
        todo!("translate InstCostVisitor::getCodeSizeSavingsFromPendingPHIs")
    }

    /// `getLatencySavingsForKnownConstants()`: `TCK_Latency` of the folded
    /// instructions, weighted by block frequency over the entry's.
    pub fn get_latency_savings_for_known_constants(&mut self) -> Cost {
        todo!("translate InstCostVisitor::getLatencySavingsForKnownConstants")
    }
}
