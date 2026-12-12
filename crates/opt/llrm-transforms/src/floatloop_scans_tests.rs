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
