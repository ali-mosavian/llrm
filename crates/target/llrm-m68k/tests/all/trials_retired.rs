//! The -Os and -O1 builds tried `carry_chain` both ways: one more build of
//! every function with an `addx`, `subx` or `negx`, 1.2-2.3% of QuickrBasic's
//! compile instructions. With it always on, QB's 126 modules move by at most
//! 156 B in 383 KB, 210 `tests/run/c` programs by 0 B (-60 B once), and no
//! corpus clock moves. It builds once, on. (`class_split` stays: always on,
//! memset -Os takes a saved `%d2` again, see arg_store.rs.)

use llrm_m68k::compile::{Options, runs, text_with};
use llrm_m68k::dagisel::hooks::Cpu;

const LAYOUT: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"\n";

const CARRY: &str = "define i64 @k(i64 %a, i64 %b) {
  %r = add i64 %a, %b
  ret i64 %r
}
";

/// Builds a size compile of `body` makes.
fn builds(body: &str) -> usize {
    let module = llrm_mir::parse::module(&format!("{LAYOUT}{body}")).expect("parses");
    let before = runs().builds;
    text_with(&module, "k", Cpu::M68000, Options { size: true, ..Options::default() }).expect("compiles");
    runs().builds - before
}

#[test]
fn a_size_build_does_not_try_carry_chain_both_ways() {
    // the function's other trials are built as before: it was 5 builds
    assert_eq!(builds(CARRY), 4);
}
