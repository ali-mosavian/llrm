//! A divide by a constant in a loop at m16 -O2 stayed `idiv` (SD446 weighed its
//! bytes against one execution's clocks; the block frequency never reached the
//! comparator): recmany ran 292554 clocks against 229703 before. Needs the
//! pinned clang (`LLRM_PIN_CLANG`) and the Open Watcom headers (`{ow}`,
//! tools/ow-fetch.sh).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

fn has(
    code: &[u8],
    pattern: &[u8],
) -> bool {
    code.windows(pattern.len()).any(|window| window == pattern)
}

#[test]
fn a_remainder_by_a_constant_in_a_loop_is_not_an_idiv_at_m16_o2() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let dir = scratch::dir("m16divhot");
    std::fs::write(
        dir.join("d.c"),
        "long f(long *a, int n) { long s = 0; int i; for (i = 0; i < n; ++i) s += a[i] % 5 + a[i] % 7; return s; }\n",
    )
    .unwrap();
    let run = tools::cc("x86_16-wat")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-c", "-o"])
        .arg(dir.join("d.o"))
        .arg(dir.join("d.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let code = std::fs::read(dir.join("d.o")).unwrap();
    // `66 f7 /7` is `idiv r32`.
    let idiv = (0xf8..=0xff).any(|modrm| has(&code, &[0x66, 0xf7, modrm]));
    assert!(!idiv, "the loop divides by idiv");
}

/// A remainder by 7 outside any loop at m16 -O2 was an `idiv` (SD446 weighed
/// the divide's bytes at speed): parity qlight ran 2.0% more clocks for 25 B
/// fewer. At speed the pin's clocks decide: the multiply-high sequence.
#[test]
fn a_remainder_by_a_constant_is_not_an_idiv_at_m16_o2() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let dir = scratch::dir("m16divo2");
    std::fs::write(dir.join("d.c"), "long f(long a) { return a % 7; }\n").unwrap();
    let run = tools::cc("x86_16-wat")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-c", "-o"])
        .arg(dir.join("d.o"))
        .arg(dir.join("d.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let code = std::fs::read(dir.join("d.o")).unwrap();
    let idiv = (0xf8..=0xff).any(|modrm| has(&code, &[0x66, 0xf7, modrm]));
    assert!(!idiv, "the remainder is an idiv");
}
