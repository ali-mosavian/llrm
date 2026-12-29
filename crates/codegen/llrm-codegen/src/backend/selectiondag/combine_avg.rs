//! The average of two values, `avgfloor[su]` and `avgceil[su]`, formed from a
//! shift of a sum by one.
//!
//! - [`DagCombiner::fold_shift_to_avg`]: `foldShiftToAvg`, `srl (add nuw x, y),
//!   1` is `avgflooru x, y` (`sra` and `nsw`: `avgfloors`) where the target has
//!   the node at the shift's own type.
//! - [`DagCombiner::combine_shift_to_avg`]: `combineShiftToAVG`, run by
//!   `SimplifyDemandedBits`: `srl (add (zext a), (zext b)), 1` is `zext
//!   (avgflooru a, b)` at the narrowest type the known bits allow, and the sum
//!   plus one is the `avgceil` forms.
//! - [`DagCombiner::visit_avg`]: `visitAVG`, the folds of the node itself.
//!
//! # See also
//! LLVM's `DAGCombiner::foldShiftToAvg`
//! ([pin](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L12872))
//! and `combineShiftToAVG`
//! ([pin](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/TargetLowering.cpp#L1054)).

use super::dag::{SDNodeFlags, SDValue};
use super::dag_combiner::{CombineHooks, CombineLevel, DagCombiner};
use super::fold::mask;
use super::isd::ISD;
use super::known_bits::{
    KnownBits, known_bits, masked_value_is_zero, num_sign_bits, scalar_bits, will_not_overflow_add,
};
use super::mvt::EVT;
use super::poison::is_known_never_zero;

/// `KnownBits::countMinLeadingZeros`.
fn leading_zeros(known: &KnownBits) -> u32 {
    (!known.zero & mask(known.width)).leading_zeros() - (128 - known.width)
}

