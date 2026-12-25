//! The 68000's product of two sign-extended longs was six multiplies, two of
//! them by a sign word: `(int)((long long)a * b >> 32)` was 46 instructions, 38
//! without them.

use llrm_m68k::driver::{Level, assembly, cpu_of};

const IR: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
define i32 @f(i32 %a, i32 %b) {
  %x = sext i32 %a to i64
  %y = sext i32 %b to i64
  %p = mul i64 %x, %y
  %h = lshr i64 %p, 32
  %r = trunc i64 %h to i32
  ret i32 %r
}
";

#[test]
fn a_signed_long_product_multiplies_by_no_sign_word() {
    for level in [Level::O1, Level::O2, Level::O3] {
        let text = assembly(IR, cpu_of("68000").unwrap(), level).expect("compiles");
        let multiplies = text.lines().filter(|line| ["mulu", "muls"].iter().any(|m| line.trim_start().starts_with(m)));
        let routines = text.matches("__mulsi3").count();
        assert_eq!(multiplies.count() + routines, 4, "{level:?}:\n{text}");
    }
}
