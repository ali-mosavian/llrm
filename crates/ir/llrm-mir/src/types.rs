//! Types, uniqued by the context as LLVM's are, so a type is a copyable id.

use std::cell::{Cell, RefCell};
use std::fmt;

use crate::arena::Arena;
use crate::hash::HashMap;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TypeId(u32);

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum FloatKind {
    Float,
    Double,
    /// x87's 80-bit extended format, 10 bytes in memory. A constant of it
    /// holds the bits of the double nearest its value.
    X86Fp80,
    /// IEEE binary128, 16 bytes. A constant of it is always `Float128`.
    F128,
}

impl FloatKind {
    /// The bytes a value of the kind stores (x87's 80 bits: 10), not the stride
    /// of an array of them, which is the
    /// target's (`Layout::long_double_bytes`).
    pub fn value_bytes(self) -> u32 {
        crate::datalayout::float_bits(self).div_ceil(8)
    }
}

/// The 10 bytes of an x87 extended value, from its 80 bits.
pub fn x87_image(bits: u128) -> [u8; 10] {
    let mut bytes = [0; 10];
    bytes.copy_from_slice(&bits.to_le_bytes()[..10]);
    bytes
}

/// The 80 bits of the extended value that holds the double whose bits are
/// `double`; [`x87_extended`] as the integer it images.
pub fn x87_bits_of_double(double: u64) -> u128 {
    x87_extended(double).iter().rev().fold(0, |acc, byte| acc << 8 | u128::from(*byte))
}

