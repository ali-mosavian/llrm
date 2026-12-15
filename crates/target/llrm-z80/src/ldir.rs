//! A copy of a known nonzero count as the bare `ldir`.
//!
//! The byte-copy loop pass (DEVIATE Z80-LDIR-LOOP) was retired 2026-12-15: z80
//! is bytes-first at every level, and without it lz4 and lz4c at -O2 are 6 and
//! 8 B smaller for +19,193 and +19,185 T.

use llrm_support::hash::HashMap;

use crate::mfunc::{Kind, MFunction, Operand, Reg};
use crate::reg;

/// A copy of a constant, nonzero count as the bare `ldir`.
///
/// `EmitTargetCodeForMemcpy` emits the guarded `LDIRG` for any size, which
/// tests `bc` (`ld a,b; or a,c; jr z`: 3 B, 15 T) before a copy whose count is
/// a constant that cannot be zero. The unguarded `LDIR` is the form for a count
/// known to be nonzero (`z80.td`); its count is the immediate that reaches `bc`
/// through the copy before it, in the block or as the one definition of the
/// register copied.
///
/// DEVIATE Z80-LDIR-KNOWN-COUNT (owner z80, exit 2027-01-14: closes when the
/// memcpy lowering picks the bare form at DAG time; today the pass is -476 B
/// on memory_expansion and -4..-8 B on four more at O2): no LLVM pass; X86's
/// `rep movs` has no guard to drop. `ldir` of zero copies 65536, and the
/// combine that sees the constant runs before the count is a register.
/// Renewed 2026-12-15 on memory_expansion -476 B, four more -4..-8 B at O2
/// (first recorded in #11047, 2026-12-01); re-measure by 2027-01-07, owner z80.
pub fn known_counts_to_bare_ldir(function: &mut MFunction) -> bool {
    let mut defs: HashMap<u32, u32> = HashMap::default();
    let mut constants: HashMap<u32, i64> = HashMap::default();
    for block in &function.blocks {
        for inst in &block.insts {
            for operand in &inst.operands {
                if let Operand::Def(Reg::Virt(v)) = operand {
                    *defs.entry(*v).or_default() += 1;
                }
            }
            if let (Kind::Op("LD16ri"), [Operand::Def(Reg::Virt(v)), Operand::Imm(value)]) =
                (inst.kind, &inst.operands[..])
            {
                constants.insert(*v, *value);
            }
        }
    }
    let nonzero = |value: i64| value & 0xFFFF != 0;
    let mut changed = false;
    for block in &mut function.blocks {
        for at in 0..block.insts.len() {
            if block.insts[at].kind != Kind::Op("LDIRG") {
                continue;
            }
            // what last wrote `bc` before the copy
            let Some(writer) =
                block.insts[..at].iter().rposition(|inst| inst.operands.contains(&Operand::Def(Reg::Phys(reg::BC))))
            else {
                continue;
            };
            let known = match (block.insts[writer].kind, &block.insts[writer].operands[..]) {
                (Kind::Copy, [Operand::Def(Reg::Phys(_)), Operand::Use(Reg::Virt(v))]) => {
                    defs.get(v) == Some(&1) && constants.get(v).copied().is_some_and(nonzero)
                }
                (Kind::Op("LD16ri"), [Operand::Def(Reg::Phys(_)), Operand::Imm(value)]) => nonzero(*value),
                _ => false,
            };
            if !known {
                continue;
            }
            // the bare form leaves `a` alone
            let inst = &mut block.insts[at];
            inst.kind = Kind::Op("LDIR");
            inst.operands.retain(|operand| *operand != Operand::Def(Reg::Phys(reg::A)));
            changed = true;
        }
    }
    changed
}
