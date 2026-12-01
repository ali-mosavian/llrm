//! QB suggest.c with the pin's joins between widths: a 16-bit value joined into
//! a long was split around `tst.w`, and the split took the push's address
//! registers. `tst.w %a1` was refused by the object writer ("TST16d operand 0
//! is in the other bank than its class"); gpaint.c the same with `addq.w`.

use llrm_m68k::driver::{Level, cpu_of, object};

const IR: &str = include_str!("../fixtures/bank_lane_split.ll");

#[test]
fn a_split_read_through_a_word_lane_keeps_a_data_register() {
    for cpu in ["68000", "68020"] {
        for level in [Level::O1, Level::O2, Level::O3] {
            object(IR, cpu_of(cpu).unwrap(), level, "bank_lane_split.o")
                .unwrap_or_else(|why| panic!("{cpu} {level:?}: {why}"));
        }
    }
}
