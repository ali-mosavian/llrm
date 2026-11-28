//! x86-32 -Os: a 2% clock cap kept `x_switch_ranges`'s lookup table, 35 B
//! larger than the compares, for 11% fewer clocks (115,143 against 127,846).
//! At -Os bytes decide and clocks only break a tie (ruling of 2026-11-28).
//! Needs `LLRM_LLC`.

use std::path::Path;
use std::process::Command;

fn asm_at_os(source: &str) -> String {
    let llc = std::env::var_os("LLRM_LLC").expect("LLRM_LLC is not set: this test needs it and does not skip");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("os-clock-cap-{}-{source}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let asm = dir.join("a.s");
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_32-linux")
        .env("LLRM_LLC", llc)
        .args(["-Os", "-w", "-S", "-o"])
        .arg(&asm)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c").join(source))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(&asm).unwrap()
}

#[test]
fn a_switch_whose_compares_are_smaller_loses_its_lookup_table_whatever_the_clocks() {
    let text = asm_at_os("os_switch_ranges.c");
    assert!(!text.contains("switch$table"), "the switch kept its larger lookup table:\n{text}");
}