impl<H: CombineHooks> DagCombiner<'_, H> {
    /// `foldShiftToAvg`.
    pub(super) fn fold_shift_to_avg(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let op = self.dag.opcode(node);
        if !matches!(op, ISD::Sra | ISD::Srl) || self.dag.constant(self.dag.operand(node, 1)) != Some(1) {
            return None;
        }
        let sum = self.dag.operand(node, 0);
        let unsigned = op == ISD::Srl;
        let wrap = if unsigned { SDNodeFlags::NO_UNSIGNED_WRAP } else { SDNodeFlags::NO_SIGNED_WRAP };
        if self.dag.opcode(sum) != ISD::Add || !self.dag.node(sum).flags.has(wrap) {
            return None;
        }
        let vt = self.dag.value_type(node);
        let floor = if unsigned { ISD::AvgFloorU } else { ISD::AvgFloorS };
        if !self.has_avg_operation(floor, vt) {
            return None;
        }
        let (a, b) = (self.dag.operand(sum, 0), self.dag.operand(sum, 1));
        Some(self.dag.get_node(floor, vt, &[a, b]))
    }

    /// `hasOperation`: once operations are legalized only a legal one counts.
    fn has_avg_operation(
        &self,
        op: ISD,
        vt: EVT,
    ) -> bool {
        if self.legal_operations() { self.fp_op_legal(op, vt) } else { self.fp_op_legal_or_custom(op, vt) }
    }

    /// `MatchOperands`: `add_node` is an `add (x, y)` and `other` the sum's
    /// other operand; one of the two being 1 makes it the `avgceil` form
    /// `(x, y)` (the sum plus one) and `other`.
    fn match_avg_ceil(
        &self,
        add_node: SDValue,
        other: SDValue,
    ) -> Option<(SDValue, SDValue, SDValue)> {
        if self.dag.opcode(add_node) != ISD::Add {
            return None;
        }
        let (x, y) = (self.dag.operand(add_node, 0), self.dag.operand(add_node, 1));
        if self.dag.constant(y) == Some(1) {
            return Some((x, other, add_node));
        }
        if self.dag.constant(other) == Some(1) {
            return Some((x, y, add_node));
        }
        None
    }

    /// `combineShiftToAVG` for the right shift `op` with `demanded` bits read.
    pub(super) fn combine_shift_to_avg(
        &mut self,
        op: SDValue,
        demanded: u128,
    ) -> Option<SDValue> {
        let shift = self.dag.opcode(op);
        if self.dag.constant(self.dag.operand(op, 1)) != Some(1) {
            return None;
        }
        let sum = self.dag.operand(op, 0);
        if self.dag.opcode(sum) != ISD::Add {
            return None;
        }
        let (mut a, mut b) = (self.dag.operand(sum, 0), self.dag.operand(sum, 1));
        let mut add2 = None;
        let mut ceil = false;
        if let Some((x, y, inner)) = self.match_avg_ceil(a, b).or_else(|| self.match_avg_ceil(b, a)) {
            (a, b, add2, ceil) = (x, y, Some(inner), true);
        }
        let vt = self.dag.value_type(op);
        let width = vt.size_in_bits();
        let signs = num_sign_bits(self.dag, a).min(num_sign_bits(self.dag, b)) - 1;
        let zeros = leading_zeros(&known_bits(self.dag, a)).min(leading_zeros(&known_bits(self.dag, b)));
        let (signed, known) = match shift {
            ISD::Sra if zeros >= 2 && signs < zeros => (false, zeros),
            ISD::Sra if signs >= 1 => (true, signs),
            ISD::Srl if zeros >= 1 && signs < zeros => (false, zeros),
            ISD::Srl if signs >= 1 && demanded & (1u128 << (width - 1)) == 0 => (true, signs),
            _ => return None,
        };
        let avg = match (ceil, signed) {
            (true, true) => ISD::AvgCeilS,
            (true, false) => ISD::AvgCeilU,
            (false, true) => ISD::AvgFloorS,
            (false, false) => ISD::AvgFloorU,
        };
        // The narrowest power-of-two type, no narrower than a byte.
        let mut narrow = EVT::integer((width - known).max(8).next_power_of_two());
        if narrow.size_in_bits() > width {
            return None;
        }
        let legal_types = self.level >= CombineLevel::AfterLegalizeTypes;
        let tli = self.tli?;
        if legal_types && !tli.is_operation_legal(avg, narrow) {
            // "If we could not transform, and (both) adds are nuw/nsw, we can
            // use the larger type size."
            let fits =
                |add| will_not_overflow_add(self.dag, signed, self.dag.operand(add, 0), self.dag.operand(add, 1));
            if self.legal_operations() && !tli.is_operation_legal(avg, vt) {
                return None;
            }
            if fits(sum) && add2.is_none_or(fits) {
                narrow = vt;
            } else {
                return None;
            }
        }
        // "Don't create a AVGFLOOR node with a scalar constant unless its legal
        // as this is likely to stop other folds."
        let constant = !ceil && (self.dag.constant(a).is_some() || self.dag.constant(b).is_some());
        if !tli.is_operation_legal(avg, narrow) && (constant || !self.hooks.averages_by_bits(avg, narrow)) {
            return None;
        }
        let (x, y) = if signed {
            (self.dag.get_sext_or_trunc(a, narrow), self.dag.get_sext_or_trunc(b, narrow))
        } else {
            (self.dag.get_zext_or_trunc(a, narrow), self.dag.get_zext_or_trunc(b, narrow))
        };
        let result = self.dag.get_node(avg, narrow, &[x, y]);
        Some(if signed { self.dag.get_sext_or_trunc(result, vt) } else { self.dag.get_zext_or_trunc(result, vt) })
    }

    /// `visitAVG`.
    pub(super) fn visit_avg(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let op = self.dag.opcode(node);
        let (n0, n1) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
        let vt = self.dag.value_type(node);
        let signed = matches!(op, ISD::AvgFloorS | ISD::AvgCeilS);
        let floor = matches!(op, ISD::AvgFloorS | ISD::AvgFloorU);
        // canonicalize constant to RHS.
        if self.dag.constant(n0).is_some() && self.dag.constant(n1).is_none() {
            return Some(self.dag.get_node(op, vt, &[n1, n0]));
        }
        // fold (avg x, undef) -> x
        if self.dag.is_undef(n0) {
            return Some(n1);
        }
        if self.dag.is_undef(n1) {
            return Some(n0);
        }
        // fold (avg x, x) --> x
        if n0 == n1 && self.level >= CombineLevel::AfterLegalizeTypes {
            return Some(n0);
        }
        // fold (avgfloor x, 0) -> x >> 1
        if floor && self.dag.constant(n1) == Some(0) {
            let one = self.dag.get_constant(1, EVT::I8);
            return Some(self.dag.get_node(if signed { ISD::Sra } else { ISD::Srl }, vt, &[n0, one]));
        }
        // fold avgu(zext(x), zext(y)) -> zext(avgu(x, y))
        // fold avgs(sext(x), sext(y)) -> sext(avgs(x, y))
        let extend = if signed { ISD::SignExtend } else { ISD::ZeroExtend };
        if self.dag.opcode(n0) == extend && self.dag.opcode(n1) == extend {
            let (x, y) = (self.dag.operand(n0, 0), self.dag.operand(n1, 0));
            let narrow = self.dag.value_type(x);
            if narrow == self.dag.value_type(y) && self.has_avg_operation(op, narrow) {
                let average = self.dag.get_node(op, narrow, &[x, y]);
                return Some(self.dag.get_node(extend, vt, &[average]));
            }
        }
        // Fold avgflooru(x,y) -> avgceilu(x,y-1) iff y != 0
        // Fold avgflooru(x,y) -> avgceilu(x-1,y) iff x != 0
        // Check if avgflooru isn't legal/custom but avgceilu is.
        if op == ISD::AvgFloorU
            && !self.has_avg_operation(ISD::AvgFloorU, vt)
            && (!self.legal_operations() || self.has_avg_operation(ISD::AvgCeilU, vt))
        {
            for (other, positive) in [(n0, n1), (n1, n0)] {
                if is_known_never_zero(self.dag, positive) {
                    let ones = self.dag.get_all_ones_constant(vt);
                    let less = self.dag.get_node(ISD::Add, vt, &[positive, ones]);
                    return Some(self.dag.get_node(ISD::AvgCeilU, vt, &[other, less]));
                }
            }
        }
        // Fold avgfloor((add nw x,y), 1) -> avgceil(x,y)
        // Fold avgfloor((add nw x,1), y) -> avgceil(x,y)
        let ceil = if signed { ISD::AvgCeilS } else { ISD::AvgCeilU };
        if floor && self.has_avg_operation(ceil, vt) {
            let wrap = if signed { SDNodeFlags::NO_SIGNED_WRAP } else { SDNodeFlags::NO_UNSIGNED_WRAP };
            if let Some((x, y, add)) = self.match_avg_ceil(n0, n1).or_else(|| self.match_avg_ceil(n1, n0))
                && self.dag.node(add).flags.has(wrap)
            {
                return Some(self.dag.get_node(ceil, vt, &[x, y]));
            }
        }
        // Fold avgfloors(x,y) -> avgflooru(x,y) if both x and y are
        // non-negative
        if op == ISD::AvgFloorS && self.has_avg_operation(ISD::AvgFloorU, vt) {
            let sign = 1u128 << (scalar_bits(vt) - 1);
            if masked_value_is_zero(self.dag, n0, sign) && masked_value_is_zero(self.dag, n1, sign) {
                return Some(self.dag.get_node(ISD::AvgFloorU, vt, &[n0, n1]));
            }
        }
        None
    }
}
