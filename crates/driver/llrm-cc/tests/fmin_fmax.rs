//! `fmin` and `fmax` (`llvm.minnum`, `llvm.maxnum`) were refused at x86 and
//! m68k ("intrinsic call llvm.minnum.f64"): the DAG had no node for them. They
//! are lowered as the pin lowers them: SSE's `minsd`/`maxsd` with a NaN first
//! operand selected away, a compare and select under no-NaNs, else a call of
//! the routine.

#[path = "common/gcc_reference.rs"]
mod gcc_reference;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "double mn(double a, double b) { return __builtin_fmin(a, b); }
double mx(double a, double b) { return __builtin_fmax(a, b); }
float mnf(float a, float b) { return __builtin_fminf(a, b); }
float mxf(float a, float b) { return __builtin_fmaxf(a, b); }
";

fn listing(
    target: &str,
    flags: &[&str],
) -> String {
    let dir = scratch::dir(&format!("fmin-fmax-{target}{}", flags.join("")));
    std::fs::write(dir.join("f.c"), SOURCE).unwrap();
    let out = dir.join("f.s");
    let run = tools::cc(target)
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-S", "-o"])
        .arg(&out)
        .args(flags)
        .arg(dir.join("f.c"))
        .output()
        .expect("llrm-cc runs");
    assert!(run.status.success(), "{target} {flags:?}: {}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(out).unwrap()
}

/// The routines a listing calls or jumps to.
fn routines(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| {
            line.split_whitespace().collect::<Vec<_>>().split_first().map(|(op, rest)| (*op, rest.to_vec()))
        })
        .filter(|(op, _)| ["call", "jmp", "jsr", "jbsr", "bra", "jra"].contains(op))
        .filter_map(|(_, rest)| rest.last().copied())
        .filter(|name| name.contains("fmin") || name.contains("fmax"))
        .collect()
}

#[test]
fn x87_and_m68k_call_the_routine() {
    for (target, flags) in [("x86_32-linux", &["-march=i486", "-mabi=sysv"][..]), ("m68k-68000", &[][..])] {
        if !tools::needs(target) {
            continue;
        }
        let text = listing(target, flags);
        assert_eq!(routines(&text), ["fmin", "fmax", "fminf", "fmaxf"], "{target}:\n{text}");
    }
}

#[test]
fn sse_uses_its_min_and_max() {
    if !tools::needs("x86_64-linux") {
        return;
    }
    let text = listing("x86_64-linux", &[]);
    assert!(routines(&text).is_empty(), "{text}");
    for op in ["minsd", "maxsd", "minss", "maxss"] {
        assert!(text.contains(op), "no {op}:\n{text}");
    }
}

/// With no NaNs (`-ffinite-math-only`), a compare and select: no call.
#[test]
fn without_nans_compares() {
    for (target, flags) in [
        ("x86_32-linux", &["-march=i486", "-mabi=sysv", "-ffinite-math-only"][..]),
        ("m68k-68000", &["-ffinite-math-only"][..]),
    ] {
        if !tools::needs(target) {
            continue;
        }
        let text = listing(target, flags);
        assert!(routines(&text).is_empty(), "{target}:\n{text}");
    }
}

const MAIN: &str = r#"
#include <stdio.h>
#include <math.h>
double mn(double, double);
double mx(double, double);
float mnf(float, float);
float mxf(float, float);
/* -0 and +0 are one answer: C lets either come back from two zeros. */
static void show(double v) { printf(" %d%g", isnan(v) != 0, isnan(v) || v == 0 ? 0.0 : v); }
int main(void) {
    double nan = __builtin_nan("");
    double pairs[][2] = {{1, 2}, {2, 1}, {-1, 3}, {-0.0, 0.0}, {0.0, -0.0},
#ifndef FINITE
                         {nan, 1}, {1, nan}, {nan, nan},
#endif
    };
    for (unsigned i = 0; i < sizeof pairs / sizeof pairs[0]; i++) {
        double a = pairs[i][0], b = pairs[i][1];
        show(mn(a, b)); show(mx(a, b)); show(mnf((float)a, (float)b)); show(mxf((float)a, (float)b));
        printf("\n");
    }
    return 0;
}
"#;

/// Each NaN case (one operand, both) and the two zeros, against the same
/// functions built by gcc; with `-ffinite-math-only`, the numbers alone.
#[test]
fn fmin_and_fmax_give_what_gccs_build_gives() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    gcc_reference::runs_as_gccs_build("fmin-fmax-run", SOURCE, MAIN, &[], &[]);
    gcc_reference::runs_as_gccs_build("fmin-fmax-run", SOURCE, MAIN, &["-ffinite-math-only"], &["-DFINITE"]);
}
