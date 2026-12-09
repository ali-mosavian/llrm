//! Darwin's stack arguments for vectors and arrays, as the pin places them
//! (`CC_AArch64_DarwinPCS`, `CC_AArch64_Custom_Block`): a 64-bit vector at 8, a
//! 128-bit one at 16, an array block packed at its members' size. The expected
//! offsets are the pin llc's for `data/darwin_vector_stack.ll`.

use std::process::Command;

fn assembly() -> String {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("g.s");
    let done = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args([
            "-O1",
            "-S",
            "-o",
            out.to_str().unwrap(),
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/darwin_vector_stack.ll"),
        ])
        .output()
        .expect("the driver runs");
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    std::fs::read_to_string(out).unwrap()
}

/// The `[sp...]` operands of one function, in order.
fn stack_operands(
    asm: &str,
    function: &str,
) -> Vec<String> {
    let body = asm.split(&format!("{function}:")).nth(1).and_then(|rest| rest.split("\tret").next()).unwrap_or("");
    body.split("[sp").skip(1).map(|rest| format!("[sp{}", rest.split(']').next().unwrap())).map(|op| op + "]").collect()
}

/// A vector argument past the registers and an array block that did not fit
/// were refused on Darwin, an unchecked guess; the pin accepts both.
#[test]
fn vectors_and_blocks_on_darwins_stack_are_placed_as_the_pin_does() {
    let asm = assembly();
    let mut g = stack_operands(&asm, "_g");
    g.sort();
    assert_eq!(g, ["[sp #16]", "[sp #32]", "[sp]"].map(|s| s.replace("[sp #", "[sp, #")), "{asm}");
    let f = stack_operands(&asm, "_f");
    assert_eq!(f, ["[sp, #12]"], "{asm}");
}
