//! Runs MIR with LLVM's semantics, poison included: the oracle a transformed
//! function is checked against, itself checked against `lli`.
//!
//! Memory is one flat, byte-addressed space laid out by the module's
//! datalayout; every address space maps onto it, so `addrspacecast` keeps
//! the address. Each byte also records whether it holds poison.

use crate::context::{ConstantExpr, ConstantId, ConstantKind, GlobalId, mask, signed};
use crate::datalayout::{DataLayout, float_bits};
use crate::facts::Facts;
use crate::hash::HashMap;
use crate::intrinsics::{Intrinsic, ReduceKind};
use crate::module::{BlockId, Function, GlobalKind, MetadataOperand, Module, Operand, ValueDef, ValueId};
use crate::opcode::{AtomicKind, Attribute, BinaryOp, CastOp, Flags, FloatPredicate, IntPredicate, Opcode, RmwOp};
use crate::types::{FloatKind, Type, TypeId};

#[derive(Clone, Debug, PartialEq)]
pub enum Val {
    Int {
        bits: u128,
        width: u32,
    },
    /// IEEE bits: a `float`'s in the low 32.
    Float(FloatKind, u64),
    Ptr(u64),
    Aggregate(Vec<Val>),
    Poison,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Trap {
    /// Behaviour LLVM leaves undefined: the program has none.
    Undefined(String),
    /// What this interpreter does not model.
    Unsupported(String),
    OutOfFuel,
}

type Run<T> = Result<T, Trap>;

fn undefined<T>(why: impl Into<String>) -> Run<T> {
    Err(Trap::Undefined(why.into()))
}

fn unsupported<T>(why: impl Into<String>) -> Run<T> {
    Err(Trap::Unsupported(why.into()))
}

/// Runs `@name` on `arguments` with at most `fuel` instructions.
pub fn run(
    module: &Module,
    name: &str,
    arguments: Vec<Val>,
    fuel: u64,
) -> Run<Val> {
    let mut machine = Machine::new(module, fuel)?;
    let id = module.named(name).ok_or_else(|| Trap::Unsupported(format!("no @{name}")))?;
    machine.call(id, arguments)
}

/// [`run`], with the function's own stated facts checked as it goes: a trap
/// where a `noalias` parameter's memory is also reached some other way and
/// one of the accesses writes, where a `readonly` parameter's memory is
/// written through it, where a `nonnull` parameter is null, and where a value
/// is outside a `range` stated of a parameter, the result or an instruction.
/// The oracle a stated fact is tested against.
/// Only accesses the function makes itself, through a pointer it can trace
/// to a parameter, a slot or a global (also through a stack slot written
/// once), are compared.
pub fn run_checked(
    module: &Module,
    name: &str,
    arguments: Vec<Val>,
    fuel: u64,
) -> Run<Val> {
    let mut machine = Machine::new(module, fuel)?;
    machine.checked = true;
    let id = module.named(name).ok_or_else(|| Trap::Unsupported(format!("no @{name}")))?;
    machine.call(id, arguments)
}

struct Machine<'m> {
    module: &'m Module,
    layout: DataLayout,
    memory: Vec<u8>,
    poison: Vec<bool>,
    addresses: HashMap<GlobalId, u64>,
    fuel: u64,
    /// Near objects (address space 0 globals and allocas) sit below
    /// NEAR_END, where a 16-bit pointer reaches them; this is their next free
    /// byte, restored when a call returns. Far objects sit above.
    near_top: u64,
    /// Whether stated facts are checked.
    checked: bool,
}

/// What a pointer is traced to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Root {
    Param(u32),
    Object(Operand),
}

/// An access a function made: through what, which bytes, and whether it wrote.
struct Touch {
    root: Root,
    start: u64,
    end: u64,
    write: bool,
}

const NEAR_END: u64 = 0x1_0000;

impl<'m> Machine<'m> {
    fn new(
        module: &'m Module,
        fuel: u64,
    ) -> Run<Self> {
        let layout = match &module.datalayout {
            Some(text) => DataLayout::parse(text).map_err(Trap::Unsupported)?,
            None => DataLayout::default(),
        };
        if module.context.types.contains(&Type::Float(FloatKind::F128)) {
            return unsupported("an fp128: the interpreter evaluates floats as doubles");
        }
        // Address 0 is null; nothing is allocated there.
        let end = NEAR_END as usize;
        let mut machine = Self {
            module,
            layout,
            memory: vec![0; end],
            poison: vec![false; end],
            addresses: HashMap::default(),
            fuel,
            near_top: 16,
            checked: false,
        };
        for (at, global) in module.globals.iter().enumerate() {
            let (size, align) = match &global.kind {
                GlobalKind::Variable(variable) => {
                    let types = &module.context.types;
                    (
                        machine.layout.alloc_size(types, variable.ty).max(1),
                        variable.align.unwrap_or(1).max(machine.layout.align(types, variable.ty)),
                    )
                }
                GlobalKind::Function(_) => (1, 1),
            };
            let near = matches!(global.kind, GlobalKind::Variable(_)) && global.address_space == 0;
            let address = match &global.kind {
                _ if near => machine.allocate_near(size, align)?,
                GlobalKind::Variable(_) => machine.allocate(size, align),
                GlobalKind::Function(_) => machine.append(size),
            };
            machine.addresses.insert(GlobalId(at as u32), address);
        }
        for (at, global) in module.globals.iter().enumerate() {
            if let GlobalKind::Variable(variable) = &global.kind
                && let Some(initializer) = variable.initializer
            {
                let value = machine.constant(initializer)?;
                let address = machine.addresses[&GlobalId(at as u32)];
                machine.store(&value, variable.ty, address)?;
            }
        }
        Ok(machine)
    }

    fn allocate_near(
        &mut self,
        size: u64,
        align: u64,
    ) -> Run<u64> {
        let start = self.near_top.next_multiple_of(align.max(1));
        if start + size > NEAR_END {
            return unsupported("near objects past 64K");
        }
        self.memory[start as usize..(start + size) as usize].fill(0);
        self.poison[start as usize..(start + size) as usize].fill(false);
        self.near_top = start + size;
        Ok(start)
    }

    /// An address past everything, for what is never read: a function.
    fn append(
        &mut self,
        size: u64,
    ) -> u64 {
        let start = self.memory.len() as u64;
        self.memory.resize((start + size) as usize, 0);
        self.poison.resize((start + size) as usize, false);
        start
    }

    /// A far object, at the start of a 64K segment of its own.
    fn allocate(
        &mut self,
        size: u64,
        align: u64,
    ) -> u64 {
        let start = (self.memory.len() as u64).next_multiple_of(align.max(NEAR_END));
        self.memory.resize((start + size) as usize, 0);
        self.poison.resize((start + size) as usize, false);
        start
    }

