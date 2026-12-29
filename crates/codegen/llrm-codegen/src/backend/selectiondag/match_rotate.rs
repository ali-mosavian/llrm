//! `MatchRotate`: an `or` of two shifts that make a rotate or a funnel shift.
//!
//! `(or (shl x, 4), (srl y, 28))` at 32 bits is `(fshl x, y, 4)`, one `shld`
//! where the two shifts and the `or` were six instructions with their
//! copies; with `x == y` it is `(rotl x, 4)`. Either half may be masked by a
//! constant `and`; the mask moves to the result.
//!
//! A rotate by a variable amount is `MatchRotatePosNeg`: the two amounts are
//! `y` and `size - y`, either direct or through an extension or truncation.
//!
//! A shift InstCombine merged into an `add`, `mul` or `udiv` is pulled out
//! again (`extractShiftForRotate`), and an `or` of two truncations is the
//! truncation of the rotate of what they truncate.
//!
//! DEVIATE SD321 (owner x86, exit 2027-01-31): not translated: the disguised
//! rotate of a target without funnel shifts. `matchRotateSub` sees through
//! an `and` with the low-bits mask only, where the pin's
//! `SimplifyMultipleUseDemandedBits` sees through any operation that leaves
//! those bits alone.
//!
//! # See also
//! LLVM's `DAGCombiner::MatchRotate`
//! ([L9464](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L9464)).

use super::dag::SDValue;
use super::dag_combiner::{CombineHooks, DagCombiner};
use super::isd::ISD;
use super::mvt::EVT;

/// `stripConstantMask` and `matchRotateHalf`: the shift under an optional
/// `and` with a constant, and that mask.
fn rotate_half<H: CombineHooks>(
    combiner: &DagCombiner<'_, H>,
    op: SDValue,
) -> Option<(SDValue, Option<SDValue>)> {
    let (inner, mask) = match combiner.dag.opcode(op) {
        ISD::And if combiner.dag.constant(combiner.dag.operand(op, 1)).is_some() => {
            (combiner.dag.operand(op, 0), Some(combiner.dag.operand(op, 1)))
        }
        _ => (op, None),
    };
    matches!(combiner.dag.opcode(inner), ISD::Shl | ISD::Srl).then_some((inner, mask))
}

/// `stripConstantMask`: the operand under an `and` with a constant, and that
/// constant.
fn strip_constant_mask<H: CombineHooks>(
    combiner: &DagCombiner<'_, H>,
    op: SDValue,
) -> (SDValue, Option<SDValue>) {
    if combiner.dag.opcode(op) == ISD::And && combiner.dag.constant(combiner.dag.operand(op, 1)).is_some() {
        (combiner.dag.operand(op, 0), Some(combiner.dag.operand(op, 1)))
    } else {
        (op, None)
    }
}

