//! Give each value a register is required for a value of its own, live across
//! that instruction alone, copied in and out.
//!
//! # How it works
//! Some instructions need a value in a fixed register (`mul` in AX:DX,
//! a shift count in CL, a call argument in its ABI register; `requires` and
//! `delivers` on the instruction, and operand classes the register file
//! states). If the allocator had to place the original value there, that
//! value would be pinned across its whole live range. Instead
//! [`constrained`] rewrites the instruction to read and write fresh values
//! pinned to the required register, and connects them to the original with
//! copies.
//!
//! ```text
//!   before                       after
//!                                mov  v9, v1        ; v9 pinned AX
//!   mul  v1 ; reads AX, writes   mul  v9            ; requires v9 in AX
//!            DX:AX               mov  v2, v10       ; v10 pinned DX
//!                                mov  v3, v11       ; v11 pinned AX
//! ```
//!
//! A required source gets a copy before the instruction; a required
//! destination, and each `delivers` entry, gets a copy after it. A value
//! read in one required register and written in another is two
//! requirements, each with its own copy. If the same value fills two
//! required slots the second slot reads a distinct copy. Inside a block a
//! copy already made for the same value and register root is reused by the
//! next instruction that requires it there, until something redefines the
//! value or puts anything else in the root. A requirement the value already
//! meets (it is pinned to that register at the right width) needs no copy.
//! The result is the new body and the map of fresh values to registers.
//!
//! The same file holds the other splits the allocator applies to a body
//! before it places values:
//!
//! - [`distinct_classes`]: a value read as a byte (AX..DX) and as the index of
//!   a frame array (SI, DI) has no register that fits all reads. The reads that
//!   fit the most others keep the value; each remaining read takes a copy, live
//!   across that instruction alone.
//! - cold reads (`distinct_classes_given`, last loop): a read that leaves a
//!   value fewer than `MinRCSize` (4) registers, in a block less deep in loops
//!   than the value's deepest reference, reads a copy of its own.
//!
//!   DEVIATE N1: `InstrEmitter::AddRegisterOperand`
//!   ([`MinRCSize`](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/CodeGen/SelectionDAG/InstrEmitter.cpp#L40),
//!   [`constrainRegClass`](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/CodeGen/SelectionDAG/InstrEmitter.cpp#L349))
//!   copies every such read at selection and the coalescer joins the copy back
//!   where it can; here only cold reads are copied, after coalescing, and the
//!   route is kept only where `route_cost` is lower (`assemble::machined`).
//!   Exit: none; m16 is the only target with address classes.
//! - [`hoisted`]: a copy into a required register that a loop makes of a value
//!   defined before it, the same each trip, is made once in the loop's
//!   preheader. The register is then the value's for the whole loop, which
//!   nothing else in it may use: no other instruction requires, delivers,
//!   clobbers or defines a value pinned to its root, calls included. A loop
//!   with several preheaders is left alone.
//!
//!   DEVIATE C1 (no number): the pin has no such step. Its x86 states a
//!   segment as a prefix, never a register copy, and `MachineLICM` does not
//!   move a copy into a physical register. Owner laa-runtime-checks-loadelim;
//!   exit: a pin-shaped segment class, or `MachineLICM` learning copies to a
//!   physical register; review 2026-11-30.
//! - [`required`], [`required_in`] and [`required_added`]: the pin map of a
//!   body, of some blocks, or of only the instructions added since a previous
//!   body.
//!
//! # Example
//! A call that takes `ax` and returns `eax` (`bump`). Before, it names the
//! values `v6`, `v7`; after allocation it names fresh ones, `v14`, `v15`,
//! copied in and out. `; inserted` notes are dropped.
//!
//! Before (`Coalescer`):
//!
//! ```lir
//! 0x000c  v6 := mov 0x1
//! 0x000c  call   requires v6@AX; delivers v7@EAX; clobbers EAX
//! 0x000e  cmp v5, 0x1
//! ```
//!
//! After (`RegAlloc`):
//!
//! ```lir
//! 0x000c  AX := mov 0x1
//! 0x000c  call   requires v14@AX; delivers v15@EAX; clobbers EAX
//! 0x000c  CX := mov AX
//! 0x000e  cmp BX, 0x1
//! ```
//!
//! From `ISEL_DUMP=1 llrm-nib -O2 -fno-inline-functions
//! -fno-inline-functions-called-once -fno-ipa-cp-clone
//! -march=i386` of the program under `calleefacts`.
//!
//! # Used by
//! Register allocation (`allocate.rs`), which calls `distinct_classes` and
//! `constrained` on the body entering allocation, and the `required` family
//! each time the body is rewritten.
//!
//! # See also
//! The phase map: [`crate::backend`]

use std::cell::Cell;
use std::collections::BTreeSet;
use std::sync::Arc;

use llrm_lir::registers::RegId;
use llrm_lir::registers::Regs;

use crate::backend::classes::RegisterClasses;
use crate::backend::{regclass, target};
use crate::model::ir::{self, Held, Loc, Mem, Operation, Semantics};
use crate::model::lir::{Insn, LirBody};
use crate::support::hash::{IndexMap, IndexSet};

/// Whether two requirement names mean the same register at `width`.
fn _same_register(
    regs: Regs,
    one: RegId,
    other: RegId,
    width: u32,
) -> bool {
    if one == other {
        return true;
    }
    let width = i64::from(width);
    if regs.width_of(one) == Some(width) {
        return one == regs.named(other, width);
    }
    if regs.width_of(other) == Some(width) {
        return other == regs.named(one, width);
    }
    regs.root(one) == regs.root(other)
}

/// Whether this value is pinned to the register the instruction wants.
fn _already_there(
    regs: Regs,
    pinned: &IndexMap<u32, RegId>,
    value: u32,
    register: RegId,
    width: u32,
) -> bool {
    let Some(had) = pinned.get(&value) else {
        return false;
    };
    // A word pinned to EAX is in AX: the instruction's name for the register
    // may be wider than the value.
    _same_register(regs, *had, register, width)
}

/// `widths.get(value) or _width(one, value)`.
fn _declared(
    widths: &IndexMap<u32, u32>,
    one: &Insn,
    value: u32,
) -> u32 {
    match widths.get(&value) {
        Some(width) if *width != 0 => *width,
        _ => _width(one, value),
    }
}