    fn types(&self) -> &'m crate::types::Types {
        &self.module.context.types
    }

    // ---- values and memory

    fn zero(
        &self,
        ty: TypeId,
    ) -> Val {
        let types = self.types();
        match types.get(ty) {
            Type::Int(width) => Val::Int { bits: 0, width: *width },
            Type::Float(kind) => Val::Float(*kind, 0),
            Type::Pointer(_) => Val::Ptr(0),
            Type::Array { element, count } => Val::Aggregate((0..*count).map(|_| self.zero(*element)).collect()),
            Type::Vector { element, count } => Val::Aggregate((0..*count).map(|_| self.zero(*element)).collect()),
            _ => Val::Aggregate(types.fields(ty).unwrap_or_default().iter().map(|&one| self.zero(one)).collect()),
        }
    }

    fn constant(
        &self,
        id: ConstantId,
    ) -> Run<Val> {
        let constant = self.module.context.get(id);
        let types = self.types();
        Ok(match &constant.kind {
            ConstantKind::Int(bits) => {
                Val::Int { bits: *bits, width: types.int_bits(constant.ty).expect("an integer") }
            }
            ConstantKind::Float(bits) => match types.get(constant.ty) {
                Type::Float(kind) => Val::Float(*kind, *bits),
                _ => unreachable!("a floating constant"),
            },
            ConstantKind::Float128(_) => unreachable!("Machine::new refuses a module with an fp128"),
            // The interpreter evaluates an x87 value as a double.
            ConstantKind::Float80(bits) => match types.get(constant.ty) {
                Type::Float(kind) => Val::Float(*kind, crate::fp80::to_double_bits(*bits)),
                _ => unreachable!("a floating constant"),
            },
            ConstantKind::Null => Val::Ptr(0),
            ConstantKind::Poison => Val::Poison,
            // Any value is a legal undef; the interpreter picks zero.
            ConstantKind::Undef => self.zero(constant.ty),
            ConstantKind::Zero => self.zero(constant.ty),
            ConstantKind::Aggregate(members) => {
                Val::Aggregate(members.iter().map(|&one| self.constant(one)).collect::<Run<_>>()?)
            }
            ConstantKind::Bytes(bytes) => {
                Val::Aggregate(bytes.iter().map(|&b| Val::Int { bits: u128::from(b), width: 8 }).collect())
            }
            ConstantKind::Global(global) => Val::Ptr(self.addresses[global]),
            ConstantKind::Expr(ConstantExpr::BlockAddress { .. }) => return unsupported("a block's address"),
            ConstantKind::MetadataString(_) => return unsupported("a metadata string"),
            ConstantKind::Expr(ConstantExpr::Cast { op, value }) => {
                let from = self.module.context.get(*value).ty;
                cast(self.types(), &self.layout, *op, self.constant(*value)?, from, constant.ty, Flags::default())?
            }
            ConstantKind::Expr(ConstantExpr::Binary { op, lhs, rhs }) => {
                binary(*op, Flags::default(), self.constant(*lhs)?, self.constant(*rhs)?)?
            }
            ConstantKind::Expr(ConstantExpr::GetElementPtr { source, operands, .. }) => {
                let values: Vec<Val> = operands.iter().map(|&one| self.constant(one)).collect::<Run<_>>()?;
                self.gep(*source, constant.ty, &values)?
            }
        })
    }

    fn store(
        &mut self,
        value: &Val,
        ty: TypeId,
        address: u64,
    ) -> Run<()> {
        let types = self.types();
        match (types.get(ty), value) {
            (Type::Array { element, .. } | Type::Vector { element, .. }, Val::Aggregate(members)) => {
                let step = self.layout.alloc_size(types, *element);
                for (at, member) in members.iter().enumerate() {
                    self.store(member, *element, address + step * at as u64)?;
                }
                Ok(())
            }
            (Type::Struct { .. } | Type::Named(_), Val::Aggregate(members)) => {
                let (_, offsets) = self.layout.struct_layout(types, ty);
                let fields = types.fields(ty).unwrap_or_default().to_vec();
                for ((member, field), offset) in members.iter().zip(fields).zip(offsets) {
                    self.store(member, field, address + offset)?;
                }
                Ok(())
            }
            (Type::Float(FloatKind::X86Fp80), Val::Float(_, double)) => {
                let image = self.layout.f80_bytes(crate::types::x87_bits_of_double(*double));
                self.check_bounds(address, image.len() as u64)?;
                for (at, byte) in image.into_iter().enumerate() {
                    self.memory[address as usize + at] = byte;
                    self.poison[address as usize + at] = false;
                }
                Ok(())
            }
            _ => {
                let size = self.layout.store_size(types, ty);
                self.check_bounds(address, size)?;
                let (bits, poison) = match value {
                    Val::Poison => (0, true),
                    Val::Int { bits, .. } => (*bits, false),
                    Val::Float(_, bits) => (u128::from(*bits), false),
                    Val::Ptr(address) => (u128::from(*address), false),
                    Val::Aggregate(_) => return unsupported("an aggregate stored as a scalar"),
                };
                for at in 0..size {
                    let shift = if self.layout.big_endian { size - 1 - at } else { at };
                    self.memory[(address + at) as usize] = (bits >> (8 * shift)) as u8;
                    self.poison[(address + at) as usize] = poison;
                }
                Ok(())
            }
        }
    }

    fn load(
        &self,
        ty: TypeId,
        address: u64,
    ) -> Run<Val> {
        let types = self.types();
        match types.get(ty) {
            Type::Array { element, count } => {
                let step = self.layout.alloc_size(types, *element);
                (0..*count).map(|at| self.load(*element, address + step * at)).collect::<Run<_>>().map(Val::Aggregate)
            }
            Type::Vector { element, count } => {
                let step = self.layout.alloc_size(types, *element);
                (0..u64::from(*count))
                    .map(|at| self.load(*element, address + step * at))
                    .collect::<Run<_>>()
                    .map(Val::Aggregate)
            }
            Type::Struct { .. } | Type::Named(_) => {
                let (_, offsets) = self.layout.struct_layout(types, ty);
                let fields = types.fields(ty).unwrap_or_default();
                fields
                    .iter()
                    .zip(offsets)
                    .map(|(&field, offset)| self.load(field, address + offset))
                    .collect::<Run<_>>()
                    .map(Val::Aggregate)
            }
            Type::Float(FloatKind::X86Fp80) => {
                let size = self.layout.store_size(types, ty);
                self.check_bounds(address, size)?;
                let range = address as usize..(address + size) as usize;
                if self.poison[range.clone()].contains(&true) {
                    return Ok(Val::Poison);
                }
                let Some(bits) = self.layout.f80_value(&self.memory[range]) else {
                    return unsupported("an x86_fp80 image of the wrong size");
                };
                Ok(Val::Float(FloatKind::X86Fp80, crate::fp80::to_double_bits(bits)))
            }
            _ => {
                let size = self.layout.store_size(types, ty);
                self.check_bounds(address, size)?;
                let mut bits = 0u128;
                for at in 0..size {
                    if self.poison[(address + at) as usize] {
                        return Ok(Val::Poison);
                    }
                    let shift = if self.layout.big_endian { size - 1 - at } else { at };
                    bits |= u128::from(self.memory[(address + at) as usize]) << (8 * shift);
                }
                Ok(match types.get(ty) {
                    Type::Int(width) => Val::Int { bits: bits & mask(*width), width: *width },
                    Type::Float(kind) => Val::Float(*kind, bits as u64),
                    Type::Pointer(_) => Val::Ptr(bits as u64),
                    other => return unsupported(format!("a load of {other:?}")),
                })
            }
        }
    }

    fn check_bounds(
        &self,
        address: u64,
        size: u64,
    ) -> Run<()> {
        if address < 16 || address + size > self.memory.len() as u64 {
            return undefined(format!("an access of {size} bytes at {address:#x}, outside every object"));
        }
        Ok(())
    }

    // ---- functions

    fn call(
        &mut self,
        id: GlobalId,
        arguments: Vec<Val>,
    ) -> Run<Val> {
        let global = self.module.global(id);
        let name = global.name.owned().unwrap_or_default();
        let GlobalKind::Function(function) = &global.kind else {
            return undefined(format!("a call to the variable @{name}"));
        };
        if function.is_declaration() {
            return match Intrinsic::named(&name) {
                Some(intrinsic) => self.intrinsic(intrinsic, self.module.signature(function.ty).0, arguments),
                None => unsupported(format!("a call to the external @{name}")),
            };
        }
        let mark = self.near_top;
        let result = self.execute(function, arguments);
        self.near_top = mark;
        result
    }

    /// An intrinsic, in terms of the instructions that define it.
    fn intrinsic(
        &mut self,
        intrinsic: Intrinsic,
        returns: TypeId,
        arguments: Vec<Val>,
    ) -> Run<Val> {
        let void = Val::Aggregate(Vec::new());
        let argument = |at: usize| arguments[at].clone();
        Ok(match intrinsic {
            Intrinsic::WithOverflow { op, signed } => {
                let wrapped = binary(op, Flags::default(), argument(0), argument(1))?;
                let exact = binary(op, if signed { Flags::NSW } else { Flags::NUW }, argument(0), argument(1))?;
                let overflowed = match (&wrapped, exact) {
                    (Val::Poison, _) => Val::Poison,
                    (_, exact) => Val::Int { bits: u128::from(exact == Val::Poison), width: 1 },
                };
                Val::Aggregate(vec![wrapped, overflowed])
            }
            Intrinsic::Saturating { op, signed } => {
                let exact = binary(op, if signed { Flags::NSW } else { Flags::NUW }, argument(0), argument(1))?;
                match (exact, argument(0), argument(1)) {
                    (Val::Poison, Val::Int { bits, width }, Val::Int { .. }) => {
                        // Overflow is toward the first argument's sign when
                        // signed, else off the top (add) or bottom (sub).
                        let ones = if width == 128 { u128::MAX } else { (1u128 << width) - 1 };
                        let sign = 1u128 << (width - 1);
                        let bits = match (signed, op) {
                            (true, _) if bits & sign != 0 => sign,
                            (true, _) => ones >> 1,
                            (false, BinaryOp::Add) => ones,
                            (false, _) => 0,
                        };
                        Val::Int { bits, width }
                    }
                    (exact, _, _) => exact,
                }
            }
            // The lanes in order: any order is a valid choice where `reassoc`
            // says so, and the in-order one is always valid.
            Intrinsic::VectorReduce(kind) => {
                let (start, vector) =
                    if kind.is_float() { (Some(argument(0)), argument(1)) } else { (None, argument(0)) };
                let Val::Aggregate(lanes) = vector else { return Ok(Val::Poison) };
                let mut lanes = lanes.into_iter();
                let first = match start {
                    Some(start) => start,
                    None => lanes.next().unwrap_or(Val::Poison),
                };
                let mut result = first;
                for lane in lanes {
                    result = match kind {
                        ReduceKind::Add => binary(BinaryOp::Add, Flags::default(), result, lane)?,
                        ReduceKind::Mul => binary(BinaryOp::Mul, Flags::default(), result, lane)?,
                        ReduceKind::And => binary(BinaryOp::And, Flags::default(), result, lane)?,
                        ReduceKind::Or => binary(BinaryOp::Or, Flags::default(), result, lane)?,
                        ReduceKind::Xor => binary(BinaryOp::Xor, Flags::default(), result, lane)?,
                        ReduceKind::FAdd => binary(BinaryOp::FAdd, Flags::default(), result, lane)?,
                        ReduceKind::FMul => binary(BinaryOp::FMul, Flags::default(), result, lane)?,
                        ReduceKind::SMax | ReduceKind::SMin | ReduceKind::UMax | ReduceKind::UMin => {
                            let predicate = match kind {
                                ReduceKind::SMax => IntPredicate::Sgt,
                                ReduceKind::SMin => IntPredicate::Slt,
                                ReduceKind::UMax => IntPredicate::Ugt,
                                _ => IntPredicate::Ult,
                            };
                            match icmp(predicate, result.clone(), lane.clone()) {
                                Val::Int { bits: 1, .. } => result,
                                Val::Int { .. } => lane,
                                _ => Val::Poison,
                            }
                        }
                    };
                }
                result
            }
            Intrinsic::MinMax { signed, max } => {
                let predicate = match (signed, max) {
                    (true, true) => IntPredicate::Sgt,
                    (true, false) => IntPredicate::Slt,
                    (false, true) => IntPredicate::Ugt,
                    (false, false) => IntPredicate::Ult,
                };
                match icmp(predicate, argument(0), argument(1)) {
                    Val::Int { bits: 1, .. } => argument(0),
                    Val::Int { .. } => argument(1),
                    _ => Val::Poison,
                }
            }
            Intrinsic::BitCount(count) => {
                let Val::Int { bits, width } = argument(0) else { return Ok(Val::Poison) };
                // A zero is poison where the second argument says so.
                let zero_is_poison = count.has_zero_poison_flag() && matches!(argument(1), Val::Int { bits: 1, .. });
                if bits == 0 && zero_is_poison {
                    return Ok(Val::Poison);
                }
                Val::Int { bits: count.apply(bits, width), width }
            }
            Intrinsic::PtrMask => match (argument(0), argument(1)) {
                (Val::Ptr(address), Val::Int { bits, .. }) => Val::Ptr(address & bits as u64),
                _ => Val::Poison,
            },
            Intrinsic::ByteSwap => {
                let Val::Int { bits, width } = argument(0) else { return Ok(Val::Poison) };
                Val::Int { bits: bits.swap_bytes() >> (128 - width), width }
            }
            Intrinsic::BitReverse => {
                let Val::Int { bits, width } = argument(0) else { return Ok(Val::Poison) };
                Val::Int { bits: bits.reverse_bits() >> (128 - width), width }
            }
            Intrinsic::FunnelShift { left } => {
                let (Val::Int { bits: a, width }, Val::Int { bits: b, .. }, Val::Int { bits: by, .. }) =
                    (argument(0), argument(1), argument(2))
                else {
                    return Ok(Val::Poison);
                };
                // The amount is taken modulo the width; a zero one keeps the
                // half that is not shifted.
                let amount = (by % u128::from(width)) as u32;
                let bits = match (left, amount) {
                    (true, 0) => a,
                    (false, 0) => b,
                    (true, _) => ((a << amount) | (b >> (width - amount))) & mask(width),
                    (false, _) => ((a << (width - amount)) | (b >> amount)) & mask(width),
                };
                Val::Int { bits, width }
            }
            Intrinsic::Abs => {
                let (Val::Int { bits, width }, Val::Int { bits: min_is_poison, .. }) = (argument(0), argument(1))
                else {
                    return Ok(Val::Poison);
                };
                let minimum = 1u128 << (width - 1);
                if bits == minimum && min_is_poison == 1 {
                    return Ok(Val::Poison);
                }
                let negative = bits & minimum != 0;
                Val::Int { bits: if negative { bits.wrapping_neg() & mask(width) } else { bits }, width }
            }
            Intrinsic::Compare { signed } => {
                let (Val::Int { .. }, Val::Int { .. }) = (argument(0), argument(1)) else { return Ok(Val::Poison) };
                let width = self.types().int_bits(returns).expect("an integer result");
                let less = icmp(if signed { IntPredicate::Slt } else { IntPredicate::Ult }, argument(0), argument(1));
                let greater =
                    icmp(if signed { IntPredicate::Sgt } else { IntPredicate::Ugt }, argument(0), argument(1));
                let bit = |compare: Val| matches!(compare, Val::Int { bits: 1, .. });
                // -1, 0 or 1 at the result's width.
                Val::Int { bits: (u128::from(bit(greater)).wrapping_sub(u128::from(bit(less)))) & mask(width), width }
            }
            Intrinsic::Fixed { divide } => {
                let (Val::Int { bits: a, width }, Val::Int { bits: b, .. }, Val::Int { bits: scale, .. }) =
                    (argument(0), argument(1), argument(2))
                else {
                    return Ok(Val::Poison);
                };
                let signed = |bits: u128| ((bits << (128 - width)) as i128) >> (128 - width);
                let Some(value) = Intrinsic::fixed(divide, width, signed(a), signed(b), scale as u32) else {
                    return undefined("a fixed-point division by zero");
                };
                Val::Int { bits: value as u128 & mask(width), width }
            }
            Intrinsic::FixedMul { signed, saturating } => {
                let (Val::Int { bits: a, width }, Val::Int { bits: b, .. }, Val::Int { bits: scale, .. }) =
                    (argument(0), argument(1), argument(2))
                else {
                    return Ok(Val::Poison);
                };
                let sign = |bits: u128| ((bits << (128 - width)) as i128) >> (128 - width);
                let (min, max) = if signed {
                    (-(1i128 << (width - 1)), (1i128 << (width - 1)) - 1)
                } else {
                    (0, (1i128 << width) - 1)
                };
                let (a, b) = if signed { (sign(a), sign(b)) } else { (a as i128, b as i128) };
                let wide = (a * b) >> scale;
                Val::Int { bits: (if saturating { wide.clamp(min, max) } else { wide }) as u128 & mask(width), width }
            }
            Intrinsic::ShiftSat { signed } => {
                let (Val::Int { bits: a, width }, Val::Int { bits: by, .. }) = (argument(0), argument(1)) else {
                    return Ok(Val::Poison);
                };
                if by >= u128::from(width) {
                    return Ok(Val::Poison);
                }
                let (min, max) = if signed {
                    (-(1i128 << (width - 1)), (1i128 << (width - 1)) - 1)
                } else {
                    (0, (1i128 << width) - 1)
                };
                let a = if signed { ((a << (128 - width)) as i128) >> (128 - width) } else { a as i128 };
                Val::Int { bits: (a << by).clamp(min, max) as u128 & mask(width), width }
            }
            // Fused or not is the machine's choice, as the LangRef allows.
            Intrinsic::CopySign => match (argument(0), argument(1)) {
                (Val::Float(FloatKind::Float, magnitude), Val::Float(FloatKind::Float, sign)) => {
                    Val::Float(FloatKind::Float, (magnitude & 0x7fff_ffff) | (sign & 0x8000_0000))
                }
                (Val::Float(kind, magnitude), Val::Float(_, sign)) if kind != FloatKind::Float => {
                    Val::Float(kind, (magnitude & (u64::MAX >> 1)) | (sign & (1 << 63)))
                }
                _ => Val::Poison,
            },
            // The class of the bits; an x87 or fp128 value is not held in 64
            // bits, so it is poison here.
            Intrinsic::IsFpClass => match (argument(0), argument(1)) {
                (Val::Float(kind @ (FloatKind::Float | FloatKind::Double), bits), Val::Int { bits: test, .. }) => {
                    let class =
                        crate::apfloat::ApFloat::from_bits(crate::apfloat::semantics_of(kind), u128::from(bits));
                    Val::Int { bits: u128::from(class.classify().0 & test as u32 != 0), width: 1 }
                }
                _ => Val::Poison,
            },
            Intrinsic::FMulAdd => {
                let product = binary(BinaryOp::FMul, Flags::default(), argument(0), argument(1))?;
                binary(BinaryOp::FAdd, Flags::default(), product, argument(2))?
            }
            // One rounding, in the arguments' own precision.
            Intrinsic::Fma => match (argument(0), argument(1), argument(2)) {
                (Val::Float(FloatKind::Float, x), Val::Float(_, y), Val::Float(_, z)) => {
                    let lane = |bits: u64| f32::from_bits(bits as u32);
                    Val::Float(FloatKind::Float, u64::from(lane(x).mul_add(lane(y), lane(z)).to_bits()))
                }
                (Val::Float(FloatKind::Double, x), Val::Float(_, y), Val::Float(_, z)) => {
                    let lane = f64::from_bits;
                    Val::Float(FloatKind::Double, lane(x).mul_add(lane(y), lane(z)).to_bits())
                }
                (Val::Float(..), Val::Float(..), Val::Float(..)) => {
                    return unsupported("an fma of an x87 value, which this evaluator holds in 64 bits");
                }
                _ => Val::Poison,
            },
            Intrinsic::Ldexp => match (argument(0), argument(1)) {
                (Val::Float(kind @ (FloatKind::Float | FloatKind::Double), bits), Val::Int { bits: n, width }) => {
                    let n = ((n << (128 - width)) as i128) >> (128 - width);
                    let x = scale_by_power_of_two(value_of_float(kind, bits), n);
                    Val::Float(kind, to_float_bits(kind, x))
                }
                (Val::Float(..), Val::Int { .. }) => {
                    return unsupported("an ldexp of an x87 value, which this evaluator holds in 64 bits");
                }
                _ => Val::Poison,
            },
            // `ConstantFoldIntrinsicCall2`: square and multiply in the
            // operand's own precision, as `ExpandPowI` builds it.
            Intrinsic::Powi => match (argument(0), argument(1)) {
                (Val::Float(kind @ (FloatKind::Float | FloatKind::Double), bits), Val::Int { bits: n, width }) => {
                    let exponent = (((n << (128 - width)) as i128) >> (128 - width)) as i32;
                    let (x, one) = (value_of_float(kind, bits), 1.0);
                    let round = |x: f64| value_of_float(kind, to_float_bits(kind, x));
                    let (mut result, mut square, mut left) = (one, x, exponent.unsigned_abs());
                    while left != 0 {
                        if left & 1 != 0 {
                            result = round(result * square);
                        }
                        square = round(square * square);
                        left >>= 1;
                    }
                    if exponent < 0 {
                        result = round(one / result);
                    }
                    Val::Float(kind, to_float_bits(kind, result))
                }
                (Val::Float(..), Val::Int { .. }) => {
                    return unsupported("a powi of an x87 value, which this evaluator holds in 64 bits");
                }
                _ => Val::Poison,
            },
            Intrinsic::Frexp => match argument(0) {
                Val::Float(kind @ (FloatKind::Float | FloatKind::Double), bits) => {
                    let Some(width) = self.types().fields(returns).and_then(|fields| self.types().int_bits(fields[1]))
                    else {
                        return Ok(Val::Poison);
                    };
                    let (mantissa, exponent) = split_exponent(value_of_float(kind, bits));
                    Val::Aggregate(vec![
                        Val::Float(kind, to_float_bits(kind, mantissa)),
                        Val::Int { bits: (exponent as i128 as u128) & mask(width), width },
                    ])
                }
                Val::Float(..) => return unsupported("a frexp of an x87 value, which this evaluator holds in 64 bits"),
                _ => Val::Poison,
            },
            Intrinsic::Modf => match argument(0) {
                Val::Float(kind @ (FloatKind::Float | FloatKind::Double), bits) => {
                    let (fraction, integral) = split_fraction(value_of_float(kind, bits));
                    Val::Aggregate(vec![
                        Val::Float(kind, to_float_bits(kind, fraction)),
                        Val::Float(kind, to_float_bits(kind, integral)),
                    ])
                }
                Val::Float(..) => return unsupported("a modf of an x87 value, which this evaluator holds in 64 bits"),
                _ => Val::Poison,
            },
            // In the argument's own precision.
            Intrinsic::Unary(function) => match argument(0) {
                Val::Float(FloatKind::Float, bits) => Val::Float(
                    FloatKind::Float,
                    u64::from((function.apply(f64::from(f32::from_bits(bits as u32))) as f32).to_bits()),
                ),
                Val::Float(kind @ (FloatKind::Double | FloatKind::X86Fp80), bits) => {
                    Val::Float(kind, function.apply(f64::from_bits(bits)).to_bits())
                }
                _ => Val::Poison,
            },
            Intrinsic::Binary(function) => match (argument(0), argument(1)) {
                (Val::Float(FloatKind::Float, x), Val::Float(FloatKind::Float, y)) => {
                    let (x, y) = (f64::from(f32::from_bits(x as u32)), f64::from(f32::from_bits(y as u32)));
                    Val::Float(FloatKind::Float, u64::from((function.apply(x, y) as f32).to_bits()))
                }
                (Val::Float(kind @ (FloatKind::Double | FloatKind::X86Fp80), x), Val::Float(_, y)) => {
                    Val::Float(kind, function.apply(f64::from_bits(x), f64::from_bits(y)).to_bits())
                }
                _ => Val::Poison,
            },
            Intrinsic::FpToIntChecked { signed } => {
                let Val::Float(kind, bits) = argument(0) else { return Ok(Val::Poison) };
                let x = match kind {
                    FloatKind::Float => f64::from(f32::from_bits(bits as u32)),
                    FloatKind::Double | FloatKind::X86Fp80 => f64::from_bits(bits),
                    FloatKind::F128 => unreachable!("Machine::new refuses a module with an fp128"),
                }
                .trunc();
                let Some(width) = self.types().fields(returns).and_then(|fields| self.types().int_bits(fields[0]))
                else {
                    return Ok(Val::Poison);
                };
                let (low, high) = if signed {
                    (-(2f64.powi(width as i32 - 1)), 2f64.powi(width as i32 - 1))
                } else {
                    (0.0, 2f64.powi(width as i32))
                };
                let fits = x.is_finite() && x >= low && x < high;
                let value =
                    if fits { Val::Int { bits: (x as i128 as u128) & mask(width), width } } else { Val::Poison };
                Val::Aggregate(vec![value, Val::Int { bits: u128::from(fits), width: 1 }])
            }
            Intrinsic::LRint | Intrinsic::LLRint | Intrinsic::LRound | Intrinsic::LLRound => {
                let Val::Float(kind, bits) = argument(0) else { return Ok(Val::Poison) };
                let x = match kind {
                    FloatKind::Float => f64::from(f32::from_bits(bits as u32)),
                    FloatKind::Double | FloatKind::X86Fp80 => f64::from_bits(bits),
                    FloatKind::F128 => unreachable!("Machine::new refuses a module with an fp128"),
                };
                let x = if matches!(intrinsic, Intrinsic::LRound | Intrinsic::LLRound) {
                    x.round()
                } else {
                    x.round_ties_even()
                };
                let width = self.types().int_bits(returns).expect("an integer result");
                let limit = 2f64.powi(width as i32 - 1);
                if !(-limit..limit).contains(&x) {
                    return unsupported("an lrint out of range, whose value LLVM leaves unspecified");
                }
                Val::Int { bits: (x as i128 as u128) & mask(width), width }
            }
            Intrinsic::MemSet => {
                let (Val::Ptr(address), Val::Int { bits: length, .. }) = (argument(0), argument(2)) else {
                    return undefined("a memset of a poison address or length");
                };
                let length = length as u64;
                if length > 0 {
                    self.check_bounds(address, length)?;
                }
                let (byte, poison) = match argument(1) {
                    Val::Int { bits, .. } => (bits as u8, false),
                    _ => (0, true),
                };
                let range = address as usize..(address + length) as usize;
                self.memory[range.clone()].fill(byte);
                self.poison[range].fill(poison);
                void
            }
            Intrinsic::Trap | Intrinsic::DebugTrap | Intrinsic::UbsanTrap => {
                return unsupported("a trap: the program stops");
            }
            Intrinsic::MemSetPattern => {
                let (Val::Ptr(address), Val::Int { bits: count, .. }) = (argument(0), argument(2)) else {
                    return undefined("a pattern fill of a poison address or count");
                };
                let Val::Int { bits, width } = argument(1) else { return undefined("a pattern fill of a poison cell") };
                let bytes = u64::from(width / 8);
                let length = count as u64 * bytes;
                if length > 0 {
                    self.check_bounds(address, length)?;
                }
                for at in 0..length {
                    let to = (address + at) as usize;
                    self.memory[to] = (bits >> (8 * (at % bytes))) as u8;
                    self.poison[to] = false;
                }
                void
            }
            Intrinsic::MemCpy | Intrinsic::MemMove => {
                let (Val::Ptr(to), Val::Ptr(from), Val::Int { bits: length, .. }) =
                    (argument(0), argument(1), argument(2))
                else {
                    return undefined("a memcpy of a poison address or length");
                };
                let length = length as u64;
                if length > 0 {
                    self.check_bounds(to, length)?;
                    self.check_bounds(from, length)?;
                }
                let (to, from, length) = (to as usize, from as usize, length as usize);
                let (bytes, poison) =
                    (self.memory[from..from + length].to_vec(), self.poison[from..from + length].to_vec());
                self.memory[to..to + length].copy_from_slice(&bytes);
                self.poison[to..to + length].copy_from_slice(&poison);
                void
            }
            Intrinsic::LifetimeStart
            | Intrinsic::LifetimeEnd
            | Intrinsic::InvariantEnd
            | Intrinsic::Assume
            | Intrinsic::Prefetch
            | Intrinsic::FakeUse
            | Intrinsic::NoAliasScopeDecl
            | Intrinsic::SetLoopIterations => void,
            Intrinsic::Constrained(_) => return unsupported("a constrained floating-point operation"),
            Intrinsic::Expect => argument(0),
            Intrinsic::TestSetLoopIterations => match argument(0) {
                Val::Int { bits, .. } => Val::Int { bits: u128::from(bits != 0), width: 1 },
                _ => Val::Poison,
            },
            Intrinsic::StartLoopIterations => argument(0),
            Intrinsic::LoopDecrementReg => match (argument(0), argument(1)) {
                (Val::Int { bits: a, width }, Val::Int { bits: b, .. }) => {
                    Val::Int { bits: a.wrapping_sub(b) & mask(width), width }
                }
                _ => Val::Poison,
            },
            Intrinsic::LoopDecrement => return unsupported("a hardware loop counter"),
            // The scope is a token no code reads: the address it covers.
            Intrinsic::InvariantStart => argument(1),
            // Flat memory: the address difference, wrapped to the result.
            Intrinsic::PtrDiff => match (argument(0), argument(1), self.types().int_bits(returns)) {
                (Val::Ptr(a), Val::Ptr(b), Some(width)) => {
                    Val::Int { bits: u128::from(a.wrapping_sub(b)) & mask(width), width }
                }
                _ => Val::Poison,
            },
            // Flat memory: the same address.
            Intrinsic::Window | Intrinsic::Restrict => argument(0),
            Intrinsic::PortIn | Intrinsic::PortOut => return unsupported("an I/O port"),
            Intrinsic::VaStart | Intrinsic::VaEnd | Intrinsic::VaCopy | Intrinsic::VarargAddress => {
                return unsupported("a variadic argument list");
            }
            Intrinsic::StackSave | Intrinsic::StackRestore => return unsupported("a stack pointer"),
            Intrinsic::FrameAddress => return unsupported("a frame address"),
            Intrinsic::Code => return unsupported("inline code"),
            Intrinsic::Asm => return unsupported("inline assembly"),
            Intrinsic::IsConstant => return unsupported("a test for a constant"),
            Intrinsic::ObjectSize => return unsupported("the size of an object"),
        })
    }

    /// What `pointer` is traced to: a parameter, a slot or a global, through
    /// GEPs and casts, and through a stack slot written once with a pointer
    /// that traces to one (an unoptimized body keeps its parameters there).
    fn root_of(
        &self,
        function: &Function,
        pointer: Operand,
        depth: u32,
    ) -> Option<Root> {
        let (base, _) = crate::valuetracking::underlying(&self.module.context, &self.layout, function, pointer);
        match base {
            Operand::Value(value) => match function.value(value).def {
                ValueDef::Argument(at) => Some(Root::Param(at)),
                ValueDef::Instruction(inst) if matches!(function.instruction(inst).opcode, Opcode::Alloca { .. }) => {
                    Some(Root::Object(base))
                }
                ValueDef::Instruction(inst) => {
                    let load = function.instruction(inst);
                    let Opcode::Load { .. } = load.opcode else { return None };
                    let (slot, _) = crate::valuetracking::underlying(
                        &self.module.context,
                        &self.layout,
                        function,
                        load.operands[0],
                    );
                    let Operand::Value(slot_value) = slot else { return None };
                    let ValueDef::Instruction(slot_inst) = function.value(slot_value).def else { return None };
                    if depth == 0 || !matches!(function.instruction(slot_inst).opcode, Opcode::Alloca { .. }) {
                        return None;
                    }
                    let mut stored = function
                        .walk()
                        .map(|(_, one)| function.instruction(one))
                        .filter(|one| matches!(one.opcode, Opcode::Store { .. }))
                        .filter(|one| {
                            crate::valuetracking::underlying(
                                &self.module.context,
                                &self.layout,
                                function,
                                one.operands[1],
                            )
                            .0 == slot
                        });
                    let (Some(only), None) = (stored.next(), stored.next()) else { return None };
                    self.root_of(function, only.operands[0], depth - 1)
                }
            },
            Operand::Constant(_) => Some(Root::Object(base)),
            Operand::Block(_) => None,
        }
    }

    /// Notes an access of `size` bytes at `address` through `pointer`, and
    /// traps where it breaks a `noalias` parameter's promise with one before.
    fn touch(
        &self,
        function: &Function,
        touched: &mut Vec<Touch>,
        pointer: Operand,
        address: u64,
        size: u64,
        write: bool,
    ) -> Run<()> {
        let Some(root) = self.root_of(function, pointer, 4) else { return Ok(()) };
        if let (Root::Param(at), true) = (root, write)
            && Facts::param(function, at as usize).read_only()
        {
            return undefined(format!(
                "a readonly parameter's bytes {}..{} are written through it",
                address,
                address + size
            ));
        }
        let restrict = |root: Root| {
            matches!(
                root,
                Root::Param(at) if Facts::param(function, at as usize).no_alias()
            )
        };
        let new = Touch { root, start: address, end: address + size, write };
        for old in touched.iter() {
            let overlap = new.start < old.end && old.start < new.end;
            if overlap && (new.write || old.write) && new.root != old.root && (restrict(new.root) || restrict(old.root))
            {
                return undefined(format!(
                    "a noalias parameter's bytes {}..{} are reached another way",
                    new.start.max(old.start),
                    new.end.min(old.end)
                ));
            }
        }
        touched.push(new);
        Ok(())
    }

    /// Traps where the checked run finds `value` outside a `range(lower,
    /// upper)` of `attrs`: half-open and modulo the width, as LLVM reads
    /// it; equal bounds say nothing.
    fn within(
        value: &Val,
        attrs: &[Attribute],
        what: &str,
    ) -> Run<()> {
        let Val::Int { bits, width } = value else { return Ok(()) };
        for attribute in attrs {
            if let Attribute::Range { lower, upper, .. } = attribute
                && Self::outside(*bits, *width, *lower, *upper)
            {
                return undefined(format!("{what} is {bits}, outside its stated range [{lower}, {upper})"));
            }
        }
        Ok(())
    }

    fn outside(
        bits: u128,
        width: u32,
        lower: u128,
        upper: u128,
    ) -> bool {
        let all = mask(width);
        let (lower, upper) = (lower & all, upper & all);
        lower != upper && (bits.wrapping_sub(lower) & all) >= (upper.wrapping_sub(lower) & all)
    }

    /// The `!range` an instruction carries, checked of the value it made.
    fn in_metadata_range(
        &self,
        instruction: &crate::module::Instruction,
        value: &Val,
    ) -> Run<()> {
        if !self.checked {
            return Ok(());
        }
        let Val::Int { bits, width } = value else { return Ok(()) };
        for (kind, node) in &instruction.metadata {
            if kind != "range" {
                continue;
            }
            let operands = &self.module.metadata[node.0 as usize].operands;
            let bound = |at: usize| match operands.get(at) {
                Some(MetadataOperand::Constant(id)) => match self.module.context.get(*id).kind {
                    ConstantKind::Int(bits) => Some(bits),
                    _ => None,
                },
                _ => None,
            };
            // A list of pairs: the value is outside the promise only if outside
            // every one.
            let pairs: Vec<(u128, u128)> =
                (0..operands.len() / 2).filter_map(|one| Some((bound(2 * one)?, bound(2 * one + 1)?))).collect();
            if !pairs.is_empty() && pairs.iter().all(|&(lower, upper)| Self::outside(*bits, *width, lower, upper)) {
                return undefined(format!("a value {bits} outside its stated !range {pairs:?}"));
            }
        }
        Ok(())
    }

    fn execute(
        &mut self,
        function: &'m Function,
        arguments: Vec<Val>,
    ) -> Run<Val> {
        let mut touched: Vec<Touch> = Vec::new();
        if self.checked {
            for (at, argument) in arguments.iter().enumerate() {
                if matches!(argument, Val::Ptr(0)) && Facts::param(function, at).non_null() {
                    return undefined(format!("nonnull parameter {at} is null"));
                }
                if let Some(attrs) = function.parameter_attrs.get(at) {
                    Self::within(argument, attrs, &format!("parameter {at}"))?;
                }
            }
        }
        let mut values: HashMap<ValueId, Val> = function.parameters().iter().copied().zip(arguments).collect();
        let mut block = function.entry().expect("a body");
        let mut came_from: Option<BlockId> = None;
        loop {
            // Phis read together, along the edge taken.
            let mut chosen = Vec::new();
            for inst in function.iter_block(block).take_while(|&one| function.instruction(one).opcode == Opcode::Phi) {
                let instruction = function.instruction(inst);
                let from = came_from.expect("the entry has no phis");
                let pair = instruction
                    .operands
                    .chunks(2)
                    .find(|pair| pair[1] == Operand::Block(from))
                    .expect("verified phis cover their edges");
                chosen.push((instruction.result.expect("a phi has a result"), self.operand(&values, pair[0])?));
            }
            values.extend(chosen);
            let mut next = None;
            for inst in function.iter_block(block).skip_while(|&one| function.instruction(one).opcode == Opcode::Phi) {
                self.fuel = self.fuel.checked_sub(1).ok_or(Trap::OutOfFuel)?;
                let instruction = function.instruction(inst);
                let ops = &instruction.operands;
                let value = |machine: &Self, at: usize| machine.operand(&values, ops[at]);
                let target = |at: usize| match ops[at] {
                    Operand::Block(block) => block,
                    _ => unreachable!("a block operand"),
                };
                let result: Option<Val> = match &instruction.opcode {
                    Opcode::Ret => {
                        if ops.is_empty() {
                            return Ok(Val::Aggregate(Vec::new()));
                        }
                        let returned = value(self, 0)?;
                        if self.checked {
                            Self::within(&returned, &function.return_attrs, "the result")?;
                        }
                        return Ok(returned);
                    }
                    Opcode::Br if ops.len() == 1 => {
                        next = Some(target(0));
                        break;
                    }
                    Opcode::Br => {
                        next = Some(match value(self, 0)? {
                            Val::Poison => return undefined("a branch on poison"),
                            Val::Int { bits, .. } => target(if bits != 0 { 1 } else { 2 }),
                            other => unreachable!("a condition {other:?}"),
                        });
                        break;
                    }
                    Opcode::Switch => {
                        let condition = value(self, 0)?;
                        if condition == Val::Poison {
                            return undefined("a switch on poison");
                        }
                        let mut chosen = target(1);
                        for pair in ops[2..].chunks(2) {
                            if self.operand(&values, pair[0])? == condition
                                && let Operand::Block(block) = pair[1]
                            {
                                chosen = block;
                            }
                        }
                        next = Some(chosen);
                        break;
                    }
                    Opcode::IndirectBr => return unsupported("an indirect branch"),
                    Opcode::Unreachable => return undefined("unreachable was reached"),
                    Opcode::Resume | Opcode::LandingPad { .. } => return unsupported("unwinding"),
                    Opcode::VaArg => return unsupported("va_arg"),
                    Opcode::Call(_) | Opcode::Invoke(_) => {
                        let invoke = matches!(instruction.opcode, Opcode::Invoke(_));
                        let count = ops.len() - if invoke { 3 } else { 1 };
                        let arguments = (0..count).map(|at| value(self, at)).collect::<Run<Vec<_>>>()?;
                        let callee = match ops[ops.len() - 1] {
                            Operand::Constant(id) => match self.module.context.get(id).kind {
                                ConstantKind::Global(global) => global,
                                _ => return unsupported("a call through a computed pointer"),
                            },
                            _ => return unsupported("a call through a computed pointer"),
                        };
                        let returned = self.call(callee, arguments)?;
                        if let Some(result) = instruction.result {
                            self.in_metadata_range(instruction, &returned)?;
                            values.insert(result, returned);
                        }
                        if invoke {
                            next = Some(target(ops.len() - 3));
                            break;
                        }
                        None
                    }
                    // A vector operation is its scalar one on each lane.
                    Opcode::Binary(op) => Some(match (value(self, 0)?, value(self, 1)?) {
                        (Val::Aggregate(a), Val::Aggregate(b)) if a.len() == b.len() => Val::Aggregate(
                            a.into_iter()
                                .zip(b)
                                .map(|(x, y)| binary(*op, instruction.flags, x, y))
                                .collect::<Run<Vec<_>>>()?,
                        ),
                        (a, b) => binary(*op, instruction.flags, a, b)?,
                    }),
                    Opcode::FNeg => Some(match value(self, 0)? {
                        Val::Float(kind, bits) => Val::Float(kind, bits ^ (1 << (float_bits(kind) - 1))),
                        other => other,
                    }),
                    Opcode::Cast(op) => {
                        let from = function.operand_type(&self.module.context, ops[0]).expect("a value");
                        let (types, layout) = (self.types(), &self.layout);
                        // A vector cast is its scalar one on each lane.
                        Some(match (value(self, 0)?, types.get(from), types.get(instruction.ty)) {
                            (
                                Val::Aggregate(lanes),
                                Type::Vector { element: src, .. },
                                Type::Vector { element: dst, .. },
                            ) => Val::Aggregate(
                                lanes
                                    .into_iter()
                                    .map(|lane| cast(types, layout, *op, lane, *src, *dst, instruction.flags))
                                    .collect::<Run<Vec<_>>>()?,
                            ),
                            (lane, ..) => cast(types, layout, *op, lane, from, instruction.ty, instruction.flags)?,
                        })
                    }
                    Opcode::ICmp(predicate) => Some(match (value(self, 0)?, value(self, 1)?) {
                        (Val::Aggregate(a), Val::Aggregate(b)) if a.len() == b.len() => {
                            Val::Aggregate(a.into_iter().zip(b).map(|(x, y)| icmp(*predicate, x, y)).collect())
                        }
                        (a, b) => icmp(*predicate, a, b),
                    }),
                    Opcode::FCmp(predicate) => Some(fcmp(*predicate, value(self, 0)?, value(self, 1)?)),
                    Opcode::Select => Some(match value(self, 0)? {
                        Val::Poison => Val::Poison,
                        Val::Int { bits, .. } => value(self, if bits != 0 { 1 } else { 2 })?,
                        // A vector condition picks each lane.
                        Val::Aggregate(conditions) => match (value(self, 1)?, value(self, 2)?) {
                            (Val::Aggregate(taken), Val::Aggregate(other)) if taken.len() == conditions.len() => {
                                Val::Aggregate(
                                    conditions
                                        .into_iter()
                                        .zip(taken.into_iter().zip(other))
                                        .map(|(condition, (taken, other))| match condition {
                                            Val::Int { bits, .. } if bits != 0 => taken,
                                            Val::Int { .. } => other,
                                            _ => Val::Poison,
                                        })
                                        .collect(),
                                )
                            }
                            _ => Val::Poison,
                        },
                        other => unreachable!("a condition {other:?}"),
                    }),
                    Opcode::Freeze => Some(match value(self, 0)? {
                        Val::Poison => self.zero(instruction.ty),
                        other => other,
                    }),
                    Opcode::ExtractValue(indices) => {
                        let mut at = value(self, 0)?;
                        for &index in indices {
                            at = match at {
                                Val::Aggregate(mut members) => members.swap_remove(index as usize),
                                _ => Val::Poison,
                            };
                        }
                        Some(at)
                    }
                    Opcode::InsertValue(indices) => Some(insert(value(self, 0)?, indices, value(self, 1)?)),
                    Opcode::ExtractElement => {
                        let index = match value(self, 1)? {
                            Val::Int { bits, .. } => usize::try_from(bits).ok(),
                            _ => None,
                        };
                        Some(match (value(self, 0)?, index) {
                            (Val::Aggregate(mut lanes), Some(index)) if index < lanes.len() => lanes.swap_remove(index),
                            _ => Val::Poison,
                        })
                    }
                    Opcode::InsertElement => {
                        let index = match value(self, 2)? {
                            Val::Int { bits, .. } => usize::try_from(bits).ok(),
                            _ => None,
                        };
                        let element = value(self, 1)?;
                        Some(match (value(self, 0)?, index) {
                            (Val::Aggregate(mut lanes), Some(index)) if index < lanes.len() => {
                                lanes[index] = element;
                                Val::Aggregate(lanes)
                            }
                            _ => Val::Poison,
                        })
                    }
                    Opcode::ShuffleVector(mask) => {
                        let (Val::Aggregate(first), Val::Aggregate(second)) = (value(self, 0)?, value(self, 1)?) else {
                            return undefined("a shuffle of non-vectors");
                        };
                        let lanes = mask
                            .iter()
                            .map(|&lane| match usize::try_from(lane) {
                                Ok(lane) if lane < first.len() => first[lane].clone(),
                                Ok(lane) => second.get(lane - first.len()).cloned().unwrap_or(Val::Poison),
                                Err(_) => Val::Poison,
                            })
                            .collect();
                        Some(Val::Aggregate(lanes))
                    }
                    Opcode::Alloca { allocated, align, .. } => {
                        let count = match ops.first() {
                            Some(&one) => match self.operand(&values, one)? {
                                Val::Int { bits, .. } => bits as u64,
                                _ => return undefined("an alloca of poison elements"),
                            },
                            None => 1,
                        };
                        let types = self.types();
                        let size = self.layout.alloc_size(types, *allocated) * count;
                        let align = align.unwrap_or(1).max(self.layout.align(types, *allocated));
                        let address = self.allocate_near(size.max(1), align)?;
                        // Fresh memory holds nothing yet.
                        (address..address + size.max(1)).for_each(|at| self.poison[at as usize] = true);
                        Some(Val::Ptr(address))
                    }
                    Opcode::Load { .. } => Some(match value(self, 0)? {
                        Val::Ptr(address) => {
                            if self.checked {
                                let size = self.layout.alloc_size(self.types(), instruction.ty);
                                self.touch(function, &mut touched, ops[0], address, size, false)?;
                            }
                            self.load(instruction.ty, address)?
                        }
                        _ => return undefined("a load through poison"),
                    }),
                    Opcode::Store { .. } => {
                        let stored = value(self, 0)?;
                        let ty = function.operand_type(&self.module.context, ops[0]).expect("a value");
                        match value(self, 1)? {
                            Val::Ptr(address) => {
                                if self.checked {
                                    let size = self.layout.alloc_size(self.types(), ty);
                                    self.touch(function, &mut touched, ops[1], address, size, true)?;
                                }
                                self.store(&stored, ty, address)?
                            }
                            _ => return undefined("a store through poison"),
                        }
                        None
                    }
                    Opcode::Atomic(info) if info.kind == AtomicKind::Fence => None,
                    // One thread runs here: an atomic access is the plain one.
                    Opcode::Atomic(info) => {
                        let at = usize::from(info.kind == AtomicKind::Store);
                        let Val::Ptr(address) = value(self, at)? else {
                            return undefined("an atomic access through poison");
                        };
                        let ty = match info.kind {
                            AtomicKind::Load => instruction.ty,
                            AtomicKind::Store => function.operand_type(&self.module.context, ops[0]).expect("a value"),
                            _ => function.operand_type(&self.module.context, ops[1]).expect("a value"),
                        };
                        if self.checked {
                            let size = self.layout.alloc_size(self.types(), ty);
                            self.touch(function, &mut touched, ops[at], address, size, info.kind != AtomicKind::Load)?;
                        }
                        match info.kind {
                            AtomicKind::Load => Some(self.load(ty, address)?),
                            AtomicKind::Store => {
                                let stored = value(self, 0)?;
                                self.store(&stored, ty, address)?;
                                None
                            }
                            AtomicKind::Rmw(op) => {
                                let old = self.load(ty, address)?;
                                let new = rmw(op, old.clone(), value(self, 1)?)?;
                                self.store(&new, ty, address)?;
                                Some(old)
                            }
                            _ => {
                                let old = self.load(ty, address)?;
                                let hit = icmp(IntPredicate::Eq, old.clone(), value(self, 1)?);
                                if matches!(hit, Val::Int { bits: 1, .. }) {
                                    let new = value(self, 2)?;
                                    self.store(&new, ty, address)?;
                                }
                                Some(Val::Aggregate(vec![old, hit]))
                            }
                        }
                    }
                    Opcode::GetElementPtr { source } => {
                        let operands = (0..ops.len()).map(|at| value(self, at)).collect::<Run<Vec<_>>>()?;
                        Some(self.gep(*source, instruction.ty, &operands)?)
                    }
                    Opcode::Phi => unreachable!("phis come first"),
                };
                if let (Some(result), Some(value)) = (instruction.result, result) {
                    self.in_metadata_range(instruction, &value)?;
                    values.insert(result, value);
                }
            }
            came_from = Some(block);
            block = next.expect("a verified block ends in a terminator");
        }
    }

    fn operand(
        &self,
        values: &HashMap<ValueId, Val>,
        operand: Operand,
    ) -> Run<Val> {
        match operand {
            Operand::Value(id) => values
                .get(&id)
                .cloned()
                .ok_or_else(|| Trap::Unsupported(format!("value {} is read before it is set", id.0))),
            Operand::Constant(id) => self.constant(id),
            Operand::Block(_) => unreachable!("a block is not a value"),
        }
    }

    // ---- operations

    /// The address `operands[0] + indices`, stepping through `source`.
    fn gep(
        &self,
        source: TypeId,
        result: TypeId,
        operands: &[Val],
    ) -> Run<Val> {
        let types = self.types();
        let Val::Ptr(base) = operands[0] else { return Ok(Val::Poison) };
        let Type::Pointer(space) = types.get(result) else { unreachable!("a pointer") };
        let index_bits = self.layout.pointer(*space).index_bits;
        let mut indices = Vec::new();
        for value in &operands[1..] {
            let Val::Int { bits, width } = value else { return Ok(Val::Poison) };
            indices.push(Some(signed(*bits, *width)));
        }
        let (offset, _) = self.layout.collect_offset(types, source, &indices);
        // Only the index-width low bits move, as LLVM's GEP: a far pointer's
        // offset wraps inside its segment.
        let low = (i128::from(base) + offset) as u128 & mask(index_bits);
        let address = (u128::from(base) & !mask(index_bits)) | low;
        Ok(Val::Ptr(address as u64))
    }
}

