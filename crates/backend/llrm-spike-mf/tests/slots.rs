//! `share_slots` found no slot-to-slot copy in m68k's reload shape
//! `[Def, Imm(0), Frame]`: the copy's two slots stayed two and a seed-1 style
//! `movem.l (16,%sp),%d0; movem.l %d0,(16,%sp)` pair reached the output.

mod common;

use common::{op, v};
use llrm_spike_mf::spill::{share_slots, share_slots_counting};
use llrm_spike_mf::{Block, MFunction, Operand};

fn store(
    reg: u32,
    slot: i32,
) -> llrm_spike_mf::Inst {
    op("store", vec![Operand::Imm(0), Operand::Frame(slot), Operand::Use(v(reg))])
}

fn reload(
    reg: u32,
    slot: i32,
) -> llrm_spike_mf::Inst {
    op("reload", vec![Operand::Def(v(reg)), Operand::Imm(0), Operand::Frame(slot)])
}

#[test]
fn a_copy_between_slots_in_the_offset_shape_shares_one_slot_and_goes() {
    let mut function = MFunction::new("f");
    function.classes = vec![(); 3];
    function
        .blocks
        .push(
            Block {
                id: 0,
                insts: vec![store(0, 1), reload(1, 1), store(1, 2), reload(2, 2), op("use", vec![Operand::Use(v(2))])],
                phis: vec![],
            },
        );
    let mut slots = vec![(1, ()), (2, ())];
    share_slots(&mut function, &mut slots);
    assert_eq!(slots.len(), 1, "the copy's slots are one");
    let kinds: Vec<_> = function.blocks[0].insts.iter().map(|inst| format!("{:?}", inst.kind)).collect();
    assert_eq!(kinds.len(), 3, "the copy moves nothing: {kinds:?}");
}

/// m68k's `cmpi.b #k, (3,%sp)` read a spilled byte and named no register, so
/// slot sharing took it for no access: two slots live together were joined and
/// the compare read the other value (or, renumbering skipping it, a slot with
/// no store: "an unknown frame index").
#[test]
fn a_read_folded_into_an_instruction_with_no_register_keeps_its_slot_live() {
    let fold = |slot| {
        let mut inst = op("cmpi", vec![Operand::Imm(5), Operand::Imm(3), Operand::Frame(slot)]);
        inst.may_load = true;
        inst
    };
    let mut function = MFunction::new("f");
    function.classes = vec![(); 2];
    function.blocks.push(Block { id: 0, insts: vec![store(0, 1), store(1, 2), fold(1), fold(2)], phis: vec![] });
    let mut slots = vec![(1, ()), (2, ())];
    share_slots(&mut function, &mut slots);
    assert_eq!(slots.len(), 2, "two values live at once share a slot");
}

/// m68k reads a byte of a reloaded dword by naming a lane of its register, so
/// the reload's value shows no operand of the later read: the copy's reload
/// and its store back to the shared slot were taken for the only mentions and
/// the reload went (`main` of the QB synth harness stored the high word of
/// `__umoddi3`'s result in place of the byte). `by_lane` counts those reads.
fn instructions_left_of_a_copy(by_lane: usize) -> usize {
    let mut function = MFunction::new("f");
    function.classes = vec![(); 3];
    let insts = vec![store(0, 1), reload(1, 1), store(1, 2), reload(2, 2), op("use", vec![Operand::Use(v(2))])];
    function.blocks.push(Block { id: 0, insts, phis: vec![] });
    let mut slots = vec![(1, ()), (2, ())];
    let lanes = [(v(1), by_lane)].into_iter().filter(|(_, count)| *count > 0).collect();
    share_slots_counting(&mut function, &mut slots, &lanes);
    function.blocks[0].insts.len()
}

#[test]
fn a_reload_read_by_lane_keeps_its_load_when_its_store_back_goes() {
    assert_eq!(instructions_left_of_a_copy(0), 3, "nothing reads the reload: it and the store back go");
    assert_eq!(instructions_left_of_a_copy(1), 4, "a lane read keeps the reload");
}
