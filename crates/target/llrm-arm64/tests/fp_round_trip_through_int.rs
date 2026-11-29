//! A float converted to an integer and back stays in the float register: the
//! pin selects `FCVTZSv1i64` and `SCVTFv1i64` (`fcvtzs d0, d0; scvtf d0, d0`).
//! The first had no arm64 instruction, so QuickrBasic qsem_expr.c -O2 was
//! refused ("machine opcode FCVTZSv1i64 has no arm64 instruction yet").

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

#[test]
fn a_float_through_an_integer_and_back_stays_in_its_register() {
    let asm = driver::assembly(include_str!("data/fp_round_trip_through_int.ll"), Platform::Linux, Level::O2)
        .expect("lowers");
    for (function, there, back) in [
        ("sd", "fcvtzs d", "scvtf d0, d"),
        ("ud", "fcvtzu d", "ucvtf d0, d"),
        ("ss", "fcvtzs s", "scvtf s0, s"),
        ("us", "fcvtzu s", "ucvtf s0, s"),
    ] {
        let body: Vec<&str> =
            asm.lines().skip_while(|line| *line != format!("{function}:")).skip(2).take(2).map(str::trim).collect();
        assert!(body[0].starts_with(there) && body[1].starts_with(back), "{function}:\n{asm}");
    }
}
