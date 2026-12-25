//! The integer compare and select arms of `AArch64TargetLowering::
//! LowerOperation`: `SETCC`, `SELECT` and `SELECT_CC` to `SUBS`/`ADDS`/`ANDS`
//! and `CSEL`/`CSINC`/`CSINV`/`CSNEG` on the flags.
//!
//! # How it works
//! [`get_cmp`] is `getAArch64Cmp`: it picks the condition code and the
//! comparison (an immediate moved by one when that makes it encodable, `CMN`
//! for a negated operand, `TST` for a masked one) and returns the flags, the
//! second result of the flag-setting node. The users read them as the last
//! operand of `CSEL`.
//!
//! DEVIATE SD523: no `computeKnownBits` `x == 1` to `CBZ` normalization, no
//! `CSET` + `BR_CC` fold, `BRCOND` expands to `BR_CC` here (the shared
//! legalizer has no `ExpandNode` arm for it), no floating-point
//! `emitConjunction` (see `ccmp`), no zero-extending-load `CMN` trick, no
//! `lookThroughSignExtension` `TST` form, and for floats no vector-compare mask
//! and no `nsz` zero rewrite. Exit: each fold its own translation, B4..B6.
//!
//! # See also
//! `AArch64ISelLowering.cpp` at pin d1106deb7:
//! [`getAArch64Cmp`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L4476),
//! [`emitComparison`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L4045),
//! [`LowerSETCC`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L12857),
//! [`LowerSELECT_CC`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L13094),
//! [`LowerSELECT`](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L13428).

use llrm_codegen::backend::selectiondag::fold::mask;
use llrm_codegen::backend::selectiondag::isd::{CondCode, ISD};
use llrm_codegen::backend::selectiondag::known_bits::masked_value_is_zero;
use llrm_codegen::backend::selectiondag::mvt::{EVT, MVT};
use llrm_codegen::backend::selectiondag::{MemBase, MemInfo, NodeData, SDValue, SelectionDAG};
use llrm_dagisel::generated::aarch64::ids::isd as a64;

use crate::expand_imm::mov_imm;
use crate::mc::inst::Gpr;

/// `AArch64CC::CondCode`.
pub(super) mod cc {
    pub const EQ: u128 = 0;
    pub const NE: u128 = 1;
    pub const HS: u128 = 2;
    pub const LO: u128 = 3;
    pub const MI: u128 = 4;
    pub const PL: u128 = 5;
    pub const VS: u128 = 6;
    pub const VC: u128 = 7;
    pub const HI: u128 = 8;
    pub const LS: u128 = 9;
    pub const GE: u128 = 10;
    pub const LT: u128 = 11;
    pub const GT: u128 = 12;
    pub const LE: u128 = 13;
    pub const AL: u128 = 14;
}

/// `changeIntCCToAArch64CC`.
pub(super) fn int_cc(
    code: CondCode,
    rhs_is_zero: bool,
) -> u128 {
    match code {
        CondCode::SetNe => cc::NE,
        CondCode::SetEq => cc::EQ,
        CondCode::SetGt => cc::GT,
        CondCode::SetGe if rhs_is_zero => cc::PL,
        CondCode::SetGe => cc::GE,
        CondCode::SetLt if rhs_is_zero => cc::MI,
        CondCode::SetLt => cc::LT,
        CondCode::SetLe => cc::LE,
        CondCode::SetUGt => cc::HI,
        CondCode::SetUGe => cc::HS,
        CondCode::SetULt => cc::LO,
        CondCode::SetULe => cc::LS,
        other => unreachable!("an integer compare is not {other:?}"),
    }
}

/// `changeFPCCToAArch64CC`: the condition, and a second one to OR with it.
pub(super) fn fp_cc(code: CondCode) -> (u128, Option<u128>) {
    match code {
        CondCode::SetEq | CondCode::SetOEq => (cc::EQ, None),
        CondCode::SetGt | CondCode::SetOGt => (cc::GT, None),
        CondCode::SetGe | CondCode::SetOGe => (cc::GE, None),
        CondCode::SetOLt => (cc::MI, None),
        CondCode::SetOLe => (cc::LS, None),
        CondCode::SetONe => (cc::MI, Some(cc::GT)),
        CondCode::SetO => (cc::VC, None),
        CondCode::SetUo => (cc::VS, None),
        CondCode::SetUEq => (cc::EQ, Some(cc::VS)),
        CondCode::SetUGt => (cc::HI, None),
        CondCode::SetUGe => (cc::PL, None),
        CondCode::SetLt | CondCode::SetULt => (cc::LT, None),
        CondCode::SetLe | CondCode::SetULe => (cc::LE, None),
        CondCode::SetNe | CondCode::SetUNe => (cc::NE, None),
        other => unreachable!("a floating-point compare is not {other:?}"),
    }
}

/// `emitComparison` for floats: `FCMP`, whose result is the flags.
pub(super) fn emit_fcmp(
    dag: &mut SelectionDAG,
    lhs: SDValue,
    rhs: SDValue,
) -> SDValue {
    dag.get_node(ISD::Target(a64::FCMP), EVT::I32, &[lhs, rhs])
}

fn is_float(
    dag: &SelectionDAG,
    value: SDValue,
) -> bool {
    dag.value_type(value).is_floating_point()
}

/// A float compare `LowerBR_CC` branches on directly; an `f128` one is a
/// routine call first.
fn is_fcmp_branchable(
    dag: &SelectionDAG,
    value: SDValue,
) -> bool {
    is_float(dag, value) && dag.value_type(value) != EVT::Simple(MVT::F128)
}

