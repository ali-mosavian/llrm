//! `move.l %d1, %d2; and.l #1, %d2` is `moveq #1, %d2; and.l %d1, %d2`: the
//! same value and codes in 4 bytes, not 8, and 12 clocks, not 20, on the
//! 68000. Likewise `or`, and `add` of a constant past `addq`'s 1 to 8 (an
//! address register may be the source of an `add`). `x & 1` of a copy is
//! popcount's loop.
//!
//! # How it works
//! [`constant_into_destination`] runs after allocation. A copy into a data
//! register, then the immediate row of `and`, `or` or `add` on that register
//! with a constant a `moveq` makes (-128 to 127), becomes the `moveq` and the
//! register row with the copy's source. Both leave N and Z from the result and
//! V and C clear.
//!
//! DEVIATE: the pin's patterns take the immediate form. Reason: best of gcc
//! and clang is the goal; gcc builds the constant in the destination. The
//! pin has no pass for it (its `AND32di` pattern takes the immediate). Exit:
//! 2026-11-12, the shared flow's peephole owns it (convergence step 5) or the
//! pin's choice stands. Off for `Options::PINNED`.
//!
//! # See also
//! `consts.rs`.

use llrm_spike_mf::{Kind, Operand, Reg};

use crate::dagisel::hooks::Cpu;
use crate::dagisel::local;
use crate::mfunc::{MFunction, op_inst};
use crate::narrow::narrowed_logic_row;
use crate::regalloc::Assignment;
use crate::timing::Price;
use crate::{REGISTER_INFO, reg};

/// Per block: its first instruction is a copy that the other arm of the same
/// two-way branch starts with too, each arm entered only from the branch. The
/// branch folder hoists such a copy, and only when `HoistCommonCodeInSuccs` in
/// `llrm-spike-mf` accepts it: the very function the fold runs answers
/// `hoists_common`, so the two cannot drift. This only locates the pair;
/// [`diamond_pays`] decides.
fn shared_head_copies(
    function: &mut MFunction,
    assignment: &Assignment,
    root: &impl Fn(Reg) -> llrm_lir::registers::RegId,
) -> Vec<bool> {
    let next = llrm_spike_mf::regalloc::successors(function);
    let mut entered = vec![Vec::new(); function.blocks.len()];
    for (from, targets) in next.iter().enumerate() {
        for &to in targets {
            entered[to].push(from);
        }
    }
    let head = |at: usize| {
        let inst = function.blocks[at].insts.first().filter(|inst| inst.kind == Kind::Copy)?;
        match inst.operands[..] {
            [Operand::Def(to), Operand::Use(from)] => Some((root(to), root(from))),
            _ => None,
        }
    };
    let pairs: Vec<(usize, usize)> = (0..function.blocks.len())
        .filter_map(|at| {
            let [branch] = entered[at][..] else { return None };
            let [one, two] = next[branch][..] else { return None };
            let other = if one == at { two } else { one };
            (other != at && entered[other] == [branch] && head(at).is_some() && head(at) == head(other))
                .then_some((at, branch))
        })
        .collect();
    let branches: Vec<usize> = pairs.iter().map(|&(_, branch)| branch).collect();
    let hoisted = llrm_spike_mf::hoists_common::<crate::regalloc::M68kRegisters>(function, assignment, &branches);
    let mut shared = vec![false; function.blocks.len()];
    for (&(at, _), hoists) in pairs.iter().zip(hoisted) {
        shared[at] = hoists;
    }
    shared
}

