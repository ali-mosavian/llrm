//! What an entry of the 32-bit division costs besides its loop. A dividend
//! below the divisor ends the body at its first compare, so the clocks of the
//! call are the entry's: the glue that copied the dividend to `__sa` and back
//! (`in32`, `out32`, a hop to the body) made a call of `__umodsi3_fast` 69
//! clocks over what the body needs (157 against 88, the scratch cells in BSS)
//! (copy_runs: 97 `% 1000003` calls, 6.4k of its 57.8k clocks, 4.4k over
//! llvm-mos-lto's judge).

mod common;

/// The clocks a call of `routine` adds, with `a` below `b`.
fn call_clocks(
    routine: &str,
    a: u32,
    b: u32,
) -> i64 {
    let with = format!("{}  jsr {routine}\n", common::long_args(routine, a, b));
    let without = common::long_args(routine, a, b);
    common::cycles_with(&format!("clk-{routine}"), &with, "")
        - common::cycles_with(&format!("clk0-{routine}"), &without, "")
}

#[test]
fn a_division_entry_costs_its_body_and_a_few_clocks_not_a_copy_of_its_operands() {
    for (routine, a, b, at_most) in [
        ("__umodsi3_fast", 5, 1_000_003, 98),
        ("__udivsi3_fast", 5, 1_000_003, 146),
        ("__modsi3_fast", 5, 1_000_003, 135),
        ("__divsi3_fast", 5, 1_000_003, 185),
    ] {
        let clocks = call_clocks(routine, a, b);
        assert!(clocks <= at_most, "{routine}({a}, {b}) takes {clocks} clocks, the bound is {at_most}");
    }
}
