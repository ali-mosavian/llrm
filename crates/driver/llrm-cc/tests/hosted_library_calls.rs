//! A walk to a string's end and a `printf` of a plain line stayed as written
//! on hosted targets whose driver stated part of the C library: x86-64 stated
//! neither `strlen` nor `puts`, arm64 no `strlen`, m68k only the compares. The
//! pin calls both on each.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "extern int printf(const char *, ...);
unsigned long length(const char *s)
{
    const char *p = s;
    while (*p) p++;
    return p - s;
}
void greet(void) { printf(\"hello\\n\"); }
";

fn listing(
    target: &str,
    flags: &[&str],
) -> String {
    let dir = scratch::dir(&format!("hosted-library-{target}{}", flags.concat()));
    std::fs::write(dir.join("w.c"), SOURCE).unwrap();
    let run = tools::cc(target)
        .args(["-O2", "-w", "-S", "-o"])
        .arg(dir.join("w.s"))
        .args(flags)
        .arg(dir.join("w.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{target}: {}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(dir.join("w.s")).unwrap()
}

#[test]
fn a_hosted_target_calls_strlen_and_puts() {
    for target in ["x86_64-linux", "x86_32-linux", "arm64-glibc", "m68k-68000"] {
        if !tools::needs(target) {
            continue;
        }
        let text = listing(target, &[]);
        for name in ["strlen", "puts"] {
            assert!(text.contains(name), "{target}: no call of {name}:\n{text}");
        }
        assert!(!text.contains("printf"), "{target}: `printf` stays:\n{text}");
    }
}

/// A freestanding compile has no library to call.
#[test]
fn a_freestanding_compile_calls_neither() {
    for target in ["x86_64-linux", "m68k-68000"] {
        if !tools::needs(target) {
            continue;
        }
        let text = listing(target, &["-ffreestanding"]);
        assert!(!text.contains("strlen") && !text.contains("puts"), "{target}:\n{text}");
    }
}
