//! Frame slots of a dword or more laid on a dword where a procedure's entry
//! phase (its SP at entry, modulo a dword) is known: DEVIATE STACK-PHASE (row
//! M16-STACK-PHASE). A real-mode frame keeps SP even only, and a dword operand
//! across a dword boundary costs the 486 and the P5 3 clocks
//! (`Profile::misaligned_dword_clocks`).
//!
//! # How it works
//! The start-up calls `main` at a phase the target states
//! (`Target::start_up_call_phase`). A callee's phase is its caller's less the
//! bytes the caller holds at the call and the return address, walked over
//! every call the module makes, a call through a pointer reaching every
//! procedure whose address is taken. A procedure whose calls disagree, that
//! no call reaches, or that an interrupt enters, has no phase and keeps its
//! layout. A public or address-taken procedure takes the phase of its visible
//! calls: a caller in another module is a guess, and a wrong one costs clocks,
//! never correctness.
//!
//! A recursion whose calls step the phase by a slot (each level 2 bytes off
//! its caller's: frames' `fib`, bintree's `walk`, recchop's `chop`, recpow's
//! `power`, in C, Nib and both BASIC runtimes) has no phase. The fewest members
//! of the call cycle whose locals grow by a slot, so that every call inside it
//! steps by whole dwords, are padded where each member then has a phase and one
//! holds a dword slot it may lay on a dword (`padded_cycles`). The pad goes in
//! the `sub sp` already there: no code byte, stack at every level, which the
//! stack checks count. A cycle no pad makes agree keeps its layout. Mutual
//! recursion has no corpus case; a unit test holds it.
//!
//! A frame the BASIC runtime's entry call builds (B$ENRA) is BP and
//! `Procedure::entry` below the entry SP, which no instruction shows: its
//! callees' phases count it, and the frame keeps the runtime's layout.
//!
//! A procedure with a phase has its slots below BP laid again from BP down
//! (`relayout::rehomed`): a slot with a dword cell, or whose address is taken,
//! on a dword, the rest on their old parity; the frame grows by a multiple of
//! a dword, so every call's phase stays as it was.
//!
//! # Example
//! `kernel` of `test_stack_phase.py` (x86-m16 bench tests), two `long` locals
//! in a loop, entered at 0 modulo a dword through its one caller: BP is at 2,
//! so `[bp-4]` and `[bp-8]` cross a dword on every access, 3 clocks each.
//!
//! ```text
//! before                            after
//!   sub sp, 8                         sub sp, 12
//!   mov dword ptr [bp-4], 0           mov dword ptr [bp-6], 0
//!   mov dword ptr [bp-8], 1           mov dword ptr [bp-10], 1
//!   add dword ptr [bp-4], ecx         add dword ptr [bp-6], ecx
//! ```
//!
//! # Runs
//! Before the stack checks weigh the frames, where the target states
//! `start_up_call_phase` and the CPU prices a misaligned dword: in
//! `assembled_by` (`assemble.rs`) from C's and Nib's `main`, in BASIC's
//! `assembled` (`driver/basic.rs`) from the module body, at the phase its
//! runtime enters it (`Target::basic_module_call_phase`).

use std::collections::BTreeMap;

use crate::backend::masm;
use crate::backend::stackusage::{entry_bytes, moved};
use crate::model::ir::{Loc, Operation, Space};
use crate::support::hash::IndexMap;

const DWORD: i64 = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase {
    Known(i64),
    Conflict,
}

fn join(
    old: Option<Phase>,
    new: Phase,
) -> Phase {
    match (old, new) {
        (None, new) => new,
        (Some(Phase::Known(a)), Phase::Known(b)) if a == b => Phase::Known(a),
        _ => Phase::Conflict,
    }
}

/// One call of a procedure: whom (None: through a pointer), whether a far
/// call, the bytes the caller holds below its entry SP at the call, and
/// whether it is a sibling call (the callee takes the caller's return).
struct Site {
    callee: Option<String>,
    far: bool,
    depth: i64,
    sibling: bool,
}

