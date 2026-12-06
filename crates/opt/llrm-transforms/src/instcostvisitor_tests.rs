//! `InstCostVisitor` on hand-built functions. Each scenario is a whole module
//! the pin's `opt -passes='ipsccp<func-spec>'` takes too: `@main` calls `@f`
//! with the constants the test gives, and an unknown value, so that the
//! formals are overdefined. The expected savings are what the pin's
//! `-funcspec-min-codesize-savings=X` (X: the largest that still specializes,
//! `tools/pin_savings.py`) says: savings `s` of a function of size `F` pass
//! the threshold `X` when `s >= X * F / 100`.

use llrm_analysis::blockfreq::BlockFrequencies as Bfi;
use llrm_analysis::bpi::{BranchProbabilityInfo, Module as BpiModule};
use llrm_mir::GlobalId;
use llrm_mir::context::{Constant, ConstantId, ConstantKind, Context};
use llrm_mir::datalayout::DataLayout;
use llrm_mir::instructioncost::instruction_cost;
use llrm_mir::module::{BlockId, Function, GlobalKind, Linkage, Module, ValueId};
use llrm_mir::tti::{Cost, CostKind};
use llrm_mir::valuelattice::ValueLatticeElement;
use llrm_mir::valuetracking::AssumptionCache;

use crate::instcostvisitor::{InstCostVisitor, SolverView, VisitorEnv, VisitorLimits};
use crate::predicateinfo::PredicateInfo;
use crate::sccp::has_exact_definition;
use crate::sccpsolver::{ModuleEnv, Results, Solver};
use crate::testing::{NoTarget, parsed};

/// `-funcspec-max-block-predecessors`, `-funcspec-max-incoming-phi-values`,
/// `-funcspec-max-discovery-iterations`.
const LIMITS: VisitorLimits =
    VisitorLimits { max_block_predecessors: 2, max_incoming_phi_values: 8, max_discovery_iterations: 100 };

/// What a call site passes for a formal.
#[derive(Clone, Copy)]
enum Actual {
    Int(i128),
    Float(f32),
    Global(&'static str),
}

/// What a specializer asks and gets of one visitor: each formal in turn, then
/// the pending phis, then the latency.
#[derive(Debug, Eq, PartialEq)]
struct Savings {
    code_size: i64,
    latency: i64,
}

/// The module solve: the formals of a function with local linkage are the join
/// of its call sites, those of any other are overdefined.
struct Solved<'a> {
    results: &'a Results,
    context: &'a Context,
    function: &'a Function,
}

impl SolverView for Solved<'_> {
    fn is_block_executable(
        &self,
        block: BlockId,
    ) -> bool {
        self.results.is_block_executable(block)
    }

    fn lattice_value(
        &self,
        value: ValueId,
    ) -> ValueLatticeElement {
        self.results.lattice_value(value)
    }

    fn constant_or_null(
        &self,
        value: ValueId,
    ) -> Option<ConstantId> {
        self.results.constant_or_null(self.context, self.function, value)
    }
}

/// `@name` of the module solved as `runIPSCCP` leaves a function that is
/// called from outside.
fn solved(
    module: &mut Module,
    layout: &DataLayout,
    name: &str,
) -> Results {
    let declared = module.declarations();
    let mut predicates = Vec::new();
    for (at, global) in module.globals.iter_mut().enumerate() {
        let GlobalKind::Function(function) = &mut global.kind else { continue };
        if function.is_declaration() {
            continue;
        }
        let dt = llrm_mir::domtree::DomTree::of(function);
        let ac = AssumptionCache::of(&module.context, &declared, &module.metadata, function);
        predicates.push((
            GlobalId(at as u32),
            PredicateInfo::new(&module.context, &declared, &module.metadata, function, &dt, &ac),
        ));
    }
    let id = module.named(name).expect("the function");
    let mut results = {
        let functions = predicates
            .iter()
            .map(|(id, info)| (*id, module.globals[id.0 as usize].function().expect("a function"), info))
            .collect();
        let env =
            ModuleEnv { context: &mut module.context, layout, globals: &module.globals, metadata: &module.metadata };
        let mut solver = Solver::module(env, functions).expect("a defined function");
        for (id, _) in &predicates {
            let global = &module.globals[id.0 as usize];
            let function = global.function().expect("a function");
            // `canTrackArgumentsInterprocedurally`: no address is taken here.
            if matches!(global.linkage, Linkage::Internal | Linkage::Private)
                && has_exact_definition(global.linkage, function)
            {
                solver.add_argument_tracked_function(*id);
                continue;
            }
            solver.mark_block_executable_in(*id, function.entry().expect("a body"));
            for index in 0..function.parameters().len() {
                solver.track_value_of_argument_in(*id, index as u32);
            }
        }
        solver.solve_while_resolved_undefs_in();
        solver.into_module_results()
    };
    let at = results.functions.iter().position(|(one, _)| *one == Some(id)).expect("solved");
    results.functions.swap_remove(at).1
}

/// What a test reads of the module beside the visitor.
struct Case<'a> {
    module: &'a Module,
    layout: &'a DataLayout,
    function: &'a Function,
}

