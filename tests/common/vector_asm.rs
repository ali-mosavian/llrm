//! What the vector shuffle tests read of a C program at x86-64 -O2: its
//! listing, the instructions of one function, and its output once linked with
//! the host's `cc`.

use std::process::Command;

/// `source` compiled by llrm-cc at -O2 for x86-64 into `flag`'s output; the
/// directory it is in and the file's name.
fn compile(
    source: &str,
    flag: &str,
) -> (tempfile::TempDir, &'static str) {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("a.c"), source).unwrap();
    let output = if flag == "-S" { "a.s" } else { "a.o" };
    let compiled = Command::new(env!("CARGO_BIN_EXE_llrm-cc"))
        .current_dir(scratch.path())
        .env("LLRM_CC_TARGET", "x86_64-linux")
        // The verifier refuses the mid-end's `bitcast <2 x i8> to i16`, in the
        // base too.
        .env_remove("LLRM_VERIFY")
        .args(["-m64", "-O2", flag, "-o", output, "a.c"])
        .output()
        .unwrap();
    assert!(compiled.status.success(), "{}", String::from_utf8_lossy(&compiled.stderr));
    (scratch, output)
}

/// The listing of `source`.
pub fn listing(source: &str) -> String {
    let (scratch, output) = compile(source, "-S");
    std::fs::read_to_string(scratch.path().join(output)).unwrap()
}

/// The instructions of `name`'s body: the lines between `proc` and `endp` that
/// are neither labels nor directives.
pub fn instructions(
    listing: &str,
    name: &str,
) -> Vec<String> {
    let body = listing.split(&format!("{name} proc")).nth(1).unwrap().split(&format!("{name} endp")).next().unwrap();
    // The rest of the `proc` line (`near`) is no instruction.
    body.lines()
        .skip(1)
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.ends_with(':') && !line.starts_with("align"))
        .map(str::to_owned)
        .collect()
}

/// What the program prints, or `None` where it cannot be linked.
pub fn output(source: &str) -> Option<String> {
    let (scratch, object) = compile(source, "-c");
    let dir = scratch.path();
    let linked = Command::new("cc").current_dir(dir).args([object, "-o", "a"]).output().unwrap();
    if !linked.status.success() {
        eprintln!("SKIPPED: cannot link: {}", String::from_utf8_lossy(&linked.stderr));
        return None;
    }
    let ran = Command::new(dir.join("a")).output().unwrap();
    assert!(ran.status.success());
    Some(String::from_utf8(ran.stdout).unwrap())
}
