//! The code bytes of an object: its `.text*` sections in `size -A`. `size`'s
//! first column adds `.rodata`, so a constant table in the translation unit
//! counted as code (a 17.6 KB table made 3539 B of code read 21895).

// Each test binary uses a part.
#![allow(dead_code)]

use std::path::Path;
use std::process::Command;

/// The name and bytes of each section of an object, from `size -A`.
pub fn sections(object: &Path) -> Vec<(String, u32)> {
    let sizes = Command::new("size").arg("-A").arg(object).output().unwrap();
    String::from_utf8_lossy(&sizes.stdout)
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            Some((words.next()?.to_owned(), words.next()?.parse().ok()?))
        })
        .collect()
}

pub fn code_bytes(object: &Path) -> u32 {
    summed(object, &[".text"])
}

/// `.text*`, `.rodata*` and `.data*`.
pub fn allocated_bytes(object: &Path) -> u32 {
    summed(object, &[".text", ".rodata", ".data"])
}

fn summed(
    object: &Path,
    prefixes: &[&str],
) -> u32 {
    sections(object)
        .iter()
        .filter(|(name, _)| prefixes.iter().any(|prefix| name.starts_with(prefix)))
        .map(|(_, bytes)| bytes)
        .sum()
}
