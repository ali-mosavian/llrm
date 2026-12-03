//! INLINE-BARS-M32: the -O1 inline bar is 125. At the pin's 225, QB's m32 -O1
//! text was 46,317 B larger and over the best of gcc and clang. Needs
//! `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// A static callee of `ops` operations called twice: between the bars at 40.
fn source(ops: usize) -> String {
    let body: String =
        (0..ops).map(|op| format!("  a {}= b + {};\n", ["+", "^", "-", "|"][op % 4], 3 + 2 * op)).collect();
    format!(
        "static int leaf(int a, int b) {{\n{body}  return a;\n}}\n\
         int f(int x, int y) {{ return leaf(x, y) + leaf(y, x); }}\n"
    )
}

fn calls_leaf(level: &str) -> bool {
    let dir = scratch::dir(&format!("inline-o1-bar{level}"));
    let input = dir.join("a.c");
    let output = dir.join("a.s");
    std::fs::write(&input, source(40)).unwrap();
    let run = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .args([level, "-w", "-march=i486", "-S", "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(&output).unwrap().lines().any(|line| line.contains("call") && line.contains("leaf"))
}

#[test]
fn a_callee_between_the_o1_and_o2_bars_is_a_call_at_o1_only() {
    assert!(!calls_leaf("-O2"), "premise: -O2 inlines it");
    assert!(calls_leaf("-O1"), "-O1 inlined a callee over its bar");
}
