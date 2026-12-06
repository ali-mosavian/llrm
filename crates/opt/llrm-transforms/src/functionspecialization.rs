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
