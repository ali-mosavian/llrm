//! Copies a short block into the blocks that only jump to it (LLVM's post-RA
//! `TailDuplicator`).
//!
//! # How it works
//! A block of at most 2 instructions (1 at optsize) that cannot fall through
//! is copied over the `b` of every block whose only exit is that `b`. A block
//! left with no jumper is dropped later as unreachable. A block that ends in a
//! computed goto may have up to 10 (`HasComputedGoto && !PreRegAlloc`): the
//! front end's one shared `goto *table[*pc++]` of an interpreter is copied
//! back into every handler, each with its own indirect branch.
//!
//! # Runs
//! After the frame is laid out, before block placement.
//!
//! # See also
//! [TailDuplicator.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/CodeGen/TailDuplicator.cpp#L562)
//! (`shouldTailDuplicate`, post-RA, not in layout mode); then
//! [`crate::copyprop::run_lowered`] (`MachineCopyPropagation`).
//!
//! DEVIATE ARM64-TD-GOTO-OS (owner arm64, exit 2026-12-31): at optsize a
//! computed goto keeps the one-instruction limit; the pin copies it up to ten
//! (TailDuplicator.cpp:617) whatever the size. QB `exec.o` -Os: the pin 155
//! `br` and 16,364 B, ours 13,824 B.
//!
//! DEVIATE ARM64-TD-CFI (owner arm64, exit 2027-01-14): a block with a CFI
//! directive or a jump-table label is not copied (the pin copies DWARF CFI). A
//! test that copies a return block holding a directive passes with the clause
//! as it is: no observable difference on that test.
//!
//! DEVIATE ARM64-TD-AFTER-PLACEMENT (owner arm64, exit 2026-12-31): the pin
//! copies before block placement; this runs on the blocks placement ordered,
//! then copy propagation runs (`MachineCopyPropagation` follows
//! `TailDuplicate` in `addMachineLateOptimization`).

use llrm_support::hash::{HashMap, HashSet};

use crate::frame::Lowered;
use crate::layout::label_of;
use crate::mc::inst::{Inst, Target};

/// What the pin allows a post-RA copy of a block that ends in a computed goto
/// (`TailDuplicator::shouldTailDuplicate`: `HasComputedGoto && !PreRegAlloc`).
const COMPUTED_GOTO_SIZE: usize = 10;

/// `TailDuplicator::shouldTailDuplicate` for `block`; `computed` is whether it
/// ends in a computed goto (`terminatorIsComputedGotoWithSuccessors`).
fn copyable(
    block: &Lowered,
    own: &str,
    size: usize,
    computed: bool,
    optsize: bool,
) -> bool {
    let ends = matches!(
        block.insts.last(),
        Some(Inst::Branch { link: false, .. } | Inst::Ret { .. })
    )
        || computed && matches!(block.insts.last(), Some(Inst::BranchReg { link: false, .. }));
    let size = if computed && !optsize { size.max(COMPUTED_GOTO_SIZE) } else { size };
    ends && block.insts.len() <= size
        && !block.insts.iter().any(|inst| matches!(inst, Inst::Cfi(_) | Inst::Label(_)))
        && !block.insts.iter().filter_map(label_of).any(|label| label == own)
}

/// The blocks that end in a computed goto: an `indirectbr` with successors,
/// all of them address-taken (`terminatorIsComputedGotoWithSuccessors`).
pub fn computed_gotos<'a>(
    indirect: &'a [(String, Vec<String>)],
    kept: &[String],
) -> HashSet<&'a str> {
    indirect
        .iter()
        .filter(|(_, targets)| !targets.is_empty() && targets.iter().all(|target| kept.contains(target)))
        .map(|(label, _)| label.as_str())
        .collect()
}

