//! A sum of `select`s with constant arms and `zext`s of `i1`, merged by the
//! condition they read.
//!
//! DEVIATE SELECT-SUM (owner m68k, exit 2026-12-31): the pin has no such fold.
//! `SimplifySelectsFeedingBinaryOp` needs two selects of one condition as the
//! two operands of one binary operator, which an add chain never gives it.
//! `(a<b) + 2*(a<=b) + 4*(a>b) + 8*(a>=b)` stays eight terms in the pin;
//! gcc adds one constant per outcome of the compare.
//!
//! # How it works
//! At an `add`, [`fold_select_sum`] reads the one-use `add` chain under it
//! (at most [`LEAVES`] leaves). A leaf is a one-use `select c, K1, K2`,
//! `zext c` or `sext c`. Leaves of one `icmp` pair (either operand order,
//! one signedness) read the pair's three outcomes (less, equal, greater): the
//! group's value per outcome is the sum of its leaves', and the group is one
//! or two selects over compares the leaves already made. Leaves of one other
//! condition become one select. The chain is rebuilt from what was not merged
//! and the merged values.
//!
//! # Example
//! ```text
//! %p = icmp ult i32 %a, %b        %p = icmp ult i32 %a, %b
//! %q = icmp ugt i32 %a, %b        %q = icmp ugt i32 %a, %b
//! %x = zext i1 %p to i32          %i = select i1 %q, i32 12, i32 10
//! %y = select i1 %q, i32 4, i32 0 ==>  %s = select i1 %p, i32 3, i32 %i
//! %z = select i1 %p, i32 0, i32 8
//! %s1 = add i32 %x, %y
//! %s = add i32 %s1, %z
//! ```

use llrm_mir::context::mask;
use llrm_mir::module::{InstId, Operand};
use llrm_mir::opcode::{BinaryOp, CastOp, IntPredicate, Opcode};
use llrm_mir::valuetracking::pattern;

use crate::combine::{Combiner, Visit};
use crate::combine_shared::{has_one_use, query};

/// The most leaves one sum reads: the cost per `add` visited is constant.
const LEAVES: usize = 16;

const LESS: u8 = 1;
const EQUAL: u8 = 2;
const GREATER: u8 = 4;
const OUTCOMES: [u8; 3] = [LESS, EQUAL, GREATER];

/// A one-use term that is `on_true` where `cond` holds, else `on_false`.
#[derive(Clone, Copy)]
struct Leaf {
    value: Operand,
    cond: Operand,
    on_true: u128,
    on_false: u128,
}

/// Where the compare is true, as outcomes of its first operand against its
/// second.
fn outcomes(pred: IntPredicate) -> u8 {
    match pred {
        IntPredicate::Ult | IntPredicate::Slt => LESS,
        IntPredicate::Ule | IntPredicate::Sle => LESS | EQUAL,
        IntPredicate::Ugt | IntPredicate::Sgt => GREATER,
        IntPredicate::Uge | IntPredicate::Sge => GREATER | EQUAL,
        IntPredicate::Eq => EQUAL,
        IntPredicate::Ne => LESS | GREATER,
    }
}

/// `Some(signed)` for an ordering compare; an equality reads either.
fn signedness(pred: IntPredicate) -> Option<bool> {
    (!matches!(pred, IntPredicate::Eq | IntPredicate::Ne)).then(|| pred.is_signed())
}

/// The leaves of the `add` chain under `root` and the operands that are not
/// leaves, in order.
struct Chain {
    leaves: Vec<Leaf>,
    others: Vec<Operand>,
}

fn leaf_of(
    c: &Combiner,
    value: Operand,
    width: u32,
) -> Option<Leaf> {
    if !has_one_use(c, value) {
        return None;
    }
    let q = query(c, None);
    if let Some((_, _, cond, on_true, on_false)) = pattern::select(&q, value) {
        let (t, w) = pattern::apint(&q, on_true)?;
        let (f, _) = pattern::apint(&q, on_false)?;
        return (w == width && c.context.types.int_bits(c.type_of(cond)) == Some(1)).then_some(Leaf {
            value,
            cond,
            on_true: t,
            on_false: f,
        });
    }
    for (op, one) in [(CastOp::ZExt, 1), (CastOp::SExt, mask(width))] {
        if let Some((_, _, source)) = pattern::cast(&q, value, op) {
            return (c.context.types.int_bits(c.type_of(source)) == Some(1)).then_some(Leaf {
                value,
                cond: source,
                on_true: one,
                on_false: 0,
            });
        }
    }
    None
}

