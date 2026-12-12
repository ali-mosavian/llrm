//! x86-64: a call that forwards the caller's own `byval` parameter, at the same
//! stack offset and of the same size, is a sibling call (the pin's
//! `MatchingStackOffset`): `jmp`, no copy of the struct. A pair swapped, a
//! narrower pointee and a local copy stay calls. The program prints what gcc
//! prints. Needs `LLRM_LLC` and a host `cc` for the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

fn procedure<'a>(
    text: &'a str,
    name: &str,
) -> &'a str {
    let start = text.find(&format!("{name} proc")).unwrap_or_else(|| panic!("no {name}:\n{text}"));
    let end = text[start..].find(&format!("{name} endp")).unwrap() + start;
    &text[start..end]
}

fn build(
    level: &str,
    mode: &str,
    name: &str,
) -> std::path::PathBuf {
    let dir = scratch::dir(&format!("sibcall-byval{level}{name}"));
    let out = dir.join(name);
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-m64", "-fno-pic", level, "-w", mode, "-o"])
        .arg(&out)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/sibcall_byval.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
    out
}

#[test]
fn a_forwarded_byval_parameter_is_a_sibling_call_and_the_rest_are_not() {
    let expected =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/sibcall_byval.out")).unwrap();
    for level in ["-Os", "-O2"] {
        let text = std::fs::read_to_string(build(level, "-S", "a.s")).unwrap();
        for (name, jumps) in
            [("forward", true), ("same_pair", true), ("changed", true), ("swapped", false), ("local_copy", false)]
        {
            let body = procedure(&text, name);
            assert_eq!(body.contains("jmp"), jumps, "{level} {name}:\n{body}");
            assert_eq!(body.contains("call"), !jumps, "{level} {name}:\n{body}");
        }
        let object = build(level, "-c", "a.o");
        let exe = object.with_file_name("a.out");
        let link = Command::new("cc").args(["-static", "-no-pie", "-o"]).arg(&exe).arg(&object).output().unwrap();
        assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
        let out = Command::new(&exe).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{level}");
    }
}
