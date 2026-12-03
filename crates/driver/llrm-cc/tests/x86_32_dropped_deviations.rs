//! Two m32 deviations dropped on their measured cost: SZ1-HOT (+23 B net at
//! -Os) and FMULADD-SPLIT (+97 B and 3.8% instructions at -O1). Each test fails
//! with its deviation back. Needs `LLRM_LLC`.

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

/// The listing of `function` in `tests/c/{source}` at `level`.
fn listing(
    source: &str,
    level: &str,
    function: &str,
) -> String {
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-march=i486", level, "-w", "-ffreestanding", "-S", "-o", "/dev/stdout"])
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c").join(source))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let all = String::from_utf8_lossy(&run.stdout).into_owned();
    let body = all.split_once(&format!("\n{function} proc")).expect("the function").1;
    body.split_once(&format!("\n{function} endp")).expect("its end").0.to_owned()
}

#[test]
fn a_hot_site_keeps_the_size_bound_at_os() {
    let f = listing("m32_os_hot_site_keeps_the_call.c", "-Os", "f");
    assert_eq!(f.matches("call mix").count(), 2, "{f}");
}

#[test]
fn an_invariant_product_of_a_fmuladd_stays_in_the_loop_as_the_pins_does() {
    let bench = listing("m32_fmuladd_stays_whole_o1.c", "-O1", "bench");
    // the inner loop: from the label above the load of `x[i]` to its branch
    // back
    let (head, tail) = bench.split_once("fld tbyte").expect("the load of x[i]");
    let inner = format!("{}{}", head.rsplit_once("\nL").expect("a loop").1, tail.split_once("jne").expect("its end").0);
    assert!(inner.contains("fmul"), "{bench}");
}