fn read_chain(
    c: &Combiner,
    root: InstId,
    width: u32,
) -> Option<Chain> {
    let mut chain = Chain { leaves: Vec::new(), others: Vec::new() };
    let mut pending = vec![root];
    let mut visited = 0;
    while let Some(node) = pending.pop() {
        visited += 1;
        if visited > LEAVES {
            return None;
        }
        // Operands pop in reverse, so push the second first.
        for &operand in c.function.instruction(node).operands.iter().rev() {
            let inner = c
                .definition_of(operand)
                .filter(
                    |&def| has_one_use(c, operand)
                        && c.function.instruction(def).opcode == Opcode::Binary(BinaryOp::Add)
                        && c.function.instruction(def).ty == c.function.instruction(root).ty,
                );
            match inner {
                Some(def) => pending.push(def),
                None => match leaf_of(c, operand, width) {
                    Some(leaf) => chain.leaves.push(leaf),
                    None => chain.others.push(operand),
                },
            }
        }
    }
    Some(chain)
}

/// What a compare of one operand pair says of a leaf.
struct Compare {
    a: Operand,
    b: Operand,
    /// Where the leaf's condition holds, as outcomes of `a` against `b`.
    mask: u8,
    signed: Option<bool>,
}

fn compare_of(
    c: &Combiner,
    cond: Operand,
) -> Option<Compare> {
    let (_, _, pred, a, b) = pattern::icmp(&query(c, None), cond)?;
    let pred = pred.pred;
    c.context.types.int_bits(c.type_of(a))?;
    Some(Compare { a, b, mask: outcomes(pred), signed: signedness(pred) })
}

/// The compares one pair of values has in a sum.
struct Pair {
    a: Operand,
    b: Operand,
    signed: Option<bool>,
    /// The leaves reading the pair, each with where its compare holds.
    members: Vec<(usize, u8, Operand)>,
}

/// The mask of `compare` as outcomes of `pair.a` against `pair.b`.
fn mask_in(
    pair: &Pair,
    compare: &Compare,
) -> Option<u8> {
    let compatible = pair.signed.is_none() || compare.signed.is_none() || pair.signed == compare.signed;
    if !compatible {
        return None;
    }
    if (compare.a, compare.b) == (pair.a, pair.b) {
        return Some(compare.mask);
    }
    if (compare.a, compare.b) == (pair.b, pair.a) {
        // Swapped: less and greater trade places.
        let swapped = (compare.mask & EQUAL)
            | if compare.mask & LESS != 0 { GREATER } else { 0 }
            | if compare.mask & GREATER != 0 { LESS } else { 0 };
        return Some(swapped);
    }
    None
}

/// How a merged pair is built: the selects, outermost first, each a
/// condition and the value where it holds, then the value left over.
struct Plan {
    selects: Vec<(Operand, u128)>,
    rest: u128,
}

/// A plan for the pair's table of values per outcome, over the compares its
/// leaves made, or `None` when they cannot tell the outcomes apart.
fn plan_of(
    table: [u128; 3],
    members: &[(usize, u8, Operand)],
) -> Option<Plan> {
    let on = |mask: u8| -> Option<u128> {
        let mut values = OUTCOMES.iter().zip(table).filter(|(bit, _)| mask & **bit != 0).map(|(_, v)| v);
        let first = values.next()?;
        values.all(|v| v == first).then_some(first)
    };
    let mut cands: Vec<(u8, Operand)> = Vec::new();
    for &(_, mask, cond) in members {
        if !cands.iter().any(|&(m, _)| m == mask) {
            cands.push((mask, cond));
        }
    }
    if table[0] == table[1] && table[1] == table[2] {
        return Some(Plan { selects: Vec::new(), rest: table[0] });
    }
    for &(m1, c1) in &cands {
        let Some(v1) = on(m1) else { continue };
        let rest1 = 7 & !m1;
        if let Some(rest) = on(rest1) {
            return Some(Plan { selects: vec![(c1, v1)], rest });
        }
        for &(m2, c2) in &cands {
            let part = m2 & rest1;
            let rest = rest1 & !m2;
            if part == 0 || rest == 0 {
                continue;
            }
            if let (Some(v2), Some(rest)) = (on(part), on(rest)) {
                return Some(Plan { selects: vec![(c1, v1), (c2, v2)], rest });
            }
        }
    }
    None
}

