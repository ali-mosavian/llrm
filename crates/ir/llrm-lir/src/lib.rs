//! The machine operand model: `Reg`, `Held`, `Imm`, `Address`, `Mem`, `Loc`,
//! `Effects`, `Operation` and `Semantics`. The machine-semantics
//! vocabulary, in a crate of its own so the
//! BC lifter and the backend both depend on it and neither owns it.
//!
//! This is deliberately distinct from the existing `MachineInstruction`
//! representation.  Python LIR carries selected semantics, source-byte
//! provenance, and value identities before allocation; those facts must not be
//! projected onto the newer generic selected-IR model.

use std::collections::BTreeSet;
use std::fmt;
use std::hash::Hash;
use std::sync::LazyLock;

pub use llrm_omf::module::{Addr, Space};
use llrm_support::pyrepr::{self, Repr};

use crate::registers::RegId;

pub mod flag;
mod root;
pub mod valuelanes;

pub use root::root;

pub mod registers;
pub use registers::{FRAME, STACK};

/// One physical register operand, at the instruction's width.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Reg {
    pub register: RegId,
    pub width: u32,
}

/// The eight x87 registers, top first.
fn x87_stack() -> &'static [RegId; 8] {
    static STACK: std::sync::OnceLock<[RegId; 8]> = std::sync::OnceLock::new();
    STACK.get_or_init(|| {
        let mut found = RegId::values().filter(|one| one.is_st());
        std::array::from_fn(|_| found.next().expect("eight x87 registers"))
    })
}

impl Reg {
    /// The x87 register `st(index)`, relative to the current top. A float is
    /// ten bytes there. The stack is eight deep: a deeper position names no
    /// register, and nothing encodes it.
    pub fn st(index: u32) -> Self {
        let register = x87_stack().get(index as usize).copied().unwrap_or_default();
        Self { register, width: 10 }
    }

    /// Its position, where it is an x87 register.
    pub fn st_index(&self) -> Option<u32> {
        if !self.register.is_st() {
            return None;
        }
        x87_stack().iter().position(|one| *one == self.register).map(|index| index as u32)
    }
}

/// An SSA value held in an as-yet undecided physical register.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Held {
    pub value: u32,
    pub width: u32,
    /// The byte of the value the operand starts at (a sub-register index:
    /// `AH` is byte 1); 0 for the low part.
    pub offset: u32,
}

impl Held {
    /// The bytes of the value this operand names: the low `width` (the high
    /// byte of a register, AH, is not yet a way to spell an operand; C1
    /// step 1).
    pub const fn lanes(&self) -> valuelanes::ValueLanes {
        valuelanes::ValueLanes::at(self.offset, self.width)
    }
}

/// An immediate instruction operand.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Imm {
    pub value: i64,
    pub width: u32,
    pub address: Option<Addr>,
}

/// An address used as a value, rather than a memory access.
///
/// Equality and hashing take every
/// field: two addresses spelled through different registers or displacements
/// are different addresses. (Python left the encoding fields out;
/// that made `==` mean "the same address modulo how it is encoded", which is no
/// answer to the question a caller asks of two operands that will be emitted.)
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct AddressRef {
    pub addr: Option<Addr>,
    pub through: RegId,
    pub index_through: RegId,
    pub scale: i64,
    pub offset: i64,
    pub disp_width: u32,
}

impl AddressRef {
    pub const fn new(addr: Option<Addr>) -> Self {
        Self { addr, through: RegId::None, index_through: RegId::None, scale: 1, offset: 0, disp_width: 0 }
    }
}

impl AddressRef {
    /// The same address, not necessarily spelled the same way: `==` less its
    /// encoding fields, which are the registers it is reached through, its
    /// scale, and the displacement of one that has an `addr`.
    pub fn same_place(
        &self,
        other: &Self,
    ) -> bool {
        self.addr == other.addr && (self.addr.is_some() || self.offset == other.offset)
    }

    /// Its displacement is BP's: see `Mem::in_frame`.
    pub fn in_frame(&self) -> bool {
        _in_frame(self.addr)
    }
}

/// A memory operand.
///
/// Equality and hashing take every field,
/// the encoding details (`through`, `offset`, `disp_width`, `index_through`)
/// included: see `Address`.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Mem {
    pub addr: Option<Addr>,
    pub width: u32,
    pub through: RegId,
    pub offset: i64,
    pub disp_width: u32,
    pub base: Option<Held>,
    pub stack_argument: bool,
    pub selector: Option<Held>,
    pub index: Option<Held>,
    pub scale: i64,
    pub index_through: RegId,
    /// Lowering proved (`valuefacts::exact_offsets`) that this address names
    /// the same byte summed through 32-bit registers: its start is the
    /// object's, and every partial sum of its offset is a non-negative
    /// 16-bit integer.
    pub exact: bool,
}

impl Mem {
    /// The same cell, not necessarily spelled the same way: `==` less its
    /// encoding fields (`through`, `offset` of a cell that has an `addr`,
    /// `disp_width`, `index_through`, `exact`). What a caller means by "the
    /// same operand" when it asks of operands not yet emitted, or of one in
    /// two spellings.
    pub fn same_place(
        &self,
        other: &Self,
    ) -> bool {
        self.addr == other.addr
            && self.width == other.width
            && self.base == other.base
            && self.stack_argument == other.stack_argument
            && self.selector == other.selector
            && self.index == other.index
            && self.scale == other.scale
            && (self.addr.is_some() || self.offset == other.offset)
    }

