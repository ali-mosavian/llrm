//! Function specialisation. A translation of LLVM's
//! [`FunctionSpecialization.cpp`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Transforms/IPO/FunctionSpecialization.cpp)
//! (d1106deb71cc): inside IPSCCP, a function called with a constant for an
//! argument it was not proven to have is cloned for that constant when the
//! constant folds enough of the body away to pay for the copy.
//!
//! # How it works
//! After the module solve, [`FunctionSpecializer::run`] takes each candidate
//! function (a body of at least `funcspec-min-function-size` instructions
//! that the solve reached) and each call to it that passes a constant for an
//! overdefined argument. The calls that pass the same constants make one
//! candidate specialisation, scored by the code size and latency the constants
//! fold away ([`InstCostVisitor`]) and by the inlining an indirect call
//! becoming direct allows. The best `candidates * funcspec-max-clones` are
//! cloned, their calls redirected, and the solve resumed on the clones with
//! the argument known.
//!
//! ```text
//!  f(p, 4) f(q, 4)  ==>  f.specialized.1(p) f.specialized.1(q)   (x = 4 inside)
//! ```
//!
//! # Example
//! `define i32 @f(i32 %x, i32 %y)` called as `f(%a, 4)` and `f(%b, 4)` with
//! `%x` overdefined and `%y` the constant 4: the body folds with `%y` = 4, so
//! the calls go to `@f.specialized.1(%a)` and `@f.specialized.1(%b)`. The pass
//! is off here; what the constants save is checked by the unit tests of
//! [`crate::instcostvisitor`] against the pin.
//!
//! # DEVIATEs
//! None yet; see the module's tests for what is ported.
//!
//! # See also
//! - Uses: [`crate::sccpsolver`]
//! - Used by: [`crate::ipsccp`]

/// The `cl::opt`s of the pass, with the pin's defaults.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Options {
    /// `force-specialization`.
    pub force: bool,
    /// `funcspec-max-iters` (`SCCP.cpp`): how often the specializer runs.
    pub max_iters: u32,
    /// `funcspec-max-clones`.
    pub max_clones: u32,
    /// `funcspec-max-discovery-iterations`.
    pub max_discovery_iterations: u32,
    /// `funcspec-max-incoming-phi-values`.
    pub max_incoming_phi_values: u32,
    /// `funcspec-max-block-predecessors`.
    pub max_block_predecessors: u32,
    /// `funcspec-min-function-size`.
    pub min_function_size: u32,
    /// `funcspec-max-codesize-growth`.
    pub max_code_size_growth: u32,
    /// `funcspec-min-codesize-savings`, percent.
    pub min_code_size_savings: u32,
    /// `funcspec-min-latency-savings`, percent.
    pub min_latency_savings: u32,
    /// `funcspec-min-inlining-bonus`, percent.
    pub min_inlining_bonus: u32,
    /// `funcspec-on-address`.
    pub on_address: bool,
    /// `funcspec-for-literal-constant`.
    pub literal_constant: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            force: false,
            max_iters: 10,
            max_clones: 3,
            max_discovery_iterations: 100,
            max_incoming_phi_values: 8,
            max_block_predecessors: 2,
            min_function_size: 500,
            max_code_size_growth: 3,
            min_code_size_savings: 20,
            min_latency_savings: 20,
            min_inlining_bonus: 300,
            on_address: false,
            literal_constant: true,
        }
    }
}

use std::cell::OnceCell;

use llrm_analysis::blockfreq::BlockFrequencies as Bfi;
use llrm_mir::codemetrics::{self, CodeMetrics, Query as MetricsQuery};
use llrm_mir::context::Constant;
use llrm_mir::context::GlobalId;
use llrm_mir::context::{ConstantExpr, ConstantId, ConstantKind, Context};
use llrm_mir::datalayout::DataLayout;
use llrm_mir::memory::Callees;
use llrm_mir::module::Module;
use llrm_mir::module::{BlockId, ValueId};
use llrm_mir::module::{GlobalKind, GlobalValue, InstId, Linkage, Operand};
use llrm_mir::opcode::{Attribute, Opcode};
use llrm_mir::tti::Tti;
use llrm_mir::valuelattice::ValueLatticeElement;
use llrm_mir::valuetracking::AssumptionCache;
use llrm_support::hash::{HashMap, HashSet};

use crate::instcostvisitor::{BlockFrequencies, InstCostVisitor, SolverView, VisitorEnv, VisitorLimits};
use crate::predicateinfo::PredicateInfo;
use crate::sccp::remove_ssa_copies;
use crate::sccpsolver::{ModuleEnv, Solver, Suspended, is_overdefined};

/// `ArgInfo`: a formal argument (its index) and the constant it is given.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ArgInfo {
    pub formal: u32,
    pub actual: ConstantId,
}

/// `SpecSig`: the arguments of one specialisation, in formal order.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq)]
pub struct SpecSig {
    pub args: Vec<ArgInfo>,
}

/// `Spec`: a candidate specialisation of `function`.
#[derive(Clone, Debug)]
pub struct Spec {
    pub function: GlobalId,
    pub sig: SpecSig,
    /// The direct calls that pass exactly `sig`, as (caller, call).
    pub call_sites: Vec<(GlobalId, InstId)>,
    pub clone: Option<GlobalId>,
    pub score: u32,
    /// `CodeSize`: the size of the specialised function.
    pub code_size: u32,
}

/// The direct calls of each function and the functions whose address is
/// taken: what `F->users()` is in the pin, which MIR constants have no list of.
#[derive(Default)]
pub struct Users {
    pub calls: HashMap<GlobalId, Vec<(GlobalId, InstId)>>,
    pub address_taken: HashSet<GlobalId>,
}

impl Users {
    /// `F->users()` over the direct calls: the order LLVM's use list has for
    /// a module read from text. A use is pushed on the head of the list, so
    /// the calls after the definition come newest first; the calls before it
    /// were uses of a forward reference, moved over by
    /// `replaceAllUsesWith` oldest first and left behind the rest. A module
    /// a pass made has no such order to follow; its scan order stands in
    /// (verified on `function-specialization.ll`, whose plus/minus swap
    /// names with the definition's place).
    pub fn in_use_order(
        &self,
        callee: GlobalId,
    ) -> Vec<(GlobalId, InstId)> {
        let Some(calls) = self.calls.get(&callee) else { return Vec::new() };
        let (before, after): (Vec<_>, Vec<_>) = calls.iter().copied().partition(|&(caller, _)| caller.0 < callee.0);
        after.into_iter().rev().chain(before).collect()
    }

