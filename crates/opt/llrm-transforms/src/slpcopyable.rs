//! `SLPVectorizer`'s copyable elements: a bundle whose lanes are not all one
//! operation is still one vector operation when the lanes that are another
//! value stand as `value op identity` (the idempotent operand), and the scalar
//! of such a lane stays.
//!
//! # How it works
//! `buildInstructionsState` (l.11087) first asks `getSameOpcode`; where the
//! lanes differ and `VectorizeCopyableElements` holds,
//! `findAndSetMainInstruction` (l.10479) picks the operation most lanes are,
//! among the `isSupportedOpcode` ones (l.10451), and every lane that is not
//! that operation is a copyable
//! element (`InstructionsState::isCopyableElement`,
//! `SLPCompatibilityAnalysis.cpp` l.546). A copyable lane reads `(value,
//! identity)`: `getBinOpIdentity` (`ConstantExpr`), 0 for add, sub, or, xor and
//! the shifts, 1 for mul and the divides, all-ones for and.
//!
//! # Runs
//! Under `slptree`, where a bundle's lanes are not one opcode.
//!
//! # Used by
//! `slptree`.
//!
//! # Example
//! The lanes `[%ld, %a + %b, %c + %d, %e + %f]` are one `add`, lane 0 reading
//! `(%ld, 0)`.
//!
//! ```text
//! [load, add, add, add]  =>  add <4 x i32> [%ld, %a, %c, %e], [0, %b, %d, %f]
//! ```

use llrm_mir::{
    Opcode,
    module::{Function, InstId, Operand},
    opcode::BinaryOp,
};

/// `isSupportedOpcode` (l.10451), the integer operations: the ones a copyable
/// lane can be the identity of.
pub(crate) fn supported_main_op(op: BinaryOp) -> bool {
    identity(op).is_some()
}

/// `getBinOpIdentity(op, ty, AllowRHSConstant)`: the right operand that leaves
/// the left one unchanged, as an integer of the lane's width (all-ones is -1).
/// Keyed by the operation: another operation plugs in as one more row.
pub(crate) fn identity(op: BinaryOp) -> Option<i128> {
    use BinaryOp::*;
    match op {
        Add | Sub | Or | Xor | Shl | LShr | AShr => Some(0),
        Mul | UDiv | SDiv => Some(1),
        And => Some(-1),
        _ => None,
    }
}

/// The operation of an instruction lane that `isSupportedOpcode` accepts.
fn binary_of(
    function: &Function,
    inst: InstId,
) -> Option<BinaryOp> {
    match function.instruction(inst).opcode {
        Opcode::Binary(op) if supported_main_op(op) => Some(op),
        _ => None,
    }
}

/// `findAndSetMainInstruction`'s choice among the instruction lanes of one
/// block: the operation the most lanes are (the first of a tie), leaving out
/// an operation one of whose lanes is an operand of another lane (it cannot be
/// scheduled with it).
pub(crate) fn find_main(
    function: &Function,
    insts: &[Option<InstId>],
) -> Option<BinaryOp> {
    let mut candidates: Vec<(BinaryOp, Vec<InstId>)> = Vec::new();
    for inst in insts.iter().flatten() {
        let Some(op) = binary_of(function, *inst) else { continue };
        match candidates.iter_mut().find(|(one, _)| *one == op) {
            Some((_, found)) => found.push(*inst),
            None => candidates.push((op, vec![*inst])),
        }
    }
    let operands: Vec<InstId> = insts
        .iter()
        .flatten()
        .flat_map(|inst| function.instruction(*inst).operands.iter())
        .filter_map(|operand| match operand {
            Operand::Value(value) => match function.value(*value).def {
                llrm_mir::module::ValueDef::Instruction(def) => Some(def),
                _ => None,
            },
            _ => None,
        })
        .collect();
    let mut best: Option<(BinaryOp, usize)> = None;
    for (op, found) in &candidates {
        if found.iter().any(|inst| operands.contains(inst)) {
            continue;
        }
        if best.is_none_or(|(_, count)| found.len() > count) {
            best = Some((*op, found.len()));
        }
    }
    best.map(|(op, _)| op)
}

/// `buildInstructionsState`, `VL > 2` (l.11257): a bundle with fewer copyable
/// lanes than half its width is kept as copyable without the operand checks
/// that follow (l.11258-11330).
pub(crate) fn kept_without_operand_checks(
    lanes: usize,
    copyable: usize,
) -> bool {
    copyable < lanes / 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_identity_of_an_operation_leaves_its_left_operand_unchanged() {
        assert_eq!(identity(BinaryOp::Add), Some(0));
        assert_eq!(identity(BinaryOp::Shl), Some(0));
        assert_eq!(identity(BinaryOp::Mul), Some(1));
        assert_eq!(identity(BinaryOp::And), Some(-1));
        assert_eq!(identity(BinaryOp::FMul), None);
    }

    #[test]
    fn fewer_than_half_the_lanes_copyable_is_kept_unchecked() {
        assert!(kept_without_operand_checks(4, 1));
        assert!(!kept_without_operand_checks(4, 2));
        assert!(!kept_without_operand_checks(2, 1));
    }
}
