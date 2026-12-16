//! clang marks every loop `unroll.disable` at -O1, so a two-trip loop of float
//! updates that the first trips fold away stayed rolled: float_in_place_update
//! was 170 B at the 68000 (a `__muldf3`, `__divdf3` and `__ledf2` (the compare)
//! call per trip) where gcc's complete unroll leaves one `report` call (16 B).
//! The m68k rows take `-funroll-loops` at -O1; with the pin's threshold alone
//! that unrolled every small loop (net +3376 B over the corpus: 70 cells
//! larger), so -O1 unrolls only where the copies cost no more than the rolled
//! loop (`unroll_never_grows_at_o1`, gcc's size-neutral complete unroll).

use llrm_m68k::compile::CodeModel;
use llrm_m68k::dagisel::hooks::Cpu;
use llrm_m68k::driver::{Level, Policy, assembly_flagged};

const IR: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
declare void @report(i32)
define i32 @main() {
entry:
  br label %loop
loop:
  %i = phi i32 [1, %entry], [%i1, %latch]
  %beta = phi double [0.0, %entry], [%beta2, %latch]
  %work = phi double [1.0, %entry], [%work2, %latch]
  %oldrho = phi double [0.0, %entry], [%rho, %latch]
  %rho = fmul double %work, %work
  %first = icmp eq i32 %i, 1
  %q = fdiv double %rho, %oldrho
  %beta2 = select i1 %first, double %beta, double %q
  %eq = fcmp oeq double %beta2, 1.0
  br i1 %eq, label %rep, label %latch
rep:
  call void @report(i32 -1)
  br label %latch
latch:
  %work2 = fdiv double %work, 2.0
  %i1 = add i32 %i, 1
  %c = icmp sle i32 %i1, 2
  br i1 %c, label %loop, label %exit
exit:
  call void @report(i32 7)
  ret i32 0
}
";

#[test]
fn a_two_trip_float_loop_that_folds_is_unrolled_at_o1() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        // `-funroll-loops` is what the m68k rows of `llrm-cc` pass at -O1 (the
        // loop carries no `unroll.disable` then)
        let mut policy = Policy::default();
        assert!(policy.take("-funroll-loops"));
        let text = assembly_flagged(IR, cpu, Level::O1, false, None, CodeModel::Small, &policy).expect("compiles");
        for routine in ["__muldf3", "__divdf3", "__ledf2"] {
            assert!(!text.contains(routine), "{cpu:?}: {routine} left in the loop\n{text}");
        }
    }
}

const CALLS: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
declare void @report(i32)
define void @f() {
entry:
  br label %loop
loop:
  %i = phi i32 [0, %entry], [%n, %loop]
  call void @report(i32 %i)
  %n = add i32 %i, 1
  %c = icmp ult i32 %n, 4
  br i1 %c, label %loop, label %exit
exit:
  ret void
}
";

/// Four copies of a call are larger than the loop around one and save its
/// counter and branch: -O1 is judged by clocks, so the pin's threshold unrolls
/// it.
#[test]
fn a_loop_whose_copies_cost_more_bytes_is_unrolled_at_o1_for_its_clocks() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let mut policy = Policy::default();
        assert!(policy.take("-funroll-loops"));
        let text = assembly_flagged(CALLS, cpu, Level::O1, false, None, CodeModel::Small, &policy).expect("compiles");
        assert_eq!(text.matches("report").count(), 4, "{cpu:?}: stayed rolled\n{text}");
    }
}

