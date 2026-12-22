//! The copies of a wasm function joined by the shared, translated
//! `RegisterCoalescer`, through the spike machine function.
//!
//! wasm's virtual registers become `MFunction` values of four classes, each
//! with one register that only tags the value type, so a join needs equal
//! types; no pass may read them as a register file. The translated coalescer
//! runs over the converted `LirBody`; the joins it made come back as its
//! join map, and the wasm function is renamed to match.
//!
//! The converted function's instruction names are the pin's opcode names, and
//! the flags the coalescer reads (`isTerminator`, `isBarrier`, `isCall`,
//! `mayLoad`, `mayStore`, `hasUnmodeledSideEffects`, `isAsCheapAsAMove`,
//! `isTriviallyReMaterializable`, `isCommutable`) are the generated
//! instruction description's, the one the other machine passes read.

use llrm_lir::registers::{RegId, Regs};
use llrm_spike_mf::mfunc::Block;
use llrm_spike_mf::regalloc::Target;
use llrm_spike_mf::tolir::to_lir;
use llrm_spike_mf::{Inst as MInst, Kind, MFunction, Operand as MOperand, Reg};

use crate::dagisel::generated::instrinfo::{desc, flag};
use crate::mir::{Function, Inst, Operand, VReg, ValType, is_copy};
use crate::{REGISTER_INFO, reg};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Class {
    I32,
    I64,
    F32,
    F64,
}

pub struct WasmLocals;

impl Target for WasmLocals {
    type Class = Class;

    fn meet(
        one: Class,
        other: Class,
    ) -> Option<Class> {
        (one == other).then_some(one)
    }

    fn any() -> Class {
        Class::I32
    }

    fn candidates(class: Class) -> Vec<RegId> {
        vec![match class {
            Class::I32 => reg::WI32,
            Class::I64 => reg::WI64,
            Class::F32 => reg::WF32,
            Class::F64 => reg::WF64,
        }]
    }

    fn view(
        root: RegId,
        _class: Class,
    ) -> RegId {
        root
    }

    fn root(register: RegId) -> RegId {
        REGISTER_INFO.root(register)
    }

    fn reserved(root: RegId) -> bool {
        root == reg::SP32 || root == reg::SP64 || root == reg::FP32 || root == reg::FP64
    }

    fn caller_saved() -> Vec<RegId> {
        Vec::new()
    }

    /// `WebAssemblySubtarget::enableMachineScheduler` is false, and with it
    /// `enableJoinGlobalCopies`: one top-down list per block.
    fn joins_global_copies() -> bool {
        false
    }
}

fn class(ty: ValType) -> Class {
    match ty {
        ValType::I32 => Class::I32,
        ValType::I64 => Class::I64,
        ValType::F32 => Class::F32,
        ValType::F64 => Class::F64,
    }
}

pub(crate) fn name_of(opcode: u16) -> &'static str {
    use crate::dagisel::opcode_names::OPCODE_NAMES;
    OPCODE_NAMES.binary_search_by_key(&opcode, |&(id, _)| id).map_or("UNNAMED", |at| OPCODE_NAMES[at].1)
}

