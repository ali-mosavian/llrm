//! x86-32 -Os: a select with even odds, expanded to a branch (the i486 has no
//! `cmov`), falls through to the arm of the false value, as
//! `EmitLoweredSelect`'s `copy0MBB` does. x_collatz had the true arm (`shr`)
//! fall through: the hot even step paid `jne` + `jmp` and the odd one a taken
//! `jne`, 4,833 clk over the pin's layout on a 168,668-clk run. The test reads
//! the symptom, not the block order: the even step reaches the loop's next
//! conditional branch without an unconditional `jmp` (2026-11-30 the loop is
//! rotated, `shr` sits above the header and the layout runs 2,988,656 clk and
//! 28 B against the pin's 3,562,992 clk and 33 B, i486 model, n < 4000).
//! Needs the Open Watcom tree (tools/ow-fetch.sh) and `LLRM_LLC`.

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

const SOURCE: &str = "unsigned long f(int n)\n{\n    unsigned long x = n, steps = 0;\n    while (x != 1) { x = (x & 1) ? 3 * x + 1 : x >> 1; ++steps; }\n    return steps;\n}\n";

#[test]
fn a_select_of_even_odds_falls_through_to_the_arm_of_the_false_value() {
    if !tools::needs("x86_32-wat") {
        return;
    }
    let llc = tools::llc();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("select-arm-order-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("d.c"), SOURCE).unwrap();
    let run = tools::cc("x86_32-wat")
        .env("LLRM_LLC", llc)
        .args(["-Os", "-w", "-S", "-march=i486", "-o"])
        .arg(dir.join("d.s"))
        .arg(dir.join("d.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(dir.join("d.s")).unwrap();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    assert!(lines.iter().any(|line| line.starts_with("lea")), "the odd step:\n{text}");
    assert!(even_step_pays_no_jump(&lines), "the even step (shr) pays an unconditional jmp:\n{text}");
}

/// Whether the first jump after the even step (`shr`) is conditional.
fn even_step_pays_no_jump(lines: &[&str]) -> bool {
    let shr = lines.iter().position(|line| line.starts_with("shr")).expect("the even step");
    lines[shr..].iter().find(|line| line.starts_with('j')).is_some_and(|jump| !jump.starts_with("jmp"))
}

/// The layout the symptom came from: `shr` then `jmp` to the join.
#[test]
fn a_listing_whose_even_step_jumps_is_seen() {
    let bad = ["test al, 1", "jne L1", "shr eax, 1", "jmp L2", "L1:", "lea eax, [eax+eax*2+1]", "L2:", "inc ecx"];
    assert!(!even_step_pays_no_jump(&bad));
    let good = [
        "test al, 1",
        "je L1",
        "lea eax, [eax+eax*2+1]",
        "jmp L2",
        "L1:",
        "shr eax, 1",
        "L2:",
        "inc ecx",
        "cmp eax, 1",
        "jne L0",
    ];
    assert!(even_step_pays_no_jump(&good));
}
