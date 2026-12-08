//! `FunctionSpecializer` over the pin's own tests
//! (`llvm/test/Transforms/FunctionSpecialization/*.ll`); each expected text is
//! what the pin's `opt -passes='ipsccp<func-spec>'` makes of the same module.

use std::rc::Rc;

use llrm_mir::program::Program;

use super::Options;
use crate::ipsccp::run_ipsccp_options;
use crate::testing::{parsed, printed};

/// A machine with x86-64's cost model, as the pin's tests run with a default
/// x86 triple.
struct X86Costs(Rc<llrm_x86::tti::X86>);

impl llrm_mir::target::Machine for X86Costs {
    fn tti(&self) -> Option<Rc<dyn llrm_mir::tti::Tti>> {
        Some(self.0.clone())
    }

    fn spaces(&self) -> llrm_mir::spaces::Spaces {
        llrm_mir::target::Neutral.spaces()
    }

    fn foreign_span(
        &self,
        a: (i64, i64),
        b: (i64, i64),
        c: i64,
    ) -> Option<(i64, i64)> {
        llrm_mir::target::Neutral.foreign_span(a, b, c)
    }

    fn costs(&self) -> llrm_mir::target::OperationCosts {
        llrm_mir::target::Neutral.costs()
    }

    fn registers(&self) -> i64 {
        llrm_mir::target::Neutral.registers()
    }

    fn call_registers(&self) -> i64 {
        llrm_mir::target::Neutral.call_registers()
    }

    fn address_forms(&self) -> Vec<llrm_mir::target::AddressForm> {
        llrm_mir::target::Neutral.address_forms()
    }
}

/// `text` after `ipsccp<func-spec>` with `options`.
fn specialised(
    text: &str,
    options: Options,
) -> String {
    let mut module = parsed(text);
    let machine = X86Costs(Rc::new(llrm_x86::tti::X86::of_cpu("x86-64").unwrap()));
    Program::lend(&mut module, Rc::new(machine), |program| run_ipsccp_options(program, options)).expect("a program");
    printed(&module)
}

#[test]
fn test_function_specialization_ll_clones_compute_for_plus_and_minus() {
    let options = Options { min_function_size: 3, ..Options::default() };
    let text = specialised(include_str!("../tests/fs/function-specialization.ll"), options);
    assert!(text.contains("call i64 @compute.specialized.1(i64 %x, ptr @plus)"), "{text}");
    assert!(text.contains("call i64 @compute.specialized.2(i64 %x, ptr @minus)"), "{text}");
    assert!(text.contains("define internal i64 @compute.specialized.1(i64 %x, ptr %binop)"), "{text}");
    assert!(text.contains("call i64 @plus(i64 %x)"), "{text}");
    assert!(text.contains("call i64 @minus(i64 %x)"), "{text}");
}

/// `Options` from `name=value` pairs, the pin's flags by their field.
fn options_of(pairs: &[&str]) -> Options {
    let mut options = Options::default();
    for pair in pairs {
        let (name, value) = pair.split_once('=').expect("name=value");
        let number = value.parse::<u32>().unwrap_or(0);
        match name {
            "force" => options.force = value == "true",
            "max_iters" => options.max_iters = number,
            "max_clones" => options.max_clones = number,
            "min_function_size" => options.min_function_size = number,
            "max_code_size_growth" => options.max_code_size_growth = number,
            "min_code_size_savings" => options.min_code_size_savings = number,
            "min_latency_savings" => options.min_latency_savings = number,
            "min_inlining_bonus" => options.min_inlining_bonus = number,
            "on_address" => options.on_address = value == "true",
            "literal_constant" => options.literal_constant = value == "true",
            "max_block_predecessors" => options.max_block_predecessors = number,
            "max_incoming_phi_values" => options.max_incoming_phi_values = number,
            "max_discovery_iterations" => options.max_discovery_iterations = number,
            other => panic!("option {other}"),
        }
    }
    options
}

