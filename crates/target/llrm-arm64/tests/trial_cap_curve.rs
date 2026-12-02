//! TRIAL-CAP was a cliff: a module whose largest function passed 2,000 words
//! made no -Os trial at all. QuickrBasic suggest.c's `sugg_find` grew from
//! 1,993 to 2,029 words and the module lost every trial, +764 B. Past the cap
//! the trial builds now fall with the function's size (`Tuning::trial_builds`).

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

const HEADER: &str = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
                      target triple = \"aarch64-unknown-linux-gnu\"\n";

/// A divide the SD535 trial decides, beside a function of `pairs` volatile
/// copies (two instructions each).
fn module(pairs: usize) -> String {
    let mut ir = format!("{HEADER}define i32 @f(i32 %a) optsize {{\n %r = sdiv i32 %a, 10\n ret i32 %r\n}}\n");
    ir.push_str("define void @big(ptr %p, ptr %q) optsize {\n");
    for n in 0..pairs {
        ir.push_str(&format!(" %v{n} = load volatile i32, ptr %p\n store volatile i32 %v{n}, ptr %q\n"));
    }
    ir.push_str(" ret void\n}\n");
    ir
}

/// Functions priced in one -Os compile: two per build.
fn priced(text: &str) -> usize {
    let before = llrm_arm64::trial::priced();
    driver::assembly(text, Platform::Linux, Level::Os).expect("lowers");
    llrm_arm64::trial::priced() - before
}

#[test]
fn a_function_just_past_the_trial_cap_leaves_its_module_the_trials() {
    let cap = llrm_arm64::dag::function::tuning().trial_insts_max.expect("arm64 states a cap");
    assert!(priced(&module(cap / 2 - 50)) > 2, "premise: under the cap the divide was tried");
    let past = priced(&module(cap / 2 + 50));
    assert!(past > 2, "{past} functions priced: one build, no trial, for a function just past the cap");
}
