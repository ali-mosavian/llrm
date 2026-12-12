//! `x + usubo(a, b).borrow` is `sub; adc` (the pin's `getAsCarry` takes the
//! borrow of USUBO). The combiner took only UADDO's carry, so every m32/m64
//! compile kept `xor; sub; setb; add; add`. Needs `LLRM_LLC`.

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn assembly(target: &str) -> String {
    let run = tools::cc(target)
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-S", "-o", "-", "-fno-unwind-tables"])
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/usubo_borrow_added.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    String::from_utf8_lossy(&run.stdout).into_owned()
}

#[test]
fn a_borrow_added_to_a_sum_is_adc_on_m32() {
    let text = assembly("x86_32-linux");
    assert!(text.contains("adc ") && !text.contains("setb"), "{text}");
}

#[test]
fn a_borrow_added_to_a_sum_is_adc_on_m64() {
    let text = assembly("x86_64-linux");
    assert!(text.contains("adc") && !text.contains("setb"), "{text}");
}
