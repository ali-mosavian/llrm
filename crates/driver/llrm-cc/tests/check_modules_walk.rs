//! `LLRM_CHECK_MODULES` panicked ("declarations: brought up to date, it is not
//! what working it out afresh gives ... @fib kept ... afresh ...
//! Flag(\"tre-deferred\")") where the walk marked a tree recursion's tail-call
//! elimination as deferred without telling the analyses the body changed
//! (`bench/frames/frames.c`, 1 of 166 programs; x86_32 and x86_64, -O2 and
//! -O3). Needs the Open Watcom tree (tools/ow-fetch.sh) and `LLRM_PIN_CLANG`.

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

const SOURCE: &str = "static int fib(int n) { if (n < 2) return n; return fib(n - 1) + fib(n - 2); }\nstatic int d(int v) { int t = 0; while (v > 0) { t += 1; v--; } return t; }\nint g(int i) { return d(i); }\nint h(int j) { return fib(j); }\n";

#[test]
fn a_function_the_walk_flags_for_deferred_tail_recursion_elimination_is_told_changed() {
    if !tools::needs("x86_32-wat") {
        return;
    }
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("checkmodules-walk-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("f.c"), SOURCE).unwrap();
    let run = tools::cc("x86_32-wat")
        .env("LLRM_CHECK_MODULES", "1")
        .args(["-O2", "-w", "-c", "-o"])
        .arg(dir.join("f.o"))
        .arg(dir.join("f.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
}
