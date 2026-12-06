//! -Oz copies no loop header the pin does not: a counted loop whose copied
//! header folds away in the preheader stays top-tested, as the pin leaves it
//! (the dropped Z80-ROT rotated it again after LSR; switch_jump_table -Oz was
//! 41 B larger and no other cell of the sweep matrix gained more than it lost).

use llrm_z80::compile::{effective, module_prices};
use llrm_z80::driver::{Level, Request};

const IR: &str = include_str!("data/switch_jump_table_oz.ll");

#[test]
fn oz_leaves_a_counted_loop_top_tested() {
    let chosen = effective(IR, &Request::new(Level::Oz)).expect("chooses");
    let bytes = module_prices(IR, &chosen).unwrap().0;
    assert!(bytes <= 684, "{bytes} B at -Oz, the pin's form is 684");
}