/// The function as the spike machine function: no phis (wasm's are gone by
/// now), operands in their order.
fn convert(f: &Function) -> MFunction<Class> {
    let mut out = MFunction::new(&f.name);
    out.classes = f.vregs.iter().map(|ty| class(*ty)).collect();
    for (at, insts) in f.blocks.iter().enumerate() {
        let mut block = Block { id: at as u32, ..Block::default() };
        for inst in insts {
            let operands = inst
                .operands
                .iter()
                .map(|operand| match *operand {
                    Operand::Def(r) => MOperand::Def(Reg::Virt(r)),
                    Operand::Use(r) => MOperand::Use(Reg::Virt(r)),
                    Operand::Imm(v) => MOperand::Imm(v),
                    Operand::Sym(s) => MOperand::Symbol(f.symbols[s as usize].0.clone(), f.symbols[s as usize].1),
                    Operand::Block(b) => MOperand::Block(b),
                    Operand::Frame(i) => MOperand::Frame(i),
                    Operand::F32(bits) => MOperand::Imm(i64::from(bits)),
                    Operand::F64(bits) => MOperand::Imm(bits as i64),
                })
                .collect();
            let mut made = if is_copy(inst.opcode) {
                let mut copy = MInst::new(Kind::Copy, operands);
                copy.cheap_as_move = true;
                copy
            } else if inst.opcode == crate::mir::IMPLICIT_DEF {
                MInst::new(Kind::Op(llrm_codegen::processimpdefs::IMPLICIT_DEF), operands)
            } else {
                MInst::new(Kind::Op(name_of(inst.opcode)), operands)
            };
            if let Some(d) = desc(inst.opcode) {
                made.terminator = d.flags & flag::TERMINATOR != 0;
                made.barrier = d.flags & flag::BARRIER != 0;
                made.call = d.flags & flag::CALL != 0;
                made.may_load = d.may_load();
                made.may_store = d.may_store();
                made.side_effects = d.has(flag::UNMODELED_SIDE_EFFECTS);
                made.cheap_as_move |= d.has(flag::CHEAP_AS_A_MOVE);
                made.rematerializable = d.has(flag::REMATERIALIZABLE);
                made.commutable = d.has(flag::COMMUTABLE);
            }
            block.insts.push(made);
        }
        out.blocks.push(block);
    }
    out
}

/// Joins the copies of `f`; the number of values it joined.
pub fn coalesce(f: &mut Function) -> usize {
    if llrm_support::env_set("LLRM_WASM_MIR") {
        eprintln!("{}", dump(f));
    }
    let machine = convert(f);
    let registers = Regs(&REGISTER_INFO);
    let mut converted = match to_lir::<WasmLocals>(&machine, registers) {
        Ok(converted) => converted,
        Err(why) => {
            if llrm_support::env_set("LLRM_WASM_COALESCE_DEBUG") {
                eprintln!("{}: not converted: {why}", f.name);
            }
            return 0;
        }
    };
    converted.coalesce(registers, false);
    // The coalescer erases an `IMPLICIT_DEF` whose value a join overlaps, and
    // a copy the join made redundant (`CR_Erase`: the register already holds
    // the value, or the copy is dead); the instruction must go too, or its
    // zero is written into the register the join gave to the live value, or
    // the redundant copy is kept as a store nothing reads. Where it
    // rematerializes a constant for a copy (`reMaterializeDef`), a clone of
    // the definition, under its `at`, defines the copy's value: the clone
    // takes the copy's place, and the definition goes if nothing else reads it.
    let map = converted.joined();
    let rename = |r: VReg| -> VReg { map.survivor(r + 1) - 1 };
    let mut kept = llrm_support::hash::HashSet::<(usize, usize)>::default();
    // The clones by the block and the kept instruction each follows: where the
    // copy it replaced stood.
    let mut clones = llrm_support::hash::HashMap::<(usize, Option<usize>), Vec<Inst>>::default();
    for (at, block) in converted.body.blocks.iter().enumerate() {
        let mut after = None;
        for insn in block.insns.iter() {
            let Some(&origin) = converted.origin.get((insn.at / 2) as usize) else { continue };
            let inst = &f.blocks[origin.0][origin.1];
            match (&insn.defines[..], inst.defs().next()) {
                (&[value], Some(defined)) if rename(value - 1) != rename(defined) => {
                    let mut clone = inst.clone();
                    for operand in &mut clone.operands {
                        if let Operand::Def(r) = operand {
                            *r = rename(value - 1);
                        }
                    }
                    clones.entry((at, after)).or_default().push(clone);
                }
                _ => {
                    kept.insert(origin);
                    // a copy the coalescer hoisted here stays where it was
                    if origin.0 == at {
                        after = Some(origin.1);
                    }
                }
            }
        }
    }
    let converted_all: llrm_support::hash::HashSet<(usize, usize)> = converted.origin.iter().copied().collect();
    for (at, block) in f.blocks.iter_mut().enumerate() {
        let insts = std::mem::take(block);
        block.extend(clones.remove(&(at, None)).into_iter().flatten());
        for (position, inst) in insts.into_iter().enumerate() {
            let here = (at, position);
            let erasable = inst.opcode == crate::mir::IMPLICIT_DEF
                || is_copy(inst.opcode)
                || desc(inst.opcode).is_some_and(|d| d.has(flag::REMATERIALIZABLE));
            if !erasable || !converted_all.contains(&here) || kept.contains(&here) {
                block.push(inst);
            }
            block.extend(clones.remove(&(at, Some(position))).into_iter().flatten());
        }
    }
    let mut joined = 0;
    for block in f.blocks.iter_mut() {
        for inst in block.iter_mut() {
            for operand in inst.operands.iter_mut() {
                match operand {
                    Operand::Def(r) | Operand::Use(r) => {
                        let new = rename(*r);
                        joined += usize::from(new != *r);
                        *r = new;
                    }
                    _ => {}
                }
            }
        }
        block.retain(|inst| {
            !(is_copy(inst.opcode)
                && matches!(
                    (inst.operands.first(), inst.operands.get(1)),
                    (Some(Operand::Def(a)), Some(Operand::Use(b))) if a == b
                ))
        });
    }
    if llrm_support::env_set("LLRM_WASM_MIR") {
        eprintln!("after:\n{}", dump(f));
    }
    joined
}

