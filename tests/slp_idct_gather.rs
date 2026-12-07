//! jpeg_single's IDCT stayed scalar at m64 -O3 (0 `mulps`; the pin runs 101):
//! the SLP tree of eight float multiply-adds needs a gather of eight lanes,
//! two registers, and the target priced a shuffle of one register only
//! ("Gather x8: not priced"), so the tree was dropped. The pin's costs of a
//! shuffle by register and of the 8 and 16-bit lanes and masks of the other
//! trees (d1106deb71cc) vectorize it.

use std::path::Path;
use std::process::Command;

#[test]
fn the_idct_of_jpeg_single_is_vectorized_at_o3() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let scratch = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_llrm-cc"))
        .current_dir(scratch.path())
        .env("LLRM_CC_TARGET", "x86_64-linux")
        .args(["-m64", "-O3", "-S", "-o", "a.s", "-I"])
        .arg(root.join("bench"))
        .arg("-idirafter")
        .arg(root.join("runtime/shared/posix"))
        .arg(root.join("bench/jpeg_single/jpeg_single.c"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let listing = std::fs::read_to_string(scratch.path().join("a.s")).unwrap();
    let packed = listing.matches("mulps").count();
    assert!(packed >= 10, "the IDCT stayed scalar: {packed} mulps");
}