    /// One scan of every body (and every initializer).
    pub fn of(
        context: &Context,
        globals: &[GlobalValue],
    ) -> Self {
        let mut users = Users::default();
        let named = |id: ConstantId| match context.get(id).kind {
            ConstantKind::Global(global) => Some(global),
            _ => None,
        };
        let mut nested: Vec<ConstantId> = Vec::new();
        for (at, global) in globals.iter().enumerate() {
            match &global.kind {
                GlobalKind::Variable(variable) => nested.extend(variable.initializer),
                GlobalKind::Function(function) => {
                    let caller = GlobalId(at as u32);
                    for (_, inst) in function.walk() {
                        let instruction = function.instruction(inst);
                        let call = matches!(instruction.opcode, Opcode::Call(_) | Opcode::Invoke(_));
                        let last = instruction.operands.len().wrapping_sub(1);
                        for (index, &operand) in instruction.operands.iter().enumerate() {
                            let Operand::Constant(id) = operand else { continue };
                            match named(id) {
                                Some(callee) if call && index == last => {
                                    users.calls.entry(callee).or_default().push((caller, inst));
                                }
                                Some(global) => {
                                    users.address_taken.insert(global);
                                }
                                None => nested.push(id),
                            }
                        }
                    }
                }
            }
        }
        while let Some(id) = nested.pop() {
            match &context.get(id).kind {
                ConstantKind::Global(global) => {
                    users.address_taken.insert(*global);
                }
                ConstantKind::Aggregate(members) => nested.extend(members),
                ConstantKind::Expr(ConstantExpr::GetElementPtr { operands, .. }) => nested.extend(operands),
                ConstantKind::Expr(ConstantExpr::Cast { value, .. }) => nested.push(*value),
                _ => {}
            }
        }
        users
    }
}

/// The calls in `function` whose called operand is `argument` and whose
/// function type is `ty`.
fn calls_through(
    function: &llrm_mir::module::Function,
    argument: ValueId,
    ty: llrm_mir::types::TypeId,
) -> Vec<InstId> {
    function
        .users(argument)
        .iter()
        .filter_map(|one| {
            let instruction = function.instruction(one.user);
            let (Opcode::Call(info) | Opcode::Invoke(info)) = &instruction.opcode else { return None };
            let last = instruction.operands.len() - 1;
            (one.index as usize == last && info.function_type == ty).then_some(one.user)
        })
        .collect()
}

/// `F.onlyReadsMemory()`: `readonly`, `readnone`, or `memory(...)` that only
/// reads.
fn has_only_reads_memory(attrs: &[Attribute]) -> bool {
    has_flag(attrs, "readonly")
        || has_flag(attrs, "readnone")
        || attrs.iter().any(|one| {
            matches!(
                one,
                Attribute::Memory(rows) if rows.iter().all(|(_, access)| matches!(access.as_str(), "read" | "none"))
            )
        })
}

fn has_flag(
    attrs: &[Attribute],
    name: &str,
) -> bool {
    attrs
        .iter()
        .any(
            |one| matches!(
                one,
                Attribute::Flag(flag) | Attribute::Int(flag, _) | Attribute::Type(flag, _) if flag == name
            ),
        )
}

/// `FunctionSpecializer`.
pub struct FunctionSpecializer {
    pub options: Options,
    /// `Specializations`: the clones made; they are not specialised again.
    pub specializations: HashSet<GlobalId>,
    /// `DeadFunctions`, in the order they were found.
    pub dead_functions: Vec<GlobalId>,
    /// `FunctionGrowth`.
    pub function_growth: HashMap<GlobalId, u32>,
    /// `NGlobals`: the `specialized.arg.N` globals made.
    pub globals_made: u32,
    /// The inlining bonus of (function, formal, called function), priced
    /// with the whole module in hand (the solver holds it mutably while it
    /// plans).
    bonus: HashMap<(GlobalId, u32, GlobalId), u32>,
    /// Bonuses a plan asked for and did not have: the plan is made again
    /// once they are priced.
    bonus_missing: Vec<(GlobalId, u32, GlobalId)>,
    /// Recursive functions whose callers' stack constants a plan found
    /// promotable before it chose; promoted, the plan is made again.
    pending_promotions: Vec<GlobalId>,
}

/// An argument of a call that is a stack slot holding one constant: the
/// constant is to be passed as a global.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Promotion {
    pub caller: GlobalId,
    pub call: InstId,
    pub argument: usize,
    pub constant: ConstantId,
}

impl FunctionSpecializer {
    pub fn new(options: Options) -> Self {
        Self {
            options,
            specializations: HashSet::default(),
            dead_functions: Vec::new(),
            function_growth: HashMap::default(),
            globals_made: 0,
            bonus: HashMap::default(),
            bonus_missing: Vec::new(),
            pending_promotions: Vec::new(),
        }
    }

    /// `isDeadFunction`.
    pub fn is_dead_function(
        &self,
        id: GlobalId,
    ) -> bool {
        self.dead_functions.contains(&id)
    }

    /// `isCandidateFunction`.
    pub fn is_candidate_function(
        &self,
        solver: &mut Solver,
        id: GlobalId,
    ) -> bool {
        let global = &solver.globals()[id.0 as usize];
        let Some(function) = global.function() else { return false };
        if function.is_declaration() || function.parameters().is_empty() {
            return false;
        }
        // `isInterposable`: not what the definition is when it is linked.
        if matches!(
            global.linkage,
            Linkage::Weak | Linkage::LinkOnce | Linkage::ExternWeak | Linkage::Common
        )
            || has_flag(&function.attrs, "noipa")
        {
            return false;
        }
        // `hasOptSize` (no profile, so `shouldOptimizeForSize` adds nothing).
        if has_flag(&function.attrs, "noduplicate")
            || has_flag(&function.attrs, "optsize")
            || has_flag(&function.attrs, "minsize")
            || self.specializations.contains(&id)
        {
            return false;
        }
        let entry = function.entry().expect("a body");
        // A function that is not executable is not worth specialising.
        if !solver.is_block_executable_in(id, entry) {
            return false;
        }
        // It wastes time to specialise a function which would get inlined
        // finally.
        !has_flag(&solver.globals()[id.0 as usize].function().expect("a body").attrs, "alwaysinline")
    }

