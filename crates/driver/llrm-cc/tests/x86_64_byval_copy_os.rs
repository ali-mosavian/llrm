//! x86-64 -Os copies a 64-byte byval argument with `rep movs` (DEVIATE
//! BYVAL-COPY-OS): the byte price that makes a plain `-Os` copy `rep movs`
//! decides it too; the pin's byval copy is always inline (4 `movups` pairs,
//! 48 B of `pass` against gcc's 31). Speed levels keep the inline copy.
//! The program prints what gcc prints. Needs `LLRM_LLC` and a host `cc`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

fn build(
    level: &str,
    mode: &str,
    name: &str,
) -> std::path::PathBuf {
    let dir = scratch::dir(&format!("byval-copy{level}{name}"));
    let out = dir.join(name);
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-m64", "-fno-pic", level, "-w", mode, "-o"])
        .arg(&out)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/byval_copy_os.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
    out
}

#[test]
fn a_byval_argument_copy_is_rep_movs_at_os_and_inline_at_speed() {
    let expected =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/byval_copy_os.out")).unwrap();
    for (level, string) in [("-Os", true), ("-O2", false)] {
        let text = std::fs::read_to_string(build(level, "-S", "a.s")).unwrap();
        let start = text.find("pass proc").expect("pass");
        let body = &text[start..start + text[start..].find("pass endp").unwrap()];
        assert_eq!(body.contains("rep movs"), string, "{level}:\n{body}");
        let object = build(level, "-c", "a.o");
        let exe = object.with_file_name("a.out");
        let link = Command::new("cc").args(["-static", "-no-pie", "-o"]).arg(&exe).arg(&object).output().unwrap();
        assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
        let out = Command::new(&exe).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{level}");
    }
}
