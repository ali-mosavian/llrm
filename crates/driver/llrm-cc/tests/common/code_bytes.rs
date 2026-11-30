//! The code bytes of an object: its `.text*` sections in `size -A`. `size`'s
//! first column adds `.rodata`, so a constant table in the translation unit
//! counted as code (a 17.6 KB table made 3539 B of code read 21895).

use std::path::Path;
use std::process::Command;

pub fn code_bytes(object: &Path) -> u32 {
    let sizes = Command::new("size").arg("-A").arg(object).output().unwrap();
    String::from_utf8_lossy(&sizes.stdout)
        .lines()
        .filter(|line| line.starts_with(".text"))
        .filter_map(|line| line.split_whitespace().nth(1)?.parse::<u32>().ok())
        .sum()
}
