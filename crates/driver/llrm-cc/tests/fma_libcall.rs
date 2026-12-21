//! `fma` (`llvm.fma`) was refused everywhere ("intrinsic call llvm.fma.f64").
//! It is a call of the C routine where the target has no FMA instruction,
//! and the call must round once: 0.1 * 10 - 1 is 2^-54, not 0.

#[path = "common/gcc_reference.rs"]
mod gcc_reference;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "double f(double x, double y, double z) { return __builtin_fma(x, y, z); }
float ff(float x, float y, float z) { return __builtin_fmaf(x, y, z); }
";

const DECLARATIONS: &str = "double fma(double, double, double); float fmaf(float, float, float);";

fn listing(
    target: &str,
    flags: &[&str],
    extra: &[&str],
    source: &str,
) -> String {
    let dir = scratch::dir(&format!("fma-libcall-{target}-{}{}", source.len(), extra.join("")));
    std::fs::write(dir.join("f.c"), source).unwrap();
    let out = dir.join("f.s");
    let run = tools::cc(target)
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-S", "-o"])
        .arg(&out)
        .args(flags)
        .args(extra)
        .arg(dir.join("f.c"))
        .output()
        .expect("llrm-cc runs");
    assert!(run.status.success(), "{target} {flags:?}: {}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(out).unwrap()
}

/// The names `text` calls or jumps to that contain `fma`, in order.
fn called(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| {
            let words: Vec<&str> = line.split_whitespace().collect();
            let (op, rest) = words.split_first()?;
            ["call", "jmp", "jp", "jsr", "jbsr", "bl", "b", "bra", "jra"].contains(op).then(|| rest.last().copied())?
        })
        .filter(|name| name.contains("fma"))
        .collect()
}

/// Both precisions are a call of the routine a C call of it spells (the
/// target's own decoration), on every target without an FMA instruction.
#[test]
fn fma_calls_the_routine_where_the_target_has_no_instruction() {
    let reference_source = format!("{DECLARATIONS}\n{}", SOURCE.replace("__builtin_", ""));
    for (target, flags) in [
        ("x86_32-linux", &["-march=i486", "-mabi=sysv"][..]),
        ("x86_64-linux", &[][..]),
        ("m68k-68000", &[][..]),
        ("6502-cc65", &[][..]),
        ("z80-sdcc", &[][..]),
        ("x86_16-dos", &[][..]),
    ] {
        if !tools::needs(target) {
            continue;
        }
        for extra in [&[][..], &["-fno-math-errno"][..]] {
            let text = listing(target, flags, extra, SOURCE);
            let expected = listing(target, flags, &[extra, &["-fno-builtin"]].concat(), &reference_source);
            assert_eq!(called(&text).len(), 2, "{target} {extra:?}:\n{text}");
            assert_eq!(called(&text), called(&expected), "{target} {extra:?}:\n{text}");
        }
    }
}

const MAIN: &str = r#"
#include <math.h>
#include <stdio.h>
double f(double, double, double);
float ff(float, float, float);
int main(void) {
    volatile double x = 1.0 + 0x1p-27, nan = NAN, inf = INFINITY;
    double xs[][3] = {
        {0.1, 10.0, -1.0}, {x, x, -(x * x)}, {nan, 1.0, 1.0}, {1.0, nan, 1.0}, {1.0, 1.0, nan},
        {inf, 1.0, 1.0}, {-inf, 1.0, 1.0}, {1.0, 1.0, inf}, {1.0, 1.0, -inf}, {0.0, 1.0, -0.0}, {-0.0, 1.0, -0.0},
        {-0.0, 1.0, 0.0}, {2.0, 3.0, 4.0}, {1e308, 10.0, -1e308},
    };
    for (unsigned i = 0; i < sizeof xs / sizeof xs[0]; i++)
        printf("%a %a\n", f(xs[i][0], xs[i][1], xs[i][2]), (double)ff((float)xs[i][0], (float)xs[i][1], (float)xs[i][2]));
    return 0;
}
"#;

/// One rounding, as gcc's build of the same function has it, with NaN,
/// infinities and signed zeros.
#[test]
fn fma_gives_what_gccs_build_gives() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    for flags in [&[][..], &["-fno-math-errno"][..]] {
        gcc_reference::runs_as_gccs_build("fma-run", SOURCE, MAIN, flags, &[]);
    }
}