fn sites(
    procedure: &masm::Procedure,
    slot: i64,
    shelled: bool,
) -> Vec<Site> {
    // A frame the runtime's entry call builds (B$ENRA) is BP pushed and
    // `procedure.entry` below it, which no instruction shows.
    let entry = if procedure.entry != 0 {
        slot + procedure.entry
    } else if shelled {
        entry_bytes(procedure, slot)
    } else {
        0
    };
    let mut found = Vec::new();
    for block in &procedure.body.blocks {
        let mut held = 0_i64;
        for one in block.insns.iter() {
            let Some(what) = one.what.as_ref() else { continue };
            let on_sp = |loc: Option<&Loc>| {
                matches!(
                    loc,
                    Some(Loc::Reg(r)) if r.register == procedure.registers.stack
                )
            };
            match what.op {
                Operation::Push => held += moved(what, slot),
                Operation::Pop => {
                    held -= what
                        .dests
                        .first()
                        .map_or(
                            slot,
                            |one| match one {
                                Loc::Reg(register) => i64::from(register.width),
                                _ => slot,
                            },
                        )
                }
                Operation::Binary if on_sp(what.dests.first()) => {
                    let amount = match what.sources.get(1).or(what.sources.first()) {
                        Some(Loc::Imm(amount)) => amount.value,
                        _ => 0,
                    };
                    match what.name.as_deref() {
                        Some("sub") => held += amount,
                        Some("add") => held -= amount,
                        _ => {}
                    }
                }
                Operation::Call => {
                    let callee = procedure.callees.get(&one.at);
                    if callee.is_some_and(|callee| callee.code.is_some()) {
                        continue;
                    }
                    found.push(Site {
                        callee: callee.map(|callee| callee.name.clone()).filter(|_| !what.indirect),
                        far: callee.map_or(procedure.far, |callee| callee.far),
                        depth: entry + held,
                        sibling: false,
                    });
                    held -= callee.map_or(what.pops.unwrap_or(0), |callee| callee.pops);
                }
                _ if what.is_sibling_call() => {
                    let callee = procedure.callees.get(&one.at);
                    found.push(Site {
                        callee: callee.map(|callee| callee.name.clone()).filter(|_| !what.indirect),
                        far: callee.map_or(procedure.far, |callee| callee.far),
                        depth: 0,
                        sibling: true,
                    });
                }
                _ => {}
            }
        }
    }
    found
}

/// The phase `site` of `caller`, entered at `entry`, gives its callee.
fn stepped(
    entry: i64,
    caller: &masm::Procedure,
    site: &Site,
    target: &dyn llrm_target::Target,
) -> i64 {
    let sp = if site.sibling { entry + target.return_address_bytes(caller.far) } else { entry - site.depth };
    (sp - target.return_address_bytes(site.far)).rem_euclid(DWORD)
}

/// The phases `seeded` fixes, and those its calls give the rest: a procedure
/// two calls give different phases has none.
fn propagated(
    procedures: &[masm::Procedure],
    calls: &[Vec<Site>],
    target: &dyn llrm_target::Target,
    addressed: &[usize],
    seeded: &BTreeMap<usize, Phase>,
) -> BTreeMap<usize, Phase> {
    let by_name: BTreeMap<&str, usize> =
        procedures.iter().enumerate().map(|(at, one)| (one.name.as_str(), at)).collect();
    let mut phase = seeded.clone();
    loop {
        let mut next = seeded.clone();
        for (at, caller) in procedures.iter().enumerate() {
            let Some(&from) = phase.get(&at) else { continue };
            for site in &calls[at] {
                let value = match from {
                    Phase::Known(entry) => Phase::Known(stepped(entry, caller, site, target)),
                    Phase::Conflict => Phase::Conflict,
                };
                let callees: Vec<usize> = match &site.callee {
                    Some(name) => by_name.get(name.as_str()).copied().into_iter().collect(),
                    None => addressed.to_vec(),
                };
                for callee in callees.into_iter().filter(|callee| !seeded.contains_key(callee)) {
                    let joined = join(next.get(&callee).copied(), value);
                    next.insert(callee, joined);
                }
            }
        }
        if next == phase {
            return phase;
        }
        phase = next;
    }
}

