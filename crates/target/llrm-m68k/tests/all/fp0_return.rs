//! With a 68881 (`+isa-68881`), a C call's `float` or `double` result is in
//! `%fp0`, as gcc and the C library return it; the soft-float runtime's
//! (`__adddf3`) stays in `%d0`/`%d1`. Read from `%d0`, `pow(2, 10)` was 0.

use std::path::{Path, PathBuf};
use std::process::Command;

use llrm_m68k::driver::{self, Level};

use crate::support;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(name)
}

fn binutils(tool: &str) -> Option<Command> {
    let root = support::oracle_root()?;
    let mut command = Command::new(format!("{root}/usr/bin/m68k-linux-gnu-{tool}"));
    command.env("LD_LIBRARY_PATH", format!("{root}/usr/lib/x86_64-linux-gnu"));
    Some(command)
}

/// Whether `line` reads a call's result out of `%fp0`.
fn reads_fp0(line: &str) -> bool {
    line.starts_with("fmove") && line.contains("%fp0,")
}

/// Each `jsr name` and the first `fmove` or `jsr` after it: where a result in
/// `%fp0` is read (other arguments of the next call may be pushed first).
fn after_calls(text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    lines
        .iter()
        .enumerate()
        .filter_map(|(at, line)| {
            let name = line.strip_prefix("jsr\t")?;
            let next = lines[at + 1..].iter().find(|one| one.starts_with("fmove") || one.starts_with("jsr"))?;
            Some((name.to_owned(), (*next).to_owned()))
        })
        .collect()
}

#[test]
fn a_c_call_reads_its_float_result_from_fp0_and_a_runtime_call_from_d0() {
    let ir = std::fs::read_to_string(fixture("fp0_rt/ops.ll")).unwrap();
    let text = driver::assembly(&ir, driver::cpu_of("68020").unwrap(), Level::O2).expect("compiles");
    let calls = after_calls(&text);
    for name in ["pow", "fmod", "cos", "rint", "scale", "scalef"] {
        let (_, next) = calls.iter().find(|(callee, _)| callee == name).unwrap_or_else(|| panic!("no {name}:\n{text}"));
        assert!(reads_fp0(next), "{name}'s result is not read from %fp0:\n{text}");
    }
    for (callee, next) in &calls {
        if callee.starts_with("__") {
            assert!(!reads_fp0(next), "{callee} is the runtime's, its result is in %d0:\n{text}");
        }
    }
}

/// A result that is only the next call's argument is pushed from `%fp0`:
/// moved to `%d0`/`%d1` through the stack and pushed back, `fptosi` of `pow`
/// cost 8 bytes a call (rint_libcall -Os +42 B). At -O2 a single goes through
/// `%d0`: the 68881 takes 78 clocks to `%d0`, 86 to `-(%sp)` (Tables 8-1,
/// 8-2); priced 0 both, the push won and cost 8 clocks a call.
#[test]
fn a_result_passed_to_the_next_call_is_pushed_from_fp0() {
    let ir = std::fs::read_to_string(fixture("fp0_rt/ops.ll")).unwrap();
    for level in [Level::O2, Level::Os] {
        let text = driver::assembly(&ir, driver::cpu_of("68020").unwrap(), level).expect("compiles");
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        let single = if level == Level::Os { "fmove.s\t%fp0, -(%sp)" } else { "fmove.s\t%fp0, %d0" };
        for (name, push) in [("pow", "fmove.d\t%fp0, -(%sp)"), ("rint", "fmove.d\t%fp0, -(%sp)"), ("scalef", single)] {
            let at = lines
                .iter()
                .position(|line| *line == format!("jsr\t{name}"))
                .unwrap_or_else(|| panic!("no {name}:\n{text}"));
            assert!(
                lines[at + 1] == push && !lines[at + 2].starts_with("move.l\t(%sp)+"),
                "{level:?} {name}: not pushed from %fp0:\n{text}"
            );
        }
    }
}

/// clang gives a 68000, or `-msoft-float`, no 68881: every result stays in
/// `%d0`/`%d1`.
#[test]
fn without_a_68881_a_float_result_stays_in_d0_d1() {
    let ir = std::fs::read_to_string(fixture("fp0_rt/ops.ll")).unwrap();
    for (cpu, features) in [("68000", ""), ("68020", "-isa-68881")] {
        let source = ir.replace("+isa-68881", features);
        let text = driver::assembly(&source, driver::cpu_of(cpu).unwrap(), Level::O2).expect("compiles");
        assert!(!text.contains("%fp0"), "{cpu} {features:?} moved a result through %fp0:\n{text}");
    }
}

/// gcc's 68020 code, its FPU on, calls ours and is called by it: `pow`, `fmod`,
/// `cos`, `rint` and two plain functions return in `%fp0` both ways, the
/// soft-float runtime (`runtime/softfloat.s`) in `%d0`/`%d1`.
#[test]
fn float_results_cross_calls_with_gcc_under_qemu() {
    let (Some(mut assemble_rt), Some(mut link)) = (binutils("as"), binutils("gcc")) else { return };
    let Some(qemu) = support::qemu() else { return };
    let ir = std::fs::read_to_string(fixture("fp0_rt/ops.ll")).unwrap();
    let bytes = driver::object(&ir, driver::cpu_of("68020").unwrap(), Level::O2, "fp0").expect("compiles");
    let ops = support::unique_path("fp0-ops");
    let rt = support::unique_path("fp0-rt");
    let exe = support::unique_path("fp0-exe");
    std::fs::write(&ops, bytes).unwrap();
    assert!(
        assemble_rt.args(["-m68040", "-o"]).arg(&rt).arg(support::runtime("softfloat.s")).status().unwrap().success()
    );
    let linked = link
        .args(["-m68020", "-O1", "-nostdlib", "-static", "-ffreestanding", "-fno-builtin"])
        .arg(fixture("fp0_rt/main.c"))
        .arg(&ops)
        .arg(&rt)
        .arg("-o")
        .arg(&exe)
        .status()
        .unwrap();
    assert!(linked.success());
    let code = support::run(&qemu, &["-cpu", "m68040"], &exe);
    for path in [ops, rt, exe] {
        std::fs::remove_file(path).ok();
    }
    assert_eq!(code, Some(0), "a float result crossed a call in the wrong register (-- --nocapture names it)");
}