/// Whether the `moveq` form is cheaper than the hoist for a copy `row` takes
/// that both arms start with. The rewrite takes the copy out of this arm, so
/// the arms share nothing to hoist and the diamond keeps its jump:
/// `moveq; op.l %dX` and the `bra`. The hoist leaves the copy once, before the
/// branch, and this arm `op.l #k` (or the word row [`narrowed_logic_row`]
/// gives it). Priced by `cpu`'s clock table, 68000 `or`: 4 + 8 + 10 = 22 clk
/// against 16 for `or.l #64`, 12 for `or.w #64`. `shared_head_copies` has
/// already confirmed the folder hoists the copy, so at -Os the same price
/// applies in bytes.
///
/// DEVIATE M68K-CONSTREG-HOIST (owner m68k, exit 2027-03-13, review
/// 2027-01-14): the pin has no pass for the rewrite (its isel keeps the
/// immediate form), and `BranchFolding.cpp` `HoistCommonCode` (L1910) runs
/// later on whatever the arms hold, so the rule prices a target-specific
/// rewrite against a generic fold.
fn diamond_pays(
    cpu: Cpu,
    size: bool,
    keep: &[crate::mfunc::Inst],
    at: usize,
    row: &str,
    value: i64,
    from_data: bool,
) -> bool {
    let mnemonic = match row {
        "AND32dd" => "and",
        "OR32dd" => "or",
        _ => "add",
    };
    let priced = |texts: &[(String, u32, bool)]| -> Option<(usize, u32)> {
        texts
            .iter()
            .try_fold(
                (0, 0),
                |(bytes, clocks), (text, size, taken)| {
                    let cost = crate::timing::cost(cpu, text, *size, *taken).ok()?;
                    Some((bytes + *size as usize, clocks + cost.clocks))
                },
            )
    };
    let source = if from_data { "%d0" } else { "%a0" };
    let immediate = match narrowed_logic_row(keep, at) {
        Some(_) => (format!("{mnemonic}.w #{value}, %d1"), 4, false),
        None => (format!("{mnemonic}.l #{value}, %d1"), 6, false),
    };
    let diamond = [
        (format!("moveq #{value}, %d1"), 2, false),
        (format!("{mnemonic}.l {source}, %d1"), 2, false),
        ("bra .L1".to_owned(), 2, true),
    ];
    match (priced(&diamond), priced(&[immediate])) {
        (Some(rewritten), Some(hoisted)) => Price::of(size).beats(cpu, rewritten, hoisted),
        _ => false,
    }
}

/// Rewrites each copy and immediate row it feeds, as described above.
pub fn constant_into_destination(
    function: &mut MFunction,
    assignment: &Assignment,
    cpu: Cpu,
    size: bool,
) {
    let data = [reg::D0, reg::D1, reg::D2, reg::D3, reg::D4, reg::D5, reg::D6, reg::D7];
    let root = |register: Reg| match register {
        Reg::Virt(v) => REGISTER_INFO.root(assignment.0[v as usize]),
        Reg::Phys(p) => REGISTER_INFO.root(p),
    };
    let shared = shared_head_copies(function, assignment, &root);
    for (index, block) in function.blocks.iter_mut().enumerate() {
        let mut at = 0;
        while at + 1 < block.insts.len() {
            let here = at;
            at += 1;
            let (Kind::Copy, [Operand::Def(to), Operand::Use(from)]) =
                (block.insts[here].kind, &block.insts[here].operands[..])
            else {
                continue;
            };
            let (to, from) = (*to, *from);
            let Kind::Op(name) = block.insts[here + 1].kind else { continue };
            let [Operand::Def(def), Operand::Use(base), Operand::Imm(value)] = block.insts[here + 1].operands[..]
            else {
                continue;
            };
            if root(def) != root(to) || root(base) != root(to) || root(from) == root(to) || !data.contains(&root(to)) {
                continue;
            }
            if !(-128..=127).contains(&value) {
                continue;
            }
            let from_data = data.contains(&root(from));
            let row = match (name, from_data) {
                ("AND32di", true) => "AND32dd",
                ("OR32di", true) => "OR32dd",
                // 1 to 8 is an `addq`, 2 bytes already
                ("ADD32di", true) if !(-8..=8).contains(&value) => "ADD32dd",
                ("ADD32di", false) if !(-8..=8).contains(&value) => "ADD32dr",
                _ => continue,
            };
            if here == 0 && shared[index] && !diamond_pays(cpu, size, &block.insts, here + 1, row, value, from_data) {
                continue;
            }
            let Some(move_desc) = local::code_of("MOVI32ri").and_then(local::desc) else { continue };
            let Some(row_desc) = local::code_of(row).and_then(local::desc) else { continue };
            let load = op_inst("MOVI32ri", move_desc, vec![Operand::Def(def), Operand::Imm(value)]);
            let rewritten = op_inst(row, row_desc, vec![Operand::Def(def), Operand::Use(base), Operand::Use(from)]);
            block.insts[here] = load;
            block.insts[here + 1] = rewritten;
            at += 1;
        }
    }
}

