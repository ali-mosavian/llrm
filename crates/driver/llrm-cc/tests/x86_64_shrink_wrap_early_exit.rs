//! `stop` returns early on `!s->running`, then calls through a pointer in a
//! loop. The pin's copy propagation forwards `rdi` into the early test, the
//! entry copy `mov rbx, rdi` sinks past it and shrink-wrapping fires. No
//! 64-bit copy was ever forwarded, so the pushes came first on every call
//! (QB native.c natv_stop 93 B against the pin's 79 B). Needs `LLRM_PIN_CLANG`
//! and `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn an_early_exit_is_tested_before_the_callee_saved_pushes() {
    let llc = tools::llc();
    let dir = scratch::dir("shrink-wrap-early-exit");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/shrink_wrap_early_exit.c");
    let out = dir.join("a.s");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O1", "-w", "-S", "-o"])
        .arg(&out)
        .arg(source)
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let asm = std::fs::read_to_string(out).unwrap();
    let body = asm.split("stop proc").nth(1).expect("no stop");
    let first = body.lines().map(str::trim).find(|l| l.starts_with("cmp") || l.starts_with("push")).unwrap();
    assert!(first.starts_with("cmp"), "pushes before the early test:\n{body}");
}
