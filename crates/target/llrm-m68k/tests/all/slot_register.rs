//! A byte value spilled while an address register is free went to a frame
//! slot (`move.b %d2,(4,%sp)`, 4 B and 16 clocks a side at the 68000), where
//! gcc keeps it in `a0` (`movea.l %d2,%a0`, 2 B and 4 clocks):
//! known_loads_walks -Os, 92 frame references to gcc's 25 (DEVIATE SLOT-REG,
//! `src/slotreg.rs`). Since #9994 (M68K-ONE-BUILD) a speed build was built
//! once with the pass off: known_loads_walks -O2 68000 `f` kept 152 frame
//! references and no address register (gcc: 69 moves into a0-a2).

use llrm_m68k::compile::{Options, text_with};
use llrm_m68k::dagisel::hooks::Cpu;

const IR: &str = include_str!("../fixtures/slot_register.ll");

fn asm(slot_registers: bool) -> String {
    build(slot_registers, true)
}

fn build(
    slot_registers: bool,
    size: bool,
) -> String {
    let module = llrm_mir::parse::module(IR).expect("parses");
    let options = Options { short: true, size, slot_registers, ..Options::default() };
    text_with(&module, "f", Cpu::M68000, options).expect("compiles")
}

fn frame_references(text: &str) -> usize {
    text.lines().filter(|line| line.contains(",%sp)") && !line.trim_start().starts_with("lea")).count()
}

#[test]
fn a_spilled_byte_lives_in_a_free_address_register() {
    let off = asm(false);
    let on = asm(true);
    assert!(frame_references(&off) > 0, "premise: the build spills\n{off}");
    assert!(frame_references(&on) < frame_references(&off), "{on}");
    assert!(on.contains("%a0") || on.contains("%a1"), "{on}");
    assert!(frame_size(&on) < frame_size(&off), "a slot in a register still has a frame slot\n{on}");
}

#[test]
fn a_speed_build_keeps_a_spilled_byte_in_an_address_register() {
    let off = build(false, false);
    let on = build(true, false);
    assert!(frame_references(&off) > 0, "premise: the build spills\n{off}");
    assert!(frame_references(&on) < frame_references(&off), "{on}");
    assert!(on.contains("%a0") || on.contains("%a1"), "{on}");
}

/// The bytes the prologue's `lea (-N,%sp),%sp` opens.
fn frame_size(text: &str) -> i32 {
    text.lines()
        .find_map(|line| line.trim_start().strip_prefix("lea\t(-")?.split(',').next()?.parse().ok())
        .unwrap_or(0)
}

/// `pack_ref` at -O1 (spill_store_order): a build with a slot in `a2` came out
/// 6 B larger and 0.5% slower than with the pass off, because the trials that
/// choose between two builds saw one that had moved a slot and one that had
/// not.
#[test]
fn the_pass_never_makes_a_function_larger_at_o1() {
    use llrm_m68k::compile::items_bytes;
    use llrm_m68k::driver::{Level, cpu_of, lowered_for};
    let ir = include_str!("../fixtures/slot_register_trial.ll");
    let cpu = cpu_of("68000").unwrap();
    let module = lowered_for(ir, cpu, Level::O1).expect("lowers");
    let bytes = |slot_registers: bool| {
        let options = Options { strict: true, mid_end: false, slot_registers, ..Options::default() };
        items_bytes(&llrm_m68k::compile::items_with(&module, "pack_ref", cpu, options).expect("builds"))
    };
    assert!(bytes(true) <= bytes(false), "on {} off {}", bytes(true), bytes(false));
}
