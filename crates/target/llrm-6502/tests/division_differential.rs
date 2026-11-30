//! Every 32-bit divide and remainder entry of the runtime against Rust's
//! wrapping integer division, on both CPUs: an edge set (zero, one, minus one,
//! the extremes, powers of two, equal and greater operands) and 2,000
//! pseudo-random pairs of mixed bit lengths, run in one sim65 program per
//! entry. Division by zero is checked where the entry defines it (the
//! unsigned quotient is all ones, the remainder the dividend); a `_byte` entry
//! takes only a divisor of 1 to 255.

use std::path::PathBuf;
use std::process::Command;

use llrm_6502::RUNTIME;
use llrm_6502::emit::equates;
use llrm_6502::platform::{Platform, SIM65};

#[derive(Clone, Copy, PartialEq)]
enum Op {
    Div,
    Mod,
    DivMod,
}

/// The entry `__{u}{op}si{3,4}{family}`; `byte`: a divisor of 1 to 255 only.
struct Entry {
    name: String,
    signed: bool,
    op: Op,
    byte: bool,
}

fn entries() -> Vec<Entry> {
    let mut all = Vec::new();
    for (family, byte) in [
        ("", false),
        ("_fast", false),
        ("_fast_byte", true),
        ("_fast_g", false),
        ("_fast_byte_g", true),
        ("_fast_small", false),
        ("_fast_lean", false),
    ] {
        for signed in [false, true] {
            for (op, stem) in [(Op::Div, "div"), (Op::Mod, "mod"), (Op::DivMod, "divmod")] {
                let digit = if op == Op::DivMod { 4 } else { 3 };
                let name = format!("__{}{stem}si{digit}{family}", if signed { "" } else { "u" });
                // the lean family has no divmod/divide pair except the ones the
                // runtime exports
                if exported(&name) {
                    all.push(Entry { name, signed, op, byte });
                }
            }
        }
    }
    all
}

fn exported(name: &str) -> bool {
    RUNTIME.lines().any(|line| line.trim() == format!(".export {name}"))
}

/// The edge values and the 32 powers of two.
fn edge() -> Vec<u32> {
    vec![
        0,
        1,
        2,
        3,
        0xFF,
        0x100,
        0x101,
        0x7FFF,
        0x8000,
        0xFFFF,
        0x1_0000,
        0x00FF_00FF,
        0x0100_0000,
        0x7FFF_FFFF,
        0x8000_0000,
        0x8000_0001,
        0xFFFF_FFFE,
        0xFFFF_FFFF,
        12_345_678,
        0xDEAD_BEEF,
    ]
}

/// The edge pairs, the powers of two against a few operands, and 2,000
/// fixed-seed random pairs of random bit lengths.
fn pairs() -> Vec<(u32, u32)> {
    let edge = edge();
    let powers: Vec<u32> = (0..32).map(|bit| 1u32 << bit).collect();
    let mut out = Vec::new();
    for &a in &edge {
        for &b in &edge {
            out.push((a, b));
        }
    }
    for &p in &powers {
        for other in [1, 3, 0xFFFF, 0x8000_0000, 0xDEAD_BEEF, 0xFFFF_FFFF] {
            out.push((p, other));
            out.push((other, p));
        }
        out.push((p, p));
    }
    let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..2000 {
        let mut operand = || {
            let bits = (next() % 33) as u32;
            let mask = if bits == 0 { 0 } else { u32::MAX >> (32 - bits) };
            (next() as u32) & mask
        };
        let (a, b) = (operand(), operand());
        out.push((a, b));
    }
    out
}

/// The routine's results as it defines them, or `None` for a pair it does not
/// define.
fn reference(
    entry: &Entry,
    a: u32,
    b: u32,
) -> Option<(u32, u32)> {
    if entry.byte && !(1..=255).contains(&b) {
        return None;
    }
    if b == 0 {
        // the unsigned quotient is all ones and the remainder the dividend; a
        // signed divide by zero is undefined, its remainder is still
        // the dividend
        return match (entry.signed, entry.op) {
            (false, _) => Some((u32::MAX, a)),
            (true, Op::Mod) => Some((0, a)),
            (true, _) => None,
        };
    }
    Some(if entry.signed {
        ((a as i32).wrapping_div(b as i32) as u32, (a as i32).wrapping_rem(b as i32) as u32)
    } else {
        (a / b, a % b)
    })
}

fn bytes_of(
    label: &str,
    values: &[u32],
) -> String {
    let mut text = format!("{label}:\n");
    for value in values {
        text += &format!("  .byte {},{},{},{}\n", value & 0xFF, (value >> 8) & 0xFF, (value >> 16) & 0xFF, value >> 24);
    }
    text
}