/// `body` with a value per required occurrence, and where each must live.
pub fn constrained(
    body: &LirBody,
    pinned: Option<&IndexMap<u32, RegId>>,
    classes: &RegisterClasses,
    size: bool,
) -> (LirBody, IndexMap<u32, RegId>) {
    let regs = body.regs();
    // A pin the caller released is not merged back from `body.pins`.
    let ids = body.pins.keys().chain(pinned.into_iter().flat_map(|given| given.keys())).copied().max();
    let mut pinned: IndexMap<u32, RegId> = pinned.unwrap_or(&body.pins).clone();

    // Worked out at the first copy that wants a source: most bodies make none.
    let constants = std::cell::OnceCell::new();
    let wants_later: std::cell::OnceCell<IndexMap<u32, RegId>> = std::cell::OnceCell::new();
    let facts: std::cell::OnceCell<LiveAfterFacts> = std::cell::OnceCell::new();
    // The constants some instruction reads wider than they were written, worked
    // out at the first such copy.
    let zero_extended = std::cell::OnceCell::new();
    let source = |value: u32, width: u32| -> Loc {
        let constants = constants.get_or_init(|| {
            #[cfg(test)]
            CONSTANTS_WORKED.with(|n| n.set(n.get() + 1));
            let defined: BTreeSet<u32> =
                body.blocks.iter().flat_map(|block| &block.insns).flat_map(|one| one.defines.iter().copied()).collect();
            // Whatever else reads the value wider: each copy is judged at its
            // own width below (`reMaterializeDef` remakes every copy by
            // itself).
            crate::backend::bodyfacts::_literals(body, &defined, true)
        });
        match constants.get(&value) {
            // Not a qword symbol address: the pin rematerialises a copy to a
            // fixed register only from a def as cheap as a move
            // (`RegisterCoalescer::reMaterializeDef`, L1323), and `LEA64r` is
            // not. Nor a constant a build for size selects as a pseudo that is
            // not `isAsCheapAsAMove` (+1 and -1 at m32): the copy of a hoisted
            // one stays a copy.
            Some(constant)
                if constant.width == width
                    && !(constant.address.is_some() && width == 8)
                    && !(size
                        && constant.address.is_none()
                        && (classes.uncheap_move_immediate_at_size)(width as u8, constant.value)) =>
            {
                Loc::Imm(constant.clone())
            }
            // A dword constant read as a qword: a write of a dword zeroes the
            // upper half in 64-bit code, so the qword read sees the constant
            // zero-extended and the copy is that move. The
            // pin's `SUBREG_TO_REG` of `MOV32r0` into `$rdx` is remade the same
            // way (`RegisterCoalescer::reMaterializeDef`).
            _ if body.bits == 64 && width == 8 => match zero_extended
                .get_or_init(|| {
                    let defined: BTreeSet<u32> = body
                        .blocks
                        .iter()
                        .flat_map(|block| &block.insns)
                        .flat_map(|one| one.defines.iter().copied())
                        .collect();
                    crate::backend::bodyfacts::_literals(body, &defined, true)
                })
                .get(&value)
            {
                Some(literal) if literal.width == 4 && literal.address.is_none() => {
                    Loc::Imm(ir::Imm { value: i64::from(literal.value as u32), width: 8, address: None })
                }
                _ => Loc::Held(Held { value, width, offset: 0 }),
            },
            _ => Loc::Held(Held { value, width, offset: 0 }),
        }
    };

    let mut fresh = body.next_value().max(ids.unwrap_or(0) + 1);
    let mut pins: IndexMap<u32, RegId> = IndexMap::default();
    let mut blocks = Vec::new();
    for block in &body.blocks {
        let mut insns: Vec<Arc<Insn>> = Vec::new();
        // A value already copied into a register some instruction required,
        // by its root: the next that requires it there reads that copy.
        let mut carried: IndexMap<(u32, RegId), Held> = IndexMap::default();
        // Values the rest of the block reads through a copy made before the
        // instruction that pinned them (`live_after`).
        let mut later_reads: IndexMap<u32, u32> = IndexMap::default();
        for (index, one) in block.insns.iter().enumerate() {
            let mut one = Arc::clone(one);
            if !later_reads.is_empty() {
                one = one.renamed(&|value| later_reads.get(&value).copied().unwrap_or(value));
            }
            let start = insns.len();
            // CSE may feed several ABI slots from one value.
            let mut inputs: Vec<(Held, RegId)> = Vec::new();
            let mut slots: IndexMap<(u32, u32, RegId), Held> = IndexMap::default();
            let mut extra: Vec<u32> = Vec::new();
            for (held, register) in &one.requires {
                let key = (held.value, held.width, *register);
                if let Some(found) = slots.get(&key) {
                    inputs.push((*found, *register));
                    continue;
                }
                let distinct = if slots.keys().any(|(value, _width, _register)| *value == held.value) {
                    let distinct = Held { value: fresh, width: held.width, offset: 0 };
                    insns.push(_move(&one, distinct, source(held.value, held.width)));
                    pins.insert(fresh, *register);
                    pinned.insert(fresh, *register);
                    extra.push(fresh);
                    fresh += 1;
                    distinct
                } else {
                    *held
                };
                slots.insert(key, distinct);
                inputs.push((distinct, *register));
            }
            if !extra.is_empty() {
                let mut made = (*one).clone();
                made.requires = inputs;
                made.uses.extend(extra);
                one = Arc::new(made);
            }
            let widths: IndexMap<u32, u32> =
                one.requires.iter().chain(&one.delivers).map(|(held, _r)| (held.value, held.width)).collect();
            let wanted: Vec<Wanted> = _wanted(&one, classes)
                .into_iter()
                .filter(|got| {
                    !_already_there(regs, &pinned, got.value, got.register, _declared(&widths, &one, got.value))
                })
                .collect();
            let given: IndexMap<u32, RegId> = _delivered(&one)
                .into_iter()
                .filter(|(value, register)| {
                    !_already_there(regs, &pinned, *value, *register, _declared(&widths, &one, *value))
                })
                .collect();
            if wanted.is_empty() && given.is_empty() {
                for one in insns[start..].iter().map(|one| &**one).chain([&*one]) {
                    carried.retain(|(value, root), kept| !_disturbs(regs, one, *value, kept, *root, &pins));
                }
                insns.push(one);
                continue;
            }
            let mut before: Vec<Arc<Insn>> = Vec::new();
            let mut after: Vec<Arc<Insn>> = Vec::new();
            let mut swap: IndexMap<u32, u32> = IndexMap::default();
            let mut input_values: IndexMap<u32, u32> = IndexMap::default();
            let mut output_values: IndexMap<u32, u32> = IndexMap::default();
            let what = one.what.clone();
            let mut dests: Vec<Loc> = what.as_ref().map_or_else(Vec::new, |what| what.dests.clone());
            let mut sources: Vec<Loc> = what.as_ref().map_or_else(Vec::new, |what| what.sources.clone());
            let mut defines = one.defines.clone();
            let mut uses = one.uses.clone();
            let mut added: IndexMap<(u32, RegId), Held> = IndexMap::default();
            let mut ordered = wanted;
            ordered.sort_by_key(|got| got.value);
            // The registers this instruction writes a result to.
            let gives_back: Vec<RegId> = ordered
                .iter()
                .filter(|got| got.places.iter().any(|(side, _)| *side == "dest"))
                .map(|got| regs.root(got.register))
                .chain(given.values().map(|register| regs.root(*register)))
                .collect();
            for Wanted { value, register, places } in ordered {
                let held = Held { value: fresh, width: _declared(&widths, &one, value), offset: 0 };
                let read_only = places.iter().all(|(side, _)| *side == "source");
                let key = (value, regs.root(register));
                if let Some(kept) = carried.get(&key).copied().filter(|kept| read_only && kept.width == held.width) {
                    for (_side, index) in &places {
                        sources[*index] = Loc::Held(kept);
                    }
                    uses = uses.iter().map(|v| if *v == value { kept.value } else { *v }).collect();
                    swap.insert(value, kept.value);
                    input_values.insert(value, kept.value);
                    continue;
                }
                if read_only && !pinned.contains_key(&value) {
                    let facts = facts.get_or_init(|| LiveAfterFacts::of(body));
                    if live_after(
                        facts,
                        block,
                        index,
                        &insns,
                        &before,
                        &pins,
                        &pinned,
                        regs,
                        &gives_back,
                        value,
                        register,
                    ) {
                        // DEVIATE FC-LIVE-AFTER x87 2026-12-31: the
                        // pin copies the value into the register and the read
                        // after it keeps the original; here the value takes
                        // the register and the later read takes the copy
                        // (tip: 1 mov a trip in an IFOUT digit loop, pin: 2).
                        // Exit: re-measure Os bytes of the digit loop at every
                        // pin move; closes when pin <= tip.
                        llrm_support::debug!("livefter", "{} v{value} {register:?}", body.name);
                        let kept = Held { value: fresh, width: held.width, offset: 0 };
                        before.push(_move(&one, kept, Loc::Held(Held { value, width: held.width, offset: 0 })));
                        pins.insert(value, register);
                        pinned.insert(value, register);
                        later_reads.insert(value, fresh);
                        fresh += 1;
                        continue;
                    }
                }
                if read_only {
                    added.insert(key, held);
                }
                if places.is_empty() {
                    // No occurrence to rewrite: the instruction reads this in a
                    // register it names nowhere.
                    before.push(_move(&one, held, source(value, held.width)));
                    pins.insert(fresh, register);
                    uses = uses.iter().map(|v| if *v == value { held.value } else { *v }).collect();
                    swap.insert(value, held.value);
                    input_values.insert(value, held.value);
                    fresh += 1;
                    continue;
                }
                pins.insert(fresh, register);
                // An address reads the value, so a copy that is written never
                // renames it.
                if places.iter().any(|(side, _)| *side == "source") {
                    swap.insert(value, held.value);
                } else {
                    swap.entry(value).or_insert(held.value);
                }
                if places.iter().any(|(side, _)| *side == "source") {
                    before.push(_move(&one, held, source(value, held.width)));
                }
                if places.iter().any(|(side, _)| *side == "dest") {
                    after.push(_move(&one, Held { value, width: held.width, offset: 0 }, Loc::Held(held)));
                }
                for (side, index) in places {
                    if side == "dest" {
                        dests[index] = Loc::Held(held);
                        defines = defines.iter().map(|v| if *v == value { held.value } else { *v }).collect();
                        output_values.insert(value, held.value);
                    } else {
                        sources[index] = Loc::Held(held);
                        uses = uses.iter().map(|v| if *v == value { held.value } else { *v }).collect();
                        input_values.insert(value, held.value);
                    }
                }
                fresh += 1;
            }
            let mut delivered: Vec<(u32, RegId)> = given.into_iter().collect();
            // In the instruction's own order (the ABI's: a function's first
            // parameter first), or where the pin's is the order selection
            // numbered the values in (`Target::copies_in_selection_order`).
            delivered.sort_by_key(|(value, _register)| {
                let at = one.delivers.iter().position(|(held, _)| held.value == *value).unwrap_or(usize::MAX);
                (if classes.copies_in_selection_order { 0 } else { at }, *value)
            });
            let later = wants_later.get_or_init(|| {
                let mut first: IndexMap<u32, RegId> = IndexMap::default();
                for one in body.blocks.iter().flat_map(|block| block.insns.iter()) {
                    for (held, register) in &one.requires {
                        first.entry(held.value).or_insert(*register);
                    }
                }
                first
            });
            delivered = delivery_order(delivered, later, regs);
            for (value, register) in delivered {
                // Behind the instruction, not in front of it.
                let held = Held { value: fresh, width: _declared(&widths, &one, value), offset: 0 };
                after.push(_move(&one, Held { value, width: held.width, offset: 0 }, Loc::Held(held)));
                pins.insert(fresh, register);
                defines = defines.iter().map(|v| if *v == value { held.value } else { *v }).collect();
                swap.insert(value, held.value);
                output_values.insert(value, held.value);
                fresh += 1;
            }
            insns.extend(before);

            let address = |operand: Loc| -> Loc {
                if !matches!(operand, Loc::Mem(_)) {
                    return operand;
                }
                ir::mapped(&operand, |value| Held {
                    value: swap.get(&value.value).copied().unwrap_or(value.value),
                    width: value.width,
                    offset: 0,
                })
            };

            let rewritten = what.map(|what| Semantics {
                dests: dests.into_iter().map(address).collect(),
                sources: sources.into_iter().map(address).collect(),
                ..what
            });
            // A fixed-register requirement belongs to one occurrence.
            let explicit_uses = rewritten.as_ref().map_or_else(Vec::new, _semantic_reads);
            let mut made = (*one).clone();
            made.what = rewritten;
            made.defines = defines;
            made.uses = uses.into_iter().chain(explicit_uses).collect::<IndexSet<u32>>().into_iter().collect();
            made.requires = one
                .requires
                .iter()
                .map(|(held, register)| {
                    (
                        Held {
                            value: input_values.get(&held.value).copied().unwrap_or(held.value),
                            width: held.width,
                            offset: 0,
                        },
                        *register,
                    )
                })
                .collect();
            made.delivers = one
                .delivers
                .iter()
                .map(|(held, register)| {
                    (
                        Held {
                            value: output_values.get(&held.value).copied().unwrap_or(held.value),
                            width: held.width,
                            offset: 0,
                        },
                        *register,
                    )
                })
                .collect();
            // The copies in front of it, this one's own among them, can
            // displace an older one.
            for one in &insns[start..] {
                carried.retain(|(value, root), kept| !_disturbs(regs, one, *value, kept, *root, &pins));
            }
            carried.extend(added);
            for one in std::iter::once(&made).chain(after.iter().map(|one| &**one)) {
                carried.retain(|(value, root), kept| !_disturbs(regs, one, *value, kept, *root, &pins));
            }
            insns.push(Arc::new(made));
            insns.extend(after);
        }
        blocks.push(block.with_insns(insns));
    }
    (body.with_blocks(blocks), pins)
}

/// What `live_after` asks of the whole body, worked out once.
struct LiveAfterFacts {
    /// Defining instructions of each value.
    defs: IndexMap<u32, u32>,
    /// The blocks that read each value.
    read_in: IndexMap<u32, BTreeSet<i64>>,
}

impl LiveAfterFacts {
    fn of(body: &LirBody) -> Self {
        let mut defs: IndexMap<u32, u32> = IndexMap::default();
        let mut read_in: IndexMap<u32, BTreeSet<i64>> = IndexMap::default();
        for block in &body.blocks {
            for one in &block.insns {
                for value in &one.defines {
                    *defs.entry(*value).or_insert(0) += 1;
                }
                for value in &one.uses {
                    read_in.entry(*value).or_default().insert(block.at);
                }
            }
        }
        Self { defs, read_in }
    }
}

/// Whether the instruction at `index` of `block`, which requires `value` in
/// `register` and names it nowhere, may have the value itself pinned there
/// with the rest of the block reading a copy: the instruction delivers that
/// register too, the value is made once, by a copy in this block, nothing
/// between that copy and the instruction reads it or touches the register,
/// and only this block reads it again after.
#[allow(clippy::too_many_arguments)]
fn live_after(
    facts: &LiveAfterFacts,
    block: &crate::model::lir::LirBlock,
    index: usize,
    made: &[Arc<Insn>],
    before: &[Arc<Insn>],
    pins: &IndexMap<u32, RegId>,
    pinned: &IndexMap<u32, RegId>,
    regs: Regs,
    gives_back: &[RegId],
    value: u32,
    register: RegId,
) -> bool {
    if facts.defs.get(&value) != Some(&1)
        || facts.read_in.get(&value).is_none_or(|blocks| blocks.len() != 1 || !blocks.contains(&block.at))
        || !block.insns[index + 1..].iter().any(|later| later.uses.contains(&value))
    {
        return false;
    }
    let Some(copy) = made.iter().rposition(|one| one.defines.contains(&value)) else { return false };
    if crate::backend::optimizephis::plain_copy(&made[copy]).is_none_or(|(into, _from)| into != value) {
        return false;
    }
    let root = regs.root(register);
    // The instruction gives the register back (`div`'s EAX in and out): the
    // value can sit in it up to there and the result take it on.
    if !gives_back.contains(&root) {
        return false;
    }
    let touches = |other: &Arc<Insn>| {
        other.uses.contains(&value)
            || other
                .requires
                .iter()
                .chain(&other.delivers)
                .any(|(held, at)| held.value != value && regs.root(*at) == root)
            || other.clobbers.iter().chain(&other.clobbers_high).any(|at| regs.root(*at) == root)
            || other.defines.iter().any(|defined| {
                pins.get(defined).or_else(|| pinned.get(defined)).is_some_and(|at| regs.root(*at) == root)
            })
    };
    !made[copy + 1..].iter().chain(before).any(touches)
        && !block.insns[index].requires.iter().any(|(held, at)| held.value != value && regs.root(*at) == root)
}

/// Whether `one` redefines `value` or its copy `kept` in `root`, or puts
/// anything else in `root`.
fn _disturbs(
    regs: Regs,
    one: &Insn,
    value: u32,
    kept: &Held,
    root: RegId,
    pins: &IndexMap<u32, RegId>,
) -> bool {
    let in_root = |register: &RegId| regs.root(*register) == root;
    one.defines.iter().any(|defined| {
        *defined == value || *defined == kept.value || pins.get(defined).is_some_and(|register| in_root(register))
    }) || one.clobbers.iter().any(in_root)
        || one.delivers.iter().any(|(_held, register)| in_root(register))
        || one.requires.iter().any(|(held, register)| held.value != kept.value && in_root(register))
}

thread_local! {
    /// Whether `distinct_classes` gives a cold read of a narrowly confined
    /// value a copy (`LLRM_NO_NARROW=1` turns it off, as `LLRM_NO_SPLIT` does
    /// splitting).
    static NARROW: Cell<bool> = Cell::new(!llrm_support::env_flag!("LLRM_NO_NARROW"));
    /// Whether it did, since `narrowed` last said.
    static PEELED: Cell<bool> = const { Cell::new(false) };
}

/// Whether a body was allocated with a cold read given a copy since this was
/// last asked.
pub fn narrowed() -> bool {
    PEELED.with(|made| made.replace(false))
}

/// Run `route` with the copies for cold reads on or off.
pub fn narrowing<T>(
    on: bool,
    route: impl FnOnce() -> T,
) -> T {
    let before = NARROW.with(|one| one.replace(on));
    let made = route();
    NARROW.with(|one| one.set(before));
    made
}

/// `InstrEmitter.cpp`'s `MinRCSize`: the smallest class a value is constrained
/// to; a use that would need less takes a copy of its own.
const MIN_RC_SIZE: usize = 4;

/// `body` with no value whose reads need registers that share none.
///
/// A value read as a byte (ax..dx) and as the index of a frame array (si, di)
/// has no register to sit in: `trunc` reads the low byte of its word in place.
/// The reads that fit the most others keep the value; each of the rest reads a
/// copy of its own, live across that instruction alone. A write is not moved.
pub fn distinct_classes(
    body: &LirBody,
    floor: u32,
    segments: &target::Segments,
    registers: &RegisterClasses,
) -> LirBody {
    let uses = regclass::confining_uses(body, segments, registers);
    distinct_classes_given(body, floor, &uses).unwrap_or_else(|| body.clone())
}

