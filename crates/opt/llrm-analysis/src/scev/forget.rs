//! What ScalarEvolution drops when an expression is forgotten, and the maps
//! from values to expressions: `forgetMemoizedResults`, `registerUser`,
//! `insertValueToMap`, `eraseValueFromMap` and `getExistingSCEV`.
//!
//! The caches LLVM keeps that no stage has yet filled (`HasRecMap`,
//! `ValuesAtScopes`, `BECountUsers`, the wrap-via-induction sets) are
//! cleared here when they land with their stage.

use llrm_mir::dense::IdSet;
use llrm_mir::hash::HashSet;
use llrm_mir::module::{BlockId, InstId, Operand, ValueDef};

use super::expr::Scev;
use super::{Cx, ScalarEvolution};

#[cfg(test)]
thread_local! { static VISITED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

impl ScalarEvolution {
    // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/ScalarEvolution.cpp#L15605
    /// `registerUser`: `user` has each of its operands but the constants.
    pub(super) fn register_user(
        &mut self,
        user: Scev,
    ) {
        for op in self.operands_of(user) {
            // We do not expect that forgetting cached data for SCEVConstants
            // will ever open any prospects for sharpening or introduce any
            // correctness issues, so we don't bother storing their
            // dependencies.
            if self.as_constant(op.scev).is_none() {
                self.scev_users.entry(op.scev).or_default().insert(user);
            }
        }
    }

    // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/ScalarEvolution.cpp#L14685
    /// `forgetMemoizedResults(SCEVs)`: the cached results of the expressions,
    /// and of every expression that has one as an operand.
    pub fn forget_memoized_results(
        &mut self,
        scevs: &[Scev],
    ) {
        let mut to_forget: HashSet<Scev> = scevs.iter().copied().collect();
        let mut worklist: Vec<Scev> = to_forget.iter().copied().collect();

        while let Some(curr) = worklist.pop() {
            if let Some(users) = self.scev_users.get(&curr) {
                for &user in users {
                    if to_forget.insert(user) {
                        worklist.push(user);
                    }
                }
            }
        }

        for s in to_forget {
            self.forget_memoized_results_impl(s);
        }
    }

    // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/ScalarEvolution.cpp#L14705
    /// `forgetMemoizedResultsImpl`.
    fn forget_memoized_results_impl(
        &mut self,
        s: Scev,
    ) {
        self.loop_dispositions.remove(&s);
        self.block_dispositions.remove(&s);
        self.unsigned_ranges.remove(&s);
        self.signed_ranges.remove(&s);
        self.constant_multiple_cache.remove(&s);
        self.not_cache.remove(&s);

        // `UnsignedWrapViaInductionTried.erase(AR)` and the signed one.
        self.unsigned_wrap_via_induction_tried.remove(&s);
        self.signed_wrap_via_induction_tried.remove(&s);

        if let Some(values) = self.expr_value_map.remove(&s) {
            for value in values {
                self.value_expr_map.remove(&value);
            }
        }

        if let Some(scope) = self.values_at_scopes.remove(&s) {
            for (l, value) in scope {
                let Some(value) = value else { continue };
                if self.as_constant(value.scev).is_none()
                    && let Some(users) = self.values_at_scopes_users.get_mut(&value.scev)
                    && let Some(at) = users.iter().position(|one| *one == (l, s))
                {
                    users.remove(at);
                }
            }
        }

        if let Some(users) = self.values_at_scopes_users.remove(&s) {
            for (l, v) in users {
                // The recorded value at scope is a use of S, which may carry
                // no-wrap flags that are not part of this key.
                if let Some(values) = self.values_at_scopes.get_mut(&v) {
                    values.retain(|ls| !(ls.0 == l && ls.1.is_some_and(|value| value.scev == s)));
                }
            }
        }

        if let Some(keys) = self.fold_cache_user.remove(&s) {
            for key in keys {
                self.fold_cache.remove(&key);
            }
        }
    }

    /// What the edits in `touched` made stale, dropped, and the rest kept: the
    /// work `SCEVCallbackVH` does in LLVM as values are deleted, and what
    /// `forgetValue` and `forgetLoop` do for those whose operands or blocks
    /// change. The edits leave the CFG as it was (`touched.cfg` is empty and no
    /// block was made or erased), so the loops are those of `cx`.
    pub fn forget_touched(
        &mut self,
        cx: &Cx,
        touched: &llrm_mir::touched::Touched,
    ) {
        self.forget_touched_keeping(cx, touched, false);
    }

    /// [`Self::forget_touched`], the expressions of values whose operands
    /// changed and the trip counts of the loops the edits are in kept where
    /// `keep_counts`: LLVM drops one only on a `forgetLoop`, a deleted value
    /// or an explicit `forgetValue`, none of which an operand replaced in
    /// place (the widening of a counter's compares) is.
    pub fn forget_touched_keeping(
        &mut self,
        cx: &Cx,
        touched: &llrm_mir::touched::Touched,
        keep_counts: bool,
    ) {
        // `forgetBlockAndLoopDispositions()`: a block made or an edge changed
        // moves what dominates what.
        if !touched.cfg.is_empty() || !touched.blocks_created.is_empty() || !touched.blocks_erased.is_empty() {
            self.block_dispositions.clear();
            self.loop_dispositions.clear();
        }
        let removed: Vec<Scev> = touched.values_removed.iter().filter_map(|v| self.value_expr_map.remove(&v)).collect();
        self.forget_memoized_results(&removed);
        if keep_counts {
            self.kept_past_operand
                .extend(touched.operands_changed.iter().filter(|v| !touched.values_removed.contains(v)));
        }
        if !keep_counts {
            let changed = touched.operands_changed.iter().filter(|v| !touched.values_removed.contains(v));
            self.forget_values(cx, changed.map(Operand::Value));
        }
        // The count of a loop reads its blocks, and its parents' count its
        // subloops.
        let mut forgotten = IdSet::<BlockId>::new();
        for block in touched.blocks.iter().filter(|_| !keep_counts) {
            let mut one = cx.loops.get_loop_for(block);
            while let Some(found) = one {
                let header = found.get_header();
                if !forgotten.insert(header) {
                    break;
                }
                self.forget_loop_users(cx, header);
                self.trips.forget(header);
                one = found.get_parent_loop();
            }
        }
    }

    /// `forgetMemoizedResults(LoopUsers[L])`: the expressions that use an add
    /// recurrence of the loop `header` heads. The trip counts call it when a
    /// loop gains information.
    pub fn forget_loop_users(
        &mut self,
        _cx: &Cx,
        header: BlockId,
    ) {
        let users = self.loop_users.get(&header).cloned().unwrap_or_default();
        self.forget_memoized_results(&users);
    }

    // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/ScalarEvolution.cpp#L8690
    /// `visitAndClearUsers`: the SCEVs of the instructions on `worklist` and
    /// of all their users, collected in `to_forget` and dropped from the value
    /// map. (`ConstantEvolutionLoopExitValue` is not cached: DEVIATE 10.)
    pub fn visit_and_clear_users(
        &mut self,
        cx: &Cx,
        mut worklist: Vec<InstId>,
        visited: &mut IdSet<InstId>,
        to_forget: &mut Vec<Scev>,
    ) {
        while let Some(i) = worklist.pop() {
            #[cfg(test)]
            VISITED.set(VISITED.get() + 1);
            let Some(result) = cx.function.instruction(i).result else { continue };
            if !self.is_value_scevable(cx, Operand::Value(result)) {
                continue;
            }
            if let Some(&s) = self.value_expr_map.get(&result) {
                to_forget.push(s);
                self.erase_value_from_map(Operand::Value(result));
            }
            // `PushDefUseChildren`
            for user in cx.function.users(result) {
                if visited.insert(user.user) {
                    worklist.push(user.user);
                }
            }
        }
    }

    /// `forgetTopmostLoop` / `forgetLoop`, for a nest an edit rewrote: the
    /// expressions of the values still defined in `blocks`, and of their
    /// users, and the counts and users of the loops headed by `headers`. A
    /// value kept with an operand replaced (`%start = %i - 1` once `%i` is
    /// a constant) holds an add recurrence of a loop that is gone; the
    /// expression of the phi it read is no operand of its own.
    pub fn forget_loop_nest(
        &mut self,
        cx: &Cx,
        blocks: &[BlockId],
        headers: &[BlockId],
    ) {
        let mut visited: IdSet<InstId> = IdSet::new();
        let mut worklist = Vec::new();
        for &block in blocks {
            for inst in cx.function.iter_block(block) {
                if visited.insert(inst) {
                    worklist.push(inst);
                }
            }
        }
        let mut to_forget = Vec::new();
        self.visit_and_clear_users(cx, worklist, &mut visited, &mut to_forget);
        self.forget_memoized_results(&to_forget);
        for &header in headers {
            self.forget_loop_users(cx, header);
            self.trips.forget(header);
        }
    }

    // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/ScalarEvolution.cpp#L8714
    /// `forgetValue`: the SCEV of `v` and of everything computed from it.
    pub fn forget_value(
        &mut self,
        cx: &Cx,
        v: Operand,
    ) {
        self.forget_values(cx, [v]);
    }

    // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/ScalarEvolution.cpp#L8729
    /// `forgetValues`: [`Self::forget_value`] of each, in one walk.
    pub fn forget_values(
        &mut self,
        cx: &Cx,
        values: impl IntoIterator<Item = Operand>,
    ) {
        let mut visited: IdSet<InstId> = IdSet::new();
        let mut worklist = Vec::new();
        for v in values {
            if let Operand::Value(value) = v
                && let ValueDef::Instruction(i) = cx.function.value(value).def
                && visited.insert(i)
            {
                worklist.push(i);
            }
        }
        let mut to_forget = Vec::new();
        self.visit_and_clear_users(cx, worklist, &mut visited, &mut to_forget);
        self.forget_memoized_results(&to_forget);
    }

    /// Reads `v` as an unknown value from now on (`on`), or as what it
    /// computes again; the expressions made from it are forgotten.
    ///
    /// Beyond the pin, which has no such switch: a pass that does not want the
    /// analysis to see through an instruction (LSR and a remainder by a
    /// constant the target keeps as a divide) sets it around its run.
    pub fn set_opaque(
        &mut self,
        cx: &Cx,
        v: Operand,
        on: bool,
    ) {
        let Operand::Value(value) = v else { return };
        let changed = if on { self.opaque.insert(value) } else { self.opaque.remove(&value) };
        if changed {
            self.forget_value(cx, v);
        }
    }

    // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/ScalarEvolution.cpp#L4536
    /// `eraseValueFromMap`.
    pub fn erase_value_from_map(
        &mut self,
        v: Operand,
    ) {
        let Operand::Value(id) = v else { return };
        if let Some(s) = self.value_expr_map.remove(&id) {
            let values = self.expr_value_map.get_mut(&s).expect("a value in ExprValueMap");
            let at = values.iter().position(|one| *one == id);
            debug_assert!(at.is_some(), "Value not in ExprValueMap?");
            if let Some(at) = at {
                values.remove(at);
            }
        }
    }

    // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/ScalarEvolution.cpp#L4547
    /// `insertValueToMap`: a recursive query may have already computed the
    /// SCEV. It should be equivalent, but may not necessarily be exactly the
    /// same, e.g. due to lazily inferred nowrap flags.
    pub fn insert_value_to_map(
        &mut self,
        v: Operand,
        s: Scev,
    ) {
        let Operand::Value(id) = v else { return };
        if !self.value_expr_map.contains_key(&id) {
            self.value_expr_map.insert(id, s);
            self.expr_value_map.entry(s).or_default().push(id);
        }
    }

    // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/ScalarEvolution.cpp#L4568
    /// `getExistingSCEV`.
    pub fn get_existing_scev(
        &self,
        v: Operand,
    ) -> Option<Scev> {
        let Operand::Value(id) = v else { return None };
        self.value_expr_map.get(&id).copied()
    }
}

impl ScalarEvolution {
    // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/Analysis/ScalarEvolution.cpp#L4526
    /// `getSCEVValues`: the values `s` was made for (`ExprValueMap`), in the
    /// order they were first mapped.
    pub fn get_scev_values(
        &self,
        s: Scev,
    ) -> Vec<Operand> {
        self.expr_value_map
            .get(&s)
            .map(|values| values.iter().map(|id| Operand::Value(*id)).collect())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use llrm_mir::datalayout::DataLayout;
    use llrm_mir::domtree::DomTree;
    use llrm_mir::loopinfo::LoopInfo;
    use llrm_mir::touched::Touched;
    use llrm_mir::valuetracking::AssumptionCache;

    use super::*;

    /// The values an edit changed were forgotten one by one, each with all
    /// computed from it: 1,450 walks of 827 instructions each after a nest was
    /// unrolled, 133 M of a compile's 1,523 M instructions, where the pin's
    /// `forgetValues` makes one walk.
    #[test]
    fn values_changed_together_are_forgotten_in_one_walk() {
        let mut text = String::from("define i16 @f(i16 %v0) {\nentry:\n");
        for at in 1..=16 {
            text += &format!("  %v{at} = add i16 %v{}, {at}\n", at - 1);
        }
        let module = llrm_mir::parse::module(&(text + "  ret i16 %v16\n}\n")).expect("a module");
        let (_, _, function) = module.functions().next().expect("a function");
        let (layout, tree) = (DataLayout::default(), DomTree::of(function));
        let loops = LoopInfo::analyze(function, || &tree);
        let cx = Cx {
            context: &module.context,
            globals: &module.globals,
            metadata: &module.metadata,
            function,
            layout: &layout,
            loops: &loops,
            tree: &tree,
            assumptions: &AssumptionCache::new(&module, function),
        };
        let mut se = ScalarEvolution::new();
        let mut touched = Touched::default();
        for value in function.walk().filter_map(|(_, inst)| function.instruction(inst).result) {
            se.get_scev(&cx, Operand::Value(value));
            touched.operands_changed.insert(value);
        }
        assert_eq!(touched.operands_changed.iter().count(), 16, "premise: a chain of 16");
        VISITED.set(0);
        se.forget_touched(&cx, &touched);
        assert!(touched.operands_changed.iter().all(|value| !se.value_expr_map.contains_key(&value)));
        // Each, and the `ret` that reads the last.
        assert_eq!(VISITED.get(), 17);
    }
}
