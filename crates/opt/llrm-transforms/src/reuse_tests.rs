//! A build of a compile takes the function pipelines an earlier build ran over
//! the same, and gives what it gives alone.

use llrm_mir::context::{Constant, ConstantKind, Context, GlobalId};
use llrm_mir::module::Linkage;
use llrm_mir::passes::{Analyses, FunctionPass, PassManager, PreservedAnalyses, Unit};
use llrm_mir::program::{Program, ProgramAnalyses};

use crate::pipeline::{self, Applied};
use crate::reuse::{Counts, counts, joined, memoized};
use crate::trial;

/// `text` through the mid-end, and the function pipelines run and taken for it.
fn built(text: &str) -> (String, Counts) {
    let before = counts();
    let mut module = llrm_analysis::testing::parsed(text);
    Program::lend(&mut module, std::rc::Rc::new(llrm_x86_m16::Dos::pin_tuned()), |program| {
        pipeline::applied(program, &Applied::default())
    })
    .and_then(|done| done)
    .expect("optimizes");
    let now = counts();
    let (made, taken) = (now.made - before.made, now.taken - before.taken);
    (llrm_mir::print::module(&module), Counts { made, taken, opened: now.opened - before.opened })
}

/// `second` built after `first` in one compile, checked against `second` built
/// alone; the pipelines of each build.
fn after(
    first: &str,
    second: &str,
) -> (Counts, Counts) {
    let (alone, _) = built(second);
    let ((_, base), (text, again)) = memoized(|| (built(first), built(second)));
    assert_eq!(text, alone, "built after another module of the compile, it came out other than alone");
    (base, again)
}

/// `@leaf` with `body`, which `@caller` calls, and two functions that name
/// neither. The builds of a compile start from one module: a `body` is of
/// constants the others name, and the last.
fn module(body: &str) -> String {
    format!(
        "@cell = global i16 0

define i16 @caller(i16 %x) noinline {{
b0:
  store i16 5, ptr @cell
  %r = call i16 @leaf(i16 %x)
  %v = load i16, ptr @cell
  %s = add i16 %r, %v
  ret i16 %s
}}

define i16 @other(i16 %x) noinline {{
b0:
  %a = mul i16 %x, 12
  %b = add i16 %a, 0
  ret i16 %b
}}

define i16 @loops(i16 %n) noinline {{
b0:
  br label %b1

b1:
  %i = phi i16 [ 0, %b0 ], [ %j, %b2 ]
  %t = icmp slt i16 %i, %n
  br i1 %t, label %b2, label %b3

b2:
  store i16 %i, ptr @cell
  %j = add i16 %i, 1
  br label %b1

b3:
  ret i16 0
}}

define i16 @leaf(i16 %x) noinline {{
b0:
{body}}}
"
    )
}

/// Whether of [`module`]'s four functions only `@leaf`'s pipelines were made.
fn assert_only_the_leaf_ran(
    base: Counts,
    again: Counts,
) {
    let all = base.made + base.taken;
    assert!(base.made >= 4 && again.made + again.taken == all, "{again:?} of {base:?}: a run went uncounted");
    assert!(again.made > 0 && again.made <= all / 4, "{again:?} of {base:?}: @leaf is run and no other");
}

const PLAIN: &str = "  %r = add i16 %x, 1\n  ret i16 %r\n";

/// Every -Os trial ran every function's whole pipeline again: on a module of
/// an interpreter 1755 runs, 478 of them distinct, over half the compile.
#[test]
fn a_module_built_again_runs_no_function_pipeline() {
    let text = module(PLAIN);
    let (base, again) = after(&text, &text);
    assert!(base.made >= 4, "{base:?}: a pipeline a function");
    assert_eq!(again, Counts { made: 0, taken: base.made + base.taken, opened: 0 });
}

/// `@leaf` alone differs, in what its callers cannot see.
#[test]
fn a_function_that_changed_is_run_again_and_no_other() {
    let changed = module("  %r = sub i16 %x, 1\n  ret i16 %r\n");
    let (base, again) = after(&module(PLAIN), &changed);
    assert_only_the_leaf_ran(base, again);
}

/// A trial that marked a loop of one function added a node to the module's
/// metadata, and every function was run again: 124 of the 848 runs made in an
/// x86-32 -Os compile of one C module gave what an earlier one had.
#[test]
fn a_node_another_function_names_does_not_run_a_body_again() {
    let marked = module("  %r = add i16 %x, 1, !note !0\n  ret i16 %r\n") + "\n!0 = !{!\"marked\"}\n";
    let (base, again) = after(&module(PLAIN), &marked);
    assert_only_the_leaf_ran(base, again);
}

