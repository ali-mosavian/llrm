//! `-mllvm -unroll-runtime=0|1` (LLVM's cl::opt, `UP.Runtime` over the
//! target's) at x86-64 -O3: the inner loop of `dense` is unrolled at run time
//! by default (a remainder loop and a body of four), `=0` leaves it rolled
//! (about half the code), `=1` is the default. Before the option the flag was
//! refused: "unknown -mllvm option". Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn lines(extra: &[&str]) -> usize {
    let dir = scratch::dir(&format!("unroll-runtime{}", extra.join("")));
    let out = dir.join("a.s");
    let run = tools::cc("x86_64-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-m64", "-fno-pic", "-O3", "-w", "-S"])
        .args(extra)
        .arg("-o")
        .arg(&out)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/unroll_runtime_option.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{extra:?}: {}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(out).unwrap().lines().filter(|line| line.starts_with("    ")).count()
}

#[test]
fn unroll_runtime_zero_keeps_the_loop_rolled_and_one_is_the_default() {
    let default = lines(&[]);
    let on = lines(&["-mllvm", "-unroll-runtime=1"]);
    let off = lines(&["-mllvm", "-unroll-runtime=0"]);
    assert_eq!(default, on, "=1 is the target's default here");
    assert!(off * 10 < default * 6, "=0 leaves the loop rolled: {off} instructions against {default}");
}