/// A `move.l #n, mem` through a base register, with `n` a `moveq` makes and
/// not zero (`clr.l` is 2 bytes already): the register store that replaces it
/// and its operands, the immediate still last.
fn immediate_store(
    name: &str,
    operands: &[Operand],
) -> Option<(&'static str, Vec<Operand>)> {
    let ok = |value: i64| value != 0 && (-128..=127).contains(&value);
    match (name, operands) {
        ("MOV32ji", [Operand::Use(_), Operand::Imm(value)]) if ok(*value) => Some(("MOV32jr", operands.to_vec())),
        ("MOV32pi", [Operand::Imm(_), Operand::Use(_), Operand::Imm(value)]) if ok(*value) => {
            Some(("MOV32pr", operands.to_vec()))
        }
        _ => None,
    }
}

/// `and.l #15, %d2` where a data register is dead is `moveq #15, %dN; and.l
/// %dN, %d2`: 4 bytes and 12 clocks on the 68000 for 6 and 16. Likewise `or`,
/// `sub`, `cmp`, a store to memory (`move.l #5, (4,%sp)` is `moveq #5, %dN;
/// move.l %dN, (4,%sp)`, 6 bytes for 8, 20 clocks for 24) and an `add` past
/// `addq`'s 1 to 8, with an immediate a `moveq` makes (-128 to 127). The
/// register is one nothing reads from there on, and the callee-saved ones only
/// where the function already uses them, so no spill, copy or save is added.
/// The register row leaves the condition codes the immediate row did (`moveq`
/// sets N and Z, the operation sets all again).
///
/// DEVIATE: the pin's patterns take the immediate form, as
/// `constant_into_destination`. Reason: best of gcc and clang is the goal; gcc
/// keeps the constant in a register (`moveq #9,%d2; cmp.l %d0,%d2`). Exit:
/// 2026-11-20. Off for `Options::PINNED`.
pub fn immediate_from_free_register(
    function: &mut MFunction,
    assignment: &Assignment,
) {
    use llrm_spike_mf::livephys::PhysLiveness;

    use crate::regalloc::M68kRegisters;
    let data = [reg::D0, reg::D1, reg::D2, reg::D3, reg::D4, reg::D5, reg::D6, reg::D7];
    let root = |register: Reg| match register {
        Reg::Virt(v) => REGISTER_INFO.root(assignment.0[v as usize]),
        Reg::Phys(p) => REGISTER_INFO.root(p),
    };
    let used: Vec<_> = function
        .blocks
        .iter()
        .flat_map(|block| block.insts.iter())
        .flat_map(|inst| inst.operands.iter())
        .filter_map(|operand| match operand {
            Operand::Def(register) | Operand::Use(register) => Some(root(*register)),
            _ => None,
        })
        .collect();
    let candidates: Vec<_> = data
        .iter()
        .copied()
        .enumerate()
        .filter(|&(index, one)| index < 2 || used.contains(&one))
        .map(|(_, one)| one)
        .collect();
    let Some(move_desc) = local::code_of("MOVI32ri").and_then(local::desc) else { return };
    let liveness = PhysLiveness::of::<M68kRegisters>(function, assignment, &REGISTER_INFO);
    for b in 0..function.blocks.len() {
        // from the end, so the indices of the instructions still to visit hold
        for at in (0..function.blocks[b].insts.len()).rev() {
            let inst = &function.blocks[b].insts[at];
            let Kind::Op(name) = inst.kind else { continue };
            if let Some((store, operands)) = immediate_store(name, &inst.operands)
                // a store into the call area is `callpush`'s: it pushes the
                // constant with `pea`, 4 bytes
                .filter(|(_, operands)| {
                    !operands.iter().any(|one| matches!(one, Operand::Use(base) if root(*base) == reg::SP))
                })
            {
                let before = liveness.live_before::<M68kRegisters>(function, assignment, &REGISTER_INFO, b, at);
                let touched: Vec<_> = inst
                    .operands
                    .iter()
                    .filter_map(|operand| match operand {
                        Operand::Def(register) | Operand::Use(register) => Some(root(*register)),
                        _ => None,
                    })
                    .collect();
                let Some(&free) =
                    candidates.iter().find(|&&one| !before.is_live(&REGISTER_INFO, one) && !touched.contains(&one))
                else {
                    continue;
                };
                let (Some(store_desc), Some(value)) =
                    (local::code_of(store).and_then(local::desc), operands.last().cloned())
                else {
                    continue;
                };
                let Operand::Imm(value) = value else { continue };
                let mut stored = operands;
                *stored.last_mut().expect("a store has a source") = Operand::Use(Reg::Phys(free));
                let load = op_inst("MOVI32ri", move_desc, vec![Operand::Def(Reg::Phys(free)), Operand::Imm(value)]);
                function.blocks[b].insts[at] = op_inst(store, store_desc, stored);
                function.blocks[b].insts.insert(at, load);
                continue;
            }
            let (row, uses_dest) = match (name, &inst.operands[..]) {
                ("AND32di", [Operand::Def(_), Operand::Use(_), Operand::Imm(value)]) => ("AND32dd", *value),
                ("OR32di", [Operand::Def(_), Operand::Use(_), Operand::Imm(value)]) => ("OR32dd", *value),
                ("SUB32di", [Operand::Def(_), Operand::Use(_), Operand::Imm(value)]) => ("SUB32dd", *value),
                ("ADD32di", [Operand::Def(_), Operand::Use(_), Operand::Imm(value)]) if !(-8..=8).contains(value) => {
                    ("ADD32dd", *value)
                }
                ("CMP32di", [Operand::Imm(value), Operand::Use(_)]) => ("CMP32dr", *value),
                _ => continue,
            };
            let value = uses_dest;
            if !(-128..=127).contains(&value) || (name == "CMP32di" && value == 0) {
                continue;
            }
            let before = liveness.live_before::<M68kRegisters>(function, assignment, &REGISTER_INFO, b, at);
            let touched: Vec<_> = function.blocks[b].insts[at]
                .operands
                .iter()
                .filter_map(|operand| match operand {
                    Operand::Def(register) | Operand::Use(register) => Some(root(*register)),
                    _ => None,
                })
                .collect();
            let Some(&free) =
                candidates.iter().find(|&&one| !before.is_live(&REGISTER_INFO, one) && !touched.contains(&one))
            else {
                continue;
            };
            let Some(row_desc) = local::code_of(row).and_then(local::desc) else { continue };
            let load = op_inst("MOVI32ri", move_desc, vec![Operand::Def(Reg::Phys(free)), Operand::Imm(value)]);
            let operands = match &function.blocks[b].insts[at].operands[..] {
                [Operand::Def(def), Operand::Use(base), Operand::Imm(_)] => {
                    vec![Operand::Def(*def), Operand::Use(*base), Operand::Use(Reg::Phys(free))]
                }
                [Operand::Imm(_), Operand::Use(dest)] => vec![Operand::Use(Reg::Phys(free)), Operand::Use(*dest)],
                _ => continue,
            };
            function.blocks[b].insts[at] = op_inst(row, row_desc, operands);
            function.blocks[b].insts.insert(at, load);
        }
    }
}
