//! The x86_32-linux link row named `-lm` with no `--as-needed`: every program
//! it linked loaded libm, about 32,000 instructions of dynamic-loader work that
//! a plain `clang -m32` link of the same program does not pay (recdeep: 221,614
//! against 203,364 instructions:u, with a smaller hot loop). A program that
//! calls libm still links without a user `-lm`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

/// `source` linked by the row, the shared libraries the program needs, and the
/// program's exit code.
fn linked(
    name: &str,
    source: &str,
) -> (Vec<String>, Option<i32>) {
    let dir = scratch::dir(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (c, exe) = (dir.join("a.c"), dir.join("a.out"));
    std::fs::write(&c, source).unwrap();
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-o"])
        .arg(&exe)
        .arg(&c)
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let dynamic = Command::new("readelf").arg("-d").arg(&exe).output().unwrap();
    let needed = String::from_utf8_lossy(&dynamic.stdout)
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .map(|line| line.split('[').nth(1).unwrap().trim_end_matches(']').to_owned())
        .collect();
    (needed, Command::new(&exe).status().unwrap().code())
}

#[test]
fn a_program_with_no_math_call_does_not_load_libm() {
    let (needed, code) = linked("x86-32-link-nomath", "int main(void) { return 0; }\n");
    assert_eq!(code, Some(0));
    assert!(!needed.iter().any(|lib| lib.starts_with("libm")), "libm loaded for a program that calls none: {needed:?}");
}

#[test]
fn a_program_that_calls_libm_still_links_and_runs() {
    let source = "#include <math.h>\nvolatile double x = 4.0;\nint main(void) { return sqrt(x) == 2.0 && sin(x) < 0.0 ? 0 : 1; }\n";
    let (needed, code) = linked("x86-32-link-math", source);
    assert!(needed.iter().any(|lib| lib.starts_with("libm")), "a libm call needs libm: {needed:?}");
    assert_eq!(code, Some(0));
}