/// `@f` of `text` asked through a visitor made with `limits`.
fn with_visitor<R>(
    text: &str,
    limits: VisitorLimits,
    body: impl FnOnce(&mut InstCostVisitor, &Case) -> R,
) -> R {
    let mut module = parsed(text);
    let layout = llrm_analysis::testing::layout(&module);
    let results = solved(&mut module, &layout, "f");
    let function = llrm_analysis::testing::function(&module, "f");
    let bpi = BranchProbabilityInfo::of(
        BpiModule {
            context: &module.context,
            declarations: &module.globals,
            metadata: &module.metadata,
            layout: &layout,
        },
        function,
    );
    let bfi = Bfi::of_bpi(function, &bpi);
    let view = Solved { results: &results, context: &module.context, function };
    let env = VisitorEnv {
        context: &module.context,
        layout: &layout,
        globals: &module.globals,
        tti: &NoTarget,
        function,
        limits,
    };
    let mut visitor = InstCostVisitor::new(env, &view, &bfi);
    body(&mut visitor, &Case { module: &module, layout: &layout, function })
}

/// What the specializer sums for `@f` with the formals `%name` given
/// `actuals`, in that order, under `limits`.
fn savings_under(
    text: &str,
    limits: VisitorLimits,
    actuals: &[(&str, Actual)],
) -> Savings {
    with_visitor(text, limits, |visitor, case| {
        let mut code_size = Cost::FREE;
        for &(name, actual) in actuals {
            let formal = llrm_analysis::testing::value(case.function, name);
            let ty = case.function.value(formal).ty;
            let context = &case.module.context;
            let constant = match actual {
                Actual::Int(bits) => context.int(ty, bits),
                Actual::Float(value) => {
                    context.constant(Constant { ty, kind: ConstantKind::Float(u64::from(value.to_bits())) })
                }
                Actual::Global(global) => {
                    let id = case.module.named(global).expect("the global");
                    context.constant(Constant { ty, kind: ConstantKind::Global(id) })
                }
            };
            code_size = code_size + visitor.get_code_size_savings_for_arg(formal, constant);
        }
        code_size = code_size + visitor.get_code_size_savings_from_pending_phis();
        let latency = visitor.get_latency_savings_for_known_constants();
        assert!(code_size.valid && latency.valid, "{text}");
        Savings { code_size: code_size.value, latency: latency.value }
    })
}

fn savings(
    text: &str,
    actuals: &[(&str, Actual)],
) -> Savings {
    savings_under(text, LIMITS, actuals)
}

/// `FuncSize`: the code size of every instruction of `@f`.
fn func_size(text: &str) -> i64 {
    with_visitor(text, LIMITS, |_, case| {
        let (context, globals) = (&case.module.context, &case.module.globals);
        case.function
            .walk()
            .map(|(_, inst)| {
                instruction_cost(&NoTarget, context, case.layout, globals, case.function, inst, CostKind::CodeSize)
                    .value
            })
            .sum()
    })
}

/// What the pin's `opt` says of a scenario (`tools/pin_savings.py`): the
/// largest `-funcspec-min-codesize-savings` and `-funcspec-min-latency-savings`
/// at which it still specializes, and `FuncSize`
/// (`-funcspec-min-function-size`).
struct Pin {
    size: i64,
    latency: i64,
    function_size: i64,
}

/// `got` is what the pin's thresholds allow, at the pin's `FuncSize` and ours.
fn assert_agrees_with_pin(
    text: &str,
    got: &Savings,
    pin: Pin,
) {
    assert_eq!(func_size(text), pin.function_size, "FuncSize");
    assert_thresholds(got, pin);
}

/// Savings `s` pass a percentage `p` when `s >= p * FuncSize / 100`, and not
/// the next one.
fn assert_thresholds(
    got: &Savings,
    pin: Pin,
) {
    let threshold = |percent: i64| percent * pin.function_size / 100;
    for (what, savings, percent) in [("code size", got.code_size, pin.size), ("latency", got.latency, pin.latency)] {
        assert!(
            threshold(percent) <= savings && savings < threshold(percent + 1),
            "{what} {savings} of a function of size {} against the pin's {percent}%",
            pin.function_size
        );
    }
}

/// The pin's `IsProfitable` with its default thresholds (20% of the function's
/// size, no inlining bonus).
fn is_profitable(
    function_size: i64,
    got: &Savings,
) -> bool {
    let threshold = 20 * function_size / 100;
    got.code_size >= threshold && got.latency >= threshold
}

/// `text` gives `want` and so does the pin.
fn check(
    text: &str,
    actuals: &[(&str, Actual)],
    want: (i64, i64),
    pin: Pin,
) {
    let got = savings(text, actuals);
    assert_eq!(got, Savings { code_size: want.0, latency: want.1 }, "{text}");
    assert_agrees_with_pin(text, &got, pin);
}

/// `visitBinaryOperator`: `%a` folds; `%b` and `%c` need `%y`; `%k` and `%l`
/// fold through the constants the visitor has found.
const BINARY: &str = "declare i32 @unknown()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3, i32 %u)
  %b = call i32 @f(i32 %u, i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x, i32 %y) {
b0:
  %a = add i32 %x, 1
  %b = mul i32 %a, %y
  %c = and i32 %y, %x
  %k = add i32 %x, %x
  %l = mul i32 %k, %k
  %d = add i32 %b, %c
  %e = add i32 %d, %l
  ret i32 %e
}
";

