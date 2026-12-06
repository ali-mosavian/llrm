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

use llrm_mir::context::{ConstantExpr, ConstantId, ConstantKind, Context};
use llrm_mir::module::{GlobalKind, GlobalValue, InstId, Linkage, Operand};
use llrm_mir::opcode::{Attribute, Opcode};
use llrm_mir::context::GlobalId;
use llrm_support::hash::{HashMap, HashSet};

use std::cell::OnceCell;

use llrm_analysis::blockfreq::BlockFrequencies as Bfi;
use llrm_mir::codemetrics::{self, CodeMetrics, Query as MetricsQuery};
use llrm_mir::datalayout::DataLayout;
use llrm_mir::memory::Callees;
use llrm_mir::module::{BlockId, ValueId};
use llrm_mir::tti::{Cost, Tti};
use llrm_mir::valuelattice::ValueLatticeElement;
use llrm_mir::valuetracking::AssumptionCache;

use crate::instcostvisitor::{BlockFrequencies, InstCostVisitor, SolverView, VisitorEnv, VisitorLimits};
use crate::sccpsolver::Solver;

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

fn has_only_reads_memory(attrs: &[Attribute]) -> bool {
    has_flag(attrs, "readonly") || has_flag(attrs, "readnone")
}

fn has_flag(
    attrs: &[Attribute],
    name: &str,
) -> bool {
    attrs.iter().any(|one| matches!(one, Attribute::Flag(flag) if flag == name))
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
}

impl FunctionSpecializer {
    pub fn new(options: Options) -> Self {
        Self {
            options,
            specializations: HashSet::default(),
            dead_functions: Vec::new(),
            function_growth: HashMap::default(),
            globals_made: 0,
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
        ) || has_flag(&function.attrs, "noipa")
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
        let is_pointer = matches!(context.types.get(context.get(constant).ty), llrm_mir::types::Type::Pointer(_));
        if is_pointer
            && !matches!(context.get(constant).kind, ConstantKind::Null | ConstantKind::Zero)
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
            return (false, found.clone());
        }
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
    /// indirect call direct.
    // TODO(funcspec): the pin prices each such call with `getInlineCost`;
    // until it is ported the bonus of a function constant is 0.
    fn get_inlining_bonus(
        &self,
        _actual: ConstantId,
    ) -> u32 {
        0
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
        let is_scalar = context.types.int_bits(ty).is_some()
            || matches!(context.types.get(ty), llrm_mir::types::Type::Float(_));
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
        let interesting: Vec<u32> = (0..count).filter(|&index| self.is_argument_interesting(solver, id, index)).collect();
        if interesting.is_empty() {
            return false;
        }
        // `F->users()` runs newest use first.
        let calls: Vec<(GlobalId, InstId)> = users.calls.get(&id).map_or_else(Vec::new, |one| one.iter().rev().copied().collect());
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
                score += self.get_inlining_bonus(arg.actual);
            }
            code_size += visitor.get_code_size_savings_from_pending_phis().value;
            let code_size_savings = u32::try_from(code_size).expect("savings are not negative");
            let spec_size = func_size - code_size_savings;
            let profitable = if self.options.force {
                true
            } else if score > self.options.min_inlining_bonus * func_size / 100 {
                true
            } else if code_size_savings < self.options.min_code_size_savings * func_size / 100 {
                false
            } else {
                let latency =
                    u32::try_from(visitor.get_latency_savings_for_known_constants().value).expect("savings are not negative");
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
