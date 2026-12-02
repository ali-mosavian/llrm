//! The long-step trial (DEVIATE 6502-LONG-STEP-TRIAL) judges the carry chain
//! against the early-exit steps by the module's bytes at -O1 and -Os only;
//! -O2 and -O3 keep the steps.

mod common;

use common::pipeline::datalayout;
use llrm_6502::driver::{Level, Request, assembly};

/// `n` functions, each a loop of `trips` runs on a 32-bit counter that stores
/// the counter: the same step sites many times.
fn module(
    n: usize,
    trips: u32,
) -> String {
    let mut ir = format!("target datalayout = \"{}\"\n@x = global i32 0\n", datalayout());
    for f in 0..n {
        ir += &format!(
            "define void @f{f}() {{\nentry:\n  br label %l\nl:\n  %i = phi i32 [ 0, %entry ], [ %in, %l ]\n  store volatile i32 %i, ptr @x\n  %in = add i32 %i, 1\n  %c = icmp ult i32 %in, {trips}\n  br i1 %c, label %l, label %done\ndone:\n  ret void\n}}\n"
        );
    }
    ir
}

/// `cold` functions that step a global three times, once each, and one hot
/// function that steps its loop counter `trips` times.
fn mixed(
    cold: usize,
    trips: u32,
) -> String {
    let mut ir = format!("target datalayout = \"{}\"\n@x = global i32 0\n", datalayout());
    for f in 0..cold {
        ir += &format!("define void @c{f}() {{\n");
        for k in 0..3 {
            ir += &format!(
                "  %v{k} = load volatile i32, ptr @x\n  %n{k} = add i32 %v{k}, 1\n  store volatile i32 %n{k}, ptr @x\n"
            );
        }
        ir += "  ret void\n}\n";
    }
    ir + &module(1, trips).split_once("@x = global i32 0\n").unwrap().1.replace("@f0", "@hot")
}

/// The steps (`inc`) of the hot function's counter, and its carry-chain adds.
fn hot_counter(
    level: Level,
    cold: usize,
) -> (usize, usize) {
    let text = assembly(&mixed(cold, 1500), &Request::new(level)).unwrap_or_else(|e| panic!("{e}"));
    let hot = text.split("\nhot:").nth(1).and_then(|rest| rest.split("\n.segment").next()).expect("the hot function");
    let count = |op: &str| hot.lines().filter(|line| line.trim_start().starts_with(op)).count();
    (count("inc "), count("adc "))
}

/// A module took the carry chain or the early-exit steps for all of its long
/// plus ones, by the finished module's bytes: six cold functions' chains are
/// one shared routine, so the module was smaller with the chain, and the
/// 1500-trip counter of the hot function took it too (17 clocks a trip more).
/// -O2 and -O3 keep the steps (the pin's form); -O1 and -Os count bytes.
#[test]
fn a_hot_long_counter_keeps_its_steps_at_o2_when_cold_chains_make_the_module_smaller() {
    let (inc, adc) = hot_counter(Level::O2, 6);
    assert!(inc > 0 && adc == 0, "-O2 hot loop: {inc} steps, {adc} chain adds");
    for level in [Level::O1, Level::Os] {
        let (inc, adc) = hot_counter(level, 6);
        assert!(inc == 0 && adc > 0, "{level:?} counts bytes: the chain: {inc} steps, {adc} chain adds");
    }
    // no cold sites: the steps are smaller too, at every level
    for level in [Level::O1, Level::O2, Level::Os] {
        let (inc, adc) = hot_counter(level, 0);
        assert!(inc > 0 && adc == 0, "{level:?} alone: {inc} steps, {adc} chain adds");
    }
}
