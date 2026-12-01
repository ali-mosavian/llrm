//! An `x86_fp80` (gcc's `long double` on m68k-linux) is arithmetic through
//! `__mulxf3` and the rest: the operands as 12-byte images on the stack, the
//! result through a buffer whose address is in `%a1`. Before, every operation
//! on a `long double` was refused, and a 53-bit `double` stood in for it.
//!
//! `ld_ops.ll` is `ld_ops.c` through the clang of toolchain/clang; the program
//! runs it against the same source built by gcc (`ld_ops_gcc.c`), with the
//! runtime's helpers under both. Exit is the number of the first differing
//! check. The runtime's `long double` helpers use the 68881: no 68000 runs
//! them, so the 68000 object is compiled only.

use std::path::{Path, PathBuf};

use llrm_m68k::driver::{self, Level};

use crate::gcc_struct_returns::run_with;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data_rt").join(name)
}

#[test]
fn long_double_operations_agree_with_gcc_at_68020() {
    run_with(&["ld_ops"], &["ld_ops_main.c", "ld_ops_gcc.c"], "68020", false, &["softfloat.s"]);
}

#[test]
fn every_long_double_operation_compiles_at_68000() {
    let ir = std::fs::read_to_string(fixture("ld_ops.ll")).unwrap();
    driver::assembly(&ir, driver::cpu_of("68000").expect("a cpu"), Level::O2).unwrap_or_else(|why| panic!("{why}"));
}

/// A 68020 with a 68881 has a `long double` result in `%fp0`, glibc's and
/// gcc's `-m68020`: `floorl` and `sinl` read from `%d0`/`%a1` were garbage.
#[test]
fn a_long_double_result_is_read_from_fp0_where_there_is_a_68881() {
    run_with(&["ld_fp"], &["ld_fp_main.c", "ld_fp_gcc.c"], "68020", true, &["softfloat.s"]);
}

/// A `long double` carried round a loop went through a 10-byte stack image
/// (`PromoteIntRes_BITCAST` ignored `TypeSoftenFloat`): the sum of one element
/// came back as its words shifted by one.
#[test]
fn a_long_double_carried_across_blocks_keeps_its_words() {
    run_with(&["ld_phi"], &["ld_phi_main.c"], "68020", false, &["softfloat.s"]);
}

/// A call of a function returning a `long double` had no frame object for the
/// result buffer: "an unknown frame index".
#[test]
fn a_call_returning_a_long_double_has_a_buffer_in_the_frame() {
    let ir = "declare x86_fp80 @g(x86_fp80)
define i32 @f(x86_fp80 %a) {
  %r = call x86_fp80 @g(x86_fp80 %a)
  %i = fptosi x86_fp80 %r to i32
  ret i32 %i
}";
    let ir = format!("target datalayout = \"{}\"\n{ir}", llrm_m68k::kernels::DATALAYOUT);
    let out =
        driver::assembly(&ir, driver::cpu_of("68000").expect("a cpu"), Level::O2).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("jsr\tg") && out.contains("jsr\t__fixxfsi"), "{out}");
}

/// `llvm.floor.f80` is a call of `floorl` (#11097's expansion); it
/// was refused ("a rounding intrinsic
/// without its library call").
#[test]
fn the_floor_intrinsic_of_a_long_double_is_a_call_of_floorl() {
    let ir = "declare x86_fp80 @llvm.floor.f80(x86_fp80)
define x86_fp80 @f(x86_fp80 %a) \"target-features\"=\"+isa-68881\" {
  %r = call x86_fp80 @llvm.floor.f80(x86_fp80 %a)
  ret x86_fp80 %r
}";
    let ir = format!("target datalayout = \"{}\"\n{ir}", llrm_m68k::kernels::DATALAYOUT);
    let out =
        driver::assembly(&ir, driver::cpu_of("68020").expect("a cpu"), Level::O2).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("jsr\tfloorl") || out.contains("bra\tfloorl"), "{out}");
}

/// `llvm.rint.f80` softens to a call of `rintl` whose `%fp0` result the
/// libcall hook refused; the fallback then panicked ("a target with a call
/// node"): QB's pfpu.c did not compile at 68020.
#[test]
fn the_rint_intrinsic_of_a_long_double_is_a_call_of_rintl_at_68020() {
    let ir = "declare x86_fp80 @llvm.rint.f80(x86_fp80)
define x86_fp80 @f(x86_fp80 %a) \"target-features\"=\"+isa-68881\" {
  %r = call x86_fp80 @llvm.rint.f80(x86_fp80 %a)
  ret x86_fp80 %r
}";
    let ir = format!("target datalayout = \"{}\"\n{ir}", llrm_m68k::kernels::DATALAYOUT);
    let out =
        driver::assembly(&ir, driver::cpu_of("68020").expect("a cpu"), Level::O2).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("jsr\trintl") || out.contains("bra\trintl"), "{out}");
}

/// A global holding a `long double` (`R a = {2.5L, 1}` as a static, a
/// constant table) was refused: "a global of type X86Fp80". Its bytes are the
/// 68881's image: the exponent word, a zero word, the mantissa.
#[test]
fn a_global_long_double_is_the_68881_image() {
    let ir = "@g = global { x86_fp80, i8 } { x86_fp80 0xK40008000000000000000, i8 1 }, align 2
define ptr @f() {
  ret ptr @g
}";
    let ir = format!("target datalayout = \"{}\"\n{ir}", llrm_m68k::kernels::DATALAYOUT);
    let out =
        driver::assembly(&ir, driver::cpu_of("68020").expect("a cpu"), Level::O2).unwrap_or_else(|why| panic!("{why}"));
    // exponent 0x4000, pad, mantissa 2^63; then the `i8` at offset 12
    assert!(out.contains(".byte\t64, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 1"), "{out}");
}
