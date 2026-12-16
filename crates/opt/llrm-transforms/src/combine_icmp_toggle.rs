//! A range test over a value that is first moved by one power of two when it
//! lies in a range: the test sees only the bit, so the select goes.
//!
//! DEVIATE TOGGLE-RANGE (beyond the pin, which keeps the select): gcc folds
//! the same shape. Owner arm64-deviate, review 2027-01-14, exit 2027-03-13;
//! row `TOGGLE-RANGE`.
//!
//! With `K = 2^m` and the tested interval `S = [b, b + n)`:
//!
//! - down: `x + select(ult(x - (b+K), n), -(b+K), -b)` is in `S` exactly when
//!   `(x & ~K)` is, if `S` has bit `m` clear throughout and does not wrap;
//! - up: the dual with `x | K`, `S` having bit `m` set throughout.
//!
//! Inside the select's range `x - K == x & ~K`; outside it with bit `m` clear
//! nothing differs; outside it with bit `m` set both sides are false.
//!
//! # Example
//! ```text
//! %t = add i8 %x, -97
//! %c = icmp ult i8 %t, 26
//! %s = select i1 %c, i8 -97, i8 -65          %m = and i8 %x, -33
//! %y = add i8 %s, %x                  ==>    %s = add i8 %m, -65
//! %r = icmp ult i8 %y, 26                    %r = icmp ult i8 %s, 26
//! ```

use llrm_mir::context::mask;
use llrm_mir::module::{InstId, Operand};
use llrm_mir::opcode::{BinaryOp, Flags, IntPredicate};
use llrm_mir::valuetracking::pattern;

use crate::combine::{Combiner, Visit};
use crate::combine_shared::{binop, has_one_use, query};

/// The widest integer the guard's arithmetic holds.
const MAX_BITS: u32 = 64;

/// Which way the select moves the value.
#[derive(Clone, Copy, PartialEq)]
enum Toggle {
    /// Subtracts `K`: the mask clears bit `m`.
    Clear,
    /// Adds `K`: the mask sets bit `m`.
    Set,
}

/// `icmp ult (add x, select(c, A, B)), n` with `c` `icmp ult (add x, A), n`,
/// as a masked range test when the guard in the module doc holds.
pub(crate) fn fold_icmp_toggle_range(
    c: &mut Combiner,
    inst: InstId,
    pred: IntPredicate,
    op0: Operand,
    op1: Operand,
) -> Option<Visit> {
    if pred != IntPredicate::Ult || !has_one_use(c, op0) {
        return None;
    }
    let ty = c.type_of(op0);
    let bits = c.context.types.int_bits(ty).filter(|&bits| bits <= MAX_BITS)?;
    let m = mask(bits);
    let (x, a, b, n) = {
        let q = query(c, Some(inst));
        let (n, _) = pattern::apint(&q, op1)?;
        let (left, right, _) = binop(&q, op0, BinaryOp::Add)?;
        let shape = |select: Operand, x: Operand| {
            let (_, _, cond, arm_a, arm_b) = pattern::select(&q, select)?;
            let (a, _) = pattern::apint(&q, arm_a)?;
            let (b, _) = pattern::apint(&q, arm_b)?;
            let (_, _, cmp, probe, limit) = pattern::icmp(&q, cond)?;
            let (probed, offset, _) = binop(&q, probe, BinaryOp::Add)?;
            let (offset, _) = pattern::apint(&q, offset)?;
            let (limit, _) = pattern::apint(&q, limit)?;
            (cmp.pred == IntPredicate::Ult && probed == x && offset == a && limit == n)
                .then_some((select, cond, a, b))
        };
        let (select, cond, a, b, x) = match shape(left, right) {
            Some((select, cond, a, b)) => (select, cond, a, b, right),
            None => {
                let (select, cond, a, b) = shape(right, left)?;
                (select, cond, a, b, left)
            }
        };
        if !has_one_use(c, select) || !has_one_use(c, cond) {
            return None;
        }
        (x, a, b, n)
    };
    if n == 0 || n > m {
        return None;
    }
    // `-A` and `-B` as the numbers the interval is made of.
    let lo = a.wrapping_neg() & m;
    let start = b.wrapping_neg() & m;
    let (toggle, k) = if (b.wrapping_sub(a) & m).is_power_of_two() {
        (Toggle::Clear, b.wrapping_sub(a) & m)
    } else if (a.wrapping_sub(b) & m).is_power_of_two() {
        (Toggle::Set, a.wrapping_sub(b) & m)
    } else {
        return None;
    };
    let span = 2 * k;
    let inside = start % span;
    let holds = match toggle {
        Toggle::Clear => lo == start + k && start + k + n <= m + 1 && inside + n <= k,
        Toggle::Set => lo + k == start && start + n <= m + 1 && inside >= k && inside + n <= span,
    };
    if !holds {
        return None;
    }
    let (op, bit) = match toggle {
        Toggle::Clear => (BinaryOp::And, !k & m),
        Toggle::Set => (BinaryOp::Or, k),
    };
    let bit = c.int(ty, bit);
    let toggled = c.create_binop(inst, op, x, bit, Flags::default());
    let offset = c.int(ty, b);
    let moved = c.create_add(inst, toggled, offset);
    Some(c.replace_with_icmp(inst, IntPredicate::Ult, [moved, op1], Flags::default()))
}

#[cfg(test)]
#[path = "combine_icmp_toggle_tests.rs"]
mod tests;
