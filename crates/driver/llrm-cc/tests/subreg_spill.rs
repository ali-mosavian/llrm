//! A byte written into a spilled dword's slot and read back as the dword waits
//! for the store to leave the store buffer: a third of known_loads_walks'
//! cycles (m32 -O1 to -O3). The pin never folds a def of part of a register
//! into its slot (X86InstrInfo.cpp#L7969).

use std::collections::BTreeSet;

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// The dword loads of a slot the last store to which, in the same straight
/// line, was a byte's.
fn stalled_loads(text: &str) -> Vec<&str> {
    let mut bytes = BTreeSet::new();
    let mut stalled = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.ends_with(':') {
            bytes.clear();
        }
        let Some((dest, source)) = line.strip_prefix("mov ").and_then(|operands| operands.split_once(", ")) else {
            continue;
        };
        if let Some(slot) = dest.strip_prefix("byte ptr ") {
            bytes.insert(slot);
        } else if let Some(slot) = dest.strip_prefix("dword ptr ") {
            bytes.remove(slot);
        } else if source.strip_prefix("dword ptr ").is_some_and(|slot| bytes.contains(slot)) {
            stalled.push(line);
        }
    }
    stalled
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
        assert!(text.contains(", dword ptr [esp"), "premise: a dword is spilled at {level}");
        assert_eq!(stalled_loads(&text), [""; 0], "{level}: a dword load right after a byte store of its slot");
    }
}