    /// `self` is the word above `low`: the cell two bytes on, however either is
    /// spelled.
    pub fn word_above(
        &self,
        low: &Self,
    ) -> bool {
        self.same_place(&Self {
            addr: low.addr.map(|addr| addr.plus(2)),
            offset: if low.addr.is_some() { low.offset } else { low.offset + 2 },
            ..low.clone()
        })
    }

    /// Where this cell is, as the address an `lea` of it would name.
    pub fn address(&self) -> AddressRef {
        AddressRef {
            addr: self.addr,
            through: self.through,
            index_through: self.index_through,
            scale: self.scale,
            offset: self.offset,
            disp_width: self.disp_width,
        }
    }

    pub const fn new(
        addr: Option<Addr>,
        width: u32,
    ) -> Self {
        Self {
            addr,
            width,
            through: RegId::None,
            offset: 0,
            disp_width: 0,
            base: None,
            stack_argument: false,
            selector: None,
            index: None,
            scale: 1,
            index_through: RegId::None,
            exact: false,
        }
    }

    /// Its displacement is BP's: a frame cell, or an indexed one, which is
    /// spelled through BP with a literal displacement.
    pub fn in_frame(&self) -> bool {
        _in_frame(self.addr)
    }
}

fn _in_frame(addr: Option<Addr>) -> bool {
    // A frame reference is the frame's until layout resolves it; a register
    // named in an address is a value, whatever its name.
    addr.is_some_and(|addr| addr.space == Space::Frame)
}

/// What a [`Field`] says about the operand beside it.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FieldKind {
    /// A shifted register: `code` names the shift (lsl, lsr, ...).
    Shift,
    /// A condition: `code` is the target's condition code.
    Condition,
    /// An extended register: `code` names the extension (uxtw, sxtb, ...).
    Extend,
}

/// An instruction field that is no register, cell or value: a shift or
/// extension and its amount, or a condition. `code` is the target's numbering,
/// which its description names.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Field {
    pub kind: FieldKind,
    pub code: u8,
    pub amount: u8,
}

/// Every selected machine operand Python LIR may carry.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Loc {
    Reg(Reg),
    Mem(Mem),
    Imm(Imm),
    Address(AddressRef),
    Held(Held),
    Field(Field),
}

impl Loc {
    /// Where an operand that names memory is, however it is spelled: a cell's
    /// address, or the address an `lea` names. None for the rest.
    pub fn address(&self) -> Option<AddressRef> {
        match self {
            Loc::Mem(cell) => Some(cell.address()),
            Loc::Address(address) => Some(*address),
            _ => None,
        }
    }

    /// Whether this operand names a cell of the frame by its displacement
    /// from the frame register (`Mem::in_frame`, `AddressRef::in_frame`).
    pub fn in_frame(&self) -> bool {
        match self {
            Loc::Mem(cell) => cell.in_frame(),
            Loc::Address(address) => address.in_frame(),
            _ => false,
        }
    }

    /// This operand with its address changed by `change`, the rest of a cell
    /// as it was; an operand that names no memory as it is.
    pub fn map_address(
        &self,
        change: impl FnOnce(AddressRef) -> AddressRef,
    ) -> Loc {
        match self {
            Loc::Mem(cell) => {
                let AddressRef { addr, through, index_through, scale, offset, disp_width } = change(cell.address());
                Loc::Mem(Mem { addr, through, index_through, scale, offset, disp_width, ..cell.clone() })
            }
            Loc::Address(address) => Loc::Address(change(*address)),
            other => other.clone(),
        }
    }

    /// The x87 register `st(index)`.
    pub fn st(index: u32) -> Self {
        Loc::Reg(Reg::st(index))
    }

    /// Its position, where this is an x87 register.
    pub fn st_index(&self) -> Option<u32> {
        match self {
            Loc::Reg(register) => register.st_index(),
            _ => None,
        }
    }
}

pub use flag::Flag;

/// Conservative decoded effects of one selected operation.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Effects {
    pub defs: Option<BTreeSet<RegId>>,
    pub uses: Option<BTreeSet<RegId>>,
    pub flags_written: Flag,
    pub flags_read: Flag,
    pub loads: Vec<Mem>,
    pub stores: Vec<Mem>,
    pub fp_stack: bool,
    pub memory_complete: bool,
}

impl Effects {
    pub fn no_effect() -> Self {
        Self {
            defs: Some(BTreeSet::new()),
            uses: Some(BTreeSet::new()),
            flags_written: Flag::NONE,
            flags_read: Flag::NONE,
            loads: Vec::new(),
            stores: Vec::new(),
            fp_stack: false,
            memory_complete: false,
        }
    }

    /// Python `Effects.touches_memory`.
    pub const fn touches_memory(&self) -> bool {
        !self.loads.is_empty() || !self.stores.is_empty()
    }
}

/// Python `NO_EFFECT`.
pub static NO_EFFECT: LazyLock<Effects> = LazyLock::new(Effects::no_effect);

/// Python `ANY_MEMORY`: a single unknown-width, unknown-address memory cell.
pub static ANY_MEMORY: LazyLock<Vec<Mem>> = LazyLock::new(|| vec![Mem::new(None, 0)]);