/// The entry phase of each procedure that has one, `main` (the procedure
/// named so) entered by a call at `call_phase`.
fn phases(
    procedures: &[masm::Procedure],
    entered_directly: &dyn Fn(&str) -> bool,
    shelled: &dyn Fn(&masm::Procedure) -> bool,
    target: &dyn llrm_target::Target,
    main: &str,
    call_phase: i64,
) -> BTreeMap<String, i64> {
    let slot = target.stack_slot_bytes();
    let calls: Vec<Vec<Site>> = procedures.iter().map(|one| sites(one, slot, shelled(one))).collect();
    // An indirect call may reach any procedure whose address is taken.
    let addressed: Vec<usize> = (0..procedures.len()).filter(|at| !entered_directly(&procedures[*at].name)).collect();
    let mut seeded: BTreeMap<usize, Phase> = BTreeMap::new();
    for (at, one) in procedures.iter().enumerate() {
        if one.interrupt.is_some() {
            seeded.insert(at, Phase::Conflict);
        } else if one.name == main {
            seeded.insert(at, Phase::Known((call_phase - target.return_address_bytes(one.far)).rem_euclid(DWORD)));
        }
    }
    propagated(procedures, &calls, target, &addressed, &seeded)
        .into_iter()
        .filter_map(|(at, one)| match one {
            Phase::Known(value) => Some((procedures[at].name.clone(), value)),
            Phase::Conflict => None,
        })
        .collect()
}

/// Each slot below BP of `procedure` (its first byte): whether it wants a
/// dword (a dword or wider cell of it, or its address taken) and the most
/// bytes past its first that a cell of it without an index reaches. None where
/// a frame cell below BP names no slot.
fn slots(procedure: &masm::Procedure) -> Option<BTreeMap<i64, (bool, i64)>> {
    let mut found: BTreeMap<i64, (bool, i64)> = BTreeMap::new();
    for one in procedure.body.iter_insns() {
        let Some(what) = one.what.as_ref() else { continue };
        for place in what.dests.iter().chain(&what.sources) {
            // An indexed cell's displacement says nothing of how far it
            // reaches; its slot moves whole, so the index still lands in it.
            let (addr, width, reaches) = match place {
                Loc::Mem(cell) => (
                    cell.addr,
                    i64::from(cell.width),
                    cell.index.is_none() && cell.index_through == llrm_lir::registers::RegId::None,
                ),
                Loc::Address(cell) => (cell.addr, 0, false),
                _ => continue,
            };
            let Some(addr) = addr.filter(|addr| addr.space == Space::Frame && addr.disp < 0) else { continue };
            let home = addr.slot_home()?;
            if home >= 0 {
                continue;
            }
            let (wants, reach) = found.entry(home).or_default();
            *wants |= width >= DWORD || matches!(place, Loc::Address(_));
            if reaches {
                *reach = (*reach).max(addr.disp - home + width);
            }
        }
    }
    Some(found)
}

