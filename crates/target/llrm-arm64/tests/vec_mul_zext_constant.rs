//! `isBinExtWideningInstruction`'s third form: a `mul` of a `zext` and a value
//! whose known bits fit half the lane is `umull`, the extension free.

/// jpeg_fixed `convert` and `l[x] = min(a[x] * 3 + b[x], 255)` on bytes: the
/// port priced the `zext` of a `mul` by a constant as unpriceable, so no vector
/// factor was taken and the loop stayed scalar (+14.9% instructions on
/// jpeg_fixed -O2 against the pin, which vectorizes at VF 16).
#[test]
fn a_byte_times_a_constant_is_vectorized() {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(&input, include_str!("data/clamped_byte_sum.ll")).unwrap();
    let said = std::process::Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", "-O3", "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    let asm = std::fs::read_to_string(&output).unwrap();
    assert!(asm.contains(".16b") || asm.contains(".8h"), "scalar loop:\n{asm}");
}
