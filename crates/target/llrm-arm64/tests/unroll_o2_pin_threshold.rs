//! QB `select_op` -O2 (arm64): a loop of at most 3 trips over a constant table,
//! 35 to 84 B unrolled for 6 to 15 modelled clocks, stayed rolled under the
//! byte price (500 mclk/B) where the pin's threshold unrolls it. The QB
//! compiler's nine games ran +1.1% to +1.6% over the pin. At -O2,
//! as at -O3 (arm64 prices no unroll), the pin's threshold alone decides.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

fn back_edges(level: Level) -> usize {
    let asm =
        driver::assembly(include_str!("data/unroll_short_table_loop.ll"), Platform::Linux, level).expect("lowers");
    asm.lines()
        .filter(|line| ["\tb.", "\tcbnz", "\tcbz", "\ttbnz", "\ttbz"].iter().any(|m| line.starts_with(m)))
        .count()
}

#[test]
fn a_three_trip_table_loop_is_unrolled_at_o2() {
    // 3 early exits stay; a rolled loop adds the back edge `b head` (a `b`, not
    // counted) and the trip test.
    let rolled = back_edges(Level::O1);
    let unrolled = back_edges(Level::O2);
    assert!(unrolled > rolled, "-O2 {unrolled} conditional branches, -O1 {rolled}");
}
