//! x86-32 -O1: the target's byte price at speed counts, as at -O2. Multiplies
//! are the pin's `imul` (#11225). Needs the Open Watcom tree
//! (tools/ow-fetch.sh) and `LLRM_LLC`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const PRIMES: &str = "long f(int n)\n{\n    int i, d, count = 0;\n    for (i = 2; i < n; ++i) { for (d = 2; d * d <= i; ++d) if (i % d == 0) break; if (d * d > i) ++count; }\n    return count;\n}\n";
const FIR: &str = "static short x[512], coef[16];\nlong f(long n)\n{\n    long i, k, sum = 0; unsigned long s = 17;\n    for (i = 0; i < 16; ++i) coef[i] = (short)(i * 100 - 700);\n    for (i = 0; i < n + 16; ++i) { s = s * 1103515245ul + 12345ul; x[i] = (short)((s >> 16) & 0xFFF); }\n    for (i = 0; i < n; ++i) { long acc = 0; for (k = 0; k < 16; ++k) acc += (long)x[i + k] * coef[k]; sum += acc >> 8; }\n    return sum;\n}\n";
const MASKED: &str = "long f(int n)\n{\n    int i, x = 1;\n    long s = 0;\n    for (i = 0; i < n; ++i) { x = (x * 5 + i) & 0xFFFF; s += x; }\n    return s;\n}\n";
const SOURCE: &str = "long f(long n)\n{\n    long i, y1 = 0, y2 = 0, sum = 0;\n    for (i = 0; i < n; ++i) {\n        long y = (i * 1024 + y1 * 1600 - y2 * 700) >> 10;\n        y2 = y1; y1 = y; sum += y;\n    }\n    return sum;\n}\n";

fn compile(
    source: &str,
    extra: &[&str],
) -> String {
    let llc = tools::llc();
    let dir = scratch::dir(&format!("o1-speed-{}-{}", extra.len(), source.len()));
    std::fs::write(dir.join("d.c"), source).unwrap();
    let run = tools::cc("x86_32-wat")
        .env("LLRM_LLC", llc)
        .args(["-O1", "-w", "-S", "-march=i486"])
        .args(extra)
        .arg("-o")
        .arg(dir.join("d.s"))
        .arg(dir.join("d.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(dir.join("d.s")).unwrap()
}

/// A recurrence's two multiplies by constants stay `imul`, as `clang -m32
/// -march=i486 -O1` leaves them. They were priced chains before #11225.
#[test]
fn at_o1_constant_multiplies_are_the_pins_imul() {
    if !tools::needs("x86_32-wat") {
        return;
    }
    let text = compile(SOURCE, &[]);
    assert_eq!(text.matches("imul").count(), 2, "not the pin's two `imul`:\n{text}");
}

/// x_primes -O1: gcc peels the `d = 2` trip (`i % 2` is `test bl, 1`); ours ran
/// a `div` for it, 1,196 of 6,733 `div`s of 40 clk: 437,480 clk against
/// gcc's 396,675.
#[test]
fn at_o1_the_first_trip_of_a_loop_with_constant_entry_values_is_peeled() {
    if !tools::needs("x86_32-wat") {
        return;
    }
    let text = compile(PRIMES, &[]);
    assert!(
        text.lines().any(|line| line.trim().starts_with("test") && line.trim().ends_with(", 1")),
        "no `i % 2` as a test:\n{text}"
    );
}

/// A word mask is the pin's `movzx` (`clang -m32 -march=i486 -O1`). Writing it
/// `and r, mask` (gcc's tuning, the dropped ZEXT-AND) ran the same
/// instructions and cost QB m32 +540 B.
#[test]
fn at_o1_a_word_mask_is_the_pins_movzx() {
    if !tools::needs("x86_32-wat") {
        return;
    }
    let text = compile(MASKED, &[]);
    assert!(
        text.contains("movzx"),
        "the mask is not the pin's `movzx`:
{text}"
    );
}

/// x_fir -O1: the 16-trip tap loop stayed rolled (its copies were larger than
/// the loop), so each trip paid an `imul` by a coefficient read from memory:
/// 220,085 clk against gcc -O1's 212,662. Priced by its clocks, as at -O2, the
/// copies take the coefficients as constants.
#[test]
fn at_o1_a_loop_of_sixteen_trips_is_unrolled_when_the_clocks_pay() {
    if !tools::needs("x86_32-wat") {
        return;
    }
    let folded = |text: &str| {
        text.lines().filter(|line| line.trim().starts_with("imul") && line.trim().ends_with(", 700")).count()
    };
    let pin = compile(FIR, &["-fno-llrm-speed-rate"]);
    assert_eq!(folded(&pin), 0, "premise: the loop stays rolled without the rate:\n{pin}");
    let text = compile(FIR, &[]);
    assert!(folded(&text) > 0, "no `imul` by a constant coefficient:\n{text}");
}
