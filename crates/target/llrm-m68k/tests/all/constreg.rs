//! `x & 1` of a copy (bench/kernels/popcount) was `move.l %d1, %d2; and.l #1,
//! %d2`, 8 B and 20 clocks at the 68000, against gcc's `moveq #1, %d2; and.l
//! %d1, %d2`, 4 B and 12.

use llrm_m68k::compile::{Options, text_with};
use llrm_m68k::dagisel::hooks::Cpu;

const POPCOUNT: &str = include_str!("../../bench/kernels/popcount.ll");

fn text(options: Options) -> String {
    let module = llrm_mir::parse::module(POPCOUNT).expect("parses");
    text_with(&module, "k", Cpu::M68000, options).expect("compiles")
}

#[test]
fn a_small_mask_of_a_copy_is_built_in_the_destination() {
    let out = text(Options { size: true, ..Options::default() });
    assert!(!out.contains("and.l\t#1,"), "the immediate form:\n{out}");
    assert!(out.contains("moveq\t#1,") && out.contains("and.l\t%d"), "no moveq and register and:\n{out}");
}

#[test]
fn the_pinned_build_keeps_the_immediate_form() {
    assert!(text(Options::PINNED).contains("and.l\t#1,"));
}

/// `x | 1` with `x` live after was narrowed to `move.l %d6,%d0; or.w #1,%d0` before
/// `constant_into_destination` ran, so the `moveq #1,%d0; or.l %d6,%d0` form was lost:
/// 6 B and 2 clocks more per use on the 68020.
const OR_OF_LIVE: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"\ndefine i32 @k(i32 %x, ptr %p) {\n  %y = or i32 %x, 1\n  store i32 %y, ptr %p\n  ret i32 %x\n}\n";

#[test]
fn an_or_of_a_live_copy_is_built_in_the_destination_not_narrowed() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let module = llrm_mir::parse::module(OR_OF_LIVE).expect("parses");
        let out = text_with(&module, "k", cpu, Options { size: true, ..Options::default() }).expect("compiles");
        assert!(!out.contains("or.w\t#1,"), "narrowed:\n{out}");
        assert!(out.contains("moveq\t#1,") && out.contains("or.l\t%d"), "no moveq and register or:\n{out}");
    }
}
