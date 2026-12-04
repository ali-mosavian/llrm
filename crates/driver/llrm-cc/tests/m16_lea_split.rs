//! `x + y + 1` at m16 -Os stays the pin's `lea` (an in-place `FixupLEAs` split
//! to `add; inc` was dropped: 0 B over the 234 programs of `tools/os_bytes.py`,
//! where it had been 5 B over 3 objects). Needs the pinned clang
//! (`LLRM_PIN_CLANG`) and the Open Watcom headers (tools/ow-fetch.sh).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

#[test]
fn a_sum_plus_one_is_the_pins_lea_at_m16_os() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let dir = scratch::dir("m16leasplit");
    std::fs::write(dir.join("d.c"), "long f(long a, long b) { return a + b + 1; }\n").unwrap();
    let run = tools::cc("x86_16-wat")
        .env("LLRM_LLC", tools::llc())
        .args(["-Os", "-w", "-S", "-o"])
        .arg(dir.join("d.s"))
        .arg(dir.join("d.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(dir.join("d.s")).unwrap();
    assert!(text.contains("lea "), "the sum is split into add and inc:\n{text}");
}
