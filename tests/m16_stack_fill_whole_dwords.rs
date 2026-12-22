//! A stack array cleared to its end is cleared in whole dwords, whichever
//! language declares it.

use std::process::Command;

mod common;

/// 102 bytes, as C, Nib and BASIC (three 22-byte descriptors, 66 bytes) state
/// them.
const C: &str = "void use(short *);
short f(void) { short a[51] = {0}; use(a); return a[1]; }
";
const NIB: &str = "fn sum(a: &[i16]) -> i32:
    let mut total: i32 = 0
    for x in a:
        total += i32(x)
    return total

fn f(at: i16) -> i32:
    let mut a: i16[51] = [0] * 51
    a[at] = at
    return sum(a)
";
const BASIC: &str = "DEFINT A-Z
DECLARE SUB f (n)
f 3
SUB f (n)
DIM a(7, 7), b(7, 7), c(7, 7)
a(n, 1) = n: b(1, n) = n: c(n, n) = n
PRINT a(n, 1) + b(1, n) + c(n, n)
END SUB
";

fn listing(output: std::process::Output) -> String {
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8(output.stdout).unwrap()
}

fn assert_whole_dwords(
    asm: &str,
    count: u32,
) {
    assert!(asm.contains(&format!("mov cx, {count}\n")) && asm.contains("rep stosd"), "{asm}");
    assert!(!asm.contains("stosw") && !asm.contains("stosb"), "{asm}");
}

/// bintree's `int t[903]` was 903 `stosw`: a length that is no whole number of
/// dwords took the word fill, twice the trips.
#[test]
fn a_c_array_is_cleared_by_stosd() {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("a.c"), C).unwrap();
    let output = common::cc::llrm_c()
        .current_dir(scratch.path())
        .args(["a.c", "-m16", "-march=i486", "-O2", "-S", "-o", "-"])
        .output()
        .unwrap();
    assert_whole_dwords(&listing(output), 26);
}

#[test]
fn a_nib_array_is_cleared_by_stosd() {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("a.nib"), NIB).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_llrm-nib"))
        .current_dir(scratch.path())
        .args(["a.nib", "--entry", "f", "-m16", "-march=i486", "-O2", "-S", "-o", "-"])
        .output()
        .unwrap();
    assert_whole_dwords(&listing(output), 26);
}

/// matmul's three descriptors, one fill, were 33 `stosw`.
#[test]
fn basic_array_descriptors_are_cleared_by_stosd() {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("a.bas"), BASIC).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_llrm-qb"))
        .current_dir(scratch.path())
        .args(["a.bas", "-march=i486", "-O2", "-S", "-o", "-"])
        .output()
        .unwrap();
    assert_whole_dwords(&listing(output), 17);
}
