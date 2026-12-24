//! A compare read as a word (`x < y ? 5 : 6` in 16 bits) is a select of -1 and
//! 0, as the pin has it. Left as a sign extension it held `x` for the high byte
//! across the compare, so the low byte went through a zero-page cell
//! (`select_of_constants` 507 B larger at -O1 to -O3, 579 B at -Os).

mod common;

use common::pipeline::datalayout;
use llrm_6502::driver::{Level, Request, assembly};

const IR: &str = "define i16 @f(i16 %x, i16 %y) {
  %c = icmp slt i16 %x, %y
  %s = select i1 %c, i16 5, i16 6
  ret i16 %s
}";

#[test]
fn a_word_made_of_a_compare_keeps_its_operand_in_a_register() {
    let ir = format!("target datalayout = \"{}\"\n{IR}", datalayout());
    for level in [Level::O1, Level::O2, Level::Os] {
        let asm = assembly(&ir, &Request::new(level)).expect("compiles");
        assert!(!asm.contains("sta rc4") && !asm.contains("sta\trc4"), "{asm}");
    }
}
