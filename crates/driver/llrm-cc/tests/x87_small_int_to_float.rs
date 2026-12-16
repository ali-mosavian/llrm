//! A u8 or i8 converted to a float is stored as a 16-bit integer for `fild
//! word`, as the pin and gcc do (`PromoteLegalINT_TO_FP` takes the first wider
//! type with a legal SINT_TO_FP). The port promoted to i32: m16 built the
//! dword with `xor eax, eax; mov al, [m]` and a 4-byte temporary.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

const CONVERT: &str = r#"
float u8f(const unsigned char *p, float s) { return (float)p[0] * s + (float)p[1]; }
double s8d(const signed char *p) { return p[0]; }
float u16f(const unsigned short *p) { return p[0]; }
"#;

/// The byte conversions read a word; the u16 one still needs a dword (65535
/// is no i16).
#[test]
fn a_byte_is_converted_from_a_word() {
    let targets: [(&str, &[&str]); 2] = [("x86_16-dos", &[]), ("x86_32-linux", &["-march=i486", "-mabi=sysv"])];
    for (target, flags) in targets {
        if !tools::needs(target) {
            continue;
        }
        let dir = scratch::dir(&format!("x87-small-int-{target}"));
        std::fs::write(dir.join("c.c"), CONVERT).unwrap();
        for level in ["-O2", "-Os"] {
            let listing = dir.join(format!("c{level}.s"));
            let run = tools::cc(target)
                .env("LLRM_LLC", tools::llc())
                .args([level, "-w", "-S"])
                .args(flags)
                .arg("-o")
                .arg(&listing)
                .arg(dir.join("c.c"))
                .output()
                .unwrap();
            assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
            let text = std::fs::read_to_string(&listing).unwrap();
            let reads = |name: &str, width: &str| {
                text.lines()
                    .map(str::trim)
                    .skip_while(|line| !line.trim_start_matches('_').starts_with(&format!("{name} proc")))
                    .take_while(|line| !line.ends_with("endp"))
                    .filter(|line| line.starts_with("fi") && line.contains(&format!(" {width} ptr")))
                    .count()
            };
            assert_eq!((reads("u8f", "word"), reads("u8f", "dword")), (2, 0), "{target} {level} u8f:\n{text}");
            assert_eq!((reads("s8d", "word"), reads("s8d", "dword")), (1, 0), "{target} {level} s8d:\n{text}");
            assert_eq!(reads("u16f", "dword"), 1, "{target} {level} u16f:\n{text}");
        }
    }
}

const MAIN: &str = r#"
#include <stdio.h>
float u8f(const unsigned char *p, float s);
double s8d(const signed char *p);
float u16f(const unsigned short *p);
int main(void) {
    unsigned char u[] = { 0, 1, 127, 128, 255, 255 };
    signed char s[] = { -128, -1, 0, 127 };
    unsigned short w[] = { 0, 32767, 32768, 65535 };
    for (int i = 0; i < 5; i++) printf("%g ", u8f(u + i, 2.0f));
    for (int i = 0; i < 4; i++) printf("%g ", s8d(s + i));
    for (int i = 0; i < 4; i++) printf("%g ", u16f(w + i));
    printf("\n");
    return 0;
}
"#;

/// By hand: u[i] * 2 + u[i + 1], s[i], w[i].
const EXPECTED: &str = "1 129 382 511 765 -128 -1 0 127 0 32767 32768 65535 \n";

#[test]
fn a_byte_converted_from_a_word_keeps_its_value() {
    if !cfg!(target_arch = "x86_64") || !tools::needs("x86_32-linux") {
        return;
    }
    let dir = scratch::dir("x87-small-int-run");
    std::fs::write(dir.join("c.c"), CONVERT).unwrap();
    std::fs::write(dir.join("main.c"), MAIN).unwrap();
    for level in ["-O1", "-O2", "-Os"] {
        let object = dir.join(format!("c{level}.o"));
        let made = tools::cc("x86_32-linux")
            .env("LLRM_LLC", tools::llc())
            .args([level, "-w", "-c", "-march=i486", "-mabi=sysv", "-o"])
            .arg(&object)
            .arg(dir.join("c.c"))
            .output()
            .unwrap();
        assert!(made.status.success(), "{level}: {}", String::from_utf8_lossy(&made.stderr));
        let exe = dir.join(format!("c{level}.out"));
        let linked = Command::new("gcc")
            .args(["-m32", "-static", "-no-pie", "-o"])
            .arg(&exe)
            .arg(&object)
            .arg(dir.join("main.c"))
            .output()
            .unwrap();
        assert!(linked.status.success(), "{level}: {}", String::from_utf8_lossy(&linked.stderr));
        let ran = Command::new(&exe).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), EXPECTED, "{level}");
    }
}