/// What a selected operation computes.
///
/// The display spelling is the
/// Python `StrEnum` value, not a target opcode.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Operation {
    Move,
    Exchange,
    Address,
    Binary,
    Multiply,
    Divide,
    Compare,
    Unary,
    Funnel,
    Extend,
    Push,
    Pop,
    Leave,
    Fill,
    /// A string move, `movs`: cells from `ds:si` to `es:di`.
    Copy,
    Jump,
    Branch,
    Escape,
    Call,
    Return,
    Nothing,
    Restore,
    Data,
    FloatLoad,
    FloatStore,
    FloatArith,
    FloatArithPop,
    FloatUnary,
    Barrier,
    /// A select on a condition: `csel`, `csinc`, `csinv`, `csneg`, `fcsel`.
    Select,
    /// An integer multiply-add: `madd`, `msub`, `smaddl`, `umaddl`.
    MultiplyAdd,
    /// A fused float multiply-add; the negations are in the form's code:
    /// `fmadd`, `fmsub`, `fnmadd`, `fnmsub`.
    FloatMultiplyAdd,
    /// A bit-field move with its lsb and width as immediates: `ubfx`, `sbfx`,
    /// `bfi`, `bfxil`, `ubfiz`.
    BitField,
    /// Two registers from an address: `ldp`.
    LoadPair,
    /// Two registers to an address: `stp`.
    StorePair,
    /// A compare that runs only under a condition: `ccmp`, `ccmn`.
    ConditionalCompare,
}

impl Operation {
    pub const ALL: [Self; 36] = [
        Self::Move,
        Self::Exchange,
        Self::Address,
        Self::Binary,
        Self::Multiply,
        Self::Divide,
        Self::Compare,
        Self::Unary,
        Self::Funnel,
        Self::Extend,
        Self::Push,
        Self::Pop,
        Self::Leave,
        Self::Fill,
        Self::Copy,
        Self::Jump,
        Self::Branch,
        Self::Escape,
        Self::Call,
        Self::Return,
        Self::Nothing,
        Self::Restore,
        Self::Data,
        Self::FloatLoad,
        Self::FloatStore,
        Self::FloatArith,
        Self::FloatArithPop,
        Self::FloatUnary,
        Self::Barrier,
        Self::Select,
        Self::MultiplyAdd,
        Self::FloatMultiplyAdd,
        Self::BitField,
        Self::LoadPair,
        Self::StorePair,
        Self::ConditionalCompare,
    ];

    /// The operation `spelled` as `as_str` spells it, as `x86.instr` does.
    pub fn named(spelled: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|op| op.as_str() == spelled)
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Move => "move",
            Self::Exchange => "xchg",
            Self::Address => "addr",
            Self::Binary => "binary",
            Self::Multiply => "mul",
            Self::Divide => "div",
            Self::Compare => "cmp",
            Self::Unary => "unary",
            Self::Funnel => "funnel",
            Self::Extend => "extend",
            Self::Push => "push",
            Self::Pop => "pop",
            Self::Leave => "leave",
            Self::Fill => "fill",
            Self::Copy => "copy",
            Self::Jump => "jump",
            Self::Branch => "branch",
            Self::Escape => "escape",
            Self::Call => "call",
            Self::Return => "ret",
            Self::Nothing => "nothing",
            Self::Restore => "restore",
            Self::Data => "data",
            Self::FloatLoad => "fload",
            Self::FloatStore => "fstore",
            Self::FloatArith => "farith",
            Self::FloatArithPop => "farithp",
            Self::FloatUnary => "funary",
            Self::Barrier => "barrier",
            Self::Select => "select",
            Self::MultiplyAdd => "muladd",
            Self::FloatMultiplyAdd => "fmuladd",
            Self::BitField => "bitfield",
            Self::LoadPair => "ldpair",
            Self::StorePair => "stpair",
            Self::ConditionalCompare => "ccmp",
        }
    }
}

impl fmt::Display for Operation {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Typed selected semantics for one instruction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Semantics {
    pub op: Operation,
    pub name: Option<std::sync::Arc<str>>,
    pub dests: Vec<Loc>,
    pub sources: Vec<Loc>,
    pub target: Option<i64>,
    pub indirect: bool,
    /// A table jump (`indirect`, its one source the table's cell): the block
    /// each index of the table goes to. Empty for any other instruction.
    pub table: Vec<i64>,
    /// A table jump through a register (`table` set, its one source the
    /// register): the id of the data object that holds the table, which the
    /// jump's cell names when the table is read from memory.
    pub table_id: Option<i64>,
    /// An `indirectbr`: `table` is the blocks it may reach, and no data object
    /// holds them.
    pub computed: bool,
    /// A `rep` prefix on an instruction that is not a string operation
    /// (`IP_HAS_REPEAT`): `bsf` as `tzcnt` on a processor that has it.
    pub repeat: bool,
    /// A `lock` prefix: the read-modify-write is one atomic step.
    pub lock: bool,
    /// The bytes of its arguments an indirect call's callee pops, as `masm`
    /// reads them from the body's `call_pops`: the stack depth after the call.
    /// `None` where unknown, which an indirect call keeps the frame register
    /// for.
    pub pops: Option<i64>,
    /// The `(source, dest)` pairs the instruction ties, numbered as `sources`
    /// and `dests` are, where the producer knows them from the machine
    /// instruction itself (its own tied operands,
    /// `MachineInstr::isRegTiedToDefOperand`). A target's per-name rows
    /// (`@ties rows`) number operands as the description does, which is not
    /// these lists once an operand is dropped (a reserved register). None:
    /// the rows say.
    pub tied: Option<Vec<(usize, usize)>>,
}

impl Semantics {
    /// Whether a source names a cell, read or only addressed (`lea`): the
    /// operands' shape. Whether it reads memory is `Insn::may_load`.
    #[must_use]
    pub fn names_a_cell(&self) -> bool {
        self.sources.iter().any(|place| matches!(place, Loc::Mem(_)))
    }

