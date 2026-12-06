//! `InstCostVisitor` of the function specializer: what a specialisation saves
//! when formal arguments are known constants. A translation of the class in
//! [`FunctionSpecialization.cpp`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/IPO/FunctionSpecialization.cpp)
//! and its header (d1106deb71cc).
//!
//! # How it works
//! [`InstCostVisitor::get_code_size_savings_for_arg`] walks the users of the
//! formal: each user that folds to a constant with the argument known adds its
//! code size and passes its constant on to its own users; a `switch` or a
//! conditional branch on a known value adds the blocks only it kept alive
//! (`estimateBasicBlocks`). A phi with a not yet known input waits in
//! `PendingPHIs` for
//! [`InstCostVisitor::get_code_size_savings_from_pending_phis`].
//! [`InstCostVisitor::get_latency_savings_for_known_constants`] then prices
//! every folded instruction by latency, weighted by its block's frequency.
//!
//! The owner of the cost model of one candidate function; the specializer
//! (`FunctionSpecializer::findSpecializations`) creates one per specialisation.
//!
//! # DEVIATEs
//! - ICV-1 (no number): `constant_fold_unary_op_operand` does not negate a
//!   float, where the pin's `ConstantFoldUnaryOpOperand` does, so `fneg` of a
//!   known float folds in the pin and not here. Lost: the `fneg`, and what only
//!   it feeds, in the savings (`fneg float 3.0` then `fadd` with 1.0: 2 of the
//!   code size and 6 of the latency, in the `fneg` test). Exit:
//!   `constant_fold_unary_op_operand` folds `fneg`.
//! - ICV-2 (no number): an `invoke` never folds, as
//!   `constant_fold_inst_operands_at` folds only a `call`; the pin folds an
//!   `invoke` of a foldable callee. Lost: that invoke's savings, for a callee
//!   that cannot throw. Exit: that function folds an `invoke`.
//!
//! # See also
//! - Uses: [`llrm_mir::instructioncost`], [`llrm_mir::constantfolding`],
//!   [`llrm_mir::simplify`], [`llrm_mir::valuelattice`]
//! - Used by: [`crate::functionspecialization`]

use llrm_mir::constantfolding::{self, Env as FoldEnv};
use llrm_mir::constfold::{compare_float, is_null_value, is_one_value};
use llrm_mir::context::{ConstantId, ConstantKind, Context};
use llrm_mir::datalayout::DataLayout;
use llrm_mir::dense::IdSet;
use llrm_mir::instructioncost::instruction_cost;
use llrm_mir::module::{BlockId, Function, GlobalValue, InstId, Operand, ValueDef, ValueId};
use llrm_mir::opcode::{Flags, Opcode};
use llrm_mir::simplify::simplify_binop_operands;
use llrm_mir::tti::{Cost, CostKind, Tti};
use llrm_mir::valuelattice::{LatticeConstant, ValueLatticeElement, fold_compare};
use llrm_support::hash::HashMap;

/// What the visitor reads of the SCCP solve of the function's module
/// (`SCCPSolver &Solver`): which blocks it found executable and what it knows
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

    /// `Solver.getConstantOrNull(V)`: the constant `value` is, an undef where
    /// it is unknown, none where it is overdefined.
    fn constant_or_null(
        &self,
        value: ValueId,
    ) -> Option<ConstantId>;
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

impl BlockFrequencies for llrm_analysis::blockfreq::BlockFrequencies {
    fn block_freq(
        &self,
        block: BlockId,
    ) -> u64 {
        self.get_block_freq(block).get_frequency()
    }

    fn entry_freq(&self) -> u64 {
        self.get_entry_freq().get_frequency()
    }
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

/// The `Value *` a `KnownConstants` entry is keyed by: an argument or an
/// instruction. An instruction with no result (a `switch`, a branch) is a key
/// too: it stops its bonus being counted twice.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Known {
    Argument(ValueId),
    Instruction(InstId),
}

/// `InstCostVisitor`: one per candidate function and specialisation;
/// `KnownConstants`, `DeadBlocks` and `PendingPHIs` accumulate across the
/// arguments of one specialisation, in the order they are asked.
pub struct InstCostVisitor<'a> {
    env: VisitorEnv<'a>,
    solver: &'a dyn SolverView,
    bfi: &'a dyn BlockFrequencies,
    known_constants: HashMap<Known, ConstantId>,
    /// Blocks known to be unreachable after constant propagation.
    dead_blocks: IdSet<BlockId>,
    visited_phis: IdSet<InstId>,
    /// Phis visited once without folding: they may fold once all the
    /// arguments are given.
    pending_phis: Vec<InstId>,
    /// `LastVisited`: the entry of `KnownConstants` of the use being visited.
    last_visited: Option<(Known, ConstantId)>,
}

