//! -Os trials built against the base alone miss one that saves only on
//! another's code. QB inspect.c: the loop calls kept save nothing alone and
//! 144 B once the hinted and negative-cost calls are kept; combining only the
//! trials that paid alone left 876 instructions, against 845 for the trials
//! decided one after another.

fn instructions_at_os(ir: &str) -> usize {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(&input, ir).unwrap();
    let said = std::process::Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", "-Os", "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    let asm = std::fs::read_to_string(&output).unwrap();
    asm.lines().filter(|line| line.starts_with('\t') && !line.starts_with("\t.")).count()
}

#[test]
fn a_trial_that_saves_only_on_the_others_code_is_kept_at_os() {
    let count = instructions_at_os(include_str!("data/qb_inspect_os.ll"));
    assert!((500..=845).contains(&count), "{count} instructions: the loop calls were not tried on the others' code");
}

/// QB refs.c: the refused calls' groups were chosen against the base (four)
/// and kept so when added to the others' code, where two pay: 8,632 B
/// against 8,468 B for the trials decided one after another.
#[test]
fn the_inlined_groups_are_chosen_on_the_others_code_at_os() {
    let count = instructions_at_os(include_str!("data/qb_refs_os.ll"));
    // Bytes decide at -Os, and every instruction is 4 B: the groups chosen on
    // the others' code are 8468 B (row ARM64-QB-REFS-OS; the parent's 8444),
    // those chosen against the base 8632.
    let bytes = count * 4;
    assert!(bytes <= 8468, "{bytes} B: the inline groups were chosen against the base");
}
