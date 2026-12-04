//! m32 keeps the pin's LSR on a loop with a subloop. Reducing it (LSR-OUTER)
//! turned x_hash's `imul` into a second counter: +16% instructions (17,477
//! against 14,672) for 9% fewer 486 clocks. Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// An outer loop that multiplies its counter, around a probe loop.
const SOURCE: &str = "int keys[256];
void f(int n)
{
    for (int i = 0; i < n; ++i) {
        unsigned slot = (unsigned)i * 2654435761u >> 24;
        while (keys[slot] != -1) slot = (slot + 1) & 255;
        keys[slot] = i;
    }
}
";

#[test]
fn an_outer_loops_multiply_stays_a_multiply_at_m32() {
    let dir = scratch::dir("lsr-outer");
    let input = dir.join("a.c");
    let output = dir.join("a.s");
    std::fs::write(&input, SOURCE).unwrap();
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-march=i486", "-S", "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(&output).unwrap();
    assert!(text.lines().any(|line| line.contains("imul")), "the multiply became a counter:\n{text}");
}
