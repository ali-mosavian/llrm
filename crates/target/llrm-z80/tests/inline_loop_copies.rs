//! A callee that holds a loop, called at three sites of a loop: the pin's
//! InlineCost copies it to each, and the driver keeps the calls where that is
//! the smaller module (DEVIATE Z80-UNROLL-SPEED-TRIAL).

use llrm_z80::compile::{effective, module_prices, text};
use llrm_z80::driver::{Level, Request};

/// `sum` called at three sites of a loop of `main`: clang -O2 IR, the loop kept
/// as a callee.
const IR: &str = "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n\
@a = internal global [160 x i16] zeroinitializer\n\
declare void @report(i32)\n\
define internal i32 @sum(ptr %p, i16 %n) {\n\
entry:\n  %c = icmp sgt i16 %n, 0\n  br i1 %c, label %loop, label %done\n\
loop:\n  %i = phi i16 [0, %entry], [%i1, %loop]\n  %s = phi i32 [0, %entry], [%s1, %loop]\n\
  %g = getelementptr i16, ptr %p, i16 %i\n  %v = load i16, ptr %g\n  %w = sext i16 %v to i32\n\
  %i1 = add i16 %i, 1\n  %k = sext i16 %i1 to i32\n  %m = mul i32 %k, %w\n  %s1 = add i32 %s, %m\n\
  %e = icmp slt i16 %i1, %n\n  br i1 %e, label %loop, label %done\n\
done:\n  %r = phi i32 [0, %entry], [%s1, %loop]\n  ret i32 %r\n}\n\
define i16 @main() {\n\
entry:\n  br label %outer\n\
outer:\n  %t = phi i16 [0, %entry], [%t1, %outer]\n\
  %x = call i32 @sum(ptr @a, i16 %t)\n  call void @report(i32 %x)\n\
  %q = getelementptr i16, ptr @a, i16 8\n  %y = call i32 @sum(ptr %q, i16 %t)\n  call void @report(i32 %y)\n\
  %r = getelementptr i16, ptr @a, i16 16\n  %z = call i32 @sum(ptr %r, i16 %t)\n  call void @report(i32 %z)\n\
  %t1 = add i16 %t, 1\n  %d = icmp slt i16 %t1, 6\n  br i1 %d, label %outer, label %out\n\
out:\n  ret i16 0\n}\n";

fn calls_of_sum(request: &Request) -> usize {
    text(IR, "main", 0, request).expect("compiles").matches("call _sum").count()
}

/// The copies the pin makes are 480 B, and 242 B with the calls kept.
#[test]
fn a_callee_with_a_loop_stays_a_call_where_its_copies_only_grow_the_module() {
    let request = Request::new(Level::O2);
    let bytes = |request: &Request| {
        let (called, decomposed) = module_prices(IR, request).expect("prices");
        called.min(decomposed)
    };
    let chosen = effective(IR, &request).expect("chooses");
    let (copied, kept) = (bytes(&request), bytes(&chosen));
    assert!(kept + 200 <= copied, "{copied} B kept as {kept} B");
    assert_eq!(calls_of_sum(&request), 3);
}
