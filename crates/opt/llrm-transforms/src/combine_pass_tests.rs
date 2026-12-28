use llrm_mir::passes::{FunctionPass, PassManager};

use super::Combine;
use crate::testing::{parsed, printed};

const TEXT: &str = "define ptr @f(ptr %b, i64 %i) {
b0:
  %p = getelementptr i32, ptr %b, i64 %i
  ret ptr %p
}
";

/// `TEXT` after `pass` alone.
fn run(pass: impl FunctionPass + 'static) -> String {
    let mut module = parsed(TEXT);
    let mut manager = PassManager::default();
    manager.verify_each = true;
    manager.add(pass);
    manager.run_module(&mut module, std::rc::Rc::new(llrm_mir::target::Neutral)).unwrap();
    printed(&module)
}

/// The pass combines: a GEP over `i32` becomes the canonical `[4 x i8]` one.
#[test]
fn the_pass_runs_the_translated_families() {
    let out = run(Combine { enabled: true, phi_constant_users: false });
    assert!(out.contains("getelementptr [4 x i8], ptr %b, i64 %i"), "{out}");
}

/// Off (`LLRM_NO_COMBINE`), it leaves the body alone.
#[test]
fn off_it_changes_nothing() {
    assert_eq!(run(Combine { enabled: false, phi_constant_users: false }), printed(&parsed(TEXT)));
}

/// `TEXT` through the whole pipeline with `Options::combine` as given.
fn pipeline_with(combine: bool) -> String {
    use crate::pipeline::{self, Applied};
    let mut module = parsed(
        "target datalayout = \"e-p:64:64-i64:64\"
define internal ptr @g(ptr %b, i64 %i) {
b0:
  %p = getelementptr i32, ptr %b, i64 %i
  ret ptr %p
}

define ptr @main(ptr %b, i64 %i) {
b0:
  %r = call ptr @g(ptr %b, i64 %i)
  ret ptr %r
}
",
    );
    llrm_mir::program::Program::lend(&mut module, std::rc::Rc::new(llrm_x86_m16::Dos::default()), |program| {
        program.exports.entries.insert("main".to_owned());
        let options = pipeline::Options { combine, ..pipeline::Options::default() };
        pipeline::applied(program, &Applied { options, ..Applied::default() })
    })
    .and_then(|done| done)
    .unwrap();
    printed(&module)
}

/// `LLRM_NO_COMBINE` (`Options::combine` false) leaves the whole pipeline
/// without any of the translated families' output; set, they are in it.
#[test]
fn the_pipeline_honours_the_combine_switch() {
    let off = pipeline_with(false);
    let on = pipeline_with(true);
    assert!(!off.contains("[4 x i8]"), "{off}");
    assert!(on.contains("[4 x i8]"), "{on}");
}

/// A pass that makes `add x, 1` into `add x, 0` and says it changed the
/// function, or does not.
struct Spoil {
    reports_a_change: bool,
}

impl FunctionPass for Spoil {
    fn name(&self) -> &'static str {
        "spoil"
    }

    fn run(
        &mut self,
        unit: &mut llrm_mir::passes::Unit,
        _: &mut llrm_mir::passes::Analyses,
    ) -> llrm_mir::passes::PreservedAnalyses {
        let (_, add) = unit.function.walk().next().expect("an add");
        let zero = llrm_mir::module::Operand::Constant(unit.context.int(unit.function.instruction(add).ty, 0));
        unit.function.set_operand(add, 1, zero);
        if self.reports_a_change {
            llrm_mir::passes::PreservedAnalyses::none()
        } else {
            llrm_mir::passes::PreservedAnalyses::all()
        }
    }
}

const ADD: &str = "define i32 @f(i32 %x) {
b0:
  %a = add i32 %x, 1
  ret i32 %a
}
";

/// `Combine`, `Spoil`, `Combine` as one pass: the manager refuses a `Spoil` of
/// its own that reports no change.
struct Around(Spoil);

