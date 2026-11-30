//! Struct results are gcc's m68k-linux ones (glibc is built with them): 1, 2, 4
//! and 8 bytes in d0 (d0:d1), a lone float in d0, the rest through a buffer
//! whose address is in a1 and comes back in a0. They came as the pin has them,
//! the address on the stack and the result in d0 only, so every call across the
//! gcc/llrm line read garbage: llrm callers of glibc's `div`/`lldiv` and llrm
//! callees of gcc callers (QuickrBasic's `long double` and `SINGLE` output).
//!
//! The `.ll` fixtures are `clang --target=m68k-linux-gnu -O1 -S -emit-llvm` of
//! the `.c` beside them, with the clang of toolchain/clang/m68k-linux.patch
//! (which classifies the small structs as gcc does), `-mcpu=68020
//! -mhard-float`: a 68000 build takes the 68881 out of the IR, as it takes it
//! out of gcc (`-msoft-float`).

use std::path::{Path, PathBuf};
use std::process::Command;

use llrm_m68k::driver::{self, Level};

use crate::support;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data_rt").join(name)
}

/// The assembly of `stem`.ll at O2 for `cpu`, assembled to an object.
fn object(
    tool: &dyn Fn(&str) -> Command,
    stem: &str,
    cpu: &str,
) -> support::Scratch {
    let ir = std::fs::read_to_string(fixture(&format!("{stem}.ll"))).unwrap();
    let ir = if cpu == "68000" { ir.replace("+isa-68881", "") } else { ir };
    let text = driver::assembly(&ir, driver::cpu_of(cpu).expect("a cpu"), Level::O2).expect("compiles");
    let source = support::unique_path("sret-s");
    let object = support::unique_path("sret-o");
    let globals: String = text
        .lines()
        .filter_map(|line| line.strip_suffix(':').filter(|name| !name.starts_with('.') && !name.contains(' ')))
        .map(|name| format!(".globl {name}\n"))
        .collect();
    std::fs::write(&source, format!(".text\n{globals}{text}")).unwrap();
    assert!(
        tool("as").arg(format!("-m{cpu}")).arg("-o").arg(&object).arg(&source).status().unwrap().success(),
        "{text}"
    );
    object
}

/// `llrm` objects (the `.ll` stems) and `gcc` sources linked and run: exit 0 is
/// right. `libc` links glibc.
pub(crate) fn run(
    llrm: &[&str],
    gcc: &[&str],
    cpu: &str,
    libc: bool,
) {
    run_with(llrm, gcc, cpu, libc, &[]);
}

/// [`run`] with the runtime assemblies `runtime` (file names in the
/// `runtime` directory) linked in, and a CPU with the 68881 to run on.
pub(crate) fn run_with(
    llrm: &[&str],
    gcc: &[&str],
    cpu: &str,
    libc: bool,
    runtime: &[&str],
) {
    let Some(root) = support::oracle_root() else { return };
    let Some(qemu) = support::qemu() else { return };
    // the oracle root has no C library: a libc link is the system's cross gcc,
    // where there is one
    let system =
        Path::new("/usr/bin/m68k-linux-gnu-gcc").exists() && Path::new("/usr/m68k-linux-gnu/lib/libc.a").exists();
    if libc && !system {
        eprintln!("no system m68k-linux-gnu-gcc with glibc: {llrm:?} is not run");
        return;
    }
    let tool = |name: &str| {
        if libc && name == "gcc" {
            return Command::new("/usr/bin/m68k-linux-gnu-gcc");
        }
        let mut command = Command::new(format!("{root}/usr/bin/m68k-linux-gnu-{name}"));
        command.env("LD_LIBRARY_PATH", format!("{root}/usr/lib/x86_64-linux-gnu"));
        command
    };
    let objects: Vec<_> = llrm.iter().map(|stem| object(&tool, stem, cpu)).collect();
    let runtime: Vec<_> = runtime
        .iter()
        .map(|name| {
            let object = support::unique_path("sret-rt");
            let assembled = tool("as").args(["-m68040", "-o"]).arg(&object).arg(support::runtime(name)).status();
            assert!(assembled.unwrap().success(), "{name}");
            object
        })
        .collect();
    let exe = support::unique_path("sret-exe");
    let mut link = tool("gcc");
    link.args([&format!("-m{cpu}"), "-O1", "-static", "-w"]);
    // a runtime of soft-float helpers is the gcc side's too, where it links no
    // C library (glibc's is the 68881's)
    if cpu == "68000" || (!runtime.is_empty() && !libc) {
        link.arg("-msoft-float");
    }
    if !libc {
        link.args(["-nostdlib", "-ffreestanding"]);
    }
    link.args(gcc.iter().map(|stem| fixture(stem)))
        .args(objects.iter().map(|one| one.to_path_buf()))
        .args(runtime.iter().map(|one| one.to_path_buf()))
        .arg("-o")
        .arg(&exe);
    if libc {
        link.arg("-lm");
    }
    assert!(link.status().unwrap().success(), "{llrm:?} with {gcc:?} at {cpu}");
    let cpu_flags: &[&str] = if runtime.is_empty() { &[] } else { &["-cpu", "m68040"] };
    let code = support::run(&qemu, cpu_flags, &exe);
    assert_eq!(code, Some(0), "{llrm:?} with {gcc:?} at {cpu}: exit is the failing result's size");
}

const CALLEES: &str = "struct_returns_callees";
const CALLERS: &str = "struct_returns_callers";

#[test]
fn llrm_callees_return_what_gcc_callers_read_at_68000() {
    run(&[CALLEES], &["struct_returns_callers.c", "struct_returns_main.c"], "68000", false);
}

#[test]
fn llrm_callees_return_what_gcc_callers_read_at_68020() {
    run(&[CALLEES], &["struct_returns_callers.c", "struct_returns_main.c"], "68020", false);
}

#[test]
fn llrm_callers_read_what_gcc_callees_return_at_68000() {
    run(&[CALLERS], &["struct_returns_callees.c", "struct_returns_main.c"], "68000", false);
}

#[test]
fn llrm_callers_read_what_gcc_callees_return_at_68020() {
    run(&[CALLERS], &["struct_returns_callees.c", "struct_returns_main.c"], "68020", false);
}

#[test]
fn llrm_callers_and_callees_agree_at_68000() {
    run(&[CALLEES, CALLERS], &["struct_returns_main.c"], "68000", false);
}

#[test]
fn llrm_callers_and_callees_agree_at_68020() {
    run(&[CALLEES, CALLERS], &["struct_returns_main.c"], "68020", false);
}

/// glibc does not link for a 68000, so its `div`, `ldiv` and `lldiv` are read
/// at 68020 only.
#[test]
fn llrm_callers_read_glibcs_div_ldiv_and_lldiv_at_68020() {
    run(&["struct_returns_libc"], &["struct_returns_libc_main.c"], "68020", true);
}
