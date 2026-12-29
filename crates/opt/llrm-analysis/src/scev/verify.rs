//! `ScalarEvolution::verify`: what a kept `ScalarEvolution` holds is what a
//! new one would work out.
//!
//! # How it works
//! Translated from
//! [ScalarEvolution::verify](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Analysis/ScalarEvolution.cpp#L14821).
//! A `ScalarEvolution` that lives across passes is right only while every pass
//! tells it what it changed (`forgetValue`, `forgetLoop`, ...). `verify` asks
//! a new one for the expression of each value the kept one has, maps the kept
//! expression into the new one's universe (`SCEVMapper`) and subtracts: a
//! nonzero constant difference is a stale expression, any other is let pass,
//! as the pin does without `-verify-scev-strict` (a value that went from an
//! opaque unknown to a recurrence, or whose no-wrap flags a later query
//! proved, is legal). `ValueExprMap` and `ExprValueMap` must name each other.
//!
//! DEVIATE V1 (no number): the cached trip counts, the user maps
//! (`SCEVUsers`, `ValuesAtScopes`, `BECountUsers`), the disposition caches,
//! the fold cache and `ConstantMultipleCache` are not checked. Exit: each
//! translated, as the persistent `ScalarEvolution` starts to keep them.
//!
//! # Example
//! `%x = add i32 %a, 1` has `(1 + %a)`. Its operand edited to 2 without a
//! `forget_value`, `verify` says: `%x: kept (1 + %a), now (2 + %a), differ by
//! -1`.
//!
//! # Used by
//! `indvars`, after each step, under `LLRM_VERIFY`.

use llrm_mir::module::{Operand, ValueDef, ValueId};

use super::expr::{Kind, Scev, Use};
use super::print::Labels;
use super::{Cx, Flags, ScalarEvolution};

