//! The -Os multiply trial priced the whole module on each side
//! (`mulimage::expansion_chosen_at_size`): every runtime label it links was
//! priced again from the runtime's text, and the kept side's module was
//! written again for the output. copy_runs -Os compiled in 2.92 G instructions
//! against 1.62 G before the trial priced whole modules.

mod common;

use common::pipeline::datalayout;
use llrm_6502::driver::{Level, Request, assembly};
use llrm_6502::mulimage::routine_pricings;
use llrm_6502::select::module_writes;

const BY_THREE_BESIDE_A_CALL: &str = "define i32 @by_three(i32 %x) minsize nounwind {\n  %r = mul i32 %x, 3\n  ret i32 %r\n}\n\
     define i32 @by_argument(i32 %x, i32 %y) minsize nounwind {\n  %r = mul i32 %x, %y\n  ret i32 %r\n}\n";

fn compile() -> String {
    let ir = format!("target datalayout = \"{}\"\n{BY_THREE_BESIDE_A_CALL}", datalayout());
    assembly(&ir, &Request::new(Level::Os)).unwrap_or_else(|e| panic!("{e}"))
}

/// Each trial writes its two sides; the output is the kept side, not written
/// again (4 here, 6 before).
#[test]
fn the_kept_side_of_the_multiply_trial_is_written_once() {
    let before = module_writes();
    let text = compile();
    assert!(text.contains("__mulsi3"), "{text}");
    assert_eq!(module_writes() - before, 4, "modules written");
}

/// The runtime's text is fixed: a label priced once is not priced again.
#[test]
fn a_runtime_label_is_priced_once() {
    compile();
    let before = routine_pricings();
    compile();
    assert_eq!(routine_pricings() - before, 0, "labels priced again");
}
