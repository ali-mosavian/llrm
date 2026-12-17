//! A SINGLE accumulated in a loop is read from the cell it is rounded through.
//!
//! BASIC rounds each assignment by a store and a reload; the accumulator then
//! stayed on the x87 stack, `fstp [c]; fld [c]` a trip and the `fxch` that
//! moved it (m16 -O2 nbody_single +36.2% instructions over unrounded code).
//! Homed, the trip adds the cell and stores it: `fadd [c]; fstp [c]`.

use std::process::Command;

// The trip count is unknown, so no target unrolls the loop away.
const SOURCE: &str = "DIM v(99) AS SINGLE, a AS SINGLE, x AS SINGLE\nx = 1.1\nn% = LEN(COMMAND$) + 9\n\
FOR i% = 0 TO n%: v(i%) = i% / 3!: NEXT\nFOR i% = 0 TO n%\n  a = a + v(i%) * x\nNEXT\nPRINT a\n";

fn listing(width: &str) -> String {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("a.bas"), SOURCE).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_llrm-qb"))
        .current_dir(scratch.path())
        .args(["a.bas", width, "-O2", "-S", "-o", "a.s"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    std::fs::read_to_string(scratch.path().join("a.s")).unwrap()
}

#[test]
fn a_rounded_accumulator_is_added_from_its_cell_and_not_reloaded() {
    for width in ["-m16", "-m32"] {
        let text = listing(width);
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        let homed = lines
            .windows(2)
            .find_map(
                |pair| {
                    let cell = pair[0].strip_prefix("fadd dword ptr ")?;
                    (pair[1] == format!("fstp dword ptr {cell}")).then_some(cell)
                },
            );
        let cell = homed.unwrap_or_else(|| panic!("{width}: no `fadd [c]; fstp [c]`:\n{text}"));
        let reloaded = lines
            .windows(2)
            .any(|pair| pair[0] == format!("fstp dword ptr {cell}") && pair[1] == format!("fld dword ptr {cell}"));
        assert!(!reloaded, "{width}: {cell} stored and loaded again:\n{text}");
    }
}
