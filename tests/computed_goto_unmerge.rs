//! computed_goto x86_64 -Os: each dispatch handler kept the old `pc` beside
//! `pc + 4` (`mov %rsi,%r8; add $4,%rsi`), 62 instructions in `run` and .text
//! 320 B against the pin's 298, because the handlers' `gep %pc, 8` kept `%pc`
//! live across the `indirectbr`. CodeGenPrepare's
//! `tryUnmergingGEPsAcrossIndirectBr` reads them through `pc + 4`.

#[test]
fn a_computed_goto_handler_does_not_keep_the_old_pc_beside_the_new_one() {
    let fixture = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/check/mir/computed_goto_x86_64_os.ll");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_llrm-llc"))
        .args(["-Os", "-S", "-o", "-", fixture])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let text = String::from_utf8(output.stdout).unwrap();
    let run: Vec<&str> = text
        .lines()
        .skip_while(|line| !line.starts_with("run proc"))
        .take_while(|line| !line.starts_with("run endp"))
        .filter(|line| line.starts_with("    "))
        .collect();
    assert!(!run.is_empty(), "{text}");
    assert!(run.len() <= 57, "{} instructions in run:\n{}", run.len(), run.join("\n"));
}
