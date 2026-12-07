//! At m64 a 32-bit constant multiply stays an `imul` unless one `lea` does it
//! (DEVIATE SD447).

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

/// The pin makes `lea` pairs and `shl; sub` of 19 of these 24 (`clang -target
/// x86_64-linux-gnu -O2 -fno-pic -c`, d1106deb71cc, keeps 2 `imul`). Following
/// it cost 12 counted cells of the C corpus (`select_of_constants` -O2 157,375
/// -> 177,974 instructions) and grew QB m64 -O2 by 211 B.
#[test]
fn only_a_single_lea_replaces_the_imul_at_m64() {
    for level in ["-O2", "-O3"] {
        let text = listing(level);
        let kept = text.lines().map(str::trim).filter(|line| line.starts_with("imul ")).count();
        assert_eq!(kept, 21, "{level}:\n{text}");
    }
}
