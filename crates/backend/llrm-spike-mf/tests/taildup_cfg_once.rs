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

fn random_function(seed: u64) -> MFunction<()> {
    let mut state = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let mut next = move |bound: u32| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((state >> 33) as u32) % bound
    };
    let count = 5 + next(10);
    let mut function = MFunction::<()>::new("f");
    for id in 0..count {
        let mut insts: Vec<Inst> = (0..1 + next(2)).map(|_| op("work", vec![])).collect();
        let target = next(count);
        insts.push(match (id + 1 == count, next(3)) {
            (true, _) | (_, 2) => ret(),
            (_, 0) => {
                let mut jump = op("jump", vec![llrm_spike_mf::Operand::Block(target)]);
                jump.terminator = true;
                jump.barrier = true;
                jump
            }
            _ => branch(target),
        });
        function.blocks.push(Block { id, insts, phis: vec![] });
    }
    function
}

/// A graph built once and kept after a copy answered for the blocks as they
/// were: a candidate after a removed block was judged by its old neighbour's
/// loop. The result must equal the one with a fresh graph per candidate.
#[test]
fn a_copy_never_leaves_a_later_candidate_judged_by_a_stale_graph() {
    let mut changed = 0;
    for seed in 0..4000 {
        let mut kept = random_function(seed);
        let mut fresh = kept.clone();
        let a = tail_duplicate::<(), Two>(&mut kept, 3);
        let b = llrm_spike_mf::taildup::tail_duplicate_rebuilding::<(), Two>(&mut fresh, 3);
        assert_eq!((a, &kept), (b, &fresh), "seed {seed}");
        changed += usize::from(a);
    }
    assert!(changed > 100, "only {changed} of 4000 functions copied anything: the test sees too little");
}
