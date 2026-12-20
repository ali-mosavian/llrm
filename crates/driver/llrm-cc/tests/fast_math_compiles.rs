//! Every `-ffast-math` compile was refused on every target: clang states
//! `nofpclass(nan inf)` on a function's result and parameters, which the IR
//! reader did not know ("expected a type, found `nofpclass`").

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const TARGETS: &[&str] =
    &["x86_16-dos", "x86_32-linux", "x86_64-linux", "arm64-linux", "m68k-68000", "6502-cc65", "z80-sdcc"];

#[test]
fn a_fast_math_program_compiles_on_every_target() {
    let mut refused = Vec::new();
    for target in TARGETS {
        if !tools::needs(target) {
            continue;
        }
        let dir = scratch::dir(&format!("fast-math-{target}"));
        let source = dir.join("f.c");
        std::fs::write(&source, "double f(double x, double y) { return x * y + x / y; }\n").unwrap();
        let run = tools::cc(target)
            .env("LLRM_LLC", tools::llc())
            .args(["-O2", "-ffast-math", "-S", "-o"])
            .arg(dir.join("f.s"))
            .arg(&source)
            .output()
            .expect("llrm-cc runs");
        if !run.status.success() {
            refused.push(format!("{target}: {}", String::from_utf8_lossy(&run.stderr)));
        }
    }
    assert!(refused.is_empty(), "{}", refused.join("\n"));
}