/// What an `atomicrmw` stores: `op` of the old value and the operand.
fn rmw(
    op: RmwOp,
    old: Val,
    operand: Val,
) -> Run<Val> {
    let plain = |op| binary(op, Flags::default(), old.clone(), operand.clone());
    let chosen = |predicate| match icmp(predicate, old.clone(), operand.clone()) {
        Val::Int { bits: 1, .. } => old.clone(),
        Val::Int { .. } => operand.clone(),
        _ => Val::Poison,
    };
    match op {
        RmwOp::Xchg => Ok(operand),
        RmwOp::Add => plain(BinaryOp::Add),
        RmwOp::Sub => plain(BinaryOp::Sub),
        RmwOp::And => plain(BinaryOp::And),
        RmwOp::Or => plain(BinaryOp::Or),
        RmwOp::Xor => plain(BinaryOp::Xor),
        RmwOp::Nand => match (plain(BinaryOp::And)?, &old) {
            (Val::Int { bits, width }, _) => Ok(Val::Int { bits: !bits & mask(width), width }),
            _ => Ok(Val::Poison),
        },
        RmwOp::Max => Ok(chosen(IntPredicate::Sgt)),
        RmwOp::Min => Ok(chosen(IntPredicate::Slt)),
        RmwOp::UMax => Ok(chosen(IntPredicate::Ugt)),
        RmwOp::UMin => Ok(chosen(IntPredicate::Ult)),
    }
}