    /// `getCandidateConstant`: the constant `operand` of a call in `caller`
    /// is, or the solver found it to be.
    pub fn get_candidate_constant(
        &self,
        solver: &mut Solver,
        caller: GlobalId,
        operand: Operand,
    ) -> Option<ConstantId> {
        let constant = match operand {
            Operand::Constant(id) => {
                if matches!(solver.context().get(id).kind, ConstantKind::Poison) {
                    return None;
                }
                id
            }
            Operand::Value(value) => solver.get_constant_or_null_in(caller, value)?,
            Operand::Block(_) => return None,
        };
        let context = solver.context();
        if matches!(context.get(constant).kind, ConstantKind::Poison) {
            return None;
        }
        // Don't specialise on (anything derived from) the address of a
        // non-constant global variable, unless explicitly enabled.
        let is_pointer = matches!(
            context.types.get(context.get(constant).ty),
            llrm_mir::types::Type::Pointer(_)
        );
        if is_pointer
            && !matches!(
                context.get(constant).kind,
                ConstantKind::Null | ConstantKind::Zero
            )
            && let Some(global) = underlying_global(context, constant)
            && let GlobalKind::Variable(variable) = &solver.globals()[global.0 as usize].kind
            && !(variable.constant || self.options.on_address)
        {
            return None;
        }
        Some(constant)
    }
}

/// `getUnderlyingObject` of a constant, when it is a global.
fn underlying_global(
    context: &Context,
    mut id: ConstantId,
) -> Option<GlobalId> {
    loop {
        match &context.get(id).kind {
            ConstantKind::Global(global) => return Some(*global),
            ConstantKind::Expr(ConstantExpr::GetElementPtr { operands, .. }) => id = *operands.first()?,
            ConstantKind::Expr(ConstantExpr::Cast { value, .. }) => id = *value,
            _ => return None,
        }
    }
}

/// What the analysis reads besides the solver.
pub struct Analysis<'e> {
    pub tti: &'e dyn Tti,
    pub layout: &'e DataLayout,
    pub callees: &'e Callees,
}

/// `Solver` as the visitor reads it, for one function.
struct View<'s, 'a> {
    solver: &'s Solver<'a>,
    id: GlobalId,
}

impl SolverView for View<'_, '_> {
    fn is_block_executable(
        &self,
        block: BlockId,
    ) -> bool {
        self.solver.is_block_executable_ro(self.id, block)
    }

    fn lattice_value(
        &self,
        value: ValueId,
    ) -> ValueLatticeElement {
        self.solver.lattice_value_ro(self.id, value)
    }

    fn constant_or_null(
        &self,
        value: ValueId,
    ) -> Option<ConstantId> {
        self.solver.constant_or_null_ro(self.id, value)
    }
}

/// `BlockFrequencyInfo` of a function, computed when first asked
/// (`getLatencySavingsForKnownConstants` is reached late).
struct LazyBfi<'a> {
    context: &'a llrm_mir::context::Context,
    globals: &'a [GlobalValue],
    metadata: &'a [llrm_mir::module::MetadataNode],
    layout: &'a DataLayout,
    function: &'a llrm_mir::module::Function,
    cell: OnceCell<Bfi>,
}

impl LazyBfi<'_> {
    fn get(&self) -> &Bfi {
        self.cell.get_or_init(|| {
            let bpi = llrm_analysis::bpi::BranchProbabilityInfo::of(
                llrm_analysis::bpi::Module {
                    context: self.context,
                    declarations: self.globals,
                    metadata: self.metadata,
                    layout: self.layout,
                },
                self.function,
            );
            Bfi::of_bpi(self.function, &bpi)
        })
    }
}

impl BlockFrequencies for LazyBfi<'_> {
    fn block_freq(
        &self,
        block: BlockId,
    ) -> u64 {
        self.get().get_block_freq(block).get_frequency()
    }

    fn entry_freq(&self) -> u64 {
        self.get().get_entry_freq().get_frequency()
    }
}

/// The pass's per-function memo and the analysis state that outlives one run.
#[derive(Default)]
pub struct Memo {
    /// `FunctionMetrics`.
    pub metrics: HashMap<GlobalId, CodeMetrics>,
    /// The functions analysed for the first time in the current `run`: a plan
    /// made again within one run still sees them as new (`Inserted`).
    fresh: HashSet<GlobalId>,
    /// The recursive functions whose stack constants this run already
    /// promoted.
    promoted: HashSet<GlobalId>,
}

impl FunctionSpecializer {
    /// `CodeMetrics` of `id`, analysed once.
    fn metrics_of(
        &self,
        memo: &mut Memo,
        solver: &Solver,
        users: &Users,
        analysis: &Analysis,
        id: GlobalId,
    ) -> (bool, CodeMetrics) {
        if let Some(found) = memo.metrics.get(&id) {
            return (memo.fresh.contains(&id), found.clone());
        }
        memo.fresh.insert(id);
        let (context, globals, metadata) = (solver.context(), solver.globals(), solver.metadata());
        let function = globals[id.0 as usize].function().expect("a body");
        let assumes = AssumptionCache::of(context, globals, metadata, function).assumes;
        let effects_free = |inst: InstId| llrm_mir::memory::only_value(context, analysis.callees, function, inst);
        let eph = codemetrics::collect_ephemeral_values(function, &effects_free, &assumes, &|_| true);
        let live_uses = |callee: GlobalId| {
            users.calls.get(&callee).map_or(0, Vec::len) + usize::from(users.address_taken.contains(&callee))
        };
        let has_one_live_use = |callee: GlobalId| live_uses(callee) == 1;
        let query = MetricsQuery {
            tti: analysis.tti,
            context,
            layout: analysis.layout,
            globals,
            this: Some(id),
            has_one_live_use: &has_one_live_use,
        };
        let mut metrics = CodeMetrics::default();
        for &block in function.layout() {
            metrics.analyze_basic_block(&query, function, block, &eph, false);
        }
        memo.metrics.insert(id, metrics.clone());
        (true, metrics)
    }