/// `visitBinaryOperator` with both formals given: the second finds the first's
/// constants.
const BINARY_BOTH: &str = "declare i32 @unknown()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3, i32 4)
  %b = call i32 @f(i32 %u, i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x, i32 %y) {
b0:
  %a = add i32 %x, 1
  %b = mul i32 %a, %y
  %c = and i32 %y, %x
  %k = add i32 %x, %x
  %l = mul i32 %k, %k
  %d = add i32 %b, %c
  %e = add i32 %d, %l
  ret i32 %e
}
";

/// `visitCastInst`: a `trunc` and the extensions of it fold.
const CAST: &str = "declare i32 @unknown()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3)
  %b = call i32 @f(i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x) {
b0:
  %t = trunc i32 %x to i8
  %z = zext i8 %t to i32
  %s = sext i8 %t to i32
  %r = add i32 %z, %s
  ret i32 %r
}
";

/// `visitCmpInst` of floats, and the float operators after it: `fcmp` and
/// `uitofp` fold, then `fadd` of two known floats, which takes 3 to finish.
const FCMP: &str = "declare float @unknown()

define float @main() {
b0:
  %u = call float @unknown()
  %a = call float @f(float 2.0)
  %b = call float @f(float %u)
  %s = fadd float %a, %b
  ret float %s
}

define float @f(float %x) {
b0:
  %c = fcmp olt float %x, 3.0
  %e = uitofp i1 %c to float
  %g = fadd float %e, %x
  ret float %g
}
";

/// `visitCmpInst` with a constant on the other side; `%d` has none and `%y` no
/// range.
const CMP: &str = "declare i32 @unknown()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3, i32 %u)
  %b = call i32 @f(i32 %u, i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x, i32 %y) {
b0:
  %c = icmp eq i32 %x, 3
  %d = icmp ult i32 %y, %x
  %e = zext i1 %c to i32
  %g = select i1 %d, i32 %e, i32 7
  ret i32 %g
}
";

/// `visitCmpInst` with the solver's range of the other operand
/// (`cmp-with-range.ll`, `test_use_on_lhs`): `%x` is 0, the bound at least 8,
/// so the branch goes one way.
const CMP_RANGE_LHS: &str = "declare i32 @unknown()
declare i32 @foo()
declare void @do_something()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 0)
  %b = call i32 @f(i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x) {
entry:
  %range = call i32 @foo(), !range !0
  %bound = shl nsw nuw i32 %range, 3
  %cmp = icmp uge i32 %x, %bound
  br i1 %cmp, label %if.then, label %if.end

if.then:
  call void @do_something()
  call void @do_something()
  call void @do_something()
  call void @do_something()
  br label %if.end

if.end:
  %res = phi i32 [ 0, %entry ], [ 1, %if.then ]
  ret i32 %res
}

!0 = !{ i32 1, i32 0 }
";

/// `cmp-with-range.ll`, `test_use_on_rhs`: the known constant is `%x.sub`, on
/// the right.
const CMP_RANGE_RHS: &str = "declare i32 @unknown()
declare i32 @foo()
declare void @do_something()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 1)
  %b = call i32 @f(i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x) {
entry:
  %range = call i32 @foo(), !range !0
  %bound = shl nsw nuw i32 %range, 3
  %x.sub = sub nsw nuw i32 %x, 1
  %cmp = icmp ult i32 %bound, %x.sub
  br i1 %cmp, label %if.then, label %if.end

if.then:
  call void @do_something()
  call void @do_something()
  call void @do_something()
  call void @do_something()
  br label %if.end

if.end:
  %res = phi i32 [ 0, %entry ], [ 1, %if.then ]
  ret i32 %res
}

!0 = !{ i32 1, i32 0 }
";

/// `visitSelectInst`: the known value as the condition, as the true value, as
/// the false value.
const SELECT: &str = "declare i32 @unknown()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3, i32 %u)
  %b = call i32 @f(i32 %u, i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x, i32 %y) {
b0:
  %c = icmp eq i32 %y, 0
  %s1 = select i1 %c, i32 %x, i32 %y
  %s2 = select i1 %c, i32 %y, i32 %x
  %s3 = select i1 true, i32 %x, i32 %y
  %t = trunc i32 %x to i1
  %s4 = select i1 %t, i32 %y, i32 9
  %r1 = add i32 %s1, %s2
  %r2 = add i32 %s3, %s4
  %r = add i32 %r1, %r2
  ret i32 %r
}
";

/// `visitPHINode`: both inputs are `%x`.
const PHI: &str = "declare i32 @unknown()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3, i32 %u)
  %b = call i32 @f(i32 %u, i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x, i32 %y) {
b0:
  %c = icmp eq i32 %y, 0
  br i1 %c, label %b1, label %b2

b1:
  br label %b3

b2:
  br label %b3

b3:
  %p = phi i32 [ %x, %b1 ], [ %x, %b2 ]
  %q = add i32 %p, 1
  ret i32 %q
}
";