/// How many registers every class holds, none where there is no class: the
/// size of their intersection, counted without building it.
fn shared<'a>(mut classes: impl Iterator<Item = &'a BTreeSet<RegId>> + Clone) -> Option<usize> {
    let first = classes.next()?;
    Some(first.iter().filter(|register| classes.clone().all(|class| class.contains(register))).count())
}

/// `distinct_classes`, given the body's confining reads: None where no value
/// needs a copy.
pub fn distinct_classes_given(
    body: &LirBody,
    floor: u32,
    uses: &[regclass::Use],
) -> Option<LirBody> {
    peeled_given(body, floor, uses, Peels { disjoint: true, cold_reads: true })
}

/// Which reads `peeled_given` gives a copy of their own.
#[derive(Clone, Copy)]
pub struct Peels {
    /// Reads whose class shares no register with the value's other reads.
    pub disjoint: bool,
    /// `MinRCSize` reads outside the value's deepest loop (`NARROW`).
    pub cold_reads: bool,
}

/// `distinct_classes_given` for the reads `peels` names.
pub fn peeled_given(
    body: &LirBody,
    floor: u32,
    uses: &[regclass::Use],
    peels: Peels,
) -> Option<LirBody> {
    let mut by_value: IndexMap<u32, Vec<&regclass::Use>> = IndexMap::default();
    for one in uses.iter().filter(|one| !one.spare) {
        by_value.entry(one.value).or_default().push(one);
    }
    // Every confining read, the spare halves of address pairs too.
    let mut every: IndexMap<u32, Vec<&regclass::Use>> = IndexMap::default();
    for one in uses {
        every.entry(one.value).or_default().push(one);
    }
    // Which (block, instruction, value, role) reads take a copy.
    let mut peeled: BTreeSet<(usize, usize, u32, u8)> = BTreeSet::new();
    for (value, all) in by_value.iter().filter(|_| peels.disjoint) {
        if shared(all.iter().map(|one| &one.class)).is_none_or(|count| count > 0) {
            continue;
        }
        // Classes by how many reads share them, the most first.
        let mut classes: Vec<(&BTreeSet<RegId>, usize)> = Vec::new();
        for one in all {
            match classes.iter_mut().find(|(class, _)| **class == one.class) {
                Some((_, count)) => *count += 1,
                None => classes.push((&one.class, 1)),
            }
        }
        classes.sort_by_key(|(class, count)| (std::cmp::Reverse(*count), class.len()));
        let mut kept = classes[0].0.clone();
        for (class, _) in &classes[1..] {
            let both: BTreeSet<RegId> = kept.intersection(class).copied().collect();
            if !both.is_empty() {
                kept = both;
            }
        }
        for one in all.iter().filter(|one| !one.defining && kept.intersection(&one.class).next().is_none()) {
            peeled.insert((one.block, one.insn, *value, one.role as u8));
        }
    }
    // `InstrEmitter.cpp`'s `MinRCSize`: reads that leave a value fewer than
    // four registers. Those in a block less deep in loops than the value's
    // deepest reference take a copy of their own, if that leaves the rest more.
    // The deepest loop each value is named in, worked out at the first value
    // that needs it: most bodies have none.
    let depths = std::cell::OnceCell::new();
    let depth_of = |block: usize| {
        let depths = depths.get_or_init(|| crate::analysis::intervals::depths_shared(body));
        depths.get(&body.blocks[block].at).copied().unwrap_or(0)
    };
    let referenced = std::cell::OnceCell::new();
    let deepest_of = |value: &u32| {
        let referenced = referenced.get_or_init(|| {
            let mut referenced: IndexMap<u32, u32> = IndexMap::default();
            for (at, block) in body.blocks.iter().enumerate() {
                for held in block
                    .insns
                    .iter()
                    .filter_map(|one| one.what.as_ref())
                    .flat_map(|what| what.dests.iter().chain(&what.sources))
                    .flat_map(ir::values)
                {
                    let deepest = referenced.entry(held.value).or_default();
                    *deepest = (*deepest).max(depth_of(at));
                }
            }
            referenced
        });
        referenced.get(value).copied().unwrap_or(0)
    };
    for (value, all) in every.iter().filter(|_| peels.cold_reads && NARROW.with(Cell::get)) {
        let class = |chosen: &[&&regclass::Use]| {
            chosen.iter().fold(None::<BTreeSet<RegId>>, |had, one| {
                Some(had.map_or_else(|| one.class.clone(), |had| had.intersection(&one.class).copied().collect()))
            })
        };
        let all: Vec<&&regclass::Use> = all.iter().collect();
        let Some(left) = shared(all.iter().map(|one| &one.class)).filter(|left| *left > 0 && *left < MIN_RC_SIZE)
        else {
            continue;
        };
        let deepest = deepest_of(value);
        let (cold, kept): (Vec<&&regclass::Use>, Vec<&&regclass::Use>) =
            all.iter().partition(|one| !one.defining && depth_of(one.block) < deepest);
        if !cold.is_empty() && class(&kept).is_none_or(|rest| rest.len() > left) {
            for one in cold {
                peeled.insert((one.block, one.insn, *value, one.role as u8));
            }
            PEELED.with(|made| made.set(true));
        }
    }
    if peeled.is_empty() {
        return None;
    }
    // The widest any instruction names a value at: a phi's result has no
    // defining operand.
    let mut widest: IndexMap<u32, u32> = IndexMap::default();
    for held in body
        .insns()
        .iter()
        .filter_map(|one| one.what.as_ref())
        .flat_map(|what| what.dests.iter().chain(&what.sources))
        .flat_map(ir::values)
    {
        let wide = widest.entry(held.value).or_default();
        *wide = (*wide).max(held.width);
    }
    let mut fresh = body.next_value().max(floor);
    let mut blocks = Vec::new();
    for (at, block) in body.blocks.iter().enumerate() {
        let mut insns: Vec<Arc<Insn>> = Vec::new();
        for (position, one) in block.insns.iter().enumerate() {
            let here: Vec<&(usize, usize, u32, u8)> =
                peeled.range((at, position, 0, 0)..=(at, position, u32::MAX, u8::MAX)).collect();
            let (Some(what), false) = (&one.what, here.is_empty()) else {
                insns.push(Arc::clone(one));
                continue;
            };
            let mut copies: IndexMap<u32, Held> = IndexMap::default();
            for (_, _, value, _) in &here {
                let wide = widest[value];
                copies
                    .entry(*value)
                    .or_insert_with(
                        || {
                            fresh += 1;
                            Held { value: fresh - 1, width: wide, offset: 0 }
                        },
                    );
            }
            let is = |value: u32, role: regclass::Role| {
                here.iter().any(|(_, _, peeled, kind)| *peeled == value && *kind == role as u8)
            };
            let swap = |held: Held, role: regclass::Role| -> Held {
                match copies.get(&held.value) {
                    Some(copy) if is(held.value, role) => Held { value: copy.value, width: held.width, offset: 0 },
                    _ => held,
                }
            };
            let cell = |place: &Loc| -> Loc {
                match place {
                    Loc::Mem(cell) => Loc::Mem(Mem {
                        base: cell.base.map(|one| swap(one, regclass::Role::Base)),
                        index: cell.index.map(|one| swap(one, regclass::Role::Index)),
                        ..cell.clone()
                    }),
                    other => other.clone(),
                }
            };
            let dests: Vec<Loc> = what.dests.iter().map(&cell).collect();
            let sources: Vec<Loc> = what
                .sources
                .iter()
                .map(|place| match cell(place) {
                    Loc::Held(held) => Loc::Held(swap(held, regclass::Role::Byte)),
                    other => other,
                })
                .collect();
            for (value, copy) in &copies {
                insns.push(_move(one, *copy, Loc::Held(Held { value: *value, width: copy.width, offset: 0 })));
            }
            let mut made = (**one).clone();
            made.what = Some(Semantics { dests, sources, ..what.clone() });
            made.uses.extend(copies.values().map(|copy| copy.value));
            let mut named: BTreeSet<u32> = BTreeSet::new();
            if let Some(now) = &made.what {
                named.extend(now.dests.iter().chain(&now.sources).flat_map(ir::values).map(|held| held.value));
            }
            made.uses.retain(|used| copies.contains_key(used).then(|| named.contains(used)).unwrap_or(true));
            insns.push(Arc::new(made));
        }
        blocks.push(block.with_insns(insns));
    }
    Some(body.with_blocks(blocks))
}