    /// `getInliningBonus`: only a constant that is a function can make an
    /// indirect call direct. Priced by [`Run::price_bonuses`] when missing.
    fn get_inlining_bonus(
        &mut self,
        solver: &Solver,
        id: GlobalId,
        formal: u32,
        actual: ConstantId,
    ) -> u32 {
        let context = solver.context();
        let mut constant = actual;
        while let ConstantKind::Expr(ConstantExpr::Cast { value, .. }) = &context.get(constant).kind {
            constant = *value;
        }
        let ConstantKind::Global(called) = context.get(constant).kind else { return 0 };
        if solver.globals()[called.0 as usize].function().is_none() {
            return 0;
        }
        let function = solver.globals()[id.0 as usize].function().expect("a body");
        let argument = function.parameters()[formal as usize];
        let called_ty = solver.globals()[called.0 as usize].function().expect("a body").ty;
        let users: Vec<_> = function.users(argument).iter().map(|one| (one.user, one.index)).collect();
        llrm_support::debug!(
            "function-specialization",
            "bonus: called type {called_ty:?}, users of the formal {users:?}, calls {:?}",
            calls_through(function, argument, called_ty)
        );
        if calls_through(function, argument, called_ty).is_empty() {
            return 0;
        }
        let key = (id, formal, called);
        match self.bonus.get(&key) {
            Some(&bonus) => bonus,
            None => {
                if !self.bonus_missing.contains(&key) {
                    self.bonus_missing.push(key);
                }
                0
            }
        }
    }

    /// `getPromotableAlloca` and `getConstantStackValue`: the integer constant
    /// stored once to the stack slot `pointer` that `call` reads.
    fn get_constant_stack_value(
        &self,
        solver: &mut Solver,
        caller: GlobalId,
        call: InstId,
        pointer: Operand,
    ) -> Option<ConstantId> {
        let Operand::Value(slot) = pointer else { return None };
        let body = solver.globals()[caller.0 as usize].function().expect("a body");
        let llrm_mir::module::ValueDef::Instruction(def) = body.value(slot).def else { return None };
        if !matches!(body.instruction(def).opcode, Opcode::Alloca { .. }) {
            return None;
        }
        let mut stored = None;
        for user in body.users(slot) {
            // The use in the call is what this checks.
            if user.user == call {
                continue;
            }
            let instruction = body.instruction(user.user);
            let Opcode::Store { volatile, .. } = instruction.opcode else { return None };
            // A duplicate store or the slot's address stored.
            if stored.is_some() || volatile || user.index != 1 {
                return None;
            }
            stored = Some(instruction.operands[0]);
        }
        let constant = self.get_candidate_constant(solver, caller, stored?)?;
        solver.context().types.int_bits(solver.context().get(constant).ty).is_some().then_some(constant)
    }

    /// `promoteConstantStackValues`: the calls of `id` that pass a read-only
    /// stack slot holding one constant.
    fn find_promotions(
        &self,
        solver: &mut Solver,
        users: &Users,
        id: GlobalId,
    ) -> Vec<Promotion> {
        let mut found = Vec::new();
        for (caller, call) in users.in_use_order(id) {
            let body = solver.globals()[caller.0 as usize].function().expect("a body");
            let block = body.parent(call).expect("a call");
            if !solver.is_block_executable_in(caller, block) {
                continue;
            }
            let instruction = body.instruction(call);
            let (Opcode::Call(info) | Opcode::Invoke(info)) = &instruction.opcode else { continue };
            let callee = solver.globals()[id.0 as usize].function().expect("a body");
            let arguments = llrm_mir::valuetracking::pattern::call_arguments(instruction).to_vec();
            for (index, &argument) in arguments.iter().enumerate() {
                let reads_only = |attrs: &[Attribute]| has_flag(attrs, "readonly") || has_flag(attrs, "readnone");
                let read_only = info.argument_attrs.get(index).is_some_and(|one| reads_only(one))
                    || callee.parameter_attrs.get(index).is_some_and(|one| reads_only(one));
                let is_pointer = match argument {
                    Operand::Value(value) => {
                        matches!(
                            solver.context().types.get(body.value(value).ty),
                            llrm_mir::types::Type::Pointer(_)
                        )
                    }
                    _ => false,
                };
                if !read_only || !is_pointer {
                    continue;
                }
                if let Some(constant) = self.get_constant_stack_value(solver, caller, call, argument) {
                    found.push(Promotion { caller, call, argument: index, constant });
                }
            }
        }
        found
    }

    /// `isArgumentInteresting`.
    fn is_argument_interesting(
        &self,
        solver: &mut Solver,
        id: GlobalId,
        index: u32,
    ) -> bool {
        let function = solver.globals()[id.0 as usize].function().expect("a body");
        let argument = function.parameters()[index as usize];
        // No point in specialisation if the argument is unused.
        if function.users(argument).is_empty() {
            return false;
        }
        let context = solver.context();
        let ty = function.value(argument).ty;
        let is_pointer = matches!(context.types.get(ty), llrm_mir::types::Type::Pointer(_));
        let is_struct = context.types.fields(ty).is_some();
        let is_scalar =
            context.types.int_bits(ty).is_some() || matches!(context.types.get(ty), llrm_mir::types::Type::Float(_));
        if !is_pointer && (!self.options.literal_constant || (!is_scalar && !is_struct)) {
            return false;
        }
        // The solver does not record an argument constructed on the stack.
        let param_attrs = function.parameter_attrs.get(index as usize).map_or(&[][..], Vec::as_slice);
        if has_flag(param_attrs, "byval") && !has_only_reads_memory(&function.attrs) {
            return false;
        }
        // For non-argument-tracked functions every argument is overdefined.
        if !solver.is_argument_tracked_function(id) {
            return true;
        }
        if is_struct {
            return solver.struct_lattice_overdefined_in(id, argument);
        }
        crate::sccpsolver::is_overdefined(&solver.lattice_value_in(id, argument))
    }