/// `visitPHINode`: one input is not known, the phi never folds.
const PHI_WAITS: &str = "declare i32 @unknown()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3, i32 %u)
  %b = call i32 @f(i32 %u, i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x, i32 %y) {
b0:
  %c = icmp eq i32 %y, 0
  %z = add i32 %x, 1
  %x2 = add i32 %y, 0
  br i1 %c, label %b1, label %b2

b1:
  br label %b3

b2:
  br label %b3

b3:
  %p = phi i32 [ %x, %b1 ], [ %x2, %b2 ]
  %q = add i32 %p, 1
  %r = add i32 %q, %z
  ret i32 %r
}
";

/// `getCodeSizeSavingsFromPendingPHIs`: `%p` waits for `%w`, whose block the
/// branch kills.
const PHI_PENDING: &str = "declare i32 @unknown()
declare void @side()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 5, i32 3)
  %b = call i32 @f(i32 %u, i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %y, i32 %x) {
b0:
  %c = icmp eq i32 %x, 3
  br i1 %c, label %t, label %e

t:
  br label %j

e:
  %w = add i32 %y, 1
  call void @side()
  br label %j

j:
  %p = phi i32 [ %y, %t ], [ %w, %e ]
  %q = add i32 %p, 1
  ret i32 %q
}
";

/// The predicate on `%x` gives `%p` a no-op bitcast of it (the pin's
/// `ssa.copy`), which folds like any cast and costs nothing.
const PHI_COPY: &str = "declare i32 @unknown()
declare void @side()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3, i32 %u)
  %b = call i32 @f(i32 %u, i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x, i32 %y) {
b0:
  %c = icmp eq i32 %x, 3
  br i1 %c, label %t, label %e

t:
  br label %j

e:
  %w = add i32 %y, 1
  call void @side()
  br label %j

j:
  %p = phi i32 [ %x, %t ], [ %w, %e ]
  %q = add i32 %p, 1
  ret i32 %q
}
";

/// `discover-transitive-phis.ll`: a web of phis fed by `%n` and themselves
/// (`@foo` is `@f`).
const PHI_TRANSITIVE: &str = "
define i64 @bar(i1 %c1, i1 %c2, i1 %c3, i1 %c4, i1 %c5, i1 %c6, i1 %c7, i1 %c8, i1 %c9, i1 %c10) {
entry:
  %f1 = call i64 @f(i64 3, i1 %c1, i1 %c2, i1 %c3, i1 %c4, i1 %c5, i1 %c6, i1 %c7, i1 %c8, i1 %c9, i1 %c10)
  %f2 = call i64 @f(i64 4, i1 %c1, i1 %c2, i1 %c3, i1 %c4, i1 %c5, i1 %c6, i1 %c7, i1 %c8, i1 %c9, i1 %c10)
  %add = add i64 %f1, %f2
  ret i64 %add
}

define internal i64 @f(i64 %n, i1 %c1, i1 %c2, i1 %c3, i1 %c4, i1 %c5, i1 %c6, i1 %c7, i1 %c8, i1 %c9, i1 %c10) {
entry:
  br i1 %c1, label %l1, label %l9

l1:
  %phi1 = phi i64 [ %n, %entry ], [ %phi2, %l2 ]
  %add = add i64 %phi1, 1
  %div = sdiv i64 %add, 2
  br i1 %c2, label %l1_5, label %exit

l1_5:
  br i1 %c3, label %l1_75, label %l6

l1_75:
  br i1 %c4, label %l2, label %l3

l2:
  %phi2 = phi i64 [ %phi1, %l1_75 ], [ %phi3, %l3 ]
  br label %l1

l3:
  %phi3 = phi i64 [ %phi1, %l1_75 ], [ %phi4, %l4 ]
  br label %l2

l4:
  %phi4 = phi i64 [ %phi5, %l5 ], [ %phi6, %l6 ]
  br i1 %c5, label %l3, label %l6

l5:
  %phi5 = phi i64 [ %phi6, %l6_5 ], [ %phi7, %l7 ]
  br label %l4

l6:
  %phi6 = phi i64 [ %phi4, %l4 ], [ %phi1, %l1_5 ]
  br i1 %c6, label %l4, label %l6_5

l6_5:
  br i1 %c7, label %l5, label %l8

l7:
  %phi7 = phi i64 [ %phi9, %l9 ], [ %phi8, %l8 ]
  br i1 %c8, label %l5, label %l8

l8:
  %phi8 = phi i64 [ %phi6, %l6_5 ], [ %phi7, %l7 ]
  br i1 %c9, label %l7, label %l9

l9:
  %phi9 = phi i64 [ %n, %entry ], [ %phi8, %l8 ]
  %sub = sub i64 %phi9, 1
  %mul = mul i64 %sub, 2
  br i1 %c10, label %l7, label %exit

exit:
  %res = phi i64 [ %div, %l1 ], [ %mul, %l9]
  ret i64 %res
}

";

/// `estimateSwitchInst`: the cases but one die; the join has too many
/// predecessors.
const SWITCH: &str = "declare i32 @unknown()
declare void @side()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3, i32 %u)
  %b = call i32 @f(i32 %u, i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x, i32 %y) {
b0:
  switch i32 %x, label %d [
    i32 1, label %c1
    i32 2, label %c2
    i32 3, label %c3
  ]

c1:
  call void @side()
  br label %j

c2:
  call void @side()
  call void @side()
  br label %j

c3:
  %t = add i32 %y, 1
  br label %j

d:
  %v = mul i32 %y, %y
  br label %j

j:
  %p = phi i32 [ 1, %c1 ], [ 2, %c2 ], [ %t, %c3 ], [ %v, %d ]
  ret i32 %p
}
";

