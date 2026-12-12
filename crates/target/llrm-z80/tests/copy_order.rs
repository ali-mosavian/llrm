//! A loop's joined argument copies are tried in both copy orders. #11058
//! ordered them as copies of registers everywhere, and 44 cells grew: fill_nest
//! by 10 B and word_array_abs_x by 8 B at -Os.

use llrm_z80::compile::{effective, module_priced};
use llrm_z80::driver::{Level, Request};

fn bytes_at_os(ir: &str) -> u32 {
    let request = effective(ir, &Request::new(Level::Os)).expect("chooses");
    module_priced(ir, &request).expect("prices").0
}

#[test]
fn a_loops_argument_copies_take_the_smaller_copy_order() {
    let got = [
        bytes_at_os(include_str!("data/copy_order_fill_nest.ll")),
        bytes_at_os(include_str!("data/copy_order_word_array_abs_x.ll")),
    ];
    assert!(got[0] <= 264 && got[1] <= 408, "fill_nest, word_array_abs_x: {got:?} B");
}
