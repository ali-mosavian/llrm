//! -Os trials built against the base alone miss one that saves only on
//! another's code. A QB module: the loop calls kept save nothing alone and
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

/// A QB module, `ref_arrayfield` only declared: of seven refused calls' sites
/// four are kept against the base and one on the others' code; adding the four
/// to that code gives 8,480 B for 8,428 B. The whole module stopped telling the
/// two apart (#11369).
///
/// The pin's trial defaults (caller limit 300, whole list) take 52 B more on
/// this module (QB -Os in all is 428 B smaller): 8,404 B at 3a497aa11b and
/// 8,408 B at the tip (#11606 added 4 B) without them; 8,456 B and 8,460 B
/// with them.
///
/// 8 B of the bound are `place`: since `biasPhysReg` reads fixed-register
/// copies (#11446) the call's result is copied out before the stores through it
/// and takes a third saved register, 28 instructions as the pin's llc makes.
#[test]
fn the_inlined_groups_are_chosen_on_the_others_code_at_os() {
    // Bytes decide at -Os, and every instruction is 4 B.
    let bytes = instructions_at_os(include_str!("data/qb_refs_os.ll")) * 4;
    assert!(bytes <= 8460, "{bytes} B: the inline groups were chosen against the base");
}
