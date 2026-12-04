//! A linear recursion called from another function is not peeled into it
//! (REC-9 retired): the pin refuses a recursive callee, and REC-1's copies are
//! all arm64 makes.

use llrm_arm64::driver::{self, Level};
use llrm_arm64::machine::Platform;

fn body(
    level: Level,
    name: &str,
) -> String {
    let asm = driver::assembly(include_str!("data/linear_recursion_peel.ll"), Platform::Linux, level).expect("lowers");
    let mut lines = asm.lines().skip_while(|line| *line != format!("{name}:"));
    let first = lines.next().expect("the function is there");
    let rest = lines.take_while(|line| line.starts_with('\t') || line.starts_with(".L"));
    std::iter::once(first).chain(rest).collect::<Vec<_>>().join("\n")
}

/// `reach` calls itself from one place and `unreached` calls it. With REC-9
/// (gcc's peel of a linear recursion, arm64 only) `unreached` kept its one call
/// and no copy; without it REC-1's copy of `reach` is made, as at m32 and m64
/// (QB module.c -O2: `modu_unreached` 308 B with REC-9, 356 B without; the
/// row's recpow 67,475 -> 42,666 instructions did not reproduce).
#[test]
fn a_linear_recursion_gets_rec_1_copies_not_a_peel_at_o2() {
    let text = body(Level::O2, "unreached");
    let lines = text.lines().count();
    assert!(lines > 60, "{lines} lines, no copy of reach in its caller: {text}");
}
