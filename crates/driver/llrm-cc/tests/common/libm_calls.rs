//! The routine a builtin of the C library compiles to a call of: the listing
//! of a source, and the listing of the same source with the builtins off
//! (`-fno-builtin`), which spells the routines as the target spells a C symbol.
#![allow(dead_code, reason = "each test file includes this module; not all use every helper")]

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use super::{scratch, tools};

/// Every target, with its flags.
pub const TARGETS: [(&str, &[&str]); 7] = [
    ("x86_32-linux", &["-march=i486", "-mabi=sysv"]),
    ("x86_64-linux", &[]),
    ("m68k-68000", &[]),
    ("6502-cc65", &[]),
    ("z80-sdcc", &[]),
    ("x86_16-dos", &[]),
    ("arm64-linux", &[]),
];

/// `source` compiled to assembly at -O2 without math-errno, plus `extra`.
pub fn listing_of(
    target: &str,
    flags: &[&str],
    extra: &[&str],
    source: &str,
) -> String {
    let mut hash = DefaultHasher::new();
    (source, flags, extra).hash(&mut hash);
    let dir = scratch::dir(&format!("libm-calls-{target}-{:x}", hash.finish()));
    std::fs::write(dir.join("f.c"), source).unwrap();
    let out = dir.join("f.s");
    let run = tools::cc(target)
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-fno-math-errno", "-w", "-S", "-o"])
        .arg(&out)
        .args(flags)
        .args(extra)
        .arg(dir.join("f.c"))
        .output()
        .expect("llrm-cc runs");
    assert!(run.status.success(), "{target}: {}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(out).unwrap()
}

/// The same functions as calls of the C routine (`-fno-builtin` keeps them
/// calls), declared by `declarations`.
pub fn reference(
    target: &str,
    flags: &[&str],
    source: &str,
    declarations: &str,
) -> String {
    let source = source.replace("__builtin_", "");
    listing_of(target, flags, &["-fno-builtin"], &format!("{declarations}\n{source}"))
}

/// The names `text` calls or jumps to that contain `routine`, in order.
pub fn called<'a>(
    text: &'a str,
    routine: &str,
) -> Vec<&'a str> {
    text.lines()
        .filter_map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let (op, rest) = words.split_first()?;
            ["call", "jmp", "jp", "jsr", "jbsr", "bl", "b", "bra", "jra"].contains(op).then(|| rest.last().copied())?
        })
        .filter(|name| name.contains(routine))
        .collect()
}

/// The instructions of a listing: its lines that are not a directive, a label
/// or a comment.
#[allow(dead_code, reason = "each test file includes this module; not all count instructions")]
pub fn instruction_count(text: &str) -> usize {
    text.lines()
        .map(str::trim)
        .filter(|line| {
            !line.is_empty()
                && !line.ends_with(':')
                && !line.starts_with(['.', ';', '#', '@', '/'])
                && !line.contains(" proc")
                && !line.contains(" endp")
        })
        .count()
}