/// The passes ahead of the inliner ran over the whole module in every build of
/// a trial: 3% to 10% of the x86-32 -Os compiles of ten C modules, for one
/// result in each.
#[test]
fn the_passes_ahead_of_the_inliner_are_run_once_for_the_builds_of_a_module() {
    memoized(|| {
        let builds = [
            built(&module(PLAIN)),
            trial::with_refused_lookup_tables(|| built(&module(PLAIN))),
            trial::with(400, || built(&module(PLAIN))),
            built(&module("  %r = sub i16 %x, 1\n  ret i16 %r\n")),
        ];
        let opened = builds.map(|(_, counts)| counts.opened);
        assert_eq!(opened, [1, 0, 0, 1], "for the first build and for the module that is another");
    });
}

/// The objects a module's memory facts are about are numbered as they are met,
/// and the runs past the inliner are kept by facts that hold those numbers. The
/// first build had met what the passes ahead of it remove, here `@gone`, and
/// one that took what they left had not: 342 of the 848 runs of an x86-32 -Os
/// compile were made again.
#[test]
fn a_build_that_took_the_opening_runs_no_function_pipeline() {
    let text = "@gone = global i16 0
@cell = global i16 0

define void @leaf(i16 %x) noinline {
b0:
  %dead = load i16, ptr @gone
  store i16 %x, ptr @cell
  ret void
}

define i16 @caller(i16 %x) noinline {
b0:
  call void @leaf(i16 %x)
  %r = load i16, ptr @cell
  ret i16 %r
}
";
    let (base, again) = after(text, text);
    assert_eq!(again, Counts { made: 0, taken: base.made + base.taken, opened: 0 });
}

/// Each module of a program joins the ids of the compile in turn, so that only
/// the last one's are still those of the compile when the passes begin.
#[test]
fn a_program_of_two_modules_is_built_in_a_compile_as_alone() {
    let both = || {
        let modules = [PLAIN, "  %r = sub i16 %x, 1\n  ret i16 %r\n"].map(module);
        let modules = modules.iter().map(|text| llrm_analysis::testing::parsed(text)).collect();
        let mut program = Program::new(modules, std::rc::Rc::new(llrm_x86_m16::Dos::pin_tuned())).expect("lays out");
        pipeline::applied(&mut program, &Applied::default()).expect("optimizes");
        program.modules.iter().map(llrm_mir::print::module).collect::<String>()
    };
    assert_eq!(memoized(|| [both(), both()]), [both(), both()]);
}

/// What those passes left beside the module goes to the next build too, and one
/// that asked for a switch is run again where the switch is other.
#[test]
fn an_opening_leaves_its_clones_and_is_run_again_under_another_switch() {
    let opened = || {
        let mut module = llrm_analysis::testing::parsed(&module(PLAIN));
        let runs = joined(&mut module.context).expect("inside a compile");
        let mut program =
            Program::new(vec![module], std::rc::Rc::new(llrm_x86_m16::Dos::pin_tuned())).expect("lays out");
        let cloning = crate::ipacp::Shared::default();
        let mut ran = false;
        let mut run = |program: &mut Program, _: &mut ProgramAnalyses| {
            ran = true;
            program.modules[0].globals[0].linkage =
                if trial::refusing_lookup_tables() { Linkage::Private } else { Linkage::Internal };
            cloning.borrow_mut().note(GlobalId(1), GlobalId(2));
            Ok(Vec::new())
        };
        runs.opened("passes", &mut program, &mut ProgramAnalyses::default(), &cloning, &mut run).expect("runs");
        (ran, program.modules[0].globals[0].linkage, cloning.take())
    };
    memoized(|| {
        let (first, linkage, clones) = opened();
        assert!(first && linkage == Linkage::Internal && clones != Default::default());
        assert_eq!(opened(), (false, linkage, clones));
        let (ran, linkage, _) = trial::with_refused_lookup_tables(opened);
        assert!(ran && linkage == Linkage::Private, "asked under another switch");
    });
}