    /// `findSpecializations`: the candidates of `id` into `all`; whether
    /// there are any.
    #[allow(clippy::too_many_arguments)]
    fn find_specializations(
        &mut self,
        solver: &mut Solver,
        users: &Users,
        analysis: &Analysis,
        id: GlobalId,
        func_size: u32,
        all: &mut Vec<Spec>,
        spec_map: &mut HashMap<GlobalId, (usize, usize)>,
    ) -> bool {
        let mut unique: HashMap<SpecSig, usize> = HashMap::default();
        let count = solver.globals()[id.0 as usize].function().expect("a body").parameters().len() as u32;
        let interesting: Vec<u32> =
            (0..count).filter(|&index| self.is_argument_interesting(solver, id, index)).collect();
        if interesting.is_empty() {
            llrm_support::debug!(
                "function-specialization",
                "no interesting arguments in {}",
                solver.globals()[id.0 as usize].name.as_deref().unwrap_or("?")
            );
            return false;
        }
        // `F->users()` runs newest use first.
        let calls = users.in_use_order(id);
        for (caller, call) in calls {
            let all_globals = solver.globals();
            let body = all_globals[caller.0 as usize].function().expect("a body");
            let instruction = body.instruction(call);
            let (Opcode::Call(info) | Opcode::Invoke(info)) = &instruction.opcode else { continue };
            // A call site with `minsize` is not specialised.
            if has_flag(&info.attrs, "minsize") {
                continue;
            }
            // A call that never runs passes nothing worth specialising on.
            let block = body.parent(call).expect("a call is in a block");
            if !solver.is_block_executable_in(caller, block) {
                continue;
            }
            let mut sig = SpecSig::default();
            for &index in &interesting {
                let operand = llrm_mir::valuetracking::pattern::call_arguments(instruction)[index as usize];
                let Some(constant) = self.get_candidate_constant(solver, caller, operand) else { continue };
                sig.args.push(ArgInfo { formal: index, actual: constant });
            }
            if sig.args.is_empty() {
                continue;
            }
            if let Some(&at) = unique.get(&sig) {
                // A recursive call is matched with the best specialisation
                // once all are known.
                if caller != id {
                    all[at].call_sites.push((caller, call));
                }
                continue;
            }
            let globals = solver.globals();
            let function = globals[id.0 as usize].function().expect("a body");
            let growth = self.function_growth.get(&id).copied().unwrap_or(0);
            let view = View { solver: &*solver, id };
            let bfi = LazyBfi {
                context: solver.context(),
                globals,
                metadata: solver.metadata(),
                layout: analysis.layout,
                function,
                cell: OnceCell::new(),
            };
            let env = VisitorEnv {
                context: solver.context(),
                layout: analysis.layout,
                globals,
                tti: analysis.tti,
                function,
                limits: VisitorLimits {
                    max_block_predecessors: self.options.max_block_predecessors,
                    max_incoming_phi_values: self.options.max_incoming_phi_values,
                    max_discovery_iterations: self.options.max_discovery_iterations,
                },
            };
            let mut visitor = InstCostVisitor::new(env, &view, &bfi);
            let mut code_size = 0i64;
            let mut score = 0u32;
            for arg in &sig.args {
                let formal = function.parameters()[arg.formal as usize];
                code_size += visitor.get_code_size_savings_for_arg(formal, arg.actual).value;
                score += self.get_inlining_bonus(solver, id, arg.formal, arg.actual);
            }
            code_size += visitor.get_code_size_savings_from_pending_phis().value;
            let code_size_savings = u32::try_from(code_size).expect("savings are not negative");
            let spec_size = func_size - code_size_savings;
            llrm_support::debug!(
                "function-specialization",
                "spec of {} on {:?}: inlining {score}, size savings {code_size_savings} of {func_size}",
                solver.globals()[id.0 as usize].name.as_deref().unwrap_or("?"),
                sig.args
            );
            let profitable = if self.options.force {
                true
            } else if score > self.options.min_inlining_bonus * func_size / 100 {
                true
            } else if code_size_savings < self.options.min_code_size_savings * func_size / 100 {
                false
            } else {
                let latency = u32::try_from(visitor.get_latency_savings_for_known_constants().value)
                    .expect("savings are not negative");
                if latency < self.options.min_latency_savings * func_size / 100
                    || (growth + spec_size) / func_size > self.options.max_code_size_growth
                {
                    false
                } else {
                    score += code_size_savings.max(latency);
                    true
                }
            };
            if !profitable {
                continue;
            }
            let mut spec = Spec {
                function: id,
                sig: sig.clone(),
                call_sites: Vec::new(),
                clone: None,
                score,
                code_size: spec_size,
            };
            if caller != id {
                spec.call_sites.push((caller, call));
            }
            all.push(spec);
            let at = all.len() - 1;
            unique.insert(sig, at);
            spec_map.entry(id).and_modify(|one| one.1 = at + 1).or_insert((at, at + 1));
        }
        !unique.is_empty()
    }
}

/// What `run` decided: every candidate, the chosen ones in creation order, and
/// each function's range of candidates.
struct Plan {
    all: Vec<Spec>,
    best: Vec<usize>,
    spec_map: HashMap<GlobalId, (usize, usize)>,
}

/// The module and the solve a specialisation run edits and resumes.
pub struct Run<'m> {
    pub module: &'m mut Module,
    pub layout: &'m DataLayout,
    pub tti: &'m dyn Tti,
    pub callees: &'m Callees,
    /// The defined functions the solver has, in its slot order; clones are
    /// added at the end.
    pub ids: &'m mut Vec<GlobalId>,
    pub predicates: &'m mut Vec<PredicateInfo>,
    pub suspended: Option<Suspended>,
}

/// `InlineConstants::IndirectCallThreshold`.
const INDIRECT_CALL_THRESHOLD: i64 = 100;

