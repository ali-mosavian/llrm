//! SD443's second IPSCCP replaced the arguments of `lrN` (whose address
//! `check_locals` took before inlining) by `@check_locals.y` and `@src`; the
//! pin's one IPSCCP leaves them, and the copy loops stay word-wise there
//! (`memory_expansion` -O2 wasm32: +248 B). Needs `LLRM_CLANG_WASM`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_function_called_with_constants_after_inlining_keeps_its_parameters_on_wasm() {
    let Some(clang) = tools::require("LLRM_CLANG_WASM") else { return };
    let dir = scratch::dir("wasm-ipsccp");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/second_ipsccp.c");
    let run = tools::cc("wasm32")
        .env("LLRM_CLANG_WASM", clang)
        .env("LLRM_WASM_IR", "1")
        .args(["-O2", "-w", "-c", "-o"])
        .arg(dir.join("d.o"))
        .arg(source)
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let ir = String::from_utf8_lossy(&run.stderr);
    assert!(ir.lines().any(|line| line.starts_with("define internal") && line.contains("@lr1(ptr")), "{ir}");
}