/// One program: for each pair, call `entry`, compare A:X:rc2:rc3 (and rc4..rc7
/// for a divide with remainder) with the table; on a mismatch print the pair's
/// index (two bytes) and exit 1.
fn program(
    entry: &Entry,
    cases: &[(u32, u32, u32, u32)],
) -> String {
    let platform = Platform::parse(SIM65).expect("sim65 row");
    let table: Vec<u32> = cases.iter().flat_map(|&(a, b, _, _)| [a, b]).collect();
    let expected: Vec<u32> = cases.iter().flat_map(|&(_, _, q, r)| [q, r]).collect();
    let check_rest = if entry.op == Op::DivMod {
        "  lda rc4\n  ldy #4\n  cmp (pe),y\n  bne fail\n  lda rc5\n  ldy #5\n  cmp (pe),y\n  bne fail\n  lda rc6\n  ldy #6\n  cmp (pe),y\n  bne fail\n  lda rc7\n  ldy #7\n  cmp (pe),y\n  bne fail\n"
    } else {
        ""
    };
    // a remainder-only entry returns the remainder in the value registers
    format!(
        "{equates}.import _putchar\n.export _main\npa = $50\npe = $52\ncnt = $54\nidx = $56\n.segment \"CODE\"\n_main:\n  lda #<pairs\n  sta pa\n  lda #>pairs\n  sta pa+1\n  lda #<results\n  sta pe\n  lda #>results\n  sta pe+1\n  lda #<{n}\n  sta cnt\n  lda #>{n}\n  sta cnt+1\n  lda #0\n  sta idx\n  sta idx+1\nloop:\n  ldy #4\n  lda (pa),y\n  sta rc4\n  iny\n  lda (pa),y\n  sta rc5\n  iny\n  lda (pa),y\n  sta rc6\n  iny\n  lda (pa),y\n  sta rc7\n  ldy #2\n  lda (pa),y\n  sta rc2\n  iny\n  lda (pa),y\n  sta rc3\n  ldy #1\n  lda (pa),y\n  tax\n  dey\n  lda (pa),y\n  jsr {name}\n  ldy #0\n  cmp (pe),y\n  bne fail\n  txa\n  ldy #1\n  cmp (pe),y\n  bne fail\n  lda rc2\n  ldy #2\n  cmp (pe),y\n  bne fail\n  lda rc3\n  ldy #3\n  cmp (pe),y\n  bne fail\n{check_rest}  clc\n  lda pa\n  adc #8\n  sta pa\n  bcc @a\n  inc pa+1\n@a:\n  clc\n  lda pe\n  adc #8\n  sta pe\n  bcc @b\n  inc pe+1\n@b:\n  inc idx\n  bne @c\n  inc idx+1\n@c:\n  lda cnt\n  bne @d\n  dec cnt+1\n@d:\n  dec cnt\n  lda cnt\n  ora cnt+1\n  beq @done\n  jmp loop\n@done:\n  lda #0\n  rts\nfail:\n  lda idx\n  ldx #0\n  jsr _putchar\n  lda idx+1\n  ldx #0\n  jsr _putchar\n  lda #1\n  rts\n.segment \"RODATA\"\n{pairs}{results}\n",
        equates = equates(&platform),
        n = cases.len(),
        name = entry.name,
        pairs = bytes_of("pairs", &table),
        results = bytes_of("results", &expected),
    ) + RUNTIME
}

/// Runs the entry over every pair it defines on `target`; the index of the
/// first pair that differs from the reference, or None.
fn first_mismatch(
    target: &str,
    entry: &Entry,
) -> Option<(u32, u32)> {
    let cases: Vec<(u32, u32, u32, u32)> =
        pairs().into_iter().filter_map(|(a, b)| reference(entry, a, b).map(|(q, r)| (a, b, q, r))).collect();
    // a remainder-only entry's value registers hold the remainder
    let cases: Vec<(u32, u32, u32, u32)> =
        cases.into_iter().map(|(a, b, q, r)| if entry.op == Op::Mod { (a, b, r, 0) } else { (a, b, q, r) }).collect();
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("div-diff-{target}-{}", entry.name));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("p.s"), program(entry, &cases)).unwrap();
    let built = Command::new("cl65")
        .args(["-t", target, "-o"])
        .arg(dir.join("p.bin"))
        .arg(dir.join("p.s"))
        .output()
        .expect("cl65");
    assert!(built.status.success(), "cl65 {}: {}", entry.name, String::from_utf8_lossy(&built.stderr));
    let ran = Command::new("sim65").args(["-x", "4000000000"]).arg(dir.join("p.bin")).output().expect("sim65");
    if ran.status.code() == Some(0) {
        return None;
    }
    let out = ran.stdout;
    assert_eq!(out.len(), 2, "{} on {target}: exit {:?}, output {out:?}", entry.name, ran.status.code());
    let at = usize::from(out[0]) | usize::from(out[1]) << 8;
    let (a, b, _, _) = cases[at];
    Some((a, b))
}

#[test]
fn every_division_entry_matches_wrapping_integer_division_on_both_cpus() {
    let mut wrong = Vec::new();
    for target in ["sim6502", "sim65c02"] {
        for entry in entries() {
            if let Some((a, b)) = first_mismatch(target, &entry) {
                wrong.push(format!("{} on {target}: {a:#010x} / {b:#010x}", entry.name));
            }
        }
    }
    assert!(wrong.is_empty(), "{} entries differ from the reference:\n{}", wrong.len(), wrong.join("\n"));
}
