//! A float routine the legalizer calls (`tan` for `llvm.tan`, `fmod` for
//! `frem`) is called as a source call of it is. Before, its x87 result was read
//! from the register named `st0`, not the x87 stack top, which the stackifier
//! refused ("a floating value is live across a boundary"); and the call took
//! the target's default convention and the routine's bare name, not the
//! library's: `tan` for `_tan` or `tan_`, and the wrong side popped the
//! arguments.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

/// The routines the pin's x86 tables have no instruction for, as builtins
/// clang makes intrinsics (or `frem`) of without `errno`.
const BUILTINS: &[(&str, &str)] = &[
    ("tan", "x"),
    ("asin", "x"),
    ("acos", "x"),
    ("atan2", "x, y"),
    ("sinh", "x"),
    ("cosh", "x"),
    ("tanh", "x"),
    ("pow", "x, y"),
    ("exp10", "x"),
    ("log10", "x"),
    ("fmod", "x, y"),
    ("fmin", "x, y"),
    ("fmax", "x, y"),
];

fn source(call: impl Fn(&str, &str) -> String) -> String {
    BUILTINS
        .iter()
        .map(|(name, args)| format!("double f_{name}(double x, double y) {{ return {} + 1.0; }}\n", call(name, args)))
        .collect()
}

/// The function bodies of a listing, each function's own name replaced.
fn bodies(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current: Option<String> = None;
    for line in text.lines().map(str::trim) {
        if let Some(name) = line.strip_suffix(" proc near").or_else(|| line.strip_suffix(" proc far")) {
            current = Some(name.to_owned());
            out.push(String::new());
        } else if line.ends_with("endp") {
            current = None;
        } else if let (Some(name), Some(body)) = (&current, out.last_mut()) {
            body.push_str(&line.replace(name.as_str(), "SELF"));
            body.push('\n');
        }
    }
    out
}

/// The targets and conventions: m16 C (caller pops, `_tan`), m32 System V
/// (caller pops, `tan`), and Watcom's library at m16 and m32 (callee pops,
/// `tan_`).
const TARGETS: [(&str, &[&str]); 4] = [
    ("x86_16-dos", &[]),
    ("x86_16-dos", &["-mabi=watcom"]),
    ("x86_32-linux", &["-march=i486", "-mabi=sysv"]),
    ("x86_32-dos", &["-march=i486", "-mabi=watcom"]),
];

/// The listings of each builtin as a libcall and as a call of the routine by
/// name, per target and level; `None` for a builtin listing that failed.
fn listings() -> Vec<(String, Result<String, String>, String)> {
    let mut out = Vec::new();
    for (target, flags) in TARGETS {
        if !tools::needs(target) {
            continue;
        }
        let dir = scratch::dir(&format!("x87-libcalls-{target}{}", flags.join("")));
        std::fs::write(dir.join("builtin.c"), source(|name, args| format!("__builtin_{name}({args})"))).unwrap();
        let declared: String = BUILTINS
            .iter()
            .map(|(name, args)| {
                let params = if args.contains(',') { "double, double" } else { "double" };
                format!("double {name}({params});\n")
            })
            .collect();
        std::fs::write(dir.join("named.c"), declared + &source(|name, args| format!("{name}({args})"))).unwrap();
        for level in ["-O2", "-Os"] {
            let listing = |file: &str, extra: &[&str]| {
                let out = dir.join(format!("{file}{level}.s"));
                let run = tools::cc(target)
                    .env("LLRM_LLC", tools::llc())
                    .args([level, "-w", "-S", "-fno-math-errno"])
                    .args(flags)
                    .args(extra)
                    .arg("-o")
                    .arg(&out)
                    .arg(dir.join(format!("{file}.c")))
                    .output()
                    .unwrap();
                match run.status.success() {
                    true => Ok(std::fs::read_to_string(&out).unwrap()),
                    false => Err(String::from_utf8_lossy(&run.stderr).into_owned()),
                }
            };
            let named = listing("named", &["-fno-builtin"]).expect("a call of the routine by name compiles");
            out.push((format!("{target} {flags:?} {level}"), listing("builtin", &[]), named));
        }
    }
    out
}

