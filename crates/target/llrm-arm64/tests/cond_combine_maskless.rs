//! `performCONDCombine`: `(c - 48) <u 10` and `(c - 97) <u 26` of a byte read
//! in another block (a branch and a select) compared the byte's `sub` as is;
//! ours masked each with `and #0xff` first: 2 ands where the pin's llc -O2 has
//! 0 (the toupper-style case is its own test).
//! QuickrBasic's lexer carried about 20 of them.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

fn masks(
    source: &str,
    level: Level,
) -> usize {
    let asm = driver::assembly(source, Platform::Linux, level).expect("lowers");
    asm.lines().filter(|line| line.trim_start().starts_with("and w") && line.ends_with("#0xff")).count()
}

/// The pin's llc -O1/-O2/-O3 has none here: the compares take the `sub` as is.
#[test]
fn a_range_check_of_a_loaded_byte_is_not_masked() {
    for level in [Level::O1, Level::O2, Level::O3] {
        assert_eq!(masks(include_str!("data/cond_combine_range_checks_plain.ll"), level), 0, "{level:?}");
    }
}

/// The toupper-style `add` over a select keeps one mask in the pin's llc
/// (1 at -O1, -O2 and -O3). DEVIATE TOGGLE-RANGE (`fold_icmp_toggle_range`)
/// turns that range test into one `and #0xdf` plus a compare, so no byte mask
/// is left: 0 here, a win over the pin's 1 (the tip was red on the old 1).
#[test]
fn a_toupper_range_check_keeps_no_mask_under_the_toggle_range_fold() {
    for level in [Level::O1, Level::O2, Level::O3] {
        assert_eq!(masks(include_str!("data/cond_combine_range_checks.ll"), level), 0, "{level:?}");
    }
}