impl<H: CombineHooks> DagCombiner<'_, H> {
    /// `extractShiftForRotate`
    /// ([L9137](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L9137)):
    /// the shift that completes a rotate with `opp_shift`, when `extract_from`
    /// (under an optional constant mask, returned) hides it in an `add`, a
    /// `mul` or `udiv` by a constant, or a shift by an amount that adds up.
    fn extract_shift_for_rotate(
        &mut self,
        opp_shift: SDValue,
        extract_from: SDValue,
    ) -> Option<(SDValue, Option<SDValue>)> {
        let opp_opcode = self.dag.opcode(opp_shift);
        if !matches!(opp_opcode, ISD::Shl | ISD::Srl) {
            return None;
        }
        let (extract_from, mask) = strip_constant_mask(self, extract_from);
        let opp_lhs = self.dag.operand(opp_shift, 0);
        let shifted_vt = self.dag.value_type(opp_lhs);
        let width = shifted_vt.size_in_bits();
        let opp_cst = self.dag.constant(self.dag.operand(opp_shift, 1));
        let extract_opcode = self.dag.opcode(extract_from);
        // (add v v) -> (shl v 1)
        if opp_opcode == ISD::Srl
            && extract_opcode == ISD::Add
            && self.dag.operand(extract_from, 0) == self.dag.operand(extract_from, 1)
            && self.dag.operand(extract_from, 0) == opp_lhs
            && opp_cst == Some(u128::from(width) - 1)
        {
            let one = self.dag.get_constant(1, self.dag.value_type(self.dag.operand(opp_shift, 1)));
            return Some((self.dag.get_node(ISD::Shl, shifted_vt, &[opp_lhs, one]), mask));
        }
        // The needed shift, or the `mul`/`udiv` it can be extracted from.
        let (needed, arithmetic) = match opp_opcode {
            ISD::Srl => (ISD::Shl, ISD::Mul),
            _ => (ISD::Srl, ISD::UDiv),
        };
        let is_mul_or_div = extract_opcode == arithmetic;
        if !is_mul_or_div && extract_opcode != needed {
            return None;
        }
        if self.dag.opcode(opp_lhs) != extract_opcode
            || self.dag.operand(opp_lhs, 0) != self.dag.operand(extract_from, 0)
            || shifted_vt != self.dag.value_type(extract_from)
        {
            return None;
        }
        let opp_lhs_cst = self.dag.constant(self.dag.operand(opp_lhs, 1))?;
        let extract_cst = self.dag.constant(self.dag.operand(extract_from, 1))?;
        let opp_cst = opp_cst?;
        if opp_cst == 0 || opp_lhs_cst == 0 || extract_cst == 0 || opp_cst > u128::from(width) {
            return None;
        }
        let needed_amount = u128::from(width) - opp_cst;
        // `zeroExtendToMatch`: the amounts compare at the wider of their types.
        let bits = self
            .dag
            .value_type(self.dag.operand(extract_from, 1))
            .size_in_bits()
            .max(self.dag.value_type(self.dag.operand(opp_lhs, 1)).size_in_bits());
        if is_mul_or_div {
            // c2 / (1 << (bitwidth - c1)) == c0, with no remainder.
            let divisor = 1u128.checked_shl(needed_amount as u32)?;
            if extract_cst % divisor != 0 || extract_cst / divisor != opp_lhs_cst {
                return None;
            }
        } else if opp_lhs_cst != extract_cst.wrapping_sub(needed_amount) & super::fold::mask(bits) {
            // c2 - (bitwidth - c1) == c0
            return None;
        }
        let amount_vt = self.dag.value_type(self.dag.operand(opp_shift, 1));
        let amount = self.dag.get_constant(needed_amount, amount_vt);
        let result_vt = self.dag.value_type(extract_from);
        Some((self.dag.get_node(needed, result_vt, &[opp_lhs, amount]), mask))
    }

    /// `hasOperation(op, vt)`: once operations are legalized only a legal one
    /// counts, a custom one is not lowered again.
    fn has_operation(
        &self,
        op: ISD,
        vt: EVT,
    ) -> bool {
        if self.legal_operations() { self.fp_op_legal(op, vt) } else { self.fp_op_legal_or_custom(op, vt) }
    }

    /// `MatchRotate(LHS, RHS)` for constant shift amounts.
    pub(super) fn match_rotate(
        &mut self,
        lhs: SDValue,
        rhs: SDValue,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(lhs);
        let bits = u128::from(vt.size_in_bits());
        let (has_rotl, has_rotr) = (self.has_operation(ISD::Rotl, vt), self.has_operation(ISD::Rotr, vt));
        let (has_fshl, has_fshr) = (self.has_operation(ISD::FShl, vt), self.has_operation(ISD::FShr, vt));
        if self.legal_operations() && !has_rotl && !has_rotr && !has_fshl && !has_fshr {
            return None;
        }
        // A truncated rotate: `(or (trunc a), (trunc b))` of one type.
        if self.dag.opcode(lhs) == ISD::Truncate
            && self.dag.opcode(rhs) == ISD::Truncate
            && self.dag.value_type(self.dag.operand(lhs, 0)) == self.dag.value_type(self.dag.operand(rhs, 0))
        {
            let (wide_lhs, wide_rhs) = (self.dag.operand(lhs, 0), self.dag.operand(rhs, 0));
            if let Some(rotated) = self.match_rotate(wide_lhs, wide_rhs) {
                return Some(self.dag.get_node(ISD::Truncate, vt, &[rotated]));
            }
        }
        let mut left_half = rotate_half(self, lhs);
        let mut right_half = rotate_half(self, rhs);
        if left_half.is_none() && right_half.is_none() {
            return None;
        }
        // InstCombine may have merged a constant shift into an `add`, `mul` or
        // `udiv` on one side: extract the needed shift from it.
        if let Some((shift, _)) = left_half {
            if let Some(extracted) = self.extract_shift_for_rotate(shift, rhs) {
                right_half = Some(extracted);
            }
        }
        if let Some((shift, _)) = right_half {
            if let Some(extracted) = self.extract_shift_for_rotate(shift, lhs) {
                left_half = Some(extracted);
            }
        }
        let ((mut left, mut left_mask), (mut right, mut right_mask)) = (left_half?, right_half?);
        if self.dag.opcode(left) == self.dag.opcode(right) {
            return None;
        }
        // Canonicalize the `shl` to the left.
        if self.dag.opcode(right) == ISD::Shl {
            std::mem::swap(&mut left, &mut right);
            std::mem::swap(&mut left_mask, &mut right_mask);
        }
        let (left_arg, left_amount) = (self.dag.operand(left, 0), self.dag.operand(left, 1));
        let (right_arg, right_amount) = (self.dag.operand(right, 0), self.dag.operand(right, 1));
        let is_rotate = left_arg == right_arg;
        let (Some(c1), Some(c2)) = (self.dag.constant(left_amount), self.dag.constant(right_amount)) else {
            let masked = left_mask.is_some() || right_mask.is_some();
            return self.match_variable_rotate(left_arg, right_arg, left_amount, right_amount, masked).or_else(|| {
                self.match_variable_funnel(left_arg, right_arg, left_amount, right_amount, masked, (has_fshl, has_fshr))
            });
        };
        if c1 + c2 != bits {
            return None;
        }
        if !is_rotate && !(has_fshl || has_fshr) {
            return None;
        }
        let result = if is_rotate && (has_rotl || has_rotr || !(has_fshl || has_fshr)) {
            let use_rotl = !self.legal_operations() || has_rotl;
            let amount = if use_rotl { left_amount } else { right_amount };
            self.dag.get_node(if use_rotl { ISD::Rotl } else { ISD::Rotr }, vt, &[left_arg, amount])
        } else {
            let use_fshl = !self.legal_operations() || has_fshl;
            let amount = if use_fshl { left_amount } else { right_amount };
            self.dag.get_node(if use_fshl { ISD::FShl } else { ISD::FShr }, vt, &[left_arg, right_arg, amount])
        };
        if left_mask.is_none() && right_mask.is_none() {
            return Some(result);
        }
        // `ApplyMasks`: an `and` of either shifted operand applies to the
        // result.
        let all_ones = self.dag.get_constant(super::fold::mask(vt.size_in_bits()), vt);
        let mut mask = all_ones;
        if let Some(left_mask) = left_mask {
            let right_bits = self.dag.get_node(ISD::Srl, vt, &[all_ones, right_amount]);
            let either = self.dag.get_node(ISD::Or, vt, &[left_mask, right_bits]);
            mask = self.dag.get_node(ISD::And, vt, &[mask, either]);
        }
        if let Some(right_mask) = right_mask {
            let left_bits = self.dag.get_node(ISD::Shl, vt, &[all_ones, left_amount]);
            let either = self.dag.get_node(ISD::Or, vt, &[right_mask, left_bits]);
            mask = self.dag.get_node(ISD::And, vt, &[mask, either]);
        }
        Some(self.dag.get_node(ISD::And, vt, &[result, mask]))
    }
}