/// An integer or float operation on two values, as LLVM defines it: the
/// interpreter's and constant folding's one answer.
pub fn binary(
    op: BinaryOp,
    flags: Flags,
    a: Val,
    b: Val,
) -> Run<Val> {
    if let (Val::Float(kind, x), Val::Float(_, y)) = (&a, &b) {
        return Ok(float_binary(op, *kind, *x, *y));
    }
    let (Val::Int { bits: x, width }, Val::Int { bits: y, .. }) = (&a, &b) else {
        if matches!(
            op,
            BinaryOp::UDiv | BinaryOp::SDiv | BinaryOp::URem | BinaryOp::SRem
        ) && b == Val::Poison {
            return undefined("a division by poison");
        }
        return Ok(Val::Poison);
    };
    let (x, y, width) = (*x, *y, *width);
    let m = mask(width);
    let (sx, sy) = (signed(x, width), signed(y, width));
    let poison = |flag: Flags, overflowed: bool| flags.contains(flag) && overflowed;
    let int = |bits: u128| Val::Int { bits: bits & m, width };
    let signed_fits = |value: i128| width >= 128 || value == signed(value as u128 & m, width);
    Ok(match op {
        BinaryOp::Add => {
            if poison(Flags::NUW, x.checked_add(y).is_none_or(|sum| sum > m))
                || poison(Flags::NSW, sx.checked_add(sy).is_none_or(|sum| !signed_fits(sum)))
            {
                return Ok(Val::Poison);
            }
            int(x.wrapping_add(y))
        }
        BinaryOp::Sub => {
            if poison(Flags::NUW, y > x) || poison(Flags::NSW, sx.checked_sub(sy).is_none_or(|one| !signed_fits(one))) {
                return Ok(Val::Poison);
            }
            int(x.wrapping_sub(y))
        }
        BinaryOp::Mul => {
            if poison(Flags::NUW, x.checked_mul(y).is_none_or(|one| one > m))
                || poison(Flags::NSW, sx.checked_mul(sy).is_none_or(|one| !signed_fits(one)))
            {
                return Ok(Val::Poison);
            }
            int(x.wrapping_mul(y))
        }
        BinaryOp::UDiv | BinaryOp::URem if y == 0 => return undefined("a division by zero"),
        BinaryOp::SDiv | BinaryOp::SRem if y == 0 => return undefined("a division by zero"),
        BinaryOp::SDiv | BinaryOp::SRem if sy == -1 && sx == signed(1u128 << (width - 1), width) && width > 1 => {
            return undefined("a signed division overflows");
        }
        BinaryOp::UDiv => {
            if poison(Flags::EXACT, x % y != 0) {
                return Ok(Val::Poison);
            }
            int(x / y)
        }
        BinaryOp::SDiv => {
            if poison(Flags::EXACT, sx % sy != 0) {
                return Ok(Val::Poison);
            }
            int((sx / sy) as u128)
        }
        BinaryOp::URem => int(x % y),
        BinaryOp::SRem => int((sx % sy) as u128),
        BinaryOp::Shl | BinaryOp::LShr | BinaryOp::AShr if y >= u128::from(width) => Val::Poison,
        BinaryOp::Shl => {
            let shifted = (x << y) & m;
            if poison(Flags::NUW, shifted >> y != x) || poison(Flags::NSW, signed(shifted, width) >> y != sx) {
                return Ok(Val::Poison);
            }
            int(shifted)
        }
        BinaryOp::LShr => {
            if poison(Flags::EXACT, x & ((1 << y) - 1) != 0) {
                return Ok(Val::Poison);
            }
            int(x >> y)
        }
        BinaryOp::AShr => {
            if poison(Flags::EXACT, x & ((1 << y) - 1) != 0) {
                return Ok(Val::Poison);
            }
            int((sx >> y) as u128)
        }
        BinaryOp::And => int(x & y),
        BinaryOp::Or => {
            if poison(Flags::DISJOINT, x & y != 0) {
                return Ok(Val::Poison);
            }
            int(x | y)
        }
        BinaryOp::Xor => int(x ^ y),
        _ => return unsupported("floating arithmetic on integers"),
    })
}

