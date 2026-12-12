//! `switch_peeled_table`-shaped: `pick` costs more than 112 and less than the
//! pin's 225. A -O1 bar of 112 left it a call in `main` (QB O1 +38,923 B is
//! what the pin's bar costs; the 112 override cost instructions against the
//! pin, which x86 O1 judges). Needs `LLRM_PIN_CLANG` and `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_callee_between_112_and_225_is_inlined_at_o1_at_m64() {
    let llc = tools::llc();
    let dir = scratch::dir("inline-o1-bar");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/inline_o1_bar.c");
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
    let main = asm
        .split("main proc")
        .nth(1)
        .and_then(|rest| rest.split("main endp").next())
        .expect("premise: main is emitted");
    assert!(!main.contains("call pick"), "pick was left a call in main:\n{main}");
}