/// New first bytes for `procedure`'s slots, BP at `bp` modulo a dword: laid
/// from BP down in their order, each in the room up to the next slot, a slot
/// that wants a dword on one and the rest on their old parity; and the bytes
/// the frame grows by past its reserve, a multiple of a dword. None where
/// nothing moves, or where a cell reaches past its slot's room (a far pointer
/// read with `les` over two word slots), which a move of the slot alone would
/// split.
fn placed(
    procedure: &masm::Procedure,
    bp: i64,
) -> Option<(IndexMap<i64, i64>, i64)> {
    let slots = slots(procedure)?;
    if !slots.iter().any(|(home, (wants, _))| *wants && (bp + home).rem_euclid(DWORD) != 0) {
        return None;
    }
    let mut homes = IndexMap::default();
    let (mut above, mut cursor) = (0_i64, 0_i64);
    for (&home, &(wants, reach)) in slots.iter().rev() {
        let room = above - home;
        if reach > room {
            return None;
        }
        let mut new = cursor - room;
        while (if wants { bp + new } else { new - home }).rem_euclid(if wants { DWORD } else { 2 }) != 0 {
            new -= 1;
        }
        homes.insert(home, new);
        (above, cursor) = (home, new);
    }
    // Bytes the frame reserves below its lowest slot (a cycle's pad,
    // `padded_cycles`) take the first of what the new layout reaches past it.
    let grown = (-procedure.reserve - cursor).max(0);
    Some((homes, (grown + DWORD - 1) / DWORD * DWORD))
}

/// The symbol of the program's `main` in `module`, as its convention may have
/// spelled it already (Watcom's `main_`) in `format`.
pub fn main_symbol<'a>(
    module: &llrm_mir::Module,
    names: &'a IndexMap<(Space, i64), String>,
    target: &dyn llrm_target::Target,
    format: &str,
) -> Option<&'a String> {
    let is_main = |one: &llrm_mir::module::GlobalValue| {
        one.name
            .as_deref()
            .is_some_and(
                |name| name == "main"
                    || one
                        .function()
                        .and_then(|function| target.calling().by_number(function.calling_convention))
                        .and_then(|convention| convention.decorated(format, "main"))
                        .is_some_and(|spelled| spelled == name),
            )
    };
    let at = module.globals.iter().position(is_main)?;
    names.get(&(Space::Segment, at as i64))
}

/// `laid_on_dwords` where the target keeps the phase model (it states
/// `start_up_call_phase`), the CPU prices a misaligned dword and `call_phase`,
/// where the program's start-up calls `main`, is known. `shelled`: whether a
/// procedure runs the entry masm builds for it (`masm::_frame_parts`).
#[allow(clippy::too_many_arguments)]
pub fn laid_from_start_up(
    procedures: &mut [masm::Procedure],
    module: &llrm_mir::Module,
    names: &IndexMap<(Space, i64), String>,
    shelled: &dyn Fn(&masm::Procedure) -> bool,
    target: &dyn llrm_target::Target,
    cpu: &crate::backend::cpu::Profile,
    main: &str,
    call_phase: Option<i64>,
) {
    let modelled = target.start_up_call_phase().is_some() && cpu.misaligned_dword_clocks > 0;
    let Some(call_phase) = call_phase.filter(|_| modelled) else { return };
    let entered_directly = masm::entered_directly(module, names);
    llrm_support::debug::timed("stack phase", || {
        laid_on_dwords(procedures, &entered_directly, shelled, target, main, call_phase)
    });
}

/// Each procedure of `procedures` with a known phase and a frame, its slots
/// laid on dwords where some lie off one; `main` is the name of the
/// program's `main`, entered by a call at `call_phase`.
pub fn laid_on_dwords(
    procedures: &mut [masm::Procedure],
    entered_directly: &dyn Fn(&str) -> bool,
    shelled: &dyn Fn(&masm::Procedure) -> bool,
    target: &dyn llrm_target::Target,
    main: &str,
    call_phase: i64,
) {
    let slot = target.stack_slot_bytes();
    padded_cycles(procedures, entered_directly, shelled, target, main, call_phase);
    let known = phases(procedures, entered_directly, shelled, target, main, call_phase);
    for procedure in procedures.iter_mut() {
        let Some(&entry) = known.get(&procedure.name) else { continue };
        if !layable(procedure) {
            continue;
        }
        // The entry SP is below the return address already; BP is it less the
        // saved BP.
        if let Ok(Some((body, grown))) = relaid(procedure, (entry - slot).rem_euclid(DWORD)) {
            procedure.body = body;
            masm::grow_locals(procedure, grown);
        }
    }
}

