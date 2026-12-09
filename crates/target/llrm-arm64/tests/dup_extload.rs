//! `DUP (zextloadi8 addr)` is `ldr b0` and `dup v.4s, v.s[0]` in the pin
//! (`performDUPCombine`); ours loaded `ldrb w9` and `dup v.4s, w9`, a transfer
//! from a general register. Seen on a `<4 x i1>` load extended.

use llrm_arm64::driver;
use llrm_arm64::machine::Platform;

#[test]
fn a_splat_of_a_byte_load_is_ldr_b_and_dup_lane() {
    let ir = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
target triple = \"aarch64-unknown-linux-gnu\"\n\
define <4 x i32> @f(ptr %p) {\n  %v = load <4 x i1>, ptr %p\n  %r = zext <4 x i1> %v to <4 x i32>\n  ret <4 x i32> %r\n}\n";
    let asm = driver::assembly(ir, Platform::Linux, true).expect("lowers");
    assert!(asm.contains("ldr b16, [x0]") && asm.contains("dup v16.4s, v16.s[0]"), "{asm}");
    assert!(!asm.contains("ldrb"), "{asm}");
}
