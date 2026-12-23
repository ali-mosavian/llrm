//! Each -Os trial lowered every function of the module again, though a trial
//! changes a few: a QB module compiled in 42.2 G instructions, of
//! which the second and later builds of unchanged functions were half
//! (20.2 G lowering only what a trial changed). A function a trial leaves as
//! it was is selected once per compile.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;
use llrm_mir::counts::{Event, get};

const HEADER: &str = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
                      target triple = \"aarch64-unknown-linux-gnu\"\n";

/// A callee whose calls the keep-negative-calls trial decides (see
/// `negative_calls_trial.rs`), its callers, and `leaves` functions no trial
/// touches.
fn module(leaves: usize) -> String {
    let mut ir = format!(
        "{HEADER}%code = type {{ ptr, ptr, ptr, i8 }}
define internal void @put(ptr %c, i8 %b) nounwind optsize {{
  %outp = getelementptr %code, ptr %c, i32 0, i32 1
  %out = load ptr, ptr %outp
  %limp = getelementptr %code, ptr %c, i32 0, i32 2
  %lim = load ptr, ptr %limp
  %full = icmp uge ptr %out, %lim
  br i1 %full, label %set, label %store
set:
  %fp = getelementptr %code, ptr %c, i32 0, i32 3
  store i8 1, ptr %fp
  ret void
store:
  %next = getelementptr i8, ptr %out, i32 1
  store ptr %next, ptr %outp
  store i8 %b, ptr %out
  ret void
}}
"
    );
    for n in 0..6 {
        ir.push_str(&format!(
            "define void @op{n}(ptr %c, i8 %x) nounwind optsize {{\n  call void @put(ptr %c, i8 {n})\n  call void @put(ptr %c, i8 %x)\n  ret void\n}}\n"
        ));
    }
    for n in 0..leaves {
        ir.push_str(&format!(
            "define i64 @leaf{n}(i64 %a, i64 %b) nounwind optsize {{\n  %m = mul i64 %a, %b\n  %s = xor i64 %m, {}\n  ret i64 %s\n}}\n",
            n + 3
        ));
    }
    ir
}

/// Functions selected and builds priced in one -Os compile of `text`.
fn counts(text: &str) -> (u64, usize) {
    let (selected, priced) = (get(Event::Selections), llrm_arm64::trial::priced());
    driver::assembly(text, Platform::Linux, Level::Os).expect("lowers");
    (get(Event::Selections) - selected, llrm_arm64::trial::priced() - priced)
}

#[test]
fn a_function_no_trial_changes_is_selected_once() {
    let (without, _) = counts(&module(0));
    let (with, priced) = counts(&module(8));
    assert!(priced > 8 + 8, "premise: the module was built more than once ({priced} functions priced)");
    assert_eq!(with - without, 8, "8 functions no trial changes were selected {} times", with - without);
}

/// Each trial's build read the module's text again: 4% of the instructions of
/// an -Os compile of 126 C modules.
#[test]
fn a_trials_builds_read_the_module_once() {
    let (parsed, mid) = (get(Event::ModulesParsed), driver::mid_ends());
    driver::assembly(&module(1), Platform::Linux, Level::Os).expect("lowers");
    let mid = driver::mid_ends() - mid;
    assert!(mid >= 2, "premise: a trial ran the mid-end again ({mid} runs)");
    assert_eq!(get(Event::ModulesParsed) - parsed, 1, "times the text was read, over {mid} mid-ends");
}
