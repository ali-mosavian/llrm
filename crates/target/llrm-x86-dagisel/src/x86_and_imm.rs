//! `X86DAGToDAGISel::shrinkAndImmediate` ([L5162][pin]): an `AND` whose mask
//! has high zeros the operand is known to have too takes the mask with those
//! bits set, a sign-extended imm8/imm32 instead of a `movabs` or imm32.
//!
//! # How it works
//! `x & 0x1fffffff0` where `x` is a zero-extended 32-bit value becomes
//! `x & -16`. A mask whose upper half is zero is shrunk in its low 32 bits
//! only (the pin has special patterns for a 32-bit `and` there). A mask that
//! becomes all ones drops the `AND` (64-bit only: the 32-bit case needs the
//! pin's `isDef32`, not translated, so it stays).
//!
//! [pin]:
//! https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86ISelDAGToDAG.cpp#L5162
//!
//! # Used by
//! [`crate::x86_select::select_node`].

use llrm_dagisel::addr::AddrDag;
use llrm_dagisel::dag::SDValue;
use llrm_dagisel::generated::ids::{isd, mvt};
use llrm_dagisel::interp::{Outcome, Selector};

use crate::x86_hooks::X86Hooks;

/// Signed bits needed for `v` (`APInt::getSignificantBits`).
fn significant_bits(v: i64) -> u32 {
    let folded = if v < 0 { !v } else { v };
    65 - folded.leading_zeros()
}

/// Selects the `AND` `node` with a shrunk mask, or `None` if it does not apply.
pub fn shrink_and_immediate<D: AddrDag>(
    selector: &Selector,
    dag: &mut D,
    hooks: &mut X86Hooks,
    node: u32,
) -> Option<Outcome> {
    let vt = dag.value_type(SDValue { node, res: 0 });
    let bits: u32 = if vt == mvt::i64 {
        64
    } else if vt == mvt::i32 {
        32
    } else {
        return None;
    };
    let rhs = dag.operand(node, 1);
    if dag.opcode(rhs.node) != isd::Constant {
        return None;
    }
    let mut mask = dag.constant(rhs)? as u64;
    if bits == 32 {
        mask &= u32::MAX as u64;
    }
    let mut width = bits;
    let mut lz = mask.leading_zeros() - (64 - bits);
    // Already negative; and for a 64-bit mask with a zero upper half, the
    // table's 32-bit `and` patterns need the low half negative too.
    if lz == 0 || (bits == 64 && lz == 32) {
        return None;
    }
    if bits == 64 && lz >= 32 {
        lz -= 32;
        width = 32;
        mask &= u32::MAX as u64;
    }
    let high_zeros = if lz == 0 { 0 } else { (u64::MAX << (width - lz)) & (u64::MAX >> (64 - width)) };
    let neg = mask | high_zeros;
    let sext = |v: u64| ((v << (64 - width)) as i64) >> (64 - width);
    let (min_width, mask_width) = (significant_bits(sext(neg)), significant_bits(sext(mask)));
    if min_width > 32 || (min_width > 8 && mask_width <= 32) {
        return None;
    }
    let and0 = dag.operand(node, 0);
    // The operand must be zero in the bits the new constant sets.
    if dag.opcode(and0.node) == isd::Constant || high_zeros & !dag.known_zero_bits(and0) != 0 {
        return None;
    }
    if width == 64 && sext(neg) == -1 {
        dag.replace_node(node, and0.node);
        return Some(Outcome::Selected);
    }
    // A 32-bit-wide neg of a 64-bit AND is zero-extended (the 32-bit `and`).
    let value = if bits == 64 && width == 32 { neg as i64 } else { sext(neg) };
    let constant = dag.get_constant(value, vt);
    let new = dag.get_node(isd::AND, vt, &[and0, constant]);
    dag.replace_node(node, new.node);
    Some(selector.select(dag, hooks, new.node))
}