impl Run<'_> {
    /// Makes each promoted constant an internal constant global
    /// (`specialized.arg.N`) and passes it in the slot's place.
    fn apply_promotions(
        &mut self,
        specializer: &mut FunctionSpecializer,
        promotions: &[Promotion],
    ) {
        for promotion in promotions {
            specializer.globals_made += 1;
            let ty = self.module.context.get(promotion.constant).ty;
            let global = GlobalId(self.module.globals.len() as u32);
            let space = self.module.global(promotion.caller).address_space;
            self.module
                .globals
                .push(
                    GlobalValue {
                        name: format!("specialized.arg.{}", specializer.globals_made).into(),
                        linkage: Linkage::Internal,
                        visibility: llrm_mir::Visibility::Default,
                        unnamed_addr: Default::default(),
                        address_space: space,
                        kind: GlobalKind::Variable(llrm_mir::module::GlobalVariable {
                            ty,
                            constant: true,
                            externally_initialized: false,
                            initializer: Some(promotion.constant),
                            align: None,
                            align_if_free: None,
                        }),
                    },
                );
            let pointer = self.module.context.types.ptr(space);
            let address = self.module.context.constant(Constant { ty: pointer, kind: ConstantKind::Global(global) });
            let GlobalKind::Function(body) = &mut self.module.globals[promotion.caller.0 as usize].kind else {
                continue;
            };
            body.set_operand(promotion.call, promotion.argument, Operand::Constant(address));
        }
    }

    /// Prices the bonuses `plan` asked for: each indirect call of the formal
    /// is priced as a call of the constant function, with the default
    /// threshold raised by the indirect call threshold.
    fn price_bonuses(
        &self,
        specializer: &mut FunctionSpecializer,
    ) {
        let module: &Module = self.module;
        let users = Users::of(&module.context, &module.globals);
        for (id, formal, called) in std::mem::take(&mut specializer.bonus_missing) {
            let caller = module.global(id);
            let body = caller.function().expect("a body");
            let argument = body.parameters()[formal as usize];
            let callee_global = module.global(called);
            let callee = callee_global.function().expect("a body");
            let recursive = users.calls.get(&id).is_some_and(|calls| calls.iter().any(|&(from, _)| from == id));
            let mut params = crate::inlinecost::InlineParams::from_level(2);
            params.default_threshold += INDIRECT_CALL_THRESHOLD;
            let mut bonus = 0i64;
            for call in calls_through(body, argument, callee.ty) {
                let site = crate::inlinecost::Site {
                    module,
                    layout: self.layout,
                    caller: body,
                    caller_id: id,
                    call,
                    callee,
                    callee_id: called,
                    sole_call_to_local: false,
                    callee_calls: users.calls.get(&called).map_or(0, Vec::len) as i64,
                    callee_dies: crate::inlinecost::local_linkage(callee_global.linkage)
                        && !users.address_taken.contains(&called),
                    caller_recursive: recursive,
                    caller_size: crate::inlinecost::CallerSize::Speed,
                    relative_frequency: None,
                    cold_frequency: None,
                    entry_weight: None,
                    planned: None,
                    tti: Some(self.tti),
                };
                // We clamp the bonus for this call to be between zero and the
                // default threshold.
                match crate::inlinecost::inline_cost(&site, params) {
                    crate::inlinecost::InlineCost::Always(_) => bonus += params.default_threshold,
                    crate::inlinecost::InlineCost::Cost { cost, threshold, .. } if threshold - cost > 0 => {
                        bonus += threshold - cost;
                    }
                    _ => {}
                }
            }
            specializer.bonus.insert((id, formal, called), u32::try_from(bonus.max(0)).unwrap_or(u32::MAX));
        }
    }

    /// Resumes the solve one last time for its results.
    pub fn finish(&mut self) -> crate::sccpsolver::ModuleResults {
        self.with_solver_into(|solver| solver.into_module_results())
    }

    fn with_solver_into<R>(
        &mut self,
        f: impl FnOnce(Solver) -> R,
    ) -> R {
        let suspended = self.suspended.take().expect("a solve to resume");
        let Module { context, globals, metadata, .. } = &mut *self.module;
        let functions = self
            .ids
            .iter()
            .zip(self.predicates.iter())
            .map(|(&id, info)| (id, globals[id.0 as usize].function().expect("a body"), info))
            .collect();
        let env = ModuleEnv { context, layout: self.layout, globals, metadata };
        f(Solver::resume(env, functions, suspended))
    }

    /// The solver over the module as it is now, for `f`; the solve is put
    /// aside again after.
    fn with_solver<R>(
        &mut self,
        f: impl FnOnce(&mut Solver) -> R,
    ) -> R {
        let suspended = self.suspended.take().expect("a solve to resume");
        let Module { context, globals, metadata, .. } = &mut *self.module;
        let functions = self
            .ids
            .iter()
            .zip(self.predicates.iter())
            .map(|(&id, info)| (id, globals[id.0 as usize].function().expect("a body"), info))
            .collect();
        let env = ModuleEnv { context, layout: self.layout, globals, metadata };
        let mut solver = Solver::resume(env, functions, suspended);
        let result = f(&mut solver);
        self.suspended = Some(solver.suspend());
        result
    }
}

impl FunctionSpecializer {
    /// `FunctionSpecializer::run` up to the choice: the best specialisations.
    fn plan(
        &mut self,
        solver: &mut Solver,
        users: &Users,
        analysis: &Analysis,
        memo: &mut Memo,
        ids: &[GlobalId],
    ) -> Option<Plan> {
        let mut all: Vec<Spec> = Vec::new();
        let mut spec_map = HashMap::default();
        let mut candidates = 0usize;
        for &id in ids {
            if !self.is_candidate_function(solver, id) {
                continue;
            }
            let (inserted, metrics) = self.metrics_of(memo, solver, users, analysis, id);
            // When specialising literal constants is on, always require
            // functions to be larger than the minimum, to prevent excessive
            // specialisation.
            let noinline = {
                let function = solver.globals()[id.0 as usize].function().expect("a body");
                has_flag(&function.attrs, "noinline")
            };
            let require_min_size = !self.options.force && (self.options.literal_constant || !noinline);
            if metrics.not_duplicatable
                || !metrics.num_insts.valid
                || (require_min_size && metrics.num_insts.value < i64::from(self.options.min_function_size))
            {
                continue;
            }
            if !self.options.literal_constant && !inserted && !metrics.is_recursive {
                continue;
            }
            let size = u32::try_from(metrics.num_insts.value).expect("a positive size");
            assert!(size > 0, "CodeSize should be positive");
            llrm_support::debug!(
                "function-specialization",
                "Specialization cost for {} is {size}",
                solver.globals()[id.0 as usize].name.as_deref().unwrap_or("?")
            );
            if inserted && metrics.is_recursive && memo.promoted.insert(id) {
                self.pending_promotions.push(id);
            }
            if self.find_specializations(solver, users, analysis, id, size, &mut all, &mut spec_map) {
                candidates += 1;
            }
        }
        if candidates == 0 {
            return None;
        }
        let scores: Vec<u32> = all.iter().map(|one| one.score).collect();
        let count = (candidates * self.options.max_clones as usize).min(all.len());
        let best = best_specs(&scores, count);
        Some(Plan { all, best, spec_map })
    }

    /// `createSpecialization`'s clone: the body of `id` without the copies
    /// `PredicateInfo` made, a new internal function. Not yet seen by the
    /// solver.
    fn clone_function(
        &mut self,
        run: &mut Run,
        id: GlobalId,
    ) -> GlobalId {
        let at = run.ids.iter().position(|&one| one == id).expect("a solved function");
        let mut body = run.module.global(id).function().expect("a body").clone();
        remove_ssa_copies(&mut body, &run.predicates[at]);
        let original = run.module.global(id);
        let name =
            format!("{}.specialized.{}", original.name.as_deref().unwrap_or("f"), self.specializations.len() + 1);
        let (space, unnamed) = (original.address_space, original.unnamed_addr);
        llrm_support::debug!("function-specialization", "FnSpecialization: Redirecting to {name}");
        let clone = GlobalId(run.module.globals.len() as u32);
        run.module
            .globals
            .push(
                GlobalValue {
                    name: name.into(),
                    linkage: Linkage::Internal,
                    visibility: llrm_mir::Visibility::Default,
                    unnamed_addr: unnamed,
                    address_space: space,
                    kind: GlobalKind::Function(Box::new(body)),
                },
            );
        run.ids.push(clone);
        run.predicates.push(PredicateInfo::default());
        self.specializations.insert(clone);
        clone
    }

