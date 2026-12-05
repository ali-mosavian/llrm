//! m32 -Os splits no parameter for shrink-wrap (DEVIATE SPLIT-PARAMS is for
//! speed): split, QB m32 Os was +128 B and vsgcc +65 B with more
//! instructions. This file: 242 B, 243 split. Needs `LLRM_LLC`.

#[path = "common/code_bytes.rs"]
mod code_bytes;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

#[test]
fn a_parameter_is_not_split_at_os() {
    let llc = tools::llc();
    let dir = scratch::dir("no-param-split");
    let object = dir.join("a.o");
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", llc)
        .args(["-march=i486", "-Os", "-w", "-c", "-o"])
        .arg(&object)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/m32_os_two_sites_neither_folds.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let bytes = code_bytes::allocated_bytes(&object);
    assert!(bytes <= 242, "{bytes} B; 242 unsplit");
}
