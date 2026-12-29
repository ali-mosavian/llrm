//! `__attribute__((constructor))` and `((destructor))`. A destructor panicked
//! llrm-llc ("no entry found for key") and was refused elsewhere, and every
//! priority shared one `.init_array`, so two files' constructors ran in link
//! order. A format or start-up that runs no list took one and never called it.

use std::ffi::OsStr;

#[path = "common/arm64.rs"]
mod arm64;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const FIRST: &str = "int puts(const char *);
__attribute__((constructor(201))) static void c201(void) { puts(\"constructor 201\"); }
__attribute__((constructor)) static void c(void) { puts(\"constructor\"); }
__attribute__((destructor(201))) static void d201(void) { puts(\"destructor 201\"); }
__attribute__((destructor)) static void d(void) { puts(\"destructor\"); }
int main(void) { puts(\"main\"); return 0; }
";
const SECOND: &str = "int puts(const char *);
__attribute__((constructor(200))) static void c200(void) { puts(\"constructor 200\"); }
__attribute__((destructor(200))) static void d200(void) { puts(\"destructor 200\"); }
";

fn compiled(
    target: &str,
    words: &[&str],
    sources: &[(&str, &str)],
) -> (std::process::Output, std::path::PathBuf) {
    let dir = scratch::dir(&format!("constructors-{target}"));
    let out = dir.join("out");
    let mut cc = tools::cc(target);
    if target == "arm64-glibc" {
        cc.env("LLRM_ARM64_SYSROOT", arm64::sysroot(&tools::root()));
    }
    cc.env("LLRM_LLC", tools::llc()).args(["-O2", "-w"]).args(words).arg("-o").arg(&out);
    for (name, source) in sources {
        std::fs::write(dir.join(name), source).unwrap();
        cc.arg(dir.join(name));
    }
    (cc.output().expect("llrm-cc runs"), out)
}

/// The order is the priorities' over the whole program, as the pin's; the
/// destructors' is its reverse.
#[test]
fn lists_run_in_priority_order_across_files() {
    for (target, runner) in [("x86_64-linux", None), ("x86_32-linux", None), ("arm64-glibc", Some("qemu-aarch64"))] {
        let (built, program) = compiled(target, &[], &[("first.c", FIRST), ("second.c", SECOND)]);
        assert!(built.status.success(), "{target}: {}", String::from_utf8_lossy(&built.stderr));
        let mut run = std::process::Command::new(runner.map_or(program.as_os_str(), OsStr::new));
        run.args(runner.map(|_| &program));
        let run = run.output().expect("the program runs");
        let said = String::from_utf8(run.stdout).unwrap();
        let expected = [
            "constructor 200",
            "constructor 201",
            "constructor",
            "main",
            "destructor",
            "destructor 201",
            "destructor 200",
        ];
        assert_eq!(said.lines().collect::<Vec<_>>(), expected, "{target}");
    }
}

/// Neither Open Watcom's start-up nor sim65's reads such a table.
#[test]
fn a_target_that_runs_no_list_refuses_it() {
    for target in ["x86_32-wat", "x86_16-wat", "6502-sim65", "z80-sdcc"] {
        if !tools::needs(target) {
            continue;
        }
        for (attribute, list) in [("constructor", "llvm.global_ctors"), ("destructor", "llvm.global_dtors")] {
            let source = format!("int c; __attribute__(({attribute})) static void f(void) {{ c = 9; }}\n");
            let (built, _) = compiled(target, &["-c"], &[("f.c", &source)]);
            let said = String::from_utf8_lossy(&built.stderr);
            assert!(!built.status.success() && said.contains(list), "{target} {attribute}: {said}");
            assert!(!said.contains("panicked"), "{target} {attribute}: {said}");
        }
    }
}