thread_local! {
    /// Whether `mapped_into` writes a value taken as an unknown by the
    /// expression the new universe has of it.
    static UNFOLD: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl ScalarEvolution {
    /// [`Self::mapped_into`], each unknown replaced by what `into` makes of its
    /// value: the same relation between the values, written through the ones a
    /// fresh SE can see into.
    fn unfolded_into(
        &self,
        into: &mut ScalarEvolution,
        cx: &Cx,
        s: Scev,
    ) -> Scev {
        UNFOLD.with(|on| on.set(true));
        let mapped = self.mapped_into(into, cx, s);
        UNFOLD.with(|on| on.set(false));
        mapped
    }

    /// `SCEVMapper`: `s`, an expression of `self`, as the same expression of
    /// `into`, a new universe.
    fn mapped_into(
        &self,
        into: &mut ScalarEvolution,
        cx: &Cx,
        s: Scev,
    ) -> Scev {
        let operands = |this: &Self, into: &mut ScalarEvolution, ops: &[Use]| -> Vec<Use> {
            ops.iter().map(|op| Use::of(this.mapped_into(into, cx, op.scev))).collect()
        };
        match &self.node(s).kind {
            Kind::Constant(value) => into.get_constant(value.clone()),
            Kind::Unknown(value) if UNFOLD.with(std::cell::Cell::get) => into.get_scev(cx, *value),
            Kind::Unknown(value) => into.get_unknown(cx, *value),
            Kind::CouldNotCompute => into.get_could_not_compute(),
            Kind::PtrToAddr(op) => {
                let op = self.mapped_into(into, cx, op.scev);
                into.get_ptr_to_addr_expr(cx, op)
            }
            Kind::Truncate(op) => {
                let op = Use::of(self.mapped_into(into, cx, op.scev));
                into.get_truncate_expr(cx, op, self.type_of(s), 0)
            }
            Kind::ZeroExtend(op) => {
                let op = Use::of(self.mapped_into(into, cx, op.scev));
                into.get_zero_extend_expr(cx, op, self.type_of(s), 0)
            }
            Kind::SignExtend(op) => {
                let op = Use::of(self.mapped_into(into, cx, op.scev));
                into.get_sign_extend_expr(cx, op, self.type_of(s), 0)
            }
            Kind::UDiv(lhs, rhs) => {
                let (lhs, rhs) = (self.mapped_into(into, cx, lhs.scev), self.mapped_into(into, cx, rhs.scev));
                into.get_udiv_expr(cx, Use::of(lhs), Use::of(rhs))
            }
            Kind::Add(ops) => {
                let ops = operands(self, into, ops);
                into.get_add_expr(cx, ops, Flags::default(), 0).scev
            }
            Kind::Mul(ops) => {
                let ops = operands(self, into, ops);
                into.get_mul_expr(cx, ops, Flags::default(), 0).scev
            }
            Kind::AddRec(ops, header) => {
                let ops = operands(self, into, ops);
                into.get_add_rec_expr(cx, ops, *header, Flags::default()).scev
            }
            Kind::SMax(ops) | Kind::UMax(ops) | Kind::SMin(ops) | Kind::UMin(ops) => {
                let ops = operands(self, into, ops);
                into.get_min_max_expr(cx, self.node(s).kind.tag(), ops)
            }
            Kind::SequentialUMin(ops) => {
                let ops = operands(self, into, ops);
                into.get_sequential_min_max_expr(cx, self.node(s).kind.tag(), ops)
            }
        }
    }

    /// Whether every expression `self` holds is, up to what the pin lets
    /// pass, the one a new `ScalarEvolution` gives; the first that is not,
    /// said.
    pub fn verify(
        &self,
        cx: &Cx,
    ) -> Result<(), String> {
        let labels = Labels::of(cx.function);
        let mut fresh = ScalarEvolution::new();
        let mut cached: Vec<(ValueId, Scev)> = self.value_expr_map.iter().map(|(value, s)| (value, *s)).collect();
        cached.sort_by_key(|(value, _)| value.0);
        for (value, kept) in cached {
            let name = self.print_value_name(&labels, Operand::Value(value));
            // The reverse map names it.
            if !self.expr_value_map.get(&kept).is_some_and(|values| values.contains(&value)) {
                return Err(format!("{name} is in ValueExprMap but not in ExprValueMap"));
            }
            let ValueDef::Instruction(inst) = cx.function.value(value).def else { continue };
            if cx.function.parent(inst).is_none() {
                return Err(format!("{name}: kept {}, and the value is gone", self.print(cx, &labels, kept)));
            }
            let old = self.mapped_into(&mut fresh, cx, kept);
            let new = fresh.get_scev(cx, Operand::Value(value));
            if fresh.type_of(old) != fresh.type_of(new) {
                continue;
            }
            let delta = fresh.get_minus_scev(cx, Use::of(old), Use::of(new), 0, 0);
            if let Some(difference) = fresh.as_constant(delta)
                && !difference.is_zero()
            {
                return Err(format!(
                    "{name}: kept {}, now {}, differ by {}",
                    self.print(cx, &labels, kept),
                    fresh.print(cx, &labels, new),
                    difference.display()
                ));
            }
        }
        for (expr, values) in &self.expr_value_map {
            for value in values {
                match self.value_expr_map.get(value) {
                    None => return Err(format!("a value is in ExprValueMap but not in ValueExprMap")),
                    Some(mapped) if mapped != expr => return Err("a value is mapped to another expression".to_owned()),
                    Some(_) => {}
                }
            }
        }
        Ok(())
    }

    /// Whether `now` names a value kept past a replaced operand that a fresh SE
    /// takes as an unknown.
    fn reads_kept_opaque(
        &self,
        fresh: &mut ScalarEvolution,
        cx: &Cx,
        labels: &Labels,
        now: &str,
    ) -> bool {
        let names: Vec<&str> =
            now.split(|ch: char| !(ch.is_alphanumeric() || matches!(ch, '%' | '.' | '_' | '-'))).collect();
        self.kept_past_operand
            .iter()
            .any(
                |value| {
                    let name = self.print_value_name(labels, Operand::Value(value));
                    names.contains(&name.as_str()) && now_is_opaque(fresh, cx, labels, value)
                },
            )
    }

    /// Whether each expression `self` holds prints, flags aside, as a new
    /// `ScalarEvolution` prints the value's: a held expression of a value whose
    /// operands changed since is stale, though `verify` lets a difference that
    /// is not a constant pass (the pin's check). The oracle of a kept SE
    /// (`Scevs::consistent`), not a translation of anything.
    pub fn verify_same(
        &self,
        cx: &Cx,
    ) -> Result<(), String> {
        let labels = Labels::of(cx.function);
        let mut fresh = ScalarEvolution::new();
        let bare =
            |text: String| ["<nuw>", "<nsw>", "<nusw>", "<nw>"].iter().fold(text, |text, flag| text.replace(flag, ""));
        let mut cached: Vec<(ValueId, Scev)> = self.value_expr_map.iter().map(|(value, s)| (value, *s)).collect();
        cached.sort_by_key(|(value, _)| value.0);
        for (value, kept) in cached {
            let ValueDef::Instruction(inst) = cx.function.value(value).def else { continue };
            if cx.function.parent(inst).is_none() {
                continue;
            }
            // As `verify` does (`SCEVMapper`): the kept expression is rebuilt
            // in the new universe.
            // Kept past an operand replaced in place, as the pin keeps it: a
            // fresh SE that cannot see through the value now is not a
            // difference of value.
            if self.kept_past_operand.contains(&value) && now_is_opaque(&mut fresh, cx, &labels, value) {
                continue;
            }
            let mapped = self.mapped_into(&mut fresh, cx, kept);
            let was = bare(fresh.print(cx, &labels, mapped));
            let new = fresh.get_scev(cx, Operand::Value(value));
            let now = bare(fresh.print(cx, &labels, new));
            // A value built over one of those: its kept form reads through it.
            if was != now && self.reads_kept_opaque(&mut fresh, cx, &labels, &now) {
                continue;
            }
            // The same sum in another order: terms tied in complexity keep the
            // order they were made in, so the pin compares by the difference.
            let same = fresh.type_of(mapped) == fresh.type_of(new) && {
                let delta = fresh.get_minus_scev(cx, Use::of(mapped), Use::of(new), 0, 0);
                fresh.as_constant(delta).is_some_and(|difference| difference.is_zero())
            };
            // The kept form read through the values a fresh SE sees into is
            // the fresh one: the cache held one the pin's holds too.
            let unfolded = was != now && !same && {
                let again = self.unfolded_into(&mut fresh, cx, kept);
                fresh.type_of(again) == fresh.type_of(new) && {
                    let delta = fresh.get_minus_scev(cx, Use::of(again), Use::of(new), 0, 0);
                    fresh.as_constant(delta).is_some_and(|difference| difference.is_zero())
                }
            };
            // Rebuilding a node can give another form than the value holds: the
            // first `zext` of a recurrence, made inside the count of its own
            // loop, stays as it is, and the next is `{(zext n),+,-1}`. Both
            // sides rebuilt alike are the same if they were.
            let rebuilt = was != now && !same && {
                let mut one = ScalarEvolution::new();
                self.mapped_into(&mut one, cx, kept) == fresh.mapped_into(&mut one, cx, new)
            };
            if was != now && !same && !unfolded && !rebuilt && !weaker(&was, &now) && !narrowed(&was, &now) {
                return Err(format!(
                    "{}: kept {was}, now {now}",
                    self.print_value_name(&labels, Operand::Value(value))
                ));
            }
        }
        Ok(())
    }
}

/// Whether `was` is `now` with some `umin_seq` that a fresh SE proved not
/// poison made a plain `umin`: the same value in the weaker form, which
/// lazily inferred flags make by when the expression was first made (the
/// pin's `insertValueToMap`, ScalarEvolution.cpp:4547: "It should be
/// equivalent, but may not necessarily be exactly the same"). The operators
/// and operands are compared as a bag, as `umin` reorders them.
fn weaker(
    was: &str,
    now: &str,
) -> bool {
    let seqs = |text: &str| text.matches(" umin_seq ").count();
    let bag = |text: &str| {
        let mut tokens: Vec<String> = text
            .replace(" umin_seq ", " umin ")
            .split_whitespace()
            .map(|token| token.trim_matches(['(', ')']).to_owned())
            .collect();
        tokens.sort_unstable();
        tokens
    };
    seqs(was) > seqs(now) && bag(was) == bag(now)
}

/// Whether a fresh SE takes `value` as an unknown: its own name.
fn now_is_opaque(
    fresh: &mut ScalarEvolution,
    cx: &Cx,
    labels: &Labels,
    value: ValueId,
) -> bool {
    let new = fresh.get_scev(cx, Operand::Value(value));
    fresh.print(cx, labels, new) == fresh.print_value_name(labels, Operand::Value(value))
}

/// Whether `now` is `was` where a fresh SE, proving by range that a value
/// fits in fewer bits, wrote `zext (trunc X)` for `X`: a kept expression is not
/// made again when ranges sharpen (the pin's cache is not either), and the two
/// are the same value. Only that round trip is looked through; any other
/// difference stays stale.
fn narrowed(
    was: &str,
    now: &str,
) -> bool {
    let mut text = now.to_owned();
    while let Some(next) = without_one_round_trip(&text) {
        text = next;
        if text == was {
            return true;
        }
    }
    false
}

/// `text` with the first `(zext iK (trunc iN (X) to iK) to iN)` replaced by
/// `(X)`.
fn without_one_round_trip(text: &str) -> Option<String> {
    let at = text.find("zext i")?;
    let open = text[..at].rfind('(')?;
    let rest = &text[at + "zext i".len()..];
    let (narrow, rest) = rest.split_once(" (trunc i")?;
    let (wide, rest) = rest.split_once(' ')?;
    if !rest.starts_with('(') {
        return None;
    }
    let mut depth = 0;
    let end = rest
        .char_indices()
        .find_map(
            |(at, ch)| {
                depth += i32::from(ch == '(') - i32::from(ch == ')');
                (depth == 0).then_some(at + 1)
            },
        )?;
    let (inner, tail) = rest.split_at(end);
    let tail = tail.strip_prefix(&format!(" to i{narrow}) to i{wide})"))?;
    Some(format!("{}{}{}", &text[..open], inner, tail))
}

#[cfg(test)]
mod tests {
    use super::{narrowed, weaker};

    /// The oracle read a kept `umin_seq` that a fresh SE made `umin` as stale
    /// (queens -O3 under `LLRM_CHECK_PRESERVED`); the other way round, and
    /// any other difference, still is.
    #[test]
    fn test_only_a_kept_sequential_min_may_be_plain_now() {
        let seq = "(true + ((true + %32) umin_seq (true + %33) umin_seq (true + %35)))";
        let plain = "(true + (((true + %32) umin (true + %33)) umin_seq (true + %35)))";
        assert!(weaker(seq, plain));
        assert!(!weaker(plain, seq));
        assert!(!weaker(seq, seq));
        assert!(!weaker(seq, "(true + (((true + %32) umin (true + %34)) umin_seq (true + %35)))"));
    }
    /// limit (arm64 -O2) under `LLRM_CHECK_PRESERVED`: a kept `%ind.end` of
    /// `n /u 4` that a fresh SE, proving the quotient fits in 29 bits, writes
    /// `zext (trunc (n /u 4))` was called stale though it is the same value.
    #[test]
    fn test_a_narrower_range_proof_is_the_same_value_not_a_stale_one() {
        let was = "((4 * (%n.trip1 /u 4)) + %bc.resume.val2)";
        let now = "((4 * (zext i29 (trunc i64 (%n.trip1 /u 4) to i29) to i64)) + %bc.resume.val2)";
        assert!(narrowed(was, now));
        // Another divisor, another width pair, and the round trip the other
        // way are different values.
        assert!(!narrowed(was, "((4 * (zext i29 (trunc i64 (%n.trip1 /u 5) to i29) to i64)) + %bc.resume.val2)"));
        assert!(!narrowed(was, "((4 * (zext i29 (trunc i64 (%n.trip1 /u 4) to i28) to i64)) + %bc.resume.val2)"));
        assert!(!narrowed(was, "((8 * (zext i29 (trunc i64 (%n.trip1 /u 4) to i29) to i64)) + %bc.resume.val2)"));
        assert!(!narrowed(was, was));
    }

    use llrm_mir::datalayout::DataLayout;
    use llrm_mir::domtree::DomTree;
    use llrm_mir::loopinfo::LoopInfo;
    use llrm_mir::module::{Module, Operand};
    use llrm_mir::valuetracking::AssumptionCache;

    use super::super::{Cx, ScalarEvolution};

    const TEXT: &str = "define i32 @f(i32 %a) {
b0:
  %x = add i32 %a, 1
  %y = mul i32 %x, 3
  ret i32 %y
}
";

    /// `act` over the module's `cx`, with the module borrowed shared.
    fn with_cx<R>(
        module: &Module,
        act: impl FnOnce(&Cx) -> R,
    ) -> R {
        let (_, _, function) = module.functions().next().expect("a function");
        let layout = DataLayout::default();
        let tree = DomTree::of(function);
        let loops = LoopInfo::analyze(function, || &tree);
        let assumptions = AssumptionCache::new(module, function);
        let cx = Cx {
            context: &module.context,
            globals: &module.globals,
            metadata: &module.metadata,
            function,
            layout: &layout,
            loops: &loops,
            tree: &tree,
            assumptions: &assumptions,
        };
        act(&cx)
    }

    fn value_named(
        module: &Module,
        name: &str,
    ) -> Operand {
        let (_, _, function) = module.functions().next().expect("a function");
        let inst = function
            .layout()
            .iter()
            .flat_map(|&block| function.iter_block(block))
            .find(|&inst| {
                function
                    .instruction(inst)
                    .result
                    .is_some_and(|value| function.value(value).name.as_deref() == Some(name))
            })
            .expect("the value");
        Operand::Value(function.instruction(inst).result.expect("a value"))
    }

    /// A pass that edits `%x` and does not `forget_value` it leaves `%x` and
    /// `%y` with the old expressions: the kept `ScalarEvolution` is wrong and
    /// says so; after `forget_value` it is right again.
    #[test]
    fn a_missed_forget_is_caught_and_a_forget_mends_it() {
        let mut module = llrm_mir::parse::module(TEXT).expect("a module");
        let mut se = ScalarEvolution::new();
        let (x, y) = (value_named(&module, "x"), value_named(&module, "y"));
        with_cx(&module, |cx| {
            se.get_scev(cx, y);
            assert_eq!(se.verify(cx), Ok(()), "a fresh cache is right");
        });
        // %x = add %a, 2
        let two = {
            let ty = module.functions().next().unwrap().2.operand_type(&module.context, x).unwrap();
            Operand::Constant(module.context.int(ty, 2))
        };
        let inst = {
            let (_, _, function) = module.functions().next().unwrap();
            let Operand::Value(value) = x else { unreachable!() };
            let llrm_mir::module::ValueDef::Instruction(inst) = function.value(value).def else { unreachable!() };
            inst
        };
        let function = module.function_mut("f").expect("@f").1;
        function.set_operand(inst, 1, two);
        let stale = with_cx(&module, |cx| se.verify(cx));
        assert!(stale.as_ref().is_err_and(|why| why.contains("differ by")), "{stale:?}");
        with_cx(&module, |cx| {
            se.forget_value(cx, x);
            se.get_scev(cx, y);
            assert_eq!(se.verify(cx), Ok(()));
        });
    }

    const SUM: &str = "define i16 @f(i16 %a, i16 %b, i16 %c, i16 %d) {
b0:
  %p = and i16 %a, %b
  %q = and i16 %a, %c
  %s = add i16 %p, %q
  ret i16 %s
}
";

    /// A kept `(%p + %q)` that a fresh `ScalarEvolution` orders `(%q + %p)`
    /// once an edit has made `%p` the more complex operand (the order follows
    /// `CompareValueComplexity` of what the operands are built from) is the
    /// same expression: `lsr` left `scev` "held but stale" on x_dct -O1/-O2
    /// (`kept (%128 + %131 + %105 + %107), now (%105 + %107 + %128 + %131)`)
    /// under `LLRM_CHECK_PRESERVED`. One whose value changed still is stale.
    #[test]
    fn a_kept_sum_in_another_order_is_the_same_expression_and_a_changed_one_is_not() {
        let mut module = llrm_mir::parse::module(SUM).expect("a module");
        let mut se = ScalarEvolution::new();
        let (s, p) = (value_named(&module, "s"), value_named(&module, "p"));
        with_cx(&module, |cx| {
            se.get_scev(cx, s);
            assert_eq!(se.verify_same(cx), Ok(()), "a fresh cache is right");
        });
        let inst_of = |module: &Module, value: Operand| {
            let (_, _, function) = module.functions().next().unwrap();
            let Operand::Value(value) = value else { unreachable!() };
            let llrm_mir::module::ValueDef::Instruction(inst) = function.value(value).def else { unreachable!() };
            inst
        };
        // %p = and %a, %d: after %q = and %a, %c in operand order.
        let d = {
            let (_, _, function) = module.functions().next().unwrap();
            Operand::Value(function.parameters()[3])
        };
        let p_inst = inst_of(&module, p);
        module.function_mut("f").expect("@f").1.set_operand(p_inst, 1, d);
        with_cx(&module, |cx| {
            assert_eq!(se.verify(cx), Ok(()), "the pin's check passes");
            assert_eq!(se.verify_same(cx), Ok(()), "{:?}", se.verify_same(cx));
        });
    }

    /// The other half: a kept expression of a value that changed is stale.
    #[test]
    fn a_kept_expression_whose_value_changed_is_stale_for_the_oracle() {
        let mut module = llrm_mir::parse::module(TEXT).expect("a module");
        let mut se = ScalarEvolution::new();
        let (x, y) = (value_named(&module, "x"), value_named(&module, "y"));
        with_cx(&module, |cx| {
            se.get_scev(cx, y);
        });
        let two = {
            let ty = module.functions().next().unwrap().2.operand_type(&module.context, x).unwrap();
            Operand::Constant(module.context.int(ty, 2))
        };
        let inst = {
            let (_, _, function) = module.functions().next().unwrap();
            let Operand::Value(value) = x else { unreachable!() };
            let llrm_mir::module::ValueDef::Instruction(inst) = function.value(value).def else { unreachable!() };
            inst
        };
        module.function_mut("f").expect("@f").1.set_operand(inst, 1, two);
        let stale = with_cx(&module, |cx| se.verify_same(cx));
        assert!(stale.as_ref().is_err_and(|why| why.contains("kept")), "{stale:?}");
    }

    /// The same function with and without a proof that `%a` fits in 29 bits:
    /// the expressions kept under the proof read `%a /u 4`, a fresh one
    /// without it keeps the round trip through `i29`. The same value.
    fn round_trip(ranged: bool) -> Module {
        let (tag, meta) = if ranged { (", !range !0", "!0 = !{i64 0, i64 536870912}\n") } else { ("", "") };
        llrm_mir::parse::module(&format!(
            "define i64 @f(ptr %p, i64 %r) {{\nb0:\n  %a = load i64, ptr %p{tag}\n  %q = udiv i64 %a, 4\n  %t = trunc i64 %q to i29\n  %z = zext i29 %t to i64\n  %m = mul i64 %z, 4\n  %s = add i64 %m, %r\n  ret i64 %s\n}}\n{meta}"
        ))
        .expect("a module")
    }

    /// `%i` counts down to 0 from `start`, and `%wide` is it in 64 bits, the
    /// limit of the inner loop.
    fn countdown(start: &str) -> Module {
        llrm_mir::parse::module(&format!(
            "define void @f(i32 %n, i32 %other, ptr %p) {{
entry:
  br label %outer
latch:
  %dec = add i32 %i, -1
  br label %outer
outer:
  %i = phi i32 [ {start}, %entry ], [ %dec, %latch ]
  %done = icmp eq i32 %i, 0
  br i1 %done, label %exit, label %body
exit:
  ret void
body:
  %wide = zext i32 %i to i64
  br label %inner
inner:
  %j = phi i64 [ %next, %inner ], [ 0, %body ]
  %low = trunc nuw i64 %j to i32
  store i32 %low, ptr %p, align 4
  %last = icmp eq i64 %j, %wide
  %next = add nuw nsw i64 %j, 1
  br i1 %last, label %latch, label %inner
}}
"
        ))
        .expect("a module")
    }

    /// `loopdeletion left scev held but stale` (arm64 -Os under
    /// `LLRM_CHECK_PRESERVED`): the oracle rebuilt the kept `zext {%n,+,-1}` as
    /// `{(zext %n),+,-1}` and called it another value than the `zext
    /// {%n,+,-1}` a fresh SE holds. Another start is another value.
    #[test]
    fn test_a_kept_extension_that_rebuilds_to_another_form_is_not_stale() {
        let mut se = ScalarEvolution::new();
        let module = countdown("%n");
        with_cx(&module, |cx| {
            se.get_scev(cx, value_named(&module, "wide"));
            assert_eq!(se.verify_same(cx), Ok(()));
        });
        let changed = countdown("%other");
        let verdict = with_cx(&changed, |cx| se.verify_same(cx));
        assert!(verdict.as_ref().is_err_and(|why| why.contains("kept")), "{verdict:?}");
    }

    #[test]
    fn test_an_expression_kept_under_a_range_proof_the_function_lost_is_not_stale() {
        let mut se = ScalarEvolution::new();
        let proved = round_trip(true);
        let s = value_named(&proved, "s");
        with_cx(&proved, |cx| se.get_scev(cx, s));
        let lost = round_trip(false);
        let verdict = with_cx(&lost, |cx| se.verify_same(cx));
        assert_eq!(verdict, Ok(()));
    }

    fn opaque_or_sum(opaque: bool) -> Module {
        let line = if opaque { "call i32 @opaque(i32 %a)" } else { "add i32 %a, 1" };
        llrm_mir::parse::module(&format!(
            "define i32 @f(i32 %a) {{\nb0:\n  %v = {line}\n  %w = add i32 %v, 7\n  ret i32 %w\n}}\n\ndeclare i32 @opaque(i32)\n"
        ))
        .expect("a module")
    }

    /// lsr (x div8_os, frameless -O2) kept `sext i8 {1,+,17}` for a value whose
    /// operand it replaced in place, as the pin does; a fresh SE reads the
    /// value as an unknown. Only a value kept past such a replacement may
    /// be one.
    #[test]
    fn test_a_value_kept_past_a_replaced_operand_may_be_opaque_to_a_fresh_se() {
        let kept = opaque_or_sum(false);
        let fresh = opaque_or_sum(true);
        let mut se = ScalarEvolution::new();
        let v = value_named(&kept, "v");
        with_cx(&kept, |cx| se.get_scev(cx, v));
        let strict = with_cx(&fresh, |cx| se.verify_same(cx));
        assert!(strict.is_err(), "not named as kept past an edit: {strict:?}");
        let Operand::Value(id) = v else { unreachable!() };
        se.kept_past_operand.insert(id);
        assert_eq!(with_cx(&fresh, |cx| se.verify_same(cx)), Ok(()));
    }

    /// The same naming does not excuse a value that changed into another
    /// expression of its own.
    #[test]
    fn test_a_value_kept_past_an_edit_that_changed_it_is_still_stale() {
        let mut module = llrm_mir::parse::module(TEXT).expect("a module");
        let mut se = ScalarEvolution::new();
        let (x, y) = (value_named(&module, "x"), value_named(&module, "y"));
        with_cx(&module, |cx| se.get_scev(cx, y));
        for operand in [x, y] {
            let Operand::Value(id) = operand else { unreachable!() };
            se.kept_past_operand.insert(id);
        }
        let two = {
            let ty = module.functions().next().unwrap().2.operand_type(&module.context, x).unwrap();
            Operand::Constant(module.context.int(ty, 2))
        };
        let inst = {
            let (_, _, function) = module.functions().next().unwrap();
            let Operand::Value(value) = x else { unreachable!() };
            let llrm_mir::module::ValueDef::Instruction(inst) = function.value(value).def else { unreachable!() };
            inst
        };
        module.function_mut("f").expect("@f").1.set_operand(inst, 1, two);
        let stale = with_cx(&module, |cx| se.verify_same(cx));
        assert!(stale.is_err(), "{stale:?}");
    }

    /// A value built over one kept past a replaced operand that a fresh SE
    /// takes as unknown (`trunc %v`) is excused with it.
    #[test]
    fn test_a_value_over_a_kept_opaque_one_is_excused_with_it() {
        let kept = opaque_or_sum(false);
        let fresh = opaque_or_sum(true);
        let mut se = ScalarEvolution::new();
        let (v, w) = (value_named(&kept, "v"), value_named(&kept, "w"));
        with_cx(&kept, |cx| se.get_scev(cx, w));
        let Operand::Value(id) = v else { unreachable!() };
        let before = with_cx(&fresh, |cx| se.verify_same(cx));
        assert!(before.is_err(), "{before:?}");
        se.kept_past_operand.insert(id);
        assert_eq!(with_cx(&fresh, |cx| se.verify_same(cx)), Ok(()));
    }

    /// io_native -O2 (arm64): a kept `1 + %27`, from when `%27` was an unknown
    /// to the SE, is the `{{1,+,1},+,1}` a fresh SE writes once it sees into
    /// `%27`. Not stale; the same sum with another constant is.
    #[test]
    fn test_a_kept_unknown_a_fresh_se_sees_into_is_not_stale() {
        let text = |opaque: bool, add: u32| {
            let def = if opaque { "call i32 @opaque(i32 %a)" } else { "add i32 %a, 5" };
            llrm_mir::parse::module(&format!(
                "define i32 @f(i32 %a) {{\nb0:\n  %v = {def}\n  %w = add i32 %v, {add}\n  ret i32 %w\n}}\n\ndeclare i32 @opaque(i32)\n"
            ))
            .expect("a module")
        };
        let mut se = ScalarEvolution::new();
        let kept = text(true, 1);
        let w = value_named(&kept, "w");
        with_cx(&kept, |cx| se.get_scev(cx, w));
        assert_eq!(with_cx(&text(false, 1), |cx| se.verify_same(cx)), Ok(()));
        let changed = with_cx(&text(false, 2), |cx| se.verify_same(cx));
        assert!(changed.is_err(), "{changed:?}");
    }
}