/// `estimateCondBrInst`: `%e` dies, and `%e2` that only it reaches.
const COND_BR: &str = "declare i32 @unknown()
declare void @side()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3, i32 %u)
  %b = call i32 @f(i32 %u, i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x, i32 %y) {
b0:
  %c = icmp eq i32 %x, 3
  br i1 %c, label %t, label %e

t:
  %a = add i32 %y, 1
  br label %j

e:
  call void @side()
  call void @side()
  br label %e2

e2:
  call void @side()
  br label %j

j:
  %p = phi i32 [ %a, %t ], [ 0, %e2 ]
  ret i32 %p
}
";

/// `canEliminateSuccessor`: `%e` is its own predecessor besides `%b0`.
const PREDS: &str = "declare i32 @unknown()
declare void @side()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3, i32 %u)
  %b = call i32 @f(i32 %u, i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x, i32 %y) {
b0:
  %c = icmp eq i32 %x, 3
  br i1 %c, label %t, label %e

t:
  ret i32 0

e:
  call void @side()
  call void @side()
  %k = icmp eq i32 %y, 0
  br i1 %k, label %e, label %t
}
";

/// `visitFreezeInst`: a freeze of a known number is that number.
const FREEZE: &str = "declare i32 @unknown()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3)
  %b = call i32 @f(i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x) {
b0:
  %z = freeze i32 %x
  %r = add i32 %z, 1
  ret i32 %r
}
";

/// `visitCallBase`: `llvm.smax` of known arguments folds, `@opaque` cannot.
const CALL: &str = "declare i32 @unknown()
declare i32 @llvm.smax.i32(i32, i32)
declare i32 @opaque(i32)

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3)
  %b = call i32 @f(i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x) {
b0:
  %m = call i32 @llvm.smax.i32(i32 %x, i32 7)
  %o = call i32 @opaque(i32 %x)
  %r = add i32 %m, %o
  ret i32 %r
}
";

/// `visitGetElementPtrInst` and `visitLoadInst`: the elements of a constant
/// global.
const LOAD: &str = "declare i32 @unknown()
declare ptr @unknownp()
@g = constant [4 x i32] [i32 10, i32 20, i32 30, i32 40]

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %pu = call ptr @unknownp()
  %a = call i32 @f(ptr @g, i32 %u)
  %b = call i32 @f(ptr %pu, i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(ptr %p, i32 %i) {
b0:
  %q = getelementptr i32, ptr %p, i64 2
  %v = load i32, ptr %q
  %w = load i32, ptr %p
  %r = add i32 %v, %w
  %z = add i32 %r, %i
  ret i32 %z
}
";

/// `getLatencySavingsForKnownConstants`: a folded instruction in a loop is
/// weighted by its block's frequency.
const LOOP: &str = "declare i32 @unknown()

define i32 @main() {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3, i32 %u)
  %b = call i32 @f(i32 %u, i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x, i32 %n) {
b0:
  br label %loop

loop:
  %i = phi i32 [ 0, %b0 ], [ %i2, %loop ]
  %m = mul i32 %x, 7
  %a = add i32 %i, %m
  %i2 = add i32 %i, 1
  %c = icmp ult i32 %i2, %n
  br i1 %c, label %loop, label %exit

exit:
  ret i32 %a
}
";

/// `phi-nodes-can-constfold.ll` (`@foo` is `@f`): `%n` reaches the phis of `@f`
/// by every path, so they fold.
const PHI_CAN_CONSTFOLD: &str = "define i64 @bar(i1 %c1, i1 %c2, i1 %c3, i1 %c4, i64 %x1) {
entry:
  %f1 = call i64 @f(i64 3, i1 %c1, i1 %c2, i1 %c3, i1 %c4)
  %f2 = call i64 @f(i64 %x1, i1 %c1, i1 %c2, i1 %c3, i1 %c4)
  %add = add i64 %f1, %f2
  ret i64 %add
}
define internal i64 @f(i64 %n, i1 %c1, i1 %c2, i1 %c3, i1 %c4) {
entry:
  br label %l0
l1:
  %phi1 = phi i64 [ %phi0, %l0 ], [ %phi2, %l2 ]
  %add = add i64 %phi1, 1
  %div = sdiv i64 %add, 2
  br i1 %c2, label %l2, label %exit
l2:
  %phi2 = phi i64 [ %phi0, %l0 ], [ %phi1, %l1 ]
  %sub = sub i64 %phi2, 1
  %mul = mul i64 %sub, 2
  br i1 %c4, label %l1, label %exit
l0:
  %phi0 = phi i64 [ %n, %entry ]
  br i1 %c1, label %l1, label %l2
exit:
  %res = phi i64 [ %div, %l1 ], [ %mul, %l2]
  ret i64 %res
}
";

