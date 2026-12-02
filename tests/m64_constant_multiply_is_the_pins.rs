//! At m64 a constant multiply is the pin's `combineMul`, not an `imul` kept on
//! a tie.

mod common;

const CONSTANTS: [u32; 24] =
    [3, 5, 6, 7, 9, 10, 11, 12, 14, 15, 17, 18, 20, 24, 25, 28, 36, 40, 45, 63, 72, 75, 100, 257];

fn listing(level: &str) -> String {
    let scratch = tempfile::tempdir().unwrap();
    let directory = scratch.path();
    let source: String = CONSTANTS.iter().map(|c| format!("int m{c}(int x) {{ return x * {c}; }}\n")).collect();
    std::fs::write(directory.join("a.c"), source).unwrap();
    let output =
        common::cc::llrm_c().current_dir(directory).args(["-m64", level, "-S", "-o", "a.s", "a.c"]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    std::fs::read_to_string(directory.join("a.s")).unwrap()
}

/// SD447 kept `imul` for 21 of these 24 constants at m64 -O2 (`x * 10` was
/// `imul eax, edi, 10`; the pin has `add; lea`), and cost QB word_compares one
/// `cmp` (an `imul 257` kept the ADC's flags clobbered, +196 executed
/// instructions).
///
/// The pin: `clang -target x86_64-linux-gnu -O2 -fno-pic -c` on the same source
/// keeps 2 `imul`, 75 and 100 (llvm d1106deb71cc `combineMul`, 24 functions).
#[test]
fn the_pins_two_imuls_of_the_24_constants_are_all_m64_keeps() {
    for level in ["-O2", "-O3"] {
        let text = listing(level);
        let kept: Vec<&str> = text.lines().map(str::trim).filter(|line| line.starts_with("imul ")).collect();
        assert_eq!(kept.len(), 2, "{level}: {kept:?}");
        assert!(kept.iter().any(|line| line.ends_with(", 75")), "{level}: {kept:?}");
        assert!(kept.iter().any(|line| line.ends_with(", 100")), "{level}: {kept:?}");
    }
}
