//! A reload of a byte value, stored back to its slot, was dropped when a later
//! instruction read the byte by its lane: `drop_self_copies` counted the
//! reload's own two operands and saw no reader. `main` stored the high word of
//! `__umoddi3`'s result (0) in place of the byte (the QB synth harness summed
//! 6b45933e, not 8665fae2).

use llrm_m68k::driver::{Level, assembly, cpu_of};

const IR: &str = include_str!("../fixtures/lane_read_reload.ll");

/// The byte stores of `%d0` reached with no write of `%d0` since the last
/// `__umoddi3` call: the IR reads no high word of its result.
fn stale_byte_stores(asm: &str) -> Vec<String> {
    let mut stale = Vec::new();
    let mut after_call = false;
    for line in asm.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('.')) {
        if line.ends_with(':') || line.starts_with('b') {
            after_call = false;
            continue;
        }
        let (op, operands) = line.split_once('\t').unwrap_or((line, ""));
        if op == "jsr" {
            after_call = operands == "__umoddi3";
        } else if after_call {
            if op == "move.b" && operands.starts_with("%d0, ") && !operands.ends_with("%d0") {
                stale.push(line.to_owned());
            }
            if operands.ends_with("%d0") || op == "movem.l" {
                after_call = false;
            }
        }
    }
    stale
}

#[test]
fn a_byte_read_by_lane_keeps_its_reload() {
    let out = assembly(IR, cpu_of("68000").unwrap(), Level::O0).expect("compiles");
    // premise: the shape the check reads is there
    assert!(out.matches("jsr\t__umoddi3").count() >= 3, "no direct __umoddi3 calls:\n{out}");
    assert!(out.contains("move.b\t%d0, (98,"), "the byte store of the repro is gone:\n{out}");
    let stale = stale_byte_stores(&out);
    assert!(stale.is_empty(), "stored the call's %d0, not the reloaded byte: {stale:?}\n{out}");
}