/// `phi-nodes-non-constfoldable.ll`: `%m` reaches `%phi3` and then `%phi4`;
/// only the call with `%n` = `%m` = 3 pays.
const PHI_NON_CONSTFOLDABLE: &str = "define i64 @bar(i1 %c1, i1 %c2, i1 %c3, i1 %c4, i64 %x1) {
entry:
  %f1 = call i64 @f(i64 3, i64 4, i1 %c1, i1 %c2, i1 %c3, i1 %c4)
  %f2 = call i64 @f(i64 4, i64 %x1, i1 %c1, i1 %c2, i1 %c3, i1 %c4)
  %f3 = call i64 @f(i64 3, i64 3, i1 %c1, i1 %c2, i1 %c3, i1 %c4)
  %add = add i64 %f1, %f2
  %add2 = add i64 %add, %f3
  ret i64 %add2
}
define internal i64 @f(i64 %n, i64 %m, i1 %c1, i1 %c2, i1 %c3, i1 %c4) {
entry:
  br i1 %c1, label %l1, label %l4
l1:
  %phi1 = phi i64 [ %n, %entry ], [ %phi2, %l2 ]
  %add = add i64 %phi1, 1
  %div = sdiv i64 %add, 2
  br i1 %c2, label %l1_5, label %exit
l1_5:
  br i1 %c3, label %l2, label %l3
l2:
  %phi2 = phi i64 [ %phi1, %l1_5 ], [ %phi3, %l3 ]
  br label %l1
l3:
  %phi3 = phi i64 [ %phi1, %l1_5 ], [ %m, %l4 ]
  br i1 %c2, label %l4, label %l2
l4:
  %phi4 = phi i64 [ %n, %entry ], [ %phi3, %l3 ]
  %sub = sub i64 %phi4, 1
  %mul = mul i64 %sub, 2
  br i1 %c4, label %l3, label %exit
exit:
  %res = phi i64 [ %div, %l1 ], [ %mul, %l4]
  ret i64 %res
}
";

/// `visitCallBase`: a constrained conversion has a metadata argument; the pin
/// gives up at it, although the folder could convert `2.0`.
const CONSTRAINED: &str = "declare float @unknown()
declare double @llvm.experimental.constrained.fpext.f64.f32(float, metadata)

define double @main() {
b0:
  %u = call float @unknown()
  %a = call double @f(float 2.0)
  %b = call double @f(float %u)
  %s = fadd double %a, %b
  ret double %s
}