#[cfg(test)]
thread_local! {
    pub(crate) static REQUIRED_ASKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Where each value the body's instructions require has to live.
pub fn required(
    body: &LirBody,
    classes: &RegisterClasses,
) -> IndexMap<u32, RegId> {
    #[cfg(test)]
    REQUIRED_ASKED.with(|asked| asked.set(asked.get() + 1));
    required_in(body, classes, &(0..body.blocks.len()).collect::<Vec<_>>())
}

/// `required` of the blocks at `positions` alone.
pub fn required_in(
    body: &LirBody,
    classes: &RegisterClasses,
    positions: &[usize],
) -> IndexMap<u32, RegId> {
    let mut out: IndexMap<u32, RegId> = IndexMap::default();
    for block in positions.iter().map(|at| &body.blocks[*at]) {
        for one in &block.insns {
            for wanted in _wanted(one, classes) {
                out.insert(wanted.value, wanted.register);
            }
            out.extend(_delivered(one));
        }
    }
    out
}

/// `required_in` of the blocks at `positions`, where `body` is `before` with
/// some instructions added: a kept instruction wants what it wanted, which the
/// caller has, so only the added ones are looked at (a block made over is
/// looked at whole).
pub fn required_added(
    body: &LirBody,
    before: &LirBody,
    classes: &RegisterClasses,
    positions: &[usize],
) -> IndexMap<u32, RegId> {
    let mut out: IndexMap<u32, RegId> = IndexMap::default();
    for at in positions {
        let (old, new) = (&before.blocks[*at].insns, &body.blocks[*at].insns);
        let added: Vec<usize> = match crate::analysis::intervals::aligned_insns(old, new) {
            Some(found) => found.added.clone(),
            None => (0..new.len()).collect(),
        };
        for one in added.iter().map(|q| &new[*q]) {
            for wanted in _wanted(one, classes) {
                out.insert(wanted.value, wanted.register);
            }
            out.extend(_delivered(one));
        }
    }
    out
}

/// Each value this instruction writes in a register it names nowhere.
fn _delivered(one: &Insn) -> IndexMap<u32, RegId> {
    one.delivers.iter().map(|(held, register)| (held.value, *register)).collect()
}

/// One register an instruction requires a value in, and where that value sits.
struct Wanted {
    value: u32,
    register: RegId,
    places: Vec<(&'static str, usize)>,
}

/// The entry's copies of the registers' values in an order that frees each
/// register before a later copy wants it: the pin's hint for a copy out of a
/// live-in register is the register its later copy asks for, which a live-in
/// still holding another value blocks (`a := rsi` wanting rdx waits for the
/// copy out of rdx). A cycle keeps the order given.
fn delivery_order(
    given: Vec<(u32, RegId)>,
    later: &IndexMap<u32, RegId>,
    regs: llrm_lir::registers::Regs,
) -> Vec<(u32, RegId)> {
    let mut left = given;
    let mut out = Vec::with_capacity(left.len());
    while !left.is_empty() {
        let free = |at: usize| match later.get(&left[at].0) {
            Some(want) => {
                !left.iter().enumerate().any(|(other, (_, held))| other != at && regs.root(*held) == regs.root(*want))
            }
            None => true,
        };
        let at = (0..left.len()).find(|at| free(*at)).unwrap_or(0);
        out.push(left.remove(at));
    }
    out
}

/// Each register this instruction requires a value in. A value required in
/// two registers (read in one, written in another) is two requirements, each
/// met by a copy of its own.
fn _wanted(
    one: &Insn,
    classes: &RegisterClasses,
) -> Vec<Wanted> {
    let regs = classes.registers;
    let mut out: Vec<Wanted> = Vec::new();
    let group = |out: &mut Vec<Wanted>, value: u32, register: RegId, width: u32| -> usize {
        match out.iter().position(|found| found.value == value && _same_register(regs, found.register, register, width))
        {
            Some(at) => at,
            None => {
                out.push(Wanted { value, register, places: Vec::new() });
                out.len() - 1
            }
        }
    };
    for (held, register) in &one.requires {
        group(&mut out, held.value, *register, held.width);
    }
    let Some(what) = &one.what else {
        return out;
    };
    for (index, operand) in what.sources.iter().enumerate() {
        if let Loc::Held(held) = operand {
            if let Some(found) = out.iter_mut().find(|found| found.value == held.value) {
                found.places.push(("source", index));
            }
        }
    }
    for (place, register) in classes.requirements(what) {
        let (side_name, side): (&'static str, &Vec<Loc>) =
            if place.side == "dest" { ("dest", &what.dests) } else { ("source", &what.sources) };
        if place.index >= side.len() {
            continue;
        }
        let Loc::Held(operand) = &side[place.index] else {
            continue;
        };
        let at = group(&mut out, operand.value, register, operand.width);
        out[at].register = register;
        if !out[at].places.contains(&(side_name, place.index)) {
            out[at].places.push((side_name, place.index));
        }
    }
    out
}

/// Values still read by a rewritten instruction's explicit operands.
fn _semantic_reads(what: &Semantics) -> Vec<u32> {
    let sources = what.sources.iter().flat_map(ir::values).map(|one| one.value);
    let addresses =
        what.dests.iter().filter(|operand| !matches!(operand, Loc::Held(_))).flat_map(ir::values).map(|one| one.value);
    sources.chain(addresses).collect::<IndexSet<u32>>().into_iter().collect()
}

/// One copy, claiming none of the instruction's own bytes.
fn _move(
    beside: &Insn,
    into: Held,
    out_of: Loc,
) -> Arc<Insn> {
    // A copy of what `beside` reads as undefined is undefined: the pin's `COPY`
    // of an `IMPLICIT_DEF`, which `ProcessImplicitDefs` flags undef at the
    // reads. Left a read of a value nothing defines, the live range of
    // an undef far pointer had no reaching def and the allocator panicked.
    if let Loc::Held(held) = &out_of
        && beside.undefs.contains(&held.value)
    {
        let mut made = Insn::new(
            beside.at,
            Some((beside.at, beside.at)),
            Some(Semantics {
                name: Some(crate::processimpdefs::IMPLICIT_DEF.into()),
                dests: vec![Loc::Held(into)],
                ..Semantics::new(Operation::Nothing)
            }),
            vec![into.value],
            Vec::new(),
        );
        made.line = beside.line;
        return Arc::new(made);
    }
    let uses = match &out_of {
        Loc::Held(held) => vec![held.value],
        _ => Vec::new(),
    };
    let mut made = Insn::new(
        beside.at,
        Some((beside.at, beside.at)),
        Some(Semantics {
            name: Some("mov".into()),
            dests: vec![Loc::Held(into)],
            sources: vec![out_of],
            ..Semantics::new(Operation::Move)
        }),
        vec![into.value],
        uses,
    );
    made.call = beside.call.clone();
    made.line = beside.line;
    Arc::new(made)
}

fn _width(
    one: &Insn,
    value: u32,
) -> u32 {
    for (named, width) in &one.widths {
        if *named == value {
            return *width;
        }
    }
    let Some(what) = &one.what else {
        return 2;
    };
    for operand in what.dests.iter().chain(&what.sources) {
        if let Loc::Held(held) = operand {
            if held.value == value {
                return held.width;
            }
        }
    }
    2
}

/// `body` with each copy a loop makes into a required register, of a value
/// the loop does not change, made in the loop's preheader instead.
///
/// `fixed` is the pin map `constrained` returned. Loops are taken innermost
/// first, so a copy leaves every loop it can.
pub fn hoisted(
    body: &LirBody,
    fixed: &IndexMap<u32, RegId>,
) -> LirBody {
    let regs = body.regs();
    // Only a copy into a segment register is moved (below): with none pinned,
    // the scan of every loop's blocks finds nothing, 131 M Ir of
    // memory_expansion -O2's 255 M regalloc prepare.
    if !fixed.values().any(|register| regs.is_segment(*register)) {
        return body.clone();
    }
    body.facts.0.bump("hoist-loops");
    let forest = crate::analysis::loops::forest_of(&body.blocks, Some(body.entry));
    let mut order: Vec<usize> = (0..forest.loops.len()).collect();
    order.sort_by_key(|&one| forest.loops[one].size);
    let mut out = body.clone();
    for one in order {
        let looped = &forest.loops[one];
        let members: BTreeSet<i64> = forest.blocks(one).collect();
        let outside: Vec<i64> = out
            .blocks
            .iter()
            .filter(|block| block.succ.contains(&looped.header) && !members.contains(&block.at))
            .map(|block| block.at)
            .collect();
        let &[preheader] = outside.as_slice() else { continue };
        if out
            .blocks
            .iter()
            .find(|block| block.at == preheader)
            .is_none_or(|block| block.succ.as_slice() != [looped.header])
        {
            continue;
        }
        let inside: Vec<&Arc<Insn>> =
            out.blocks.iter().filter(|block| members.contains(&block.at)).flat_map(|block| &block.insns).collect();
        let defined: BTreeSet<u32> = inside
            .iter()
            .flat_map(|one| one.defines.iter().copied())
            .chain(
                out.blocks
                    .iter()
                    .filter(|block| members.contains(&block.at))
                    .flat_map(|block| block.phis.iter().map(|phi| phi.result)),
            )
            .collect();
        let moving: Vec<Arc<Insn>> = inside
            .iter()
            .filter(|copy| {
                let Some((into, from)) = crate::backend::optimizephis::plain_copy(copy) else { return false };
                let Some(&register) = fixed.get(&into) else { return false };
                // A general register held for a loop is one fewer for
                // everything else in it (x_radix m32 -Os: +68 B
                // of spills); a segment register is not one
                // they compete for.
                if !regs.is_segment(register) {
                    return false;
                }
                let root = regs.root(register);
                if defined.contains(&from) || inside.iter().filter(|one| one.defines.contains(&into)).count() != 1 {
                    return false;
                }
                // Read only in the loop.
                let read_outside = out
                    .blocks
                    .iter()
                    .filter(|block| !members.contains(&block.at))
                    .any(|block| block.insns.iter().any(|one| one.uses.contains(&into)));
                if read_outside {
                    return false;
                }
                // Nothing else in the loop has the register.
                inside
                    .iter()
                    .all(
                        |other| Arc::ptr_eq(other, copy)
                            || !(other
                                .requires
                                .iter()
                                .chain(&other.delivers)
                                .any(|(held, at)| held.value != into && regs.root(*at) == root)
                                || other.clobbers.iter().chain(&other.clobbers_high).any(|at| regs.root(*at) == root)
                                || other.defines.iter().any(|value| {
                                    *value != into && fixed.get(value).is_some_and(|at| regs.root(*at) == root)
                                })),
                    )
            })
            .map(|copy| Arc::clone(copy))
            .collect();
        if moving.is_empty() {
            continue;
        }
        for block in &mut out.blocks {
            if members.contains(&block.at) {
                let kept: Vec<Arc<Insn>> = block
                    .insns
                    .iter()
                    .filter(|one| !moving.iter().any(|gone| Arc::ptr_eq(gone, one)))
                    .cloned()
                    .collect();
                if kept.len() != block.insns.len() {
                    *block = crate::model::lir::LirBlock { insns: kept.into(), ..(**block).clone() }.into();
                }
            } else if block.at == preheader {
                let placed = crate::backend::phielim::_before_the_terminator(block, &moving);
                *block = crate::model::lir::LirBlock { insns: placed.into(), ..(**block).clone() }.into();
            }
        }
    }
    out
}

#[cfg(test)]
thread_local! {
    pub(super) static CONSTANTS_WORKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
mod tests {
    //! Port of `tests/test_constrain.py`.

    use std::collections::BTreeSet;
    use std::sync::Arc;

    use llrm_lir::registers::RegId;

    use super::hoisted;
    use crate::backend::{allocresult, select, target};
    use crate::model::ir::{self, Addr, Held, Imm, Loc, Mem, Operation, Reg, Semantics, Space};
    use crate::model::lir::{Insn, LirBlock, LirBody};
    use crate::support::hash::IndexMap;

    /// Built for speed: what these tests are about.
    fn constrained(
        body: &LirBody,
        pinned: Option<&IndexMap<u32, RegId>>,
        classes: &crate::backend::classes::RegisterClasses,
    ) -> (LirBody, IndexMap<u32, RegId>) {
        super::constrained(body, pinned, classes, false)
    }

    fn semantics(
        op: Operation,
        name: &str,
        dests: Vec<Loc>,
        sources: Vec<Loc>,
    ) -> Semantics {
        Semantics { name: Some(name.into()), dests, sources, ..Semantics::new(op) }
    }

    fn held(
        value: u32,
        width: u32,
    ) -> Loc {
        Loc::Held(Held { value, width, offset: 0 })
    }

    fn imm(
        value: i64,
        width: u32,
    ) -> Loc {
        Loc::Imm(Imm { value, width, address: None })
    }

    fn _body(insns: Vec<Insn>) -> LirBody {
        LirBody::new(
            "one",
            0,
            vec![LirBlock::new(0, insns.into_iter().map(Arc::new).collect()).into()],
            IndexMap::default(),
            IndexMap::default(),
        )
    }

    fn _insn(
        what: Semantics,
        defines: &[u32],
        uses: &[u32],
        at: i64,
    ) -> Insn {
        Insn::new(at, Some((at, at + 2)), Some(what), defines.to_vec(), uses.to_vec())
    }

    /// The assignment the pins give, and a register of its own for every other
    /// value: nothing here needs an allocator.
    fn allocated(
        body: &LirBody,
        pins: &IndexMap<u32, RegId>,
    ) -> allocresult::Assignment {
        let mut values = pins.clone();
        let mut spare = [RegId::AX, RegId::BX, RegId::CX, RegId::DX, RegId::SI, RegId::DI].into_iter();
        for one in body.insns() {
            for value in one.defines.iter().chain(&one.uses) {
                if !values.contains_key(value) {
                    values.insert(*value, spare.next().expect("a register is left"));
                }
            }
        }
        allocresult::Assignment {
            r#where: values,
            spilled: Default::default(),
            cost: 0.0,
            optimal: false,
            why: "pins".to_owned(),
        }
    }

    fn what(one: &Insn) -> &Semantics {
        one.what.as_ref().expect("semantics")
    }

    fn pinned(pairs: &[(u32, RegId)]) -> IndexMap<u32, RegId> {
        pairs.iter().copied().collect()
    }

    /// `v2 := mov v1; v3 := shl v4, v2 (v2 in CX, the result back in CX);
    /// v5 := add v3, v2`, the count read again after the shift.
    fn _count_read_again(between: Option<Insn>) -> LirBody {
        let count = Held { value: 2, width: 2, offset: 0 };
        let mut insns =
            vec![_insn(semantics(Operation::Move, "mov", vec![held(2, 2)], vec![held(1, 2)]), &[2], &[1], 0)];
        insns.extend(between);
        let mut shift = _insn(
            semantics(Operation::Binary, "shl", vec![held(3, 2)], vec![held(4, 2), held(2, 2)]),
            &[3],
            &[4, 2],
            8,
        );
        shift.requires = vec![(count, RegId::CX)];
        shift.delivers = vec![(Held { value: 3, width: 2, offset: 0 }, RegId::CX)];
        insns.push(shift);
        insns.push(_insn(
            semantics(Operation::Binary, "add", vec![held(5, 2)], vec![held(3, 2), held(2, 2)]),
            &[5],
            &[3, 2],
            16,
        ));
        _body(insns)
    }

    /// The entry delivers v2 in AX and v1 in DX. The tip's allocator made the
    /// copies in value order (v1, v2), the pin's order for parameters; the
    /// ABI's order (v2, v1) made QB m64 B_GPUT 27 B larger, the allocator
    /// seeing the intervals start the other way round. x86-64 asks for the
    /// first, the 16-bit targets keep the second.
    #[test]
    fn test_a_target_can_copy_the_entrys_values_in_selection_order() {
        let m16 = crate::backend::classes::RegisterClasses::m16();
        let mut selection = (*m16).clone();
        selection.copies_in_selection_order = true;
        let copies = |classes: &crate::backend::classes::RegisterClasses| -> Vec<u32> {
            let mut entry = _insn(semantics(Operation::Nothing, "", vec![], vec![]), &[2, 1], &[], 0);
            entry.delivers = vec![
                (Held { value: 2, width: 2, offset: 0 }, RegId::AX),
                (Held { value: 1, width: 2, offset: 0 }, RegId::DX),
            ];
            let add = _insn(
                semantics(Operation::Binary, "add", vec![held(3, 2)], vec![held(1, 2), held(2, 2)]),
                &[3],
                &[1, 2],
                4,
            );
            let (got, _) = constrained(&_body(vec![entry, add]), None, classes);
            got.insns()
                .iter()
                .filter(|one| what(one).name.as_deref() == Some("mov"))
                .flat_map(|one| one.defines.iter().copied())
                .collect()
        };
        assert_eq!(copies(&selection), [1, 2], "selection order");
        assert_eq!(copies(&m16), [2, 1], "the ABI's order");
    }

    /// Whether value 2 is pinned to CX, under either of its names.
    fn in_cx(pins: &IndexMap<u32, RegId>) -> bool {
        pins.get(&2).is_some_and(|register| format!("{register:?}").ends_with("CX"))
    }

    /// FC-LIVE-AFTER. The pin copied a required value into its register and let
    /// the read after it keep the original: a value that arrives in the
    /// register (a loop's quotient) then moved twice a trip (IFOUT's digit
    /// loop, m16 Os +3 B in every BASIC EXE). The value takes the register and
    /// the later read takes the copy.
    #[test]
    fn test_a_required_value_read_again_takes_the_register_and_the_later_read_a_copy() {
        let classes = crate::backend::classes::RegisterClasses::m16();
        let (got, pins) = constrained(&_count_read_again(None), None, &classes);
        assert!(in_cx(&pins), "the count itself is pinned: {pins:?}");
        let insns = got.insns();
        let shift = insns.iter().find(|one| what(one).name.as_deref() == Some("shl")).unwrap();
        assert_eq!(shift.uses, vec![4, 2], "the shift reads the count itself");
        let add = insns.iter().find(|one| what(one).name.as_deref() == Some("add")).unwrap();
        let kept = add.uses.iter().copied().find(|value| *value != 3).unwrap();
        assert_ne!(kept, 2, "the later read is of a copy: {add:?}");
        let made = insns.iter().position(|one| one.defines == [kept]).unwrap();
        let shifted = insns.iter().position(|one| Arc::ptr_eq(one, shift)).unwrap();
        assert!(made < shifted, "the copy is made before the shift");
    }

    /// The same shape with another value required in CX in between: the count
    /// cannot sit in CX across it, so it keeps its own pinned copy.
    #[test]
    fn test_a_required_value_read_again_keeps_a_pinned_copy_when_the_register_is_used_between() {
        let other = Held { value: 9, width: 2, offset: 0 };
        let mut between = _insn(
            semantics(Operation::Binary, "shr", vec![held(8, 2)], vec![held(7, 2), held(9, 2)]),
            &[8],
            &[7, 9],
            4,
        );
        between.requires = vec![(other, RegId::CX)];
        let classes = crate::backend::classes::RegisterClasses::m16();
        let (_got, pins) = constrained(&_count_read_again(Some(between)), None, &classes);
        assert!(!in_cx(&pins), "the count was pinned across a use of CX: {pins:?}");
    }

    /// JUMPS refused emission: ON GOTO read old v20 while its required input
    /// became v143.
    #[test]
    fn test_runtime_requirement_renames_its_explicit_source() {
        let value = Held { value: 20, width: 2, offset: 0 };
        let mut call = _insn(semantics(Operation::Call, "call", vec![], vec![Loc::Held(value)]), &[], &[20], 0x100);
        call.requires = vec![(value, RegId::AX)];
        let (got, _) = constrained(&_body(vec![call]), None, &crate::backend::classes::RegisterClasses::m16());
        let result = got.insns().into_iter().find(|one| what(one).op == Operation::Call).unwrap();
        let Loc::Held(source) = what(&result).sources[0] else { panic!("not a value") };
        assert_eq!(source.value, result.uses[0]);
    }

    /// QGLDIFF hung in heap compaction: ENRA lost BX=0 after CSE joined its
    /// CX=0.
    #[test]
    fn test_shared_zero_is_supplied_to_every_runtime_input() {
        for registers in [vec![RegId::BX, RegId::CX], vec![RegId::AX, RegId::BX, RegId::CX]] {
            let value = Held { value: 1, width: 2, offset: 0 };
            let constant =
                _insn(semantics(Operation::Move, "mov", vec![Loc::Held(value)], vec![imm(0, 2)]), &[1], &[], 0x100);
            let mut call = _insn(semantics(Operation::Call, "call", vec![], vec![]), &[], &[1], 0x108);
            call.requires = registers.iter().map(|register| (value, *register)).collect();
            let (body, pins) =
                constrained(&_body(vec![constant, call]), None, &crate::backend::classes::RegisterClasses::m16());
            let placed = crate::backend::rewriter::rewrite(
                &body,
                &allocated(&body, &pins),
                &crate::backend::classes::RegisterClasses::m16(),
            )
            .unwrap();
            let zeros: BTreeSet<RegId> = placed
                .insns()
                .iter()
                .filter(|one| what(one).name.as_deref() == Some("mov") && what(one).sources == vec![imm(0, 2)])
                .map(|one| match &what(one).dests[0] {
                    Loc::Reg(reg) => reg.register,
                    other => panic!("not a register: {other:?}"),
                })
                .collect();
            let wanted: BTreeSet<RegId> = registers.iter().copied().collect();
            assert!(wanted.is_subset(&zeros), "{registers:?}: {zeros:?}");
            let last = body.insns().last().cloned().unwrap();
            let got: BTreeSet<RegId> = last.uses.iter().map(|value| pins[value]).collect();
            assert_eq!(got, wanted);
        }
    }

    /// Qrender FIDIV 035c retained unplaced v398 after its SI input became
    /// v1036.
    #[test]
    fn test_fixed_address_requirement_renames_memory_base() {
        let value = Held { value: 20, width: 2, offset: 0 };
        let cell = Mem { base: Some(value), ..Mem::new(Some(Addr::new(Space::Literal, 0)), 2) };
        let mut instruction = _insn(
            semantics(Operation::FloatArith, "fidiv", vec![Loc::st(0)], vec![Loc::st(0), Loc::Mem(cell)]),
            &[],
            &[20],
            0x100,
        );
        instruction.requires = vec![(value, RegId::SI)];
        let (got, pins) =
            constrained(&_body(vec![instruction]), None, &crate::backend::classes::RegisterClasses::m16());
        let result = got.insns().last().cloned().unwrap();
        let Some(Loc::Mem(cell)) = what(&result).sources.last() else { panic!("not memory") };
        assert_eq!(cell.base.unwrap().value, result.uses[0]);
        assert_eq!(pins[&result.uses[0]], RegId::SI);
        let placed = crate::backend::rewriter::rewrite(
            &got,
            &allocated(&got, &pins),
            &crate::backend::classes::RegisterClasses::m16(),
        )
        .unwrap();
        let emitted = select::emit(what(placed.insns().last().unwrap()), 0, None, false, false, None);
        assert!(emitted.is_some());
        assert_eq!(emitted.unwrap().code, [0xDE, 0x34]); // fidiv word [si]
    }

    fn _shift(count: u32) -> Insn {
        let what = semantics(Operation::Binary, "shl", vec![held(9, 2)], vec![held(9, 2), held(count, 2)]);
        _insn(what, &[9], &[9, count], 0x100)
    }

    fn _extend(
        one: u32,
        into: u32,
    ) -> Insn {
        _insn(semantics(Operation::Extend, "cwd", vec![held(into, 2)], vec![held(one, 2)]), &[into], &[one], 0x100)
    }

    /// Nbody kept 512 in EDI while copying it into EAX, displacing its
    /// accumulator.
    #[test]
    fn test_fixed_input_rematerializes_constant_without_retaining_source() {
        let constant = _insn(semantics(Operation::Move, "mov", vec![held(1, 2)], vec![imm(512, 2)]), &[1], &[], 0x100);
        let (done, pins) =
            constrained(&_body(vec![constant, _extend(1, 2)]), None, &crate::backend::classes::RegisterClasses::m16());
        let prepared = done
            .insns()
            .into_iter()
            .find(|one| !one.defines.is_empty() && pins.get(&one.defines[0]) == Some(&RegId::EAX))
            .unwrap();
        assert_eq!(what(&prepared).sources, vec![imm(512, 2)]);
        assert!(prepared.uses.is_empty());
    }

    /// A dword zero read as a qword by a divide's `rdx` was copied from its
    /// register (`mov rdx, rsi`) in every trip of a loop and held a scratch
    /// register all the while (div_constants_ulong m64 -O1: 4362 B, a
    /// callee-saved push around calls to a leaf the pin's IPRA keeps
    /// scratch registers across). The qword read of a dword write sees it
    /// zero-extended, so the copy is the constant, as the pin remakes
    /// `SUBREG_TO_REG` of `MOV32r0`.
    #[test]
    fn test_a_dword_constant_read_as_a_qword_is_remade_zero_extended_in_the_fixed_register() {
        for (written, wanted) in [(0, 0), (7, 7), (-1, 0xFFFF_FFFF)] {
            let constant =
                _insn(semantics(Operation::Move, "mov", vec![held(1, 4)], vec![imm(written, 4)]), &[1], &[], 0x100);
            let mut divide = _insn(
                semantics(
                    Operation::Divide,
                    "div",
                    vec![held(2, 8), held(3, 8)],
                    vec![held(1, 8), held(4, 8), held(5, 8)],
                ),
                &[2, 3],
                &[1, 4, 5],
                0x108,
            );
            divide.requires = vec![(Held { value: 1, width: 8, offset: 0 }, RegId::RDX)];
            let mut body = _body(vec![constant, divide]);
            body.bits = 64;
            let (done, pins) = constrained(&body, None, &crate::backend::classes::RegisterClasses::m16());
            let copy = done
                .insns()
                .into_iter()
                .find(|one| !one.defines.is_empty() && pins.get(&one.defines[0]) == Some(&RegId::RDX))
                .expect("a copy into rdx");
            assert_eq!(what(&copy).sources, vec![imm(wanted, 8)], "mov {written}");
            assert!(copy.uses.is_empty(), "the copy reads no register: {:?}", copy.uses);
        }
    }

    /// A zero read by a call as `i32 0` and as `ptr null` was copied from its
    /// register at the dword read (`mov esi, r15d`, three bytes, a callee-saved
    /// register held across the loop) because the qword read made `_constants`
    /// drop the value: synth.c-shaped `voices` 327 B, 263 B with each read
    /// remade at its own width. The pin remakes every copy.
    #[test]
    fn test_a_constant_read_at_two_widths_is_remade_at_each() {
        let constant = _insn(semantics(Operation::Move, "mov", vec![held(1, 4)], vec![imm(0, 4)]), &[1], &[], 0x100);
        let mut wide = _insn(
            semantics(Operation::Divide, "div", vec![held(2, 8), held(3, 8)], vec![held(1, 8), held(4, 8), held(5, 8)]),
            &[2, 3],
            &[1, 4, 5],
            0x108,
        );
        wide.requires = vec![(Held { value: 1, width: 8, offset: 0 }, RegId::RDX)];
        let mut narrow = _insn(
            semantics(Operation::Binary, "shl", vec![held(9, 4)], vec![held(9, 4), held(1, 4)]),
            &[9],
            &[9, 1],
            0x110,
        );
        narrow.requires = vec![(Held { value: 1, width: 4, offset: 0 }, RegId::RCX)];
        let mut body = _body(vec![constant, wide, narrow]);
        body.bits = 64;
        let (done, pins) = constrained(&body, None, &crate::backend::classes::RegisterClasses::m16());
        for (register, wanted) in [(RegId::RDX, imm(0, 8)), (RegId::RCX, imm(0, 4))] {
            let copy = done
                .insns()
                .into_iter()
                .find(|one| !one.defines.is_empty() && pins.get(&one.defines[0]) == Some(&register))
                .expect("a copy into the required register");
            assert_eq!(what(&copy).sources, vec![wanted], "{register:?}");
            assert!(copy.uses.is_empty(), "{register:?} reads no register: {:?}", copy.uses);
        }
    }

    /// Only 64-bit code zeroes the upper half of a dword write: at 32 bits a
    /// qword read of one is a different value, and the copy stays a copy.
    #[test]
    fn test_a_dword_constant_read_wider_in_32_bit_code_stays_a_copy() {
        let constant = _insn(semantics(Operation::Move, "mov", vec![held(1, 4)], vec![imm(0, 4)]), &[1], &[], 0x100);
        let mut divide = _insn(
            semantics(Operation::Divide, "div", vec![held(2, 8), held(3, 8)], vec![held(1, 8), held(4, 8), held(5, 8)]),
            &[2, 3],
            &[1, 4, 5],
            0x108,
        );
        divide.requires = vec![(Held { value: 1, width: 8, offset: 0 }, RegId::RDX)];
        let mut body = _body(vec![constant, divide]);
        body.bits = 32;
        let (done, pins) = constrained(&body, None, &crate::backend::classes::RegisterClasses::m16());
        let copy = done
            .insns()
            .into_iter()
            .find(|one| !one.defines.is_empty() && pins.get(&one.defines[0]) == Some(&RegId::RDX))
            .expect("a copy into rdx");
        assert_eq!(copy.uses, vec![1]);
    }

    fn _multiply(
        low: u32,
        high: u32,
        by: u32,
    ) -> Insn {
        let what =
            semantics(Operation::Multiply, "imul", vec![held(low, 2), held(high, 2)], vec![held(low, 2), held(by, 2)]);
        _insn(what, &[low, high], &[low, by], 0x100)
    }

    /// The second cwd's copy of 2 into ax displaced the first's copy of 1,
    /// which the third reused: two ax pins overlapped and allocation refused.
    #[test]
    fn test_a_copy_displaced_from_its_register_is_not_reused() {
        let at = |at: i64, one: Insn| Insn { at, covers: Some((at, at + 2)), ..one };
        let constant = |value: u32, at: i64| {
            _insn(semantics(Operation::Move, "mov", vec![held(value, 2)], vec![imm(7, 2)]), &[value], &[], at)
        };
        let body = _body(vec![
            constant(1, 0x100),
            constant(2, 0x102),
            at(0x104, _extend(1, 8)),
            at(0x106, _extend(2, 9)),
            at(0x108, _extend(1, 10)),
        ]);
        let (got, pins) = constrained(&body, None, &crate::backend::classes::RegisterClasses::m16());
        allocated(&got, &pins);
    }

    fn _shape(body: &LirBody) -> Vec<String> {
        body.insns()
            .iter()
            .map(|one| format!("{:?} {:?} <- {:?}", what(one).name, what(one).dests, what(one).sources))
            .collect()
    }

    /// The body's constants were worked out for every body, copies or none:
    /// 16.7 M Ir over 221 bodies of memory_expansion.
    #[test]
    fn test_a_body_with_no_requirement_works_out_no_constants() {
        super::CONSTANTS_WORKED.with(|n| n.set(0));
        let plain = _insn(semantics(Operation::Return, "ret", vec![], vec![]), &[], &[], 0);
        let _ = constrained(&_body(vec![plain]), None, &crate::backend::classes::RegisterClasses::m16());
        assert_eq!(super::CONSTANTS_WORKED.with(|n| n.get()), 0);
    }

    /// A shift counts from cl and names it nowhere.
    #[test]
    fn test_a_required_source_is_copied_in_before_the_instruction() {
        let (got, pins) = constrained(&_body(vec![_shift(7)]), None, &crate::backend::classes::RegisterClasses::m16());
        assert_eq!(got.blocks[0].insns.len(), 2);
        let (first, then) = (&got.blocks[0].insns[0], &got.blocks[0].insns[1]);
        assert!(what(first).name.as_deref() == Some("mov") && what(first).sources == vec![held(7, 2)]);
        let Loc::Held(fresh) = what(first).dests[0] else { panic!("not a value") };
        assert_eq!(what(then).sources[1], held(fresh.value, 2));
        assert_eq!(pins, pinned(&[(fresh.value, RegId::ECX)]));
        assert!(!pins.contains_key(&7), "the original keeps no hardware requirement");
    }

    /// `cwd` writes dx and names it nowhere.
    #[test]
    fn test_a_required_destination_is_copied_out_after_the_instruction() {
        let (got, pins) =
            constrained(&_body(vec![_extend(1, 8)]), None, &crate::backend::classes::RegisterClasses::m16());
        let insns = &got.blocks[0].insns;
        assert_eq!(insns.len(), 3, "{:?}", _shape(&got));
        let last = insns.last().unwrap();
        assert!(what(last).name.as_deref() == Some("mov") && what(last).dests == vec![held(8, 2)]);
        let Loc::Held(fresh) = what(last).sources[0] else { panic!("not a value") };
        assert!(pins[&fresh.value] == RegId::EDX && !pins.contains_key(&8));
    }

    /// `imul`'s low half is its first source and its first destination.
    /// Two fresh values would name two registers and the tie would be gone.
    #[test]
    fn test_a_tied_source_and_destination_share_one_fresh_value() {
        let (got, pins) =
            constrained(&_body(vec![_multiply(1, 2, 3)]), None, &crate::backend::classes::RegisterClasses::m16());
        let middle: Vec<_> =
            got.blocks[0].insns.iter().filter(|one| what(one).name.as_deref() == Some("imul")).collect();
        assert_eq!(middle.len(), 1);
        let (low_in, low_out) = (&what(middle[0]).sources[0], &what(middle[0]).dests[0]);
        assert_eq!(low_in, low_out, "the tie was broken");
        let Loc::Held(low_in) = low_in else { panic!("not a value") };
        assert_eq!(pins[&low_in.value], RegId::EAX);
        let Loc::Held(high) = what(middle[0]).dests[1] else { panic!("not a value") };
        assert_eq!(pins[&high.value], RegId::EDX);
        assert!(!pins.contains_key(&1) && !pins.contains_key(&2));
    }

    /// Nib nbody could not allocate ``fixed_mul(x, x)``.
    #[test]
    fn test_a_value_remains_live_at_unconstrained_occurrences_of_the_same_instruction() {
        let repeated = held(7, 4);
        let multiply = semantics(
            Operation::Multiply,
            "imul",
            vec![held(8, 4), held(9, 4)],
            vec![repeated.clone(), repeated.clone()],
        );
        let (got, pins) = constrained(
            &_body(vec![_insn(multiply, &[8, 9], &[7], 0x100)]),
            None,
            &crate::backend::classes::RegisterClasses::m16(),
        );
        let multiply = got.insns().into_iter().find(|one| what(one).name.as_deref() == Some("imul")).unwrap();
        let Loc::Held(fixed) = what(&multiply).sources[0] else { panic!("not a value") };
        assert_eq!(pins[&fixed.value], RegId::EAX);
        assert_eq!(what(&multiply).sources[1], repeated);
        let uses: BTreeSet<u32> = multiply.uses.iter().copied().collect();
        assert_eq!(uses, BTreeSet::from([fixed.value, 7]));
    }

    /// `horner` could not compile (#99): `r := idiv hi, v, d` reads v in ax
    /// and writes the remainder to v in dx, and the value was refused for
    /// being required in two registers. Each requirement gets a copy.
    #[test]
    fn test_a_value_read_in_one_register_and_written_in_another_gets_a_copy_for_each() {
        let multiply =
            semantics(Operation::Multiply, "imul", vec![held(1, 2), held(7, 2)], vec![held(7, 2), held(3, 2)]);
        let (got, pins) = constrained(
            &_body(vec![_insn(multiply, &[1, 7], &[7, 3], 0x100)]),
            None,
            &crate::backend::classes::RegisterClasses::m16(),
        );
        let imul = got.insns().into_iter().find(|one| what(one).name.as_deref() == Some("imul")).unwrap();
        let (Loc::Held(low), Loc::Held(high)) = (&what(&imul).sources[0], &what(&imul).dests[1]) else {
            panic!("not values")
        };
        assert_eq!((pins[&low.value], pins[&high.value]), (RegId::EAX, RegId::EDX));
        assert_ne!(low.value, high.value, "one value cannot be in two registers");
        let after = got.insns().into_iter().filter(|one| one.defines == vec![7]).count();
        assert_eq!(after, 1, "the written copy is moved back to the value");
    }

    /// PROCS-P-OT crashed rebuilding TWICE's `rep stosw`.
    #[test]
    fn test_an_explicit_word_requirement_and_its_root_are_one_register() {
        let (value, count, address) = (
            Held { value: 11, width: 2, offset: 0 },
            Held { value: 8, width: 2, offset: 0 },
            Held { value: 9, width: 2, offset: 0 },
        );
        let fill = semantics(
            Operation::Fill,
            "stosw",
            vec![Loc::Mem(Mem::new(None, 0)), held(12, 2), held(13, 2)],
            vec![
                Loc::Held(value),
                Loc::Held(count),
                Loc::Held(address),
                Loc::Reg(Reg { register: RegId::ES, width: 2 }),
            ],
        );
        let mut fill = Insn::new(0x104, Some((0x104, 0x106)), Some(fill), vec![12, 13], vec![11, 8, 9]);
        fill.requires = vec![(value, RegId::AX), (count, RegId::CX), (address, RegId::DI)];
        let (got, pins) = constrained(&_body(vec![fill]), None, &crate::backend::classes::RegisterClasses::m16());
        let filled = got.insns().into_iter().find(|one| what(one).op == Operation::Fill).unwrap();
        assert_eq!(what(&filled).sources.len(), 4);
        let roots: BTreeSet<RegId> = pins.values().map(|register| ir::root(*register)).collect();
        assert_eq!(roots, BTreeSet::from([RegId::EAX, RegId::ECX, RegId::EDI]));
    }

    #[test]
    fn test_the_helper_moves_belong_to_no_parallel_copy() {
        let (got, _pins) = constrained(&_body(vec![_shift(7)]), None, &crate::backend::classes::RegisterClasses::m16());
        assert!(got.blocks[0].insns.iter().all(|one| one.group.is_none()));
        assert_eq!(got.blocks[0].insns[0].covers, Some((0x100, 0x100)), "a helper claims no bytes");
    }

    /// A runtime routine takes its arguments in fixed registers and names
    /// none of them. arrprm's B$ENRA wanted cx and bx and got si and di.
    #[test]
    fn test_a_value_a_call_reads_in_a_register_it_names_nowhere() {
        let call = semantics(Operation::Call, "call", vec![], vec![]);
        let mut call = Insn::new(0x106, Some((0x106, 0x10B)), Some(call), vec![11], vec![2]);
        call.requires = vec![(Held { value: 2, width: 2, offset: 0 }, RegId::CX)];
        let (got, pins) = constrained(&_body(vec![call]), None, &crate::backend::classes::RegisterClasses::m16());
        let insns = &got.blocks[0].insns;
        assert_eq!(insns.len(), 2, "expected one copy before the call");
        let (moved, after) = (&insns[0], &insns[1]);
        assert!(what(moved).op == Operation::Move && what(moved).sources == vec![held(2, 2)]);
        let fresh = moved.defines[0];
        assert_eq!(pins, pinned(&[(fresh, RegId::CX)]));
        assert!(!pins.contains_key(&2), "the argument itself was pinned");
        assert_eq!(after.uses, vec![fresh], "the call still reads the argument");
        assert_eq!(
            after.requires,
            vec![(Held { value: fresh, width: 2, offset: 0 }, RegId::CX)],
            "a later spill must retain the ABI slot"
        );

        let (again, more) = constrained(&got, Some(&pins), &crate::backend::classes::RegisterClasses::m16());
        assert!(again == got && more.is_empty(), "constraining twice is not constraining once");
    }

    /// The split was supposed to free the value, and made it unplaceable.
    #[test]
    fn test_a_value_already_in_the_register_a_call_needs_is_not_split() {
        let call = semantics(Operation::Call, "call", vec![], vec![]);
        let mut call = Insn::new(0x10, Some((0x10, 0x15)), Some(call), vec![], vec![11]);
        call.requires = vec![(Held { value: 11, width: 2, offset: 0 }, RegId::CX)];
        let (got, pins) = constrained(
            &_body(vec![call]),
            Some(&pinned(&[(11, RegId::ECX)])),
            &crate::backend::classes::RegisterClasses::m16(),
        );
        let insns = &got.blocks[0].insns;
        assert_eq!(insns.len(), 1, "a copy was inserted for a value already there");
        assert_eq!(insns[0].uses, vec![11]);
        assert!(pins.get(&11).is_none_or(|register| *register == RegId::ECX), "re-pinned: {pins:?}");
        assert!(
            !pins.iter().any(|(value, register)| *register == RegId::CX && *value != 11),
            "a fresh value was pinned onto the same register: {pins:?}"
        );
    }

    /// The declared width is the only statement an idiom makes of one.
    #[test]
    fn test_a_value_already_in_the_register_an_idiom_wants_is_not_copied() {
        let restore = semantics(Operation::Restore, "restore", vec![], vec![]);
        let mut one = Insn::new(0x10, Some((0x10, 0x14)), Some(restore), vec![], vec![2]);
        one.requires = vec![(Held { value: 2, width: 4, offset: 0 }, RegId::EAX)];
        let body = LirBody::new(
            "one",
            0x10,
            vec![LirBlock::new(0x10, vec![Arc::new(one)]).into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        let (got, fixed) =
            constrained(&body, Some(&pinned(&[(2, RegId::EAX)])), &crate::backend::classes::RegisterClasses::m16());
        assert!(fixed.is_empty(), "a copy was minted for a value already in eax: {fixed:?}");
        assert_eq!(got.insns()[0].uses, vec![2], "the instruction was given a fresh value it did not need");
    }

    /// A word pinned to EAX is in AX where an idiom names EAX: it was copied
    /// again on every run (`stosw`'s value, 1,531 copies over vsgcc m32 made
    /// by the allocator after the early copies had placed them).
    #[test]
    fn test_a_word_already_in_the_wide_register_an_idiom_names_is_not_copied() {
        let restore = semantics(Operation::Restore, "restore", vec![], vec![]);
        let mut one = Insn::new(0x10, Some((0x10, 0x14)), Some(restore), vec![], vec![2]);
        one.requires = vec![(Held { value: 2, width: 2, offset: 0 }, RegId::EAX)];
        let body = LirBody::new(
            "one",
            0x10,
            vec![LirBlock::new(0x10, vec![Arc::new(one)]).into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        let (got, fixed) =
            constrained(&body, Some(&pinned(&[(2, RegId::EAX)])), &crate::backend::classes::RegisterClasses::m16());
        assert!(fixed.is_empty(), "a copy was minted for a word already in eax: {fixed:?}");
        assert_eq!(got.insns()[0].uses, vec![2]);
    }

    /// Constraining what was constrained adds nothing: the copies the first
    /// run made are where the instructions want them, a word in EAX among
    /// them.
    #[test]
    fn test_constraining_twice_is_constraining_once() {
        let restore = semantics(Operation::Restore, "restore", vec![], vec![]);
        let mut one = Insn::new(0x10, Some((0x10, 0x14)), Some(restore), vec![], vec![2]);
        one.requires = vec![(Held { value: 2, width: 2, offset: 0 }, RegId::EAX)];
        let body = LirBody::new(
            "one",
            0x10,
            vec![LirBlock::new(0x10, vec![Arc::new(one)]).into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        let classes = crate::backend::classes::RegisterClasses::m16();
        let (once, fixed) = constrained(&body, Some(&IndexMap::default()), &classes);
        assert!(!fixed.is_empty(), "the first run copies the word into eax");
        let (twice, again) = constrained(&once, Some(&fixed), &classes);
        assert!(again.keys().all(|value| fixed.contains_key(value)), "a second copy was made: {again:?}");
        assert_eq!(twice.insns().len(), once.insns().len());
    }

    /// A byte pinned to AH is not in AL: the low byte is a register of its own.
    #[test]
    fn test_a_byte_in_ah_is_copied_where_an_idiom_wants_al() {
        let restore = semantics(Operation::Restore, "restore", vec![], vec![]);
        let mut one = Insn::new(0x10, Some((0x10, 0x14)), Some(restore), vec![], vec![2]);
        one.requires = vec![(Held { value: 2, width: 1, offset: 0 }, RegId::AL)];
        let body = LirBody::new(
            "one",
            0x10,
            vec![LirBlock::new(0x10, vec![Arc::new(one)]).into()],
            IndexMap::default(),
            IndexMap::default(),
        );
        let (_, fixed) =
            constrained(&body, Some(&pinned(&[(2, RegId::AH)])), &crate::backend::classes::RegisterClasses::m16());
        assert!(!fixed.is_empty(), "a byte in ah was taken for one in al");
    }

    /// `a[i] = (char)i` into a frame array: `trunc` reads the low byte of the
    /// index in place, so one value needed a byte register (ax..dx) and si
    /// or di at once, and the allocator refused the body ("value may be in
    /// no register", #498). The byte read takes a word copy of its own.
    #[test]
    fn test_a_byte_read_of_a_frame_index_reads_a_copy() {
        let cell = Mem {
            index: Some(Held { value: 1, width: 2, offset: 0 }),
            through: RegId::BP,
            ..Mem::new(Some(Addr::new(Space::Frame, -70)), 1)
        };
        let body = _body(vec![
            Insn::new(
                0x10,
                Some((0x10, 0x12)),
                Some(semantics(Operation::Move, "mov", vec![held(1, 2)], vec![imm(0, 2)])),
                vec![1],
                vec![],
            ),
            Insn::new(
                0x12,
                Some((0x12, 0x14)),
                Some(semantics(Operation::Move, "mov", vec![held(2, 1)], vec![held(1, 1)])),
                vec![2],
                vec![1],
            ),
            Insn::new(
                0x14,
                Some((0x14, 0x17)),
                Some(semantics(Operation::Move, "mov", vec![Loc::Mem(cell)], vec![held(2, 1)])),
                vec![],
                vec![1, 2],
            ),
        ]);
        let stuck = |body: &LirBody| {
            let found = crate::backend::regclass::classes(
                body,
                &BTreeSet::new(),
                &target::BUILT_IN,
                &crate::backend::classes::RegisterClasses::m16(),
            );
            found
                .values()
                .filter(|class| {
                    target::order(Some(*class), &target::BUILT_IN, &crate::backend::classes::RegisterClasses::m16())
                        .is_empty()
                })
                .count()
        };
        assert_eq!(stuck(&body), 1, "premise: the value has no register");
        let got =
            super::distinct_classes(&body, 3, &target::BUILT_IN, &crate::backend::classes::RegisterClasses::m16());
        assert_eq!(stuck(&got), 0);
        let insns = got.insns();
        assert_eq!(insns.len(), 4, "one copy");
        assert!(insns[1].defines.len() == 1 && insns[1].uses == [1], "the copy reads the index");
    }

    /// `lea [v1 + v2]` with both read as bytes elsewhere: neither spelling of
    /// the pair (base BX/BP, index SI/DI) leaves both a register, the roles
    /// fall back to the source spelling and `v2`, an index, has no register
    /// that is also a byte register. `distinct_classes` saw only the byte
    /// reads (sc.c `_sc_alloc@3` under `--isel=shadow`: "could not place
    /// every range"). The pair's read of `v2` takes a copy of its own.
    #[test]
    fn test_a_byte_read_value_in_a_two_register_address_reads_a_copy_there() {
        let cell = Mem {
            base: Some(Held { value: 1, width: 2, offset: 0 }),
            index: Some(Held { value: 2, width: 2, offset: 0 }),
            ..Mem::new(Some(Addr::new(Space::Literal, 0)), 2)
        };
        let byte_read = |into: u32, from: u32, at: i64| {
            Insn::new(
                at,
                Some((at, at + 2)),
                Some(semantics(Operation::Move, "mov", vec![held(into, 1)], vec![held(from, 1)])),
                vec![into],
                vec![from],
            )
        };
        let body = _body(vec![
            Insn::new(
                0x10,
                Some((0x10, 0x12)),
                Some(semantics(Operation::Move, "mov", vec![held(1, 2)], vec![imm(0, 2)])),
                vec![1],
                vec![],
            ),
            Insn::new(
                0x12,
                Some((0x12, 0x14)),
                Some(semantics(Operation::Move, "mov", vec![held(2, 2)], vec![imm(0, 2)])),
                vec![2],
                vec![],
            ),
            byte_read(3, 1, 0x14),
            byte_read(4, 2, 0x16),
            byte_read(5, 2, 0x18),
            Insn::new(
                0x1a,
                Some((0x1a, 0x1d)),
                Some(semantics(Operation::Address, "lea", vec![held(6, 2)], vec![Loc::Mem(cell)])),
                vec![6],
                vec![1, 2],
            ),
        ]);
        let m16 = crate::backend::classes::RegisterClasses::m16();
        let stuck = |body: &LirBody| {
            let found = crate::backend::regclass::classes(body, &BTreeSet::new(), &target::BUILT_IN, &m16);
            found.values().filter(|class| target::order(Some(*class), &target::BUILT_IN, &m16).is_empty()).count()
        };
        assert_eq!(stuck(&body), 1, "premise: the index has no register");
        let got = super::distinct_classes(&body, 7, &target::BUILT_IN, &m16);
        assert_eq!(stuck(&got), 0);
    }

    /// m16 BASIC `Dot%` -O2: the coalescer joined a loop counter with its
    /// start, which the entry reads once as an index. The read confined the
    /// counter to si/di for the whole loop, and both array offsets read there
    /// as indexes were spilled. The cold index read takes a copy of its own
    /// after the coalescer, so the counter keeps every word register.
    #[test]
    fn test_a_counter_read_once_as_an_index_outside_its_loop_keeps_every_register() {
        let cell = Mem {
            base: Some(Held { value: 2, width: 2, offset: 0 }),
            index: Some(Held { value: 1, width: 2, offset: 0 }),
            ..Mem::new(Some(Addr::new(Space::Literal, 0)), 2)
        };
        let lea =
            _insn(semantics(Operation::Address, "lea", vec![held(3, 2)], vec![Loc::Mem(cell)]), &[3], &[2, 1], 0x14);
        let dec =
            _insn(semantics(Operation::Binary, "sub", vec![held(1, 2)], vec![held(1, 2), imm(1, 2)]), &[1], &[1], 0x20);
        let branch = _insn(semantics(Operation::Branch, "jne", vec![], vec![]), &[], &[], 0x22);
        let body = flow(vec![
            block_to(0x10, vec![defined(1, 0x10), defined(2, 0x12), lea], &[0x20]),
            block_to(0x20, vec![dec, branch], &[0x20, 0x30]),
            block_to(0x30, vec![], &[]),
        ]);
        let m16 = crate::backend::classes::RegisterClasses::m16();
        let indexes = m16.word_indexes.clone();
        let class_of_1 = |body: &LirBody| {
            crate::backend::regclass::classes(body, &BTreeSet::from([1]), &target::BUILT_IN, &m16).get(&1).cloned()
        };
        assert_eq!(class_of_1(&body), Some(indexes.clone()), "premise: the counter is confined to the indexes");
        let mut step = super::ColdReadCopies {
            classes: m16.clone(),
            segments: target::BUILT_IN.clone(),
            pinned: IndexMap::default(),
        };
        let got = crate::model::passes::LIRTransform::transform(&mut step, body).expect("copies");
        assert_ne!(class_of_1(&got), Some(indexes), "the counter is still confined to si/di");
    }

    // ---- hoisted ----

    fn block_to(
        at: i64,
        insns: Vec<Insn>,
        succ: &[i64],
    ) -> LirBlock {
        LirBlock { succ: succ.to_vec().into(), ..LirBlock::new(at, insns.into_iter().map(Arc::new).collect()) }
    }

    fn flow(blocks: Vec<LirBlock>) -> LirBody {
        LirBody::new(
            "one",
            0,
            blocks.into_iter().map(crate::model::lir::Block::from).collect::<Vec<_>>(),
            IndexMap::default(),
            IndexMap::default(),
        )
    }

    fn defined(
        value: u32,
        at: i64,
    ) -> Insn {
        _insn(semantics(Operation::Move, "mov", vec![held(value, 2)], vec![imm(5, 2)]), &[value], &[], at)
    }

    fn copied(
        into: u32,
        from: u32,
        at: i64,
    ) -> Insn {
        _insn(semantics(Operation::Move, "mov", vec![held(into, 2)], vec![held(from, 2)]), &[into], &[from], at)
    }

    /// A read of `value` in `register`, as a far access reads its selector or a
    /// shift its count.
    fn reads_in(
        value: u32,
        register: RegId,
        result: u32,
        at: i64,
    ) -> Insn {
        let mut one = _insn(
            semantics(Operation::Move, "mov", vec![held(result, 2)], vec![held(value, 2)]),
            &[result],
            &[value],
            at,
        );
        one.requires = vec![(Held { value, width: 2, offset: 0 }, register)];
        one
    }

    fn at_block(
        body: &LirBody,
        at: i64,
    ) -> Vec<u32> {
        body.blocks.iter().find(|one| one.at == at).unwrap().insns.iter().flat_map(|one| one.defines.clone()).collect()
    }

    /// bench/huge -O2: the selector of a far access, copied into ES in the loop
    /// on every trip (`ES := mov CX` 40,200 times a loop) though it is made
    /// before the loop and nothing else in it uses ES.
    #[test]
    fn test_an_invariant_copy_into_a_required_register_leaves_the_loop() {
        let body = flow(vec![
            block_to(0, vec![defined(1, 0)], &[10]),
            block_to(10, vec![copied(2, 1, 10), reads_in(2, RegId::ES, 3, 12)], &[10, 20]),
            block_to(20, vec![], &[]),
        ]);
        let done = hoisted(&body, &pinned(&[(2, RegId::ES)]));
        assert_eq!(at_block(&done, 0), vec![1, 2], "made once, after its source");
        assert_eq!(at_block(&done, 10), vec![3]);
    }

    /// A general register is left alone: held for the loop it costs the rest of
    /// the loop a register (x_radix m32 -Os grew 68 B of spills when a shift
    /// count was kept in CX).
    #[test]
    fn test_a_copy_into_a_general_register_stays_in_the_loop() {
        let body = flow(vec![
            block_to(0, vec![defined(1, 0)], &[10]),
            block_to(10, vec![copied(2, 1, 10), reads_in(2, RegId::CX, 3, 12)], &[10, 20]),
            block_to(20, vec![], &[]),
        ]);
        let done = hoisted(&body, &pinned(&[(2, RegId::CX)]));
        assert_eq!(at_block(&done, 10), vec![2, 3]);
    }

    /// With no segment register pinned nothing is moved, yet every loop's
    /// blocks were scanned for it: 131 M Ir of memory_expansion -O2's 255 M
    /// regalloc prepare (221 functions).
    #[test]
    fn test_no_loop_is_scanned_where_no_segment_register_is_pinned() {
        let body = flow(vec![
            block_to(0, vec![defined(1, 0)], &[10]),
            block_to(10, vec![copied(2, 1, 10), reads_in(2, RegId::CX, 3, 12)], &[10, 20]),
            block_to(20, vec![], &[]),
        ]);
        let _ = hoisted(&body, &pinned(&[(2, RegId::CX)]));
        assert_eq!(body.facts.0.counted("hoist-loops"), 0);
        let _ = hoisted(&body, &pinned(&[(2, RegId::ES)]));
        assert_eq!(body.facts.0.counted("hoist-loops"), 1, "premise: a segment register is scanned for");
    }

    #[test]
    fn test_a_copy_of_a_value_the_loop_changes_stays() {
        let body = flow(vec![
            block_to(0, vec![], &[10]),
            block_to(10, vec![defined(1, 10), copied(2, 1, 11), reads_in(2, RegId::ES, 3, 12)], &[10, 20]),
            block_to(20, vec![], &[]),
        ]);
        let done = hoisted(&body, &pinned(&[(2, RegId::ES)]));
        assert_eq!(at_block(&done, 10), vec![1, 2, 3]);
    }

    #[test]
    fn test_a_loop_that_clobbers_the_register_keeps_the_copy_in_it() {
        let mut call = _insn(semantics(Operation::Call, "call", vec![], vec![]), &[], &[], 11);
        call.clobbers = BTreeSet::from([RegId::ES]);
        let body = flow(vec![
            block_to(0, vec![defined(1, 0)], &[10]),
            block_to(10, vec![copied(2, 1, 10), call, reads_in(2, RegId::ES, 3, 12)], &[10, 20]),
            block_to(20, vec![], &[]),
        ]);
        let done = hoisted(&body, &pinned(&[(2, RegId::ES)]));
        assert_eq!(at_block(&done, 10), vec![2, 3]);
    }

    #[test]
    fn test_a_second_value_in_the_register_keeps_both_copies_in_the_loop() {
        let body = flow(vec![
            block_to(0, vec![defined(1, 0), defined(4, 1)], &[10]),
            block_to(
                10,
                vec![copied(2, 1, 10), reads_in(2, RegId::ES, 3, 11), copied(5, 4, 12), reads_in(5, RegId::ES, 6, 13)],
                &[10, 20],
            ),
            block_to(20, vec![], &[]),
        ]);
        let done = hoisted(&body, &pinned(&[(2, RegId::ES), (5, RegId::ES)]));
        assert_eq!(at_block(&done, 10), vec![2, 3, 5, 6]);
    }

    #[test]
    fn test_a_loop_with_two_preheaders_is_left_alone() {
        let body = flow(vec![
            block_to(0, vec![defined(1, 0)], &[1, 2]),
            block_to(1, vec![], &[10]),
            block_to(2, vec![], &[10]),
            block_to(10, vec![copied(2, 1, 10), reads_in(2, RegId::ES, 3, 12)], &[10, 20]),
            block_to(20, vec![], &[]),
        ]);
        let done = hoisted(&body, &pinned(&[(2, RegId::ES)]));
        assert_eq!(at_block(&done, 10), vec![2, 3]);
    }
}

#[cfg(test)]
mod laziness_tests {
    use super::*;
    use crate::model::lir::LirBlock;

    /// A body no read confines worked out its loop depths and walked every
    /// operand for the deepest reference of each value (34 M of
    /// memory_expansion -O2, in `distinct_classes_given`).
    #[test]
    fn a_body_with_no_confining_reads_works_out_no_loop_depths() {
        let block = LirBlock::new(0, vec![]);
        let body =
            LirBody::new("t", 0, crate::model::lir::shared(vec![block]), IndexMap::default(), IndexMap::default());
        assert!(distinct_classes_given(&body, 0, &[]).is_none());
        assert_eq!(body.facts.0.runs::<crate::analysis::graph::LoopDepths>(), 0);
    }

    /// The classes of a value's reads were intersected into sets to learn
    /// whether any register is common (28.6 M Ir of memory_expansion -O2 in
    /// `distinct_classes_given`); the count must be the intersection's size.
    #[test]
    fn shared_counts_the_registers_every_class_holds() {
        let set = |registers: &[RegId]| registers.iter().copied().collect::<BTreeSet<RegId>>();
        let (ax_bx, bx_cx, si_di) =
            (set(&[RegId::AX, RegId::BX]), set(&[RegId::BX, RegId::CX]), set(&[RegId::SI, RegId::DI]));
        assert_eq!(shared([].iter()), None);
        assert_eq!(shared([&ax_bx].into_iter()), Some(2));
        assert_eq!(shared([&ax_bx, &bx_cx].into_iter()), Some(1));
        assert_eq!(shared([&ax_bx, &bx_cx, &si_di].into_iter()), Some(0));
    }
}

/// POC (LLRM_FIXED_COPIES_EARLY): the copies into and out of required
/// registers made before TwoAddress and the coalescer, where the pin's ISel
/// makes them (`CopyToReg`/`CopyFromReg`), instead of inside `RegAlloc`.
/// The pins `confined` admits. A pin outside every register its value's uses
/// allow is released: the delivery that made it is split instead. A selector
/// pin is released for the allocator to choose again, unless a fixed operand
/// placed it (`kept`). The value is named when a released pin has no
/// delivering occurrence to split (only meaningful before any split).
pub fn admitted(
    body: &LirBody,
    pinned: &IndexMap<u32, RegId>,
    confined: &regclass::Classes,
    segments: &target::Segments,
    kept: &IndexMap<u32, RegId>,
) -> (IndexMap<u32, RegId>, Option<u32>) {
    let regs = body.regs();
    let outside: BTreeSet<u32> = pinned
        .iter()
        .filter(|(value, register)| {
            confined
                .get(*value)
                .is_some_and(|choices| !choices.iter().any(|choice| ir::root(*choice) == ir::root(**register)))
        })
        .map(|(value, _register)| *value)
        .collect();
    let undelivered = if outside.is_empty() {
        None
    } else {
        let delivered: BTreeSet<u32> = body
            .blocks
            .iter()
            .flat_map(|block| &block.insns)
            .flat_map(|one| one.delivers.iter().map(|(held, _register)| held.value))
            .collect();
        outside.difference(&delivered).next().copied()
    };
    let selectors: BTreeSet<RegId> = segments.selectors.iter().copied().collect();
    let kept_pins = pinned
        .iter()
        .filter(|(value, register)| {
            !outside.contains(*value)
                && (kept.contains_key(*value)
                    || !(regs.is_segment(**register) && confined.get(*value) == Some(&selectors)))
        })
        .map(|(value, register)| (*value, *register))
        .collect();
    (kept_pins, undelivered)
}

pub struct FixedCopies {
    pub classes: std::rc::Rc<RegisterClasses>,
    pub size: bool,
    pub segments: crate::backend::target::Segments,
    /// The pins the allocator is given (`RegAlloc::new`).
    pub pinned: IndexMap<u32, RegId>,
}

#[cfg(test)]
impl FixedCopies {
    /// The step as the m16 built-in target runs it, before an allocator given
    /// `pinned`.
    pub(crate) fn m16(pinned: &IndexMap<u32, RegId>) -> Self {
        Self {
            classes: RegisterClasses::m16(),
            size: false,
            segments: target::BUILT_IN.clone(),
            pinned: pinned.clone(),
        }
    }
}

impl crate::model::passes::LIRTransform for FixedCopies {
    fn class_name(&self) -> &'static str {
        "FixedCopies"
    }

    fn name(&self) -> &str {
        "fixedcopies"
    }

    fn transform(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, String> {
        if body.blocks.iter().any(|block| !block.phis.is_empty()) {
            return Ok(body);
        }
        // What the allocator did before its own constraints: a value read in
        // two classes takes a copy for each, and a far operand names its
        // selector.
        let mut given = self.pinned.clone();
        for (value, register) in &body.pins {
            given.entry(*value).or_insert(*register);
        }
        let floor = given.keys().copied().max().map_or(0, |one| one + 1);
        let (uses, mut confined) = regclass::confining(&body, &self.segments, &self.classes);
        // The cold reads wait for `ColdReadCopies`: the coalescer's joins make
        // most of them.
        let mut body = match peeled_given(&body, floor, &uses, Peels { disjoint: true, cold_reads: false }) {
            Some(peeled) => {
                confined = regclass::classes(&peeled, &BTreeSet::new(), &self.segments, &self.classes);
                peeled
            }
            None => body,
        };
        if let Some(rewritten) = regclass::explicit_selectors_given(&body, Some(&given), &self.segments, &confined) {
            confined = regclass::classes(&rewritten, &BTreeSet::new(), &self.segments, &self.classes);
            body = rewritten;
        }
        let (given, undelivered) = admitted(&body, &given, &confined, &self.segments, &body.pins);
        if let Some(value) = undelivered {
            return Err(format!(
                "value#{value} is pinned outside its register class and has no defining occurrence to split"
            ));
        }
        let (mut made, fixed) = constrained(&body, Some(&given), &self.classes, self.size);
        if let Some(value) =
            fixed.iter().find(|(value, register)| given.get(*value).is_some_and(|had| had != *register))
        {
            return Err(format!("value#{} is pinned and required in different registers", value.0));
        }
        // A pin released above leaves the body too.
        made.pins.retain(|value, _register| given.contains_key(value));
        made.pins.extend(fixed.iter().map(|(value, register)| (*value, *register)));
        let mut made = hoisted(&made, &fixed);
        // A copy of an undefined value is undefined too.
        if made.insns().iter().any(|one| crate::processimpdefs::implicit_def_of(one).is_some()) {
            made = crate::processimpdefs::processed_before_allocation(&made);
        }
        Ok(made)
    }
}

/// `InstrEmitter.cpp`'s `MinRCSize` copies for cold reads: a read outside a
/// value's deepest loop that would leave it fewer than four registers reads a
/// copy of its own. DEVIATE CR-1 greedy-anyisa 2027-01-14: the pin makes them
/// at selection; here they wait for the coalescer, whose joins make most of
/// them (m16 `Dot%`: joining a counter with its start, read once as an index,
/// left the counter in si and spilled both array offsets). `machined` keeps the
/// cheaper of the function with and without them. Exit: closes when greedy's
/// `tryInstructionSplit` (`regionsplit.rs`) is translated and the cold
/// narrow-read counter is unchanged on the 230-EXE Os gate. Renewed
/// 2026-12-15: `tryInstructionSplit` is translated (`regionsplit.rs`), the
/// first half of the exit; the counter with the step removed is not yet
/// measured (needs a gate run):
/// docs/working/cr1-remove-step-card-2026-12-15.md.
/// Recorded measure: the cold narrow-read counter; re-measure by 2027-01-07,
/// owner greedy-anyisa.
pub struct ColdReadCopies {
    pub classes: std::rc::Rc<RegisterClasses>,
    pub segments: crate::backend::target::Segments,
    /// The pins the allocator is given (`RegAlloc::new`).
    pub pinned: IndexMap<u32, RegId>,
}

impl crate::model::passes::LIRTransform for ColdReadCopies {
    fn class_name(&self) -> &'static str {
        "ColdReadCopies"
    }

    fn name(&self) -> &str {
        "coldreadcopies"
    }

    fn transform(
        &mut self,
        body: LirBody,
    ) -> Result<LirBody, String> {
        if !NARROW.with(Cell::get) || body.blocks.iter().any(|block| !block.phis.is_empty()) {
            return Ok(body);
        }
        // A pinned value's register is chosen; `FixedCopies` placed its reads.
        let pinned = |value: u32| self.pinned.contains_key(&value) || body.pins.contains_key(&value);
        let floor = self.pinned.keys().chain(body.pins.keys()).copied().max().map_or(0, |one| one + 1);
        let uses: Vec<regclass::Use> = regclass::confining_uses(&body, &self.segments, &self.classes)
            .into_iter()
            .filter(|one| !pinned(one.value))
            .collect();
        Ok(peeled_given(&body, floor, &uses, Peels { disjoint: false, cold_reads: true }).unwrap_or(body))
    }
}