impl<H: CombineHooks> DagCombiner<'_, H> {
    /// `MatchRotate` past the constant amounts: `MatchRotatePosNeg` for the
    /// rotate of one value by `y` and `size - y`.
    fn match_variable_rotate(
        &mut self,
        left_arg: SDValue,
        right_arg: SDValue,
        left_amount: SDValue,
        right_amount: SDValue,
        masked: bool,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(left_arg);
        if left_arg != right_arg || masked || !vt.is_integer() {
            return None;
        }
        let (has_rotl, has_rotr) = (self.has_operation(ISD::Rotl, vt), self.has_operation(ISD::Rotr, vt));
        if !has_rotl && !has_rotr {
            return None;
        }
        // an amount that is extended or truncated on both sides is compared
        // before the conversion
        let converts = |combiner: &Self, amount: SDValue| {
            matches!(
                combiner.dag.opcode(amount),
                ISD::SignExtend | ISD::ZeroExtend | ISD::AnyExtend | ISD::Truncate
            )
        };
        let (left_inner, right_inner) = if converts(self, left_amount) && converts(self, right_amount) {
            (self.dag.operand(left_amount, 0), self.dag.operand(right_amount, 0))
        } else {
            (left_amount, right_amount)
        };
        let elt = vt.size_in_bits();
        if self.match_rotate_sub(left_inner, right_inner, elt, true) {
            let (op, amount) = if has_rotl { (ISD::Rotl, left_amount) } else { (ISD::Rotr, right_amount) };
            return Some(self.dag.get_node(op, vt, &[left_arg, amount]));
        }
        if self.match_rotate_sub(right_inner, left_inner, elt, true) {
            let (op, amount) = if has_rotr { (ISD::Rotr, right_amount) } else { (ISD::Rotl, left_amount) };
            return Some(self.dag.get_node(op, vt, &[left_arg, amount]));
        }
        None
    }

    /// `MatchFunnelPosNeg` for both directions: `(or (shl x0, y), (srl x1,
    /// 32 - y))` is `(fshl x0, x1, y)`, and the shift-and-xor spelling
    /// `(or (shl x0, y), (srl (srl x1, 1), (xor y, 31)))` that the expansion
    /// of a wide shift makes is the same funnel shift.
    /// <https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L9403>
    fn match_variable_funnel(
        &mut self,
        n0: SDValue,
        n1: SDValue,
        left_amount: SDValue,
        right_amount: SDValue,
        masked: bool,
        (has_fshl, has_fshr): (bool, bool),
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(n0);
        if masked || !vt.is_integer() || !(has_fshl || has_fshr) {
            return None;
        }
        // an amount that is extended or truncated on both sides is compared
        // before the conversion
        let converts = |combiner: &Self, amount: SDValue| {
            matches!(
                combiner.dag.opcode(amount),
                ISD::SignExtend | ISD::ZeroExtend | ISD::AnyExtend | ISD::Truncate
            )
        };
        let (left_inner, right_inner) = if converts(self, left_amount) && converts(self, right_amount) {
            (self.dag.operand(left_amount, 0), self.dag.operand(right_amount, 0))
        } else {
            (left_amount, right_amount)
        };
        let elt = vt.size_in_bits();
        let is_rotate = n0 == n1;
        // TryL: the left shift is the positive one
        if self.match_rotate_sub(left_inner, right_inner, elt, is_rotate) {
            let (op, amount) = if has_fshl { (ISD::FShl, left_amount) } else { (ISD::FShr, right_amount) };
            return Some(self.dag.get_node(op, vt, &[n0, n1, amount]));
        }
        if elt.is_power_of_two() {
            let last = u128::from(elt - 1);
            // (or (shl x0, y), (srl (srl x1, 1), (xor y, 31))) -> (fshl x0, x1,
            // y)
            if let Some(x) = self.shifted_by_one_or_folded(n1, ISD::Srl)
                && self.is_xor_with(right_inner, left_inner, last)
                && self.fp_op_legal_or_custom(ISD::FShl, vt)
            {
                return Some(self.dag.get_node(ISD::FShl, vt, &[n0, x, left_amount]));
            }
            // (or (shl (shl x0, 1), (xor y, 31)), (srl x1, y)) -> (fshr x0, x1,
            // y) (or (shl (add x0, x0), (xor y, 31)), (srl x1, y))
            // -> (fshr x0, x1, y)
            if let Some(x) = self.shifted_by_one_or_folded(n0, ISD::Shl).or_else(|| self.doubled(n0))
                && self.is_xor_with(left_inner, right_inner, last)
                && self.fp_op_legal_or_custom(ISD::FShr, vt)
            {
                return Some(self.dag.get_node(ISD::FShr, vt, &[x, n1, right_amount]));
            }
        }
        // TryR: the right shift is the positive one
        if self.match_rotate_sub(right_inner, left_inner, elt, is_rotate) {
            let (op, amount) = if has_fshr { (ISD::FShr, right_amount) } else { (ISD::FShl, left_amount) };
            return Some(self.dag.get_node(op, vt, &[n0, n1, amount]));
        }
        None
    }

    /// `m_c_BinOp(op, m_Value(X), m_One())`: the operand of `op` shifting by
    /// one.
    fn shifted_by_one(
        &self,
        value: SDValue,
        op: ISD,
    ) -> Option<SDValue> {
        (self.dag.opcode(value) == op && self.dag.constant(self.dag.operand(value, 1)) == Some(1))
            .then(|| self.dag.operand(value, 0))
    }

    /// [`Self::shifted_by_one`], or a constant the shift by one was folded
    /// into.
    ///
    /// DEVIATE SD242: the pin matches the unfolded shape only, so a constant
    /// `x1` loses the `shld`. A folded `srl` is `x1 >> 1` for an `x1` whose
    /// low bit never reaches the result (the shift by `xor y, w-1` leaves
    /// at most `w-1` bits of it); a folded `shl` likewise. That bit is
    /// free, so the constant is the one the DAG already holds, shared with its
    /// other users.
    fn shifted_by_one_or_folded(
        &mut self,
        value: SDValue,
        op: ISD,
    ) -> Option<SDValue> {
        if let Some(x) = self.shifted_by_one(value, op) {
            return Some(x);
        }
        let vt = self.dag.value_type(value);
        let bits = vt.size_in_bits();
        let folded = self.dag.constant(value)?;
        // the bit the fold dropped is free: take the constant another user
        // already holds
        let candidates = match op {
            ISD::Srl if folded >> (bits - 1) == 0 => [folded << 1, folded << 1 | 1],
            ISD::Shl if folded & 1 == 0 => [folded >> 1, folded >> 1 | 1 << (bits - 1)],
            _ => return None,
        };
        let unfolded =
            candidates.into_iter().find(|&c| self.dag.find_constant(c, vt).is_some()).unwrap_or(candidates[0]);
        Some(self.dag.get_constant(unfolded, vt))
    }

    /// `m_Add(m_Value(X), m_Deferred(X))`.
    fn doubled(
        &self,
        value: SDValue,
    ) -> Option<SDValue> {
        (self.dag.opcode(value) == ISD::Add && self.dag.operand(value, 0) == self.dag.operand(value, 1))
            .then(|| self.dag.operand(value, 0))
    }

    /// `m_Xor(m_Specific(other), m_SpecificInt(constant))`.
    fn is_xor_with(
        &self,
        value: SDValue,
        other: SDValue,
        constant: u128,
    ) -> bool {
        if self.dag.opcode(value) != ISD::Xor {
            return false;
        }
        let (a, b) = (self.dag.operand(value, 0), self.dag.operand(value, 1));
        (a == other && self.dag.constant(b) == Some(constant)) || (b == other && self.dag.constant(a) == Some(constant))
    }

    /// `matchRotateSub` for a rotate: whether `neg == size - pos` wherever
    /// both are in range, so `(or (shift1 x, neg), (shift2 x, pos))` is a
    /// rotate.
    fn match_rotate_sub(
        &self,
        pos: SDValue,
        neg: SDValue,
        elt: u32,
        is_rotate: bool,
    ) -> bool {
        // [A] for a power of two: only the low bits of the amount count, so
        // an `and` that keeps them is looked through on both sides; a funnel
        // shift reads its whole amount, no mask is looked through
        let (mut pos, mut neg) = (pos, neg);
        let mut mask_lo_bits = 0;
        if is_rotate && elt.is_power_of_two() {
            let bits = elt.trailing_zeros();
            if self.dag.value_type(neg).size_in_bits() >= bits {
                let inner = self.strip_and_keeping(neg, bits);
                if inner != neg {
                    neg = inner;
                    mask_lo_bits = bits;
                }
            }
        }
        if self.dag.opcode(neg) != ISD::Sub {
            return false;
        }
        let Some(neg_c) = self.dag.constant(self.dag.operand(neg, 0)) else { return false };
        let neg_op1 = self.dag.operand(neg, 1);
        if mask_lo_bits != 0 && self.dag.value_type(pos).size_in_bits() >= mask_lo_bits {
            pos = self.strip_and_keeping(pos, mask_lo_bits);
        }
        let width_bits = self.dag.value_type(neg).size_in_bits();
        let wrap = |value: u128| if width_bits >= 128 { value } else { value & ((1u128 << width_bits) - 1) };
        let truncated_pos = self.dag.opcode(neg_op1) == ISD::Truncate && pos == self.dag.operand(neg_op1, 0);
        let width = if pos == neg_op1 || truncated_pos {
            wrap(neg_c)
        } else if self.dag.opcode(pos) == ISD::Add && self.dag.operand(pos, 0) == neg_op1 {
            match self.dag.constant(self.dag.operand(pos, 1)) {
                Some(pos_c) => wrap(pos_c.wrapping_add(neg_c)),
                None => return false,
            }
        } else {
            return false;
        };
        if mask_lo_bits != 0 {
            return width & ((1u128 << mask_lo_bits) - 1) == 0;
        }
        width == wrap(u128::from(elt))
    }

    /// The operand of an `and` whose constant mask keeps the low `bits` bits,
    /// else `value`: the part of `SimplifyMultipleUseDemandedBits` this needs.
    fn strip_and_keeping(
        &self,
        value: SDValue,
        bits: u32,
    ) -> SDValue {
        if self.dag.opcode(value) == ISD::And
            && let Some(mask) = self.dag.constant(self.dag.operand(value, 1))
            && mask & ((1u128 << bits) - 1) == (1u128 << bits) - 1
        {
            return self.dag.operand(value, 0);
        }
        value
    }
}
