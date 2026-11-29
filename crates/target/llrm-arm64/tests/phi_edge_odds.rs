//! A critical edge is split as the pin does (`SplitCriticalEdge`,
//! MachineBasicBlock.cpp#L1196): the new block lies right after its source, the
//! source's edge to it has the probability of the edge it replaced, and its one
//! edge has probability 1. The block odds are keyed by block, so they follow
//! the blocks when one is placed beside its source: a table keyed by position
//! gave every later block the odds of its neighbour, and a split edge none at
//! all.

use std::collections::BTreeMap;

use llrm_arm64::dag::emit::emit;
use llrm_arm64::dag::function::select_function;
use llrm_arm64::layout::edge_odds;
use llrm_arm64::lir_body::stages::eliminate_phis;
use llrm_arm64::mc::inst::{Inst, Target};
use llrm_arm64::mfunc::{MBlock, MFunc, Op};
use llrm_mir::blockfrequency::BranchProbability;
use llrm_mir::datalayout::DataLayout;

const IR: &str = "target datalayout = \"e-m:o-i64:64-i128:128-n32:64-S128\"\n\
define i64 @f(i64 %n, i1 %c) {\n\
entry:\n  br i1 %c, label %head, label %join\n\
head:\n  %i = phi i64 [ 0, %entry ], [ %next, %head ]\n  %next = add i64 %i, 1\n  %done = icmp eq i64 %next, %n\n  br i1 %done, label %join, label %head\n\
join:\n  %r = phi i64 [ 7, %entry ], [ %next, %head ]\n  ret i64 %r\n}";

/// The loop's entry carries an argument, not a constant, so no copy is sunk
/// onto `entry -> head` and the edge has no block until a hoist wants one.
const HOIST: &str = "target datalayout = \"e-m:e-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128\"\n\
define i64 @f(i64 %n, i1 %c) {\n\
entry:\n  br i1 %c, label %head, label %join\n\
head:\n  %i = phi i64 [ %n, %entry ], [ %next, %head ]\n  %m = mul i64 %i, 81985529216486895\n  %next = add i64 %m, 1\n  %done = icmp eq i64 %next, 0\n  br i1 %done, label %join, label %head\n\
join:\n  %r = phi i64 [ 7, %entry ], [ %next, %head ]\n  ret i64 %r\n}";

type Edges = BTreeMap<(String, String), BranchProbability>;

fn branches(block: &MBlock) -> Vec<String> {
    block
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::I(
                Inst::Branch { target: Target::Label(label), .. }
                | Inst::BranchCond { target: Target::Label(label), .. }
                | Inst::CompareBranch { target: Target::Label(label), .. }
                | Inst::TestBranch { target: Target::Label(label), .. },
            ) => Some(label.clone()),
            _ => None,
        })
        .collect()
}

/// The odds, by the labels of the blocks they join.
fn by_label(
    machine: &MFunc,
    module: &llrm_mir::module::Module,
) -> Edges {
    let layout = DataLayout::parse(module.datalayout.as_deref().unwrap()).unwrap();
    let (_, _, function) = module.functions().find(|(_, global, _)| global.name.as_deref() == Some("f")).unwrap();
    edge_odds(module, function, &layout, machine)
        .into_iter()
        .map(|((from, to), (probability, _))| {
            ((machine.blocks[from as usize].label.clone(), machine.blocks[to as usize].label.clone()), probability)
        })
        .collect()
}

#[test]
fn a_split_edge_keeps_its_probability_and_the_odds_follow_the_blocks() {
    let module = llrm_mir::parse::module(IR).expect("parses");
    let mut machine = emit("f", &select_function(&module, "f").expect("selects"), false).expect("emits");
    let before = by_label(&machine, &module);
    assert!(before.len() >= 3, "the premise: the IR's edges have odds: {before:?}");
    let labels: Vec<String> = machine.blocks.iter().map(|block| block.label.clone()).collect();
    eliminate_phis(&mut machine, false).expect("lowers");
    let after = by_label(&machine, &module);
    let added: Vec<usize> =
        (0..machine.blocks.len()).filter(|&at| !labels.contains(&machine.blocks[at].label)).collect();
    assert!(
        added.len() >= 2,
        "the premise: critical edges were split: {:?}",
        machine.blocks.iter().map(|b| &b.label).collect::<Vec<_>>()
    );
    let mut replaced = 0;
    for &at in &added {
        let edge = &machine.blocks[at].label;
        let (source, source_at) = machine
            .blocks
            .iter()
            .enumerate()
            .find(|(_, block)| branches(block).contains(edge))
            .map(|(source_at, block)| (block.label.clone(), source_at))
            .expect("a block branches to the edge block");
        let target = match &branches(&machine.blocks[at])[..] {
            [target] => target.clone(),
            [] => machine.blocks[at + 1].label.clone(),
            _ => panic!("an edge block has one successor"),
        };
        // Right after the source, or after another edge block of its own.
        assert!(
            (source_at + 1..at).all(|between| added.contains(&between)),
            "{edge} is not beside its source {source}: {:?}",
            machine.blocks.iter().map(|b| &b.label).collect::<Vec<_>>()
        );
        assert_eq!(
            after.get(&(source.clone(), edge.clone())),
            before.get(&(source.clone(), target.clone())),
            "{source} -> {edge}"
        );
        assert_eq!(
            after.get(&(edge.clone(), target.clone())),
            Some(&BranchProbability::get_one()),
            "{edge} -> {target}"
        );
        replaced += 1;
    }
    assert_eq!(replaced, added.len());
    // The edges that were not split keep theirs.
    for ((from, to), probability) in &before {
        if !added.iter().any(|&at| {
            let edge = &machine.blocks[at].label;
            after.contains_key(&(from.clone(), edge.clone())) && after.contains_key(&(edge.clone(), to.clone()))
        }) {
            assert_eq!(after.get(&(from.clone(), to.clone())), Some(probability), "{from} -> {to}");
        }
    }
}

