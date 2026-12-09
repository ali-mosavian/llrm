//! `visitINSERT_VECTOR_ELT`
//! ([DAGCombiner.cpp#L25349](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L25349)):
//! an insert past the end is poison, an insert of poison is the vector, and a
//! chain of inserts into undef, a `BUILD_VECTOR` or a `SCALAR_TO_VECTOR` is a
//! `BUILD_VECTOR`.
//!
//! # How it works
//! The chain is walked up from the insert while each link has one user and a
//! constant index; the elements found fill a list of lanes, the first one
//! seen for a lane winning (it is the latest insert). The walk ends at undef
//! (the lanes left over are undefined), a `BUILD_VECTOR` or `SCALAR_TO_VECTOR`
//! (they supply the rest), and every lane is then widened to the widest
//! element (`getAnyExtOrTrunc`).
//!
//! DEVIATE VEC2: `mergeInsertEltWithShuffle`, `combineInsertEltToShuffle`,
//! `combineInsertEltToLoad`, the `VECTOR_SHUFFLE` and `FREEZE(UNDEF)` links of
//! the chain, the and/or-mask form, the variable-index forms and the
//! one-element vector are not made. Exit: the vector shuffle combines.
//!
//! `visitVECTOR_SHUFFLE`
//! ([DAGCombiner.cpp#L29412](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L29412)):
//! the canonical forms (a shuffle of undefs, of one vector twice, of an undef
//! first operand, with references to an undef second operand) and a splat of
//! a `SCALAR_TO_VECTOR` or of an `INSERT_VECTOR_ELT` into the lane is a
//! `BUILD_VECTOR` of the scalar. DEVIATE VEC7-SHUFFLE arm64 2026-12-31 (closes
//! when ours is at or under the pin at Os bytes and O3 instrs: class row CLASS-
//! ): the commuted undef first operand, `replaceShuffleOfInsert`,
//! `combineShuffleOfSplatVal`, `formSplatFromShuffles`, the splat of a binary
//! operation, of a bitcast, and the rest of the function are not translated.
//!
//! `visitTRUNCATE`'s extract fold and `visitBUILD_VECTOR`'s
//! `reduceBuildVecToShuffle`
//! ([DAGCombiner.cpp#L24928](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/DAGCombiner.cpp#L24928)):
//! after type legalization a vector the legalizer built lane by lane
//! (`trunc (extract x, i)`) is one narrow extract of a bitcast of `x`, and a
//! `BUILD_VECTOR` of constant-index extracts is a shuffle of the vectors they
//! read. The shuffle then lowers as a whole (x86: `packuswb`) where the lanes
//! alone went through the stack.
//!
//! DEVIATE VEC-BV (owner x86-m64, exit 2026-12-31): of `visitBUILD_VECTOR`
//! only the shuffle is made (not the splat-to-concat, extract-subvector,
//! extend and truncate-to-bitcast forms), and of `reduceBuildVecToShuffle`
//! neither `reduceBuildVecToShuffleWithZero` nor the inputs of a type other
//! than the result's (`createBuildVecShuffle`'s concat, extract and insert
//! subvector forms): such a `BUILD_VECTOR` stays one.
//!
//! # Used by
//! `DagCombiner::visit`.

use super::dag::SDValue;
use super::dag_combiner::{CombineHooks, CombineLevel, DagCombiner};
use super::isd::ISD;
use super::mvt::EVT;

