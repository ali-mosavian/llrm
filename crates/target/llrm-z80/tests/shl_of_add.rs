//! `t[a < b ? 1 : 2]` over words: the index is two `inc`s or a byte `add a, #2`
//! before the shift. Folding the shift into the add (shl (add x, 2), 1 -> add
//! (shl x, 1), 4) cost `ld bc, #4; add hl, bc` instead: bintree -O2 +14 B, -Os
//! +7 B.

use llrm_z80::compile::text;
use llrm_z80::driver::{Level, Request};

#[test]
fn a_shifted_sum_with_a_small_constant_is_not_folded_into_a_wide_add() {
    let ir = include_str!("kernels/ir/side_cell.ll");
    let out = text(ir, "side_cell", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(!out.contains("ld bc, #4"), "{out}");
}

/// signbit_idioms -O2: `(x | 1) << 2` kept the constant under the shift
/// (`isDesirableToCommuteWithShift` said no) and beside `x << 2` that was a
/// second shift of the word: 2564 B of code against 2238.
#[test]
fn a_constant_moves_out_of_a_shift_as_the_pin_moves_it() {
    let ir = r#"target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
@out = external global i32
define void @f(i32 %x, i32 %y) {
  %a = or i32 %x, 1
  %b = or i32 %a, %y
  %c = mul i32 %b, 4
  store volatile i32 %c, ptr @out
  ret void
}
"#;
    let out = text(ir, "f", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("or a, #4") && !out.contains("or a, #1\n"), "{out}");
}

/// sfm16_float -O2: the exponent's `(x - 1) << 7` is a `dec` before the shift
/// and `ld de, #65408; add hl, de` after it, +2 B in each of eight programs.
#[test]
fn a_step_stays_under_a_shift_that_makes_it_a_pair() {
    let ir = r#"target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
define i32 @pack(i16 %x) {
  %a = add i16 %x, 511
  %b = zext i16 %a to i32
  %c = shl i32 %b, 23
  ret i32 %c
}
"#;
    let out = text(ir, "pack", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("dec ") && !out.contains("65408"), "{out}");
}
