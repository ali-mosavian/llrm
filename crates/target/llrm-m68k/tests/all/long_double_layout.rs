//! A `long double` is gcc's on m68k-linux: 12 bytes (the 68881's extended
//! format), aligned to 2. The front end had it as an 8-byte double, so every
//! struct holding one was laid out differently from the gcc-built glibc's: the
//! probes (size, alignment, a member's offset behind a `short` and behind a
//! `char`) are compared with gcc's, run under qemu.

use crate::gcc_struct_returns::run;

#[test]
fn long_double_layout_is_gccs_at_68020() {
    run(&["ld_layout"], &["ld_layout_gcc.c", "ld_layout_main.c"], "68020", false);
}

#[test]
fn long_double_layout_is_gccs_at_68000() {
    run(&["ld_layout"], &["ld_layout_gcc.c", "ld_layout_main.c"], "68000", false);
}
