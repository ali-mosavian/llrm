//! OB1 (an unroll by the bound an object gives) meets the pricing bypasses.

use llrm_x86::tti::X86;

use super::Options;
use crate::testing::{parsed, printed};

/// paud_mix `find` -O3 (x86_32): a loop of up to 9 trips (the extent of the
/// object it indexes, OB1; the pin knows none) in an internal function the
/// inliner follows skipped the price (`inlinable`: "priced in the late pass"),
/// since the pin unrolls such a loop early by its threshold. The pin has no
/// bound here, so no decision to defer to: the 12-store body was unrolled
/// unpriced, 1,293 B against 1,181 B priced.
#[test]
fn test_an_object_bounded_loop_in_an_inlinable_function_is_priced() {
    let mut module = parsed(
        "@streams = internal global [8 x ptr] zeroinitializer

define internal void @f(i32 %m, ptr %buf) {
entry:
  br label %loop

loop:
  %s = phi i32 [ 0, %entry ], [ %sn, %loop ]
  %g = getelementptr inbounds ptr, ptr @streams, i32 %s
  %fp = load ptr, ptr %g
  call void %fp(ptr %buf, i32 %s)
  %q0 = getelementptr inbounds i32, ptr %buf, i32 0
  store i32 %s, ptr %q0
  %q1 = getelementptr inbounds i32, ptr %buf, i32 1
  store i32 %s, ptr %q1
  %q2 = getelementptr inbounds i32, ptr %buf, i32 2
  store i32 %s, ptr %q2
  %q3 = getelementptr inbounds i32, ptr %buf, i32 3
  store i32 %s, ptr %q3
  %q4 = getelementptr inbounds i32, ptr %buf, i32 4
  store i32 %s, ptr %q4
  %q5 = getelementptr inbounds i32, ptr %buf, i32 5
  store i32 %s, ptr %q5
  %q6 = getelementptr inbounds i32, ptr %buf, i32 6
  store i32 %s, ptr %q6
  %q7 = getelementptr inbounds i32, ptr %buf, i32 7
  store i32 %s, ptr %q7
  %q8 = getelementptr inbounds i32, ptr %buf, i32 8
  store i32 %s, ptr %q8
  %q9 = getelementptr inbounds i32, ptr %buf, i32 9
  store i32 %s, ptr %q9
  %q10 = getelementptr inbounds i32, ptr %buf, i32 10
  store i32 %s, ptr %q10
  %q11 = getelementptr inbounds i32, ptr %buf, i32 11
  store i32 %s, ptr %q11
  %sn = add nuw nsw i32 %s, 1
  %more = icmp ult i32 %sn, %m
  br i1 %more, label %loop, label %done

done:
  ret void
}
",
    );
    let (context, function) = module.function_mut("f").expect("@f");
    crate::loopsimplify::simplified(crate::loopsimplify::Env::bare(context, &Default::default()), function);
    crate::testing::closed(&mut module).expect("closes");
    let tuning = llrm_mir::target::Tuning {
        unroll_milliclocks_per_byte: 312,
        unroll_object_bound: Some(16),
        ..llrm_mir::target::Tuning::PIN
    };
    let tti = X86::of_cpu("i486").expect("a cpu").with_tuning(tuning);
    let options = Options {
        opt_level: 3,
        opt_size: false,
        min_size: false,
        only_when_forced: false,
        prepare_for_lto: false,
        target_unrolling: false,
        unroll_runtime: None,
        inliner_follows: true,
        speed_rate: true,
    };
    super::price::PRICED.with(|seen| seen.borrow_mut().clear());
    super::unroll_function_hiding(&mut module, "f", &tti, options, None, 1).expect("unrolls");
    let priced = super::price::PRICED.with(|seen| seen.borrow().clone());
    assert!(!priced.is_empty(), "the unroll was not priced: {}", printed(&module));
    let calls = printed(&module).matches("call void").count();
    assert_eq!(calls, 1, "{priced:?}\n{}", printed(&module));
}
