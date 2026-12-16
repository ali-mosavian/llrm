//! `tail_duplicate` asks the loop of each candidate block; it built the whole
//! graph (dominators, post-dominators, loops) per candidate. QB's `synth.c`
//! spent 5.05 Gi, 8.5% of its 68000 -O2 compile, in 698 builds over 24
//! functions.

mod common;

use common::{Two, branch, op};
use llrm_spike_mf::cfg::builds_on_this_thread;
use llrm_spike_mf::taildup::tail_duplicate;
use llrm_spike_mf::{Block, Inst, MFunction};

fn ret() -> Inst {
    let mut inst = op("ret", vec![]);
    inst.terminator = true;
    inst.barrier = true;
    inst
}

/// A run of small conditional blocks, none with a predecessor to copy into.
#[test]
fn a_function_with_nothing_to_copy_builds_its_graph_once() {
    let count = 12u32;
    let mut function = MFunction::<()>::new("f");
    for id in 0..count {
        let insts = vec![op("work", vec![]), branch(id + 2)];
        function.blocks.push(Block { id, insts, phis: vec![] });
    }
    function.blocks.push(Block { id: count, insts: vec![ret()], phis: vec![] });
    function.blocks.push(Block { id: count + 1, insts: vec![ret()], phis: vec![] });
    let before = builds_on_this_thread();
    assert!(!tail_duplicate::<(), Two>(&mut function, 10));
    assert_eq!(builds_on_this_thread() - before, 1, "one graph for {count} candidate blocks");
}