/// Before: "a floating value is live across a boundary" for every one.
#[test]
fn every_float_libcall_compiles() {
    for (case, builtin, _) in listings() {
        assert!(builtin.is_ok(), "{case}: {}", builtin.unwrap_err());
    }
}

/// Per function, each call (or tail jump) with the stack adjustment right
/// after it, if any: the routine's symbol, then the frame a callee-pop call
/// restores.
fn calls(text: &str) -> Vec<Vec<String>> {
    bodies(text)
        .iter()
        .map(|body| {
            let lines: Vec<&str> = body.lines().collect();
            lines
                .iter()
                .enumerate()
                .filter(|(_, line)| line.starts_with("call") || line.starts_with("jmp"))
                .map(|(at, line)| {
                    let next = lines
                        .get(at + 1)
                        .filter(
                            |next| ["sub sp,", "add sp,", "sub esp,", "add esp,"].iter().any(|op| next.starts_with(op)),
                        );
                    format!("{line} / {}", next.unwrap_or(&"-"))
                })
                .collect()
        })
        .collect()
}

fn symbols(text: &str) -> Vec<Vec<String>> {
    calls(text)
        .iter()
        .map(|calls| calls.iter().map(|call| call.split(" / ").next().unwrap().to_owned()).collect())
        .collect()
}

/// Before: the raw name, `tan` where a call of it is `_tan` (m16) or `tan_`
/// (m32 Watcom).
#[test]
fn a_float_libcall_calls_the_routines_symbol() {
    for (case, builtin, named) in listings() {
        let builtin = builtin.unwrap_or_else(|why| panic!("{case}: {why}"));
        assert_eq!(symbols(&builtin), symbols(&named), "{case}");
    }
}

/// Who pops the arguments is the routine's convention: a callee-pop call is
/// followed by the `sub esp, N` that restores the frame, a caller-pop one is
/// not. Before: the target's default convention, so a System V caller of
/// glibc's `tan` re-reserved 8 bytes it never got back.
#[test]
fn a_float_libcall_pops_as_a_call_of_the_routine() {
    for (case, builtin, named) in listings() {
        let builtin = builtin.unwrap_or_else(|why| panic!("{case}: {why}"));
        assert_eq!(calls(&builtin), calls(&named), "{case}:\n{builtin}\n---\n{named}");
    }
}

const MAIN: &str = r#"
#include <stdio.h>
double f_tan(double x, double y);
double f_pow(double x, double y);
double f_fmod(double x, double y);
int main(void) {
    printf("%.6f %.6f %.6f\n", f_tan(0.5, 0), f_pow(2.0, 10.0), f_fmod(7.5, 2.0));
    return 0;
}
"#;

/// tan(0.5) + 1, 2^10 + 1, fmod(7.5, 2) + 1, by hand.
const EXPECTED: &str = "1.546302 1025.000000 2.500000\n";

#[test]
fn a_float_libcall_returns_the_routines_value() {
    if !cfg!(target_arch = "x86_64") || !tools::needs("x86_32-linux") {
        return;
    }
    let dir = scratch::dir("x87-libcalls-run");
    std::fs::write(dir.join("c.c"), source(|name, args| format!("__builtin_{name}({args})"))).unwrap();
    std::fs::write(dir.join("main.c"), MAIN).unwrap();
    for level in ["-O1", "-O2", "-Os"] {
        let object = dir.join(format!("c{level}.o"));
        let made = tools::cc("x86_32-linux")
            .env("LLRM_LLC", tools::llc())
            .args([level, "-w", "-c", "-fno-math-errno", "-march=i486", "-mabi=sysv", "-o"])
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
            .arg("-lm")
            .output()
            .unwrap();
        assert!(linked.status.success(), "{level}: {}", String::from_utf8_lossy(&linked.stderr));
        let ran = Command::new(&exe).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), EXPECTED, "{level}");
    }
}
