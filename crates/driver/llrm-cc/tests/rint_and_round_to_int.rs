//! `lrint`, `llrint`, `lround`, `llround` (`llvm.lrint` and the rest) were
//! refused: x86_64 could not select its `lrint` ("CannotSelect Target(587)",
//! an x87 `fist` of an SSE value); `lround` and `llround` had no intrinsic
//! ("intrinsic call llvm.lround.i32.f64") and a soft-float target had no
//! `lrint` ("Unsupported { op: LRint ... }").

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
    listing_of(target, &[], SOURCE)
}

fn listing_of(
    target: &str,
    flags: &[&str],
    source: &str,
) -> String {
    let dir = scratch::dir(&format!("rint-round-to-int-{target}-{}", source.len()));
    std::fs::write(dir.join("f.c"), source).unwrap();
    let out = dir.join("f.s");
    let run = tools::cc(target)
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-fno-math-errno", "-w", "-S", "-o"])
        .arg(&out)
        .args(flags)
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

/// arm64 rounds in a register and converts (L994..L1010). A default of a call
/// for every target once made its `llrint` a call of the routine.
/// Its `lround` is a call: DEVIATE ARM64-LROUND (the pin: `fcvtas`).
#[test]
fn arm64_rints_with_its_instructions() {
    if !tools::needs("arm64-linux") {
        return;
    }
    let text = listing("arm64-linux");
    assert_eq!(text.matches("frintx").count(), 4, "{text}");
    assert_eq!(text.matches("fcvtzs").count(), 4, "{text}");
    assert!(!text.contains("bl "), "{text}");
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

const ROUND_SOURCE: &str = "long r(double x) { return __builtin_lround(x); }
long long rr(double x) { return __builtin_llround(x); }
long rf(float x) { return __builtin_lroundf(x); }
long long rrf(float x) { return __builtin_llroundf(x); }
";

/// The names `text` calls or jumps to that contain `routine`, in order.
fn called<'a>(
    text: &'a str,
    routine: &str,
) -> Vec<&'a str> {
    text.lines()
        .filter_map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let (op, rest) = words.split_first()?;
            ["call", "jmp", "jp", "jsr", "jbsr", "bl", "b", "bra", "jra"].contains(op).then(|| rest.last().copied())?
        })
        .filter(|name| name.contains(routine))
        .collect()
}

/// The same functions as calls of the C routine, spelled as the target spells
/// a C symbol (`-fno-builtin` keeps them calls).
fn reference(
    target: &str,
    flags: &[&str],
    source: &str,
    declarations: &str,
) -> String {
    let source = source.replace("__builtin_", "");
    let dir = scratch::dir(&format!("rint-round-ref-{target}-{}", source.len()));
    std::fs::write(dir.join("f.c"), format!("{declarations}\n{source}")).unwrap();
    let out = dir.join("f.s");
    let run = tools::cc(target)
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-fno-math-errno", "-fno-builtin", "-w", "-S", "-o"])
        .arg(&out)
        .args(flags)
        .arg(dir.join("f.c"))
        .output()
        .expect("llrm-cc runs");
    assert!(run.status.success(), "{target}: {}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(out).unwrap()
}

const DECLARATIONS: &str =
    "long lround(double); long long llround(double); long lroundf(float); long long llroundf(float);
long lrint(double); long long llrint(double); long lrintf(float); long long llrintf(float);";

const TARGETS: [(&str, &[&str]); 6] = [
    ("x86_32-linux", &["-march=i486", "-mabi=sysv"]),
    ("x86_64-linux", &[]),
    ("m68k-68000", &[]),
    ("6502-cc65", &[]),
    ("z80-sdcc", &[]),
    ("x86_16-dos", &[]),
];

/// `lround` and `llround` of every precision compile to a call of the routine
/// a C call of it spells, on every target.
/// On arm64 that is DEVIATE ARM64-LROUND (the pin: `fcvtas`).
#[test]
fn lround_calls_the_routine_on_every_target() {
    for (target, flags) in TARGETS.into_iter().chain([("arm64-linux", &[][..])]) {
        if !tools::needs(target) {
            continue;
        }
        let text = listing_of(target, flags, ROUND_SOURCE);
        let expected = reference(target, flags, ROUND_SOURCE, DECLARATIONS);
        let calls = called(&text, "round");
        assert_eq!(calls.len(), 4, "{target}:\n{text}");
        assert_eq!(calls, called(&expected, "round"), "{target}:\n{text}");
    }
}

/// `lrint` and `llrint` of a soft float are a call of the routine, as the pin
/// makes it, not a refusal.
#[test]
fn soft_float_lrint_calls_the_routine() {
    for (target, flags) in [("m68k-68000", &[][..]), ("6502-cc65", &[][..]), ("z80-sdcc", &[][..])] {
        if !tools::needs(target) {
            continue;
        }
        let text = listing_of(target, flags, SOURCE);
        let expected = reference(target, flags, SOURCE, DECLARATIONS);
        let calls = called(&text, "rint");
        assert_eq!(calls.len(), 4, "{target}:\n{text}");
        assert_eq!(calls, called(&expected, "rint"), "{target}:\n{text}");
    }
}

const ROUND_MAIN: &str = r#"
#include <stdio.h>
long r(double);
long long rr(double);
long rf(float);
long long rrf(float);
int main(void) {
    double xs[] = {0.5, 1.5, 2.5, -2.5, -0.0, 3.49, -7.51, 123456.5, -0.5};
    for (unsigned i = 0; i < sizeof xs / sizeof xs[0]; i++)
        printf("%ld %lld %ld %lld\n", r(xs[i]), rr(xs[i]), rf((float)xs[i]), rrf((float)xs[i]));
    return 0;
}
"#;

/// Halves round away from zero, as gcc's build does (2.5 is 3, not 2).
#[test]
fn lround_gives_what_gccs_build_gives() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    for flags in [&[][..], &["-fno-math-errno"][..]] {
        gcc_reference::runs_as_gccs_build("round-run", ROUND_SOURCE, ROUND_MAIN, flags, &[]);
    }
}