    /// `Call->setCalledFunction(Clone)`.
    fn redirect(
        module: &mut Module,
        caller: GlobalId,
        call: InstId,
        clone: GlobalId,
    ) {
        let GlobalKind::Function(body) = &module.globals[caller.0 as usize].kind else { return };
        let Some(&Operand::Constant(old)) = body.instruction(call).operands.last() else { return };
        let ty = module.context.get(old).ty;
        let target = Operand::Constant(module.context.constant(Constant { ty, kind: ConstantKind::Global(clone) }));
        let GlobalKind::Function(body) = &mut module.globals[caller.0 as usize].kind else { return };
        let last = body.instruction(call).operands.len() - 1;
        body.set_operand(call, last, target);
    }

    /// `updateCallSites`: the calls of `id` left after the chosen clones took
    /// theirs, each to the best clone that matches it; the function is dead
    /// when none is left. The redirects are returned.
    fn update_call_sites(
        &mut self,
        solver: &mut Solver,
        users: &Users,
        plan: &Plan,
        id: GlobalId,
    ) -> Vec<(GlobalId, InstId, GlobalId)> {
        let (begin, end) = plan.spec_map[&id];
        let mut to_update = Vec::new();
        for (caller, call) in users.in_use_order(id) {
            let block = solver.globals()[caller.0 as usize].function().expect("a body").parent(call).expect("a call");
            if solver.is_block_executable_in(caller, block) {
                to_update.push((caller, call));
            }
        }
        let mut calls_left = to_update.len();
        let mut redirects = Vec::new();
        for (caller, call) in to_update {
            let mut should_decrement = caller == id;
            let mut best: Option<&Spec> = None;
            for spec in &plan.all[begin..end] {
                if spec.clone.is_none() || best.is_some_and(|one| spec.score <= one.score) {
                    continue;
                }
                let body = solver.globals()[caller.0 as usize].function().expect("a body");
                let operands = llrm_mir::valuetracking::pattern::call_arguments(body.instruction(call)).to_vec();
                let all_match = spec.sig.args.iter().all(|arg| {
                    self.get_candidate_constant(solver, caller, operands[arg.formal as usize]) == Some(arg.actual)
                });
                if all_match {
                    best = Some(spec);
                }
            }
            if let Some(best) = best {
                redirects.push((caller, call, best.clone.expect("a clone")));
                should_decrement = true;
            }
            if should_decrement {
                calls_left -= 1;
            }
        }
        // If the function has been completely specialised, the original is no
        // longer needed. A function whose address is taken is not dead.
        if calls_left == 0 && solver.is_argument_tracked_function(id) && !users.address_taken.contains(&id) {
            solver.mark_function_unreachable(id);
            self.dead_functions.push(id);
        }
        redirects
    }

    /// `FunctionSpecializer::run`: whether a function was specialised.
    pub fn run(
        &mut self,
        run: &mut Run,
        memo: &mut Memo,
    ) -> bool {
        let analysis = Analysis { tti: run.tti, layout: run.layout, callees: run.callees };
        memo.fresh.clear();
        memo.promoted.clear();
        let ids = run.ids.clone();
        // A plan that wanted a bonus not yet priced is made again with it.
        let plan = loop {
            let plan = run.with_solver(|solver| {
                let users = Users::of(solver.context(), solver.globals());
                self.plan(solver, &users, &analysis, memo, &ids)
            });
            if self.bonus_missing.is_empty() && self.pending_promotions.is_empty() {
                break plan;
            }
            run.price_bonuses(self);
            let pending = std::mem::take(&mut self.pending_promotions);
            if !pending.is_empty() {
                let promotions = run.with_solver(|solver| {
                    let users = Users::of(solver.context(), solver.globals());
                    pending.iter().flat_map(|&id| self.find_promotions(solver, &users, id)).collect::<Vec<_>>()
                });
                run.apply_promotions(self, &promotions);
            }
        };
        let Some(plan) = plan else { return false };
        // Create the chosen specialisations and update the known call sites.
        let mut plan = plan;
        let mut originals: Vec<GlobalId> = Vec::new();
        let mut clones: Vec<GlobalId> = Vec::new();
        for &at in &plan.best.clone() {
            let (function, code_size) = (plan.all[at].function, plan.all[at].code_size);
            // The code size growth of the function, now the specialisation is
            // created.
            *self.function_growth.entry(function).or_default() += code_size;
            let clone = self.clone_function(run, function);
            plan.all[at].clone = Some(clone);
            for &(caller, call) in &plan.all[at].call_sites {
                Self::redirect(run.module, caller, call, clone);
            }
            clones.push(clone);
            if !originals.contains(&function) {
                originals.push(function);
            }
        }
        let redirects = run.with_solver(|solver| {
            for &clone in &clones {
                let at = plan.all.iter().position(|one| one.clone == Some(clone)).expect("a spec");
                let spec = &plan.all[at];
                let args: Vec<(u32, ConstantId)> = spec.sig.args.iter().map(|one| (one.formal, one.actual)).collect();
                solver.set_lattice_value_for_specialization_arguments(clone, spec.function, &args);
                let entry =
                    solver.globals().get(clone.0 as usize).and_then(|one| one.function()).and_then(|one| one.entry());
                solver.mark_block_executable_in(clone, entry.expect("a body"));
                solver.add_argument_tracked_function(clone);
                solver.add_tracked_function(clone);
            }
            solver.solve_while_resolved_undefs_in_list(&clones);
            // Update the rest of the call sites: the recursive calls, calls to
            // discarded specialisations and calls that may match one after
            // the solver ran.
            let users = Users::of(solver.context(), solver.globals());
            let mut redirects = Vec::new();
            for &function in &originals {
                redirects.extend(self.update_call_sites(solver, &users, &plan, function));
            }
            redirects
        });
        for (caller, call, clone) in redirects {
            Self::redirect(run.module, caller, call, clone);
        }
        run.with_solver(|solver| {
            let users = Users::of(solver.context(), solver.globals());
            // Every clone's callers first: a reset below may solve another
            // clone's return again.
            for &(caller, call) in clones.iter().filter_map(|clone| users.calls.get(clone)).flatten() {
                solver.add_call_user(caller, call);
            }
            for &clone in &clones {
                let returns = {
                    let function = solver.globals()[clone.0 as usize].function().expect("a body");
                    solver.context().types.get(function.ty).clone()
                };
                let llrm_mir::types::Type::Function { returns, .. } = returns else { continue };
                if matches!(
                    solver.context().types.get(returns),
                    llrm_mir::types::Type::Void
                ) {
                    continue;
                }
                if solver.context().types.fields(returns).is_some() {
                    if !solver.is_struct_lattice_constant(clone) {
                        continue;
                    }
                } else if let Some((_, lv)) = solver.tracked_ret_vals().find(|(one, _)| *one == clone) {
                    if is_overdefined(lv) {
                        continue;
                    }
                }
                for &(caller, call) in users.calls.get(&clone).map_or(&[][..], Vec::as_slice) {
                    solver.reset_lattice_value_for(caller, call);
                }
            }
            // Rerun the solver to notify the users of the modified call sites.
            solver.solve_while_resolved_undefs();
        });
        let recursive: Vec<GlobalId> =
            originals.iter().copied().filter(|id| memo.metrics.get(id).is_some_and(|one| one.is_recursive)).collect();
        let promotions = run.with_solver(|solver| {
            let users = Users::of(solver.context(), solver.globals());
            recursive.iter().flat_map(|&id| self.find_promotions(solver, &users, id)).collect::<Vec<_>>()
        });
        run.apply_promotions(self, &promotions);
        true
    }
}