impl<'a> InstCostVisitor<'a> {
    pub fn new(
        env: VisitorEnv<'a>,
        solver: &'a dyn SolverView,
        bfi: &'a dyn BlockFrequencies,
    ) -> Self {
        Self {
            env,
            solver,
            bfi,
            known_constants: HashMap::default(),
            dead_blocks: IdSet::new(),
            visited_phis: IdSet::new(),
            pending_phis: Vec::new(),
            last_visited: None,
        }
    }

    /// `isBlockExecutable(BB)`.
    pub fn is_block_executable(
        &self,
        block: BlockId,
    ) -> bool {
        self.solver.is_block_executable(block) && !self.dead_blocks.contains(&block)
    }

    /// `getCodeSizeSavingsForArg(A, C)`: `TCK_CodeSize` saved by the
    /// instructions and blocks that fold once formal `formal` is `actual`;
    /// records them in the visitor.
    pub fn get_code_size_savings_for_arg(
        &mut self,
        formal: ValueId,
        actual: ConstantId,
    ) -> Cost {
        let function = self.env.function;
        let mut code_size = Cost::FREE;
        for one in function.users(formal).iter() {
            if self.is_executable_inst(one.user) {
                code_size =
                    code_size + self.code_size_savings_for_user(one.user, Some((Known::Argument(formal), actual)));
            }
        }
        code_size
    }

    /// `getCodeSizeSavingsFromPendingPHIs()`: after all arguments are given.
    pub fn get_code_size_savings_from_pending_phis(&mut self) -> Cost {
        let mut code_size = Cost::FREE;
        while let Some(phi) = self.pending_phis.pop() {
            // The pending PHIs could have been proven dead by now.
            if self.is_executable_inst(phi) {
                code_size = code_size + self.code_size_savings_for_user(phi, None);
            }
        }
        code_size
    }

    /// `getLatencySavingsForKnownConstants()`: `TCK_Latency` of the folded
    /// instructions, weighted by block frequency over the entry's. Call it
    /// after every argument and the pending phis are done.
    pub fn get_latency_savings_for_known_constants(&mut self) -> Cost {
        let function = self.env.function;
        let mut total_latency = Cost::FREE;
        for &key in self.known_constants.keys() {
            let Known::Instruction(inst) = key else { continue };
            let block = function.parent(inst).expect("a placed instruction");
            let weight = self.bfi.block_freq(block) / self.bfi.entry_freq();
            total_latency = total_latency + self.cost_of(inst, CostKind::Latency) * weight as i64;
        }
        total_latency
    }

    fn is_executable_inst(
        &self,
        inst: InstId,
    ) -> bool {
        self.env.function.parent(inst).is_some_and(|block| self.is_block_executable(block))
    }

    fn cost_of(
        &self,
        inst: InstId,
        kind: CostKind,
    ) -> Cost {
        let env = &self.env;
        instruction_cost(env.tti, env.context, env.layout, env.globals, env.function, inst, kind)
    }

