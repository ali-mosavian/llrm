//! x86-64 states no interrupt calling convention, and an
//! `__attribute__((interrupt))` function crashed `llrm-llc` (`a target with
//! interrupt handlers states their frame`) where it must say what it refuses.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn an_interrupt_handler_is_refused_by_name_not_by_a_panic() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/interrupt_handler.c");
    for level in ["-O0", "-O2"] {
        let run = tools::cc("x86_64-linux")
            .env("LLRM_LLC", tools::llc())
            .args(["-m64", level, "-mgeneral-regs-only", "-w", "-S", "-o"])
            .arg(scratch::dir("interrupt-refused").join("a.s"))
            .arg(&source)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&run.stderr);
        assert!(!run.status.success(), "{level}: compiled");
        assert!(
            stderr.contains("no interrupt calling convention") && !stderr.contains("panicked"),
            "{level}: {stderr}"
        );
    }
}
