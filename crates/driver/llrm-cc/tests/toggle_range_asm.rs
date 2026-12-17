//! TOGGLE-RANGE: `is_letter(upcase(c))` in a loop kept a `select` of the case
//! step (arm64: `csel` and a second compare, 10 instructions in the loop; the
//! pin's clang -Os keeps it too). The masked range test is `and 0xdf`, `sub
//! 65`, one compare. Bytes of the 5-line loop, OFF to ON: m16 170 to 162, m32
//! 528 to 520, m64 1000 to 984, arm64 928 to 904.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "typedef unsigned char u8;\n\
static inline u8 upcase(u8 c) { return c >= 'a' && c <= 'z' ? c - ('a' - 'A') : c; }\n\
static inline int is_letter(u8 c) { return (u8)(upcase(c) - 'A') < 26; }\n\
unsigned letters(const char *s, unsigned max) { unsigned n = 0; while (n < max && is_letter((u8)s[n])) n++; return n; }\n";

fn listing(target: &str) -> String {
    let dir = scratch::dir(&format!("toggle-range-{target}"));
    let (c, asm) = (dir.join("a.c"), dir.join("a.s"));
    std::fs::write(&c, SOURCE).unwrap();
    let run = tools::cc(target).args(["-Os", "-w", "-S", "-o"]).arg(&asm).arg(&c).output().unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(&asm).unwrap()
}

#[test]
fn arm64_masks_the_case_bit_and_keeps_no_select() {
    let text = listing("arm64-linux");
    assert!(text.contains("#0xffffffdf"), "{text}");
    assert!(!text.contains("csel"), "{text}");
}

#[test]
fn m64_masks_the_case_bit() {
    assert!(listing("x86_64-linux").contains(", -33"));
}

#[test]
fn m32_masks_the_case_bit() {
    assert!(listing("x86_32-linux").contains(", -33"));
}

#[test]
fn m16_masks_the_case_bit() {
    assert!(listing("x86_16-dos").contains(", -33"));
}
