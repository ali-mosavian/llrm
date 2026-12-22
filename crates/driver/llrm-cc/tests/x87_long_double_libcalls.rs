//! A routine the legalizer calls with an `x87_fp80` operand or result
//! (`tanl` for `llvm.tan.f80`, `fmal`, `frexpl`, `modfl`, `powl`) was
//! refused ("convert node to libcall"): only `float` and `double` were placed.
//! It is called as a source call of it is: the operands on the stack, the
//! result in `st(0)`.

#[path = "common/gcc_reference.rs"]
mod gcc_reference;
#[path = "common/libm_calls.rs"]
mod libm_calls;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::collections::BTreeSet;
use std::process::Command;

use llrm_sdag::isd::ISD;

/// The pin's x86 rows: target, llrm-cc's flags, the pin's triple and flags.
const ROWS: [(&str, &[&str], &[&str]); 2] = [
    ("x86_32-linux", &["-march=i486", "-mabi=sysv"], &["--target=i486-linux-gnu", "-march=i486"]),
    ("x86_64-linux", &[], &["--target=x86_64-linux-gnu"]),
];

/// One function per routine of the table, named by it, calling the builtin of
/// its shape: what the operands and the result are is the node's.
fn source() -> String {
    llrm_sdag::actions::libm_long_double_routines()
        .map(|(op, operands, routine)| {
            let name = routine.strip_suffix('l').expect("a long double routine ends in l");
            let (result, params, args) = match op {
                ISD::FLdexp => ("long double", "long double x, int n", "x, n"),
                ISD::FFrexp => ("long double", "long double x, int *e", "x, e"),
                ISD::FModf => ("long double", "long double x, long double *i", "x, i"),
                ISD::LRint | ISD::LRound => ("long", "long double x", "x"),
                ISD::LLRint | ISD::LLRound => ("long long", "long double x", "x"),
                _ => match operands {
                    1 => ("long double", "long double x", "x"),
                    2 => ("long double", "long double x, long double y", "x, y"),
                    _ => ("long double", "long double x, long double y, long double z", "x, y, z"),
                },
            };
            format!("{result} f_{routine}({params}) {{ return __builtin_{name}l({args}); }}\n")
        })
        .collect()
}

/// The nodes llrm expands inline where the pin calls libm (SD214: `fsin`,
/// `fcos`, `fexp`, `fln`, `fatan`, `flog2`, `fexp2`, `frndint`; FLDEXP-X87:
/// `fscale`).
const INLINE_NODES: [ISD; 9] =
    [ISD::FSin, ISD::FCos, ISD::FExp, ISD::FLog, ISD::FAtan, ISD::FLog2, ISD::FExp2, ISD::FRint, ISD::FLdexp];

/// The routines `text` calls or jumps to that llrm calls too, by exact name and
/// sorted.
fn routines_called(text: &str) -> Vec<String> {
    let names: BTreeSet<&str> = llrm_sdag::actions::libm_long_double_routines()
        .filter(|(op, _, _)| !INLINE_NODES.contains(op))
        .map(|(_, _, routine)| routine)
        .collect();
    let mut found: Vec<String> = text
        .lines()
        .filter_map(|line| {
            let words: Vec<&str> = line.split('#').next()?.split_whitespace().collect();
            let (op, rest) = words.split_first()?;
            (op.starts_with("call") || op.starts_with("jmp")).then_some(())?;
            let target = rest.last()?.trim_end_matches("@PLT");
            names.contains(target).then(|| target.to_owned())
        })
        .collect();
    found.sort();
    found
}

/// The pin's listing of `source` at -O2 without math-errno.
fn pin_listing(
    target: &str,
    flags: &[&str],
    source: &str,
) -> String {
    let clang = tools::require("LLRM_PIN_CLANG").expect("the pin clang");
    let dir = scratch::dir(&format!("x87-ld-pin-{target}"));
    std::fs::write(dir.join("f.c"), source).unwrap();
    let out = dir.join("f.s");
    let run = Command::new(clang)
        .args(["-O2", "-fno-math-errno", "-w", "-fno-pic", "-S", "-o"])
        .arg(&out)
        .args(flags)
        .arg(dir.join("f.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{target}: {}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(out).unwrap()
}

/// Before: refused for the first routine of the table that is a call. Every
/// routine of the table compiles, and calls the routine the pin calls, by the
/// name a C call of it spells.
#[test]
fn every_long_double_routine_compiles_and_calls_the_routine_the_pin_calls() {
    let source = source();
    for (target, flags, pin_flags) in ROWS {
        if !tools::needs(target) {
            continue;
        }
        let ours = routines_called(&libm_calls::listing_of(target, flags, &[], &source));
        let pin = routines_called(&pin_listing(target, pin_flags, &source));
        assert!(pin.len() > 10, "premise: the pin calls most of the table on {target}: {pin:?}");
        assert_eq!(ours, pin, "{target}");
    }
}

const SAMPLE: &str = "long double t(long double x) { return __builtin_tanl(x); }
long double fm(long double x, long double y, long double z) { return __builtin_fmal(x, y, z); }
long double ld(long double x, int n) { return __builtin_ldexpl(x, n); }
long double fr(long double x, int *e) { return __builtin_frexpl(x, e); }
long double mo(long double x, long double *i) { return __builtin_modfl(x, i); }
long double pw(long double x, long double y) { return __builtin_powl(x, y); }
long double at(long double x, long double y) { return __builtin_atan2l(x, y); }
long double lg(long double x) { return __builtin_log10l(x); }
long double fl(long double x) { return __builtin_floorl(x); }
";

const MAIN: &str = r#"
#include <stdio.h>
long double t(long double);
long double fm(long double, long double, long double);
long double ld(long double, int);
long double fr(long double, int *);
long double mo(long double, long double *);
long double pw(long double, long double);
long double at(long double, long double);
long double lg(long double);
long double fl(long double);
int main(void) {
    /* Not doubles: every one needs the 64-bit mantissa the stack slot carries. */
    volatile long double a = 1.0L / 3, b = 2.718281828459045235360287L, c = -0.1L;
    long double xs[] = {a, b, c, 3.141592653589793238462643L, 1e300L / 7, 123456.789123456789L};
    for (unsigned i = 0; i < sizeof xs / sizeof xs[0]; i++) {
        long double x = xs[i];
        int e = 99;
        long double ip = 99;
        long double f = mo(x, &ip);
        long double m = fr(x, &e);
        printf("%La %La %La %La\n", t(x), fm(x, a, b), ld(x, 5 - (int)i * 7), pw(x < 0 ? -x : x, b));
        printf("%La %d %La %La %La %La %La\n", m, e, f, ip, at(x, c), lg(x < 0 ? -x : x), fl(x));
    }
    return 0;
}
"#;

/// The same values as gcc's build with glibc's `-lm`, at -O1, -O2 and -Os:
/// the operands arrive whole on the stack and the result is `st(0)`'s, to the
/// last bit of the mantissa.
#[test]
fn long_double_routines_give_what_gccs_build_gives() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    gcc_reference::runs_as_gccs_build("x87-ld-run", SAMPLE, MAIN, &["-fno-math-errno"], &[]);
}