pub(crate) fn icmp(
    predicate: IntPredicate,
    a: Val,
    b: Val,
) -> Val {
    let bits = |value: &Val| match value {
        Val::Int { bits, width } => Some((*bits, *width)),
        Val::Ptr(address) => Some((u128::from(*address), 64)),
        _ => None,
    };
    let (Some((x, width)), Some((y, _))) = (bits(&a), bits(&b)) else { return Val::Poison };
    let (sx, sy) = (signed(x, width), signed(y, width));
    let truth = match predicate {
        IntPredicate::Eq => x == y,
        IntPredicate::Ne => x != y,
        IntPredicate::Ugt => x > y,
        IntPredicate::Uge => x >= y,
        IntPredicate::Ult => x < y,
        IntPredicate::Ule => x <= y,
        IntPredicate::Sgt => sx > sy,
        IntPredicate::Sge => sx >= sy,
        IntPredicate::Slt => sx < sy,
        IntPredicate::Sle => sx <= sy,
    };
    Val::Int { bits: u128::from(truth), width: 1 }
}

pub(crate) fn cast(
    types: &crate::types::Types,
    layout: &DataLayout,
    op: CastOp,
    value: Val,
    from: TypeId,
    to: TypeId,
    flags: Flags,
) -> Run<Val> {
    if value == Val::Poison {
        return Ok(Val::Poison);
    }
    let to_width = |types: &crate::types::Types| match types.get(to) {
        Type::Int(width) => *width,
        Type::Pointer(space) => layout.pointer(*space).bits,
        _ => 0,
    };
    let width = to_width(types);
    Ok(match (op, value) {
        (CastOp::Trunc, Val::Int { bits, width: from_width }) => {
            let kept = bits & mask(width);
            if flags.contains(Flags::NUW) && kept != bits
                || flags.contains(Flags::NSW) && signed(kept, width) != signed(bits, from_width)
            {
                return Ok(Val::Poison);
            }
            Val::Int { bits: kept, width }
        }
        (CastOp::ZExt, Val::Int { bits, width: from_width }) => {
            if flags.contains(Flags::NNEG) && signed(bits, from_width) < 0 {
                return Ok(Val::Poison);
            }
            Val::Int { bits, width }
        }
        (CastOp::SExt, Val::Int { bits, width: from_width }) => {
            Val::Int { bits: signed(bits, from_width) as u128 & mask(width), width }
        }
        (CastOp::FPTrunc | CastOp::FPExt | CastOp::FPRound, Val::Float(kind, bits)) => {
            let value = to_f64(kind, bits);
            let Type::Float(target) = types.get(to) else { unreachable!("a floating type") };
            from_f64(*target, value)
        }
        (CastOp::FPToSI | CastOp::FPToUI, Val::Float(kind, bits)) => {
            let value = to_f64(kind, bits).trunc();
            let (low, high) = if op == CastOp::FPToSI {
                (-(2f64.powi(width as i32 - 1)), 2f64.powi(width as i32 - 1))
            } else {
                (0.0, 2f64.powi(width as i32))
            };
            if value.is_nan() || value < low || value >= high {
                return Ok(Val::Poison);
            }
            Val::Int { bits: (value as i128) as u128 & mask(width), width }
        }
        (CastOp::SIToFP | CastOp::UIToFP, Val::Int { bits, width: from_width }) => {
            let value = if op == CastOp::SIToFP { signed(bits, from_width) as f64 } else { bits as f64 };
            let Type::Float(target) = types.get(to) else { unreachable!("a floating type") };
            from_f64(*target, value)
        }
        (CastOp::PtrToInt, Val::Ptr(address)) => Val::Int { bits: u128::from(address) & mask(width), width },
        (CastOp::IntToPtr, Val::Int { bits, .. }) => Val::Ptr(bits as u64),
        (CastOp::AddrSpaceCast | CastOp::BitCast, Val::Ptr(address)) => Val::Ptr(address),
        (CastOp::BitCast, Val::Int { bits, .. }) => match types.get(to) {
            Type::Float(kind) => Val::Float(*kind, bits as u64),
            _ => Val::Int { bits, width },
        },
        (CastOp::BitCast, Val::Float(_, bits)) => match types.get(to) {
            Type::Int(width) => Val::Int { bits: u128::from(bits), width: *width },
            Type::Float(kind) => Val::Float(*kind, bits),
            _ => return unsupported("a bitcast of a float"),
        },
        (op, value) => return unsupported(format!("{op:?} of {value:?} from {}", types.display(from))),
    })
}