impl<H: CombineHooks> DagCombiner<'_, H> {
    pub(super) fn visit_insert_vector_elt(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let (in_vec, in_val, elt_no) =
            (self.dag.operand(node, 0), self.dag.operand(node, 1), self.dag.operand(node, 2));
        let vt = self.dag.value_type(node);
        let lanes = vt.lanes() as usize;
        let index = self.dag.constant(elt_no);
        // "Insert into out-of-bounds element is poison."
        if index.is_some_and(|at| at >= lanes as u128) {
            return Some(self.dag.get_poison(vt));
        }
        // "Remove insert of UNDEF/POISON elements."
        if self.dag.is_undef(in_val) {
            return (self.dag.opcode(in_val) == ISD::Poison || self.dag.opcode(in_vec) == ISD::Undef).then_some(in_vec);
        }
        let at = index? as usize;
        // "Attempt to convert an insert_vector_elt chain into a legal
        // build_vector."
        let build_vector_legal = self.tli.is_some_and(|tli| tli.is_operation_legal(ISD::BuildVector, vt));
        if self.legal_operations() && !build_vector_legal {
            return None;
        }
        let mut ops: Vec<Option<SDValue>> = vec![None; lanes];
        ops[at] = Some(in_val);
        let mut current = in_vec;
        let finish = |this: &mut Self, ops: Vec<Option<SDValue>>| -> SDValue {
            // `CanonicalizeBuildVector`: every lane at the widest element.
            let widest = ops
                .iter()
                .flatten()
                .map(|&op| this.dag.value_type(op))
                .fold(this.dag.value_type(in_val), |a, b| if a.bits_lt(b) { b } else { a });
            let undef = this.dag.get_undef(widest);
            let lanes: Vec<SDValue> = ops
                .into_iter()
                .map(|op| match op {
                    Some(op) => this.dag.get_any_ext_or_trunc(op, widest),
                    None => undef,
                })
                .collect();
            this.dag.get_build_vector(vt, &lanes)
        };
        loop {
            // "UNDEF - build new BUILD_VECTOR from already inserted operands."
            if self.dag.is_undef(current) {
                return Some(finish(self, ops));
            }
            // "BUILD_VECTOR - insert unused operands and build new
            // BUILD_VECTOR."
            if self.dag.opcode(current) == ISD::BuildVector
                && (self.dag.has_one_use(current.node) || self.dag.config().prefers_build_vector_sources)
            {
                for (lane, slot) in ops.iter_mut().enumerate() {
                    slot.get_or_insert_with(|| self.dag.operand(current, lane));
                }
                return Some(finish(self, ops));
            }
            // "SCALAR_TO_VECTOR - insert unused scalar and build new
            // BUILD_VECTOR."
            if self.dag.opcode(current) == ISD::ScalarToVector && self.dag.has_one_use(current.node) {
                ops[0].get_or_insert_with(|| self.dag.operand(current, 0));
                return Some(finish(self, ops));
            }
            // "INSERT_VECTOR_ELT - insert operand and continue up the chain."
            if self.dag.opcode(current) == ISD::InsertVectorElt && self.dag.has_one_use(current.node) {
                if let Some(lane) = self.dag.constant(self.dag.operand(current, 2)).filter(|&lane| lane < lanes as u128)
                {
                    ops[lane as usize].get_or_insert_with(|| self.dag.operand(current, 1));
                    // "Found entire BUILD_VECTOR."
                    if ops.iter().all(Option::is_some) {
                        return Some(finish(self, ops));
                    }
                    current = self.dag.operand(current, 0);
                    continue;
                }
            }
            return None;
        }
    }
}

impl<H: CombineHooks> DagCombiner<'_, H> {
    pub(super) fn visit_vector_shuffle(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(node);
        let lanes = vt.lanes() as i32;
        let (n0, n1) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
        let mask = self.dag.shuffle_mask(node).to_vec();
        // "Canonicalize shuffle undef, undef -> undef"
        if self.dag.is_undef(n0) && self.dag.is_undef(n1) {
            return Some(self.dag.get_undef(vt));
        }
        // "Canonicalize shuffle v, v -> v, poison"
        if n0 == n1 {
            let unary: Vec<i32> = mask.iter().map(|&at| if at >= lanes { at - lanes } else { at }).collect();
            let poison = self.dag.get_poison(vt);
            return Some(self.dag.get_vector_shuffle(vt, n0, poison, &unary));
        }
        // "Remove references to rhs if it is undef"
        if self.dag.is_undef(n1) && mask.iter().any(|&at| at >= lanes) {
            let kept: Vec<i32> = mask.iter().map(|&at| if at >= lanes { -1 } else { at }).collect();
            return Some(self.dag.get_vector_shuffle(vt, n0, n1, &kept));
        }
        if let Some(merged) = self.merge_shuffles(node) {
            return Some(merged);
        }
        // "If it is a splat, check if the argument vector is another splat or
        // a build_vector."
        let lane = mask.iter().copied().find(|&at| at >= 0)?;
        if lane >= lanes || !mask.iter().all(|&at| at < 0 || at == lane) {
            return None;
        }
        let build_vector_legal = self.tli.is_some_and(|tli| tli.is_operation_legal(ISD::BuildVector, vt));
        if (!self.legal_operations() || build_vector_legal) && self.dag.has_one_use(n0.node) {
            // "splat(scalar_to_vector(x), 0) -> build_vector(x,...,x)"
            if self.dag.opcode(n0) == ISD::ScalarToVector && lane == 0 {
                let scalar = self.dag.operand(n0, 0);
                return Some(self.dag.get_splat_build_vector(vt, scalar));
            }
            // "splat(insert_vector_elt(v, x, c), c) -> build_vector(x,...,x)"
            if self.dag.opcode(n0) == ISD::InsertVectorElt
                && self.dag.constant(self.dag.operand(n0, 2)) == Some(lane as u128)
            {
                let scalar = self.dag.operand(n0, 1);
                return Some(self.dag.get_splat_build_vector(vt, scalar));
            }
        }
        None
    }
}