const SUM_OF_CALLS: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"
@v = external global i32, align 2
define i32 @f2(ptr %p) {
entry:
  %p.addr = alloca ptr, align 2
  %s = alloca i32, align 2
  %i = alloca i32, align 2
  store ptr %p, ptr %p.addr, align 2
  store i32 0, ptr %s, align 2
  store i32 0, ptr %i, align 2
  br label %for.cond
for.cond:
  %0 = load i32, ptr %i, align 2
  %cmp = icmp slt i32 %0, 2
  br i1 %cmp, label %for.body, label %for.cond.cleanup
for.cond.cleanup:
  br label %for.end
for.body:
  %1 = load ptr, ptr %p.addr, align 2
  %2 = load i32, ptr %i, align 2
  %arrayidx = getelementptr inbounds i32, ptr %1, i32 %2
  %3 = load i32, ptr %arrayidx, align 2
  %call = call i32 @g(i32 %3)
  %4 = load i32, ptr %s, align 2
  %add = add nsw i32 %4, %call
  store i32 %add, ptr %s, align 2
  br label %for.inc
for.inc:
  %5 = load i32, ptr %i, align 2
  %inc = add nsw i32 %5, 1
  store i32 %inc, ptr %i, align 2
  br label %for.cond
for.end:
  %6 = load i32, ptr %s, align 2
  ret i32 %6
}
declare i32 @g(i32 noundef)
define i32 @f16(ptr %p) {
entry:
  %p.addr = alloca ptr, align 2
  %s = alloca i32, align 2
  %i = alloca i32, align 2
  store ptr %p, ptr %p.addr, align 2
  store i32 0, ptr %s, align 2
  store i32 0, ptr %i, align 2
  br label %for.cond
for.cond:
  %0 = load i32, ptr %i, align 2
  %cmp = icmp slt i32 %0, 16
  br i1 %cmp, label %for.body, label %for.cond.cleanup
for.cond.cleanup:
  br label %for.end
for.body:
  %1 = load ptr, ptr %p.addr, align 2
  %2 = load i32, ptr %i, align 2
  %arrayidx = getelementptr inbounds i32, ptr %1, i32 %2
  %3 = load i32, ptr %arrayidx, align 2
  %call = call i32 @g(i32 %3)
  %4 = load i32, ptr %s, align 2
  %add = add nsw i32 %4, %call
  store i32 %add, ptr %s, align 2
  %5 = load ptr, ptr %p.addr, align 2
  %6 = load i32, ptr %i, align 2
  %arrayidx1 = getelementptr inbounds i32, ptr %5, i32 %6
  %7 = load i32, ptr %arrayidx1, align 2
  %mul = mul nsw i32 %7, 3
  %8 = load volatile i32, ptr @v, align 2
  %add2 = add nsw i32 %8, %mul
  store volatile i32 %add2, ptr @v, align 2
  br label %for.inc
for.inc:
  %9 = load i32, ptr %i, align 2
  %inc = add nsw i32 %9, 1
  store i32 %inc, ptr %i, align 2
  br label %for.cond
for.end:
  %10 = load i32, ptr %s, align 2
  ret i32 %10
}
";

/// DEVIATE UP1-CALL-O1: a 16-trip loop around a call (clang's IR before its
/// passes, beside a 2-trip loop) was unrolled 16 times at -O1
/// (68000: 210 B rolled, 638 B unrolled, 6.3% fewer clocks) where the pin's
/// cost analysis gives up at the call and the threshold lets it through. The
/// call is priced as one instruction the copies
/// keep (`unroll_o1_prices_calls`), so "an -O1 unroll never grows" holds for it
/// too: 3 calls to `g` in all, the 2 of `f2` and the loop's 1 (18 unrolled).
#[test]
fn a_sixteen_trip_loop_around_a_call_stays_rolled_at_o1() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let mut policy = Policy::default();
        assert!(policy.take("-funroll-loops"));
        let text =
            assembly_flagged(SUM_OF_CALLS, cpu, Level::O1, false, None, CodeModel::Small, &policy).expect("compiles");
        let calls = text.lines().filter(|line| line.trim_start().starts_with("jsr")).count();
        assert_eq!(calls, 3, "{cpu:?}: {calls} calls, want 2 + 1\n{text}");
    }
}