    /// Whether a destination is a cell: the operands' shape. Whether it writes
    /// memory is `Insn::may_store`.
    #[must_use]
    pub fn writes_a_cell(&self) -> bool {
        self.dests.iter().any(|place| matches!(place, Loc::Mem(_)))
    }

    /// Whether any operand is a cell: the operands' shape.
    #[must_use]
    pub fn has_a_cell(&self) -> bool {
        self.names_a_cell() || self.writes_a_cell()
    }

    /// A copy with other operands and name, the rest carried over.
    #[must_use]
    pub fn with_operands(
        &self,
        name: Option<std::sync::Arc<str>>,
        dests: Vec<Loc>,
        sources: Vec<Loc>,
    ) -> Semantics {
        let Semantics {
            op,
            name: _,
            dests: _,
            sources: _,
            target,
            indirect,
            table,
            table_id,
            computed,
            repeat,
            lock,
            pops,
            tied,
        } = self;
        Semantics {
            op: *op,
            name,
            dests,
            sources,
            target: *target,
            indirect: *indirect,
            table: table.clone(),
            table_id: *table_id,
            computed: *computed,
            repeat: *repeat,
            lock: *lock,
            pops: *pops,
            tied: tied.clone(),
        }
    }
}

impl std::hash::Hash for Semantics {
    fn hash<H: std::hash::Hasher>(
        &self,
        state: &mut H,
    ) {
        // `table_id` is left out: a field added to the derived hash reordered
        // a hash-keyed container (two edge landings swapped their labels in
        // `level.nib` at m16). Equal values still hash alike.
        self.op.hash(state);
        self.name.hash(state);
        self.dests.hash(state);
        self.sources.hash(state);
        self.target.hash(state);
        self.indirect.hash(state);
        self.table.hash(state);
        self.repeat.hash(state);
        self.lock.hash(state);
        self.pops.hash(state);
    }
}

impl Semantics {
    /// The same instruction, its operands not necessarily spelled the same way
    /// (`Mem::same_place`).
    pub fn same_meaning(
        &self,
        other: &Self,
    ) -> bool {
        let same = |left: &[Loc], right: &[Loc]| {
            left.len() == right.len()
                && left.iter().zip(right).all(|pair| match pair {
                    (Loc::Mem(x), Loc::Mem(y)) => x.same_place(y),
                    (Loc::Address(x), Loc::Address(y)) => x.same_place(y),
                    (x, y) => x == y,
                })
        };
        self.op == other.op
            && self.name == other.name
            && self.target == other.target
            && self.indirect == other.indirect
            && self.table == other.table
            && self.table_id == other.table_id
            && self.computed == other.computed
            && self.repeat == other.repeat
            && self.lock == other.lock
            && self.pops == other.pops
            && same(&self.dests, &other.dests)
            && same(&self.sources, &other.sources)
    }

    /// `MachineInstr::isIdenticalTo`: the same operation on the same
    /// registers. A memory operand's `base`, `index` and `selector` are the
    /// allocator's names for the values the registers `through` and
    /// `index_through` hold, so two operands that go through the same
    /// registers are identical whatever the values are called (`machine_hash`
    /// leaves them out too).
    pub fn machine_eq(
        &self,
        other: &Self,
    ) -> bool {
        let loc = |left: &Loc, right: &Loc| match (left, right) {
            (Loc::Mem(x), Loc::Mem(y)) => {
                let named = |a: &Option<Held>, b: &Option<Held>| match (a, b) {
                    (Some(a), Some(b)) => a.width == b.width && a.offset == b.offset,
                    (None, None) => true,
                    _ => false,
                };
                x.addr == y.addr
                    && x.width == y.width
                    && x.through == y.through
                    && x.offset == y.offset
                    && x.disp_width == y.disp_width
                    && x.stack_argument == y.stack_argument
                    && x.scale == y.scale
                    && x.index_through == y.index_through
                    && x.exact == y.exact
                    && named(&x.base, &y.base)
                    && named(&x.selector, &y.selector)
                    && named(&x.index, &y.index)
            }
            (x, y) => x == y,
        };
        let locs =
            |left: &[Loc], right: &[Loc]| left.len() == right.len() && left.iter().zip(right).all(|(x, y)| loc(x, y));
        self.op == other.op
            && self.name == other.name
            && self.target == other.target
            && self.indirect == other.indirect
            && self.table == other.table
            && self.table_id == other.table_id
            && self.computed == other.computed
            && self.repeat == other.repeat
            && self.lock == other.lock
            && self.pops == other.pops
            && self.tied == other.tied
            && locs(&self.dests, &other.dests)
            && locs(&self.sources, &other.sources)
    }

