//! matmul -O3 (arm64): the pin fully unrolls the checksum nest, outer loop
//! too; ours kept the outer loop rolled because the byte price of a full unroll
//! (500 mclk/B, the retired arm64 price) vetoed it: 212 clk saved for 760 B.
//! -O3 is judged by clocks, so the pin's threshold alone decides there (arm64
//! prices no unroll): 603 -> 566 modelled clocks on matmul. -O2 uses the
//! pin's lower threshold and keeps the outer loop rolled.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

fn back_edges(level: Level) -> usize {
    let asm = driver::assembly(include_str!("data/unroll_o3_outer_nest.ll"), Platform::Linux, level).expect("lowers");
    asm.lines().filter(|line| ["\tb.", "\tcbnz", "\tcbz", "\ttbnz"].iter().any(|m| line.starts_with(m))).count()
}

#[test]
fn an_8x8_nest_the_pin_unrolls_is_fully_unrolled_at_o3() {
    assert_eq!(back_edges(Level::O3), 0);
}

#[test]
fn the_outer_loop_stays_rolled_under_the_pins_o2_threshold() {
    assert!(back_edges(Level::O2) >= 1);
}
