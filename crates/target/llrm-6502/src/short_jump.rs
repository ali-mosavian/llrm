//! A `jmp` taken where a flag is known: a two-byte branch.
//!
//! # How it works
//! The flags a `jmp` is reached with are known in three cases: the branch
//! before it fell through (`bne x; jmp t`: the zero flag is set), a load of a
//! constant set them (`ldy #0; jmp t`: zero), or a transfer of a register a
//! branch above tested did (`cpx #0; beq x; ...; txa; jmp t`: not zero). The
//! opposite branch to `t` is then always taken, one byte shorter and as fast. A
//! constant load of an index register moves down to the `jmp` past straight
//! instructions that leave that register alone, when the flags are written
//! again at `t` before they are read.
//!
//! The target must be within reach with room to spare, as it runs on the
//! relaxed text and a branch that missed would be long.
//!
//! DEVIATE 6502-TAIL-MERGE (owner 6502, exit 2027-03-13, measured 2026-12-24 in
//! deviation-card-6502-2026-12-24): LLVM keeps the unconditional branch and
//! never reads the flags a fall-through leaves; on the 6502 `jmp` is three
//! bytes against a branch's two and the flags are free. Measured 2026-12-01
//! against the pin's value by a switch (81 programs, 6502 product link, llc
//! 0d2de4a353, with `tail_merge`): -34 B at -O1, -35 B at -Os (bytes decide
//! there; +27,300 clk), -25 B at -O2 where clocks + 3 B are judged: +5,073 clk,
//! worse on the clock-heavy cells by 0.03% (a layout effect: div_constants_long
//! 102,117,249 against 102,082,348 clk for 14 B). Exit: D-6502 of #6259 moves
//! it to the shared post-allocation jump optimisation (`jumps/branchfold`),
//! where the flag fact is a target hook.
//!
//! # Example
//! ```text
//!   ldy #0              ldy #0
//!   lda rc3             lda rc3
//!   sta rc7        =>   sta rc7
//!   jmp t               beq t   (ldy moved down: `ldy` is the last to set Z)
//! ```
//!
//! # Runs
//! [`crate::peephole::after_layout`], after [`crate::tail_merge`].

use llrm_support::hash::HashMap;

use crate::asm::{Asm, Flags, Index, Inst, Line, Op, Operand, Registers};
use crate::peephole::references;

/// The most bytes between a branch and its target for it to be chosen.
const REACH: usize = 100;

/// A literal constant: `#0`, `#$ff`, `#12`.
fn literal(operand: &Operand) -> Option<u32> {
    let Operand::Imm(text) = operand else { return None };
    match text.strip_prefix('$') {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => text.parse().ok(),
    }
}

/// Whether the instruction reads or writes the index register `register`.
fn uses_index(
    inst: &Inst,
    register: Registers,
) -> bool {
    let (index, ops): (Index, &[Op]) = if register == Registers::Y {
        (Index::Y, &[Op::Ldy, Op::Sty, Op::Cpy, Op::Iny, Op::Dey, Op::Tay, Op::Tya])
    } else {
        (Index::X, &[Op::Ldx, Op::Stx, Op::Cpx, Op::Inx, Op::Dex, Op::Tax, Op::Txa])
    };
    ops.contains(&inst.op)
        || match &inst.operand {
            Operand::Indexed(_, at) => *at == index,
            Operand::IndirectY(_) => index == Index::Y,
            Operand::IndirectX(_) => index == Index::X,
            _ => false,
        }
}

/// Whether the instruction is straight work that reads no zero or sign flag.
fn plain(op: Op) -> bool {
    use Op::*;
    matches!(
        op,
        Adc | And
            | Asl
            | Clc
            | Cmp
            | Cpx
            | Cpy
            | Dec
            | Eor
            | Inc
            | Lda
            | Ldx
            | Ldy
            | Lsr
            | Nop
            | Ora
            | Rol
            | Ror
            | Sbc
            | Sec
            | Sta
            | Stx
            | Sty
            | Stz
            | Tax
            | Tay
            | Txa
            | Tya
            | Dex
            | Dey
            | Inx
            | Iny
    )
}

/// The branch that jumps where the flags say, if they are known at `lines[at]`
/// (a `jmp`): the opposite of the fall-through branch before it, the zero test
/// of the constant load just before, or that of a tested register's transfer.
fn known_branch(
    lines: &[Line],
    at: usize,
) -> Option<Op> {
    let mut back = at;
    while back > 0 {
        back -= 1;
        let Line::Inst(inst) = &lines[back] else { return None };
        if let Some(opposite) = inst.op.opposite() {
            // the branch before fell through: its flag has the other value
            return (back + 1 == at).then_some(opposite);
        }
        match inst.op {
            Op::Lda | Op::Ldx | Op::Ldy => {
                return literal(&inst.operand).map(|value| if value == 0 { Op::Beq } else { Op::Bne });
            }
            Op::Txa => return tested_zero(lines, back, Registers::X),
            Op::Tya => return tested_zero(lines, back, Registers::Y),
            Op::Tax | Op::Tay => return tested_zero(lines, back, Registers::A),
            Op::Sta | Op::Stx | Op::Sty | Op::Stz | Op::Clc | Op::Sec | Op::Nop => {}
            _ => return None,
        }
    }
    None
}