/// (test, module, the pin's flags as `Options` pairs, the calls to its clones
/// as `@name(args)` in the pin's output of `opt -passes='ipsccp<func-spec>'`).
const PIN_SPECIALISES: &[(&str, &str, &[&str], &[&str])] = &[
    (
        "bug55000-read-uninitialized-value",
        include_str!("../tests/fs/bug55000-read-uninitialized-value.ll"),
        &["force=true", "max_iters=2", "max_clones=1", "literal_constant=true"],
        &[
            "foo.specialized.1(ptr %this, ptr undef, ptr undef, ptr undef, ptr null, i64 0, i1 %arg)",
            "foo.specialized.2(ptr %this, ptr undef, ptr undef, ptr undef, ptr %Offsets, i64 0, i1 %arg)",
        ],
    ),
    (
        "compiler-crash-60191",
        include_str!("../tests/fs/compiler-crash-60191.ll"),
        &["force=true"],
        &[
            "func.specialized.1(ptr @f0, i32 0, ptr null)",
            "func.specialized.2(ptr @f1, i32 1, ptr @A)",
            "func.specialized.3(ptr @f2, i32 2, ptr @A)",
        ],
    ),
    (
        "compiler-crash-promote-alloca",
        include_str!("../tests/fs/compiler-crash-promote-alloca.ll"),
        &["force=true"],
        &[
            "bar.specialized.1(ptr nonnull %2, ptr nonnull @block)",
            "bar.specialized.2(ptr nonnull %2, ptr nonnull getelementptr inbounds ([8 x i8], ptr @block, i64 0, i64 4)",
        ],
    ),
    (
        "constant-struct",
        include_str!("../tests/fs/constant-struct.ll"),
        &["force=true"],
        &[
            "add.specialized.1({ i32, i32 } { i32 2, i32 3 }, { i32, i32 } %yy)",
            "add.specialized.2({ i32, i32 } %xx, { i32, i32 } { i32 3, i32 2 })",
        ],
    ),
    (
        "discover-transitive-phis",
        include_str!("../tests/fs/discover-transitive-phis.ll"),
        &["min_function_size=20", "literal_constant=true"],
        &[
            "foo.specialized.1(i64 3, i1 %c1, i1 %c2, i1 %c3, i1 %c4, i1 %c5, i1 %c6, i1 %c7, i1 %c8, i1 %c9, i1 %c10)",
            "foo.specialized.2(i64 4, i1 %c1, i1 %c2, i1 %c3, i1 %c4, i1 %c5, i1 %c6, i1 %c7, i1 %c8, i1 %c9, i1 %c10)",
        ],
    ),
    (
        "function-specialization-constant-expression",
        include_str!("../tests/fs/function-specialization-constant-expression.ll"),
        &["force=true", "literal_constant=false"],
        &[
            "func2.specialized.1(ptr getelementptr inbounds nuw (i8, ptr @Global, i64 16)",
            "func2.specialized.2(ptr getelementptr inbounds nuw (i8, ptr @Global, i64 8)",
        ],
    ),
    (
        "function-specialization-constant-expression3",
        include_str!("../tests/fs/function-specialization-constant-expression3.ll"),
        &["force=true"],
        &[
            "wombat.specialized.1(ptr undef, i64 undef, i64 undef, ptr @quux)",
            "wombat.specialized.2(ptr undef, i64 undef, i64 undef, ptr @eggs)",
        ],
    ),
    (
        "function-specialization-constant-expression6",
        include_str!("../tests/fs/function-specialization-constant-expression6.ll"),
        &["force=true"],
        &["bar.specialized.1(ptr @S)"],
    ),
    (
        "function-specialization-constant-integers",
        include_str!("../tests/fs/function-specialization-constant-integers.ll"),
        &["literal_constant=true", "force=true"],
        &["foo.specialized.1(i1 false)", "foo.specialized.2(i1 true)"],
    ),
    (
        "function-specialization-implicit-ref",
        include_str!("../tests/fs/function-specialization-implicit-ref.ll"),
        &["force=true"],
        &["compute.specialized.1(i64 %x, ptr @plus)", "compute.specialized.2(i64 %x, ptr @minus)"],
    ),
    (
        "function-specialization-minsize3",
        include_str!("../tests/fs/function-specialization-minsize3.ll"),
        &["min_function_size=3"],
        &["compute.specialized.1(i64 %x, ptr @plus)"],
    ),
    (
        "function-specialization-nonconst-glob",
        include_str!("../tests/fs/function-specialization-nonconst-glob.ll"),
        &["force=true"],
        &["foo.specialized.1(i32 %x, ptr @A)"],
    ),
    (
        "function-specialization-recursive2",
        include_str!("../tests/fs/function-specialization-recursive2.ll"),
        &["force=true", "max_iters=2"],
        &["recursiveFunc.specialized.1(ptr nonnull @Global)"],
    ),
    (
        "function-specialization-recursive3",
        include_str!("../tests/fs/function-specialization-recursive3.ll"),
        &["force=true", "max_iters=2"],
        &["recursiveFunc.specialized.1(ptr nonnull @Global)"],
    ),
    (
        "function-specialization-recursive4",
        include_str!("../tests/fs/function-specialization-recursive4.ll"),
        &["force=true", "max_iters=2"],
        &["recursiveFunc.specialized.1(ptr nonnull @Global)"],
    ),
    (
        "function-specialization-stats",
        include_str!("../tests/fs/function-specialization-stats.ll"),
        &["force=true"],
        &["compute.specialized.1(i64 %x, ptr @plus)", "compute.specialized.2(i64 %x, ptr @minus)"],
    ),
    (
        "function-specialization",
        include_str!("../tests/fs/function-specialization.ll"),
        &["min_function_size=3"],
        &["compute.specialized.1(i64 %x, ptr @plus)", "compute.specialized.2(i64 %x, ptr @minus)"],
    ),
    (
        "function-specialization2",
        include_str!("../tests/fs/function-specialization2.ll"),
        &["literal_constant=false", "force=true"],
        &[
            "func.specialized.1(ptr %0, i32 %12, ptr @decrement)",
            "func.specialized.1(ptr %0, i32 0, ptr nonnull @decrement)",
            "func.specialized.2(ptr %0, i32 %1, ptr nonnull @increment)",
            "func.specialized.2(ptr %0, i32 %12, ptr @increment)",
        ],
    ),
    (
        "function-specialization4",
        include_str!("../tests/fs/function-specialization4.ll"),
        &["force=true"],
        &["foo.specialized.1(i32 %x, ptr @A, ptr @C)", "foo.specialized.2(i32 %y, ptr @B, ptr @D)"],
    ),
    (
        "get-possible-constants",
        include_str!("../tests/fs/get-possible-constants.ll"),
        &["literal_constant=false"],
        &[
            "f.specialized.3(i32 noundef %pcall, ptr noundef nonnull @p1)",
            "f.specialized.3(i32 noundef %x, ptr noundef nonnull @p1)",
            "f.specialized.4(i32 noundef %pcall, ptr noundef nonnull @p0)",
            "f.specialized.4(i32 noundef %x, ptr noundef nonnull @p0)",
            "g.specialized.1(i32 noundef %x, ptr noundef nonnull @p0)",
            "g.specialized.2(i32 noundef %x, ptr noundef nonnull @p1)",
        ],
    ),
    (
        "global-rank",
        include_str!("../tests/fs/global-rank.ll"),
        &["literal_constant=false", "max_clones=1"],
        &[
            "f.specialized.1(i32 noundef %x, ptr noundef nonnull @qq, ptr noundef nonnull @pp)",
            "f.specialized.2(i32 noundef %x, ptr noundef nonnull @pp, ptr noundef nonnull @qq)",
        ],
    ),
    (
        "identical-specializations",
        include_str!("../tests/fs/identical-specializations.ll"),
        &["force=true", "literal_constant=false"],
        &[
            "compute.specialized.1(i64 %x, i64 %y, ptr %binop1, ptr @plus)",
            "compute.specialized.1(i64 %x, i64 %y, ptr @plus, ptr @plus)",
            "compute.specialized.2(i64 %ph, i64 42, ptr @plus, ptr @minus)",
            "compute.specialized.2(i64 %x, i64 %y, ptr @plus, ptr @minus)",
            "compute.specialized.3(i64 %x, i64 %y, ptr @minus, ptr @plus)",
            "compute.specialized.3(i64 %x, i64 %y, ptr @minus, ptr @plus)",
        ],
    ),
    (
        "interposable",
        include_str!("../tests/fs/interposable.ll"),
        &["force=true"],
        &["linkonce_odr_callee.specialized.1(i32 1, i32 2)"],
    ),
    (
        "maxgrowth",
        include_str!("../tests/fs/maxgrowth.ll"),
        &["min_function_size=1"],
        &["add.specialized.1(i32 0, i32 %n)", "add.specialized.2(i32 1, i32 %n)", "add.specialized.3(i32 1, i32 1)"],
    ),
    (
        "noinline",
        include_str!("../tests/fs/noinline.ll"),
        &["literal_constant=false"],
        &[
            "f.specialized.1(i32 noundef %x, ptr noundef nonnull @p1)",
            "f.specialized.2(i32 noundef %x, ptr noundef nonnull @p0)",
        ],
    ),
    ("noipa", include_str!("../tests/fs/noipa.ll"), &["force=true"], &["foo.specialized.1(i32 0, i32 5)"]),
    (
        "phi-nodes-can-constfold",
        include_str!("../tests/fs/phi-nodes-can-constfold.ll"),
        &["min_function_size=10", "literal_constant=true"],
        &["foo.specialized.1(i64 3, i1 %c1, i1 %c2, i1 %c3, i1 %c4)"],
    ),
    (
        "phi-nodes-non-constfoldable",
        include_str!("../tests/fs/phi-nodes-non-constfoldable.ll"),
        &["min_function_size=10", "literal_constant=true"],
        &["foo.specialized.1(i64 3, i64 3, i1 %c1, i1 %c2, i1 %c3, i1 %c4)"],
    ),
    (
        "profile-counts",
        include_str!("../tests/fs/profile-counts.ll"),
        &["force=true"],
        &[
            "foo.specialized.1(i32 %x, ptr @A)",
            "foo.specialized.1(i32 %x, ptr @A)",
            "foo.specialized.2(i32 %y, ptr @B)",
            "foo.specialized.2(i32 %y, ptr @B)",
            "foo.specialized.2(i32 %y, ptr @B)",
            "foo.specialized.2(i32 %y, ptr @B)",
        ],
    ),
    (
        "promoteContantStackValues",
        include_str!("../tests/fs/promoteContantStackValues.ll"),
        &["force=true", "max_iters=1"],
        &["recursiveFunc.specialized.1(ptr nonnull @specialized.arg.1, i32 1, ptr nonnull @specialized.arg.2)"],
    ),
    (
        "remove-dead-recursive-function",
        include_str!("../tests/fs/remove-dead-recursive-function.ll"),
        &["min_function_size=3"],
        &[
            "compute.specialized.1(i64 %sub, ptr @plus)",
            "compute.specialized.1(i64 %x, ptr @plus)",
            "compute.specialized.2(i64 %sub, ptr @minus)",
            "compute.specialized.2(i64 %x, ptr @minus)",
        ],
    ),
    (
        "solver-constants",
        include_str!("../tests/fs/solver-constants.ll"),
        &["min_function_size=1"],
        &["test.specialized.1(i1 false, i1 false)"],
    ),
    (
        "solver-dead-blocks",
        include_str!("../tests/fs/solver-dead-blocks.ll"),
        &["min_function_size=1"],
        &["test.specialized.1(i1 true, i1 true)"],
    ),
    (
        "specialization-order",
        include_str!("../tests/fs/specialization-order.ll"),
        &["force=true"],
        &[
            "f.specialized.1(i32 %x, i32 %y, ptr @sub, ptr %v)",
            "f.specialized.2(i32 %x, i32 %y, ptr @sub, ptr @add)",
            "f.specialized.3(i32 %x, i32 %y, ptr @add, ptr @add)",
        ],
    ),
    (
        "ssa-copy",
        include_str!("../tests/fs/ssa-copy.ll"),
        &["min_function_size=1"],
        &["test_ssa_copy.specialized.1(i32 0)"],
    ),
    (
        "track-ptr-return",
        include_str!("../tests/fs/track-ptr-return.ll"),
        &["force=true"],
        &[
            "compute.specialized.3(ptr @plus)",
            "compute.specialized.4(ptr @minus)",
            "select_op.specialized.1(ptr @global_true)",
            "select_op.specialized.2(ptr @global_false)",
        ],
    ),
    (
        "track-return",
        include_str!("../tests/fs/track-return.ll"),
        &["force=true", "literal_constant=true", "max_iters=3"],
        &[
            "bar.specialized.5(i64 3)",
            "bar.specialized.6(i64 4)",
            "binop.specialized.3(i64 4, i64 -1)",
            "binop.specialized.4(i64 3, i64 1)",
            "foo.specialized.1(i1 true, i64 3, i64 1)",
            "foo.specialized.2(i1 false, i64 4, i64 -1)",
        ],
    ),
];

