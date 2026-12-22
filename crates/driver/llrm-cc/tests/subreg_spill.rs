//! A byte written into a spilled dword's slot and read back as the dword waits
//! for the store to leave the store buffer: a third of known_loads_walks'
//! cycles (m32 -O1 to -O3). The pin never folds a def of part of a register
//! into its slot (X86InstrInfo.cpp#L7969).

use std::collections::BTreeSet;

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// The slots `[esp + n]` a `width` move writes (`written`) or reads.
fn slots(
    text: &str,
    width: &str,
    written: bool,
) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| line.trim().strip_prefix("mov "))
        .filter_map(|operands| operands.split_once(", "))
        .map(|(dest, source)| if written { dest } else { source })
        .filter_map(|place| place.strip_prefix(width)?.strip_prefix(" ptr [esp"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn a_spilled_dword_is_not_written_by_the_byte() {
    let source = tools::root().join("tests/run/c/known_loads_walks.c");
    let dir = scratch::dir("subreg-spill");
    std::fs::create_dir_all(&dir).unwrap();
    for level in ["-O1", "-O2", "-O3"] {
        let run = tools::cc("x86_32-linux")
            .env("LLRM_LLC", tools::llc())
            .args([level, "-w", "-S", "-march=i486", "-o"])
            .arg(dir.join("p.s"))
            .arg(&source)
            .output()
            .unwrap();
        assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
        let text = std::fs::read_to_string(dir.join("p.s")).unwrap();
        let (bytes, dwords) = (slots(&text, "byte", true), slots(&text, "dword", false));
        assert!(!dwords.is_empty(), "premise: a dword is spilled at {level}");
        let both: Vec<_> = bytes.intersection(&dwords).collect();
        assert!(both.is_empty(), "{level}: written as a byte, read as a dword: {both:?}");
    }
}
