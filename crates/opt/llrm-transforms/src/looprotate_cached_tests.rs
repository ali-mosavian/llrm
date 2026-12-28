//! `LoopRotate` takes the pass manager's dominator tree and loops for the
//! function (`LoopSimplifyPass::run` reads them cached: LoopSimplify.cpp:817).

use super::LoopRotate;
use crate::testing::{managed, parsed};

fn rotate() -> LoopRotate {
    LoopRotate { duplicate_headers: true, size: false, check_exit_count: false }
}

/// A function already simplified and in LCSSA form made `LoopRotate` build a
/// dominator tree of its own for the closed-form check, on every run: 4.4 M
/// instructions a run on synth.c -O1 against the pin's 0.17 M.
#[test]
fn a_canonical_loop_makes_no_dominator_tree_of_its_own() {
    let mut module = parsed(
        "define i16 @f(i16 %n) {
b0:
  br label %pre

pre:
  br label %head

head:
  %i = phi i16 [ 0, %pre ], [ %next, %head ]
  %next = add i16 %i, 1
  %more = icmp ult i16 %next, %n
  br i1 %more, label %head, label %out

out:
  ret i16 %next
}
",
    );
    crate::lcssa::TREES_MADE.with(|count| count.set(0));
    managed(&mut module, rotate());
    assert_eq!(crate::lcssa::TREES_MADE.with(std::cell::Cell::get), 0, "a tree was made again");
}

/// What the cached shape saw is what the pass repairs: a header entered from
/// two blocks gets its preheader, as before.
#[test]
fn a_loop_without_a_preheader_still_gets_one() {
    let mut module = parsed(
        "define i16 @f(i16 %n, i1 %c) {
b0:
  br i1 %c, label %head, label %alt

alt:
  br label %head

head:
  %i = phi i16 [ 0, %b0 ], [ 1, %alt ], [ %next, %head ]
  %next = add i16 %i, 1
  %more = icmp ult i16 %next, %n
  br i1 %more, label %head, label %out

out:
  ret i16 %next
}
",
    );
    let out = managed(&mut module, rotate());
    // The entry block no longer branches to the header: a block made for the
    // edges from outside does.
    assert!(!out.contains("%c, label %head,"), "{out}");
}

/// Asks the manager's `ScalarEvolution` for the exit counts `CheckExitCount`
/// reads, then notes how many expressions have been made.
struct Warm(std::rc::Rc<std::cell::Cell<u64>>);

impl llrm_mir::passes::FunctionPass for Warm {
    fn name(&self) -> &'static str {
        "warm-scev"
    }

    fn run(
        &mut self,
        unit: &mut llrm_mir::passes::Unit,
        analyses: &mut llrm_mir::passes::Analyses,
    ) -> llrm_mir::passes::PreservedAnalyses {
        use llrm_analysis::scev::analysis::ScevView;
        use llrm_analysis::scev::backedge::ExitCountKind::Exact;
        let loops = analyses.get::<llrm_mir::passes::Loops>(unit.context, unit.layout, unit.function);
        let view = ScevView::of(unit.context, unit.layout, unit.function, analyses);
        for lp in loops.get_loops_in_preorder() {
            let (header, latch) = (lp.get_header(), lp.get_loop_latch(unit.function).expect("a latch"));
            view.ask(unit.context, unit.layout, unit.function, |se, cx| {
                se.get_exit_count(cx, header, latch, Exact);
                se.get_exit_count(cx, header, header, Exact);
            });
        }
        self.0.set(llrm_mir::counts::get(llrm_mir::counts::Event::ScevNodes));
        llrm_mir::passes::PreservedAnalyses::all()
    }
}

/// Notes how many expressions have been made.
struct Note(std::rc::Rc<std::cell::Cell<u64>>);

impl llrm_mir::passes::FunctionPass for Note {
    fn name(&self) -> &'static str {
        "note-scev"
    }

    fn run(
        &mut self,
        _: &mut llrm_mir::passes::Unit,
        _: &mut llrm_mir::passes::Analyses,
    ) -> llrm_mir::passes::PreservedAnalyses {
        self.0.set(llrm_mir::counts::get(llrm_mir::counts::Event::ScevNodes));
        llrm_mir::passes::PreservedAnalyses::all()
    }
}

/// `CheckExitCount` asked a `ScalarEvolution` of its own, so the exit counts
/// an earlier pass had made were made again: a pass that leaves its loops made
/// as many expressions as the one before it (R7). It reads the manager's.
#[test]
fn check_exit_count_reads_the_expressions_the_manager_holds() {
    let mut module = parsed(
        "define i16 @f(ptr %p) {
b0:
  br label %h
h:
  %i = phi i16 [ 0, %b0 ], [ %n, %l ]
  %v = load i16, ptr %p
  %g = icmp eq i16 %v, 0
  br i1 %g, label %e, label %l
l:
  %w = load i16, ptr %p
  %n = add i16 %i, 1
  %s = icmp eq i16 %w, 1
  br i1 %s, label %e, label %h
e:
  %r = phi i16 [ %i, %h ], [ %n, %l ]
  ret i16 %r
}
",
    );
    let (context, function) = module.function_mut("f").expect("@f");
    crate::loopsimplify::simplified(crate::loopsimplify::Env::bare(context, &Default::default()), function);
    crate::testing::closed(&mut module).expect("closes");
    let (warm, after) = (std::rc::Rc::new(std::cell::Cell::new(0)), std::rc::Rc::new(std::cell::Cell::new(0)));
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(Warm(warm.clone()));
    manager.add(LoopRotate { duplicate_headers: true, size: false, check_exit_count: true });
    manager.add(Note(after.clone()));
    manager.run_module(&mut module, std::rc::Rc::new(crate::testing::Tuned::default())).unwrap();
    assert_eq!(after.get(), warm.get(), "the pass made expressions of its own");
}
