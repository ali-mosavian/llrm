//! A copy the spiller turns into the definition it copies stays that
//! definition for the converter.

/// QuickrBasic `src/core/comp/suggest.c` at -O1 and -Os: the spiller made a
/// phi copy into `add x, y, z` in place of it, reading what splits had renamed
/// `y` and `z` to. The instruction kept the copy's number, so `from_lir` found
/// no definition of the function and greedy refused `sugg_find`; with the
/// linear-scan fallback gone the module did not compile (it was 17,256 B at
/// -O1). Reduced from suggest.c.
#[test]
fn a_copy_made_the_definition_it_copies_in_place_is_allocated_by_greedy() {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.o"));
    std::fs::write(&input, include_str!("data/remat_in_place_renamed_operands.ll")).unwrap();
    let said = std::process::Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-O1", "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&said.stderr);
    assert!(said.status.success() && stderr.is_empty(), "{stderr}");
    assert!(output.exists());
}
