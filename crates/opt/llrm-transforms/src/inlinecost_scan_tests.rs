//! The caller scan of `folded_caller_stores` runs once per priced site.

use crate::inlinecost::{CALLER_SCANS, CallerSize, InlineParams};
use crate::inlinecost_tests::inline_cost_hot;

/// `exec.c` (QB m64 -O2) priced a site twice over for the stores it folds
/// (`grows_the_code`, then the outline guard), each time walking the whole
/// caller per SROA root to a fixed point: 2808 scans for 1404 prices, 126 Mi
/// of 378 Mi in the cost analysis.
#[test]
fn a_site_scans_its_caller_once_for_the_stores_it_folds() {
    let text = "declare void @use(ptr)

define i32 @callee(ptr %p) {
b0:
  %v = load i32, ptr %p
  ret i32 %v
}

define i32 @f() {
b0:
  %a = alloca i32
  store i32 7, ptr %a
  %r = call i32 @callee(ptr %a)
  ret i32 %r
}
";
    let x64 = llrm_x86::tti::X86::of_cpu("x86-64")
        .unwrap()
        .with_tuning(
            llrm_mir::target::Tuning {
                inline_size_guard_at_size: true,
                inline_outline_trial_at_size: true,
                ..llrm_mir::target::Tuning::PIN
            },
        );
    let params = InlineParams { compute_full_inline_cost: true, ..InlineParams::from_level(2) };
    CALLER_SCANS.with(|count| count.set(0));
    inline_cost_hot(text, 0, false, CallerSize::OptSize, Some(&x64), params, (2, true), None);
    let scans = CALLER_SCANS.with(|count| count.get());
    assert_eq!(scans, 1, "a priced site walked its caller {scans} times for the same stores");
}
