//! `performCONDCombine`: a flags-only `SUBS` of a masked add feeding a `BRCOND`
//! or `CSEL`.
//!
//! # How it works
//! `SUBS (and x, M), c` whose value nobody reads and whose flags one branch or
//! select reads is rewritten two ways. `performSubsToAndsCombine`: an unsigned
//! `> mask` or `< power of two` test of the AND is an `ANDS` of the bits above
//! the mask. Else, when the AND is 0xff or 0xffff of `x + c1` with `x` and both
//! constants of that width (`checkValueWidth`), and `isEquivalentMaskless`
//! proves the compare gives the same answer without the AND, the `SUBS` reads
//! the add: `ldrb; sub; cmp` where the unmasked form needed an `and #0xff`.
//!
//! A `SUBS` whose AND has one use and a mask of ones is also made a shifted
//! register compare when the constant does not fit a `SUBS` immediate.
//!
//! The pin edits the `SUBS` in place; here the branch or select is made again
//! over the new flags (the `SUBS` has one use, so the DAG is the same).
//!
//! `performBRCONDCombine` goes on with the node `performCONDCombine` made and
//! returns nothing unless it is a compare with zero, so a `BRCOND` over the
//! `ANDS` of `performSubsToAndsCombine` is dropped and the compare stays;
//! `performCSELCombine` returns it.
//!
//! # See also
//! `performCONDCombine`, `checkValueWidth`, `isEquivalentMaskless`,
//! `performSubsToAndsCombine` in `AArch64ISelLowering.cpp`, pin d1106deb71cc.

use llrm_codegen::backend::selectiondag::isd::ISD;
use llrm_codegen::backend::selectiondag::mvt::EVT;
use llrm_codegen::backend::selectiondag::{LoadExt, NodeData, SDValue, SelectionDAG};
use llrm_dagisel::generated::aarch64::ids::isd as a64;

use super::lowering::cc;

/// `AArch64CC::NV`; `lowering::cc` stops at `AL`.
const NV: u128 = 15;

/// `checkValueWidth`: whether `value` is a `width`-bit extended load, assert
/// or small constant, and which extension it has (`None` for a constant).
fn check_value_width(
    dag: &SelectionDAG,
    value: SDValue,
    width: u32,
) -> Option<Option<LoadExt>> {
    let is_width = |vt: EVT| (vt == EVT::I8 && width == 8) || (vt == EVT::I16 && width == 16);
    match dag.opcode(value) {
        ISD::Load => {
            let NodeData::Mem(info) = dag.node(value).data else { return None };
            match info.ext {
                Some(ext @ (LoadExt::SExtLoad | LoadExt::ZExtLoad)) if is_width(info.mem_vt) => Some(Some(ext)),
                _ => None,
            }
        }
        ISD::AssertSext | ISD::AssertZext => {
            let NodeData::ValueType(vt) = dag.node(dag.operand(value, 1)).data else { return None };
            is_width(vt)
                .then(|| Some(if dag.opcode(value) == ISD::AssertSext { LoadExt::SExtLoad } else { LoadExt::ZExtLoad }))
        }
        ISD::Constant | ISD::TargetConstant => {
            let c = signed_constant(dag, value)?;
            (c.unsigned_abs() < 1u64 << (width - 1)).then_some(None)
        }
        _ => None,
    }
}

/// `getSExtValue` of a constant node.
fn signed_constant(
    dag: &SelectionDAG,
    value: SDValue,
) -> Option<i64> {
    let bits = dag.constant(value)?;
    let size = dag.value_type(value).size_in_bits();
    Some(((bits << (128 - size)) as i128 >> (128 - size)) as i64)
}

/// `isEquivalentMaskless`: the compare of `x + add` with `compare` under `cc`
/// gives the same flags for every `width`-bit `x` with and without the mask.
fn is_equivalent_maskless(
    cc_value: u128,
    width: u32,
    ext: Option<LoadExt>,
    mut add: i32,
    compare: i32,
) -> bool {
    let max_uint = 1i32 << width;
    if ext == Some(LoadExt::SExtLoad) {
        add -= 1 << (width - 1);
    }
    match cc_value {
        cc::LE | cc::GT => {
            add == 0
                || (compare == max_uint - 1 && add < 0)
                || (add >= 0 && compare < 0)
                || (add <= 0 && compare <= 0 && compare < add)
        }
        cc::LT | cc::GE => add == 0 || (add >= 0 && compare <= 0) || (add <= 0 && compare <= 0 && compare <= add),
        cc::HI | cc::LS => (add >= 0 && compare < 0) || (add <= 0 && compare >= -1 && compare < add + max_uint),
        cc::PL | cc::MI => add == 0 || (add > 0 && compare <= 0) || (add < 0 && compare <= add),
        cc::LO | cc::HS => (add >= 0 && compare <= 0) || (add <= 0 && compare >= 0 && compare <= add + max_uint),
        cc::EQ | cc::NE => {
            (add > 0 && compare < 0)
                || (add < 0 && compare >= 0 && compare < add + max_uint)
                || (add >= 0 && compare >= 0 && compare >= add)
                || (add <= 0 && compare < 0 && compare < add)
        }
        cc::VS | cc::VC | cc::AL | NV => true,
        _ => false,
    }
}

