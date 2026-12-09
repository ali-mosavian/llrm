//! Atomics where one thread runs the module: LLVM's `LowerAtomicPass`.
//!
//! # How it works
//! An atomic load or store is a plain one. A read-modify-write is a load, the
//! operation and a store; a compare-exchange a load, a compare, a select and a
//! store. A fence stays for the instruction selector's compiler barrier.
//!
//! # Example
//! `%o = atomicrmw add ptr %p, i32 %v seq_cst`
//!
//! ```text
//!   %o = load i32, ptr %p
//!   %new = add i32 %o, %v
//!   store i32 %new, ptr %p
//! ```
//!
//! # Runs
//! Before the pipeline, on a target without atomics (wasm without the
//! `atomics` feature).
//!
//! # See also
//! LLVM's `LowerAtomicPass` and
//! [LowerAtomic.cpp](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/Transforms/Utils/LowerAtomic.cpp),
//! whose `buildAtomicRMWValue` `atomicexpand` shares ([`perform`]).

use llrm_mir::context::{Constant, ConstantKind, Context};
use llrm_mir::edit::Position;
use llrm_mir::module::{Function, GlobalKind, InstId, Module, Operand};
use llrm_mir::opcode::{AtomicInfo, AtomicKind, BinaryOp, Flags, IntPredicate, Opcode, RmwOp};
use llrm_mir::types::TypeId;

/// Every atomic instruction of `module` but a fence, as the instructions one
/// thread needs.
pub fn lowered(module: &mut Module) -> Result<(), String> {
    let mut found: Vec<(usize, InstId, AtomicInfo)> = Vec::new();
    for (at, global) in module.globals.iter().enumerate() {
        let GlobalKind::Function(function) = &global.kind else { continue };
        for (_, inst) in function.walk() {
            if let Opcode::Atomic(info) = function.instruction(inst).opcode
                && info.kind != AtomicKind::Fence
            {
                found.push((at, inst, info));
            }
        }
    }
    let (void, flag) = (module.context.types.void(), module.context.types.int(1));
    for (at, inst, info) in found {
        let GlobalKind::Function(function) = &module.globals[at].kind else { continue };
        let instruction = function.instruction(inst).clone();
        let operands = instruction.operands;
        let poison =
            Operand::Constant(module.context.constant(Constant { ty: instruction.ty, kind: ConstantKind::Poison }));
        let value = match info.kind {
            AtomicKind::Rmw(_) | AtomicKind::CmpXchg { .. } => {
                function.operand_type(&module.context, operands[1]).ok_or("an operand has a type")?
            }
            _ => instruction.ty,
        };
        let GlobalKind::Function(function) = &mut module.globals[at].kind else { continue };
        let place = Position::Before(inst);
        let result = match info.kind {
            AtomicKind::Load => {
                let load = Opcode::Load { align: info.align, volatile: info.volatile };
                Some(emit(function, place, load, value, operands)?)
            }
            AtomicKind::Store => {
                insert(function, place, Opcode::Store { align: info.align, volatile: info.volatile }, void, operands)?;
                None
            }
            // `lowerAtomicRMWInst`: the accesses keep the volatile, not the
            // alignment
            AtomicKind::Rmw(op) => {
                let load = Opcode::Load { align: None, volatile: info.volatile };
                let old = emit(function, place, load, value, vec![operands[0]])?;
                let new = perform(function, &mut module.context, place, op, value, old, operands[1])?;
                let store = Opcode::Store { align: None, volatile: info.volatile };
                insert(function, place, store, void, vec![new, operands[0]])?;
                Some(old)
            }
            // `lowerAtomicCmpXchgInst`: `{ T, i1 }`, the old value and whether
            // it was the expected one
            AtomicKind::CmpXchg { .. } => {
                let load = Opcode::Load { align: info.align, volatile: info.volatile };
                let old = emit(function, place, load, value, vec![operands[0]])?;
                let equal = emit(function, place, Opcode::ICmp(IntPredicate::Eq), flag, vec![old, operands[1]])?;
                let new = emit(function, place, Opcode::Select, value, vec![equal, operands[2], old])?;
                let store = Opcode::Store { align: info.align, volatile: info.volatile };
                insert(function, place, store, void, vec![new, operands[0]])?;
                let first = emit(function, place, Opcode::InsertValue(vec![0]), instruction.ty, vec![poison, old])?;
                Some(emit(function, place, Opcode::InsertValue(vec![1]), instruction.ty, vec![first, equal])?)
            }
            AtomicKind::Fence => continue,
        };
        if let (Some(old), Some(new)) = (instruction.result, result) {
            function.replace_all_uses_with(old, new);
        }
        function.erase(inst).map_err(|why| why.to_string())?;
    }
    Ok(())
}

fn insert(
    function: &mut Function,
    at: Position,
    opcode: Opcode,
    ty: TypeId,
    operands: Vec<Operand>,
) -> Result<InstId, String> {
    let inst = function.create_instruction(opcode, ty, operands, Flags::default(), None);
    function.insert(inst, at).map_err(|why| why.to_string())?;
    Ok(inst)
}

fn emit(
    function: &mut Function,
    at: Position,
    opcode: Opcode,
    ty: TypeId,
    operands: Vec<Operand>,
) -> Result<Operand, String> {
    let inst = insert(function, at, opcode, ty, operands)?;
    Ok(Operand::Value(function.instruction(inst).result.ok_or("a result")?))
}

/// `buildAtomicRMWValue`: the value `op` stores, from the one loaded.
pub(crate) fn perform(
    function: &mut Function,
    context: &mut Context,
    at: Position,
    op: RmwOp,
    ty: TypeId,
    loaded: Operand,
    value: Operand,
) -> Result<Operand, String> {
    let pair = vec![loaded, value];
    let binary = |function: &mut Function, op| emit(function, at, Opcode::Binary(op), ty, pair.clone());
    let pick = |function: &mut Function, context: &mut Context, predicate| {
        let flag = context.types.int(1);
        let test = emit(function, at, Opcode::ICmp(predicate), flag, pair.clone())?;
        emit(function, at, Opcode::Select, ty, vec![test, loaded, value])
    };
    match op {
        RmwOp::Xchg => Ok(value),
        RmwOp::Add => binary(function, BinaryOp::Add),
        RmwOp::Sub => binary(function, BinaryOp::Sub),
        RmwOp::And => binary(function, BinaryOp::And),
        RmwOp::Or => binary(function, BinaryOp::Or),
        RmwOp::Xor => binary(function, BinaryOp::Xor),
        RmwOp::Nand => {
            let both = binary(function, BinaryOp::And)?;
            let ones = Operand::Constant(context.constant(Constant { ty, kind: ConstantKind::Int(u128::MAX) }));
            emit(function, at, Opcode::Binary(BinaryOp::Xor), ty, vec![both, ones])
        }
        RmwOp::Max => pick(function, context, IntPredicate::Sgt),
        RmwOp::Min => pick(function, context, IntPredicate::Sle),
        RmwOp::UMax => pick(function, context, IntPredicate::Ugt),
        RmwOp::UMin => pick(function, context, IntPredicate::Ule),
    }
}

#[cfg(test)]
#[path = "loweratomic_tests.rs"]
mod tests;