/// The nodes were read again for each proxy the functions were run under,
/// though none had been added: 1.1% of an x86-32 -Os compile of one C module.
#[test]
fn the_metadata_is_not_read_again_for_each_function() {
    let read = |functions: usize| {
        let more: String = (0..functions)
            .map(|at| {
                format!(
                    "define i16 @f{at}(i16 %x) noinline {{\nb0:\n  %r = add i16 %x, 1, !note !0\n  ret i16 %r\n}}\n"
                )
            })
            .collect();
        let before = super::NUMBERED.with(std::cell::Cell::get);
        memoized(|| built(&format!("{more}!0 = !{{!\"marked\"}}\n")));
        super::NUMBERED.with(std::cell::Cell::get) - before
    };
    let (few, many) = (read(3), read(30));
    assert!(few > 0 && few == many, "{few} nodes for 3 functions, {many} for 30");
}

/// The branch weights a body names are read through its node.
#[test]
fn a_body_is_run_again_where_a_node_it_names_changed() {
    let weighed = |weight: u32| {
        module(PLAIN).replace("label %b2, label %b3", "label %b2, label %b3, !prof !0")
            + &format!("\n!0 = !{{!\"branch_weights\", i32 {weight}, i32 1}}\n")
    };
    let (base, again) = after(&weighed(1), &weighed(2000));
    assert_only_the_leaf_ran(base, again);
}

/// `@caller`'s text is the same, and the leaf it calls now writes the cell it
/// loads after the call: taken from the first build, the load was 5.
#[test]
fn a_caller_is_run_again_where_its_callee_writes_other_memory() {
    let changed = module("  store i16 %x, ptr @cell\n  %r = add i16 %x, 1\n  ret i16 %r\n");
    let (_, again) = after(&module(PLAIN), &changed);
    assert!(again.made >= 2, "{again:?}: @leaf and @caller");
    assert!(again.taken > 0, "{again:?}: the others are taken");
}

/// A constant table's cell folds into the body that loads it, whose text does
/// not say what the table holds.
#[test]
fn a_body_is_run_again_where_a_constant_it_loads_changed() {
    let table = |held: &str| {
        format!(
            "@a = constant [2 x i16] [i16 7, i16 3]\n\
             @b = constant [2 x i16] [i16 3, i16 7]\n\
             @table = internal constant [2 x i16] {held}\n\
             define i16 @f() {{\nb0:\n  \
             %v = load i16, ptr getelementptr ([2 x i16], ptr @table, i16 0, i16 1)\n  \
             ret i16 %v\n}}\n\
             define i16 @g(i16 %x) {{\nb0:\n  %r = add i16 %x, 3\n  ret i16 %r\n}}\n"
        )
    };
    let (_, again) = after(&table("[i16 7, i16 3]"), &table("[i16 3, i16 7]"));
    assert!(again.taken > 0, "{again:?}: @g is taken");
    assert_eq!(again.taken, again.made, "{again:?}: @g is taken and @f is not");
}

/// `@f` names `@at` alone, and folds to what the constant `@at` points to
/// holds.
#[test]
fn a_body_is_run_again_where_a_constant_behind_one_it_loads_changed() {
    let held = |value: i16| {
        format!(
            "@a = constant i16 7\n\
             @b = constant i16 3\n\
             @held = internal constant i16 {value}\n\
             @at = internal constant [1 x ptr] [ptr @held]\n\
             define i16 @f() {{\nb0:\n  \
             %p = load ptr, ptr @at\n  \
             %v = load i16, ptr %p\n  \
             ret i16 %v\n}}\n"
        )
    };
    let (base, again) = after(&held(7), &held(3));
    assert!(base.made > 0 && again.made > 0, "{again:?} of {base:?}: @f is run again");
}

/// A trial's switch reaches only the bodies that ask for it, and what they note
/// for the driver is noted again where a run is taken.
#[test]
fn a_switch_no_pass_asked_for_does_not_run_a_body_again() {
    let text = module(PLAIN);
    memoized(|| {
        let (base, first) = built(&text);
        let (made, again) = trial::with_refused_lookup_tables(|| built(&text));
        assert_eq!(made, base);
        assert!(first.made >= 4, "{first:?}: a pipeline a function");
        assert_eq!(again, Counts { made: 0, taken: first.made + first.taken, opened: 0 });
    });
}

/// The unroll trial changes the loops it unrolls. Its loop passes asked for it
/// at every loop, so a trial ran each body with a loop again.
#[test]
fn a_loop_no_trial_can_unroll_is_not_run_again_for_one() {
    let text = module(PLAIN);
    assert!(text.contains("@loops("), "a loop of unknown trips");
    memoized(|| {
        let (base, first) = built(&text);
        let (made, again) = trial::with(400, || built(&text));
        assert_eq!(made, base);
        assert_eq!(again, Counts { made: 0, taken: first.made + first.taken, opened: 0 });
    });
}