/// Copies the short blocks into their sole-exit jumpers; returns each
/// (jumper, copied block) pair, as the copy keeps the original's edge odds.
/// `indirect` is each computed goto's block and its targets.
pub fn tail_duplicate(
    blocks: &mut [Lowered],
    optsize: bool,
    computed: &HashSet<&str>,
    indirect: &[(String, Vec<String>)],
) -> Vec<(String, String)> {
    let size = if optsize { 1 } else { 2 };
    // A block that takes a computed goto's copy ends in one itself: the
    // pin asks `terminatorIsComputedGotoWithSuccessors` of every block, each
    // time round (`tailDuplicateBlocks` repeats until it changes nothing).
    let mut computed: HashSet<String> = computed.iter().map(|label| (*label).to_owned()).collect();
    let mut copies = Vec::new();
    // Each round removes a jump, so the rounds end; the bound is for a cycle
    // of tails copied into one another.
    for _ in 0..blocks.len() {
        let short: HashMap<String, (Vec<Inst>, Vec<Option<(u32, u32)>>)> = blocks
            .iter()
            .enumerate()
            .skip(1)
            .filter(|(_, block)| {
                let goto = computed.contains(block.label.as_str());
                // "Don't try to tail-duplicate single-block loops": a dispatch
                // that can reach itself stays.
                let loops = indirect.iter().any(|(label, targets)| *label == block.label && targets.contains(label));
                copyable(block, &block.label, size, goto, optsize) && !loops
            })
            .map(|(_, block)| (block.label.clone(), (block.insts.clone(), block.locs.clone())))
            .collect();
        if short.is_empty() {
            break;
        }
        let at: HashMap<String, usize> =
            blocks.iter().enumerate().map(|(at, block)| (block.label.clone(), at)).collect();
        let mut changed = false;
        for (index, block) in blocks.iter_mut().enumerate() {
            // Only a block whose one exit is the jump takes a copy.
            let Some(Inst::Branch { link: false, target: Target::Label(to) }) = block.insts.last() else { continue };
            if block.insts.iter().filter_map(label_of).count() != 1 || *to == block.label {
                continue;
            }
            let to = to.clone();
            let Some((insts, locs)) = short.get(&to) else { continue };
            // "Don't duplicate into a fall-through predecessor."
            if at[&to] == index + 1 {
                continue;
            }
            block.insts.pop();
            block.locs.pop();
            block.insts.extend(insts.iter().cloned());
            block.locs.extend(locs.iter().copied());
            if computed.contains(&to) {
                computed.insert(block.label.clone());
            }
            copies.push((block.label.clone(), to));
            changed = true;
        }
        if !changed {
            break;
        }
    }
    copies
}

/// Drops the blocks nothing branches to or falls into (the short block, once
/// every jumper has its own copy). A block of `kept` has its address taken: an
/// `indirectbr` reaches it, whatever its labels' users say.
pub fn drop_unreferenced(
    blocks: &mut Vec<Lowered>,
    tables: &[crate::jumptable::Table],
    kept: &[String],
) {
    loop {
        let mut referenced: llrm_support::hash::HashSet<&str> = kept.iter().map(String::as_str).collect();
        for (at, block) in blocks.iter().enumerate() {
            referenced.extend(block.insts.iter().filter_map(label_of));
            referenced.extend(tables.iter().flat_map(|table| table.entries.iter().map(String::as_str)));
            let ends = matches!(
                block.insts.last(),
                Some(
                    Inst::Branch { link: false, .. }
                        | Inst::BranchReg { link: false, .. }
                        | Inst::Ret { .. }
                        | Inst::Brk { .. }
                )
            );
            if !ends && let Some(next) = blocks.get(at + 1) {
                referenced.insert(next.label.as_str());
            }
        }
        let dead: Vec<usize> =
            (1..blocks.len()).filter(|&at| !referenced.contains(blocks[at].label.as_str())).collect();
        if dead.is_empty() {
            return;
        }
        for at in dead.into_iter().rev() {
            blocks.remove(at);
        }
    }
}