    fn fold_env(&self) -> FoldEnv<'a> {
        FoldEnv { globals: self.env.globals, layout: self.env.layout }
    }

    /// The `Value *` an operand is, if it is an argument or an instruction.
    fn known_of(
        &self,
        operand: Operand,
    ) -> Option<Known> {
        let Operand::Value(value) = operand else { return None };
        Some(match self.env.function.value(value).def {
            ValueDef::Argument(_) => Known::Argument(value),
            ValueDef::Instruction(inst) => Known::Instruction(inst),
        })
    }

    /// `dyn_cast<Instruction>(V)`.
    fn instruction_of(
        &self,
        operand: Operand,
    ) -> Option<InstId> {
        match self.known_of(operand)? {
            Known::Instruction(inst) => Some(inst),
            Known::Argument(_) => None,
        }
    }

    /// `findConstantFor(V)`.
    fn find_constant_for(
        &self,
        operand: Operand,
    ) -> Option<ConstantId> {
        match operand {
            Operand::Constant(constant) => Some(constant),
            Operand::Value(value) => self
                .solver
                .constant_or_null(value)
                .or_else(|| self.known_constants.get(&self.known_of(operand)?).copied()),
            Operand::Block(_) => None,
        }
    }

    /// `canEliminateSuccessor(BB, Succ)`.
    fn can_eliminate_successor(
        &self,
        block: BlockId,
        succ: BlockId,
    ) -> bool {
        let max = self.env.limits.max_block_predecessors as usize;
        self.env
            .function
            .predecessor_edges(succ)
            .into_iter()
            .enumerate()
            .all(|(at, pred)| at < max && (pred == block || pred == succ || !self.is_block_executable(pred)))
    }

    /// `estimateBasicBlocks(WorkList)`: the code size of the blocks that die
    /// with the ones in `work_list`, and of their successors only they reach.
    fn estimate_basic_blocks(
        &mut self,
        mut work_list: Vec<BlockId>,
    ) -> Cost {
        let function = self.env.function;
        let mut code_size = Cost::FREE;
        while let Some(block) = work_list.pop() {
            debug_assert!(self.solver.is_block_executable(block), "BB already found dead by IPSCCP!");
            if !self.dead_blocks.insert(block) {
                continue;
            }
            for inst in function.iter_block(block) {
                // If it's a known constant we have already accounted for it.
                if self.known_constants.contains_key(&Known::Instruction(inst)) {
                    continue;
                }
                code_size = code_size + self.cost_of(inst, CostKind::CodeSize);
            }
            // Keep adding dead successors to the list as long as they are
            // executable and only reachable from dead blocks.
            for succ in function.successor_edges(block) {
                if self.is_block_executable(succ) && self.can_eliminate_successor(block, succ) {
                    work_list.push(succ);
                }
            }
        }
        code_size
    }

    /// `getCodeSizeSavingsForUser(User, Use, C)`: `use_` is the value that
    /// became constant and its constant; none for a pending phi.
    fn code_size_savings_for_user(
        &mut self,
        user: InstId,
        use_: Option<(Known, ConstantId)>,
    ) -> Cost {
        let function = self.env.function;
        let key = Known::Instruction(user);
        // We have already propagated a constant for this user.
        if self.known_constants.contains_key(&key) {
            return Cost::FREE;
        }
        // Cache the entry before visiting.
        self.last_visited = use_.map(|(used, constant)| (used, *self.known_constants.entry(used).or_insert(constant)));

        let instruction = function.instruction(user);
        let mut code_size = Cost::FREE;
        let constant = match &instruction.opcode {
            Opcode::Switch => {
                code_size = self.estimate_switch_inst(user);
                use_.expect("a switch is reached through its condition").1
            }
            Opcode::Br if instruction.operands.len() == 3 => {
                code_size = self.estimate_cond_br_inst(user);
                use_.expect("a branch is reached through its condition").1
            }
            _ => match self.visit(user) {
                Some(constant) => constant,
                None => return Cost::FREE,
            },
        };
        // Even though it doesn't make sense to bind switch and branch
        // instructions with a constant, unlike any other instruction type, it
        // prevents estimating their bonus multiple times.
        self.known_constants.entry(key).or_insert(constant);

        code_size = code_size + self.cost_of(user, CostKind::CodeSize);

        if let Some(result) = instruction.result {
            for one in function.users(result).iter() {
                if one.user != user && self.is_executable_inst(one.user) {
                    code_size = code_size + self.code_size_savings_for_user(one.user, Some((key, constant)));
                }
            }
        }
        code_size
    }

    /// `estimateSwitchInst(I)`.
    fn estimate_switch_inst(
        &mut self,
        inst: InstId,
    ) -> Cost {
        let function = self.env.function;
        let (used, constant) = self.last_visited.expect("Invalid iterator!");
        let operands = &function.instruction(inst).operands;
        if self.known_of(operands[0]) != Some(used) {
            return Cost::FREE;
        }
        let LatticeConstant::Int { bits, .. } = LatticeConstant::of(self.env.context, constant) else {
            return Cost::FREE;
        };
        let (Operand::Block(default), cases) = (operands[1], &operands[2..]) else { unreachable!("a switch") };
        let case_of = |pair: &[Operand]| match (pair[0], pair[1]) {
            (Operand::Constant(value), Operand::Block(block)) => (LatticeConstant::of(self.env.context, value), block),
            _ => unreachable!("a case"),
        };
        let succ = cases
            .chunks_exact(2)
            .map(case_of)
            .find(|(value, _)| {
                matches!(
                    value,
                    LatticeConstant::Int { bits: case, .. } if *case == bits
                )
            })
            .map_or(default, |(_, block)| block);
        // Initialize the worklist with the dead basic blocks. These are the
        // destination labels which are different from the one corresponding
        // to `constant`. They should be executable and have a unique
        // predecessor.
        let parent = function.parent(inst).expect("a placed switch");
        let work_list = cases
            .chunks_exact(2)
            .map(|pair| case_of(pair).1)
            .filter(|&block| {
                block != succ && self.is_block_executable(block) && self.can_eliminate_successor(parent, block)
            })
            .collect();
        self.estimate_basic_blocks(work_list)
    }

    /// `estimateCondBrInst(I)`.
    fn estimate_cond_br_inst(
        &mut self,
        inst: InstId,
    ) -> Cost {
        let function = self.env.function;
        let (used, constant) = self.last_visited.expect("Invalid iterator!");
        let operands = &function.instruction(inst).operands;
        if self.known_of(operands[0]) != Some(used) {
            return Cost::FREE;
        }
        // The dead successor: the false one for a true condition.
        let Operand::Block(succ) = operands[1 + usize::from(is_one_value(self.env.context, constant))] else {
            unreachable!("a branch target")
        };
        // Initialize the worklist with the dead successor as long as it is
        // executable and has a unique predecessor.
        let parent = function.parent(inst).expect("a placed branch");
        let mut work_list = Vec::new();
        if self.is_block_executable(succ) && self.can_eliminate_successor(parent, succ) {
            work_list.push(succ);
        }
        self.estimate_basic_blocks(work_list)
    }

    /// `InstVisitor::visit`: the constant `inst` folds to, if the value it
    /// was reached through (`last_visited`) is known.
    fn visit(
        &mut self,
        inst: InstId,
    ) -> Option<ConstantId> {
        match &self.env.function.instruction(inst).opcode {
            Opcode::Phi => self.visit_phi(inst),
            Opcode::Freeze => self.visit_freeze(inst),
            Opcode::Call(_) | Opcode::Invoke(_) => self.visit_call_base(inst),
            Opcode::Load { .. } => self.visit_load_inst(inst),
            Opcode::GetElementPtr { .. } => self.visit_get_element_ptr_inst(inst),
            Opcode::Select => self.visit_select_inst(inst),
            Opcode::Cast(_) => self.visit_cast_inst(inst),
            Opcode::ICmp(_) | Opcode::FCmp(_) => self.visit_cmp_inst(inst),
            Opcode::FNeg => self.visit_unary_operator(inst),
            Opcode::Binary(_) => self.visit_binary_operator(inst),
            _ => None,
        }
    }

    /// The operand and constant of the use being visited.
    fn last(&self) -> (Known, ConstantId) {
        self.last_visited.expect("Invalid iterator!")
    }

    /// `discoverTransitivelyIncomingValues(Const, Root, TransitivePHIs)`:
    /// whether every constant that feeds `root` through phis is `constant`.
    fn discover_transitively_incoming_values(
        &self,
        constant: ConstantId,
        root: InstId,
        transitive_phis: &mut IdSet<InstId>,
    ) -> bool {
        let function = self.env.function;
        let limits = self.env.limits;
        let mut work_list = vec![root];
        let mut iterations = 0;
        while let Some(phi) = work_list.pop() {
            iterations += 1;
            let incoming = function.instruction(phi).operands.chunks_exact(2);
            if iterations > limits.max_discovery_iterations || incoming.len() > limits.max_incoming_phi_values as usize
            {
                return false;
            }
            if !transitive_phis.insert(phi) {
                continue;
            }
            for pair in incoming {
                // Disregard self-references and dead incoming values.
                if let Some(inst) = self.instruction_of(pair[0])
                    && (inst == phi || !self.is_incoming_block_executable(pair[1]))
                {
                    continue;
                }
                if let Some(found) = self.find_constant_for(pair[0]) {
                    // Not all incoming values are the same constant. Bail
                    // immediately.
                    if found != constant {
                        return false;
                    }
                    continue;
                }
                match self.instruction_of(pair[0]) {
                    Some(inst) if function.instruction(inst).opcode == Opcode::Phi => work_list.push(inst),
                    // We can't reason about anything else.
                    _ => return false,
                }
            }
        }
        true
    }

    fn is_incoming_block_executable(
        &self,
        block: Operand,
    ) -> bool {
        matches!(
            block,
            Operand::Block(block) if self.is_block_executable(block)
        )
    }

    /// `visitPHINode(I)`.
    fn visit_phi(
        &mut self,
        inst: InstId,
    ) -> Option<ConstantId> {
        let function = self.env.function;
        let incoming = function.instruction(inst).operands.chunks_exact(2);
        if incoming.len() > self.env.limits.max_incoming_phi_values as usize {
            return None;
        }
        let inserted = self.visited_phis.insert(inst);
        let mut constant = None;
        let mut have_seen_incoming_phi = false;
        for pair in incoming {
            // Disregard self-references and dead incoming values.
            if let Some(one) = self.instruction_of(pair[0])
                && (one == inst || !self.is_incoming_block_executable(pair[1]))
            {
                continue;
            }
            if let Some(found) = self.find_constant_for(pair[0]) {
                // Not all incoming values are the same constant. Bail
                // immediately.
                if *constant.get_or_insert(found) != found {
                    return None;
                }
                continue;
            }
            if inserted {
                // First time we are seeing this phi. We will retry later,
                // after all the constant arguments have been propagated. Bail
                // for now.
                self.pending_phis.push(inst);
                return None;
            }
            let is_phi =
                self.instruction_of(pair[0]).is_some_and(|one| function.instruction(one).opcode == Opcode::Phi);
            if is_phi {
                // Perhaps it is a Transitive Phi. We will confirm later.
                have_seen_incoming_phi = true;
                continue;
            }
            // We can't reason about anything else.
            return None;
        }
        let constant = constant?;
        if !have_seen_incoming_phi {
            return Some(constant);
        }
        let mut transitive_phis = IdSet::new();
        self.discover_transitively_incoming_values(constant, inst, &mut transitive_phis).then_some(constant)
    }

    /// `visitFreezeInst(I)`: `isGuaranteedNotToBeUndefOrPoison` is
    /// `constant_fold_inst_operands_at`'s answer for a `freeze`.
    fn visit_freeze(
        &mut self,
        inst: InstId,
    ) -> Option<ConstantId> {
        let (_, constant) = self.last();
        let (context, env) = (self.env.context, self.fold_env());
        constantfolding::constant_fold_inst_operands_at(context, env, self.env.function, inst, &[constant])
    }

    /// `visitCallBase(I)`: every argument is a constant and the callee folds
    /// with them.
    fn visit_call_base(
        &mut self,
        inst: InstId,
    ) -> Option<ConstantId> {
        let function = self.env.function;
        let (callee, arguments) = function.instruction(inst).operands.split_last()?;
        let Operand::Constant(callee) = *callee else { return None };
        let context = self.env.context;
        // `isa<MetadataAsValue>(V)`: a constrained intrinsic's rounding mode or
        // exception behaviour.
        let is_metadata = |one: &Operand| {
            matches!(
                one,
                Operand::Constant(id) if matches!(context.get(*id).kind, ConstantKind::MetadataString(_))
            )
        };
        if arguments.iter().any(is_metadata) {
            return None;
        }
        let mut constants = arguments.iter().map(|&one| self.find_constant_for(one)).collect::<Option<Vec<_>>>()?;
        constants.push(callee);
        constantfolding::constant_fold_inst_operands_at(self.env.context, self.fold_env(), function, inst, &constants)
    }

    /// `visitLoadInst(I)`.
    fn visit_load_inst(
        &mut self,
        inst: InstId,
    ) -> Option<ConstantId> {
        let (_, pointer) = self.last();
        let env = &self.env;
        if matches!(
            env.context.get(pointer).kind,
            ConstantKind::Null | ConstantKind::Zero
        ) {
            return None;
        }
        let ty = env.function.instruction(inst).ty;
        constantfolding::constant_fold_load_from_const_ptr(env.context, env.layout, env.globals, pointer, ty)
    }

    /// `visitGetElementPtrInst(I)`: every operand is a constant.
    fn visit_get_element_ptr_inst(
        &mut self,
        inst: InstId,
    ) -> Option<ConstantId> {
        let function = self.env.function;
        let constants = function
            .instruction(inst)
            .operands
            .iter()
            .map(|&one| self.find_constant_for(one))
            .collect::<Option<Vec<_>>>()?;
        constantfolding::constant_fold_inst_operands_at(self.env.context, self.fold_env(), function, inst, &constants)
    }

    /// `visitSelectInst(I)`.
    fn visit_select_inst(
        &mut self,
        inst: InstId,
    ) -> Option<ConstantId> {
        let (used, constant) = self.last();
        let &[condition, if_true, if_false] = &self.env.function.instruction(inst).operands[..] else {
            unreachable!("a select")
        };
        let context = self.env.context;
        if self.known_of(condition) == Some(used) {
            return self.find_constant_for(if is_null_value(context, constant) { if_false } else { if_true });
        }
        let condition = self.find_constant_for(condition)?;
        let picked = (self.known_of(if_true) == Some(used) && is_one_value(context, condition))
            || (self.known_of(if_false) == Some(used) && is_null_value(context, condition));
        picked.then_some(constant)
    }

    /// `visitCastInst(I)`.
    fn visit_cast_inst(
        &mut self,
        inst: InstId,
    ) -> Option<ConstantId> {
        let (_, constant) = self.last();
        let instruction = self.env.function.instruction(inst);
        let Opcode::Cast(op) = instruction.opcode else { unreachable!("a cast") };
        constantfolding::constant_fold_cast_operand(self.env.context, self.env.layout, op, constant, instruction.ty)
    }

    /// `visitCmpInst(I)`: the other operand's constant, else the solver's
    /// lattice for it.
    fn visit_cmp_inst(
        &mut self,
        inst: InstId,
    ) -> Option<ConstantId> {
        let (used, constant) = self.last();
        let (context, layout, globals) = (self.env.context, self.env.layout, self.env.globals);
        let instruction = self.env.function.instruction(inst);
        let const_on_rhs = self.known_of(instruction.operands[1]) == Some(used);
        let other_operand = instruction.operands[usize::from(!const_on_rhs)];
        // Operands in the order of the instruction.
        let ordered = |other| if const_on_rhs { (other, constant) } else { (constant, other) };
        if let Some(other) = self.find_constant_for(other_operand) {
            let (lhs, rhs) = ordered(other);
            return match instruction.opcode {
                Opcode::ICmp(pred) => {
                    constantfolding::constant_fold_compare_inst_operands(context, globals, layout, pred, lhs, rhs)
                }
                Opcode::FCmp(pred) => compare_float(context, pred, lhs, rhs),
                _ => unreachable!("a compare"),
            };
        }
        // If we haven't found Other to be a specific constant value, we may
        // still be able to constant fold using information from the lattice
        // value. A float's lattice is never a range or a not-constant, so an
        // `fcmp` ends here.
        let Opcode::ICmp(pred) = instruction.opcode else { return None };
        let Operand::Value(other) = other_operand else { return None };
        let const_lv = ValueLatticeElement::get(&LatticeConstant::of(context, constant));
        let other_lv = self.solver.lattice_value(other);
        let (v1, v2) = ordered_pair(const_on_rhs, &const_lv, &other_lv);
        let folded =
            v1.get_compare(pred, v2, &mut |pred, c1, c2| fold_compare(context, globals, layout, pred, c1, c2))?;
        Some(context.int(instruction.ty, i128::from(folded)))
    }

    /// `visitUnaryOperator(I)`.
    fn visit_unary_operator(
        &mut self,
        _inst: InstId,
    ) -> Option<ConstantId> {
        let (_, constant) = self.last();
        constantfolding::constant_fold_unary_op_operand(self.env.context, constant)
    }

    /// `visitBinaryOperator(I)`: `simplifyBinOp` of the known constant and the
    /// other operand, a constant if it has one.
    fn visit_binary_operator(
        &mut self,
        inst: InstId,
    ) -> Option<ConstantId> {
        let (used, constant) = self.last();
        let instruction = self.env.function.instruction(inst);
        let Opcode::Binary(op) = instruction.opcode else { unreachable!("a binary operator") };
        let const_on_rhs = self.known_of(instruction.operands[1]) == Some(used);
        let other_operand = instruction.operands[usize::from(!const_on_rhs)];
        let other = self.find_constant_for(other_operand).map_or(other_operand, Operand::Constant);
        let (lhs, rhs) = ordered_pair(const_on_rhs, Operand::Constant(constant), other);
        let folded = simplify_binop_operands(
            self.env.context,
            self.env.layout,
            self.env.function,
            op,
            Flags::default(),
            lhs,
            rhs,
        );
        match folded {
            Some(Operand::Constant(folded)) => Some(folded),
            _ => None,
        }
    }
}

/// `(known, other)` in the order of the instruction's operands.
fn ordered_pair<T>(
    known_on_rhs: bool,
    known: T,
    other: T,
) -> (T, T) {
    if known_on_rhs { (other, known) } else { (known, other) }
}