/// Each unroll trial leaves out other loops than the one before. A run that
/// asked for one was never kept: every body with a loop the trial unrolls was
/// run again in each.
#[test]
fn a_loop_two_trials_unroll_alike_is_run_once() {
    let text = "@cell = global i16 0

define void @f(i16 %x) noinline {
b0:
  br label %head
head:
  %i = phi i16 [ 0, %b0 ], [ %next, %head ]
  %v = mul i16 %i, %x
  store volatile i16 %v, ptr @cell
  %next = add i16 %i, 1
  %more = icmp ult i16 %next, 60
  br i1 %more, label %head, label %done
done:
  ret void
}
";
    memoized(|| {
        let tried = |out: &[trial::LoopAt]| trial::attempt(1000, out, || built(text));
        let ((all, first), unrolled) = tried(&[]);
        let at = unrolled.loops.first().expect("a trial unrolls the loop").at.clone();
        let ((same, again), _) = tried(&[trial::LoopAt { function: "g".to_owned(), ..at.clone() }]);
        assert_eq!(same, all);
        assert_eq!(again, Counts { made: 0, taken: first.made + first.taken, opened: 0 });
        let ((left, _), out) = tried(&[at]);
        assert!(left != all && out.loops.is_empty(), "the loop left out stays one:\n{left}");
    });
}

/// The passes after the globals nothing names are dropped run on renumbered
/// constants: 377 of a module's 393 late runs were made again, for no build's
/// ids were another's past that point.
#[test]
fn a_body_is_taken_after_the_dead_globals_are_dropped() {
    let text = |leaf: &str| format!("@dead = internal global i16 9\n{}", module(leaf));
    let (base, again) = after(&text(PLAIN), &text("  %r = sub i16 %x, 1\n  ret i16 %r\n"));
    assert_only_the_leaf_ran(base, again);
    let (none_dead, _) = after(&module(PLAIN), &module(PLAIN));
    assert_eq!(base.made + base.taken, none_dead.made + none_dead.taken, "each run after the drop is kept too");
}

/// `@leaf` keeps a global in one build that is dead in the other. The sweep
/// gave the globals after it other ids, and no late run of a body that names
/// one was taken: 1,400 pipelines of an x86-32 -Os compile of one C module.
#[test]
fn a_body_is_taken_where_another_global_was_dead() {
    // The address of `@table` escapes in both builds until the sweep, so that
    // the module's memory facts are the same.
    let text = |leaf: &str| {
        format!(
            "@table = internal global i16 9
{}
define internal ptr @gone() noinline {{
b0:
  ret ptr @table
}}
",
            module(leaf)
        )
    };
    let uses = "  %t = ptrtoint ptr @table to i16\n  %r = add i16 %x, %t\n  ret i16 %r\n";
    let (base, again) = after(&text(PLAIN), &text(uses));
    assert_eq!(again.made + again.taken, base.made + base.taken, "a run went uncounted");
    assert!(again.taken > again.made, "{again:?} of {base:?}: the late runs of the three others are taken");
}

/// The module past the first sweep of dead globals, in a build of [`module`]
/// with a dead `@table`.
fn swept(directory: &str) -> String {
    let directory = std::env::temp_dir().join(format!("llrm-{directory}-{}", std::process::id()));
    let mut module = llrm_analysis::testing::parsed(&format!("@table = internal global i16 9\n{}", module(PLAIN)));
    let applied = Applied { dump: Some(directory.clone()), ..Applied::default() };
    Program::lend(&mut module, std::rc::Rc::new(llrm_x86_m16::Dos::pin_tuned()), |program| {
        pipeline::applied(program, &applied)
    })
    .and_then(|done| done)
    .expect("optimizes");
    let mut stages: Vec<_> = std::fs::read_dir(&directory).expect("dumps").map(|one| one.unwrap().path()).collect();
    stages.sort();
    let first = stages.iter().find(|one| one.to_string_lossy().contains("globaldce")).expect("a sweep's dump");
    let text = std::fs::read_to_string(first).expect("a dump");
    std::fs::remove_dir_all(&directory).expect("removed");
    text
}