impl<H: CombineHooks> DagCombiner<'_, H> {
    /// `visitVECTOR_SHUFFLE`'s merges of a shuffle with a shuffle operand, for
    /// a legal type before the DAG is legal:
    /// `shuffle (shuffle a, b, m0), c, m1` is one shuffle of two of `a`, `b`
    /// and `c` where the lanes read no third.
    /// DEVIATE X86V3 (owner x86-m64): merges through a binary operator are not
    /// made.
    fn merge_shuffles(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(node);
        if self.level >= CombineLevel::AfterLegalizeDag || !self.tli.is_some_and(|tli| tli.types.is_type_legal(vt)) {
            return None;
        }
        let lanes = vt.lanes() as i32;
        let operands = [self.dag.operand(node, 0), self.dag.operand(node, 1)];
        let mask = self.dag.shuffle_mask(node).to_vec();
        let shuffle = |this: &Self, value: SDValue| this.dag.opcode(value) == ISD::VectorShuffle;
        // "shuffle(B, shuffle(A, B)) -> shuffle(shuffle(A, B), B)": commuted,
        // so the merge below applies.
        let [n0, n1] = operands;
        if shuffle(self, n1) && !shuffle(self, n0) {
            let (first, second) = (self.dag.operand(n1, 0), self.dag.operand(n1, 1));
            if n0 == first || self.dag.is_undef(second) || n0 == second {
                return Some(self.commuted_shuffle(node));
            }
        }
        // "Canonicalize splat shuffles to the RHS to improve merging below."
        if shuffle(self, n0) && shuffle(self, n1) && self.splats(n0) && !self.splats(n1) {
            return Some(self.commuted_shuffle(node));
        }
        for side in 0..2 {
            let inner = operands[side];
            if !shuffle(self, inner) || !self.dag.users(inner).all(|user| user == node.node) {
                continue;
            }
            let Some((sources, mask)) = self.merged_mask(&mask, side != 0, inner, operands[1 - side], lanes) else {
                continue;
            };
            if mask.iter().all(|&at| at < 0) {
                return Some(self.dag.get_poison(vt));
            }
            let legal = |this: &Self, mask: &[i32]| this.hooks.lowers_shuffle_in_registers(mask, vt);
            let (mut sources, mut mask) = (sources, mask);
            if !legal(self, &mask) {
                sources.swap(0, 1);
                mask = commute_mask(&mask, lanes);
                if !legal(self, &mask) {
                    continue;
                }
            }
            let [first, second] = sources.map(|source| source.unwrap_or_else(|| self.dag.get_poison(vt)));
            return Some(self.dag.get_vector_shuffle(vt, first, second, &mask));
        }
        None
    }

    /// `MergeInnerShuffle`: the outer mask read through `inner` (the second
    /// operand where `commute`), over at most two vectors.
    fn merged_mask(
        &self,
        outer: &[i32],
        commute: bool,
        inner: SDValue,
        other: SDValue,
        lanes: i32,
    ) -> Option<([Option<SDValue>; 2], Vec<i32>)> {
        // "Don't try to fold splats; they're likely to simplify somehow."
        if self.splats(inner) {
            return None;
        }
        let mut sources: [Option<SDValue>; 2] = [None, None];
        let mut mask = Vec::with_capacity(outer.len());
        let through = |shuffle: SDValue, at: i32| {
            let at = self.dag.shuffle_mask(shuffle)[at as usize];
            (at >= 0).then(|| (self.dag.operand(shuffle, usize::from(at >= lanes)), at % lanes))
        };
        for &at in outer {
            let at = if at >= 0 && commute { (at + lanes) % (2 * lanes) } else { at };
            let read = match at {
                ..0 => None,
                at if at < lanes => through(inner, at),
                at => Some((other, at - lanes)),
            };
            let Some((vector, lane)) = read.filter(|(vector, _)| !self.dag.is_undef(*vector)) else {
                mask.push(-1);
                continue;
            };
            if sources[0].is_none_or(|first| first == vector) {
                sources[0] = Some(vector);
                mask.push(lane);
                continue;
            }
            if sources[1].is_none_or(|second| second == vector) {
                sources[1] = Some(vector);
                mask.push(lane + lanes);
                continue;
            }
            // "See if the vector is another shuffle and if it uses one of the
            // existing candidate shuffle ops."
            if self.dag.opcode(vector) != ISD::VectorShuffle {
                return None;
            }
            let Some((vector, lane)) = through(vector, lane).filter(|(vector, _)| !self.dag.is_undef(*vector)) else {
                mask.push(-1);
                continue;
            };
            if sources[0] == Some(vector) {
                mask.push(lane);
            } else if sources[1] == Some(vector) {
                mask.push(lane + lanes);
            } else {
                return None;
            }
        }
        Some((sources, mask))
    }

    fn splats(
        &self,
        shuffle: SDValue,
    ) -> bool {
        let mut defined = self.dag.shuffle_mask(shuffle).iter().filter(|&&at| at >= 0);
        let first = defined.next();
        defined.all(|at| Some(at) == first)
    }

    fn commuted_shuffle(
        &mut self,
        node: SDValue,
    ) -> SDValue {
        let vt = self.dag.value_type(node);
        let (n0, n1) = (self.dag.operand(node, 0), self.dag.operand(node, 1));
        let mask = commute_mask(self.dag.shuffle_mask(node), vt.lanes() as i32);
        self.dag.get_vector_shuffle(vt, n1, n0, &mask)
    }

    /// `visitTRUNCATE`'s "Fold extract-and-trunc into a narrow extract":
    /// `trunc (extract_vector_elt v, c)`, or the same after a right shift by a
    /// multiple of the result's width, is `extract_vector_elt (bitcast v), c'`
    /// of the narrow lanes. Only after type legalization and before operation
    /// legalization, which is where it is made.
    pub(super) fn fold_trunc_of_extract(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let (vt, n0) = (self.dag.value_type(node), self.dag.operand(node, 0));
        if self.level < CombineLevel::AfterLegalizeTypes
            || self.legal_operations()
            || vt.is_vector()
            || !vt.is_integer()
            || vt == EVT::I1
            || !self.dag.has_one_use(n0.node)
        {
            return None;
        }
        // "If this is anyext(trunc), don't fold it, allow ourselves to be
        // folded."
        if self.dag.has_one_use(node.node)
            && self
                .dag
                .users(node)
                .next()
                .is_some_and(|user| self.dag.node(SDValue { node: user, res: 0 }).opcode == ISD::AnyExtend)
        {
            return None;
        }
        let mut src = n0;
        let mut elt_offset = 0;
        // "Check for cases where we shift down an upper element before
        // truncation."
        if self.dag.opcode(src) == ISD::Srl && self.dag.has_one_use(self.dag.operand(src, 0).node) {
            if let Some(amount) = self.dag.constant(self.dag.operand(src, 1)) {
                if amount % u128::from(vt.size_in_bits()) == 0 {
                    elt_offset = (amount / u128::from(vt.size_in_bits())) as u32;
                    src = self.dag.operand(src, 0);
                }
            }
        }
        if self.dag.opcode(src) != ISD::ExtractElement {
            return None;
        }
        let vec = self.dag.operand(src, 0);
        let (vec_vt, extracted) = (self.dag.value_type(vec), self.dag.value_type(src));
        // An extract wider than its lane (an implicit any-extend) has no
        // narrow vector of the same size.
        if vec_vt.element() != extracted || extracted.size_in_bits() % vt.size_in_bits() != 0 {
            return None;
        }
        let EVT::Simple(narrow) = vt else { return None };
        let index_operand = self.dag.operand(src, 1);
        let index = self.dag.constant(index_operand)?;
        let ratio = extracted.size_in_bits() / vt.size_in_bits();
        let narrow_vt = EVT::vector(narrow, vec_vt.lanes() * ratio);
        if !self.tli.is_some_and(|tli| tli.types.is_type_legal(narrow_vt)) {
            return None;
        }
        let at = if self.dag.config().big_endian {
            index as u32 * ratio + (ratio - 1) - elt_offset
        } else {
            index as u32 * ratio + elt_offset
        };
        let cast = self.dag.get_node(ISD::BitCast, narrow_vt, &[vec]);
        let index_vt = self.dag.value_type(index_operand);
        let at = self.dag.get_constant(u128::from(at), index_vt);
        Some(self.dag.get_node(ISD::ExtractElement, vt, &[cast, at]))
    }

    /// `visitBUILD_VECTOR`, the shuffle form (DEVIATE VEC-BV).
    pub(super) fn visit_build_vector(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        self.reduce_build_vec_to_shuffle(node)
    }

    /// `reduceBuildVecToShuffle`: a `BUILD_VECTOR` whose lanes are undefined,
    /// zero or constant-index extracts of vectors of its lane type is
    /// shuffles of those vectors (and the zero vector), blended in a tree.
    fn reduce_build_vec_to_shuffle(
        &mut self,
        node: SDValue,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(node);
        let lanes = vt.lanes() as usize;
        // "Only type-legal BUILD_VECTOR nodes are converted to shuffle nodes."
        if !self.tli.is_some_and(|tli| tli.types.is_type_legal(vt)) {
            return None;
        }
        // "May only combine to shuffle after legalize if shuffle is legal."
        if self.legal_operations() && !self.tli.is_some_and(|tli| tli.is_operation_legal(ISD::VectorShuffle, vt)) {
            return None;
        }
        // Per lane, the input it comes from: -1 undef, 0 the zero vector, k
        // the k-th of `vec_in` (whose first entry is a placeholder).
        let mut vector_mask = vec![-1i32; lanes];
        let mut vec_in: Vec<Option<SDValue>> = vec![None];
        let mut uses_zero_vector = false;
        for lane in 0..lanes {
            let op = self.dag.operand(node, lane);
            if self.dag.is_undef(op) {
                continue;
            }
            if self.dag.is_null_constant(op) || self.dag.fp_constant(op) == Some(0) {
                uses_zero_vector = true;
                vector_mask[lane] = 0;
                continue;
            }
            // "If the input is something other than an EXTRACT_VECTOR_ELT
            // with an in-range constant index, bail out."
            if self.dag.opcode(op) != ISD::ExtractElement {
                return None;
            }
            let from = self.dag.operand(op, 0);
            let index = self.dag.constant(self.dag.operand(op, 1))?;
            let from_vt = self.dag.value_type(from);
            if !from_vt.is_vector() || index >= u128::from(from_vt.lanes()) || from_vt.element() != vt.element() {
                return None;
            }
            let at = vec_in
                .iter()
                .position(|seen| *seen == Some(from))
                .unwrap_or_else(
                    || {
                        vec_in.push(Some(from));
                        vec_in.len() - 1
                    },
                );
            vector_mask[lane] = at as i32;
        }
        // "If we didn't find at least one input vector, bail out." (The
        // single-extract skip needs `isExtractVecEltCheap`, false here.)
        if vec_in.len() < 2 {
            return None;
        }
        // "Sort input vectors by decreasing vector element count, while
        // preserving the relative order of equally-sized vectors."
        let mut sorted: Vec<SDValue> = vec_in[1..].iter().flatten().copied().collect();
        sorted.sort_by_key(|input| std::cmp::Reverse(self.dag.value_type(*input).lanes()));
        let mut sorted_in = vec![None];
        sorted_in.extend(sorted.into_iter().map(Some));
        for source in vector_mask.iter_mut().filter(|source| **source > 0) {
            let input = vec_in[*source as usize];
            *source = sorted_in.iter().position(|seen| *seen == input).unwrap() as i32;
        }
        let vec_in = sorted_in;
        // "Shuffle phase: take pairs of vectors, and shuffle them so that the
        // result has elements from these vectors in the correct places."
        let mut shuffles: Vec<SDValue> = Vec::new();
        for pair in 0..vec_in.len() / 2 {
            let left_idx = 2 * pair + 1;
            let left = vec_in[left_idx].unwrap();
            let right = vec_in.get(left_idx + 1).copied().flatten();
            shuffles.push(self.create_build_vec_shuffle(node, &vector_mask, left, right, left_idx as i32)?);
        }
        // "If we need the zero vector as an "ingredient" in the blend tree,
        // add it to the list of shuffles."
        if uses_zero_vector {
            let zero = if vt.element().is_floating_point() {
                let zero = self.dag.get_constant_fp(0, vt.element());
                self.dag.get_splat_build_vector(vt, zero)
            } else {
                self.dag.get_constant(0, vt)
            };
            shuffles.push(zero);
        }
        // "If we only have one shuffle, we're done."
        if shuffles.len() == 1 {
            return Some(shuffles[0]);
        }
        // "Update the vector mask to point to the post-shuffle vectors."
        for source in &mut vector_mask {
            *source = if *source == 0 { shuffles.len() as i32 - 1 } else { (*source - 1) / 2 };
        }
        // "More than one shuffle. Generate a binary tree of blends."
        // "Make sure the initial size of the shuffle list is even."
        if shuffles.len() % 2 == 1 {
            let poison = self.dag.get_poison(vt);
            shuffles.push(poison);
        }
        let mut cur_size = shuffles.len();
        while cur_size > 1 {
            if cur_size % 2 == 1 {
                let poison = self.dag.get_poison(vt);
                shuffles.resize(cur_size + 1, poison);
                cur_size += 1;
            }
            for pair in 0..cur_size / 2 {
                let (left, right) = (2 * pair as i32, 2 * pair as i32 + 1);
                let mut mask = vec![-1i32; lanes];
                // A shuffle of one vector that nothing else uses is folded
                // into this one.
                let unary = |this: &Self, value: SDValue| {
                    (this.dag.opcode(value) == ISD::VectorShuffle
                        && this.dag.users(value).next().is_none()
                        && this.dag.is_undef(this.dag.operand(value, 1))
                        && this.dag.value_type(this.dag.operand(value, 0)) == this.dag.value_type(value))
                    .then(|| this.dag.shuffle_mask(value).to_vec())
                };
                let (mut l, mut r) = (shuffles[left as usize], shuffles[right as usize]);
                let l_mask = unary(self, l);
                if l_mask.is_some() {
                    l = self.dag.operand(l, 0);
                }
                let r_mask = unary(self, r);
                if r_mask.is_some() {
                    r = self.dag.operand(r, 0);
                }
                for at in 0..lanes {
                    if vector_mask[at] == left {
                        mask[at] = l_mask.as_ref().map_or(at as i32, |mask| mask[at]);
                        vector_mask[at] = pair as i32;
                    } else if vector_mask[at] == right {
                        mask[at] = r_mask.as_ref().map_or(at as i32, |mask| mask[at]) + lanes as i32;
                        vector_mask[at] = pair as i32;
                    }
                }
                if !self.hooks.lowers_shuffle_in_registers(&mask, vt) {
                    return None;
                }
                shuffles[pair] = self.dag.get_vector_shuffle(vt, l, r, &mask);
            }
            cur_size /= 2;
        }
        Some(shuffles[0])
    }

    /// `createBuildVecShuffle`, for inputs of the result's own type: the
    /// shuffle of `left` and `right` (or undef) that puts each extracted
    /// lane in its place (DEVIATE VEC-BV for the other types).
    fn create_build_vec_shuffle(
        &mut self,
        node: SDValue,
        vector_mask: &[i32],
        left: SDValue,
        right: Option<SDValue>,
        left_idx: i32,
    ) -> Option<SDValue> {
        let vt = self.dag.value_type(node);
        if self.dag.value_type(left) != vt || right.is_some_and(|right| self.dag.value_type(right) != vt) {
            return None;
        }
        let lanes = vt.lanes() as i32;
        let mut mask = vec![-1i32; lanes as usize];
        for (lane, &source) in vector_mask.iter().enumerate() {
            if source <= 0 {
                continue;
            }
            let index = self.dag.constant(self.dag.operand(self.dag.operand(node, lane), 1))? as i32;
            if source == left_idx {
                mask[lane] = index;
            } else if source == left_idx + 1 {
                mask[lane] = lanes + index;
            }
        }
        if !self.hooks.lowers_shuffle_in_registers(&mask, vt) {
            return None;
        }
        let right = right.unwrap_or_else(|| self.dag.get_poison(vt));
        Some(self.dag.get_vector_shuffle(vt, left, right, &mask))
    }
}

/// `commuteMask`: the mask of the same shuffle with its operands exchanged.
fn commute_mask(
    mask: &[i32],
    lanes: i32,
) -> Vec<i32> {
    mask.iter().map(|&at| if at < 0 { at } else { (at + lanes) % (2 * lanes) }).collect()
}
