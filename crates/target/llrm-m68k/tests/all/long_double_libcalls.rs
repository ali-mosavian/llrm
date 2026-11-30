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
