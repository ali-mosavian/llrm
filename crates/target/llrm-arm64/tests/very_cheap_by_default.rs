//! DEVIATE VECT-VERY-CHEAP-O2-ARM64: -O2 plans no loop that would end in a
//! scalar epilogue unless a flag says otherwise; -O3 keeps the pin's model.

fn asm(flags: &[&str]) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(&input, include_str!("data/very_cheap_sum.ll")).unwrap();
    let said = std::process::Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S"])
        .args(flags)
        .arg("-o")
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    std::fs::read_to_string(&output).unwrap()
}

/// QuickrBasic a64 -O2 (table.c `tabl_moved`, 2116 B against gcc's 728): the
/// sum over `n` entries was vectorized with a 16-wide main loop, a 4-wide one
/// and a scalar tail by default, ~110 instructions a copy.
#[test]
fn an_o2_sum_of_an_unknown_count_is_scalar_by_default() {
    assert!(!asm(&["-O2"]).contains("addv"));
}

#[test]
fn an_o3_sum_of_an_unknown_count_is_still_vectorized() {
    assert!(asm(&["-O3"]).contains("addv"));
}
