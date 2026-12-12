//! `scan` is private and called twice from `load`. The first call is inlined;
//! the second is then its last use, which the pin prices after the first
//! splice (LastCallToStaticBonus), so `scan` goes. Both were priced with the
//! count from before the first splice: the second missed the bonus (cost 220,
//! threshold 150) and `scan` stayed out of line (QB helpdoc.c -O2: 1792 B
//! against the pin's 1745). Needs `LLRM_PIN_CLANG` and `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn the_second_of_two_calls_of_a_private_function_is_its_last_call() {
    let llc = tools::llc();
    let dir = scratch::dir("inline-last-call");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/inline_last_call.c");
    let out = dir.join("a.s");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", llc)
        .args(["-O2", "-w", "-S", "-o"])
        .arg(&out)
        .arg(source)
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let asm = std::fs::read_to_string(out).unwrap();
    assert!(asm.contains("load proc"), "premise: load is emitted");
    assert!(!asm.contains("scan proc"), "scan was left out of line:\n{asm}");
}
