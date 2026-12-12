//! `performCONDCombine`: `(c - 48) <u 10` and `(c - 97) <u 26` of a byte read
//! in another block (a branch and a select) compared the byte's `sub` as is;
//! ours masked each with `and #0xff` first: 3 ands where the pin's llc -O2 has
//! 1 (the toupper-style `add`, whose operand is a select, keeps its mask).
//! QuickrBasic's lexer carried about 20 of them.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

fn masks(level: Level) -> usize {
    let asm =
        driver::assembly(include_str!("data/cond_combine_range_checks.ll"), Platform::Linux, level).expect("lowers");
    asm.lines().filter(|line| line.trim_start().starts_with("and w") && line.ends_with("#0xff")).count()
}

#[test]
fn a_range_check_of_a_loaded_byte_is_not_masked() {
    for level in [Level::O1, Level::O2, Level::O3] {
        assert_eq!(masks(level), 1, "{level:?}");
    }
}