const PIN_LEAVES_ALONE: &[(&str, &str, &[&str], &[&str])] = &[
    ("bug52821-use-after-free", include_str!("../tests/fs/bug52821-use-after-free.ll"), &[], &[]),
    (
        "function-specialization-always-inline",
        include_str!("../tests/fs/function-specialization-always-inline.ll"),
        &["force=true"],
        &[],
    ),
    (
        "function-specialization-constant-expression4",
        include_str!("../tests/fs/function-specialization-constant-expression4.ll"),
        &["force=true"],
        &[],
    ),
    (
        "function-specialization-constant-expression5",
        include_str!("../tests/fs/function-specialization-constant-expression5.ll"),
        &["force=true", "on_address=true"],
        &[],
    ),
    ("function-specialization-minsize", include_str!("../tests/fs/function-specialization-minsize.ll"), &[], &[]),
    (
        "function-specialization-minsize2",
        include_str!("../tests/fs/function-specialization-minsize2.ll"),
        &["min_function_size=3"],
        &[],
    ),
    (
        "function-specialization-nodup",
        include_str!("../tests/fs/function-specialization-nodup.ll"),
        &["force=true"],
        &[],
    ),
    (
        "function-specialization-noexec",
        include_str!("../tests/fs/function-specialization-noexec.ll"),
        &["force=true"],
        &[],
    ),
    ("function-specialization-optsize", include_str!("../tests/fs/function-specialization-optsize.ll"), &[], &[]),
    (
        "function-specialization-poison",
        include_str!("../tests/fs/function-specialization-poison.ll"),
        &["force=true"],
        &[],
    ),
    ("function-specialization3", include_str!("../tests/fs/function-specialization3.ll"), &[], &[]),
    ("function-specialization5", include_str!("../tests/fs/function-specialization5.ll"), &["force=true"], &[]),
    ("literal-const", include_str!("../tests/fs/literal-const.ll"), &[], &[]),
    (
        "no-spec-unused-arg",
        include_str!("../tests/fs/no-spec-unused-arg.ll"),
        &["force=true", "literal_constant=true"],
        &[],
    ),
    ("recursive-penalty", include_str!("../tests/fs/recursive-penalty.ll"), &[], &[]),
    (
        "specialize-multiple-arguments",
        include_str!("../tests/fs/specialize-multiple-arguments.ll"),
        &["literal_constant=false", "max_clones=0", "min_function_size=14"],
        &[],
    ),
];