fn insert(
    aggregate: Val,
    indices: &[u32],
    value: Val,
) -> Val {
    let Some((&first, rest)) = indices.split_first() else { return value };
    match aggregate {
        Val::Aggregate(mut members) => {
            let inner = std::mem::replace(&mut members[first as usize], Val::Poison);
            members[first as usize] = insert(inner, rest, value);
            Val::Aggregate(members)
        }
        _ => Val::Poison,
    }
}

fn to_f64(
    kind: FloatKind,
    bits: u64,
) -> f64 {
    match kind {
        FloatKind::Float => f64::from(f32::from_bits(bits as u32)),
        FloatKind::Double | FloatKind::X86Fp80 => f64::from_bits(bits),
        FloatKind::F128 => unreachable!("Machine::new refuses a module with an fp128"),
    }
}

fn from_f64(
    kind: FloatKind,
    value: f64,
) -> Val {
    match kind {
        FloatKind::Float => Val::Float(kind, u64::from((value as f32).to_bits())),
        FloatKind::Double | FloatKind::X86Fp80 => Val::Float(kind, value.to_bits()),
        FloatKind::F128 => unreachable!("Machine::new refuses a module with an fp128"),
    }
}

/// Floating arithmetic in the operands' own format.
fn float_binary(
    op: BinaryOp,
    kind: FloatKind,
    x: u64,
    y: u64,
) -> Val {
    match kind {
        FloatKind::Float => {
            let (a, b) = (f32::from_bits(x as u32), f32::from_bits(y as u32));
            let value = match op {
                BinaryOp::FAdd => a + b,
                BinaryOp::FSub => a - b,
                BinaryOp::FMul => a * b,
                BinaryOp::FDiv => a / b,
                _ => a % b,
            };
            Val::Float(kind, u64::from(value.to_bits()))
        }
        FloatKind::Double | FloatKind::X86Fp80 => {
            let (a, b) = (f64::from_bits(x), f64::from_bits(y));
            let value = match op {
                BinaryOp::FAdd => a + b,
                BinaryOp::FSub => a - b,
                BinaryOp::FMul => a * b,
                BinaryOp::FDiv => a / b,
                _ => a % b,
            };
            Val::Float(kind, value.to_bits())
        }
        FloatKind::F128 => unreachable!("Machine::new refuses a module with an fp128"),
    }
}

