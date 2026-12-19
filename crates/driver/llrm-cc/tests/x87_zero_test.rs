//! An x87 value tested against 0.0 with the zero on the compare's right is
//! `ftst`. It was `fldz; fxch; fcom; ...; fstp`: three instructions and 4 bytes
//! more per test, about 66 of the 218 clocks of a corpus cull_box trip on m16.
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

const TARGETS: [(&str, &[&str], &str); 2] =
    [("x86_16-dos", &[], "proc far"), ("x86_32-linux", &["-march=i486", "-mabi=sysv"], "proc near")];

/// The lines of function `name` in `source` compiled for `target` at `level`.
fn body(
    source: &str,
    target: &str,
    flags: &[&str],
    header: &str,
    level: &str,
    name: &str,
) -> Vec<String> {
    let dir = scratch::dir(&format!("x87-zero-test-{target}-{name}"));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("t.c"), source).unwrap();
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
    std::fs::read_to_string(&listing)
        .unwrap()
        .lines()
        .map(str::trim)
        .skip_while(|line| !line.ends_with(header) || !line.trim_start_matches('_').starts_with(name))
        .take_while(|line| !line.ends_with("endp"))
        .map(String::from)
        .collect()
}

/// Each of the four functions has an `ftst` and no `fldz` or `fxch`.
#[test]
fn a_test_against_zero_is_ftst_on_m16_and_m32() {
    for (target, flags, header) in TARGETS {
        if !tools::needs(target) {
            continue;
        }
        for level in ["-O2", "-Os"] {
            for name in ["gt", "ge", "eq", "keep"] {
                let body = body(TESTS, target, flags, header, level, name);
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

const LOOP: &str = r#"
int signs(const float *p, int n) {
    int c = 0;
    for (int i = 0; i < n; i++) {
        if (p[i] < 0.0f) c++;
        if (p[i] * 2.0f > 0.0f) c += 2;
    }
    return c;
}
"#;

/// A zero machine LICM keeps in a register pops the dying value with `fcomp
/// st(1)`. `ftst; fstp st(0)` there ran one more instruction per trip (corpus
/// Corpus module's plane loop, 685k trips).
#[test]
fn a_zero_kept_in_a_loop_is_not_an_ftst_and_a_pop() {
    for (target, flags, header) in TARGETS {
        if !tools::needs(target) {
            continue;
        }
        for level in ["-O2", "-Os"] {
            let body = body(LOOP, target, flags, header, level, "signs");
            let pairs = body.windows(2).filter(|pair| pair[0] == "ftst" && pair[1] == "fstp st(0)").count();
            assert_eq!(pairs, 0, "{target} {level}:\n{}", body.join("\n"));
        }
    }
}

const SHARED: &str = r#"
int three(const float *p, int n) {
    int c = 0;
    for (int i = 0; i < n; i++)
        c += (p[i] > 0.0f) + (p[i + 1] * p[i] > 0.0f) * 2 + (p[i + 2] >= 0.0f) * 4;
    return c;
}
"#;

/// One zero read by three compares (MachineCSE leaves one) is three `ftst`
/// and no `fldz`. Only a zero of its own was tested: the zero stayed hoisted
/// with `fxch` around it, and corpus module's transform loop ran 0.83M more
/// 486 clocks at -Os.
#[test]
fn a_zero_read_by_several_compares_is_tested_by_each() {
    for (target, flags, header) in TARGETS {
        if !tools::needs(target) {
            continue;
        }
        for level in ["-O2", "-Os"] {
            let body = body(SHARED, target, flags, header, level, "three");
            let count =
                |mnemonic: &str| body.iter().filter(|line| line.split_whitespace().next() == Some(mnemonic)).count();
            assert_eq!((count("ftst"), count("fldz")), (3, 0), "{target} {level}:\n{}", body.join("\n"));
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