/// Every call to a clone the pin makes (by name and arguments) is made, in the
/// module of each of its tests that this translation reads: the pin's names
/// follow its candidate order, so a different use order or heap order shows
/// as a swapped suffix.
#[test]
fn the_pin_tests_specialise_the_calls_the_pin_does() {
    let mut wrong = Vec::new();
    for (name, module, pairs, calls) in PIN_SPECIALISES {
        let text = specialised(module, options_of(pairs));
        for call in *calls {
            if !text.contains(&format!("@{call}")) {
                wrong.push(format!("{name}: no `@{call}`"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The pin's tests where it makes no clone: neither do we.
#[test]
fn the_pin_tests_where_it_makes_no_clone_make_none_here() {
    let mut wrong = Vec::new();
    for (name, module, pairs, _) in PIN_LEAVES_ALONE {
        let text = specialised(module, options_of(pairs));
        if text.contains(".specialized.") {
            wrong.push(format!("{name} made a clone"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// call_clobbers_flags at x86-64 -O3 printed garbage: the clones ended `ret
/// poison` while `main` still read their results, and the three clones were
/// then merged into one. The pin's `opt -passes='ipsccp<func-spec>'
/// -funcspec-for-literal-constant -funcspec-min-function-size=1` reports 101,
/// 103 and 56.
#[test]
fn a_clone_whose_callee_is_specialised_next_still_gives_its_callers_the_result() {
    let options = Options { literal_constant: true, min_function_size: 1, ..Options::default() };
    let text = specialised(include_str!("../tests/fs/specialised-returns.ll"), options);
    for value in [101, 103, 56] {
        assert!(text.contains(&format!("call void @report(i64 {value})")), "{value}\n{text}");
    }
}
