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

/// The zero-page registers the code stores to.
fn cells_written(asm: &str) -> Vec<&str> {
    asm.lines()
        .filter_map(|line| line.trim().split_once(char::is_whitespace))
        .filter(|(name, _)| ["sta", "stx", "sty"].contains(name))
        .map(|(_, cell)| cell.trim())
        .filter(|cell| cell.starts_with("rc"))
        .collect()
}

/// `y` arrives in `rc2` and `rc3`, and its sign is flipped in place; `x` is in
/// A and X, and needs no cell.
#[test]
fn a_word_made_of_a_compare_writes_no_cell_but_its_operands() {
    let ir = format!("target datalayout = \"{}\"\n{IR}", datalayout());
    for level in [Level::O1, Level::O2, Level::Os] {
        let asm = assembly(&ir, &Request::new(level)).expect("compiles");
        assert!(cells_written(&asm).iter().all(|cell| ["rc2", "rc3"].contains(cell)), "{asm}");
    }
}
