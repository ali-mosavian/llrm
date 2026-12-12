//! m32 -O1 inlines at the pin's 225 with no byte-rate cut. The cut (row
//! INLINE-BARS-M32) left a callee under the bar a call where the pin inlines
//! it, at more executed instructions (QB wide -0.4%, C corpus -0.33% geomean
//! without it). Needs `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// A static callee of `ops` operations called twice by `caller`.
fn source(
    ops: usize,
    caller: &str,
) -> String {
    let body: String =
        (0..ops).map(|op| format!("  a {}= b + {};\n", ["+", "^", "-", "|"][op % 4], 3 + 2 * op)).collect();
    format!("static int leaf(int a, int b) {{\n{body}  return a;\n}}\n{caller}\n")
}

/// Straight-line calls: the inline saves too little for its bytes.
const ONCE: &str = "int f(int x, int y) { return leaf(x, y) + leaf(y, x); }";
/// Calls in a loop nest: the inline pays for its bytes.
const HOT: &str = "int f(int *v, int n) { int s = 0; for (int i = 0; i < n; ++i) for (int j = 0; j < 8; ++j) \
                   s += leaf(v[j], i) + leaf(i, v[j]); return s; }";

fn calls_leaf(
    name: &str,
    source: String,
    level: &str,
) -> bool {
    let dir = scratch::dir(&format!("inline-o1-bar-{name}{level}"));
    let input = dir.join("a.c");
    let output = dir.join("a.s");
    std::fs::write(&input, source).unwrap();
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

/// Fails with the cut: its bytes do not repay the inline, the pin inlines it.
#[test]
fn o1_inlines_under_the_pins_bar_whatever_the_bytes() {
    assert!(!calls_leaf("once", source(32, ONCE), "-O2"), "premise: -O2 inlines it");
    assert!(!calls_leaf("once", source(32, ONCE), "-O1"), "-O1 kept a call the pin inlines");
}

#[test]
fn o1_inlines_a_hot_callee_under_the_pins_bar() {
    assert!(!calls_leaf("hot", source(24, HOT), "-O1"), "-O1 left a hot callee under 225 a call");
}