/// `procedure`'s body with its slots laid on dwords, BP at `bp` modulo a
/// dword, and the bytes its frame grows by; None where every slot that wants a
/// dword has one already; Err where the move is refused (`placed`,
/// `relayout::rehomed`).
fn relaid(
    procedure: &masm::Procedure,
    bp: i64,
) -> Result<Option<(crate::model::lir::LirBody, i64)>, ()> {
    let on_dwords = slots(procedure)
        .is_some_and(|slots| slots.iter().all(|(home, (wants, _))| !wants || (bp + home).rem_euclid(DWORD) == 0));
    if on_dwords {
        return Ok(None);
    }
    let (homes, grown) = placed(procedure, bp).ok_or(())?;
    let body = crate::backend::relayout::rehomed(&procedure.body, &homes).ok_or(())?;
    Ok(Some((body, grown)))
}

/// Whether the pass may lay `procedure`'s slots: a frame of its own, not one
/// the runtime's entry builds (BASIC's, `entry`) nor one laid for size.
fn layable(procedure: &masm::Procedure) -> bool {
    framed(procedure) && procedure.entry == 0 && !procedure.size
}

/// The most members of one call cycle whose pads are tried, every subset.
const PADDED_MOST: usize = 8;

/// Whether a slot of locals more costs `procedure` nothing but stack: its
/// `sub sp` is there and keeps a byte immediate.
fn paddable(
    procedure: &masm::Procedure,
    slot: i64,
) -> bool {
    layable(procedure)
        && procedure.interrupt.is_none()
        && procedure.reserve > slot
        && procedure.reserve + slot <= i64::from(i8::MAX)
}

/// The call cycles of the direct calls `calls` name (strongly connected
/// components holding a call), Tarjan's, each as its procedures.
fn cycles(
    procedures: &[masm::Procedure],
    calls: &[Vec<Site>],
) -> Vec<Vec<usize>> {
    let by_name: BTreeMap<&str, usize> =
        procedures.iter().enumerate().map(|(at, one)| (one.name.as_str(), at)).collect();
    let edges: Vec<Vec<usize>> = calls
        .iter()
        .map(|sites| sites.iter().filter_map(|site| by_name.get(site.callee.as_deref()?).copied()).collect())
        .collect();
    let unseen = usize::MAX;
    let (mut index, mut low, mut on) = (vec![unseen; edges.len()], vec![0; edges.len()], vec![false; edges.len()]);
    let (mut stack, mut found, mut next) = (Vec::new(), Vec::new(), 0);
    for root in 0..edges.len() {
        if index[root] != unseen {
            continue;
        }
        let mut work = vec![(root, 0_usize)];
        (index[root], low[root], on[root]) = (next, next, true);
        stack.push(root);
        next += 1;
        while let Some(&(at, edge)) = work.last() {
            if let Some(&to) = edges[at].get(edge) {
                work.last_mut().expect("a procedure is open").1 += 1;
                if index[to] == unseen {
                    (index[to], low[to], on[to]) = (next, next, true);
                    stack.push(to);
                    next += 1;
                    work.push((to, 0));
                } else if on[to] {
                    low[at] = low[at].min(index[to]);
                }
                continue;
            }
            work.pop();
            if let Some(&(parent, _)) = work.last() {
                low[parent] = low[parent].min(low[at]);
            }
            if low[at] == index[at] {
                let mut component = Vec::new();
                while let Some(one) = stack.pop() {
                    on[one] = false;
                    component.push(one);
                    if one == at {
                        break;
                    }
                }
                if component.len() > 1 || edges[at].contains(&at) {
                    found.push(component);
                }
            }
        }
    }
    found
}

