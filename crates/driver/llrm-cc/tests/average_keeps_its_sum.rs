//! The pin averages two values by their bits, `(a & b) + ((a ^ b) >> 1)`, on
//! every target without an average instruction. Where the halved sum is
//! smaller (DEVIATE AVG-SUM) that grew the function: m68k bytes from 18 to
//! 24, an x86-32 `unsigned` from 18 to 20.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// The unsigned averages rounded down, by the width of their values.
const BYTES: &str = "unsigned char f(unsigned char a, unsigned char b) { return (a + b) >> 1; }";
const WORDS: &str = "unsigned short f(unsigned short a, unsigned short b) { return ((unsigned long)a + b) >> 1; }";
const LONGS: &str = "unsigned f(unsigned a, unsigned b) { return ((unsigned long long)a + b) >> 1; }";
/// Signed ones, whose sum needs its operands' signs extended. The 6502's byte
/// is of the bits by DEVIATE 6502-TRUNC-FREE.
const SIGNED_BYTES: &str = "signed char f(signed char a, signed char b) { return (a + b) >> 1; }";
const SIGNED_LONGS: &str = "int f(int a, int b) { return ((long long)a + b) >> 1; }";

/// Whether the average is made of the exclusive or of its operands.
fn by_bits(
    target: &str,
    source: &str,
) -> bool {
    let dir = scratch::dir(&format!("average-{target}-{}", source.len()));
    std::fs::write(dir.join("a.c"), source).unwrap();
    let run =
        tools::cc(target).args(["-Os", "-w", "-S", "-o"]).arg(dir.join("a.s")).arg(dir.join("a.c")).output().unwrap();
    assert!(run.status.success(), "{target}: {}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(dir.join("a.s")).unwrap();
    text.lines()
        .map(|line| line.trim().replace(',', " "))
        .any(
            |line| {
                let words: Vec<_> = line.split_whitespace().collect();
                let [name, operands @ ..] = &words[..] else { return false };
                (name.starts_with("eor") || name.starts_with("xor")) && !zeroes_or_complements(operands)
            },
        )
}

/// `xor a`, `xor r, r` and `eor #$ff`: no exclusive or of two values.
fn zeroes_or_complements(operands: &[&str]) -> bool {
    operands == ["a"] || operands[0].starts_with('#') || matches!(operands, [one, other] if one == other)
}

#[test]
fn an_unsigned_average_rounded_down_stays_a_halved_sum() {
    for (target, sources) in [
        ("x86_32-linux", &[BYTES, WORDS, LONGS][..]),
        ("m68k-68000", &[BYTES, WORDS]),
        ("z80-sdcc", &[BYTES, WORDS]),
        ("6502-sim65", &[BYTES, WORDS]),
    ] {
        if !tools::needs(target) {
            continue;
        }
        for source in sources {
            assert!(!by_bits(target, source), "{target}: {source}");
        }
    }
}

#[test]
fn a_signed_average_extends_no_sign() {
    for (target, source) in [
        ("x86_32-linux", SIGNED_LONGS),
        ("m68k-68000", SIGNED_LONGS),
        ("z80-sdcc", SIGNED_BYTES),
        ("6502-sim65", SIGNED_BYTES),
    ] {
        if tools::needs(target) {
            assert!(by_bits(target, source), "{target}");
        }
    }
}
