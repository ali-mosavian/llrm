//! clang writes a vector ternary `x >= c ? c : x` as `select (icmp slt (sext
//! (fcmp ...)), 0)`; the pin's InstSimplify folds the sign test of the
//! extension to the compare, so the select takes a `<4 x i1>`. Ours folded only
//! the scalar form, and the vector kept the `sext` and a `pcmpgtd` sign test.
//! The checksum is the pin's clang at -O2 (d1106deb71cc, `clang -O2 a.c &&
//! ./a.out`).

use std::process::Command;

const SOURCE: &str = include_str!("vector_ternary_select.c");

fn compile(flag: &str) -> (tempfile::TempDir, std::process::Output) {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("a.c"), SOURCE).unwrap();
    let compiled = Command::new(env!("CARGO_BIN_EXE_llrm-cc"))
        .current_dir(scratch.path())
        .env("LLRM_CC_TARGET", "x86_64-linux")
        .args(["-m64", "-O2", flag, "-o", if flag == "-S" { "a.s" } else { "a.o" }, "a.c"])
        .output()
        .unwrap();
    assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
    (scratch, compiled)
}

#[test]
fn a_vector_ternary_selects_by_the_compare_not_by_its_sign_extension() {
    let (scratch, _) = compile("-S");
    let listing = std::fs::read_to_string(scratch.path().join("a.s")).unwrap();
    let body = listing.split("clamp proc").nth(1).unwrap().split("clamp endp").next().unwrap();
    assert!(!body.contains("pcmpgtd"), "a sign test of the compare mask is left:\n{body}");
}

#[test]
fn a_vector_ternary_keeps_the_pins_nan_and_zero_results() {
    let (scratch, _) = compile("-c");
    let dir = scratch.path();
    let linked = Command::new("cc").current_dir(dir).args(["a.o", "-o", "a", "-lm"]).output().unwrap();
    if !linked.status.success() {
        eprintln!("SKIPPED: cannot link: {}", String::from_utf8_lossy(&linked.stderr));
        return;
    }
    let ran = Command::new(dir.join("a")).output().unwrap();
    assert_eq!(String::from_utf8(ran.stdout).unwrap(), "10281188363226192139\n");
}
