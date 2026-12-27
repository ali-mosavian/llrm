//! `smul.fix` was expanded to partial products where the target has the signed
//! word routine: `i32` was 536 B with ten `__mulhi3` calls (unsigned: 111 B),
//! `i16` 162 B with four, `i8` 180 B with four `__mulqi3`. Now 194 B, 8 B and
//! 48 B; fixed_point -2109 B, -20% T-states at every level.

use llrm_z80::compile::text;
use llrm_z80::driver::{Level, Request};

fn assembly(
    bits: u32,
    level: Level,
) -> String {
    let ir = format!(
        "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"
declare i{bits} @llvm.smul.fix.i{bits}(i{bits}, i{bits}, i32)
define i{bits} @f(i{bits} %a, i{bits} %b) {{
  %r = call i{bits} @llvm.smul.fix.i{bits}(i{bits} %a, i{bits} %b, i32 {})
  ret i{bits} %r
}}
",
        bits / 2
    );
    text(&ir, "f", 0, &Request::new(level)).expect("compiles")
}

#[test]
fn a_signed_fixed_point_product_multiplies_through_the_word_routines() {
    for level in [Level::Os, Level::Oz] {
        let asm = assembly(32, level);
        let calls = (asm.matches("call __mulhisi3").count(), asm.matches("call __umulhisi3").count());
        assert_eq!(calls, (1, 3), "{level:?}:\n{asm}");
        assert!(!asm.contains("__mulhi3"), "{level:?}: partial products\n{asm}");
        let asm = assembly(16, level);
        assert_eq!(asm.matches("call ").count(), 1, "{level:?}:\n{asm}");
        assert!(asm.contains("call __mulhisi3"), "{level:?}:\n{asm}");
        let asm = assembly(8, level);
        assert!(!asm.contains("__mulqi3"), "{level:?}: partial products\n{asm}");
    }
}
