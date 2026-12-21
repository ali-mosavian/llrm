//! `lrint`, `llrint`, `lround`, `llround` (`llvm.lrint` and the rest) were
//! refused: x86_64 could not select its `lrint` ("CannotSelect Target(587)",
//! an x87 `fist` of an SSE value).

#[path = "common/gcc_reference.rs"]
mod gcc_reference;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "long r(double x) { return __builtin_lrint(x); }
long long rr(double x) { return __builtin_llrint(x); }
long rf(float x) { return __builtin_lrintf(x); }
long long rrf(float x) { return __builtin_llrintf(x); }
";

fn listing(target: &str) -> String {
    let dir = scratch::dir(&format!("rint-round-to-int-{target}"));
    std::fs::write(dir.join("f.c"), SOURCE).unwrap();
    let out = dir.join("f.s");
    let run = tools::cc(target)
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-fno-math-errno", "-w", "-S", "-o"])
        .arg(&out)
        .arg(dir.join("f.c"))
        .output()
        .expect("llrm-cc runs");
    assert!(run.status.success(), "{target}: {}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(out).unwrap()
}

/// SSE converts in its own register, as the pin does (L22543).
#[test]
fn sse_rints_with_its_convert() {
    if !tools::needs("x86_64-linux") {
        return;
    }
    let text = listing("x86_64-linux");
    assert_eq!(text.matches("cvtsd2si").count(), 2, "{text}");
    assert_eq!(text.matches("cvtss2si").count(), 2, "{text}");
    assert!(!text.contains("call"), "{text}");
}

const MAIN: &str = r#"
#include <stdio.h>
long r(double);
long long rr(double);
long rf(float);
long long rrf(float);
int main(void) {
    double xs[] = {0.5, 1.5, 2.5, -2.5, -0.0, 3.49, -7.51, 123456.5};
    for (unsigned i = 0; i < sizeof xs / sizeof xs[0]; i++)
        printf("%ld %lld %ld %lld\n", r(xs[i]), rr(xs[i]), rf((float)xs[i]), rrf((float)xs[i]));
    return 0;
}
"#;

/// Halves round to even, as gcc's build of the same functions does.
#[test]
fn rint_to_int_gives_what_gccs_build_gives() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    for flags in [&[][..], &["-fno-math-errno"][..]] {
        gcc_reference::runs_as_gccs_build("rint-run", SOURCE, MAIN, flags, &[]);
    }
}