/// `performSubsToAndsCombine`: `(x & C) >u Mask` is `(x & (C & ~Mask)) != 0`,
/// `(x & C) <u Pow2` is `(x & (C & ~(Pow2-1))) == 0`.
fn subs_to_ands(
    dag: &mut SelectionDAG,
    node: SDValue,
    subs: SDValue,
    and: SDValue,
    cc_value: u128,
) -> Option<SDValue> {
    let subs_c = dag.constant(dag.operand(subs, 1))?;
    let mask = match cc_value {
        cc::HI if subs_c & subs_c.wrapping_add(1) == 0 && subs_c != 0 => subs_c,
        cc::LO if subs_c.is_power_of_two() => subs_c - 1,
        _ => return None,
    };
    let and_c = dag.constant(dag.operand(and, 1))?;
    let vt = dag.value_type(subs);
    let ands_mask = dag.get_constant(!mask & and_c, vt);
    let ands = dag.get_node_multi(ISD::Target(a64::ANDS), &[vt, EVT::I32], &[dag.operand(and, 0), ands_mask]);
    let new_cc =
        dag.get_constant(if cc_value == cc::HI { cc::NE } else { cc::EQ }, dag.value_type(dag.operand(node, 2)));
    Some(with_flags(dag, node, new_cc, SDValue { node: ands.node, res: 1 }))
}

/// `node` again with the condition and the flags replaced.
fn with_flags(
    dag: &mut SelectionDAG,
    node: SDValue,
    cond: SDValue,
    flags: SDValue,
) -> SDValue {
    let (first, second) = (dag.operand(node, 0), dag.operand(node, 1));
    let vt = dag.value_type(node);
    dag.get_node(dag.opcode(node), vt, &[first, second, cond, flags])
}

/// `performCONDCombine` for the `BRCOND`/`CSEL` `node` (condition operand 2,
/// flags operand 3). `keeps_ands`: the caller is `performCSELCombine`, which
/// returns the `ANDS` form.
pub fn cond_combine(
    dag: &mut SelectionDAG,
    node: SDValue,
    keeps_ands: bool,
) -> Option<SDValue> {
    let cc_value = dag.constant(dag.operand(node, 2))?;
    let subs = dag.operand(node, 3);
    if dag.opcode(subs) != ISD::Target(a64::SUBS)
        || dag.users(SDValue { node: subs.node, res: 0 }).next().is_some()
        || !dag.has_one_use(subs.node)
    {
        return None;
    }
    let and = dag.operand(subs, 0);
    if dag.opcode(and) != ISD::And {
        return None;
    }
    if let Some(done) = subs_to_ands(dag, node, subs, and, cc_value) {
        return keeps_ands.then_some(done);
    }
    let and_c = dag.constant(dag.operand(and, 1));
    let subs_c = dag.constant(dag.operand(subs, 1));
    // X & M ?= C --> (C << clz(M)) ?= (X << clz(M)), M a mask, C inside it
    // and not a `SUBS` immediate: the shifted-register compare.
    if matches!(cc_value, cc::EQ | cc::NE) && dag.has_one_use(and.node) {
        if let (Some(m), Some(c)) = (and_c, subs_c) {
            let vt = dag.value_type(subs);
            if m != 0 && m & (m + 1) == 0 && c & !m == 0 && !legal_arith_immediate(c as u64) {
                let shift = dag.value_type(and).size_in_bits() - m.count_ones();
                let amount = dag.get_constant(shift as u128, vt);
                let shifted_x = dag.get_node(ISD::Shl, vt, &[dag.operand(and, 0), amount]);
                let shifted_c = dag.get_constant(c << shift, vt);
                let new = dag.get_node_multi(ISD::Target(a64::SUBS), &[vt, EVT::I32], &[shifted_c, shifted_x]);
                let cond = dag.operand(node, 2);
                return Some(with_flags(dag, node, cond, SDValue { node: new.node, res: 1 }));
            }
        }
    }
    let mask_bits = match and_c? {
        0xff => 8,
        0xffff => 16,
        _ => return None,
    };
    let add = dag.operand(and, 0);
    if dag.opcode(add) != ISD::Add {
        return None;
    }
    let (add1, add2, sub_input) = (dag.operand(add, 0), dag.operand(add, 1), dag.operand(subs, 1));
    dag.constant(add2)?;
    dag.constant(sub_input)?;
    // The extension is the last one `checkValueWidth` set: `add1`'s.
    check_value_width(dag, sub_input, mask_bits)?;
    check_value_width(dag, add2, mask_bits)?;
    let ext = check_value_width(dag, add1, mask_bits)?;
    if !is_equivalent_maskless(
        cc_value,
        mask_bits,
        ext,
        signed_constant(dag, add2)? as i32,
        signed_constant(dag, sub_input)? as i32,
    ) {
        return None;
    }
    let vt = dag.value_type(subs);
    let new = dag.get_node_multi(ISD::Target(a64::SUBS), &[vt, EVT::I32], &[add, sub_input]);
    let cond = dag.operand(node, 2);
    Some(with_flags(dag, node, cond, SDValue { node: new.node, res: 1 }))
}

/// `AArch64_AM::isLegalArithImmed`.
fn legal_arith_immediate(c: u64) -> bool {
    c >> 12 == 0 || (c & 0xfff == 0 && c >> 24 == 0)
}
