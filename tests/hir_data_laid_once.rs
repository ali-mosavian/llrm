//! A frontend's module has its data laid out again by the driver, which kept
//! everything assembly put from the first pool constant on as the pool. At
//! -Os the pool goes ahead of narrower variables, so each one after it was
//! stored twice (jpeg_single/nib -Os: +16,196 B, its zero arrays in `_DATA`).

use std::process::Command;

const SOURCE: &str = "@extern(\"c\")\nfn report(x: i32) -> i32\n\nvar table: u8[4] = [1, 2, 3, 4]\nvar count: i16 = 0\n\n\
    fn main() -> i32:\n    unsafe:\n        let mut f: f32 = f32(report(0))\n        f = f * 1.37\n        count = i16(f)\n        \
    return report(i32(count) + i32(table[count & 3]))\n";

#[test]
fn test_at_os_each_datum_of_a_frontends_module_is_laid_down_once() {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("m.nib"), SOURCE).unwrap();
    let made = Command::new(env!("CARGO_BIN_EXE_llrm-nib"))
        .current_dir(scratch.path())
        .args(["-Os", "-S", "-o", "m.s", "m.nib"])
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let text = std::fs::read_to_string(scratch.path().join("m.s")).unwrap();
    let labels: Vec<&str> = text.lines().filter(|line| line.ends_with(" label byte")).collect();
    assert!(labels.iter().any(|one| one.starts_with("$K")), "no pool constant: {text}");
    let mut unique = labels.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(labels.len(), unique.len(), "a datum laid down twice: {text}");
}