/// A compile that builds its module once carried the emptied globals through
/// the late passes for no other build: 0.1% of the -O2 and -O3 compiles of 126
/// C modules.
#[test]
fn only_a_compile_that_keeps_its_runs_carries_emptied_globals() {
    let count = |text: &str| text.lines().filter(|line| line.starts_with('@')).count();
    let (alone, kept) = (swept("swept-alone"), memoized(|| swept("swept-kept")));
    assert_eq!((count(&alone), count(&kept)), (1, 2), "@cell, and the emptied @table:\n{alone}\n{kept}");
}

/// Declares `@helper` for a body of two instructions.
struct Helped;

impl FunctionPass for Helped {
    fn name(&self) -> &'static str {
        "helped"
    }

    fn run(
        &mut self,
        unit: &mut Unit,
        analyses: &mut Analyses,
    ) -> PreservedAnalyses {
        let runs = joined(unit.context).expect("inside a compile");
        runs.run(&"helped".into(), unit, analyses, |unit, _| {
            if unit.function.live_instructions() == 2 {
                let ty = unit.function.ty;
                unit.declared.declare("helper", ty);
            }
            PreservedAnalyses::all()
        })
    }
}

/// One pass over a module asks its names for each function in turn. `@second`
/// found the `@helper` that `@first` had declared, and that was not noted as
/// its own question: in a build whose `@first` needs none, `@second`'s run was
/// taken and nobody declared `@helper`.
#[test]
fn a_function_that_used_anothers_declaration_makes_its_own_without_it() {
    let text = |first: &str| {
        format!(
            "define i16 @first(i16 %x) {{\nb0:\n{first}  ret i16 %x\n}}\n\
             define i16 @second(i16 %x) {{\nb0:\n  %r = add i16 %x, 1\n  ret i16 %r\n}}\n"
        )
    };
    let helped = |text: &str| {
        let mut module = llrm_analysis::testing::parsed(text);
        joined(&mut module.context);
        let mut passes = PassManager::default();
        passes.add(Helped);
        passes.run_module(&mut module, std::rc::Rc::new(llrm_x86_m16::Dos::pin_tuned())).expect("runs");
        llrm_mir::print::module(&module)
    };
    let again = memoized(|| {
        helped(&text("  %r = add i16 %x, 1\n"));
        helped(&text(""))
    });
    assert!(again.contains("declare i16 @helper(i16)"), "@second needs it:\n{again}");
}

/// The passes from the late cleanup to CodeGenPrepare each ran over every
/// function in every build of a trial, with no result kept: 5% of the
/// instructions of an x86-32 -Os compile of 126 C modules, 7% of an arm64 one.
#[test]
fn the_passes_before_selection_are_taken_too() {
    use llrm_mir::counts::{Event, get};
    let text = "define void @fill(ptr %p, i16 %n) {
b0:
  br label %b1

b1:
  %i = phi i16 [ 0, %b0 ], [ %j, %b1 ]
  %at = getelementptr i16, ptr %p, i16 %i
  store volatile i16 %i, ptr %at
  %j = add i16 %i, 1
  %t = icmp slt i16 %j, %n
  br i1 %t, label %b1, label %b2

b2:
  ret void
}
";
    let looked_at = || {
        let before = get(Event::LsrLoops);
        built(text);
        get(Event::LsrLoops) - before
    };
    let (first, second) = memoized(|| (looked_at(), looked_at()));
    assert!(first > 0, "premise: LSR looks at the loop");
    assert_eq!(second, 0, "loops LSR looked at again in a build that changed nothing");
}

/// One build adds a type and renumbers its globals, and the next adds another
/// type before it does. Both types were given one id, so no later build could
/// take a run made past the renumbering: 2,788 of the 8,101 pipelines of an
/// x86-32 -Os compile of one C module were run with nothing kept.
#[test]
fn builds_that_add_different_types_still_share_runs_past_a_renumbering() {
    let base = Context::default();
    let pointer = base.types.ptr(0);
    for global in [GlobalId(0), GlobalId(1)] {
        base.constant(Constant { ty: pointer, kind: ConstantKind::Global(global) });
    }
    let built = |bits: u32| {
        let mut context = base.clone();
        assert!(joined(&mut context).is_some(), "the build begins as the one before");
        context.types.int(bits);
        context.renumber_globals(&|one| one.0.checked_sub(1).map(GlobalId));
        joined(&mut context).is_some()
    };
    memoized(|| {
        assert!(built(17), "premise: the first build past the renumbering");
        assert!(built(19), "an id names one type in each build");
    });
}
