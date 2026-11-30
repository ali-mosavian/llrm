//! An m68k machine function and `InstrEmitter`: the scheduled DAG's machine
//! nodes as instructions on virtual registers.
//!
//! # How it works
//! Each machine node becomes an instruction whose operands are its results
//! that are defined (`MCInstrDesc::getNumDefs`) and then its value operands;
//! a chain, glue or register-mask operand is dropped. `CopyToReg` and
//! `CopyFromReg` become [`Kind::Copy`]. A value is a virtual register, a
//! physical one (a `Register` node), an immediate, a frame index, a symbol or
//! a block.
//!
//! A phi is the successor block's [`Phi`]: the register the phi reads, and per
//! predecessor the register that block copied its value to.
//!
//! DEVIATE: spike-local, not `llrm-lir`'s function (its `RegId` is numbered by
//! iced's x86 registers). No jump tables, switches or variadics. Reason: there
//! is no neutral machine function yet (neutral-lir-need.md). Exit: the
//! neutral-LIR task.
//!
//! # See also
//! `llvm/lib/CodeGen/SelectionDAG/InstrEmitter.cpp`, pin d1106deb71cc.

use llrm_codegen::backend::selectiondag::isd::ISD;
use llrm_codegen::backend::selectiondag::mvt::EVT;
use llrm_codegen::backend::selectiondag::{NodeData, SDValue, SelectionDAG};
use llrm_dagisel::instr::{InstrDesc, OperandDesc};
pub use llrm_spike_mf as mf;
pub use llrm_spike_mf::{Block, Inst, Kind, Operand, Phi, Reg};
use llrm_support::hash::HashMap;

use crate::dagisel::function::Selected;
use crate::dagisel::generated::ids::reg as pin;
use crate::dagisel::generated::instrinfo::flag;
use crate::dagisel::local;

/// The register class a virtual register is allocated from
/// (`M68kRegisterInfo`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Class {
    Dr8,
    Dr16,
    Dr32,
    Ar32,
    Xr32,
}

impl Class {
    /// The pin's class id (`M68k::DR32RegClassID`) as a class.
    fn of_pin(id: i16) -> Option<Class> {
        let id = u16::try_from(id).ok()?;
        Some(match id {
            pin::DR8RegClassID => Class::Dr8,
            pin::DR16RegClassID => Class::Dr16,
            pin::DR32RegClassID => Class::Dr32,
            pin::AR32RegClassID => Class::Ar32,
            pin::XR32RegClassID | pin::XR16RegClassID => Class::Xr32,
            _ => return None,
        })
    }

    /// The class both `self` and `other` allow (`constrainRegClass`), if any.
    pub fn meet(
        self,
        other: Class,
    ) -> Option<Class> {
        match (self, other) {
            (one, two) if one == two => Some(one),
            (Class::Xr32, one) | (one, Class::Xr32) => Some(one),
            _ => None,
        }
    }

    /// The class of a value of type `vt` that nothing constrains.
    fn of_type(vt: EVT) -> Class {
        match vt {
            EVT::I8 | EVT::I1 => Class::Dr8,
            EVT::I16 => Class::Dr16,
            _ => Class::Xr32,
        }
    }
}

/// The instruction `name` over `operands`, with what the pin's description
/// `desc` says of it: tied operands, the codes it sets and reads, its memory
/// and control effects.
pub fn op_inst(
    name: &'static str,
    desc: &InstrDesc,
    operands: Vec<Operand>,
) -> Inst {
    let ties = desc
        .operands
        .iter()
        .enumerate()
        .filter(|(_, one)| one.tied_to >= 0)
        .map(|(at, one)| (one.tied_to as usize, at))
        .collect();
    let ccr = pin::CCR;
    Inst {
        call: desc.has(flag::CALL),
        ties,
        terminator: desc.has(flag::TERMINATOR),
        barrier: desc.has(flag::BARRIER),
        sets_flags: desc.implicit_defs.contains(&ccr),
        reads_flags: desc.implicit_uses.contains(&ccr),
        may_load: desc.has(flag::MAY_LOAD),
        may_store: desc.has(flag::MAY_STORE),
        side_effects: desc.has(flag::UNMODELED_SIDE_EFFECTS),
        cheap_as_move: desc.has(flag::CHEAP_AS_A_MOVE),
        commutable: desc.has(flag::COMMUTABLE),
        rematerializable: desc.has(flag::REMATERIALIZABLE),
        early_clobber: clears_before_it_reads(name),
        ..Inst::new(Kind::Op(name), operands)
    }
}

/// Whether `name` writes its result before it has read its address: a zero
/// extending load into a register is `moveq #0` then `move.b`
/// (`ExpandMOVSZX_RM`), so the result may not be a register the address names.
///
/// DEVIATE: the pin's description leaves the result free to share the
/// address's register, and its expansion falls back to `move.b; and.l #255`
/// (10 bytes against 6). Reason: best of gcc and clang is the goal. Exit: none.
fn clears_before_it_reads(name: &str) -> bool {
    crate::expand::extension(name).is_some_and(|(signed, _, mode, _)| !signed && mode != 'd')
}

/// The machine function over m68k's classes.
pub type MFunction = mf::MFunction<Class>;

/// Whether the pin marks the instruction `name` `isCommutable`.
pub fn pin_commutable(name: &str) -> bool {
    local::code_of(name).and_then(local::desc).is_some_and(|desc| desc.has(flag::COMMUTABLE))
}

/// The class the pin's description of `name` gives operand `index`.
pub fn operand_class(
    name: &str,
    index: usize,
) -> Option<Class> {
    let desc = local::desc(local::code_of(name)?)?;
    extension_source(name, desc.operands.get(index)?.reg_class)
}

