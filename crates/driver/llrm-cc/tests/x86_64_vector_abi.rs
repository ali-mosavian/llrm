//! x86-64: 128-bit vectors by value (SysV: xmm0-7, then 16 aligned bytes of
//! stack; the result in xmm0) were refused ("a <4 x i32> value"). The callee
//! file and the caller file are built, each by ours and by the pin's clang, in
//! every pairing, and the program prints what the all-clang build prints:
//! one side's argument placement is the other's, whichever compiled it. The
//! pairs also cover vectors in `...` (`%al`, the register save area, the stack
//! past xmm7) and beside aggregates (sret, byval, a call through a pointer).
//! Needs a host `cc` for the link.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

#[test]
fn vectors_cross_between_our_functions_and_the_pins_in_every_pairing() {
    cross("vector_abi", "c");
}

#[test]
fn vectors_in_a_variable_argument_list_cross_in_every_pairing() {
    cross("vector_abi_variadic", "c");
}

#[test]
fn vectors_beside_aggregates_cross_in_every_pairing() {
    cross("vector_abi_struct", "c");
}

/// Vectors narrower than a register, which C cannot pass: a register read or
/// written as one was refused ("a <8 x i8> value").
#[test]
fn narrow_vectors_cross_in_every_pairing() {
    cross("vector_abi_narrow", "ll");
}

/// `name`_callee and `name`_main of `kind` (`c` or `ll`), built by ours and by
/// the pin's clang in every pairing at -O0 to -O3; the program prints
/// `name`.out.
fn cross(
    name: &str,
    kind: &str,
) {
    let llc = tools::llc();
    let clang = tools::require("LLRM_PIN_CLANG").expect("the pin's clang");
    let dir = scratch::dir(name);
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c");
    let expected = std::fs::read_to_string(tests.join(format!("{name}.out"))).unwrap();
    let compile = |ours: bool, level: &str, source: &str, object: &Path| {
        let run = if ours && kind == "ll" {
            Command::new(&llc).args(["-m64", level, "-o"]).arg(object).arg(tests.join(source)).output().unwrap()
        } else if ours {
            tools::cc("x86_64-linux")
                .env("LLRM_LLC", &llc)
                .args(["-m64", "-fno-pic", level, "-w", "-c", "-o"])
                .arg(object)
                .arg(tests.join(source))
                .output()
                .unwrap()
        } else {
            Command::new(&clang)
                .args(["-fno-pic", "-O1", "-w", "-c", "-o"])
                .arg(object)
                .arg(tests.join(source))
                .output()
                .unwrap()
        };
        assert!(
            run.status.success(),
            "{source} by {} at {level}: {}",
            if ours { "ours" } else { "clang" },
            String::from_utf8_lossy(&run.stderr)
        );
    };
    for level in ["-O0", "-O1", "-O2", "-O3"] {
        for (callee_ours, main_ours) in [(true, false), (false, true), (true, true)] {
            let (callee, main) = (dir.join("callee.o"), dir.join("main.o"));
            compile(callee_ours, level, &format!("{name}_callee.{kind}"), &callee);
            compile(main_ours, level, &format!("{name}_main.{kind}"), &main);
            let exe = dir.join("a.out");
            let link = Command::new("cc")
                .args(["-static", "-no-pie", "-o"])
                .arg(&exe)
                .arg(&callee)
                .arg(&main)
                .output()
                .unwrap();
            assert!(link.status.success(), "{}", String::from_utf8_lossy(&link.stderr));
            let out = Command::new(&exe).output().unwrap();
            assert_eq!(
                String::from_utf8_lossy(&out.stdout),
                expected,
                "callee by {} and main by {} at {level}",
                if callee_ours { "ours" } else { "clang" },
                if main_ours { "ours" } else { "clang" }
            );
        }
    }
}
