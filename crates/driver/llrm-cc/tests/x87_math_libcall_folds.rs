//! `pow(x, 1)`, `pow(x, -1)`, `pow(x, 2)` and `cos(-x)` are folded by
//! `SimplifyLibCalls` (`math.rs`): no `pow` is called, `cos(-x)` negates
//! nothing, and the folded code returns what the routines do, as gcc's does.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

const FUNCTIONS: &str = r#"
#include <math.h>
double f_one(double x) { return pow(x, 1.0); }
double f_reciprocal(double x) { return pow(x, -1.0); }
double f_square(double x) { return pow(x, 2.0); }
double f_cos(double x) { return cos(-x); }
double f_sqrt(double x) { return pow(x, 0.5); }
"#;

const MAIN: &str = r#"
#include <stdio.h>
double f_one(double), f_reciprocal(double), f_square(double), f_cos(double), f_sqrt(double);
int main(void) {
    volatile double x = 4.0, y = 0.5;
    printf("%.6f %.6f %.6f %.6f %.6f\n", f_one(x), f_reciprocal(x), f_square(x), f_cos(y), f_sqrt(x));
    return 0;
}
"#;

/// Before the fold, the same values came from the calls; the fold must keep
/// them: 4, 1/4, 16, cos(0.5), sqrt(4), by hand.
const EXPECTED: &str = "4.000000 0.250000 16.000000 0.877583 2.000000\n";

fn run(
    compile: &mut Command,
    dir: &std::path::Path,
    name: &str,
    link: &[&str],
) -> String {
    let object = dir.join(format!("{name}.o"));
    let made = compile.arg("-o").arg(&object).arg(dir.join("c.c")).output().unwrap();
    assert!(made.status.success(), "{name}: {}", String::from_utf8_lossy(&made.stderr));
    let exe = dir.join(format!("{name}.out"));
    let linked = Command::new("gcc")
        .args(["-m32", "-static", "-no-pie", "-o"])
        .arg(&exe)
        .arg(&object)
        .arg(dir.join("main.c"))
        .args(link)
        .output()
        .unwrap();
    assert!(linked.status.success(), "{name}: {}", String::from_utf8_lossy(&linked.stderr));
    String::from_utf8_lossy(&Command::new(&exe).output().unwrap().stdout).into_owned()
}

#[test]
fn a_folded_math_libcall_returns_gccs_value() {
    if !cfg!(target_arch = "x86_64") || !tools::needs("x86_32-linux") {
        return;
    }
    let dir = scratch::dir("x87-math-folds");
    std::fs::write(dir.join("c.c"), FUNCTIONS).unwrap();
    std::fs::write(dir.join("main.c"), MAIN).unwrap();
    let reference = run(Command::new("gcc").args(["-m32", "-O2", "-fno-builtin", "-c"]), &dir, "gcc", &["-lm"]);
    assert_eq!(reference, EXPECTED, "gcc");
    for level in ["-O1", "-O2", "-Os"] {
        for errno in [&[][..], &["-fno-math-errno"][..]] {
            let mut cc = tools::cc("x86_32-linux");
            cc.env("LLRM_LLC", tools::llc()).args([level, "-w", "-c", "-march=i486", "-mabi=sysv"]).args(errno);
            let name = format!("llrm{level}{}", errno.join(""));
            assert_eq!(run(&mut cc, &dir, &name, &["-lm"]), reference, "{name}");
        }
    }
}

/// The listing of `FUNCTIONS` at x86-32 Linux, `-O2`.
fn listing(extra: &[&str]) -> String {
    let dir = scratch::dir("x87-math-folds-listing");
    std::fs::write(dir.join("c.c"), FUNCTIONS).unwrap();
    let out = dir.join("c.s");
    let made = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-S", "-march=i486", "-mabi=sysv"])
        .args(extra)
        .arg("-o")
        .arg(&out)
        .arg(dir.join("c.c"))
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    std::fs::read_to_string(out).unwrap()
}

/// The body of `name` in a listing.
fn body<'a>(
    text: &'a str,
    name: &str,
) -> &'a str {
    let start = text.find(&format!("{name} proc")).unwrap_or_else(|| panic!("{name} in\n{text}"));
    let end = text[start..].find("endp").expect("an end") + start;
    &text[start..end]
}

/// Before: `pow(x, 1)` and `pow(x, -1)` called `pow`, and `cos(-x)` negated
/// `x` first.
#[test]
fn the_folds_leave_no_call_of_pow_and_no_negation() {
    if !tools::needs("x86_32-linux") {
        return;
    }
    let text = listing(&[]);
    assert!(!body(&text, "f_one").contains("pow"), "{text}");
    assert!(!body(&text, "f_reciprocal").contains("pow"), "{text}");
    assert!(!body(&text, "f_cos").contains("fchs"), "{text}");
    let text = listing(&["-fno-math-errno"]);
    assert!(!body(&text, "f_square").contains("pow"), "{text}");
    assert!(!body(&text, "f_sqrt").contains("pow"), "{text}");
}
