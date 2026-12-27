//! The float passes ask whether the function has a float at all; a function
//! with none was scanned instruction by instruction on every run: 217 scans of
//! lexer.c -O1 (0.8% of the compile), 11 K instructions each.

use llrm_mir::passes::PassManager;

use crate::floatloop::FloatLoop;
use crate::testing::parsed;

#[test]
fn a_function_with_no_float_is_scanned_once_however_often_the_passes_run() {
    let mut module = parsed(
        "define i16 @f(i16 %n) {\nb0:\n  br label %h\nh:\n  %i = phi i16 [ 0, %b0 ], [ %j, %h ]\n  %j = add i16 %i, 1\n  %c = icmp slt i16 %j, %n\n  br i1 %c, label %h, label %x\nx:\n  ret i16 %j\n}\n",
    );
    let before = llrm_mir::counts::get(llrm_mir::counts::Event::FloatScans);
    let mut passes = PassManager::default();
    for _ in 0..5 {
        passes.add(FloatLoop);
    }
    passes.run_module(&mut module, std::rc::Rc::new(llrm_mir::target::Neutral)).expect("runs");
    let scans = llrm_mir::counts::get(llrm_mir::counts::Event::FloatScans) - before;
    assert_eq!(scans, 1, "the function was scanned for floats {scans} times in 5 runs");
}

/// Each run for one loop listed every loop of the function: 11.7 of the 16.7 M
/// instructions spent on that list for 80 loops in a row.
#[test]
fn a_run_for_one_loop_does_not_list_the_others() {
    let mut module = parsed(
        "define double @f(i16 %n, double %a) {\nb0:\n  br label %b1\nb1:\n  %i = phi i16 [ 0, %b0 ], [ %j, %b1 ]\n  %j = add i16 %i, 1\n  %c = icmp slt i16 %j, %n\n  br i1 %c, label %b1, label %b2\nb2:\n  br label %b3\nb3:\n  %x = phi i16 [ 0, %b2 ], [ %y, %b3 ]\n  %y = add i16 %x, 1\n  %d = icmp slt i16 %y, %n\n  br i1 %d, label %b3, label %b4\nb4:\n  %r = fadd double %a, %a\n  ret double %r\n}\n",
    );
    let _scope = crate::loopfilter::only(&[llrm_mir::module::BlockId(3)]);
    let before = llrm_analysis::cfg::naturals_made();
    crate::testing::managed(&mut module, FloatLoop);
    assert_eq!(llrm_analysis::cfg::naturals_made() - before, 0, "every loop was listed for one");
}