/// The function's blocks as text, for `LLRM_WASM_MIR`.
pub fn dump(f: &Function) -> String {
    let mut out = format!("function {}\n", f.name);
    for (at, insts) in f.blocks.iter().enumerate() {
        out.push_str(&format!("bb.{at}: succs {:?}\n", f.succs[at]));
        for inst in insts {
            let operands: Vec<String> = inst
                .operands
                .iter()
                .map(|o| match o {
                    Operand::Def(r) => format!("def %{r}"),
                    Operand::Use(r) => format!("%{r}"),
                    Operand::Imm(v) => format!("{v}"),
                    Operand::Block(b) => format!("bb.{b}"),
                    other => format!("{other:?}"),
                })
                .collect();
            out.push_str(&format!("    {} {}\n", name_of(inst.opcode), operands.join(", ")));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dagisel::generated::ids::opcode as op;
    use crate::mir::Inst;

    /// `%b = COPY %a; %c = ADD %b, %b; RETURN %c`: `%a` dies at the copy, so
    /// the copy is one register.
    fn function(second_use_of_a: bool) -> Function {
        let mut f = Function::default();
        for _ in 0..4 {
            f.new_vreg(ValType::I32);
        }
        let (a, b, c) = (0, 1, 2);
        let mut insts = vec![
            Inst::new(op::CONST_I32, &[Operand::Def(a), Operand::Imm(7)]),
            Inst::new(ValType::I32.copy(), &[Operand::Def(b), Operand::Use(a)]),
        ];
        if second_use_of_a {
            // `%a` is read after `%b` is written to: they overlap.
            insts.push(Inst::new(op::ADD_I32, &[Operand::Def(3), Operand::Use(a), Operand::Use(b)]));
            insts.push(Inst::new(op::MUL_I32, &[Operand::Def(c), Operand::Use(b), Operand::Use(3)]));
        } else {
            insts.push(Inst::new(op::ADD_I32, &[Operand::Def(c), Operand::Use(b), Operand::Use(b)]));
        }
        insts.push(Inst::new(op::RETURN, &[Operand::Use(c)]));
        f.blocks = vec![insts];
        f.succs = vec![vec![]];
        f
    }

    /// Every copy stayed a `local.get`/`local.set` pair at `-O2`: the shared
    /// coalescer was not run on wasm's functions.
    #[test]
    fn a_copy_whose_source_dies_is_joined() {
        let mut f = function(false);
        coalesce(&mut f);
        assert!(f.blocks[0].iter().all(|inst| !is_copy(inst.opcode)), "{:?}", f.blocks[0]);
    }

    /// A source read after the destination is written keeps its own register
    /// only where the two hold different values; `%b` is the same value as
    /// `%a` here, so the join still happens.
    #[test]
    fn a_copy_of_the_same_value_is_joined_even_when_the_source_lives_on() {
        let mut f = function(true);
        coalesce(&mut f);
        assert!(f.blocks[0].iter().all(|inst| !is_copy(inst.opcode)), "{:?}", f.blocks[0]);
    }

    /// `%a = CONST 7; %b = COPY %a; %a = ADD %a, %a; %c = MUL %a, %b`: the
    /// two hold different values, so the copy cannot be joined, and the pin's
    /// coalescer instead rematerializes the constant at the copy
    /// (`reMaterializeTrivial`). The converted `CONST_I32` was not marked
    /// rematerializable, so the `local.get`/`local.set` pair stayed.
    #[test]
    fn a_copy_of_a_constant_that_cannot_be_joined_is_rematerialized() {
        let mut f = Function::default();
        for _ in 0..3 {
            f.new_vreg(ValType::I32);
        }
        let (a, b, c) = (0, 1, 2);
        f.blocks = vec![vec![
            Inst::new(op::CONST_I32, &[Operand::Def(a), Operand::Imm(7)]),
            Inst::new(ValType::I32.copy(), &[Operand::Def(b), Operand::Use(a)]),
            Inst::new(op::ADD_I32, &[Operand::Def(a), Operand::Use(a), Operand::Use(a)]),
            Inst::new(op::MUL_I32, &[Operand::Def(c), Operand::Use(a), Operand::Use(b)]),
            Inst::new(op::RETURN, &[Operand::Use(c)]),
        ]];
        f.succs = vec![vec![]];
        coalesce(&mut f);
        assert!(f.blocks[0].iter().all(|inst| !is_copy(inst.opcode)), "{:?}", f.blocks[0]);
        // The write-back dropped the rematerialized constant with the copy, so
        // `%b` was never set: a QB `REDIM` looped past its array bounds and
        // trapped on wasm32.
        let used = f.blocks[0].iter().find(|inst| inst.opcode == op::MUL_I32).unwrap().operands[2];
        let Operand::Use(used) = used else { panic!("{used:?}") };
        let made = f.blocks[0]
            .iter()
            .any(|inst| inst.opcode == op::CONST_I32 && inst.operands == [Operand::Def(used), Operand::Imm(7)]);
        assert!(made, "{:?}", f.blocks[0]);
    }

    /// What each `MUL` of the block computes.
    fn products(f: &Function) -> Vec<i64> {
        let mut values = llrm_support::hash::HashMap::<VReg, i64>::default();
        let mut made = Vec::new();
        for inst in &f.blocks[0] {
            let of = |at: usize| match inst.operands[at] {
                Operand::Use(r) => values[&r],
                Operand::Imm(v) => v,
                ref other => panic!("{other:?}"),
            };
            let value = match inst.opcode {
                op::CONST_I32 => of(1),
                op::ADD_I32 => of(1) + of(2),
                op::MUL_I32 => of(1) * of(2),
                opcode if is_copy(opcode) => of(1),
                _ => continue,
            };
            if inst.opcode == op::MUL_I32 {
                made.push(value);
            }
            values.insert(inst.defs().next().unwrap(), value);
        }
        made
    }

    /// Two constants rematerialized into one register in one block, after a
    /// redundant copy: a clone matched by its value took another's place.
    #[test]
    fn each_rematerialized_constant_stands_where_its_copy_did() {
        let mut f = Function::default();
        for _ in 0..5 {
            f.new_vreg(ValType::I32);
        }
        let (x, y, b, s, t) = (0, 1, 2, 3, 4);
        let copy = ValType::I32.copy();
        let two =
            |opcode, def, one, other| Inst::new(opcode, &[Operand::Def(def), Operand::Use(one), Operand::Use(other)]);
        f.blocks = vec![vec![
            Inst::new(op::CONST_I32, &[Operand::Def(x), Operand::Imm(7)]),
            Inst::new(op::CONST_I32, &[Operand::Def(y), Operand::Imm(9)]),
            Inst::new(copy, &[Operand::Def(b), Operand::Use(x)]),
            Inst::new(copy, &[Operand::Def(b), Operand::Use(x)]),
            two(op::ADD_I32, x, x, x),
            two(op::MUL_I32, s, x, b),
            Inst::new(copy, &[Operand::Def(b), Operand::Use(y)]),
            two(op::ADD_I32, y, y, y),
            two(op::MUL_I32, t, y, b),
            two(op::ADD_I32, t, s, t),
            Inst::new(op::RETURN, &[Operand::Use(t)]),
        ]];
        f.succs = vec![vec![]];
        let wanted = products(&f);
        coalesce(&mut f);
        assert_eq!(products(&f), wanted, "{:?}", f.blocks[0]);
    }
}