/// Whether the calls inside `cycle` agree: each member entered at one phase
/// relative to the first, whichever member's call reaches it.
fn steady(
    procedures: &[masm::Procedure],
    cycle: &[usize],
    shelled: &dyn Fn(&masm::Procedure) -> bool,
    target: &dyn llrm_target::Target,
) -> bool {
    let slot = target.stack_slot_bytes();
    let member: BTreeMap<&str, usize> = cycle.iter().map(|&at| (procedures[at].name.as_str(), at)).collect();
    let mut phase: BTreeMap<usize, i64> = BTreeMap::from([(cycle[0], 0)]);
    let mut work = vec![cycle[0]];
    while let Some(at) = work.pop() {
        let caller = &procedures[at];
        for site in sites(caller, slot, shelled(caller)) {
            let Some(&to) = site.callee.as_deref().and_then(|name| member.get(name)) else { continue };
            let value = stepped(phase[&at], caller, &site, target);
            match phase.get(&to) {
                Some(&had) if had != value => return false,
                Some(_) => {}
                None => {
                    phase.insert(to, value);
                    work.push(to);
                }
            }
        }
    }
    true
}

/// Each call cycle whose members' calls disagree, its fewest members padded
/// by a slot so they agree, as the module's header says.
fn padded_cycles(
    procedures: &mut [masm::Procedure],
    entered_directly: &dyn Fn(&str) -> bool,
    shelled: &dyn Fn(&masm::Procedure) -> bool,
    target: &dyn llrm_target::Target,
    main: &str,
    call_phase: i64,
) {
    let slot = target.stack_slot_bytes();
    let calls: Vec<Vec<Site>> = procedures.iter().map(|one| sites(one, slot, shelled(one))).collect();
    for cycle in cycles(procedures, &calls) {
        if steady(procedures, &cycle, shelled, target) {
            continue;
        }
        let candidates: Vec<usize> = cycle.iter().copied().filter(|&at| paddable(&procedures[at], slot)).collect();
        if candidates.is_empty() || candidates.len() > PADDED_MOST {
            continue;
        }
        let pad = |procedures: &mut [masm::Procedure], mask: u32, by: i64| {
            for (bit, &at) in candidates.iter().enumerate() {
                if mask >> bit & 1 == 1 {
                    masm::grow_locals(&mut procedures[at], by);
                }
            }
        };
        let mut masks: Vec<u32> = (1..1_u32 << candidates.len()).collect();
        masks.sort_by_key(|mask| mask.count_ones());
        let chosen = masks
            .into_iter()
            .find(
                |&mask| {
                    pad(procedures, mask, slot);
                    let steady = steady(procedures, &cycle, shelled, target);
                    if !steady {
                        pad(procedures, mask, -slot);
                    }
                    steady
                },
            );
        let Some(mask) = chosen else { continue };
        let known = phases(procedures, entered_directly, shelled, target, main, call_phase);
        // Before, the levels entered at both phases, so a slot that wants a
        // dword lay off one at every other level: a member gains where it has
        // one and its slots lie on dwords or may be moved there.
        let entered = |at: usize| known.get(&procedures[at].name).copied();
        let gains = cycle.iter().all(|&at| entered(at).is_some())
            && cycle.iter().any(|&at| {
                let procedure = &procedures[at];
                layable(procedure)
                    && slots(procedure).is_some_and(|slots| slots.values().any(|(wants, _)| *wants))
                    && entered(at).is_some_and(|entry| relaid(procedure, (entry - slot).rem_euclid(DWORD)).is_ok())
            });
        if !gains {
            pad(procedures, mask, -slot);
        }
    }
}

/// Whether `procedure` sets up BP: its cells below BP are the frame's.
fn framed(procedure: &masm::Procedure) -> bool {
    let (enter, _) = masm::_frame_parts(procedure);
    enter
        .iter()
        .any(
            |one| one.name.as_deref() == Some("enter")
                || one.op == Operation::Push
                    && matches!(
                        one.sources.first(),
                        Some(Loc::Reg(r)) if r.register == procedure.registers.pointer
                    ),
        )
}

#[cfg(test)]
#[path = "stackphase_tests.rs"]
mod tests;