/// `visitAdd`'s fold of a chain of selects: see the module header.
pub(crate) fn fold_select_sum(
    c: &mut Combiner,
    inst: InstId,
) -> Option<Visit> {
    let ty = c.function.instruction(inst).ty;
    let width = c.context.types.int_bits(ty).filter(|&w| w > 1)?;
    // Only the top of a chain: its user is not an add that reads it alone.
    if let Some(result) = c.function.instruction(inst).result
        && let Some(only) = c.function.users(result).only()
        && c.function.instruction(only.user).opcode == Opcode::Binary(BinaryOp::Add)
        && c.function.instruction(only.user).ty == ty
    {
        return None;
    }
    let chain = read_chain(c, inst, width)?;
    if chain.leaves.len() < 2 {
        return None;
    }
    let wrap = mask(width);

    // Group the leaves.
    let mut pairs: Vec<Pair> = Vec::new();
    let mut plain: Vec<(Operand, Vec<usize>)> = Vec::new();
    for (at, leaf) in chain.leaves.iter().enumerate() {
        let joined = compare_of(c, leaf.cond).and_then(|compare| {
            let found = pairs.iter().position(|pair| mask_in(pair, &compare).is_some());
            let at_pair = found.unwrap_or_else(|| {
                pairs.push(Pair { a: compare.a, b: compare.b, signed: None, members: Vec::new() });
                pairs.len() - 1
            });
            let mask = mask_in(&pairs[at_pair], &compare)?;
            pairs[at_pair].signed = pairs[at_pair].signed.or(compare.signed);
            pairs[at_pair].members.push((at, mask, leaf.cond));
            Some(())
        });
        if joined.is_none() {
            match plain.iter_mut().find(|(cond, _)| *cond == leaf.cond) {
                Some((_, members)) => members.push(at),
                None => plain.push((leaf.cond, vec![at])),
            }
        }
    }

    // What merges: (leaves taken, the plan per group).
    let mut taken = vec![false; chain.leaves.len()];
    let mut merged: Vec<(Option<(Operand, u128, u128)>, Option<Plan>)> = Vec::new();
    for pair in &pairs {
        if pair.members.len() < 2 {
            continue;
        }
        let mut table = [0u128; 3];
        for (slot, bit) in OUTCOMES.iter().enumerate() {
            for &(at, mask, _) in &pair.members {
                let leaf = &chain.leaves[at];
                table[slot] = table[slot].wrapping_add(if mask & bit != 0 { leaf.on_true } else { leaf.on_false });
            }
            table[slot] &= wrap;
        }
        let Some(plan) = plan_of(table, &pair.members) else { continue };
        for &(at, ..) in &pair.members {
            taken[at] = true;
        }
        merged.push((None, Some(plan)));
    }
    for (cond, members) in &plain {
        if members.len() < 2 {
            continue;
        }
        let (mut on_true, mut on_false) = (0u128, 0u128);
        for &at in members {
            on_true = on_true.wrapping_add(chain.leaves[at].on_true);
            on_false = on_false.wrapping_add(chain.leaves[at].on_false);
            taken[at] = true;
        }
        merged.push((Some((*cond, on_true & wrap, on_false & wrap)), None));
    }
    if merged.is_empty() {
        return None;
    }

    // Build: what stayed, then each merged value.
    let mut terms: Vec<Operand> = chain.others.clone();
    for (at, leaf) in chain.leaves.iter().enumerate() {
        if !taken[at] {
            terms.push(leaf.value);
        }
    }
    for (plain, plan) in merged {
        let value = match (plain, plan) {
            (Some((cond, on_true, on_false)), _) => {
                let (t, f) = (c.int(ty, on_true), c.int(ty, on_false));
                c.create_select(inst, cond, t, f)
            }
            (None, Some(plan)) => {
                let mut value = c.int(ty, plan.rest);
                for &(cond, on_true) in plan.selects.iter().rev() {
                    let t = c.int(ty, on_true);
                    value = c.create_select(inst, cond, t, value);
                }
                value
            }
            (None, None) => unreachable!("a merge is plain or planned"),
        };
        terms.push(value);
    }
    let mut sum = terms[0];
    for &term in &terms[1..] {
        sum = c.create_add(inst, sum, term);
    }
    Some(Visit::Replace(sum))
}

#[cfg(test)]
#[path = "combine_select_sum_tests.rs"]
mod tests;
