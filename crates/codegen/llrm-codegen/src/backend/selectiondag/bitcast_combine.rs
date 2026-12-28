//! `visitBITCAST`'s load fold: `(conv (load x))` is `(load (conv*)x)`, so a
//! float argument read as its bits is one integer load, not `fld; fstp; mov`.
//! And `foldBitcastedFPLogic` (a port): a sign-bit `xor`/`and`/`or` of a
//! float's bits, cast back, is `fneg`/`fabs`/`fneg (fabs)` (`__negdf2` on wasm:
//! `f64.neg`, 7 B, not reinterpret, const, xor, reinterpret, 20 B).
//!
//! `foldBitcastedFPLogic` takes the operand only when it is a cast from the
//! result type: the pin's second way, the target's `isFNegFree`/`isFAbsFree`,
//! is false for every target it has here (x86, AArch64 and WebAssembly keep
//! the default).
//!
//! DEVIATE SD251: only casts of a plain load (no `freeze`, `AssertNoFPClass`
//! or range metadata); `isLoadBitCastBeneficial` is taken as true for scalars
//! and legal vectors (x86's `i1`-vector and mmx refusals are not ported).
//! Owner sdag-b.
//!
//! # See also
//! LLVM's `DAGCombiner::visitBITCAST`
//! ([pin](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L18314));
//! `foldBitcastedFPLogic`
//! ([L18247](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L18247)).

use super::dag::{MemBase, MemInfo, NodeData, SDValue};
use super::dag_combiner::{CombineHooks, CombineLevel, DagCombiner};
use super::fold::mask;
use super::isd::ISD;
use super::known_bits::scalar_bits;
use super::mvt::EVT;