/// `LowerSETCC` for floats: one `CSEL` on the inverted condition, or two on the
/// pair that `changeFPCCToAArch64CC` returns.
fn lower_fp_setcc(
    dag: &mut SelectionDAG,
    node: SDValue,
    code: CondCode,
) -> SDValue {
    let (lhs, rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    let vt = dag.value_type(node);
    let flags = emit_fcmp(dag, lhs, rhs);
    fp_condition(dag, vt, code, flags)
}

/// `LowerSETCC` for `STRICT_FSETCC(S)`: the flags of a chained compare
/// (`emitStrictFPComparison`), whose out chain is the node's. The value and
/// that chain.
pub fn strict_fsetcc(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> (SDValue, SDValue) {
    let operands = [0, 1, 2].map(|at| dag.operand(node, at));
    let code = cond_of(dag, dag.operand(node, 3));
    let vt = dag.value_type(node);
    let compare = if dag.opcode(node) == ISD::StrictFSetCCS { a64::STRICT_FCMPE } else { a64::STRICT_FCMP };
    let flags = dag.get_node_multi(ISD::Target(compare), &[EVT::I32, EVT::OTHER], &operands);
    let value = fp_condition(dag, vt, code, SDValue { node: flags.node, res: 0 });
    (value, SDValue { node: flags.node, res: 1 })
}

/// `LowerBR_CC`'s `m_CSET`: the inverse of the condition `value` is, and the
/// flags it reads, looked for under `& 1`, as it is 0 or 1.
fn cset(
    dag: &SelectionDAG,
    mut value: SDValue,
) -> Option<(u128, SDValue)> {
    if dag.opcode(value) == ISD::And && dag.constant(dag.operand(value, 1)) == Some(1) {
        value = dag.operand(value, 0);
    }
    let set = dag.opcode(value) == ISD::Target(a64::CSEL)
        && dag.is_null_constant(dag.operand(value, 0))
        && dag.constant(dag.operand(value, 1)) == Some(1);
    set.then(|| Some((dag.constant(dag.operand(value, 2))?, dag.operand(value, 3)))).flatten()
}

/// The boolean of type `vt` that `code` gives on the `flags` of a compare.
fn fp_condition(
    dag: &mut SelectionDAG,
    vt: EVT,
    code: CondCode,
    flags: SDValue,
) -> SDValue {
    let (one, zero) = (dag.get_constant(1, vt), dag.get_constant(0, vt));
    match fp_cc(code) {
        (_, None) => {
            let (inverse, _) = fp_cc(code.inverse_float());
            let ccode = cond_const(dag, inverse);
            dag.get_node(ISD::Target(a64::CSEL), vt, &[zero, one, ccode, flags])
        }
        (first, Some(second)) => {
            let first = cond_const(dag, first);
            let one_cc = dag.get_node(ISD::Target(a64::CSEL), vt, &[one, zero, first, flags]);
            let second = cond_const(dag, second);
            dag.get_node(ISD::Target(a64::CSEL), vt, &[one, one_cc, second, flags])
        }
    }
}

/// `LowerSELECT_CC` for floats, without the vector-compare form and the
/// `nsz` rewrite of a zero.
fn lower_fp_select_cc(
    dag: &mut SelectionDAG,
    code: CondCode,
    lhs: SDValue,
    rhs: SDValue,
    tval: SDValue,
    fval: SDValue,
) -> SDValue {
    let flags = emit_fcmp(dag, lhs, rhs);
    let vt = dag.value_type(tval);
    let (first, second) = fp_cc(code);
    let first = cond_const(dag, first);
    let selected = dag.get_node(ISD::Target(a64::CSEL), vt, &[tval, fval, first, flags]);
    match second {
        None => selected,
        Some(second) => {
            let second = cond_const(dag, second);
            dag.get_node(ISD::Target(a64::CSEL), vt, &[tval, selected, second, flags])
        }
    }
}

/// `LowerBR_CC` for floats: a `BRCOND` per condition.
fn lower_fp_br_cc(
    dag: &mut SelectionDAG,
    chain: SDValue,
    code: CondCode,
    lhs: SDValue,
    rhs: SDValue,
    dest: SDValue,
) -> SDValue {
    let flags = emit_fcmp(dag, lhs, rhs);
    let (first, second) = fp_cc(code);
    let first = cond_const(dag, first);
    let branch = dag.get_node(ISD::Target(a64::BRCOND), EVT::OTHER, &[chain, dest, first, flags]);
    match second {
        None => branch,
        Some(second) => {
            let second = cond_const(dag, second);
            dag.get_node(ISD::Target(a64::BRCOND), EVT::OTHER, &[branch, dest, second, flags])
        }
    }
}

pub(super) fn is_equality(code: CondCode) -> bool {
    matches!(code, CondCode::SetEq | CondCode::SetNe)
}

fn is_unsigned(code: CondCode) -> bool {
    matches!(
        code,
        CondCode::SetUGt | CondCode::SetUGe | CondCode::SetULt | CondCode::SetULe
    )
}

/// `AArch64_AM::isLegalArithImmed`.
fn legal_arith_immed(immed: u64) -> bool {
    immed >> 12 == 0 || (immed & 0xfff == 0 && immed >> 24 == 0)
}

/// `AArch64_AM::isLegalCmpImmed`: also as the `ADDS` of its negation.
pub(super) fn legal_cmp_immed(value: i128) -> bool {
    legal_arith_immed(value.unsigned_abs().try_into().unwrap_or(u64::MAX))
}

/// `numberOfInstrToLoadImm`.
fn load_cost(value: i128) -> usize {
    mov_imm(value as u64, 32, Gpr(0)).len()
}

/// A constant as a signed number of its type's width.
pub(super) fn signed_constant(
    dag: &SelectionDAG,
    value: SDValue,
) -> Option<i128> {
    let bits = dag.constant(value)?;
    let width = dag.value_type(value).size_in_bits();
    let shift = 128 - width;
    Some(((bits << shift) as i128) >> shift)
}

pub(super) fn cond_of(
    dag: &SelectionDAG,
    value: SDValue,
) -> CondCode {
    match dag.node(value).data {
        NodeData::CondCode(code) => code,
        other => unreachable!("a condition code operand, not {other:?}"),
    }
}

pub(super) fn cond_const(
    dag: &mut SelectionDAG,
    code: u128,
) -> SDValue {
    dag.get_constant(code, EVT::I32)
}

/// `isCMN`: `(sub 0, x)` compared for (in)equality is `ADDS` of `x`.
pub(super) fn is_cmn(
    dag: &SelectionDAG,
    op: SDValue,
    code: CondCode,
) -> bool {
    dag.opcode(op) == ISD::Sub && dag.is_null_constant(dag.operand(op, 0)) && is_equality(code)
}

/// `emitComparison` for integers: the flags.
pub(super) fn emit_comparison(
    dag: &mut SelectionDAG,
    mut lhs: SDValue,
    mut rhs: SDValue,
    code: CondCode,
) -> SDValue {
    let vt = dag.value_type(lhs);
    if vt.is_floating_point() {
        return emit_fcmp(dag, lhs, rhs);
    }
    let mut opcode = a64::SUBS;
    if is_cmn(dag, rhs, code) {
        opcode = a64::ADDS;
        rhs = dag.operand(rhs, 1);
    } else if dag.opcode(lhs) == ISD::Sub && dag.is_null_constant(dag.operand(lhs, 0)) && is_equality(code) {
        opcode = a64::ADDS;
        lhs = dag.operand(lhs, 1);
    } else if dag.is_null_constant(rhs) && !is_unsigned(code) {
        if dag.opcode(lhs) == ISD::And {
            let (x, y) = (dag.operand(lhs, 0), dag.operand(lhs, 1));
            let ands = dag.get_node_multi(ISD::Target(a64::ANDS), &[vt, EVT::I32], &[x, y]);
            dag.replace_all_uses_with(lhs, SDValue { node: ands.node, res: 0 });
            return SDValue { node: ands.node, res: 1 };
        } else if dag.opcode(lhs) == ISD::Target(a64::ANDS) {
            return SDValue { node: lhs.node, res: 1 };
        }
    }
    let node = dag.get_node_multi(ISD::Target(opcode), &[vt, EVT::I32], &[lhs, rhs]);
    SDValue { node: node.node, res: 1 }
}

/// `shouldBeAdjustedToZero`.
fn adjusted_to_zero(
    dag: &SelectionDAG,
    lhs: SDValue,
    c: i128,
    code: &mut CondCode,
) -> bool {
    if dag.opcode(lhs) != ISD::And && dag.opcode(lhs) != ISD::Target(a64::ANDS) {
        return false;
    }
    if c == 1 && matches!(*code, CondCode::SetLt | CondCode::SetGe) {
        *code = if *code == CondCode::SetLt { CondCode::SetLe } else { CondCode::SetGt };
        return true;
    }
    if c == -1 && matches!(*code, CondCode::SetLe | CondCode::SetGt) {
        *code = if *code == CondCode::SetLe { CondCode::SetLt } else { CondCode::SetGe };
        return true;
    }
    false
}

/// `isSupportedExtend`: a sign-extension in register or an `and` with a byte,
/// halfword or word mask.
fn is_supported_extend(
    dag: &SelectionDAG,
    op: SDValue,
) -> bool {
    match dag.opcode(op) {
        ISD::SignExtendInReg => true,
        ISD::And => matches!(
            dag.constant(dag.operand(op, 1)),
            Some(0xFF | 0xFFFF | 0xFFFF_FFFF)
        ),
        _ => false,
    }
}

/// `getCmpOperandFoldingProfit`: 2 for a shifted extend, 1 for an extend or a
/// shift the compare folds, 0 for anything else.
fn cmp_operand_folding_profit(
    dag: &SelectionDAG,
    op: SDValue,
    allow_extend: bool,
) -> u32 {
    if !dag.has_one_use(op.node) {
        return 0;
    }
    if allow_extend && is_supported_extend(dag, op) {
        return 1;
    }
    if matches!(dag.opcode(op), ISD::Shl | ISD::Srl | ISD::Sra) {
        if let Some(shift) = dag.constant(dag.operand(op, 1)) {
            if allow_extend && is_supported_extend(dag, dag.operand(op, 0)) {
                return if shift <= 4 { 2 } else { 1 };
            }
            let vt = dag.value_type(op);
            if (vt == EVT::I32 && shift <= 31) || (vt == EVT::I64 && shift <= 63) {
                return 1;
            }
        }
    }
    0
}

/// `getCmpOrCmnOperandFoldingProfit`.
fn cmp_or_cmn_operand_folding_profit(
    dag: &SelectionDAG,
    op: SDValue,
    code: CondCode,
) -> u32 {
    if is_cmn(dag, op, code) {
        return cmp_operand_folding_profit(dag, dag.operand(op, 1), true) + 1;
    }
    cmp_operand_folding_profit(dag, op, true)
}

/// `getAArch64Cmp`: the flags of the comparison and the AArch64 condition code
/// to test.
fn get_cmp(
    dag: &mut SelectionDAG,
    lhs: SDValue,
    mut rhs: SDValue,
    mut code: CondCode,
) -> (SDValue, u128) {
    let mut lhs = lhs;
    if let Some(c) = signed_constant(dag, rhs) {
        let vt = dag.value_type(rhs);
        let bits = vt.size_in_bits();
        let (min, max) = (-(1i128 << (bits - 1)), (1i128 << (bits - 1)) - 1);
        if adjusted_to_zero(dag, lhs, c, &mut code) {
            rhs = dag.get_constant(0, vt);
        } else if !legal_cmp_immed(c) {
            let cost = load_cost(c);
            let better = |other: i128| legal_cmp_immed(other) || cost > load_cost(other);
            let adjusted = match code {
                CondCode::SetLt | CondCode::SetGe if c != min && better(c - 1) => {
                    Some((if code == CondCode::SetLt { CondCode::SetLe } else { CondCode::SetGt }, c - 1))
                }
                CondCode::SetULt | CondCode::SetUGe if better(c - 1) => {
                    Some((if code == CondCode::SetULt { CondCode::SetULe } else { CondCode::SetUGt }, c - 1))
                }
                CondCode::SetLe | CondCode::SetGt if c != max && better(c + 1) => {
                    Some((if code == CondCode::SetLe { CondCode::SetLt } else { CondCode::SetGe }, c + 1))
                }
                CondCode::SetULe | CondCode::SetUGt if c != -1 && better(c + 1) => {
                    Some((if code == CondCode::SetULe { CondCode::SetULt } else { CondCode::SetUGe }, c + 1))
                }
                _ => None,
            };
            if let Some((new_code, new_c)) = adjusted {
                code = new_code;
                rhs = dag.get_constant(new_c as u128 & super_mask(bits), vt);
            }
        } else if c == 0 && cmp_operand_folding_profit(dag, lhs, false) != 0 {
            // Fold into `CMP WZR, reg, shift #amount`.
            std::mem::swap(&mut lhs, &mut rhs);
            code = code.swapped_operands();
        }
    }
    // Comparisons put the simpler operand on the right, and the right can fold
    // a shift or an extend: swap when that is the more profitable side.
    if signed_constant(dag, rhs).map_or(true, |c| !legal_cmp_immed(c))
        && cmp_or_cmn_operand_folding_profit(dag, lhs, code) > cmp_or_cmn_operand_folding_profit(dag, rhs, code)
    {
        std::mem::swap(&mut lhs, &mut rhs);
        code = code.swapped_operands();
    }
    // `getAArch64Cmp`: `(setcc (and|or of compares), 0|1)` as a `CCMP` chain.
    if is_equality(code) {
        if let Some(c @ (0 | 1)) = dag.constant(rhs) {
            let mut out = 0;
            if let Some(flags) = super::ccmp::emit_conjunction(dag, lhs, &mut out) {
                let invert = (code == CondCode::SetNe) ^ (c == 0);
                return (flags, if invert { out ^ 1 } else { out });
            }
        }
    }
    let flags = emit_comparison(dag, lhs, rhs, code);
    (flags, int_cc(code, dag.is_null_constant(rhs)))
}

fn super_mask(bits: u32) -> u128 {
    if bits >= 128 { u128::MAX } else { (1u128 << bits) - 1 }
}

/// `simplifySetCCIntoEq`: `(and x, m) u< 2^k` as `(and x, m & ~(2^k-1)) == 0`.
fn simplify_setcc_into_eq(
    dag: &mut SelectionDAG,
    code: &mut CondCode,
    lhs: &mut SDValue,
    rhs: &mut SDValue,
) {
    if *code != CondCode::SetULt || dag.opcode(*lhs) != ISD::And || !dag.has_one_use(lhs.node) {
        return;
    }
    let (Some(mask), Some(bound)) = (dag.constant(dag.operand(*lhs, 1)), dag.constant(*rhs)) else { return };
    if !bound.is_power_of_two() {
        return;
    }
    let vt = dag.value_type(*lhs);
    let narrowed = dag.get_constant(mask & !(bound - 1), vt);
    let x = dag.operand(*lhs, 0);
    *lhs = dag.get_node(ISD::And, vt, &[x, narrowed]);
    *rhs = dag.get_constant(0, dag.value_type(*rhs));
    *code = CondCode::SetEq;
}

/// `LowerSETCC` for integers.
pub fn lower_setcc(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (mut lhs, mut rhs) = (dag.operand(node, 0), dag.operand(node, 1));
    let mut code = cond_of(dag, dag.operand(node, 2));
    let float = is_float(dag, lhs);
    if !float && !dag.value_type(lhs).is_integer() {
        return None;
    }
    // `visitBRCOND` has made a `BR_CC` of a compare only a branch reads, before
    // this runs; here `lower_brcond` reads the `SETCC` itself, and a
    // flags-setting `and` would not be undone. A float compare is `fcmp` and
    // `b.cc` the same way (`LowerBR_CC`).
    let users: Vec<u32> = dag.users(node).collect();
    let only_branched_on = users
        .iter()
        .all(
            |&user| {
                let user = SDValue { node: user, res: 0 };
                dag.opcode(user) == ISD::BrCond && dag.operand(user, 1) == node
            },
        );
    if !users.is_empty() && only_branched_on && (!float || is_fcmp_branchable(dag, lhs)) {
        return Some(node);
    }
    if float {
        return Some(lower_fp_setcc(dag, node, code));
    }
    let vt = dag.value_type(node);
    let (one, zero) = (dag.get_constant(1, vt), dag.get_constant(0, vt));
    simplify_setcc_into_eq(dag, &mut code, &mut lhs, &mut rhs);
    let (flags, ccode) = get_cmp(dag, lhs, rhs, code.inverse_integer());
    let ccode = cond_const(dag, ccode);
    // The condition is inverted, so the operands are reversed: one `CSINC`.
    Some(dag.get_node(ISD::Target(a64::CSEL), vt, &[zero, one, ccode, flags]))
}

/// `LowerSELECT`: a `SETCC` condition is a `SELECT_CC`; any other is tested `!=
/// 0`.
pub fn lower_select(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (cond, tval, fval) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    let result = dag.value_type(node);
    if !result.is_integer() && !result.is_floating_point() {
        return None;
    }
    // An overflow bit selects on the condition of the flags it came from.
    if is_xalu_overflow(dag, cond) {
        let (_, flags, code) = xalu_flags(dag, cond.node)?;
        let ccode = cond_const(dag, code);
        return Some(dag.get_node(ISD::Target(a64::CSEL), result, &[tval, fval, ccode, flags]));
    }
    let (lhs, rhs, code) = if dag.opcode(cond) == ISD::SetCC {
        (dag.operand(cond, 0), dag.operand(cond, 1), cond_of(dag, dag.operand(cond, 2)))
    } else {
        (cond, dag.get_constant(0, dag.value_type(cond)), CondCode::SetNe)
    };
    lower_select_cc(dag, code, lhs, rhs, tval, fval)
}

/// `LowerSELECT_CC` node form.
pub fn lower_select_cc_node(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let ops: Vec<SDValue> = (0..5).map(|i| dag.operand(node, i)).collect();
    let code = cond_of(dag, ops[4]);
    lower_select_cc(dag, code, ops[0], ops[1], ops[2], ops[3])
}

/// `LowerSELECT_CC` for integers.
fn lower_select_cc(
    dag: &mut SelectionDAG,
    mut code: CondCode,
    lhs: SDValue,
    rhs: SDValue,
    mut tval: SDValue,
    mut fval: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(lhs);
    if vt.is_floating_point() {
        return Some(lower_fp_select_cc(dag, code, lhs, rhs, tval, fval));
    }
    if !vt.is_integer() {
        return None;
    }
    let constant = |dag: &SelectionDAG, v: SDValue| signed_constant(dag, v);
    let (mut ctval, mut cfval) = (constant(dag, tval), constant(dag, fval));
    let rhsc = constant(dag, rhs);

    // `smax(x, 0)` and `smin(x, 0)`: a shift and a mask, not a compare and a
    // select.
    if matches!(code, CondCode::SetGt | CondCode::SetLt) && lhs == tval && rhsc == Some(0) && cfval == Some(0) {
        let bits = vt.size_in_bits();
        let by = dag.get_constant(u128::from(bits - 1), vt);
        let mut shift = dag.get_node(ISD::Sra, vt, &[lhs, by]);
        if code == CondCode::SetGt {
            shift = dag.get_not(shift, vt);
        }
        return Some(dag.get_node(ISD::And, vt, &[lhs, shift]));
    }

    // Absolute difference: `select_cc l, r, l-r, r-l` is `l-r` and its negation
    // (`subs` + `cneg`).
    let is_sub = |dag: &SelectionDAG, v: SDValue| dag.opcode(v) == ISD::Sub;
    if is_sub(dag, tval) && is_sub(dag, fval) {
        let (t0, t1, f0, f1) = (dag.operand(tval, 0), dag.operand(tval, 1), dag.operand(fval, 0), dag.operand(fval, 1));
        if t0 == lhs && t1 == rhs && f0 == rhs && f1 == lhs {
            fval = dag.get_negative(tval, dag.value_type(tval));
        } else if t0 == rhs && t1 == lhs && f0 == lhs && f1 == rhs {
            tval = dag.get_negative(fval, dag.value_type(fval));
        }
        (ctval, cfval) = (constant(dag, tval), constant(dag, fval));
    }

    let mut opcode = a64::CSEL;
    let swap = |dag: &SelectionDAG,
                code: &mut CondCode,
                tval: &mut SDValue,
                fval: &mut SDValue,
                ct: &mut Option<i128>,
                cf: &mut Option<i128>| {
        std::mem::swap(tval, fval);
        std::mem::swap(ct, cf);
        *code = code.inverse_integer();
        let _ = dag;
    };
    let tvt = dag.value_type(tval);
    if let (Some(t), Some(f)) = (ctval, cfval) {
        let t_all_ones = t == -1;
        if (t_all_ones && f == 0) || (t == 1 && f == 0) {
            swap(dag, &mut code, &mut tval, &mut fval, &mut ctval, &mut cfval);
        } else if dag.opcode(tval) == ISD::Xor || dag.opcode(tval) == ISD::Sub {
            // handled below, as these are not constants
        } else {
            let mut do_swap = false;
            if t == !f {
                opcode = a64::CSINV;
            } else if f > i128::from(i64::MIN) && t == -f {
                opcode = a64::CSNEG;
            } else if tvt == EVT::I32 {
                let (t32, f32_) = (t as u32, f as u32);
                if t32 == f32_.wrapping_add(1) || t32.wrapping_add(1) == f32_ {
                    opcode = a64::CSINC;
                    do_swap = t32 > f32_;
                }
            } else {
                let (t64, f64_) = (t as u64, f as u64);
                if t64 == f64_.wrapping_add(1) || t64.wrapping_add(1) == f64_ {
                    opcode = a64::CSINC;
                    do_swap = t > f;
                }
            }
            if do_swap {
                swap(dag, &mut code, &mut tval, &mut fval, &mut ctval, &mut cfval);
            }
            if opcode != a64::CSEL {
                // FVal is TVal inverted, negated or incremented.
                fval = tval;
            }
        }
    } else if dag.opcode(tval) == ISD::Xor
        && dag.constant(dag.operand(tval, 1)).is_some_and(|c| c == super_mask(tvt.size_in_bits()))
    {
        // A NOT matches CSINV rather than CSEL.
        swap(dag, &mut code, &mut tval, &mut fval, &mut ctval, &mut cfval);
    } else if dag.opcode(tval) == ISD::Sub && dag.is_null_constant(dag.operand(tval, 0)) {
        // A negation matches CSNEG.
        swap(dag, &mut code, &mut tval, &mut fval, &mut ctval, &mut cfval);
    }

    // Reuse the compared register for the constant instead of materializing it.
    if opcode == a64::CSEL && rhsc.is_some_and(|r| r != 1 && r != 0 && r != -1) {
        let acc = int_cc(code, false);
        if ctval == rhsc && acc == cc::EQ {
            tval = lhs;
        } else if cfval == rhsc && acc == cc::NE {
            fval = lhs;
        }
    } else if opcode == a64::CSNEG && rhsc == Some(1) {
        let acc = int_cc(code, false);
        if ctval == rhsc && acc == cc::EQ {
            opcode = a64::CSINV;
            tval = lhs;
            fval = dag.get_constant(0, dag.value_type(fval));
        }
    }

    let (flags, ccode) = get_cmp(dag, lhs, rhs, code);
    let ccode = cond_const(dag, ccode);
    let out = dag.value_type(tval);
    Some(dag.get_node(ISD::Target(opcode), out, &[tval, fval, ccode, flags]))
}

/// `lookThroughSignExtension`: the value before a sign extension and the
/// position of the sign bit it extends from.
fn look_through_sign_extension(
    dag: &SelectionDAG,
    value: SDValue,
) -> (SDValue, u128) {
    match dag.opcode(value) {
        ISD::SignExtendInReg => {
            let from = match dag.node(dag.operand(value, 1)).data {
                NodeData::ValueType(vt) => vt.size_in_bits(),
                other => unreachable!("a value type operand, not {other:?}"),
            };
            (dag.operand(value, 0), u128::from(from - 1))
        }
        ISD::SignExtend => {
            let inner = dag.operand(value, 0);
            (inner, u128::from(dag.value_type(inner).size_in_bits() - 1))
        }
        _ => (value, u128::from(dag.value_type(value).size_in_bits() - 1)),
    }
}

/// `optimizeBitTest`: `(and x, 2^k) ==/!= 0` is a `TBZ`/`TBNZ` of bit `k`.
fn optimize_bit_test(
    dag: &mut SelectionDAG,
    op: SDValue,
    chain: SDValue,
    dest: SDValue,
    opcode: u16,
) -> Option<SDValue> {
    if dag.opcode(op) != ISD::And {
        return None;
    }
    if let Some(mask) = dag.constant(dag.operand(op, 1)).filter(|m| m.is_power_of_two()) {
        let test = dag.operand(op, 0);
        let bit = dag.get_constant(u128::from(mask.trailing_zeros()), EVT::I64);
        return Some(dag.get_node(ISD::Target(opcode), EVT::OTHER, &[chain, test, bit, dest]));
    }
    let shift = dag.operand(op, 0);
    if dag.opcode(shift) == ISD::Shl && dag.constant(dag.operand(shift, 0)) == Some(1) {
        let one = dag.operand(shift, 0);
        let (by, value) = (dag.operand(shift, 1), dag.operand(op, 1));
        let shifted = dag.get_node(ISD::Srl, dag.value_type(one), &[value, by]);
        let zero = dag.get_constant(0, EVT::I64);
        return Some(dag.get_node(ISD::Target(opcode), EVT::OTHER, &[chain, shifted, zero, dest]));
    }
    None
}

/// `LowerBRCOND` has only the `CCMP` chain; the rest is `ExpandNode`'s `BR_CC`.
pub fn lower_brcond(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (chain, cond, dest) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    // `LowerBRCOND`: a tree of compares is a `CCMP` chain and a `B.cc`.
    let mut out = 0;
    let tree = dag.opcode(cond) != ISD::SetCC;
    if let Some(flags) = tree.then(|| super::ccmp::emit_conjunction(dag, cond, &mut out)).flatten() {
        let ccode = cond_const(dag, out);
        return Some(dag.get_node(ISD::Target(a64::BRCOND), EVT::OTHER, &[chain, dest, ccode, flags]));
    }
    if dag.opcode(cond) == ISD::SetCC
        && (dag.value_type(dag.operand(cond, 0)).is_integer() || is_fcmp_branchable(dag, dag.operand(cond, 0)))
    {
        let (lhs, rhs, code) = (dag.operand(cond, 0), dag.operand(cond, 1), cond_of(dag, dag.operand(cond, 2)));
        return lower_br_cc(dag, chain, code, lhs, rhs, dest);
    }
    if !dag.value_type(cond).is_integer() {
        return None;
    }
    // We test only the i1 bit; the `and` is skipped when it is there already.
    let vt = dag.value_type(cond);
    let one = dag.get_constant(1, vt);
    // The builder inverts a branch to the next block with `xor c, 1`; the pin
    // inverts the condition code instead, so the bit is tested for zero.
    let bit = |dag: &SelectionDAG, value: SDValue| {
        (dag.opcode(value) == ISD::And && dag.constant(dag.operand(value, 1)) == Some(1)).then(|| dag.operand(value, 0))
    };
    let inner = bit(dag, cond).unwrap_or(cond);
    let (tested, code) =
        if dag.opcode(inner) == ISD::Xor && matches!(signed_constant(dag, dag.operand(inner, 1)), Some(1 | -1)) {
            (dag.operand(inner, 0), CondCode::SetEq)
        } else {
            (cond, CondCode::SetNe)
        };
    let overflow = bit(dag, tested).unwrap_or(tested);
    if let Some(branch) = branch_on_overflow(dag, chain, overflow, code == CondCode::SetNe, dest) {
        return Some(branch);
    }
    // `br_cc setne (and|or of compares), 1` (the pin's inversion by `setne
    // -1`): a `CCMP` chain.
    let tree = bit(dag, tested).unwrap_or(tested);
    if matches!(dag.opcode(tree), ISD::And | ISD::Or) {
        let mut out = 0;
        if let Some(flags) = super::ccmp::emit_conjunction(dag, tree, &mut out) {
            let ccode = cond_const(dag, if code == CondCode::SetEq { out ^ 1 } else { out });
            return Some(dag.get_node(ISD::Target(a64::BRCOND), EVT::OTHER, &[chain, dest, ccode, flags]));
        }
    }
    let masked = match bit(dag, tested) {
        Some(_) => tested,
        None => dag.get_node(ISD::And, vt, &[tested, one]),
    };
    let zero = dag.get_constant(0, vt);
    lower_br_cc(dag, chain, code, masked, zero, dest)
}

/// `LowerBR_CC`'s `setcc([su]{add,sub,mul}o ==|!= 1)`: a branch taken where
/// `bit` is `set` reads the flags of the arithmetic `bit` is the overflow of.
fn branch_on_overflow(
    dag: &mut SelectionDAG,
    chain: SDValue,
    bit: SDValue,
    set: bool,
    dest: SDValue,
) -> Option<SDValue> {
    if !is_xalu_overflow(dag, bit) {
        return None;
    }
    let (_, flags, overflowed) = xalu_flags(dag, bit.node)?;
    let ccode = cond_const(dag, if set { overflowed } else { overflowed ^ 1 });
    Some(dag.get_node(ISD::Target(a64::BRCOND), EVT::OTHER, &[chain, dest, ccode, flags]))
}

/// The condition a value of 0 or 1 meets against 0 where it meets `code`
/// against 1.
fn against_zero(code: CondCode) -> Option<CondCode> {
    match code {
        CondCode::SetNe | CondCode::SetULt | CondCode::SetLt => Some(CondCode::SetEq),
        CondCode::SetEq | CondCode::SetUGe | CondCode::SetGe => Some(CondCode::SetNe),
        _ => None,
    }
}

/// Whether `value` is known to be 0 or 1.
fn is_known_bit(
    dag: &SelectionDAG,
    value: SDValue,
) -> bool {
    masked_value_is_zero(dag, value, mask(dag.value_type(value).size_in_bits()) & !1)
}

/// `LowerBR_CC` node form.
pub fn lower_br_cc_node(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let ops: Vec<SDValue> = (0..5).map(|i| dag.operand(node, i)).collect();
    let code = cond_of(dag, ops[1]);
    lower_br_cc(dag, ops[0], code, ops[2], ops[3], ops[4])
}

/// `LowerBR_CC` for integers: `CBZ`/`CBNZ`, `TBZ`/`TBNZ`, else flags and
/// `BRCOND`.
fn lower_br_cc(
    dag: &mut SelectionDAG,
    chain: SDValue,
    code: CondCode,
    lhs: SDValue,
    rhs: SDValue,
    dest: SDValue,
) -> Option<SDValue> {
    if is_float(dag, lhs) {
        return Some(lower_fp_br_cc(dag, chain, code, lhs, rhs, dest));
    }
    if !dag.value_type(lhs).is_integer() {
        return None;
    }
    let rhsc = signed_constant(dag, rhs);
    if rhsc == Some(1)
        && matches!(code, CondCode::SetEq | CondCode::SetNe)
        && let Some(branch) = branch_on_overflow(dag, chain, lhs, code == CondCode::SetEq, dest)
    {
        return Some(branch);
    }
    let (code, rhs) = match against_zero(code).filter(|_| rhsc == Some(1) && lhs.res == 0) {
        Some(flipped) if is_known_bit(dag, lhs) && !super::ccmp::is_conjunction(dag, lhs) => {
            (flipped, dag.get_constant(0, dag.value_type(lhs)))
        }
        _ => (code, rhs),
    };
    let rhsc = signed_constant(dag, rhs);
    let branch =
        |dag: &mut SelectionDAG, opcode: u16, ops: &[SDValue]| Some(dag.get_node(ISD::Target(opcode), EVT::OTHER, ops));
    if rhsc == Some(0)
        && matches!(code, CondCode::SetEq | CondCode::SetNe)
        && let Some((inverse, flags)) = cset(dag, lhs)
    {
        let ccode = cond_const(dag, if code == CondCode::SetNe { inverse ^ 1 } else { inverse });
        return branch(dag, a64::BRCOND, &[chain, dest, ccode, flags]);
    }
    if rhsc == Some(0) {
        if code == CondCode::SetEq {
            return optimize_bit_test(dag, lhs, chain, dest, a64::TBZ)
                .or_else(|| branch(dag, a64::CBZ, &[chain, lhs, dest]));
        } else if code == CondCode::SetNe {
            return optimize_bit_test(dag, lhs, chain, dest, a64::TBNZ)
                .or_else(|| branch(dag, a64::CBNZ, &[chain, lhs, dest]));
        } else if code == CondCode::SetLt && dag.opcode(lhs) != ISD::And {
            let (test, bit) = look_through_sign_extension(dag, lhs);
            let bit = dag.get_constant(bit, EVT::I64);
            return branch(dag, a64::TBNZ, &[chain, test, bit, dest]);
        }
    }
    if rhsc == Some(-1) && code == CondCode::SetGt && dag.opcode(lhs) != ISD::And {
        let (test, bit) = look_through_sign_extension(dag, lhs);
        let bit = dag.get_constant(bit, EVT::I64);
        return branch(dag, a64::TBZ, &[chain, test, bit, dest]);
    }
    let (flags, ccode) = get_cmp(dag, lhs, rhs, code);
    let ccode = cond_const(dag, ccode);
    branch(dag, a64::BRCOND, &[chain, dest, ccode, flags])
}

/// `LowerXOR`: the node itself, but `xor x, (select_cc a, b, cc, 0, -1)` is a
/// `CSINV`.
pub fn lower_xor(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (mut sel, mut other) = (dag.operand(node, 0), dag.operand(node, 1));
    // The inverted overflow bit is one `CSINC` with the inverted condition.
    if dag.constant(other) == Some(1) && is_xalu_overflow(dag, sel) {
        let (_, flags, code) = xalu_flags(dag, sel.node)?;
        let (tval, fval) = (dag.get_constant(1, EVT::I32), dag.get_constant(0, EVT::I32));
        let ccode = cond_const(dag, code ^ 1);
        return Some(dag.get_node(ISD::Target(a64::CSEL), dag.value_type(node), &[tval, fval, ccode, flags]));
    }
    if dag.opcode(sel) != ISD::SelectCC {
        std::mem::swap(&mut sel, &mut other);
    }
    if dag.opcode(sel) != ISD::SelectCC {
        return Some(node);
    }
    let ops: Vec<SDValue> = (0..5).map(|i| dag.operand(sel, i)).collect();
    let (lhs, rhs, mut tval, mut fval) = (ops[0], ops[1], ops[2], ops[3]);
    let mut code = cond_of(dag, ops[4]);
    if dag.value_type(lhs) != EVT::I32 && dag.value_type(lhs) != EVT::I64 {
        return Some(node);
    }
    let (Some(mut ct), Some(mut cf)) = (signed_constant(dag, tval), signed_constant(dag, fval)) else {
        return Some(node);
    };
    if ct == -1 && cf == 0 {
        std::mem::swap(&mut tval, &mut fval);
        std::mem::swap(&mut ct, &mut cf);
        code = code.inverse_integer();
    }
    if ct != 0 || cf != -1 {
        return Some(node);
    }
    let (flags, ccode) = get_cmp(dag, lhs, rhs, code);
    let ccode = cond_const(dag, ccode);
    let vt = dag.value_type(other);
    let inverted = dag.get_not(other, vt);
    Some(dag.get_node(ISD::Target(a64::CSEL), dag.value_type(sel), &[other, inverted, ccode, flags]))
}

fn is_double_or_single(vt: EVT) -> bool {
    vt.is_floating_point() && matches!(vt.size_in_bits(), 32 | 64)
}

/// The first operand of the value a conversion reads: operand 0, or 1 behind
/// the chain of a constrained node.
fn converted(
    dag: &SelectionDAG,
    node: SDValue,
) -> SDValue {
    let strict = dag.opcode(node).non_strict().is_some();
    dag.operand(node, usize::from(strict))
}

/// `LowerINT_TO_FP`: a scalar `f32`/`f64` from an `i32`/`i64` is legal as it
/// is, constrained or not.
pub fn lower_int_to_fp(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (to, from) = (dag.value_type(node), dag.value_type(converted(dag, node)));
    (is_double_or_single(to) && matches!(from.size_in_bits(), 32 | 64)).then_some(node)
}

/// `LowerFP_TO_INT`: a scalar `f32`/`f64` to an `i32`/`i64` is legal as it is.
pub fn lower_fp_to_int(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (to, from) = (dag.value_type(node), dag.value_type(converted(dag, node)));
    (is_double_or_single(from) && matches!(to.size_in_bits(), 32 | 64)).then_some(node)
}

/// `LowerFP_EXTEND`: `f32` to `f64` is legal as it is.
pub fn lower_fp_extend(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (to, from) = (dag.value_type(node), dag.value_type(converted(dag, node)));
    (to.size_in_bits() == 64 && from.size_in_bits() == 32 && to.is_floating_point()).then_some(node)
}

/// `LowerFP_ROUND`: `f64` to `f32` is legal as it is.
pub fn lower_fp_round(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (to, from) = (dag.value_type(node), dag.value_type(converted(dag, node)));
    (to.size_in_bits() == 32 && from.size_in_bits() == 64 && to.is_floating_point()).then_some(node)
}

/// `isFPImmLegal`: a constant an `fmov` immediate holds, positive zero, or one
/// that at most two `mov`s make ([pin][pin]).
///
/// DEVIATE FP1: the pin's limit is one `mov` when optimizing for size, which
/// sends a two-`mov` constant to the pool: `adrp; ldr` and 8 bytes of data
/// for the 12 bytes of `mov; movk; fmov`. Measured on the QB float kernels at
/// `-Os` that is `floats` +20 B, `recfloat` +8 B, `x_nbody_f` +4 B and
/// `fpbench` -8 B, so the limit stays 2 until a cost counts the pool's bytes
/// and its sharing. Exit: that cost model, dated 2026-11-20.
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L14019-L14058
pub fn fp_imm_legal(
    vt: llrm_codegen::backend::selectiondag::mvt::MVT,
    bits: u128,
    _opt_for_size: bool,
) -> bool {
    let (value, width) = match vt {
        MVT::F64 => (f64::from_bits(bits as u64), 64),
        MVT::F32 => (f64::from(f32::from_bits(bits as u32)), 32),
        _ => return false,
    };
    bits == 0 || crate::mc::immediate::fp_immediate(value).is_some() || mov_imm(bits as u64, width, Gpr(0)).len() <= 2
}

/// `LowerATOMIC_LOAD_AND`: LSE has an atomic load-clear but no load-and, so the
/// operand is complemented and the node is `ATOMIC_LOAD_CLR` ([pin][pin]).
///
/// [pin]:
/// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L18512
pub fn lower_atomic_load_and(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let NodeData::Mem(info) = dag.node(node).data else { return None };
    let vt = dag.value_type(node);
    let (chain, ptr, rhs) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    let ones = dag.get_constant(u128::MAX, vt);
    let complement = dag.get_node(ISD::Xor, vt, &[ones, rhs]);
    Some(dag.get_atomic_rmw(ISD::AtomicLoadClr, chain, ptr, complement, info))
}

/// `LowerFRAMEADDR`: the frame pointer, and one load through it per caller
/// above (the record's first word is the caller's frame pointer). Reading `x29`
/// is what keeps the frame record (`isFrameAddressTaken`).
pub fn lower_frame_address(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let depth = dag.constant(dag.operand(node, 0))?;
    let fp = dag.get_phys_register(EVT::I64, crate::reg::X29);
    let entry = dag.entry_node();
    let mut chain = entry;
    let mut address = dag.get_node_multi(ISD::CopyFromReg, &[EVT::I64, EVT::OTHER], &[entry, fp]);
    for _ in 0..depth {
        let info = MemInfo {
            mem_vt: EVT::I64,
            align: 8,
            volatile: false,
            base: MemBase::Unknown,
            ext: None,
            space: 0,
            ordering: None,
        };
        let loaded = dag.get_load(EVT::I64, chain, SDValue { node: address.node, res: 0 }, info);
        address = SDValue { node: loaded.node, res: 0 };
        chain = SDValue { node: loaded.node, res: 1 };
    }
    Some(SDValue { node: address.node, res: 0 })
}

/// `LowerVAARG` (Apple's list: a pointer to the next 8-byte slot): the list is
/// loaded, rounded up to the type's alignment when that exceeds a slot,
/// stepped by the argument's size (an integer takes at least a slot, a float
/// other than `f64` is an `f64` rounded down), stored back, and the value
/// loaded through the pointer.
pub fn lower_vaarg(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    const SLOT: u128 = 8;
    let vt = dag.value_type(node);
    let (chain, list) = (dag.operand(node, 0), dag.operand(node, 1));
    let align = dag.constant(dag.operand(node, 3)).unwrap_or(0);
    let info = |mem_vt: EVT, align: u32| MemInfo {
        mem_vt,
        align,
        volatile: false,
        base: MemBase::Unknown,
        ext: None,
        space: 0,
        ordering: None,
    };
    let loaded = dag.get_load(EVT::I64, chain, list, info(EVT::I64, 8));
    let mut at = SDValue { node: loaded.node, res: 0 };
    if align > SLOT {
        let add = dag.get_constant(align - 1, EVT::I64);
        at = dag.get_node(ISD::Add, EVT::I64, &[at, add]);
        let mask = dag.get_constant((-(align as i128)) as u128, EVT::I64);
        at = dag.get_node(ISD::And, EVT::I64, &[at, mask]);
    }
    let bytes = u128::from(vt.size_in_bits().div_ceil(8));
    let narrow_float = vt.is_floating_point() && vt != EVT::Simple(MVT::F64);
    let size = if narrow_float {
        SLOT
    } else if vt.is_integer() {
        bytes.max(SLOT)
    } else {
        bytes
    };
    let step = dag.get_constant(size, EVT::I64);
    let next = dag.get_node(ISD::Add, EVT::I64, &[at, step]);
    let stored = dag.get_store(SDValue { node: loaded.node, res: 1 }, next, list, info(EVT::I64, 8));
    if narrow_float {
        let wide = dag.get_load(EVT::Simple(MVT::F64), stored, at, info(EVT::Simple(MVT::F64), 8));
        let one = dag.get_constant_with(1, EVT::I64, true, false);
        let narrow = dag.get_node(ISD::FpRound, vt, &[SDValue { node: wide.node, res: 0 }, one]);
        return Some(dag.get_node_multi(
            ISD::MergeValues,
            &[vt, EVT::OTHER],
            &[narrow, SDValue { node: wide.node, res: 1 }],
        ));
    }
    Some(dag.get_load(vt, stored, at, info(vt, align.max(1) as u32)))
}

/// `LowerFunnelShift`: a constant amount is taken mod the width and made an
/// `FSHR` (`EXTR`); `FSHL` by 0 is its first operand, `FSHR` by 0 its second.
/// A variable amount is `None`: the legalizer expands it.
pub fn lower_funnel_shift(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let amount_node = dag.operand(node, 2);
    let amount = dag.constant(amount_node)?;
    let vt = dag.value_type(node);
    let bits = u128::from(vt.size_in_bits());
    let (x, y) = (dag.operand(node, 0), dag.operand(node, 1));
    let mut wrapped = amount % bits;
    if dag.opcode(node) == ISD::FShl {
        if wrapped == 0 {
            return Some(x);
        }
        wrapped = bits - wrapped;
    } else {
        if wrapped == 0 {
            return Some(y);
        }
        if wrapped == amount {
            return Some(node);
        }
    }
    let shift_vt = dag.value_type(amount_node);
    let by = dag.get_constant(wrapped, shift_vt);
    Some(dag.get_node(ISD::FShr, vt, &[x, y, by]))
}

/// `LowerABS`: `x` or `0 - x` selected by the sign of `SUBS x, 0`.
pub fn lower_abs(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let vt = dag.value_type(node);
    if vt != EVT::I32 && vt != EVT::I64 {
        return None;
    }
    let x = dag.operand(node, 0);
    let zero = dag.get_constant(0, vt);
    let negated = dag.get_node(ISD::Sub, vt, &[zero, x]);
    let compare = dag.get_node_multi(ISD::Target(a64::SUBS), &[vt, EVT::I32], &[x, zero]);
    let plus = cond_const(dag, cc::PL);
    Some(dag.get_node(ISD::Target(a64::CSEL), vt, &[x, negated, plus, SDValue { node: compare.node, res: 1 }]))
}

/// `getAArch64XALUOOp` for the add and subtract forms: the value and flags of
/// `ADDS`/`SUBS`, and the condition that says overflow. `None` for any other
/// node, or a type that is not a register type.
fn xalu_flags(
    dag: &mut SelectionDAG,
    node: u32,
) -> Option<(SDValue, SDValue, u128)> {
    let op = SDValue { node, res: 0 };
    let vt = dag.value_type(op);
    if vt != EVT::I32 && vt != EVT::I64 {
        return None;
    }
    let (lhs, rhs) = (dag.operand(op, 0), dag.operand(op, 1));
    let (opcode, code) = match dag.opcode(op) {
        ISD::SAddO => (a64::ADDS, cc::VS),
        ISD::UAddO => (a64::ADDS, cc::HS),
        ISD::SSubO => (a64::SUBS, cc::VS),
        ISD::USubO => (a64::SUBS, cc::LO),
        op @ (ISD::SMulO | ISD::UMulO) => return Some(multiply_flags(dag, op == ISD::SMulO, vt, lhs, rhs)),
        _ => return None,
    };
    let value = dag.get_node_multi(ISD::Target(opcode), &[vt, EVT::I32], &[lhs, rhs]);
    Some((SDValue { node: value.node, res: 0 }, SDValue { node: value.node, res: 1 }, code))
}

/// `getAArch64XALUOOp` for the multiplies: an `i32` product is made in 64
/// bits and checked to fit (`cmp x, w, sxtw`; `tst x, #0xffffffff00000000`);
/// an `i64` one is checked against the high half (`smulh`/`umulh`).
fn multiply_flags(
    dag: &mut SelectionDAG,
    signed: bool,
    vt: EVT,
    lhs: SDValue,
    rhs: SDValue,
) -> (SDValue, SDValue, u128) {
    let flags_of = |node: SDValue| SDValue { node: node.node, res: 1 };
    if vt == EVT::I32 {
        let extend = if signed { ISD::SignExtend } else { ISD::ZeroExtend };
        let (lhs, rhs) = (dag.get_node(extend, EVT::I64, &[lhs]), dag.get_node(extend, EVT::I64, &[rhs]));
        let product = dag.get_node(ISD::Mul, EVT::I64, &[lhs, rhs]);
        let value = dag.get_node(ISD::Truncate, EVT::I32, &[product]);
        let flags = if signed {
            let widened = dag.get_node(ISD::SignExtend, EVT::I64, &[value]);
            flags_of(dag.get_node_multi(ISD::Target(a64::SUBS), &[EVT::I64, EVT::I32], &[product, widened]))
        } else {
            let upper = dag.get_constant(0xFFFF_FFFF_0000_0000, EVT::I64);
            flags_of(dag.get_node_multi(ISD::Target(a64::ANDS), &[EVT::I64, EVT::I32], &[product, upper]))
        };
        return (value, flags, cc::NE);
    }
    let value = dag.get_node(ISD::Mul, EVT::I64, &[lhs, rhs]);
    let flags = if signed {
        let upper = dag.get_node(ISD::MulHS, EVT::I64, &[lhs, rhs]);
        let sixty_three = dag.get_constant(63, EVT::I64);
        // The shifted half is the second operand, so the shift folds into
        // the compare.
        let lower = dag.get_node(ISD::Sra, EVT::I64, &[value, sixty_three]);
        flags_of(dag.get_node_multi(ISD::Target(a64::SUBS), &[EVT::I64, EVT::I32], &[upper, lower]))
    } else {
        let upper = dag.get_node(ISD::MulHU, EVT::I64, &[lhs, rhs]);
        let zero = dag.get_constant(0, EVT::I64);
        flags_of(dag.get_node_multi(ISD::Target(a64::SUBS), &[EVT::I64, EVT::I32], &[zero, upper]))
    };
    (value, flags, cc::NE)
}

/// `LowerXALUO` for the add and subtract forms: the value of `ADDS`/`SUBS` and
/// the overflow as a `CSINC` of the inverted condition.
pub fn lower_xalu(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (value, flags, code) = xalu_flags(dag, node.node)?;
    let (tval, fval) = (dag.get_constant(1, EVT::I32), dag.get_constant(0, EVT::I32));
    let ccode = cond_const(dag, code ^ 1);
    let overflow = dag.get_node(ISD::Target(a64::CSEL), EVT::I32, &[fval, tval, ccode, flags]);
    Some(dag.get_node_multi(ISD::MergeValues, &[dag.value_type(value), EVT::I32], &[value, overflow]))
}

/// `valueToCarryFlag`
/// ([L4796](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L4796)):
/// the flags with `C` set from a 0/1 value. Not inverted, `C` is the value;
/// inverted, `C` is set when it is 0 (a borrow is the absence of a carry).
fn value_to_carry_flag(
    dag: &mut SelectionDAG,
    value: SDValue,
    invert: bool,
) -> SDValue {
    let vt = dag.value_type(value);
    let (op0, op1) = if invert { (dag.get_constant(0, vt), value) } else { (value, dag.get_constant(1, vt)) };
    let subs = dag.get_node_multi(ISD::Target(a64::SUBS), &[vt, EVT::I32], &[op0, op1]);
    SDValue { node: subs.node, res: 1 }
}

/// `lowerADDSUBO_CARRY`
/// ([L4831](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L4831)):
/// `UADDO_CARRY`, `USUBO_CARRY` and the signed forms as `ADCS` or `SBCS`
/// with the carry-in set from the value, and the carry (or the overflow, if
/// signed) read back by a `CSEL`. `None` for a type that is not `i32` or `i64`,
/// which the pin declines.
pub fn lower_add_sub_carry(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (subtract, signed) = match dag.opcode(node) {
        ISD::UAddOCarry => (false, false),
        ISD::USubOCarry => (true, false),
        ISD::SAddOCarry => (false, true),
        ISD::SSubOCarry => (true, true),
        _ => return None,
    };
    let vt0 = dag.value_type(node);
    let vt1 = dag.value_type(SDValue { node: node.node, res: 1 });
    if vt0 != EVT::I32 && vt0 != EVT::I64 {
        return None;
    }
    let (lhs, rhs, carry) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    let carry_in = value_to_carry_flag(dag, carry, subtract);
    let opcode = if subtract { a64::SBCS } else { a64::ADCS };
    let sum = dag.get_node_multi(ISD::Target(opcode), &[vt0, EVT::I32], &[lhs, rhs, carry_in]);
    let flags = SDValue { node: sum.node, res: 1 };
    let (zero, one) = (dag.get_constant(0, vt1), dag.get_constant(1, vt1));
    let condition = match (signed, subtract) {
        (true, _) => cc::VS,
        (false, true) => cc::LO,
        (false, false) => cc::HS,
    };
    let ccode = cond_const(dag, condition);
    let out = dag.get_node(ISD::Target(a64::CSEL), vt1, &[one, zero, ccode, flags]);
    Some(dag.get_node_multi(ISD::MergeValues, &[vt0, vt1], &[SDValue { node: sum.node, res: 0 }, out]))
}

/// `LowerSETCCCARRY`
/// ([L12953](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/AArch64/AArch64ISelLowering.cpp#L12953)):
/// the compare of two halves as `SBCS`, its carry-in the inverted borrow, and
/// a `CSEL` of the inverted condition with the operands swapped so one `CSINC`
/// matches it.
pub fn lower_setcc_carry(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (lhs, rhs, carry) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    let vt = dag.value_type(lhs);
    if vt != EVT::I32 && vt != EVT::I64 {
        return None;
    }
    let inverted_carry = value_to_carry_flag(dag, carry, true);
    let compare = dag.get_node_multi(ISD::Target(a64::SBCS), &[vt, EVT::I32], &[lhs, rhs, inverted_carry]);
    let flags = SDValue { node: compare.node, res: 1 };
    let result = dag.value_type(node);
    let (tval, fval) = (dag.get_constant(1, result), dag.get_constant(0, result));
    let condition = cond_of(dag, dag.operand(node, 3)).inverse_integer();
    let ccode = cond_const(dag, int_cc(condition, false));
    Some(dag.get_node(ISD::Target(a64::CSEL), result, &[fval, tval, ccode, flags]))
}

/// `isOverflowIntrOpRes` for the forms `xalu_flags` lowers.
fn is_xalu_overflow(
    dag: &SelectionDAG,
    value: SDValue,
) -> bool {
    let op = SDValue { node: value.node, res: 0 };
    value.res == 1
        && matches!(
            dag.opcode(op),
            ISD::SAddO | ISD::UAddO | ISD::SSubO | ISD::USubO | ISD::SMulO | ISD::UMulO
        )
        && matches!(dag.value_type(op), EVT::I32 | EVT::I64)
}

/// `LowerJumpTable` for the small code model: `ADRP` and `ADDlow` of the table.
pub fn lower_jump_table(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let NodeData::JumpTable(index) = dag.node(node).data else { return None };
    let vt = dag.value_type(node);
    let target = dag.get_target_jump_table(vt, index);
    let page = dag.get_node(ISD::Target(a64::ADRP), vt, &[target]);
    Some(dag.get_node(ISD::Target(a64::ADDlow), vt, &[page, target]))
}

/// `LowerConstantPool` for the small code model: `getAddr` makes the page and
/// the offset within it of the entry.
pub fn lower_constant_pool(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let NodeData::PoolIndex(index, 0) = dag.node(node).data else { return None };
    let vt = dag.value_type(node);
    let (bits, entry) = dag.constant_pool[index as usize];
    let target = dag.get_constant_pool(vt, bits, entry, true);
    let page = dag.get_node(ISD::Target(a64::ADRP), vt, &[target]);
    Some(dag.get_node(ISD::Target(a64::ADDlow), vt, &[page, target]))
}

/// `TargetOpcode::JUMP_TABLE_DEBUG_INFO`, in `MACHINE_OPCODES`.
const JUMP_TABLE_DEBUG_INFO: u32 = 46;

/// `LowerBR_JT`: `JumpTableDest32` of the table address and the entry index,
/// then `BRIND` through the debug-info node. Entries are 4-byte offsets from
/// the table.
pub fn lower_br_jt(
    dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    let (chain, table, entry) = (dag.operand(node, 0), dag.operand(node, 1), dag.operand(node, 2));
    let NodeData::JumpTable(index) = dag.node(table).data else { return None };
    let target = dag.get_target_jump_table(EVT::I32, index);
    let destination = dag.get_node_multi(
        ISD::Machine(u32::from(llrm_dagisel::generated::aarch64::ids::opcode::JumpTableDest32)),
        &[EVT::I64, EVT::I64],
        &[table, entry, target],
    );
    let index_const = dag.get_constant_with(u128::from(index), EVT::I64, true, false);
    let info = dag.get_node_multi(ISD::Machine(JUMP_TABLE_DEBUG_INFO), &[EVT::GLUE], &[chain, index_const]);
    Some(dag.get_node(ISD::BrInd, EVT::OTHER, &[info, SDValue { node: destination.node, res: 0 }]))
}

/// `LowerBRIND`: the `BRIND` of a jump table (`lower_br_jt`) and of an
/// `indirectbr` are selected as they are; pointer authentication is not ported.
pub fn lower_br_ind(
    _dag: &mut SelectionDAG,
    node: SDValue,
) -> Option<SDValue> {
    Some(node)
}