/// The indexes of the `count` best specialisations of `scores`, in the order
/// the pin creates them: libstdc++'s heap of the best `count`, each later
/// candidate pushed and the worst popped (`FunctionSpecializer::run`). The
/// order names the clones (`.specialized.N`), so it is the library's, not
/// "sorted".
pub fn best_specs(
    scores: &[u32],
    count: usize,
) -> Vec<usize> {
    let count = count.min(scores.len());
    let mut best: Vec<usize> = (0..count).collect();
    if scores.len() > count {
        best.push(0);
        let less = |a: usize, b: usize| {
            if scores[a] != scores[b] { scores[a] > scores[b] } else { a > b }
        };
        make_heap(&mut best[..count], &less);
        for index in count..scores.len() {
            best[count] = index;
            push_heap(&mut best, &less);
            pop_heap(&mut best, &less);
        }
        best.truncate(count);
    }
    best
}

/// `std::__adjust_heap`.
fn adjust_heap(
    heap: &mut [usize],
    hole: usize,
    len: usize,
    value: usize,
    less: &dyn Fn(usize, usize) -> bool,
) {
    let top = hole;
    let mut hole = hole;
    let mut child = hole;
    while child < len.saturating_sub(1) / 2 {
        child = 2 * (child + 1);
        if less(heap[child], heap[child - 1]) {
            child -= 1;
        }
        heap[hole] = heap[child];
        hole = child;
    }
    if len & 1 == 0 && child == (len - 2) / 2 {
        child = 2 * (child + 1);
        heap[hole] = heap[child - 1];
        hole = child - 1;
    }
    // `std::__push_heap`.
    let mut parent = hole.wrapping_sub(1) / 2;
    while hole > top && less(heap[parent], value) {
        heap[hole] = heap[parent];
        hole = parent;
        parent = hole.wrapping_sub(1) / 2;
    }
    heap[hole] = value;
}

/// `std::make_heap`.
fn make_heap(
    heap: &mut [usize],
    less: &dyn Fn(usize, usize) -> bool,
) {
    let len = heap.len();
    if len < 2 {
        return;
    }
    let mut parent = (len - 2) / 2;
    loop {
        let value = heap[parent];
        adjust_heap(heap, parent, len, value, less);
        if parent == 0 {
            return;
        }
        parent -= 1;
    }
}

/// `std::push_heap`: the last element joins the heap before it.
fn push_heap(
    heap: &mut [usize],
    less: &dyn Fn(usize, usize) -> bool,
) {
    let mut hole = heap.len() - 1;
    let value = heap[hole];
    let mut parent = hole.wrapping_sub(1) / 2;
    while hole > 0 && less(heap[parent], value) {
        heap[hole] = heap[parent];
        hole = parent;
        parent = hole.wrapping_sub(1) / 2;
    }
    heap[hole] = value;
}

/// `std::pop_heap`: the top goes to the end.
fn pop_heap(
    heap: &mut [usize],
    less: &dyn Fn(usize, usize) -> bool,
) {
    let len = heap.len();
    if len < 2 {
        return;
    }
    let value = heap[len - 1];
    heap[len - 1] = heap[0];
    adjust_heap(heap, 0, len - 1, value, less);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// libstdc++ (`g++ -O0`, the pin's make/push/pop loop) orders the best
    /// `count` of these scores as below; a sorted or `BinaryHeap` order would
    /// name the clones differently.
    #[test]
    fn test_best_specs_follow_the_libstdcxx_heap_order() {
        let cases: [(&[u32], usize, &[usize]); 8] = [
            (&[4, 1, 4, 0, 3, 4, 2, 1, 5, 5, 5], 4, &[5, 8, 9, 10]),
            (&[4, 3, 3, 0, 1, 2, 0, 3, 1], 6, &[8, 1, 5, 7, 0, 2]),
            (&[1, 2, 1, 1, 2, 3, 3, 2, 0, 5, 4], 2, &[10, 9]),
            (&[0, 5, 1, 0], 2, &[2, 1]),
            (&[2, 0, 3, 5, 4, 2, 0, 4, 4, 5, 1, 2], 1, &[9]),
            (&[4, 5, 3, 5], 3, &[0, 1, 3]),
            (&[0, 2, 3, 4, 0, 3, 4, 4, 0], 1, &[7]),
            (&[5, 0, 4, 4, 2, 0, 3, 5, 2, 4, 1, 2], 5, &[2, 3, 9, 7, 0]),
        ];
        for (scores, count, expected) in cases {
            assert_eq!(best_specs(scores, count), expected, "scores {scores:?} keep {count}");
        }
    }
}

#[cfg(test)]
#[path = "functionspecialization_tests.rs"]
mod pin_tests;
