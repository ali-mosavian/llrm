//! x86-32 -Os: a 2% clock cap kept `x_switch_ranges`'s lookup table, 35 B
//! larger than the compares, for 11% fewer clocks (115,143 against 127,846).
//! At -Os bytes decide and clocks only break a tie (ruling of 2026-11-28).
//! Needs `LLRM_LLC`.

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn asm_at_os(source: &str) -> String {
    let llc = tools::llc();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("os-clock-cap-{}-{source}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let asm = dir.join("a.s");
    let run = tools::cc("x86_32-linux")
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

/// x86-32 -Os: a jump table is built only where its slots and dispatch cost no
/// more bytes than the compares it replaces. The pin's 40% density built one
/// for four dense cases (33 B against 28 B of compares).
#[test]
fn a_jump_table_is_built_only_where_it_is_smaller_than_its_compares() {
    let text = asm_at_os("m32_os_jump_table_bytes.c");
    let in_function = |name: &str| {
        let start = text.find(&format!("{name} proc near")).unwrap_or_else(|| panic!("no {name}:\n{text}"));
        let rest = &text[start..];
        rest[..rest.find("endp").unwrap_or(rest.len())].to_string()
    };
    assert!(!in_function("four").contains("jmp dword ptr $J"), "four dense cases kept a table:\n{text}");
    assert!(in_function("twenty").contains("jmp dword ptr $J"), "twenty dense cases lost their table:\n{text}");
}