define double @f(float %x) {
b0:
  %a = call double @llvm.experimental.constrained.fpext.f64.f32(float %x, metadata !\"fpexcept.ignore\") strictfp
  %b = fadd double %a, 1.0
  ret double %b
}
";

/// `visitCallBase` on an `invoke` of a callee the folder knows.
const INVOKE: &str = "declare i32 @unknown()
declare i32 @llvm.smax.i32(i32, i32)
declare i32 @__gxx_personality_v0(...)

define i32 @main() personality ptr @__gxx_personality_v0 {
b0:
  %u = call i32 @unknown()
  %a = call i32 @f(i32 3)
  %b = call i32 @f(i32 %u)
  %s = add i32 %a, %b
  ret i32 %s
}

define i32 @f(i32 %x) personality ptr @__gxx_personality_v0 {
b0:
  %r = invoke i32 @llvm.smax.i32(i32 %x, i32 5) to label %ok unwind label %lp
ok:
  %s = add i32 %r, 1
  ret i32 %s
lp:
  %l = landingpad { ptr, i32 } cleanup
  resume { ptr, i32 } %l
}
";

/// `visitUnaryOperator`.
const FNEG: &str = "declare float @unknown()

define float @main() {
b0:
  %u = call float @unknown()
  %a = call float @f(float 3.0)
  %b = call float @f(float %u)
  %s = fadd float %a, %b
  ret float %s
}

define float @f(float %x) {
b0:
  %n = fneg float %x
  %r = fadd float %n, 1.0
  ret float %r
}
";

const X3: &[(&str, Actual)] = &[("x", Actual::Int(3))];

#[test]
fn binary_operators_fold_with_the_known_constants() {
    check(BINARY, X3, (3, 3), Pin { size: 49, latency: 49, function_size: 8 });
}

/// The second formal's users read the constants the first one made known: with
/// `%x` and `%y` given, `%b`, `%c`, `%d` and `%e` fold too (7, not 3).
#[test]
fn the_second_argument_sees_what_the_first_made_known() {
    let both = [("x", Actual::Int(3)), ("y", Actual::Int(4))];
    check(BINARY_BOTH, &both, (7, 7), Pin { size: 99, latency: 99, function_size: 8 });
}

#[test]
fn casts_of_a_known_value_fold() {
    check(CAST, X3, (4, 4), Pin { size: 99, latency: 99, function_size: 5 });
}

#[test]
fn a_compare_with_a_constant_folds_and_one_with_an_unknown_does_not() {
    check(CMP, X3, (2, 2), Pin { size: 59, latency: 59, function_size: 5 });
}

/// The lattice of the bound decides the compare, and the branch it makes kills
/// the block of four calls: the compare, the branch and that block (7).
#[test]
fn a_compare_against_a_range_folds_and_kills_the_dead_arm() {
    check(CMP_RANGE_LHS, &[("x", Actual::Int(0))], (7, 2), Pin { size: 79, latency: 29, function_size: 10 });
}

/// The same with the known constant on the right: the compare is reached
/// through `%x.sub`, not `%x`.
#[test]
fn a_known_value_on_the_right_of_a_compare_folds_against_a_range() {
    check(CMP_RANGE_RHS, &[("x", Actual::Int(1))], (8, 3), Pin { size: 81, latency: 36, function_size: 11 });
}

#[test]
fn a_select_folds_by_its_condition_or_by_a_known_arm() {
    check(SELECT, X3, (2, 2), Pin { size: 29, latency: 29, function_size: 10 });
}

#[test]
fn a_phi_of_one_known_value_folds() {
    check(PHI, X3, (1, 1), Pin { size: 33, latency: 33, function_size: 6 });
}

/// An input that is no constant keeps the phi and what it feeds out of the
/// bonus: only `%z` counts (1).
#[test]
fn a_phi_with_an_input_that_is_not_known_does_not_fold() {
    check(PHI_WAITS, X3, (1, 1), Pin { size: 22, latency: 22, function_size: 9 });
}

/// `%p` is visited with `%w` unknown and waits; the branch on `%x` then kills
/// the block of `%w`, and only `getCodeSizeSavingsFromPendingPHIs` folds `%p`
/// and `%q`: without it the bonus is 5, not 6.
#[test]
fn a_pending_phi_folds_once_its_unknown_input_is_dead() {
    let formals = [("y", Actual::Int(5)), ("x", Actual::Int(3))];
    check(PHI_PENDING, &formals, (6, 3), Pin { size: 87, latency: 49, function_size: 8 });
    with_visitor(PHI_PENDING, LIMITS, |visitor, case| {
        let context = &case.module.context;
        let formal = |name| llrm_analysis::testing::value(case.function, name);
        let ty = case.function.value(formal("x")).ty;
        let mut code_size = Cost::FREE;
        for (name, bits) in [("y", 5), ("x", 3)] {
            code_size = code_size + visitor.get_code_size_savings_for_arg(formal(name), context.int(ty, bits));
        }
        assert_eq!(code_size.value, 5);
        assert_eq!(visitor.get_code_size_savings_from_pending_phis().value, 1);
        assert_eq!(visitor.get_code_size_savings_from_pending_phis().value, 0, "the list is spent");
    });
}

/// The branch on `%x == 3` makes the predicate info copy `%x` (`%x.0 = bitcast
/// i32 %x to i32`) and use the copy in `%p`: the visitor reaches `%p` through a
/// cast that folds, and prices the copy at nothing.
#[test]
fn the_copy_the_predicate_info_makes_is_folded_through() {
    check(PHI_COPY, X3, (6, 3), Pin { size: 87, latency: 49, function_size: 8 });
}

/// `discover-transitive-phis.ll`: `@foo` is a web of phis that only `%n` feeds.
/// With the pin's 100 discovery iterations the web folds, for `n` 3 and for 4
/// alike (each specialization is the pin's `-funcspec-min-codesize-savings=38`
/// and `-funcspec-min-latency-savings=742`); with 16 the discovery gives up and
/// nothing does.
#[test]
fn a_web_of_phis_folds_within_the_discovery_limit_and_not_beyond() {
    let few = VisitorLimits { max_discovery_iterations: 16, ..LIMITS };
    for n in [3, 4] {
        let got = savings(PHI_TRANSITIVE, &[("n", Actual::Int(n))]);
        assert_eq!(got, Savings { code_size: 7, latency: 155 }, "n = {n}");
        assert_agrees_with_pin(PHI_TRANSITIVE, &got, Pin { size: 38, latency: 742, function_size: 21 });
        assert!(is_profitable(21, &got));

        let got = savings_under(PHI_TRANSITIVE, few, &[("n", Actual::Int(n))]);
        assert_eq!(got, Savings { code_size: 0, latency: 0 }, "n = {n}");
        assert_agrees_with_pin(PHI_TRANSITIVE, &got, Pin { size: 4, latency: 4, function_size: 21 });
        assert!(!is_profitable(21, &got));
    }
}

/// `phi-nodes-can-constfold.ll`: `@foo.specialized.1(i64 3, ...)` is made, the
/// call with `%x1` is not (it has no constant).
#[test]
fn phis_fed_by_one_known_argument_fold() {
    let got = savings(PHI_CAN_CONSTFOLD, &[("n", Actual::Int(3))]);
    assert_eq!(got, Savings { code_size: 7, latency: 112 });
    assert_agrees_with_pin(PHI_CAN_CONSTFOLD, &got, Pin { size: 66, latency: 941, function_size: 12 });
    assert!(is_profitable(12, &got));
}

/// `phi-nodes-non-constfoldable.ll`: of the calls `(3, 4)`, `(4, %x1)` and
/// `(3, 3)` the pin specializes the last only. `%phi3` is fed by `%n` and `%m`,
/// so it folds with them equal and not with them apart.
#[test]
fn phis_fed_by_two_arguments_fold_when_the_arguments_are_equal() {
    let apart = savings(PHI_NON_CONSTFOLDABLE, &[("n", Actual::Int(3)), ("m", Actual::Int(4))]);
    assert_eq!(apart, Savings { code_size: 0, latency: 0 });
    assert_agrees_with_pin(PHI_NON_CONSTFOLDABLE, &apart, Pin { size: 7, latency: 7, function_size: 14 });
    assert!(!is_profitable(14, &apart));

    let one = savings(PHI_NON_CONSTFOLDABLE, &[("n", Actual::Int(4))]);
    assert_eq!(one, Savings { code_size: 0, latency: 0 });
    assert_agrees_with_pin(PHI_NON_CONSTFOLDABLE, &one, Pin { size: 7, latency: 7, function_size: 14 });
    assert!(!is_profitable(14, &one));

    let equal = savings(PHI_NON_CONSTFOLDABLE, &[("n", Actual::Int(3)), ("m", Actual::Int(3))]);
    assert_eq!(equal, Savings { code_size: 7, latency: 155 });
    assert_agrees_with_pin(PHI_NON_CONSTFOLDABLE, &equal, Pin { size: 57, latency: 1114, function_size: 14 });
    assert!(is_profitable(14, &equal));
}

/// The metadata arguments of a constrained `fadd` stop the fold, as the pin's
/// `isa<MetadataAsValue>` does: a fold would have made the call and the `fadd`
/// after it savings. `FuncSize` is the pin's: `instruction_cost` of a call with
/// metadata arguments is invalid here (no `Ty`), so ours is one short.
#[test]
fn a_call_with_a_metadata_argument_does_not_fold() {
    let got = savings(CONSTRAINED, &[("x", Actual::Float(2.0))]);
    assert_eq!(got, Savings { code_size: 0, latency: 0 });
    assert_thresholds(&got, Pin { size: 33, latency: 33, function_size: 3 });
}

/// `fneg float 3.0` and the `fadd` after it fold: 2 of code size and 6 of
/// latency (the pin: `-funcspec-min-codesize-savings=99`,
/// `-funcspec-min-latency-savings=233`, size 3).
/// `constant_fold_unary_op_operand` returned nothing, so both stayed priced and
/// the savings were 0.
#[test]
fn an_fneg_of_a_known_float_folds() {
    check(FNEG, &[("x", Actual::Float(3.0))], (2, 6), Pin { size: 99, latency: 233, function_size: 3 });
}

/// An `invoke` has its destination blocks among the arguments, which are no
/// constants: the pin's `visitCallBase` gives up at the first, so it never
/// folds. The verifier refuses invoking an intrinsic, the parser does not;
/// only that makes the callee foldable here.
#[test]
fn an_invoke_does_not_fold() {
    let got = savings(INVOKE, X3);
    assert_eq!(got, Savings { code_size: 0, latency: 0 });
}

/// The switch on `%x == 3` kills the blocks of the other two cases (2 + 3
/// instructions) and itself is priced: 6. The default block lives, as the
/// pin's `cases()` leaves it, and `%j` has four predecessors.
#[test]
fn a_switch_on_a_known_value_kills_the_other_cases() {
    check(SWITCH, X3, (6, 1), Pin { size: 63, latency: 18, function_size: 11 });
}

/// `%e` and `%e2`, which only `%e` reaches, die with the branch; `%j` has a
/// live predecessor and stays.
#[test]
fn a_branch_on_a_known_value_kills_the_blocks_only_the_dead_arm_reaches() {
    check(COND_BR, X3, (7, 2), Pin { size: 79, latency: 29, function_size: 10 });
}

/// `%e` is its own predecessor besides `%b0`: it dies with two predecessors
/// allowed and does not with one (the pin: `-funcspec-max-block-predecessors=1`
/// gives 42).
#[test]
fn a_dead_block_with_too_many_predecessors_is_kept() {
    check(PREDS, X3, (6, 2), Pin { size: 99, latency: 42, function_size: 7 });
    let one = VisitorLimits { max_block_predecessors: 1, ..LIMITS };
    let got = savings_under(PREDS, one, X3);
    assert_eq!(got, Savings { code_size: 2, latency: 2 });
    assert_agrees_with_pin(PREDS, &got, Pin { size: 42, latency: 42, function_size: 7 });
}

#[test]
fn a_freeze_of_a_known_number_is_that_number() {
    check(FREEZE, X3, (1, 1), Pin { size: 99, latency: 99, function_size: 2 });
}

#[test]
fn a_call_folds_when_the_callee_does_and_its_arguments_are_known() {
    check(CALL, X3, (1, 1), Pin { size: 39, latency: 39, function_size: 5 });
}

/// A pointer to a constant global: the `gep` folds, and so do the loads
/// through it and the sum of them.
#[test]
fn loads_from_a_known_global_fold() {
    check(LOAD, &[("p", Actual::Global("g"))], (4, 4), Pin { size: 83, latency: 83, function_size: 6 });
}

/// `%m` in the loop weighs its block's frequency over the entry's: 32, not 1.
#[test]
fn latency_is_weighted_by_the_block_frequency() {
    check(LOOP, X3, (1, 32), Pin { size: 28, latency: 471, function_size: 7 });
}

#[test]
fn float_compares_and_operators_fold_and_latency_is_three_for_an_fadd() {
    check(FCMP, &[("x", Actual::Float(2.0))], (3, 5), Pin { size: 99, latency: 149, function_size: 4 });
}