/// The 10 bytes of x87's extended format holding the double whose bits
/// are `double`: its sign and exponent rebiased to 15 bits, and its fraction
/// under an explicit integer bit.
pub fn x87_extended(double: u64) -> [u8; 10] {
    let sign = (double >> 63) as u16;
    let exponent = ((double >> 52) & 0x7FF) as i32;
    let fraction = double & ((1 << 52) - 1);
    let (exponent, mantissa) = match (exponent, fraction) {
        (0, 0) => (0, 0),
        // A subnormal double is a normal extended one.
        (0, _) => {
            let shift = fraction.leading_zeros() - 11;
            ((1 - 1023 + 16383 - shift as i32) as u16, (fraction << shift) << 11)
        }
        (0x7FF, _) => (0x7FFF, (1 << 63) | (fraction << 11)),
        _ => ((exponent - 1023 + 16383) as u16, (1 << 63) | (fraction << 11)),
    };
    let mut bytes = [0; 10];
    bytes[..8].copy_from_slice(&mantissa.to_le_bytes());
    bytes[8..].copy_from_slice(&((sign << 15) | exponent).to_le_bytes());
    bytes
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Type {
    Void,
    Label,
    Metadata,
    Token,
    Int(u32),
    Float(FloatKind),
    /// Opaque, in an address space.
    Pointer(u32),
    Array {
        element: TypeId,
        count: u64,
    },
    Vector {
        element: TypeId,
        count: u32,
    },
    /// A literal struct: identified by its fields.
    Struct {
        fields: Vec<TypeId>,
        packed: bool,
    },
    /// An identified struct: `%name`, its body in the context.
    Named(String),
    Function {
        returns: TypeId,
        parameters: Vec<TypeId>,
        variadic: bool,
    },
}

/// An identified struct's body; `None` while opaque.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StructBody {
    pub fields: Vec<TypeId>,
    pub packed: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Types {
    types: Arena<Type>,
    interned: Box<RefCell<HashMap<Type, TypeId>>>,
    /// `Type::Int(w)` for `w <= SMALL_INT`, the hot ask, without hashing.
    small_ints: SmallInts,
    /// Identified structs in definition order.
    pub named: Vec<(String, Option<StructBody>)>,
}

/// Widths with a direct slot.
const SMALL_INT: usize = 64;

/// A type id plus one per width, 0 where the width was never asked.
#[derive(Clone, Debug)]
struct SmallInts([Cell<u32>; SMALL_INT + 1]);

impl Default for SmallInts {
    fn default() -> Self {
        Self(std::array::from_fn(|_| Cell::new(0)))
    }
}

impl Types {
    /// Whether `ty` was ever interned.
    pub fn contains(
        &self,
        ty: &Type,
    ) -> bool {
        self.interned.borrow().contains_key(ty)
    }

    /// LLVM's `IntegerType::get` and kin: `ty`, made on the first ask. The
    /// table is borrowed for the lookup and again for the insert, never across
    /// a call.
    #[inline]
    pub fn intern(
        &self,
        ty: Type,
    ) -> TypeId {
        let slot = match ty {
            Type::Int(bits) => self.small_ints.0.get(bits as usize),
            _ => None,
        };
        if let Some(slot) = slot {
            if slot.get() != 0 {
                return TypeId(slot.get() - 1);
            }
        }
        let found = self.interned.borrow().get(&ty).copied();
        let id = found.unwrap_or_else(|| {
            let id = TypeId(self.types.push(ty.clone()) as u32);
            self.interned.borrow_mut().insert(ty, id);
            id
        });
        if let Some(slot) = slot {
            slot.set(id.0 + 1);
        }
        id
    }

    /// Whether an id both tables have names one type in both.
    pub(crate) fn agrees(
        &self,
        other: &Types,
    ) -> bool {
        self.named == other.named && self.types.iter().zip(other.types.iter()).all(|(a, b)| a == b)
    }

    /// The types `longer`, whose first ids are this table's, has past the last
    /// here.
    pub(crate) fn append_from(
        &self,
        longer: &Types,
    ) {
        for at in self.types.len()..longer.types.len() {
            let ty = longer.types.get(at).clone();
            let id = TypeId(self.types.push(ty.clone()) as u32);
            self.interned.borrow_mut().entry(ty).or_insert(id);
        }
    }

    #[inline]
    pub fn get(
        &self,
        id: TypeId,
    ) -> &Type {
        self.types.get(id.0 as usize)
    }

    /// `ty` of `from`, interned here: none for an identified struct, whose
    /// body is `from`'s own.
    pub fn imported(
        &self,
        from: &Types,
        ty: TypeId,
    ) -> Option<TypeId> {
        let one = match from.get(ty).clone() {
            Type::Named(_) => return None,
            Type::Array { element, count } => Type::Array { element: self.imported(from, element)?, count },
            Type::Vector { element, count } => Type::Vector { element: self.imported(from, element)?, count },
            Type::Struct { fields, packed } => Type::Struct {
                fields: fields.iter().map(|&one| self.imported(from, one)).collect::<Option<_>>()?,
                packed,
            },
            Type::Function { returns, parameters, variadic } => Type::Function {
                returns: self.imported(from, returns)?,
                parameters: parameters.iter().map(|&one| self.imported(from, one)).collect::<Option<_>>()?,
                variadic,
            },
            other => other,
        };
        Some(self.intern(one))
    }

    pub fn void(&self) -> TypeId {
        self.intern(Type::Void)
    }

    pub fn int(
        &self,
        bits: u32,
    ) -> TypeId {
        self.intern(Type::Int(bits))
    }

    /// `CmpInst::makeCmpResultType`: `i1`, or the vector of `i1` as long as
    /// the operand's.
    pub fn cmp_result(
        &self,
        operand: TypeId,
    ) -> TypeId {
        let bit = self.int(1);
        match self.get(operand).clone() {
            Type::Vector { count, .. } => self.intern(Type::Vector { element: bit, count }),
            _ => bit,
        }
    }

    pub fn ptr(
        &self,
        space: u32,
    ) -> TypeId {
        self.intern(Type::Pointer(space))
    }

    /// A vector's lane type, else the type itself (`getScalarType`).
    pub fn scalar_type(
        &self,
        id: TypeId,
    ) -> TypeId {
        match self.get(id) {
            Type::Vector { element, .. } => *element,
            _ => id,
        }
    }

    /// The width of an integer or of an integer vector's lane
    /// (`getScalarSizeInBits`).
    pub fn scalar_int_bits(
        &self,
        id: TypeId,
    ) -> Option<u32> {
        match self.get(id) {
            Type::Int(bits) => Some(*bits),
            Type::Vector { element, .. } => self.int_bits(*element),
            _ => None,
        }
    }

    #[inline]
    pub fn int_bits(
        &self,
        id: TypeId,
    ) -> Option<u32> {
        match self.get(id) {
            Type::Int(bits) => Some(*bits),
            _ => None,
        }
    }

    #[inline]
    pub fn is_void(
        &self,
        id: TypeId,
    ) -> bool {
        matches!(self.get(id), Type::Void)
    }

    /// What a held fact about these types was true of: how many there are, and
    /// how many identified structs.
    pub fn version(&self) -> (usize, usize) {
        (self.types.len(), self.named.len())
    }

    pub fn body(
        &self,
        name: &str,
    ) -> Option<&StructBody> {
        self.named.iter().find(|(one, _)| one == name).and_then(|(_, body)| body.as_ref())
    }

    /// A struct's fields, literal or identified.
    pub fn fields(
        &self,
        id: TypeId,
    ) -> Option<&[TypeId]> {
        match self.get(id) {
            Type::Struct { fields, .. } => Some(fields),
            Type::Named(name) => self.body(name).map(|body| body.fields.as_slice()),
            _ => None,
        }
    }

    /// The type an aggregate's `index`th member has.
    pub fn member(
        &self,
        id: TypeId,
        index: u64,
    ) -> Option<TypeId> {
        match self.get(id) {
            Type::Array { element, count } => (index < *count).then_some(*element),
            Type::Vector { element, count } => (index < u64::from(*count)).then_some(*element),
            _ => self.fields(id)?.get(index as usize).copied(),
        }
    }

    /// LLVM's spelling.
    pub fn display(
        &self,
        id: TypeId,
    ) -> String {
        self.shown(id).to_string()
    }

    /// [`Types::display`], written where it is shown.
    pub fn shown(
        &self,
        id: TypeId,
    ) -> impl fmt::Display + '_ {
        crate::print::written(move |out| self.write(out, id))
    }

    fn write(
        &self,
        out: &mut fmt::Formatter<'_>,
        id: TypeId,
    ) -> fmt::Result {
        let list = |ids| crate::print::list(ids, |out, &one: &TypeId| self.write(out, one));
        match self.get(id) {
            Type::Void => out.write_str("void"),
            Type::Label => out.write_str("label"),
            Type::Metadata => out.write_str("metadata"),
            Type::Token => out.write_str("token"),
            Type::Int(bits) => write!(out, "i{bits}"),
            Type::Float(FloatKind::Float) => out.write_str("float"),
            Type::Float(FloatKind::Double) => out.write_str("double"),
            Type::Float(FloatKind::X86Fp80) => out.write_str("x86_fp80"),
            Type::Float(FloatKind::F128) => out.write_str("fp128"),
            Type::Pointer(0) => out.write_str("ptr"),
            Type::Pointer(space) => write!(out, "ptr addrspace({space})"),
            Type::Array { element, count } => {
                write!(out, "[{count} x ")?;
                self.write(out, *element)?;
                out.write_str("]")
            }
            Type::Vector { element, count } => {
                write!(out, "<{count} x ")?;
                self.write(out, *element)?;
                out.write_str(">")
            }
            Type::Struct { fields, packed } => out.write_str(&struct_text(&list(fields).to_string(), *packed)),
            Type::Named(name) => write!(out, "%{}", crate::print::Quoted(name)),
            Type::Function { returns, parameters, variadic } => {
                let dots = match (*variadic, parameters.is_empty()) {
                    (false, _) => "",
                    (true, true) => "...",
                    (true, false) => ", ...",
                };
                self.write(out, *returns)?;
                write!(out, " ({}{dots})", list(parameters))
            }
        }
    }
}

/// `{ a, b }`, `<{ a, b }>`, or `{}` with nothing inside.
pub fn struct_text(
    fields: &str,
    packed: bool,
) -> String {
    let inner = if fields.is_empty() { "{}".to_owned() } else { format!("{{ {fields} }}") };
    if packed { format!("<{inner}>") } else { inner }
}

#[cfg(test)]
#[path = "types_tests.rs"]
mod tests;
