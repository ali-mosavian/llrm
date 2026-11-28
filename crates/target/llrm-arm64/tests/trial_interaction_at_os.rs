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
/// and kept so when added to the others' code, where two pay: 2,117
/// instructions against 2,114 for the trials decided one after another.
#[test]
fn the_inlined_groups_are_chosen_on_the_others_code_at_os() {
    let count = instructions_at_os(include_str!("data/qb_refs_os.ll"));
    assert!((1500..=2114).contains(&count), "{count} instructions: the inline groups were chosen against the base");
}
