//! `WebAssemblySetP2AlignOperands`: the `p2align` operand of a load or store
//! becomes the log2 of its memory operand's alignment, at most the natural
//! one. Selection leaves it 0.
//!
//! # See also
//! `WebAssemblySetP2AlignOperands.cpp`, pin d1106deb71cc.

use crate::asm_strings::find;
use crate::mir::{Function, Operand};

/// `WebAssembly::GetDefaultP2Align`: the log2 of the access size the
/// mnemonic names, as the printer needs it.
pub fn default_p2align(opcode: u16) -> Option<u64> {
    let asm = find(opcode)?;
    if !asm.names.contains(&"p2align") {
        return None;
    }
    let (ty, op) = asm.text.split_once('.')?;
    // `memory.atomic.*` names the access, not a result type.
    if ty == "memory" {
        return Some(if op.contains("wait64") { 3 } else { 2 });
    }
    Some(if op.contains("8") {
        0
    } else if op.contains("16") {
        1
    } else if op.contains("32") && ty == "i64" {
        2
    } else if ty == "i32" || ty == "f32" {
        2
    } else {
        3
    })
}

/// Whether anything changed.
pub fn set_p2align_operands(f: &mut Function) -> bool {
    let mut changed = false;
    let name = f.name.clone();
    for inst in f.blocks.iter_mut().flatten() {
        let Some(natural) = default_p2align(inst.opcode) else { continue };
        // `getTgtMemIntrinsic`: a wait or notify is on a naturally aligned
        // word, with no memory operand of ours.
        let waits = find(inst.opcode).is_some_and(|asm| asm.text.starts_with("memory.atomic."));
        let natural_word = crate::mir::Mem { size: 1 << natural, align: 1 << natural, ordered: true };
        let mem = inst.mem.or(waits.then_some(natural_word)).expect("a load or store has one memory operand");
        assert_eq!(
            mem.size,
            1 << natural,
            "the default p2align is the access size ({} of {} bytes in @{})",
            find(inst.opcode).map_or("?", |a| a.text),
            mem.size,
            name
        );
        // `getNamedOperandIdx(p2align)`: an atomic's memory order precedes it.
        let names = find(inst.opcode).map_or(&[][..], |asm| asm.names);
        let which = names.iter().position(|name| *name == "p2align").expect("a p2align operand");
        let at = inst
            .operands
            .iter()
            .enumerate()
            .filter(|(_, o)| o.is_immediate())
            .nth(which)
            .map(|(at, _)| at)
            .expect("a p2align operand");
        assert_eq!(inst.operands[at], Operand::Imm(0), "selection sets p2align to 0");
        inst.operands[at] = Operand::Imm(u64::from(mem.align.trailing_zeros()).min(natural) as i64);
        changed = true;
    }
    changed
}
