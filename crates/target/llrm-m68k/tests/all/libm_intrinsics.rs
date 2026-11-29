//! A float intrinsic the C library implements (`llvm.pow`, `llvm.tan`, ...)
//! is a call of the library's routine, as the pin's `RuntimeLibcalls` names
//! it. `llvm.pow.f64` was a `jsr llvm.pow.f64`, a symbol no library defines.
//! Run through the llc llrm-cc runs: the tests' verifier refuses an unknown
//! intrinsic before the backend sees it, the shipped compiler does not.

use std::process::Command;

/// The llc's `-S` text for `source` at `-O2`, or its refusal.
fn llc(
    source: &str,
    cpu: &str,
) -> Result<String, String> {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("t.ll");
    std::fs::write(&input, source).unwrap();
    let said = Command::new(env!("CARGO_BIN_EXE_llrm-m68k-llc"))
        .args(["-S", "-O2", &format!("-mcpu={cpu}"), "-o", "-"])
        .arg(&input)
        .env_remove("LLRM_VERIFY")
        .output()
        .unwrap();
    if said.status.success() {
        Ok(String::from_utf8(said.stdout).unwrap())
    } else {
        Err(String::from_utf8_lossy(&said.stderr).into_owned())
    }
}

const LAYOUT: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"\n";

/// The intrinsic, its operand count and the routine of its `double` form.
const ROUTINES: [(&str, usize, &str); 10] = [
    ("pow", 2, "pow"),
    ("atan2", 2, "atan2"),
    ("tan", 1, "tan"),
    ("asin", 1, "asin"),
    ("acos", 1, "acos"),
    ("sinh", 1, "sinh"),
    ("cosh", 1, "cosh"),
    ("tanh", 1, "tanh"),
    ("exp10", 1, "exp10"),
    ("log10", 1, "log10"),
];

fn source(
    name: &str,
    operands: usize,
    ty: &str,
    suffix: &str,
) -> String {
    let params: Vec<String> = (0..operands).map(|at| format!("{ty} %x{at}")).collect();
    let types = vec![ty; operands].join(", ");
    format!(
        "{LAYOUT}declare {ty} @llvm.{name}.{suffix}({types})\ndefine {ty} @f({}) {{\n  %r = call {ty} @llvm.{name}.{suffix}({})\n  ret {ty} %r\n}}\n",
        params.join(", "),
        params.join(", ")
    )
}

#[test]
fn a_libm_intrinsic_calls_the_c_library_routine() {
    for cpu in ["68000", "68020"] {
        for (name, operands, routine) in ROUTINES {
            for (ty, suffix, called) in [("double", "f64", routine.to_owned()), ("float", "f32", format!("{routine}f"))]
            {
                let text = llc(&source(name, operands, ty, suffix), cpu)
                    .unwrap_or_else(|why| panic!("{cpu} llvm.{name}.{suffix}: {why}"));
                assert!(!text.contains("llvm."), "{cpu} llvm.{name}.{suffix} called the intrinsic's name:\n{text}");
                assert!(
                    text.lines().any(|line| line.trim().split_whitespace().nth(1) == Some(called.as_str())),
                    "{cpu} llvm.{name}.{suffix} does not call {called}:\n{text}"
                );
            }
        }
    }
}

/// An intrinsic no lowering knows refuses: it never becomes a call of its own
/// name.
#[test]
fn an_unknown_intrinsic_refuses_instead_of_calling_its_name() {
    let text = format!(
        "{LAYOUT}declare double @llvm.llrm.unknown.f64(double)\ndefine double @f(double %x) {{\n  %r = call double @llvm.llrm.unknown.f64(double %x)\n  ret double %r\n}}\n"
    );
    match llc(&text, "68020") {
        Ok(asm) => panic!("compiled to a call of the intrinsic's name:\n{asm}"),
        Err(why) => assert!(why.contains("llvm.llrm.unknown"), "the refusal names no intrinsic: {why}"),
    }
}
