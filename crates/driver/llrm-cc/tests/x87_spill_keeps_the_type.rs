//! An x87 value spilled across a call is stored at its type's width. A loop's
//! double, coalesced into its phi's temporary, took the width of the 4-byte
//! pool cells it read (16777216.0, 1.0, 1048576.0): spilled as a float, the
//! count printed 16777217 three times and the growing value printed inf, at
//! -O1, -O2 and -O3 on x86_32; at -Os seven doubles live across calls lost
//! their low bits the same way.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

const PROGRAM: &str = r#"
void report(double value);
void tick(void);
__attribute__((noinline)) void count(int n) {
    double x = 16777216.0;
    for (int i = 0; i < n; i++) {
        report(x);
        x += 1.0;
    }
}
__attribute__((noinline)) void halve(int n) {
    double x = 1.0;
    for (int i = 0; i < n; i++) {
        tick();
        x = x * 0.5 + 1.0;
    }
    report(x);
}
__attribute__((noinline)) void grow(int n) {
    double x = 1.0;
    for (int i = 0; i < n; i++) {
        tick();
        x *= 1048576.0;
    }
    report(x);
}
__attribute__((noinline)) double scaled(double v) {
    return v * 0.5;
}
__attribute__((noinline)) void seven(int n) {
    double a = 16777214, b = 16777215, c = 16777216, d = 16777217, e = 16777218, g = 16777219, h = 16777220;
    for (int i = 0; i < n; i++) {
        report(scaled(a) + scaled(b));
        a += 1; b += 1; c += 1; d += 1; e += 1; g += 1; h += 1;
    }
    report(a); report(b); report(c); report(d); report(e); report(g); report(h);
}
int main(int argc, char **argv) {
    (void)argv;
    count(argc + 3);
    halve(argc + 39);
    grow(argc + 9);
    seven(argc + 2);
    return 0;
}
"#;

const REPORT: &str =
    "#include <stdio.h>\nvoid report(double value) { printf(\"%.17g\\n\", value); }\nvoid tick(void) {}\n";

/// What gcc's build prints.
const EXPECTED: &str = "16777216\n16777217\n16777218\n16777219\n1.9999999999990905\n1.6069380442589903e+60\n16777214.5\n16777215.5\n16777216.5\n16777217\n16777218\n16777219\n16777220\n16777221\n16777222\n16777223\n";

#[test]
fn a_double_spilled_across_a_call_keeps_its_bits() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    let dir = scratch::dir("x87-spill-keeps-the-type");
    std::fs::create_dir_all(&dir).unwrap();
    let (source, report) = (dir.join("count.c"), dir.join("report.c"));
    std::fs::write(&source, PROGRAM).unwrap();
    std::fs::write(&report, REPORT).unwrap();
    let llc = tools::llc();
    for level in ["-O1", "-O2", "-O3", "-Os"] {
        let object = dir.join(format!("count{level}.o"));
        let made = tools::cc("x86_32-linux")
            .env("LLRM_LLC", &llc)
            .args([level, "-w", "-c", "-march=i486", "-mabi=sysv", "-o"])
            .arg(&object)
            .arg(&source)
            .output()
            .unwrap();
        assert!(made.status.success(), "{level}: {}", String::from_utf8_lossy(&made.stderr));
        let exe = dir.join(format!("count{level}.out"));
        let linked = Command::new("gcc")
            .args(["-m32", "-static", "-no-pie", "-o"])
            .arg(&exe)
            .arg(&object)
            .arg(&report)
            .output()
            .unwrap();
        assert!(linked.status.success(), "{level}: {}", String::from_utf8_lossy(&linked.stderr));
        let ran = Command::new(&exe).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), EXPECTED, "{level}");
    }
}