impl<H: CombineHooks> DagCombiner<'_, H> {
    /// `visitBITCAST`'s "if the input is a BUILD_VECTOR with all constant
    /// elements, fold this now": before type legalization, or with both types
    /// integer, the lane type legal and operations not yet legal. Only when
    /// the `BUILD_VECTOR` has no other user.
    fn fold_constant_vector_bitcast(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let (vt, source) = (self.dag.value_type(node), self.dag.operand(node, 0));
        if !vt.is_vector() || self.dag.opcode(source) != ISD::BuildVector || !self.dag.has_one_use(source.node) {
            return None;
        }
        let legal_types = self.level >= CombineLevel::AfterLegalizeTypes;
        if legal_types {
            let lane_legal = self.tli.is_some_and(|tli| tli.types.is_type_legal(vt.element()));
            if self.legal_operations()
                || !vt.element().is_integer()
                || !self.dag.value_type(source).element().is_integer()
                || !lane_legal
            {
                return None;
            }
        }
        let little_endian = self.hooks.little_endian();
        self.dag.fold_constant_build_vector(source, vt.element(), little_endian)
    }

    pub(super) fn visit_bitcast(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        // "fold (conv (conv x)) -> (conv x)": a cast whose operand became a
        // cast after it was built.
        let source = self.dag.operand(node, 0);
        if self.dag.opcode(source) == ISD::BitCast {
            let (vt, inner) = (self.dag.value_type(node), self.dag.operand(source, 0));
            return Some(self.dag.get_node(ISD::BitCast, vt, &[inner]));
        }
        if let Some(logic) = self.fold_integer_logic_of_casts(node) {
            return Some(logic);
        }
        if let Some(fp) = self.fold_bitcasted_fp_logic(node) {
            return Some(fp);
        }
        if let Some(bits) = self.fold_bitcast_of_copysign(node) {
            return Some(bits);
        }
        let (vt, load) = (self.dag.value_type(node), self.dag.operand(node, 0));
        if let Some(folded) = self.fold_constant_vector_bitcast(node) {
            return Some(folded);
        }
        if self.dag.opcode(load) != ISD::Load || load.res != 0 {
            return None;
        }
        // The load's value, as `N0.hasOneUse()`: its chain is read by the next
        // memory operation and is no second use.
        // DEVIATE SD256: a shared load is read again as the integer when every
        // user of the cast is a call argument's store.
        let shared = !self.dag.has_one_use_of_value(load);
        if shared && !self.only_call_argument_stores(node) {
            return None;
        }
        let NodeData::Mem(info) = self.dag.node(load).data.clone() else { return None };
        if info.ext.is_some() || !matches!(vt, EVT::Simple(_)) {
            return None;
        }
        // "(LegalOperations || !LN0->isSimple()) && !isOperationLegal(LOAD,
        // VT)"
        let legal_operations = self.level >= CombineLevel::AfterLegalizeVectorOps;
        if (legal_operations || info.volatile) && !self.tli.is_some_and(|tli| tli.is_operation_legal(ISD::Load, vt)) {
            return None;
        }
        let (chain, ptr) = (self.dag.operand(load, 0), self.dag.operand(load, 1));
        let cast = MemInfo { mem_vt: vt, ..info };
        let new = self.dag.get_load(vt, chain, ptr, cast);
        // The new load keeps the old one's memory operand, `MOInvariant` too:
        // a constant-pool load stays one LICM may hoist.
        if self.dag.invariant_loads.contains(&load.node) {
            self.dag.invariant_loads.insert(new.node);
        }
        let old_chain = SDValue { node: load.node, res: 1 };
        if shared {
            // What was ordered after the float load is ordered after both
            // loads (`ReplaceAllUsesOfValueWith` of the old chain by a
            // `TokenFactor` that still reads it).
            let both = self.dag.get_token_factor(&[old_chain, SDValue { node: new.node, res: 1 }]);
            self.replace_value(old_chain, both);
            self.dag.update_node_operands(both.node, &[old_chain, SDValue { node: new.node, res: 1 }]);
        } else {
            self.replace_value(old_chain, SDValue { node: new.node, res: 1 });
        }
        Some(new)
    }

    /// Whether every user of `cast` stores it to a call's argument slot.
    fn only_call_argument_stores(
        &self,
        cast: SDValue,
    ) -> bool {
        let mut users = self.dag.users(cast).peekable();
        users.peek().is_some()
            && users.all(|user| {
                let user = SDValue { node: user, res: 0 };
                self.dag.opcode(user) == ISD::Store
                    && matches!(
                        self.dag.node(user).data,
                        NodeData::Mem(MemInfo { base: MemBase::CallArgument(_), .. })
                    )
            })
    }

    /// "fold (conv (logicop (conv x), (conv y))) -> (logicop x, y)", where the
    /// logic operation's own type is not legal: `i16` and `<16 x i1>`, the
    /// operation done in the integer.
    fn fold_integer_logic_of_casts(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let (vt, logic) = (self.dag.value_type(node), self.dag.operand(node, 0));
        let op = self.dag.opcode(logic);
        if !matches!(op, ISD::And | ISD::Or | ISD::Xor) || !vt.is_integer() || vt.is_vector() {
            return None;
        }
        let (lhs, rhs) = (self.dag.operand(logic, 0), self.dag.operand(logic, 1));
        if self.tli.is_some_and(|tli| tli.types.is_type_legal(self.dag.value_type(lhs))) {
            return None;
        }
        let free =
            |combiner: &Self, value: SDValue| {
                (combiner.dag.opcode(value) == ISD::BitCast
                    && combiner.dag.value_type(combiner.dag.operand(value, 0)) == vt)
                    || (combiner.dag.opcode(value) == ISD::BuildVector
                        && combiner.dag.has_one_use(value.node)
                        && combiner.dag.node(value).ops.iter().all(|&lane| {
                            combiner.dag.constant(lane).is_some() || combiner.dag.opcode(lane) == ISD::Undef
                        }))
            };
        if !free(self, lhs) || !free(self, rhs) {
            return None;
        }
        let lhs = self.dag.get_node(ISD::BitCast, vt, &[lhs]);
        let rhs = self.dag.get_node(ISD::BitCast, vt, &[rhs]);
        Some(self.dag.get_node(op, vt, &[lhs, rhs]))
    }

    /// `(bitcast (fcopysign cst, x))` is `(or (and (bitcast x), sign),
    /// (and cst, (not sign)))`. (The pin's `ppcf128` arm is not ported: no
    /// such type.)
    fn fold_bitcast_of_copysign(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(node);
        let copy = self.dag.operand(node, 0);
        if self.dag.opcode(copy) != ISD::FCopySign
            || !self.dag.has_one_use(copy.node)
            || !vt.is_integer()
            || vt.is_vector()
        {
            return None;
        }
        let (cst, x) = (self.dag.operand(copy, 0), self.dag.operand(copy, 1));
        if !matches!(self.dag.node(cst).data, NodeData::ConstFp { .. }) {
            return None;
        }
        let x_width = self.dag.value_type(x).size_in_bits();
        let x_int = EVT::integer(x_width);
        // `isTypeLegal`: every type is until the types are legalized.
        if self.level >= CombineLevel::AfterLegalizeTypes && !self.tli.is_some_and(|tli| tli.types.is_type_legal(x_int))
        {
            return None;
        }
        let mut x = self.dag.get_node(ISD::BitCast, x_int, &[x]);
        self.add_to_worklist(x.node);
        let width = vt.size_in_bits();
        if x_width < width {
            x = self.dag.get_node(ISD::SignExtend, vt, &[x]);
        } else if x_width > width {
            // The sign bit goes to the top before the truncation.
            let by = self.dag.get_constant(u128::from(x_width - width), x_int);
            x = self.dag.get_node(ISD::Srl, x_int, &[x, by]);
            self.add_to_worklist(x.node);
            x = self.dag.get_node(ISD::Truncate, vt, &[x]);
        }
        self.add_to_worklist(x.node);
        let sign = 1u128 << (width - 1);
        let sign_mask = self.dag.get_constant(sign, vt);
        let x = self.dag.get_node(ISD::And, vt, &[x, sign_mask]);
        self.add_to_worklist(x.node);
        let cst = self.dag.get_node(ISD::BitCast, vt, &[cst]);
        let keep = self.dag.get_constant(!sign & super::fold::mask(width), vt);
        let cst = self.dag.get_node(ISD::And, vt, &[cst, keep]);
        self.add_to_worklist(cst.node);
        Some(self.dag.get_node(ISD::Or, vt, &[x, cst]))
    }

    /// `foldBitcastedFPLogic`: `(bitcast fp (xor (bitcast int x) signmask))` is
    /// `(fneg x)`; `and` with the complement of the mask is `fabs`, `or` with
    /// the mask is `fneg (fabs x)`. The mask is a constant or a splat of one
    /// (undefined lanes allowed) in every lane.
    fn fold_bitcasted_fp_logic(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(node);
        let logic = self.dag.operand(node, 0);
        let width = scalar_bits(self.dag.value_type(logic));
        let scalar = if vt.is_vector() { vt.element() } else { vt };
        if !scalar.is_floating_point() || scalar_bits(vt) != width {
            return None;
        }
        let sign = 1u128 << (width - 1);
        let all = mask(width);
        let (fp_op, sign_mask) = match self.dag.opcode(logic) {
            ISD::And => (ISD::FAbs, all & !sign),
            ISD::Xor => (ISD::FNeg, sign),
            ISD::Or => (ISD::FAbs, sign),
            _ => return None,
        };
        let legal_operations = self.level >= CombineLevel::AfterLegalizeVectorOps;
        if legal_operations && !self.tli.is_some_and(|tli| tli.is_operation_legal(fp_op, vt)) {
            return None;
        }
        if self.const_or_splat_allow_undefs(self.dag.operand(logic, 1))? & all != sign_mask {
            return None;
        }
        let bits = self.dag.operand(logic, 0);
        if self.dag.opcode(bits) != ISD::BitCast || self.dag.value_type(self.dag.operand(bits, 0)) != vt {
            return None;
        }
        let fp = self.dag.get_node(fp_op, vt, &[self.dag.operand(bits, 0)]);
        Some(if self.dag.opcode(logic) == ISD::Or { self.dag.get_node(ISD::FNeg, vt, &[fp]) } else { fp })
    }

    /// `isConstOrConstSplat(Op, /*AllowUndefs=*/true)`: the constant, or the
    /// one value the defined lanes of a build vector hold.
    fn const_or_splat_allow_undefs(
        &self,
        value: SDValue,
    ) -> Option<u128> {
        if self.dag.opcode(value) != ISD::BuildVector {
            return self.dag.constant(value);
        }
        let mut found = None;
        for lane in (0..self.dag.node(value).ops.len()).map(|at| self.dag.operand(value, at)) {
            if self.dag.is_undef(lane) {
                continue;
            }
            let bits = self.dag.constant(lane)?;
            if found.is_some_and(|first| first != bits) {
                return None;
            }
            found = Some(bits);
        }
        found
    }
}
