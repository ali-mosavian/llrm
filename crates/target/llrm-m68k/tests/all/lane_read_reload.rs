//! A reload of a byte value, stored back to its slot, was dropped when a later
//! instruction read the byte by its lane: `drop_self_copies` counted the
//! reload's own two operands and saw no reader. `main` stored the high word of
//! `__umoddi3`'s result (0) in place of the byte (the QB synth harness summed
//! 6b45933e, not 8665fae2).
//!
//! The fixture shifts values left and right by constants. The pin folds that
//! pair to one shift and a mask (`visitSRL`); the byte then stays in a
//! register and the repro no longer spills it, so this fixture stops reaching
//! the bug there (fix reverted: it passes). The premise names the structure,
//! not a register; `llrm-spike-mf/tests/slots.rs` holds the check that does
//! not depend on the allocator's luck.

use llrm_m68k::driver::{Level, assembly, cpu_of};

const IR: &str = include_str!("../fixtures/lane_read_reload.ll");

/// Where a register's value came from since the last `__umoddi3` call.
#[derive(Clone, Copy)]
enum Written {
    Reload,
    Other,
}

/// The byte stores of a register after a `__umoddi3` call: how many store a
/// register the code reloaded from the frame (the shape the bug needs), and
/// those that store `%d0` with no write since the call, the high word of
/// the result, which the IR never reads.
fn byte_stores_after_calls(asm: &str) -> (usize, Vec<String>) {
    let (mut reloaded, mut stale) = (0, Vec::new());
    let mut written = std::collections::BTreeMap::new();
    let mut after_call = false;
    for line in asm.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('.')) {
        if line.ends_with(':') || line.starts_with('b') {
            after_call = false;
            continue;
        }
        let (op, operands) = line.split_once('\t').unwrap_or((line, ""));
        let operands: Vec<&str> = operands.split(", ").collect();
        if op == "jsr" {
            after_call = operands[0] == "__umoddi3";
            written.clear();
        } else if after_call && op == "movem.l" {
            after_call = false;
        } else if after_call {
            if op == "move.b" && operands.len() == 2 && operands[0].starts_with("%d") && !operands[1].starts_with("%d")
            {
                match written.get(operands[0]) {
                    Some(Written::Reload) => reloaded += 1,
                    Some(Written::Other) => {}
                    None if operands[0] == "%d0" => stale.push(line.to_owned()),
                    None => {}
                }
            }
            if let Some(dest) = operands.last().filter(|dest| dest.starts_with("%d")) {
                let from_frame = op.starts_with("move") && operands.len() == 2 && operands[0].contains("%sp)");
                written.insert(dest.to_string(), if from_frame { Written::Reload } else { Written::Other });
            }
        }
    }
    (reloaded, stale)
}

#[test]
fn a_byte_read_by_lane_keeps_its_reload() {
    let out = assembly(IR, cpu_of("68000").unwrap(), Level::O0).expect("compiles");
    // premise: the shape the check reads is there
    assert!(out.matches("jsr\t__umoddi3").count() >= 3, "no direct __umoddi3 calls:\n{out}");
    let (reloaded, stale) = byte_stores_after_calls(&out);
    assert!(reloaded > 0, "no byte store of a register reloaded after a call:\n{out}");
    assert!(stale.is_empty(), "stored the call's %d0, not the reloaded byte: {stale:?}\n{out}");
}