    /// `HashMachineInstr` ([BranchFolding.cpp L322][pin]): a hash of the
    /// operation and of what its operands are, which the tail merge sorts its
    /// candidates by. Explicit and fixed, as the pin's is ("we can't use
    /// MachineOperand's hash_code here because it's not deterministic and we
    /// sort by hash value later"): a field added to `Semantics` that is no
    /// operand cannot move it, and so cannot reorder the merges.
    ///
    /// [pin]:
    ///     https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/CodeGen/BranchFolding.cpp#L322
    pub fn machine_hash(&self) -> u64 {
        // The opcode: the mnemonic where there is one, else the operation.
        let mut hash = match &self.name {
            Some(name) => {
                name.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
            }
            None => self.op as u64,
        };
        let mut place = 0u32;
        let mut operand = |value: u64, kind: u64| {
            hash = hash.wrapping_add(((value << 3) | kind) << (place & 31));
            place += 1;
        };
        for loc in self.dests.iter().chain(&self.sources) {
            match loc {
                Loc::Reg(reg) => operand(reg.register.index() as u64, 1),
                Loc::Imm(imm) => operand(imm.value as u64, 2),
                // The pin's memory operand is five: base, scale, index,
                // displacement and segment; a symbol is too hard, only its
                // offset.
                Loc::Mem(cell) => {
                    operand(cell.through.index() as u64, 1);
                    operand(cell.scale as u64, 2);
                    operand(cell.index_through.index() as u64, 1);
                    operand(cell.offset as u64, 2);
                }
                Loc::Address(address) => {
                    operand(address.through.index() as u64, 1);
                    operand(address.scale as u64, 2);
                    operand(address.index_through.index() as u64, 1);
                    operand(address.offset as u64, 2);
                }
                Loc::Held(held) => operand(u64::from(held.value), 3),
                Loc::Field(field) => operand(u64::from(field.code), 4),
            }
        }
        if let Some(target) = self.target {
            operand(target as u64, 5);
        }
        for block in &self.table {
            operand(*block as u64, 5);
        }
        hash
    }

    /// A call that is also the return: the epilogue, then a `jmp` to the
    /// callee. The callee is named by the instruction's id in a side table, so
    /// a copy of it has none (DEVIATE TD1).
    pub fn is_sibling_call(&self) -> bool {
        self.op == Operation::Return && self.name.as_deref() == Some("jmp")
    }

    /// The blocks a branch or jump names (its target, or each index of its
    /// table) are `to` of themselves: the same instruction going where `to`
    /// says; `None` where it names none of them differently.
    pub fn remapped(
        &self,
        to: impl Fn(i64) -> i64,
    ) -> Option<Self> {
        if !matches!(self.op, Operation::Branch | Operation::Jump) {
            return None;
        }
        let target = self.target.map(&to);
        let table: Vec<i64> = self.table.iter().map(|at| to(*at)).collect();
        (target != self.target || table != self.table).then(|| Self { target, table, ..self.clone() })
    }

    pub fn new(op: Operation) -> Self {
        Self {
            op,
            name: None,
            dests: Vec::new(),
            sources: Vec::new(),
            target: None,
            indirect: false,
            table: Vec::new(),
            table_id: None,
            computed: false,
            repeat: false,
            lock: false,
            pops: None,
            tied: None,
        }
    }
}

/// Python `UNMODELLED`.
pub static UNMODELLED: LazyLock<Semantics> = LazyLock::new(|| Semantics::new(Operation::Barrier));

/// Python `RESTORE_IDIOM`.
pub static RESTORE_IDIOM: LazyLock<Semantics> = LazyLock::new(|| Semantics {
    op: Operation::Restore,
    name: Some("restore".into()),
    dests: Vec::new(),
    sources: Vec::new(),
    target: None,
    indirect: false,
    table: Vec::new(),
    table_id: None,
    computed: false,
    repeat: false,
    lock: false,
    pops: None,
    tied: None,
});

/// Python `TABLE_DATA`.
pub static TABLE_DATA: LazyLock<Semantics> = LazyLock::new(|| Semantics::new(Operation::Data));

/// The values one operand names: at most three (a cell's base, index and
/// selector), kept in the value itself, so that asking for them of every
/// operand of every instruction allocates nothing.
#[derive(Clone, Copy, Debug)]
pub struct Values {
    held: [Held; 3],
    len: usize,
}

impl std::ops::Deref for Values {
    type Target = [Held];

    fn deref(&self) -> &[Held] {
        &self.held[..self.len]
    }
}

impl PartialEq<Vec<Held>> for Values {
    fn eq(
        &self,
        other: &Vec<Held>,
    ) -> bool {
        **self == **other
    }
}

impl IntoIterator for Values {
    type Item = Held;
    type IntoIter = std::iter::Take<std::array::IntoIter<Held, 3>>;

