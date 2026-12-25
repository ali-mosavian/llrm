//! `x + 256` on a long stepped the second byte in place (`inx`), which leaves
//! no carry, and the word above read one: 0xFF00 + 256 was 0 and not 0x10000,
//! and `x - 256` borrowed from whatever the carry held. A step is for the top
//! word of a sum only.

mod common;

use common::pipeline::datalayout;
use llrm_6502::driver::{Level, Request, assembly};

/// Constants that step one byte, or the bytes round it.
const BY: [u64; 11] = [
    1,
    0xFF,
    0x100,
    0x200,
    0xFF00,
    0x1_0000,
    0x100_0000,
    0x1_0000_0000,
    0x100_0000_0000,
    0xFFFF_FFFF_FFFF_FFFF,
    0xFFFF_FFFF_FFFF_FF00,
];

/// Values a step carries out of, borrows into, or leaves the other bytes of.
const VALUES: [u64; 8] = [0, 0xFF, 0x100, 0xFF00, 0xFFFF, 0xFFFF_FF00, 0x1234_0000_0000_0080, 0xFFFF_FFFF_FFFF_FFFF];

/// The registers a value arrives and returns in, its low byte first.
const PLACES: [&str; 8] = ["a", "x", "rc2", "rc3", "rc4", "rc5", "rc6", "rc7"];

/// The first of `VALUES` op `BY`, with the carry clear and set before the call,
/// that `bits`-wide functions built at `level` get wrong.
fn first_wrong(
    op: &str,
    bits: u32,
    level: Level,
) -> Option<String> {
    let mask = u64::MAX >> (64 - bits);
    let steps: Vec<u64> = BY.into_iter().map(|by| by & mask).filter(|by| *by != 0).collect();
    let functions: String = steps
        .iter()
        .enumerate()
        .map(|(at, by)| {
            format!("define i{bits} @f{at}(i{bits} %x) {{\n  %r = {op} i{bits} %x, {by}\n  ret i{bits} %r\n}}\n")
        })
        .collect();
    let ir = format!("target datalayout = \"{}\"\n{functions}", datalayout());
    let text = assembly(&ir, &Request::new(level)).unwrap_or_else(|why| panic!("{why}"));
    // the equates are the platform's, `run_with` states them
    let text: String = text
        .lines()
        .filter(|line| !line.starts_with("rc") || !line.contains(" = $"))
        .map(|l| format!("{l}\n"))
        .collect();

    let places = &PLACES[..bits as usize / 8];
    let byte = |value: u64, at: usize| value >> (8 * at) & 0xFF;
    let (mut main, mut cases) = (String::new(), Vec::new());
    for (f, by) in steps.iter().enumerate() {
        for x in VALUES.map(|x| x & mask) {
            let want = if op == "add" { x.wrapping_add(*by) } else { x.wrapping_sub(*by) } & mask;
            for carry in ["clc", "sec"] {
                cases.push(format!("{op} i{bits} {x:#x}, {by:#x} after {carry}"));
                let case = cases.len();
                for (at, place) in places.iter().enumerate().skip(2) {
                    main += &format!("  lda #{}\n  sta {place}\n", byte(x, at));
                }
                main += &format!("  ldx #{}\n  lda #{}\n  {carry}\n  jsr f{f}\n", byte(x, 1), byte(x, 0));
                for (at, place) in places.iter().enumerate() {
                    main += &match *place {
                        "a" => format!("  cmp #{}\n", byte(want, at)),
                        "x" => format!("  cpx #{}\n", byte(want, at)),
                        cell => format!("  lda {cell}\n  cmp #{}\n", byte(want, at)),
                    };
                    main += &format!("  bne bad{case}\n");
                }
                main += &format!("  beq good{case}\nbad{case}:\n  lda #{case}\n  rts\ngood{case}:\n");
            }
        }
    }
    assert!(cases.len() < 256, "a case is an exit code");
    let name = format!("chained-{op}-{bits}-{level:?}");
    let wrong = common::run_with(&name, &format!("{main}  lda #0\n"), &text);
    (wrong != 0).then(|| format!("{level:?}: {}\n{text}", cases[wrong as usize - 1]))
}

#[test]
fn a_step_of_a_long_carries_into_the_word_above() {
    for level in [Level::O1, Level::O2, Level::Os] {
        for bits in [16, 32, 64] {
            for op in ["add", "sub"] {
                if let Some(wrong) = first_wrong(op, bits, level) {
                    panic!("{wrong}");
                }
            }
        }
    }
}
