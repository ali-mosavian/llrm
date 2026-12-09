//! `selects_odd_sized_integers` is on: SROA cuts a 6-byte slice as an `i48`,
//! as the pin does.

/// QuickrBasic a64 -O2 (string.c `strg_text`, an inlined 6-byte `Desc` copy):
/// the `alloca i64` stayed, so every call stored the descriptor to the stack
/// as well (+4 instructions per call, strings.bas +1.07% against the pin).
#[test]
fn a_six_byte_copy_through_a_local_leaves_no_stack_slot() {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(&input, include_str!("data/odd_slice_roundtrip.ll")).unwrap();
    let said = std::process::Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", "-O2", "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    let asm = std::fs::read_to_string(&output).unwrap();
    assert!(!asm.contains("sp"), "{asm}");
}
