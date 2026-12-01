//! `runtime/softfloat.s`, the one soft-float runtime: each helper called as
//! gcc's `-msoft-float` code calls it, its result in `%d0`/`%d1`, compared by
//! bits. The cross libgcc's own helpers return in `%fp0`: `__extendsfdf2(1.5f)`
//! read from `%d0:%d1` there is 0x000000000000001d, and every float PRINT of
//! the QuickrBasic product on m68k was garbage until this runtime was linked in
//! its place.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::support;

fn binutils(tool: &str) -> Option<Command> {
    let root = support::oracle_root()?;
    let mut command = Command::new(format!("{root}/usr/bin/m68k-linux-gnu-{tool}"));
    command.env("LD_LIBRARY_PATH", format!("{root}/usr/lib/x86_64-linux-gnu"));
    Some(command)
}

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/softfloat_rt").join(name)
}

/// `source` (in `softfloat_rt`) built with gcc's soft float and linked with the
/// runtime, run: exit 0.
fn run_against_the_runtime(source: &str) {
    let (Some(mut assemble), Some(mut link)) = (binutils("as"), binutils("gcc")) else { return };
    let Some(qemu) = support::qemu() else { return };
    let rt = support::unique_path("helpers-rt");
    let exe = support::unique_path("helpers-exe");
    assert!(assemble.args(["-m68040", "-o"]).arg(&rt).arg(support::runtime("softfloat.s")).status().unwrap().success());
    let linked = link
        .args(["-msoft-float", "-m68020", "-O1", "-nostdlib", "-static", "-ffreestanding", "-fno-builtin"])
        .arg(fixture(source))
        .arg(&rt)
        .arg("-o")
        .arg(&exe)
        .status()
        .unwrap();
    assert!(linked.success(), "a helper the program calls is not in the runtime");
    let code = support::run(&qemu, &["-cpu", "m68040"], &exe);
    assert_eq!(code, Some(0), "a helper returned the wrong bits (run with -- --nocapture to see which)");
}

#[test]
fn every_helper_returns_its_bits_in_d0_d1() {
    run_against_the_runtime("helpers.c");
}

/// A long double crosses as the 12-byte image: the helpers of `__mulxf3`'s
/// family read it from the stack and hand the result back through the buffer in
/// `%a1`; the cross libgcc's own return it in `%fp0`.
#[test]
fn every_long_double_helper_reads_the_stack_image_and_writes_the_buffer() {
    run_against_the_runtime("xf_helpers.c");
}