/// The branch taken on `register` at `lines[at]`, where the only way there fell
/// through a `beq` or `bne` on what it holds.
fn tested_zero(
    lines: &[Line],
    at: usize,
    register: Registers,
) -> Option<Op> {
    let own: &[Op] = match register {
        Registers::X => &[Op::Ldx, Op::Tax, Op::Inx, Op::Dex, Op::Plx],
        Registers::Y => &[Op::Ldy, Op::Tay, Op::Iny, Op::Dey, Op::Ply],
        _ => &[],
    };
    let writes = |inst: &Inst| match register {
        // what `a` keeps, by name: an unlisted instruction may write it
        Registers::A => {
            use Op::*;
            !matches!(
                inst.op,
                Sta | Stx | Sty | Stz | Ldx | Ldy | Tax | Tay | Inx | Iny | Dex | Dey | Cmp | Cpx | Cpy
            )
                && !matches!(inst.op, Clc | Sec | Nop | Pha)
                && !inst.op.is_branch()
        }
        _ => own.contains(&inst.op) || !(plain(inst.op) || inst.op.is_branch() || inst.op == Op::Pha),
    };
    for back in (0..at).rev() {
        match &lines[back] {
            Line::Label(name) if references(lines, name) == 0 => {}
            Line::Inst(inst) if matches!(inst.op, Op::Beq | Op::Bne) && tests_zero_of(&lines[..back], register) => {
                return inst.op.opposite();
            }
            Line::Inst(inst) if !writes(inst) && inst.op != Op::Bra => {}
            _ => return None,
        }
    }
    None
}

/// Whether the zero flag at the end of `lines` says if `register` holds zero.
fn tests_zero_of(
    lines: &[Line],
    register: Registers,
) -> bool {
    let compare = match register {
        Registers::X => Op::Cpx,
        Registers::Y => Op::Cpy,
        _ => Op::Cmp,
    };
    lines
        .last()
        .and_then(Line::inst)
        .is_some_and(
            |inst| (inst.op == compare && literal(&inst.operand) == Some(0))
                || matches!(inst.flags(), Flags::Of(set) if set.contains(register)),
        )
}

/// The bytes between the line `from` and `to`, taken as 3 for what is not an
/// instruction.
fn bytes_between(
    lines: &[Line],
    from: usize,
    to: usize,
) -> usize {
    lines[from.min(to)..from.max(to)]
        .iter()
        .map(|line| match line {
            Line::Label(_) => 0,
            Line::Inst(inst) => inst.bytes(),
            Line::Raw(_) => 3,
        })
        .sum()
}

/// The constant load of an index register before `lines[at]` (a `jmp`) that
/// only straight work that never touches that register separates from it.
fn index_load_above(
    lines: &[Line],
    at: usize,
) -> Option<usize> {
    let mut back = at;
    while back > 0 {
        back -= 1;
        let Line::Inst(inst) = &lines[back] else { return None };
        if matches!(inst.op, Op::Ldx | Op::Ldy) && literal(&inst.operand).is_some() {
            return Some(back);
        }
        if !plain(inst.op) {
            return None;
        }
    }
    None
}

/// Each `jmp` taken where a flag is known, as the branch on it.
pub fn jump_to_branch(asm: &mut Asm) -> bool {
    // no label moves: a load moved down passes no label
    let labels: HashMap<String, usize> = asm
        .lines
        .iter()
        .enumerate()
        .filter_map(|(at, line)| match line {
            Line::Label(name) => Some((name.clone(), at)),
            _ => None,
        })
        .collect();
    let mut at = 0;
    let mut changed = false;
    while at < asm.lines.len() {
        let here = at;
        at += 1;
        let Line::Inst(jump) = &asm.lines[here] else { continue };
        if jump.op != Op::Jmp {
            continue;
        }
        let Some(&target) = jump.target().and_then(|label| labels.get(label)) else { continue };
        if bytes_between(&asm.lines, here + 1, target) > REACH {
            continue;
        }
        let mut branch = known_branch(&asm.lines, here);
        if branch.is_none() {
            // the load of the constant moves down to the jump
            let Some(load) = index_load_above(&asm.lines, here) else { continue };
            let Line::Inst(loaded) = &asm.lines[load] else { continue };
            let register = if loaded.op == Op::Ldy { Registers::Y } else { Registers::X };
            let between_free = asm
                .lines[load + 1..here]
                .iter()
                .all(
                    |line| matches!(
                        line,
                        Line::Inst(inst) if plain(inst.op) && !uses_index(inst, register)
                    ),
                );
            if !between_free || !crate::peephole::flags_unread_after(&asm.lines, target) {
                continue;
            }
            let moved = asm.lines.remove(load);
            asm.lines.insert(here - 1, moved);
            branch = known_branch(&asm.lines, here);
        }
        let Some(branch) = branch else { continue };
        let Line::Inst(jump) = &asm.lines[here] else { continue };
        let operand = jump.operand.clone();
        asm.lines[here] = Line::Inst(Inst::new(branch, operand));
        changed = true;
    }
    changed
}