/// The class operand `reg_class` of `name` asks for. The source of an extension
/// is the pin's `XR16`, a 16-bit register: a data register's word here
/// (`Dr16`), as a value of its own is, so the selector reads it where it is,
/// as the pin does (`constrainRegClass` narrows it), and the extension reads
/// two bytes of it.
fn extension_source(
    name: &str,
    reg_class: i16,
) -> Option<Class> {
    if (name.starts_with("MOVZX") || name.starts_with("MOVSX")) && u16::try_from(reg_class) == Ok(pin::XR16RegClassID) {
        return Some(Class::Dr16);
    }
    Class::of_pin(reg_class).map(|class| extension_result(name, class))
}

/// DEVIATE from the pin, whose `MOVZXd32d16` and `MOVSXd32d16` define an `XR32`
/// and so may be given an address register: `ExpandMOVSZX_RR` then does
/// `move.w` into a cleared register (`movea.w`, which sign-extends) or `ext.l`
/// on it (not encodable). The result of an extension is a data register, for
/// the emitter and for the passes that widen a class (`widen_compare_operands`
/// read the table's `XR32` as free). The source is the pin's `XR16`, read as it
/// is ([`extension_source`]).
fn extension_result(
    name: &str,
    class: Class,
) -> Class {
    if (name.starts_with("MOVZX") || name.starts_with("MOVSX")) && class == Class::Xr32 { Class::Dr32 } else { class }
}

fn opcode_name(code: u32) -> Option<&'static str> {
    local::name_of(code)
}

/// Whether a result type carries a value (not a chain, glue or flags register).
fn is_value(vt: EVT) -> bool {
    vt != EVT::OTHER && vt != EVT::GLUE
}

struct Emitter<'a> {
    /// The block being emitted.
    dag: &'a SelectionDAG,
    /// Where what the node being emitted makes starts in the block's list:
    /// its length before the node, less the earlier instructions the node
    /// dropped ([`Emitter::drop_definitions`]).
    start: usize,
    function: MFunction,
    /// The virtual register each defined result is in.
    values: HashMap<(u32, u8), Reg>,
    /// The builder's virtual registers, by number.
    builder: HashMap<u32, Reg>,
    /// The node whose condition codes are the ones in `CCR` now: the last
    /// instruction emitted that sets them, none after a call.
    flags_from: Option<u32>,
    /// The nodes whose condition codes are read after something else set them
    /// again, and cannot be run again (they have a result besides the
    /// codes, or touch memory): the codes are copied to a register right
    /// after them (`InsertCopiesAndMoveSuccs`).
    save: llrm_support::hash::HashSet<u32>,
    /// The register the codes of a node in `save` were copied to.
    saved: HashMap<u32, Reg>,
    /// Which of the pin's `InstrEmitter` shapes this emission takes.
    shape: Shape,
    /// The blocks each jump table goes to, by table number.
    tables: &'a [Vec<u32>],
    /// The table whose address the block took last: the indirect jump that
    /// ends the block goes through it (`BR_JT` expands to a load from the
    /// table, then `BRIND`).
    table_taken: Option<u32>,
    /// The blocks the indirect jump that ends the block may go to.
    indirect: &'a [u32],
}