    fn into_iter(self) -> Self::IntoIter {
        self.held.into_iter().take(self.len)
    }
}

/// Python `values`: every SSA value named by one selected operand.
pub fn values(where_: &Loc) -> Values {
    let nothing = Held { value: 0, width: 0, offset: 0 };
    let mut found = Values { held: [nothing; 3], len: 0 };
    let mut named = |held: &Held| {
        found.held[found.len] = *held;
        found.len += 1;
    };
    match where_ {
        Loc::Held(held) => named(held),
        Loc::Mem(memory) => {
            for held in [memory.base, memory.index, memory.selector].iter().flatten() {
                named(held);
            }
        }
        Loc::Reg(_) | Loc::Imm(_) | Loc::Address(_) | Loc::Field(_) => {}
    }
    found
}

/// Python `mapped`: replace every SSA value nested in one selected operand.
pub fn mapped<F>(
    where_: &Loc,
    mut made: F,
) -> Loc
where
    F: FnMut(&Held) -> Held,
{
    match where_ {
        Loc::Held(held) => Loc::Held(made(held)),
        Loc::Mem(memory) if memory.base.is_some() || memory.selector.is_some() || memory.index.is_some() => {
            let mut mapped = memory.clone();
            mapped.base = memory.base.as_ref().map(&mut made);
            mapped.index = memory.index.as_ref().map(&mut made);
            mapped.selector = memory.selector.as_ref().map(&mut made);
            Loc::Mem(mapped)
        }
        _ => where_.clone(),
    }
}

/// Python `restoring`: one wide value returned to the two original halves.
pub fn restoring(
    wide: Loc,
    low: Loc,
    high: Loc,
) -> Semantics {
    Semantics {
        op: Operation::Restore,
        name: Some("restore".into()),
        dests: vec![low, high],
        sources: vec![wide],
        target: None,
        indirect: false,
        table: Vec::new(),
        table_id: None,
        computed: false,
        repeat: false,
        lock: false,
        pops: None,
        tied: None,
    }
}

/// Python `modelled`.
pub fn modelled(semantics: &Semantics) -> bool {
    semantics.op != Operation::Barrier
}

/// Python `barrier`.
pub fn barrier(semantics: &Semantics) -> bool {
    semantics.op == Operation::Barrier
}

#[cfg(test)]
mod tests {
    use super::root;
    use super::*;

    /// Only a `jmp` return is a sibling call: a plain `ret`, and a `jmp` that
    /// is a jump, are not (a copy of the first has no callee; neither of
    /// the others needs one).
    #[test]
    fn only_a_jmp_return_is_a_sibling_call() {
        let named = |op, name: &str| Semantics { name: Some(name.into()), ..Semantics::new(op) };
        assert!(named(Operation::Return, "jmp").is_sibling_call());
        assert!(!named(Operation::Return, "ret").is_sibling_call());
        assert!(!named(Operation::Jump, "jmp").is_sibling_call());
    }

    /// An indexed access through a register that holds a value (`[ebp+edx-16]`,
    /// the frame register freed) is not a frame cell: relayout moved its
    /// displacement by the frame's hole and nib's dictionary lookups read 16
    /// bytes off (tests/run nib/flat_containers at -O2). A frame cell is the
    /// frame's by its space, indexed or not, never by the register's name.
    #[test]
    fn a_frame_cell_is_the_frames_by_its_space_not_by_its_register() {
        let table = |space| Mem {
            through: RegId::EBP,
            index: Some(Held { value: 2, width: 4, offset: 0 }),
            index_through: RegId::EDX,
            ..Mem::new(Some(Addr::new(space, -16)), 4)
        };
        assert!(table(Space::Frame).in_frame(), "an indexed frame array is the frame's");
        assert!(!table(Space::Literal).in_frame(), "EBP in a literal address is a value");
    }

    #[test]
    fn root_normalises_every_sub_register_of_the_ax_pair() {
        // Port of tests/test_ir.
        // py::test_root_normalises_every_sub_register_of_the_ax_pair.
        for register in [RegId::AL, RegId::AH, RegId::AX, RegId::EAX] {
            assert_eq!(root(register), RegId::EAX);
        }
    }

    /// isel keeps a based cell's displacement only in `offset`; leaving it out
    /// of equality made [p] and [p+2] one cell.
    #[test]
    fn two_addressless_cells_at_different_displacements_are_different_cells() {
        let at = |offset| Mem { base: Some(Held { value: 1, width: 2, offset: 0 }), offset, ..Mem::new(None, 2) };
        assert_ne!(at(0), at(2));
        let address = |offset| AddressRef { offset, ..AddressRef::new(None) };
        assert_ne!(address(0), address(2));
    }

    #[test]
    fn two_cells_reached_by_different_values_are_different_cells() {
        // Port of tests/test_ir.
        // py::test_two_cells_reached_by_different_values_are_different_cells.
        let mut left = Mem::new(None, 2);
        left.base = Some(Held { value: 1, width: 2, offset: 0 });
        left.through = RegId::BX;
        let mut right = left.clone();
        right.base = Some(Held { value: 2, width: 2, offset: 0 });
        right.through = RegId::SI;

        assert_ne!(left, right);
    }

    /// `==` left out how an operand is spelled (`through`, `offset` of a cell
    /// with an address, `disp_width`, `index_through`), so every caller
    /// that asked whether two operands are the same asked whether they are the
    /// same modulo their encoding: a cache of decoded instructions gave `mov
    /// es,[bx+2]` for `mov es,[si+2]`.
    #[test]
    fn how_a_memory_operand_is_spelled_is_part_of_its_identity() {
        let mut left = Mem::new(Some(Addr::new(Space::Segment, 4)), 2);
        left.base = Some(Held { value: 4, width: 2, offset: 0 });
        let hash = |memory: &Mem| {
            use std::hash::Hasher;
            let mut state = std::collections::hash_map::DefaultHasher::new();
            memory.hash(&mut state);
            state.finish()
        };
        for change in [
            |cell: &mut Mem| cell.through = RegId::BX,
            |cell: &mut Mem| cell.offset = 6,
            |cell: &mut Mem| cell.disp_width = 2,
            |cell: &mut Mem| cell.index_through = RegId::DI,
        ] {
            let mut right = left.clone();
            change(&mut right);
            assert_ne!(left, right);
            assert_ne!(hash(&left), hash(&right));
        }
        let address = |through| AddressRef { through, ..AddressRef::new(Some(Addr::new(Space::Segment, 4))) };
        assert_ne!(address(RegId::BX), address(RegId::SI));
        assert_eq!(left, left.clone());
    }