impl FunctionPass for Around {
    fn name(&self) -> &'static str {
        "around"
    }

    fn run(
        &mut self,
        unit: &mut llrm_mir::passes::Unit,
        analyses: &mut llrm_mir::passes::Analyses,
    ) -> llrm_mir::passes::PreservedAnalyses {
        let mut combine = Combine { enabled: true, phi_constant_users: false };
        for pass in [&mut combine as &mut dyn FunctionPass, &mut self.0] {
            let preserved = pass.run(unit, analyses);
            analyses.invalidate(unit.function, &preserved);
        }
        combine.run(unit, analyses);
        llrm_mir::passes::PreservedAnalyses::none()
    }
}

/// `ADD` through `Combine`, `Spoil`, `Combine`.
fn combine_spoil_combine(reports_a_change: bool) -> String {
    let mut module = parsed(ADD);
    let mut manager = PassManager::default();
    manager.add(Around(Spoil { reports_a_change }));
    manager.run_module(&mut module, std::rc::Rc::new(llrm_mir::target::Neutral)).unwrap();
    printed(&module)
}

/// A pass that changed the function in between drops what InstCombine last saw
/// (LLVM's `LastRunTrackingAnalysis`): the second run folds `add x, 0`.
#[test]
fn a_changing_pass_between_two_runs_makes_the_second_run_visit() {
    let out = combine_spoil_combine(true);
    assert!(!out.contains("add"), "{out}");
}

/// With nothing reported changed since the last run the second one is skipped,
/// as `InstCombinePass::run` returns at `LRT.shouldSkip(&ID)`: the pipeline's
/// idle `combine@N` slots each walked the whole function again (66 M
/// instructions over five slots at d_faces -O2, the pin's ~5 K).
#[test]
fn a_run_with_nothing_changed_since_the_last_is_skipped() {
    let out = combine_spoil_combine(false);
    assert!(out.contains("add i32 %x, 0"), "{out}");
}

/// Runs `Combine` and keeps what it preserved.
struct Recording(std::rc::Rc<std::cell::Cell<Option<bool>>>);

impl FunctionPass for Recording {
    fn name(&self) -> &'static str {
        "recording"
    }

    fn run(
        &mut self,
        unit: &mut llrm_mir::passes::Unit,
        analyses: &mut llrm_mir::passes::Analyses,
    ) -> llrm_mir::passes::PreservedAnalyses {
        let preserved = Combine { enabled: true, phi_constant_users: false }.run(unit, analyses);
        self.0.set(Some(preserved.cfg_preserved()));
        preserved
    }
}

/// A run that changed the function still preserves the CFG analyses, as
/// `InstCombinePass::run` returns `preserveSet<CFGAnalyses>`: it changes no
/// block or edge. It returned `none()`, and the dominator tree and loops were
/// rebuilt after every combine@N that changed anything.
#[test]
fn a_run_that_changed_the_function_preserves_the_cfg_analyses() {
    let seen = std::rc::Rc::new(std::cell::Cell::new(None));
    let mut module = parsed(TEXT);
    let mut manager = PassManager::default();
    manager.add(Recording(std::rc::Rc::clone(&seen)));
    manager.run_module(&mut module, std::rc::Rc::new(llrm_mir::target::Neutral)).unwrap();
    assert!(printed(&module).contains("[4 x i8]"), "the run changed the body");
    assert_eq!(seen.get(), Some(true));
}

/// DEVIATE PHICONST needs a target that trades bytes for clocks: with none (the
/// neutral target, as wasm) the pass leaves a phi of constants with two users
/// alone even where the level prices bytes (wasm known_loads_walks -O2 +7 B).
#[test]
fn phiconst_is_inert_on_a_target_with_no_byte_rate() {
    const TWO_USERS: &str = "define i32 @f(i1 %c) {
b0:
  br i1 %c, label %a, label %b

a:
  br label %j

b:
  br label %j

j:
  %p = phi i32 [ -39797, %a ], [ 39797, %b ]
  %s = ashr i32 %p, 1
  %t = add i32 %p, 19898
  %r = add i32 %s, %t
  ret i32 %r
}
";
    let mut module = parsed(TWO_USERS);
    let mut manager = PassManager::default();
    manager.add(Combine { enabled: true, phi_constant_users: true });
    manager.run_module(&mut module, std::rc::Rc::new(llrm_mir::target::Neutral)).unwrap();
    let out = printed(&module);
    assert!(out.contains("ashr"), "{out}");
}