/// A loop entered from a block that also leaves elsewhere gets a preheader on
/// that edge, as the pin's `MachineLICM::getOrCreatePreheader` makes. The
/// selector's ids were a list in block order, so a block the prepass adds or
/// removes gave every later block its neighbour's id (bench `jpeg_single` -O1
/// allocated with the wrong block frequencies: 143 stack reloads in one
/// function against 69, the pin's 50).
#[test]
fn the_odds_still_follow_the_blocks_after_a_preheader_is_made() {
    let module = llrm_mir::parse::module(HOIST).expect("parses");
    let mut machine = emit("f", &select_function(&module, "f").expect("selects"), false).expect("emits");
    let before = by_label(&machine, &module);
    eliminate_phis(&mut machine, false).expect("lowers");
    let lowered = machine.blocks.len();
    let mut small = machine.clone();
    llrm_arm64::licm::make_preheaders(&mut small, true);
    assert_eq!(small.blocks.len(), lowered, "no preheader under optsize (DEVIATE LICM-PREHEADER-OS)");
    llrm_arm64::licm::make_preheaders(&mut machine, false);
    assert!(machine.blocks.len() > lowered, "the premise: a preheader was made ({lowered} blocks)");
    let after = by_label(&machine, &module);
    // The odds an edge has by the original blocks it joins: through an edge
    // block they are the first half's, the second half's is certain.
    let through = |label: &str| -> Option<String> {
        let block = machine.blocks.iter().find(|block| block.label == label)?;
        let [target] = &branches(block)[..] else { return None };
        (!before.keys().any(|(from, _)| from == label)).then(|| target.clone())
    };
    for ((from, to), probability) in &after {
        let expected = match (through(from), through(to)) {
            (Some(_), _) => BranchProbability::get_one(),
            (None, Some(onward)) => *before.get(&(from.clone(), onward.clone())).expect("the edge it replaced"),
            (None, None) => *before.get(&(from.clone(), to.clone())).expect("an edge of the IR"),
        };
        assert_eq!(*probability, expected, "{from} -> {to}: {after:?}");
    }
}

/// `fold` reads its odds by the number a block's label ends in, but the table
/// was keyed by position, which moved once each split edge's block went
/// beside its source: a switch tree (`tests/programs/dispatch.c`, -O2) was laid
/// out by the odds of other blocks and kept two `add; ret` tails and a jump
/// (141 instructions where release/next has 140; the pin's `opt -O2 | llc -O2`
/// on the same IR: 141). The IR is `no-builtins`: the 139 it once counted had
/// two `printf` calls folded to `puts` and `putchar`, which the pin does not
/// do (14 `printf` calls both ways), so it is 140 since #10618. It is 141 again
/// since an argument stays in its arrival register (`LowerArguments`): the
/// switch reads `w0` to its last case, so the two return values are built in
/// `x9` and moved to `x0`, as the pin's allocation does (141); row
/// X86-LIVEIN-ARG-SPILL. 142 since copy propagation after tail duplication is
/// the pin's `MachineCopyPropagation`: the `printf` arm's `mov x9, x19; ldr
/// x19; ldp; mov x0, x9` keeps both copies (the restore writes `x19` between)
/// where a removed non-LLVM fold made one; the pin allocates `w0 = COPY w19`
/// before the restore.
#[test]
fn the_layout_reads_the_odds_of_the_blocks_it_places() {
    let source = include_str!("data/dispatch_switch.ll");
    let asm = llrm_arm64::driver::assembly(source, llrm_arm64::machine::Platform::Linux, llrm_arm64::driver::Level::O2)
        .expect("lowers");
    let instructions = asm.lines().filter(|line| line.starts_with('\t') && !line.starts_with("\t.")).count();
    assert_eq!(instructions, 142);
}