    #[test]
    fn values_finds_a_held_wherever_it_is() {
        // Port of tests/test_ir.py::test_values_finds_a_held_wherever_it_is.
        let held = Held { value: 7, width: 2, offset: 0 };
        assert_eq!(values(&Loc::Held(held)), vec![held]);

        let mut memory = Mem::new(None, 4);
        memory.base = Some(held);
        memory.index = Some(Held { value: 8, width: 2, offset: 0 });
        memory.selector = Some(Held { value: 9, width: 2, offset: 0 });
        assert_eq!(
            values(&Loc::Mem(memory)),
            vec![held, Held { value: 8, width: 2, offset: 0 }, Held { value: 9, width: 2, offset: 0 }],
        );
    }

    #[test]
    fn mapped_replaces_a_nested_base_and_leaves_the_rest() {
        // Port of tests/test_ir.
        // py::test_mapped_replaces_a_nested_base_and_leaves_the_rest.
        let mut memory = Mem::new(Some(Addr::new(Space::Far, 8)), 4);
        memory.base = Some(Held { value: 1, width: 2, offset: 0 });
        memory.selector = Some(Held { value: 2, width: 2, offset: 0 });
        memory.index = Some(Held { value: 3, width: 2, offset: 0 });
        memory.through = RegId::BX;

        let Loc::Mem(mapped_memory) = mapped(&Loc::Mem(memory.clone()), |held| Held {
            value: held.value + 10,
            width: held.width,
            offset: held.offset,
        }) else {
            panic!("a memory operand remains memory");
        };
        assert_eq!(mapped_memory.base, Some(Held { value: 11, width: 2, offset: 0 }));
        assert_eq!(mapped_memory.index, Some(Held { value: 13, width: 2, offset: 0 }));
        assert_eq!(mapped_memory.selector, Some(Held { value: 12, width: 2, offset: 0 }));
        assert_eq!(mapped_memory.through, memory.through);
        assert_eq!(mapped_memory.addr, memory.addr);
    }

    #[test]
    fn restoring_and_modelled_barrier_keep_the_python_contract() {
        let restored = restoring(
            Loc::Held(Held { value: 1, width: 4, offset: 0 }),
            Loc::Held(Held { value: 2, width: 2, offset: 0 }),
            Loc::Held(Held { value: 3, width: 2, offset: 0 }),
        );
        assert_eq!(restored.op, Operation::Restore);
        assert_eq!(restored.name.as_deref(), Some("restore"));
        assert_eq!(restored.dests.len(), 2);
        assert!(modelled(&restored));
        assert!(barrier(&UNMODELLED));
        assert!(!modelled(&UNMODELLED));
    }

    #[test]
    fn restore_and_table_carry_their_own_operations() {
        // Port of tests/test_ir.
        // py::test_a_restore_and_a_table_carry_their_own_operations.
        assert_eq!(RESTORE_IDIOM.op, Operation::Restore);
        assert_eq!(TABLE_DATA.op, Operation::Data);
        for operation in Operation::ALL {
            let semantics = Semantics::new(operation);
            assert_eq!(modelled(&semantics), !barrier(&semantics));
        }
    }

    #[test]
    fn effects_and_any_memory_keep_the_python_field_contract() {
        assert_eq!(*NO_EFFECT, Effects::no_effect());
        assert!(!NO_EFFECT.touches_memory());
        assert_eq!(ANY_MEMORY.len(), 1);
        assert_eq!(ANY_MEMORY[0], Mem::new(None, 0));

        let effects = Effects {
            defs: None,
            uses: None,
            flags_written: Flag::CF.union(Flag::ZF),
            flags_read: Flag::PF,
            loads: vec![Mem::new(None, 2)],
            stores: Vec::new(),
            fp_stack: true,
            memory_complete: true,
        };
        assert!(effects.touches_memory());
        assert_eq!(effects.flags_written.bits(), Flag::CF.bits() | Flag::ZF.bits());
    }

    #[test]
    fn the_same_place_ignores_encoding_details_but_not_the_address() {
        let left = AddressRef::new(Some(Addr::new(Space::Literal, 12)));
        let mut right = left.clone();
        right.through = RegId::BX;
        right.index_through = RegId::SI;
        right.scale = 4;
        right.offset = -8;
        right.disp_width = 2;
        assert!(left.same_place(&right) && left != right);
        let moved = AddressRef::new(Some(Addr::new(Space::Literal, 14)));
        assert!(!left.same_place(&moved));
        assert!(Addr::new(Space::Frame, -2).direct());
        assert_eq!(Addr::new(Space::Frame, -2).plus(4).disp, 2);
    }
}

/// `Register_` is an int to Python, and prints as one.
fn register_repr(register: RegId) -> String {
    (register.index() as u32).to_string()
}

impl Operation {
    /// An x87 stack instruction.
    pub const fn is_x87(self) -> bool {
        matches!(
            self,
            Self::FloatLoad | Self::FloatStore | Self::FloatArith | Self::FloatArithPop | Self::FloatUnary
        )
    }

