//! `word` costs 150 at both of its calls, a loop each. A -O2 bar of 150 left
//! it a call (QB indent.c -O2 and 39 more modules smaller by 23,068 B, at
//! more executed instructions than the pin's bar). Needs `LLRM_PIN_CLANG` and
//! `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_callee_costing_150_is_inlined_at_o2_at_m64() {
    let llc = tools::llc();
    let dir = scratch::dir("inline-o2-bar");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/inline_o2_bar.c");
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
    assert!(asm.contains("then proc"), "premise: then is emitted");
    assert!(!asm.contains("call word"), "word was left a call:\n{asm}");
}
