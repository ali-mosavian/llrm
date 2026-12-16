//! An x87 value tested against 0.0 with the zero on the compare's right is
//! `ftst`. It was `fldz; fxch; fcom; ...; fstp`: three instructions and 4 bytes
//! more per test, about 66 of the 218 clocks of a QCport cull_box trip on m16.
//! The `<` and `<=` forms keep `fldz; fcompp`, as gcc does.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

const TESTS: &str = r#"
int gt(float a, float b) { return a * b > 0.0f; }
int ge(double a, double b) { return a * b >= 0.0; }
int eq(float a, float b) { return a * b == 0.0f; }
void keep(float a, float b, float *o) { float x = a * b; if (x > 0.0f) *o = x; }
"#;

/// Each of the four functions has an `ftst` and no `fldz` or `fxch`.
#[test]
fn a_test_against_zero_is_ftst_on_m16_and_m32() {
    let targets: [(&str, &[&str], &str); 2] =
        [("x86_16-dos", &[], "proc far"), ("x86_32-linux", &["-march=i486", "-mabi=sysv"], "proc near")];
    for (target, flags, header) in targets {
        if !tools::needs(target) {
            continue;
        }
        let dir = scratch::dir(&format!("x87-zero-test-{target}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("t.c"), TESTS).unwrap();
        for level in ["-O2", "-Os"] {
            let listing = dir.join(format!("t{level}.s"));
            let run = tools::cc(target)
                .env("LLRM_LLC", tools::llc())
                .args([level, "-w", "-S"])
                .args(flags)
                .arg("-o")
                .arg(&listing)
                .arg(dir.join("t.c"))
                .output()
                .unwrap();
            assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
            let text = std::fs::read_to_string(&listing).unwrap();
            for name in ["gt", "ge", "eq", "keep"] {
                let body: Vec<&str> = text
                    .lines()
                    .map(str::trim)
                    .skip_while(|line| !line.ends_with(header) || !line.trim_start_matches('_').starts_with(name))
                    .take_while(|line| !line.ends_with("endp"))
                    .collect();
                let count = |mnemonic: &str| {
                    body.iter().filter(|line| line.split_whitespace().next() == Some(mnemonic)).count()
                };
                assert!(
                    count("ftst") == 1 && count("fldz") == 0 && count("fxch") == 0,
                    "{target} {level} {name}:\n{}",
                    body.join("\n")
                );
            }
        }
    }
}

const PROGRAM: &str = r#"
#include <stdio.h>
__attribute__((noinline)) int tests(float x) {
    return (x > 0.0f) | (x >= 0.0f) << 1 | (x == 0.0f) << 2 | (x != 0.0f) << 3 | (x < 0.0f) << 4 | (x <= 0.0f) << 5;
}
__attribute__((noinline)) int wide(double x) {
    return (x > 0.0) | (x >= 0.0) << 1 | (x == 0.0) << 2 | (x != 0.0) << 3 | (x < 0.0) << 4 | (x <= 0.0) << 5;
}
int main(void) {
    volatile float v[] = { -1.0f, -0.0f, 0.0f, 1e-45f, 1.0f, __builtin_nanf(""), -__builtin_inff() };
    for (int i = 0; i < 7; i++) printf("%d %d\n", tests(v[i]), wide(v[i]));
    return 0;
}
"#;

/// The six predicates against 0.0 for -1, -0, +0, a denormal, 1, NaN and -inf:
/// bits gt, ge, eq, ne, lt, le, worked out by hand from IEEE 754.
const EXPECTED: &str = "56 56\n38 38\n38 38\n11 11\n11 11\n8 8\n56 56\n";

#[test]
fn a_test_against_zero_answers_every_predicate() {
    if !cfg!(target_arch = "x86_64") || !tools::needs("x86_32-linux") {
        return;
    }
    let dir = scratch::dir("x87-zero-test-run");
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("p.c");
    std::fs::write(&source, PROGRAM).unwrap();
    for level in ["-O1", "-O2", "-Os"] {
        let object = dir.join(format!("p{level}.o"));
        let made = tools::cc("x86_32-linux")
            .env("LLRM_LLC", tools::llc())
            .args([level, "-w", "-c", "-march=i486", "-mabi=sysv", "-o"])
            .arg(&object)
            .arg(&source)
            .output()
            .unwrap();
        assert!(made.status.success(), "{level}: {}", String::from_utf8_lossy(&made.stderr));
        let exe = dir.join(format!("p{level}.out"));
        let linked =
            Command::new("gcc").args(["-m32", "-static", "-no-pie", "-o"]).arg(&exe).arg(&object).output().unwrap();
        assert!(linked.status.success(), "{level}: {}", String::from_utf8_lossy(&linked.stderr));
        let ran = Command::new(&exe).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), EXPECTED, "{level}");
    }
}