fn fcmp(
    predicate: FloatPredicate,
    a: Val,
    b: Val,
) -> Val {
    let (Val::Float(kind, x), Val::Float(_, y)) = (a, b) else { return Val::Poison };
    let (x, y) = (to_f64(kind, x), to_f64(kind, y));
    let truth = predicate.holds(x.partial_cmp(&y));
    Val::Int { bits: u128::from(truth), width: 1 }
}

/// A `float` or `double` as the `f64` that holds it exactly.
fn value_of_float(
    kind: FloatKind,
    bits: u64,
) -> f64 {
    if kind == FloatKind::Float { f64::from(f32::from_bits(bits as u32)) } else { f64::from_bits(bits) }
}

/// The bits of `x` as a `float` or a `double`.
fn to_float_bits(
    kind: FloatKind,
    x: f64,
) -> u64 {
    if kind == FloatKind::Float { u64::from((x as f32).to_bits()) } else { x.to_bits() }
}

/// `x * 2^n` rounded once. The scaling goes in steps that cannot overflow or
/// round twice (`scalbn`); a `float` result is rounded after it, which is
/// exact in `f64` for any `n` clamped to the `float` range.
fn scale_by_power_of_two(
    x: f64,
    n: i128,
) -> f64 {
    let mut n = n.clamp(-3000, 3000);
    let mut x = x;
    let power = |n: i128| f64::from_bits(((0x3ff + n) as u64) << 52);
    while n > 1023 {
        x *= power(1023);
        n -= 1023;
    }
    // 2^-1022 * 2^53 keeps a subnormal result's rounding to the last step.
    while n < -1022 {
        x *= power(-1022) * power(53);
        n += 1022 - 53;
    }
    x * power(n)
}

/// `frexp`: the mantissa in `[0.5, 1)` of the input's sign and the exponent;
/// zero, infinities and NaNs come back as they are with exponent 0.
fn split_exponent(x: f64) -> (f64, i32) {
    if x == 0.0 || !x.is_finite() {
        return (x, 0);
    }
    let (x, bias) = if x.abs() < f64::MIN_POSITIVE { (x * 2f64.powi(54), -54) } else { (x, 0) };
    let bits = x.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32 - 1022 + bias;
    (f64::from_bits((bits & !(0x7ff << 52)) | (1022 << 52)), exponent)
}

/// `modf`: the fraction and the integral part, each of the input's sign.
fn split_fraction(x: f64) -> (f64, f64) {
    if x.is_nan() {
        return (x, x);
    }
    let integral = x.trunc();
    (if x.is_infinite() { 0f64.copysign(x) } else { (x - integral).copysign(x) }, integral)
}
