//! -O2 plans a loop that ends in a scalar epilogue, as the pin does. A
//! very-cheap policy (gcc's, no epilogue) left it scalar: loop_epilogue_sum
//! -O2 347,038 instructions against 284,087 vectorized (pin 295,026),
//! loop_countdown_sum 785,350 against 591,088, memfuncs_runtime -16.6%.

fn asm(level: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(&input, include_str!("data/very_cheap_sum.ll")).unwrap();
    let said = std::process::Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", level, "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    std::fs::read_to_string(&output).unwrap()
}

#[test]
fn an_o2_sum_of_an_unknown_count_is_vectorized() {
    assert!(asm("-O2").contains("addv"));
}

#[test]
fn an_o3_sum_of_an_unknown_count_is_vectorized() {
    assert!(asm("-O3").contains("addv"));
}