    /// The member name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Move => "MOVE",
            Self::Exchange => "EXCHANGE",
            Self::Address => "ADDRESS",
            Self::Binary => "BINARY",
            Self::Multiply => "MULTIPLY",
            Self::Divide => "DIVIDE",
            Self::Compare => "COMPARE",
            Self::Unary => "UNARY",
            Self::Funnel => "FUNNEL",
            Self::Extend => "EXTEND",
            Self::Push => "PUSH",
            Self::Pop => "POP",
            Self::Leave => "LEAVE",
            Self::Fill => "FILL",
            Self::Copy => "COPY",
            Self::Jump => "JUMP",
            Self::Branch => "BRANCH",
            Self::Escape => "ESCAPE",
            Self::Call => "CALL",
            Self::Return => "RETURN",
            Self::Nothing => "NOTHING",
            Self::Restore => "RESTORE",
            Self::Data => "DATA",
            Self::FloatLoad => "FLOAT_LOAD",
            Self::FloatStore => "FLOAT_STORE",
            Self::FloatArith => "FLOAT_ARITH",
            Self::FloatArithPop => "FLOAT_ARITH_POP",
            Self::FloatUnary => "FLOAT_UNARY",
            Self::Barrier => "BARRIER",
            Self::Select => "SELECT",
            Self::MultiplyAdd => "MULTIPLY_ADD",
            Self::FloatMultiplyAdd => "FLOAT_MULTIPLY_ADD",
            Self::BitField => "BIT_FIELD",
            Self::LoadPair => "LOAD_PAIR",
            Self::StorePair => "STORE_PAIR",
            Self::ConditionalCompare => "CONDITIONAL_COMPARE",
        }
    }
}

impl Repr for Operation {
    fn repr(&self) -> String {
        pyrepr::str_enum("Operation", self.name(), self.as_str())
    }
}

impl Repr for Reg {
    fn repr(&self) -> String {
        pyrepr::dataclass("Reg", &[("register", register_repr(self.register)), ("width", self.width.repr())])
    }
}

impl Repr for Held {
    fn repr(&self) -> String {
        pyrepr::dataclass("Held", &[("value", self.value.repr()), ("width", self.width.repr())])
    }
}

impl Repr for Imm {
    fn repr(&self) -> String {
        pyrepr::dataclass(
            "Imm",
            &[("value", self.value.repr()), ("width", self.width.repr()), ("address", self.address.repr())],
        )
    }
}

impl Repr for AddressRef {
    fn repr(&self) -> String {
        pyrepr::dataclass(
            "Address",
            &[
                ("addr", self.addr.repr()),
                ("through", register_repr(self.through)),
                ("index", register_repr(self.index_through)),
                ("scale", self.scale.repr()),
                ("offset", self.offset.repr()),
                ("disp_width", self.disp_width.repr()),
            ],
        )
    }
}

impl Repr for Mem {
    fn repr(&self) -> String {
        pyrepr::dataclass(
            "Mem",
            &[
                ("addr", self.addr.repr()),
                ("width", self.width.repr()),
                ("through", register_repr(self.through)),
                ("offset", self.offset.repr()),
                ("disp_width", self.disp_width.repr()),
                ("base", self.base.repr()),
                ("stack_argument", self.stack_argument.repr()),
                ("selector", self.selector.repr()),
                ("index", self.index.repr()),
                ("scale", self.scale.repr()),
                ("index_through", register_repr(self.index_through)),
            ],
        )
    }
}

impl Repr for Loc {
    fn repr(&self) -> String {
        match self {
            Loc::Reg(one) => one.repr(),
            Loc::Mem(one) => one.repr(),
            Loc::Imm(one) => one.repr(),
            Loc::Address(one) => one.repr(),
            Loc::Held(one) => one.repr(),
            Loc::Field(one) => format!("Field({:?}, code={}, amount={})", one.kind, one.code, one.amount),
        }
    }
}

impl Repr for Semantics {
    fn repr(&self) -> String {
        pyrepr::dataclass(
            "Semantics",
            &[
                ("op", self.op.repr()),
                ("name", self.name.as_deref().map(str::to_owned).repr()),
                ("dests", pyrepr::tuple(&self.dests)),
                ("sources", pyrepr::tuple(&self.sources)),
                ("target", self.target.repr()),
                ("indirect", self.indirect.repr()),
            ],
        )
    }
}

#[cfg(test)]
mod repr_tests {
    use super::*;

    /// Expected strings printed by Python's `repr` of the same values.
    #[test]
    fn reprs_match_python() {
        assert_eq!(
            Mem::new(None, 2).repr(),
            "Mem(addr=None, width=2, through=0, offset=0, disp_width=0, base=None, stack_argument=False, \
             selector=None, index=None, scale=1, index_through=0)"
        );
        assert_eq!(
            AddressRef::new(None).repr(),
            "Address(addr=None, through=0, index=0, scale=1, offset=0, disp_width=0)"
        );
        assert_eq!(Held { value: 3, width: 2, offset: 0 }.repr(), "Held(value=3, width=2)");
        let semantics = Semantics {
            name: Some("mov".into()),
            dests: vec![Loc::Reg(Reg { register: RegId::AX, width: 2 })],
            sources: vec![Loc::Imm(Imm { value: 1, width: 2, address: None })],
            ..Semantics::new(Operation::Move)
        };
        assert_eq!(
            semantics.repr(),
            "Semantics(op=<Operation.MOVE: 'move'>, name='mov', dests=(Reg(register=21, width=2),), \
             sources=(Imm(value=1, width=2, address=None),), target=None, indirect=False)"
        );
    }
}
