//! `TailDuplicatePass` after allocation copies a computed jump's block until
//! a run copies nothing (TailDuplication.cpp#L98).

mod common;

use common::{branch, op};
use llrm_spike_mf::taildup::tail_duplicate_computed_jumps;
use llrm_spike_mf::{Block, Inst, Kind, MFunction, Operand};

fn jump(to: u32) -> Inst {
    let mut inst = op("jump", vec![Operand::Block(to)]);
    inst.terminator = true;
    inst.barrier = true;
    inst
}

fn table(to: &[u32]) -> Inst {
    let mut inst = op("table", to.iter().map(|&id| Operand::Block(id)).collect());
    inst.terminator = true;
    inst.barrier = true;
    inst
}

fn ret() -> Inst {
    let mut inst = op("ret", vec![]);
    inst.terminator = true;
    inst.barrier = true;
    inst
}

fn work(name: &'static str) -> Inst {
    op(name, vec![])
}

fn layout(blocks: Vec<Vec<Inst>>) -> MFunction<()> {
    let mut function = MFunction::new("f");
    for (id, insts) in blocks.into_iter().enumerate() {
        function.blocks.push(Block { id: id as u32, insts, phis: vec![] });
    }
    function
}

fn tables(function: &MFunction<()>) -> usize {
    function.blocks.iter().flat_map(|block| &block.insts).filter(|inst| inst.kind == Kind::Op("table")).count()
}

fn is_table(inst: &Inst) -> bool {
    inst.kind == Kind::Op("table")
}

/// `q1` and `q2` reach the table through `p`: the first run copies the table
/// into `p`, the second copies `p`, now ending in the table, into `q1` and
/// `q2`. One run left one table; QB's `exec_loop` had 75 `jmp` where the pin
/// has 98.
#[test]
fn a_copy_is_copied_into_its_own_predecessors() {
    let mut function = layout(vec![
        vec![branch(2)],
        vec![work("q1"), jump(3)],
        vec![work("q2"), jump(3)],
        vec![work("p"), jump(4)],
        vec![work("d"), table(&[5, 6])],
        vec![ret()],
        vec![ret()],
    ]);
    assert!(tail_duplicate_computed_jumps(&mut function, 10, &is_table));
    assert_eq!(tables(&function), 2);
}

/// A block over the size is left alone (`MaxDuplicateCount`).
#[test]
fn a_block_over_the_size_is_not_copied() {
    let mut body = vec![work("d"); 10];
    body.push(table(&[3, 4]));
    let mut function = layout(vec![vec![branch(2)], vec![work("q1"), jump(2)], body, vec![ret()], vec![ret()]]);
    assert!(!tail_duplicate_computed_jumps(&mut function, 10, &is_table));
    assert_eq!(tables(&function), 1);
}
