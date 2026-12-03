//! A word shift that borrows `hl` must see a later read of either byte of it.

use llrm_z80::compile::text;
use llrm_z80::driver::{Level, Request};

const IR: &str = r#"target datalayout = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8"
@g0 = global i16 0
@g1 = global i16 0
@g2 = global i16 0
@g3 = global i16 0
@b0 = global i8 0
@b2 = global i8 0
define void @f(i16 %p, i16 %q) {
  %v1 = load volatile i16, ptr @g0
  %v3 = load volatile i16, ptr @g0
  %v4 = load volatile i16, ptr @g2
  %v6 = shl i16 %v4, 6
  %v8 = xor i16 %v1, %v3
  %v9 = shl i16 %v8, 6
  %v11 = trunc i16 %v6 to i8
  store volatile i8 %v11, ptr @b0
  %v12 = trunc i16 %v4 to i8
  store volatile i8 %v12, ptr @b2
  store volatile i16 %p, ptr @g0
  store volatile i16 %v9, ptr @g3
  store volatile i16 %q, ptr @g1
  ret void
}
"#;

/// `@g2` was held in `hl` while a `bc` shift doubled through it (the byte
/// read of `l` was invisible to `dead_after`): `@b0` and `@b2` got the low
/// byte of the shifted `bc` value.
#[test]
fn a_shift_through_hl_leaves_a_byte_of_it_that_is_still_read() {
    let asm = text(IR, "f", 0, &Request::new(Level::O1)).expect("compiles");
    let lines: Vec<&str> = asm.lines().map(str::trim).collect();
    let last = lines.iter().rposition(|line| *line == "add hl, hl");
    let last = last.unwrap_or_else(|| panic!("premise: no word is doubled through `hl`:\n{asm}"));
    assert!(!lines[last..].contains(&"ld a, l"), "`l` read after the doublings overwrote it:\n{asm}");
}
