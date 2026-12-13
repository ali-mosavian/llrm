//! A 12-trip loop whose body holds `llvm.fmuladd.f64` (clang contracts
//! `(i - j) * 0.25 + 1.0`) at -O3, 68000. The default `intrinsic_cost` priced
//! every intrinsic but a few as INVALID, so the unroller could not size the
//! loop ("loop size not computed") and kept it, whatever the bar: the
//! `object_extent_loop` cells ran 12 more int-to-double conversions than gcc.
//! The pin prices `fmuladd` as its multiply and add.

use llrm_m68k::dagisel::hooks::Cpu;
use llrm_m68k::driver::{Level, assembly};

#[test]
fn a_loop_with_fmuladd_is_sized_and_unrolled() {
    let ir = include_str!("../data/fmuladd_loop_o3.ll");
    let out = assembly(ir, Cpu::M68000, Level::O3).expect("compiles");
    // rolled: one conversion, one multiply, one add (3 calls); unrolled: 12 of
    // each
    let calls = out.lines().filter(|line| line.trim_start().starts_with("jsr")).count();
    assert!(calls >= 12, "the loop stays rolled ({calls} calls):\n{out}");
}
