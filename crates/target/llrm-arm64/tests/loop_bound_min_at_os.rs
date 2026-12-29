//! LICM joins a loop's two bounds in one `llvm.umin` before the loop; the
//! passes after it in the same loop nest read the intrinsic it declared.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

/// Two loops, each under the smaller of `%n` and a constant. The compiler died
/// at -Os: the rotate of the second loop ordered its bounds and read past the
/// end of the module's globals for the `umin` LICM had just declared.
#[test]
fn a_loop_under_two_bounds_compiles_at_os() {
    let ir = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
         target triple = \"aarch64-unknown-linux-gnu\"\n\
         define void @f(ptr %p, ptr %q) {\n\
         entry:\n  %n = load i32, ptr %p, align 4\n  br label %first\n\
         first:\n  %i = phi i32 [ 0, %entry ], [ %i.next, %first.body ]\n  %a = icmp ult i32 %i, %n\n  \
         %b = icmp ult i32 %i, 8\n  %c = and i1 %a, %b\n  br i1 %c, label %first.body, label %second\n\
         first.body:\n  %i.next = add i32 %i, 1\n  br label %first\n\
         second:\n  %j = phi i32 [ %i, %first ], [ %j.next, %second.body ]\n  %d = icmp ult i32 %j, %n\n  \
         %e = icmp ult i32 %j, 16\n  %g = and i1 %d, %e\n  br i1 %g, label %second.body, label %done\n\
         second.body:\n  store volatile i32 0, ptr %q, align 4\n  %j.next = add i32 %j, 1\n  br label %second\n\
         done:\n  ret void\n}\n";
    let asm = driver::assembly(ir, Platform::Linux, Level::Os).expect("lowers");
    assert!(asm.contains("str\twzr") || asm.contains("str wzr"), "{asm}");
}
