//! `switch (c)` on a loop-carried `unsigned char` compared the zero extension,
//! `mov esi, edx; and esi, 255; cmp esi, 40` (m64: `cmp ecx, 40`), where the
//! pin narrows the compare to `cmp dl, 40` (`SimplifySetCC`, "perform the
//! comparison on the input"). Needs `LLRM_PIN_CLANG` and a built llrm-llc.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "int f(unsigned char c, int n)\n{\n    int s = 0;\n    for (; n; n--) {\n        switch (c) {\n        case 2: s += 5; break;\n        case 40: s += 9; break;\n        }\n        c += 3;\n    }\n    return s;\n}\n";

/// The listing of `SOURCE` at -O2, with `flags` for the target.
fn listing(
    target: &str,
    flags: &[&str],
) -> String {
    let dir = scratch::dir(&format!("narrow-zext-{target}"));
    std::fs::write(dir.join("c.c"), SOURCE).unwrap();
    let run = tools::cc(target)
        .env("LLRM_LLC", tools::llc())
        .args(flags)
        .args(["-O2", "-w", "-fno-vectorize", "-fno-unroll-loops", "-S", "-masm=intel", "-o"])
        .arg(dir.join("c.s"))
        .arg(dir.join("c.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(dir.join("c.s")).unwrap()
}

/// The operand of the compare against 40 (the first of the two cases).
fn compared_with_40(listing: &str) -> String {
    let line = listing.lines().map(str::trim).find(|line| line.starts_with("cmp ") && line.ends_with(", 40"));
    line.unwrap_or_else(|| panic!("no compare against 40:\n{listing}")).to_owned()
}

fn is_byte_register(operand: &str) -> bool {
    matches!(operand, "al" | "bl" | "cl" | "dl" | "sil" | "dil") || (operand.starts_with('r') && operand.ends_with('b'))
}

fn assert_narrow(
    target: &str,
    flags: &[&str],
) {
    let listing = listing(target, flags);
    let line = compared_with_40(&listing);
    let operand = line.trim_start_matches("cmp ").split(',').next().unwrap();
    assert!(is_byte_register(operand), "{target}: the byte is compared wide, `{line}`:\n{listing}");
}

#[test]
fn test_m32_o2_a_switch_on_a_byte_compares_the_byte() {
    if tools::require("LLRM_PIN_CLANG").is_some() {
        assert_narrow("x86_32-linux", &["-m32", "-march=i486", "-fno-pic"]);
    }
}

#[test]
fn test_m64_o2_a_switch_on_a_byte_compares_the_byte() {
    if tools::require("LLRM_PIN_CLANG").is_some() {
        assert_narrow("x86_64-linux", &["-m64", "-fPIE"]);
    }
}
