//! A loaded byte tested against zero and also widened for the hit block was
//! `movzx edi, byte [hit+bx]; test edi, edi` at m16 -O2: two operand-size
//! prefixes on the hot path of bench/grep~bounds (+1.9% clocks, 8.8% priced
//! over Open Watcom's `cmp byte ptr [..], 0`). `ree` had put a `zext` beside
//! the load, so `extload` widened the compare; the pin keeps the byte test.
//! Needs the pinned clang (`LLRM_PIN_CLANG`) and the Open Watcom headers.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "unsigned char hit[80], nxt[2560], classof[256];
#define CK(i, n) ((unsigned)(i) < (n) ? (i) : (ebnd(), 0))
void ebnd(void) {}
long f(const unsigned char *b, int n, long sum)
{
    int s = 0, i;
    for (i = 0; i < n; ++i) {
        s = nxt[CK(s * 32 + classof[b[i]], 2560)];
        if (hit[CK(s, 80)])
            sum = ((sum << 1) + i + hit[CK(s, 80)]) & 0x1FFFFFFFL;
    }
    return sum;
}
";

#[test]
fn a_loaded_byte_compared_with_zero_is_not_tested_as_a_double_word_at_m16() {
    if !tools::needs("x86_16-wat") {
        return;
    }
    let dir = scratch::dir("m16bytetest");
    std::fs::write(dir.join("t.c"), SOURCE).unwrap();
    let run = tools::cc("x86_16-wat")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-march=i486", "-w", "-S", "-o"])
        .arg(dir.join("t.s"))
        .arg(dir.join("t.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(dir.join("t.s")).unwrap();
    let wide = text
        .lines()
        .find(
            |line| {
                let mut words = line.split_whitespace();
                words.next() == Some("test") && line.contains(" e")
            },
        );
    assert!(wide.is_none(), "the byte is tested as a double word: {wide:?}\n{text}");
}