impl Emitter<'_> {
    fn new_reg(
        &mut self,
        class: Class,
    ) -> Reg {
        self.function.classes.push(class);
        Reg::Virt(self.function.classes.len() as u32 - 1)
    }

    /// `InstrEmitter::CreateVirtualRegisters`: a result that a `CopyToReg` of
    /// a virtual register of the result's own class copies is defined in that
    /// register, and the copy is not made. The pin's phi inputs and values
    /// that leave their block are one definition, so `MachineCSE` sees a
    /// constant and its readers, not a constant and a copy.
    fn defined_in_copy_destination(
        &mut self,
        node: u32,
        res: u8,
        class: Class,
    ) -> Option<Reg> {
        if !self.shape.copy_destinations {
            return None;
        }
        let value = SDValue { node, res };
        let dag = self.dag;
        let users: Vec<SDValue> = dag
            .users(value)
            .filter(|&user| {
                dag.node(SDValue { node: user, res: 0 }).opcode == ISD::CopyToReg
                    && dag.node(SDValue { node: user, res: 0 }).ops[2] == value
            })
            .map(|user| dag.node(SDValue { node: user, res: 0 }).ops[1])
            .collect();
        users
            .into_iter()
            .find_map(
                |destination| match self.register(destination) {
                    Some(Reg::Virt(v)) if self.function.classes[v as usize] == class => Some(Reg::Virt(v)),
                    _ => None,
                },
            )
    }

    fn register(
        &mut self,
        node: SDValue,
    ) -> Option<Reg> {
        match self.dag.node(node).data {
            NodeData::PhysReg(id) => Some(Reg::Phys(id)),
            NodeData::Register(number) => {
                Some(self.builder_register(number, Class::of_type(self.dag.value_type(node))))
            }
            _ => None,
        }
    }

    /// The virtual register of the builder's register `number`, made in
    /// `class` the first time it is named.
    fn builder_register(
        &mut self,
        number: u32,
        class: Class,
    ) -> Reg {
        if let Some(&made) = self.builder.get(&number) {
            return made;
        }
        let made = self.new_reg(class);
        self.builder.insert(number, made);
        made
    }

    /// `InstrEmitter`'s `AddRegisterOperand`: a register an instruction reads
    /// must be in the class the operand names. Where the register's class
    /// cannot be narrowed to it (`constrainRegClass` fails), the value is
    /// copied into a new register of that class, and that is the operand.
    fn constrain(
        &mut self,
        name: &str,
        operand: Operand,
        wanted: Option<&OperandDesc>,
        into: &mut Vec<Inst>,
    ) -> Operand {
        let (Operand::Use(Reg::Virt(v)), Some(wanted)) = (&operand, wanted) else { return operand };
        let Some(class) = extension_source(name, wanted.reg_class) else { return operand };
        let have = self.function.classes[*v as usize];
        match have.meet(class) {
            Some(narrowed) => {
                self.function.classes[*v as usize] = narrowed;
                operand
            }
            None => {
                let copy = self.new_reg(class);
                into.push(Inst::copy(copy, Reg::Virt(*v)));
                Operand::Use(copy)
            }
        }
    }

    fn operand(
        &mut self,
        value: SDValue,
    ) -> Result<Option<Operand>, String> {
        let vt = self.dag.value_type(value);
        if !is_value(vt) && !matches!(self.dag.opcode(value), ISD::BasicBlock) {
            return Ok(None);
        }
        let node = self.dag.node(value);
        Ok(Some(match (node.opcode, node.data) {
            (ISD::RegisterMask, _) => return Ok(None),
            (ISD::Register, _) => Operand::Use(self.register(value).ok_or("a register node with no register")?),
            (ISD::Constant | ISD::TargetConstant, NodeData::Const { bits, .. }) => {
                let width = vt.size_in_bits().clamp(1, 64);
                let shift = 64 - width;
                Operand::Imm(((bits as u64) << shift) as i64 >> shift)
            }
            (ISD::FrameIndex | ISD::TargetFrameIndex, NodeData::FrameIndex(index)) => Operand::Frame(index),
            (ISD::TargetGlobalAddress | ISD::GlobalAddress, NodeData::Global { symbol, offset }) => {
                // `blockaddress`: the symbol at the block's label
                if let Some(block) = llrm_codegen::backend::blockaddress::decode(offset) {
                    let function = llrm_mir::context::GlobalId(symbol);
                    return Ok(Some(Operand::Symbol(llrm_codegen::backend::blockaddress::symbol(function, block), 0)));
                }
                let name = self.dag.global_names.get(symbol as usize).ok_or("a global with no name")?;
                Operand::Symbol(name.clone(), offset)
            }
            (ISD::TargetExternalSymbolNode | ISD::ExternalSymbol, NodeData::Symbol(id)) => {
                let name = self.dag.symbol_names.get(id as usize).ok_or("an external symbol with no name")?;
                Operand::Symbol(name.clone(), 0)
            }
            (ISD::TargetJumpTable | ISD::JumpTable, NodeData::JumpTable(index)) => {
                self.table_taken = Some(index);
                Operand::Symbol(table_symbol(&self.function.name, index), 0)
            }
            (ISD::BasicBlock, NodeData::Block(id)) => Operand::Block(id),
            _ => match self.values.get(&(value.node, value.res)) {
                Some(reg) => Operand::Use(*reg),
                None => return Err(format!("operand {:?} before its definition", node.opcode)),
            },
        }))
    }

    /// `SUBREG_TO_REG (CLR16dd (EXTRACT_SUBREG (SWAP x)))` as `x & 0xFFFF0000`
    /// (see [`Emitter::emit`]).
    fn subreg_to_reg(
        &mut self,
        node: u32,
        into: &mut Vec<Inst>,
    ) -> Result<(), String> {
        let name_of = |emitter: &Self, value: SDValue| match emitter.dag.opcode(value) {
            ISD::Machine(code) => opcode_name(code),
            _ => None,
        };
        let n = self.dag.node(SDValue { node, res: 0 });
        let unsupported = || "SUBREG_TO_REG of anything but a cleared low word or a rotated low word".to_owned();
        if let Some(rotate) = n.ops.iter().copied().find(|op| name_of(self, *op) == Some("ROL16di")) {
            return self.rotated_low_word(node, rotate, into);
        }
        let clear = n.ops.iter().copied().find(|op| name_of(self, *op) == Some("CLR16dd")).ok_or_else(unsupported)?;
        let extract = *self.dag.node(clear).ops.first().ok_or_else(unsupported)?;
        let swap = *self.dag.node(extract).ops.first().ok_or_else(unsupported)?;
        if name_of(self, extract) != Some("EXTRACT_SUBREG") || name_of(self, swap) != Some("SWAP") {
            return Err(unsupported());
        }
        let swapped = *self.values.get(&(swap.node, swap.res)).ok_or("SUBREG_TO_REG of a swap not emitted yet")?;
        // the clear and the extract were emitted on the way here: drop them
        let dead: Vec<Reg> =
            [clear, extract].iter().filter_map(|v| self.values.get(&(v.node, v.res)).copied()).collect();
        self.drop_definitions(into, &dead);
        // one definition of the result: a register defined twice (the copy,
        // then the mask) is not what `machine_sink` expects, and it
        // sank the mask out of a loop
        let dst = self.new_reg(Class::Dr32);
        self.values.insert((node, 0), dst);
        let mut mask =
            Inst::new(Kind::Op("AND32di"), vec![Operand::Def(dst), Operand::Use(swapped), Operand::Imm(-65536)]);
        mask.sets_flags = true;
        mask.ties = vec![(0, 1)];
        into.push(mask);
        // the mask sets the codes the cleared word (`CLR16dd`) was to set
        self.flags_from = None;
        Ok(())
    }

    /// `into` without the instructions that define one of `dead`; one made
    /// before the node moves [`Emitter::start`] back, as what the node makes
    /// is no longer only what `into` gained.
    fn drop_definitions(
        &mut self,
        into: &mut Vec<Inst>,
        dead: &[Reg],
    ) {
        let mut at = 0;
        let mut gone = 0;
        into.retain(|inst| {
            let keep = !matches!(
                inst.operands.first(),
                Some(Operand::Def(reg)) if dead.contains(reg)
            );
            gone += usize::from(!keep && at < self.start);
            at += 1;
            keep
        });
        self.start -= gone;
    }

    /// `SUBREG_TO_REG (ROL16di (EXTRACT_SUBREG x) k)`: the pin's `bswap`
    /// rotates the low word of a register in place (`rol.w #8, dn; swap dn;
    /// rol.w #8, dn`), the high word staying as it was. Sub-register lanes
    /// are the pin's coalescer's, not this allocator's: it is the register
    /// rotated by `rol.w`, one definition tied to its source, and the dead
    /// extract and 16-bit rotate are dropped.
    fn rotated_low_word(
        &mut self,
        node: u32,
        rotate: SDValue,
        into: &mut Vec<Inst>,
    ) -> Result<(), String> {
        let unsupported = || "SUBREG_TO_REG of a rotate that is not of a sub-register".to_owned();
        let rol = self.dag.node(rotate);
        let (extract, amount) = (*rol.ops.first().ok_or_else(unsupported)?, *rol.ops.get(1).ok_or_else(unsupported)?);
        let ISD::Machine(code) = self.dag.opcode(rotate) else { return Err(unsupported()) };
        let desc = local::desc(code as u16).ok_or("ROL16di: no description")?;
        let ISD::Machine(extract_code) = self.dag.opcode(extract) else { return Err(unsupported()) };
        if opcode_name(extract_code) != Some("EXTRACT_SUBREG") {
            return Err(unsupported());
        }
        let base = *self.dag.node(extract).ops.first().ok_or_else(unsupported)?;
        let Some(Operand::Use(source)) = self.operand(base)? else { return Err(unsupported()) };
        let Some(amount) = self.operand(amount)? else { return Err(unsupported()) };
        let dead: Vec<Reg> =
            [rotate, extract].iter().filter_map(|v| self.values.get(&(v.node, v.res)).copied()).collect();
        self.drop_definitions(into, &dead);
        let dst = self.new_reg(Class::Dr32);
        self.values.insert((node, 0), dst);
        into.push(op_inst("ROL16di", desc, vec![Operand::Def(dst), Operand::Use(source), amount]));
        self.flags_from = None;
        Ok(())
    }

    /// The nodes of the block (in the order they will be emitted) whose
    /// condition codes a `CopyToReg` to `CCR` reads after another node set
    /// them: the walk of `emit`'s `flags_from`.
    fn nodes_to_save(
        &self,
        block: &Selected,
    ) -> llrm_support::hash::HashSet<u32> {
        let mut flags_from: Option<u32> = None;
        let mut save = llrm_support::hash::HashSet::default();
        for unit in &block.units {
            for &node in unit.nodes.iter().rev() {
                let value = SDValue { node, res: 0 };
                match self.dag.opcode(value) {
                    ISD::Machine(code) => {
                        let Some(desc) = local::desc(code as u16) else { continue };
                        // `SUBREG_TO_REG` of a cleared word is an `and`
                        let sets = desc.implicit_defs.contains(&pin::CCR) || opcode_name(code) == Some("SUBREG_TO_REG");
                        if sets || desc.has(flag::CALL) {
                            flags_from = (sets && !desc.has(flag::CALL)).then_some(node);
                        }
                    }
                    ISD::CopyToReg => {
                        let n = self.dag.node(value);
                        let to_ccr = matches!(
                            self.dag.node(n.ops[1]).data,
                            NodeData::PhysReg(id) if id == crate::reg::CCR
                        );
                        let source = n.ops[2];
                        if to_ccr && matches!(self.dag.opcode(source), ISD::Machine(_)) {
                            if flags_from != Some(source.node) && self.dag.node(source).values.len() != 1 {
                                save.insert(source.node);
                            }
                            flags_from = Some(source.node);
                        }
                    }
                    _ => {}
                }
            }
        }
        save
    }

    fn emit(
        &mut self,
        node: u32,
        into: &mut Vec<Inst>,
    ) -> Result<(), String> {
        let value = SDValue { node, res: 0 };
        let n = self.dag.node(value);
        match n.opcode {
            ISD::CopyToReg => {
                let dst = self.register(n.ops[1]).ok_or("CopyToReg of no register")?;
                // a result the instruction defines implicitly (the condition
                // codes of a compare) is already in that register
                let source = n.ops[2];
                if matches!(dst, Reg::Phys(_))
                    && matches!(self.dag.opcode(source), ISD::Machine(_))
                    && !self.values.contains_key(&(source.node, source.res))
                {
                    // Several readers of one compare's codes (two selects on
                    // one condition) are separate `CopyToReg`s of it. Where
                    // something between has set the codes again, as a call
                    // does, the compare runs again for this reader, as the
                    // pin's scheduler clones it.
                    if self.flags_from != Some(source.node) {
                        if let Some(&kept) = self.saved.get(&source.node) {
                            let mut restore =
                                Inst::new(Kind::Op("CCR_RESTORE"), vec![Operand::Def(dst), Operand::Use(kept)]);
                            restore.sets_flags = true;
                            into.push(restore);
                            self.flags_from = Some(source.node);
                            return Ok(());
                        }
                        if self.dag.node(source).values.len() != 1 {
                            return Err("the condition codes of an arithmetic result are read past an instruction \
                                        that sets them"
                                .to_owned());
                        }
                        self.emit(source.node, into)?;
                    }
                    return Ok(());
                }
                // `InstrEmitter::EmitCopyToRegNode`: the copy of an
                // `IMPLICIT_DEF` into a physical register is an
                // `IMPLICIT_DEF` of that register, which `ProcessImplicitDefs`
                // drops: no code, the register keeps whatever
                // it holds (`ret i32 undef`)
                if matches!(dst, Reg::Phys(_)) && self.dag.opcode(source) == ISD::Machine(10) {
                    return Ok(());
                }
                let Some(Operand::Use(src)) = self.operand(n.ops[2])? else {
                    return Err("CopyToReg of a value that is no register".to_owned());
                };
                if !self.shape.copy_destinations || src != dst {
                    into.push(Inst::copy(dst, src));
                }
            }
            ISD::CopyFromReg => {
                let src = self.register(n.ops[1]).ok_or("CopyFromReg of no register")?;
                // `InstrEmitter::EmitCopyFromReg`: a virtual register is
                // "just used directly"; only a physical one is copied. A copy
                // here puts a value of an earlier block in a register defined
                // inside the loop, where it is not loop-invariant.
                if self.shape.direct_copies && matches!(src, Reg::Virt(_)) {
                    self.values.insert((node, 0), src);
                    return Ok(());
                }
                let dst = self.new_reg(Class::of_type(n.values[0]));
                self.values.insert((node, 0), dst);
                into.push(Inst::copy(dst, src));
            }
            // `TargetOpcode::COPY` (20), which has no name in the pin's
            // instruction table: the value in a register of its own
            ISD::Machine(20) => {
                let dst = self.new_reg(Class::of_type(n.values[0]));
                self.values.insert((node, 0), dst);
                let Some(Operand::Use(src)) = self.operand(n.ops[0])? else {
                    return Err("COPY of a value that is no register".to_owned());
                };
                into.push(Inst::copy(dst, src));
            }
            // `TargetOpcode::IMPLICIT_DEF` (10), which has no name in the pin's
            // instruction table: an undefined value, a zero until MIR has
            // `undef` (the pin's ProcessImplicitDefs drops it)
            ISD::Machine(10) => {
                // the glue a `CALLSEQ_END` of no bytes is given
                // (`DYNAMIC_STACKALLOC`'s expansion) is no register
                if !is_value(n.values[0]) {
                    return Ok(());
                }
                // read only by copies into physical registers, which make no
                // code of their own (`EmitCopyToRegNode`,
                // above): nothing to define
                let users: Vec<u32> = self.dag.users(value).collect();
                if users.into_iter().all(|user| {
                    let copy = SDValue { node: user, res: 0 };
                    self.dag.opcode(copy) == ISD::CopyToReg
                        && matches!(self.register(self.dag.node(copy).ops[1]), Some(Reg::Phys(_)))
                }) {
                    return Ok(());
                }
                let name = match n.values[0].size_in_bits() {
                    8 => "MOVI8di",
                    16 => "MOVI16di",
                    _ => "MOVI32ri",
                };
                let desc =
                    local::code_of(name).and_then(local::desc).ok_or_else(|| format!("{name}: no description"))?;
                let class = desc
                    .operands
                    .first()
                    .and_then(|one| Class::of_pin(one.reg_class))
                    .unwrap_or_else(|| Class::of_type(n.values[0]));
                let dst = match self.defined_in_copy_destination(node, 0, class) {
                    Some(own) => own,
                    None => self.new_reg(class),
                };
                self.values.insert((node, 0), dst);
                into.push(op_inst(name, desc, vec![Operand::Def(dst), Operand::Imm(0)]));
            }
            // An empty inline-asm block: no bytes, but no pass moves a memory
            // access across it (`MEMBARRIER`, `hasSideEffects`).
            ISD::Machine(code) if code == u32::from(llrm_dagisel::generated::ids::target_opcode::MEMBARRIER) => {
                into.push(Inst {
                    may_load: true,
                    may_store: true,
                    side_effects: true,
                    ..Inst::new(Kind::Op("MEMBARRIER"), Vec::new())
                });
            }
            ISD::Machine(code) => {
                let name = opcode_name(code).ok_or_else(|| {
                    let ops: Vec<String> = n
                        .ops
                        .iter()
                        .map(|op| format!("{:?}:{:?}", self.dag.opcode(*op), self.dag.value_type(*op)))
                        .collect();
                    format!("a machine node with no name: {code}, values {:?}, operands {ops:?}", n.values)
                })?;
                // `EXTRACT_SUBREG`: the low byte or word of a register is the
                // register narrowed, which the narrower class's view names
                if name == "EXTRACT_SUBREG" {
                    let dst = self.new_reg(Class::of_type(n.values[0]));
                    self.values.insert((node, 0), dst);
                    let Some(Operand::Use(mut src)) = self.operand(n.ops[0])? else {
                        return Err("EXTRACT_SUBREG of a value that is no register".to_owned());
                    };
                    // `ConstrainForSubReg`: only data registers have a byte or
                    // word sub-register, so a 32-bit source is constrained to
                    // `Dr32`, or copied into one where it cannot be.
                    if let Reg::Virt(v) = src {
                        if matches!(
                            self.function.classes[v as usize],
                            Class::Xr32 | Class::Ar32 | Class::Dr32
                        ) {
                            match self.function.classes[v as usize].meet(Class::Dr32) {
                                Some(narrowed) => self.function.classes[v as usize] = narrowed,
                                None => {
                                    let data = self.new_reg(Class::Dr32);
                                    into.push(Inst::copy(data, src));
                                    src = data;
                                }
                            }
                        }
                    }
                    into.push(Inst::copy(dst, src));
                    return Ok(());
                }
                // `SUBREG_TO_REG (CLR16dd (EXTRACT_SUBREG (SWAP x))))`, the
                // pin's `shl x, 16`: the word swapped up with
                // the low word cleared. Partial writes of one register are the
                // pin's coalescer's (sub-register lanes), not
                // this allocator's: it is `x & 0xFFFF0000` of the
                // swapped register, and the dead clear and extract are dropped.
                if name == "SUBREG_TO_REG" {
                    return self.subreg_to_reg(node, into);
                }
                let desc = local::desc(code as u16).ok_or_else(|| format!("{name}: no description"))?;
                let mut operands = Vec::new();
                for (at, vt) in n.values.iter().enumerate().take(usize::from(desc.num_defs)) {
                    let class = desc
                        .operands
                        .get(at)
                        .and_then(|one| Class::of_pin(one.reg_class))
                        .unwrap_or_else(|| Class::of_type(*vt));
                    let class = extension_result(name, class);
                    let reg = match self.defined_in_copy_destination(node, at as u8, class) {
                        Some(own) => own,
                        None => self.new_reg(class),
                    };
                    self.values.insert((node, at as u8), reg);
                    operands.push(Operand::Def(reg));
                }
                for op in n.ops.clone() {
                    if let Some(operand) = self.operand(op)? {
                        let operand = self.constrain(name, operand, desc.operands.get(operands.len()), into);
                        operands.push(operand);
                    }
                }
                let ccr = pin::CCR;
                let sets_flags = desc.implicit_defs.contains(&ccr);
                if sets_flags || desc.has(flag::CALL) {
                    self.flags_from = (sets_flags && !desc.has(flag::CALL)).then_some(node);
                }
                // The jump through a table names every block of it, so the
                // passes see the successors (`MachineJumpTableInfo`).
                // and `indirectbr` the blocks it lists (`visitIndirectBr`)
                if name == "JMP32j" {
                    match self.table_taken.take() {
                        Some(table) => {
                            let blocks =
                                self.tables.get(table as usize).ok_or("a jump table the builder did not make")?;
                            operands.push(Operand::Symbol(table_symbol(&self.function.name, table), 0));
                            operands.extend(blocks.iter().map(|&block| Operand::Block(block)));
                        }
                        None => operands.extend(self.indirect.iter().map(|&block| Operand::Block(block))),
                    }
                }
                let mut inst = op_inst(name, desc, operands);
                // a volatile access keeps its place among the others
                // (`hasOrderedMemoryRef`): no pass folds, moves or merges it
                inst.side_effects |= self.dag.volatile_accesses.contains(&node);
                into.push(inst);
                if self.save.contains(&node) {
                    let kept = self.new_reg(Class::Dr16);
                    // not a `Copy`: the allocator takes a copy for the same
                    // value as its source, and the codes of
                    // two compares are not one value
                    let mut save = Inst::new(
                        Kind::Op("CCR_SAVE"),
                        vec![Operand::Def(kept), Operand::Use(Reg::Phys(crate::reg::CCR))],
                    );
                    save.reads_flags = true;
                    into.push(save);
                    self.saved.insert(node, kept);
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// The data symbol of jump table `index` of function `function`
/// (`MachineFunction::getJTISymbol`).
pub fn table_symbol(
    function: &str,
    index: u32,
) -> String {
    format!(".LJTI_{function}_{index}")
}

/// `InstrEmitter` for one function's blocks.
pub fn emit(
    name: &str,
    blocks: &[Selected],
) -> Result<MFunction, String> {
    emit_with(name, blocks, Shape::default())
}

/// Which of the pin's `InstrEmitter` shapes an emission takes. The private
/// passes after the emitter were tuned on the copies, so each shape is opt-in
/// until the shared coalescer and allocator replace them (corpus 11-09/10:
/// `direct_copies` +394 B at 68000 -O2; `copy_destinations` changes 63 cells).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shape {
    /// `EmitCopyFromReg`: a virtual register is read where it is defined.
    pub direct_copies: bool,
    /// `CreateVirtualRegisters`: a result that a `CopyToReg` copies is defined
    /// in that copy's register, and the copy is not made.
    pub copy_destinations: bool,
}

impl Shape {
    /// Both shapes: the pin's.
    pub const PIN: Shape = Shape { direct_copies: true, copy_destinations: true };
}

/// [`emit`], in the given [`Shape`].
pub fn emit_with(
    name: &str,
    blocks: &[Selected],
    shape: Shape,
) -> Result<MFunction, String> {
    let first = blocks.first().ok_or("a function with no block")?;
    let mut emitter = Emitter {
        dag: &first.dag,
        start: 0,
        function: MFunction::new(name),
        values: HashMap::default(),
        builder: HashMap::default(),
        flags_from: None,
        save: Default::default(),
        saved: HashMap::default(),
        shape,
        tables: &first.tables,
        table_taken: None,
        indirect: &[],
    };
    emitter.function.locals.extend(first.locals.iter().copied());
    emitter.function.address_symbols.clone_from(&first.address_symbols);
    let mut place_numbers: HashMap<llrm_codegen::model::lir::SrcLoc, usize> = HashMap::default();
    for one in blocks {
        emitter.dag = &one.dag;
        emitter.values.clear();
        emitter.flags_from = None;
        emitter.table_taken = None;
        emitter.indirect = &one.indirect;
        emitter.saved.clear();
        emitter.save = emitter.nodes_to_save(one);
        let mut insts = Vec::new();
        // `EmitLiveInCopies`: each argument register into its builder register
        for &(register, number) in &one.live_ins {
            let dst = emitter.builder_register(number, Class::of_type(EVT::I32));
            insts.push(Inst::copy(dst, Reg::Phys(register)));
        }
        // A unit lists its glued nodes last first.
        for unit in &one.units {
            for &node in unit.nodes.iter().rev() {
                emitter.start = insts.len();
                emitter.emit(node, &mut insts)?;
                let before = emitter.start;
                // `SDLoc` to `DebugLoc`: what the node emitted is of its IR
                // instruction's place.
                let order = one.dag.node(SDValue { node, res: 0 }).order as usize;
                if let Some(&Some(place)) = one.dag.lines.get(order) {
                    let places = &mut emitter.function.places;
                    let number = *place_numbers
                        .entry(place)
                        .or_insert_with(
                            || {
                                places.push(place);
                                places.len()
                            },
                        );
                    for made in &mut insts[before..] {
                        if made.origin == 0 {
                            made.origin = number as u32;
                        }
                    }
                }
            }
        }
        emitter.function.fixed.extend(one.dag.fixed_offsets.clone());
        if one.ends_unreachable {
            let mut end = Inst::new(Kind::Op("UNREACHABLE"), Vec::new());
            end.terminator = true;
            end.barrier = true;
            insts.push(end);
        }
        let mut block = Block { id: one.block.0, insts, phis: Vec::new() };
        block.place_unlocated();
        emitter.function.blocks.push(block);
    }
    // `HandlePHINodesInSuccessorBlocks`: each export is an input of a phi in
    // the block the phi is in, from every block made for the exporting IR
    // block that leaves for it (`FinishBasicBlock` gives the phi an input for
    // each block a lowering split off).
    let leaves = llrm_spike_mf::regalloc::successors(&emitter.function);
    for (pred, one) in blocks.iter().enumerate() {
        for update in &one.phis {
            let at = blocks.iter().position(|other| other.block == update.phi_block).ok_or("a phi in no block")?;
            // a value the block never names (a phi read only by other blocks'
            // phis) has no register yet: it is a register of the phi's width
            let class = match update.bits {
                1 | 8 => Class::Dr8,
                16 => Class::Dr16,
                _ => Class::Xr32,
            };
            let register = |emitter: &mut Emitter, number: u32| match emitter.builder.get(&number) {
                Some(&reg) => reg,
                None => {
                    let made = emitter.new_reg(class);
                    emitter.builder.insert(number, made);
                    made
                }
            };
            let result = register(&mut emitter, update.result);
            let incoming = register(&mut emitter, update.incoming);
            let mut edges: Vec<usize> = (0..blocks.len())
                .filter(|&from| blocks[from].parent == one.block && leaves[from].contains(&at))
                .collect();
            if edges.is_empty() {
                edges.push(pred);
            }
            for from in edges {
                let phis = &mut emitter.function.blocks[at].phis;
                match phis.iter_mut().find(|phi| phi.result == result) {
                    Some(phi) if phi.incoming.iter().any(|(edge, _)| *edge == from) => {}
                    Some(phi) => phi.incoming.push((from, incoming)),
                    None => phis.push(Phi { result, incoming: vec![(from, incoming)] }),
                }
            }
        }
    }
    Ok(emitter.function)
}

/// The conditional branch for an `M68k::CondCode`.
fn branch_for(cond: i64) -> Option<&'static str> {
    Some(match cond {
        2 => "Bhi8",
        3 => "Bls8",
        4 => "Bcc8",
        5 => "Bcs8",
        6 => "Bne8",
        7 => "Beq8",
        8 => "Bvc8",
        9 => "Bvs8",
        10 => "Bpl8",
        11 => "Bmi8",
        12 => "Bge8",
        13 => "Blt8",
        14 => "Bgt8",
        15 => "Ble8",
        _ => return None,
    })
}

fn is_cmov(inst: &Inst) -> bool {
    matches!(inst.kind, Kind::Op(name) if name.starts_with("CMOV"))
}

/// A `CMOV`'s result, false value, true value and condition.
fn cmov_parts(inst: &Inst) -> Result<(Reg, Reg, Reg, i64), String> {
    let [Operand::Def(result), Operand::Use(on_false), Operand::Use(on_true), Operand::Imm(cond)] = inst.operands[..]
    else {
        return Err("a CMOV with unexpected operands".to_owned());
    };
    // the node's operands are the false value, then the true one (X86's order)
    Ok((result, on_false, on_true, cond))
}

/// The condition codes the compare set reach the join only through an arm
/// whose phi copies are `move`s, which set them; so what reads them past the
/// diamond must read them before the branch, or after they are restored. The
/// instructions of `tail` that read the flags before anything sets them again
/// and are not the block's terminator, by position: each is movable above the
/// run when it uses nothing the instructions before it define. A terminator
/// that reads them, or a reader that uses a value the run defines, stays where
/// it is; [`expand_cmov`] restores the codes before the first such reader.
///
/// DEVIATE from the pin, whose scheduler orders a second reader of one compare
/// before the pseudo (glue) and whose arms are empty. Exit: never; this
/// expansion is ours.
fn flag_readers_to_hoist(tail: &[Inst]) -> Vec<usize> {
    let mut readers = Vec::new();
    for (at, inst) in tail.iter().enumerate() {
        // another select on the codes is a diamond of its own, with the codes
        // restored
        if is_cmov(inst) {
            continue;
        }
        if inst.reads_flags() {
            if inst.terminator {
                break;
            }
            let defined_before: Vec<&Operand> = tail[..at]
                .iter()
                .flat_map(|before| before.operands.iter())
                .filter(|o| matches!(o, Operand::Def(_)))
                .collect();
            let blocked = inst
                .operands
                .iter()
                .any(
                    |operand| match operand {
                        Operand::Use(reg) => defined_before.contains(&&Operand::Def(*reg)),
                        _ => false,
                    },
                );
            if !blocked {
                readers.push(at);
            }
        }
        if inst.sets_flags() {
            break;
        }
    }
    readers
}

/// `M68kTargetLowering::EmitLoweredSelect`: a run of `CMOV` pseudos on one
/// condition (or its opposite) becomes one diamond. The block branches to a
/// new block on the condition; the new block that falls through is empty; the
/// join holds a phi per `CMOV` and what followed the run. A phi may not read an
/// earlier phi of the join, so a later `CMOV`'s operand that is an earlier
/// result is renamed to the value that result has on each path.
///
/// DEVIATE: the cascaded case (`CMOV (CMOV F, T, c1), T, c2`) is not
/// translated. Reason: nothing selected it yet. Exit: when a kernel needs it.
pub fn expand_cmov(function: &mut MFunction) -> Result<(), String> {
    let mut next_id = function.blocks.iter().map(|block| block.id + 1).max().unwrap_or(0);
    let mut at = 0;
    while at < function.blocks.len() {
        let Some(p) = function.blocks[at].insts.iter().position(is_cmov) else {
            at += 1;
            continue;
        };
        let mut tail = function.blocks[at].insts.split_off(p);
        let (_, _, _, first) = cmov_parts(&tail[0])?;
        let same =
            |inst: &Inst| is_cmov(inst) && cmov_parts(inst).is_ok_and(|(.., cond)| cond == first || cond == first ^ 1);
        // The run may hold copies between the `CMOV`s. A copy of a `CMOV`'s
        // result (the export of a phi input) moves to the join, where its
        // source is; a copy of a value from before the run moves to the head,
        // where a later `CMOV` may read it.
        let mut cmovs: Vec<Inst> = Vec::new();
        let mut copies: Vec<Inst> = Vec::new();
        let mut hoisted: Vec<Inst> = Vec::new();
        let mut taken = 0;
        for inst in &tail {
            let copied = |reg: &Reg| copies.iter().any(|copy| copy.operands[0] == Operand::Def(*reg));
            let uses_copied =
                |inst: &Inst| inst.operands.iter().any(|operand| matches!(operand, Operand::Use(reg) if copied(reg)));
            let from_run = |inst: &Inst| {
                matches!(
                    &inst.operands[1],
                    Operand::Use(source) if copied(source) || cmovs.iter().any(|cmov| cmov.operands[0] == Operand::Def(*source))
                )
            };
            if same(inst) && !uses_copied(inst) {
                cmovs.push(inst.clone());
            } else if inst.kind == Kind::Copy && from_run(inst) {
                copies.push(inst.clone());
            } else if inst.kind == Kind::Copy {
                hoisted.push(inst.clone());
            } else {
                break;
            }
            taken += 1;
        }
        tail.drain(..taken);
        tail.splice(0..0, copies);
        let readers = flag_readers_to_hoist(&tail);
        hoisted.extend(readers.iter().map(|&one| tail[one].clone()));
        for &one in readers.iter().rev() {
            tail.remove(one);
        }
        let branch = branch_for(first).ok_or_else(|| format!("a CMOV on condition {first}"))?;
        // A reader of the codes that stays past the join (a select on another
        // condition of the same codes, a branch, a reader of a value the run
        // defines) sees them set again by the arms' copies: the head keeps
        // them and the join restores them before the first such reader.
        // DEVIATE from the pin, which orders the readers before the pseudo.
        if let Some(second) =
            tail.iter().take_while(|inst| !inst.sets_flags()).position(|inst| is_cmov(inst) || inst.reads_flags())
        {
            function.classes.push(Class::Dr16);
            let kept = Reg::Virt(function.classes.len() as u32 - 1);
            let mut save =
                Inst::new(Kind::Op("CCR_SAVE"), vec![Operand::Def(kept), Operand::Use(Reg::Phys(crate::reg::CCR))]);
            save.reads_flags = true;
            hoisted.push(save);
            let mut restore =
                Inst::new(Kind::Op("CCR_RESTORE"), vec![Operand::Def(Reg::Phys(crate::reg::CCR)), Operand::Use(kept)]);
            restore.sets_flags = true;
            tail.insert(second, restore);
        }
        let mut head_value: HashMap<Reg, Reg> = HashMap::default();
        let mut other_value: HashMap<Reg, Reg> = HashMap::default();
        let mut phis = Vec::new();
        for cmov in &cmovs {
            let (result, on_false, on_true, cond) = cmov_parts(cmov)?;
            let (when_true, when_false) = if cond == first { (on_true, on_false) } else { (on_false, on_true) };
            let on_head = head_value.get(&when_true).copied().unwrap_or(when_true);
            let on_other = other_value.get(&when_false).copied().unwrap_or(when_false);
            head_value.insert(result, on_head);
            other_value.insert(result, on_other);
            phis.push(Phi { result, incoming: vec![(at, on_head), (at + 1, on_other)] });
        }
        let (otherwise, join) = (next_id, next_id + 1);
        next_id += 2;
        function.move_odds(function.blocks[at].id, join);
        let mut jump = Inst::new(Kind::Op(branch), vec![Operand::Block(join)]);
        jump.terminator = true;
        jump.reads_flags = true;
        function.blocks[at].insts.extend(hoisted);
        function.blocks[at].insts.push(jump);
        function.blocks.insert(at + 1, Block { id: otherwise, insts: Vec::new(), phis: Vec::new() });
        function.blocks.insert(at + 2, Block { id: join, insts: tail, phis });
        // the join is where control leaves the original block: other phis name
        // it, and every block after the original moved down by two
        for (index, block) in function.blocks.iter_mut().enumerate() {
            if index == at + 2 {
                continue;
            }
            for phi in &mut block.phis {
                for (pred, _) in &mut phi.incoming {
                    if *pred == at {
                        *pred = at + 2;
                    } else if *pred > at {
                        *pred += 2;
                    }
                }
            }
        }
        at += 1;
    }
    Ok(())
}
