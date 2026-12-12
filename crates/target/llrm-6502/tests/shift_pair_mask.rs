//! The pin folds `(srl (shl x, c1), c2)` to a mask
//! (`shouldFoldConstantShiftPairToMask`, default true). Our isel has no cheap
//! form for what that leaves of a 32-bit constant shift: `x >> 12` came out as
//! a counted `asl`/`rol`/`dex`/`bne` loop where the unfolded DAG gives the
//! straight `asl`/`rol` chain (long_shift_by_bits -O2 +9 B, +186 clk). DEVIATE
//! 6502-SHIFTPAIR-MASK keeps the pair.

mod common;

use common::pipeline::datalayout;
use llrm_6502::driver::{Level, Request, assembly};

#[test]
fn a_long_shift_by_a_constant_is_not_a_counted_loop() {
    let ir = format!(
        "target datalayout = \"{}\"\ndefine i32 @f(i32 %x) {{\n  %r = lshr i32 %x, 12\n  ret i32 %r\n}}",
        datalayout()
    );
    let text = assembly(&ir, &Request::new(Level::O2)).expect("compiles");
    assert!(!text.contains("bne __r_f_sh"), "a shift loop where the pair is kept:\n{text}");
}
