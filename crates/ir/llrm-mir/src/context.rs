//! LLVM's context: the uniqued types and constants a module's code refers to.

use std::cell::RefCell;

use crate::apfloat::{ApFloat, IEEE_DOUBLE, IEEE_QUAD};
use crate::arena::Arena;
use crate::dense::IdSet;
use crate::fpclass::RoundingMode;
use crate::hash::HashMap;
use crate::opcode::{BinaryOp, CastOp};
use crate::types::{FloatKind, Type, TypeId, Types};

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ConstantId(u32);

impl ConstantId {
    /// Its place among the interned constants: later ids are made later.
    pub fn index(self) -> usize {
        self.0 as usize
    }
}

impl crate::dense::Dense for ConstantId {
    fn index(self) -> usize {
        self.0 as usize
    }
    fn at(index: usize) -> Self {
        ConstantId(crate::dense::Dense::at(index))
    }
}

/// A global value -- variable or function -- of the module.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct GlobalId(pub u32);

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum ConstantKind {
    /// Bits, modulo the type's width.
    Int(u128),
    /// IEEE bits: a `float`'s in the low 32. An `x86_fp80` whose value a
    /// double holds exactly is held as that double.
    Float(u64),
    /// An `x86_fp80` no double holds exactly: the 80 bits, the sign and 15-bit
    /// exponent above a 64-bit significand with its integer bit.
    Float80(u128),
    /// An `fp128`: its 128 bits, the sign and 15-bit exponent above a 112-bit
    /// trailing significand. Never `Float`: an `fp128` has one form.
    Float128(u128),
    Null,
    /// `UndefValue`: any value, chosen per use.
    Undef,
    Poison,
    /// `zeroinitializer`.
    Zero,
    /// An array, struct or vector, member by member.
    Aggregate(Vec<ConstantId>),
    /// `c"..."`: an `[n x i8]`.
    Bytes(Vec<u8>),
    Global(GlobalId),
    Expr(ConstantExpr),
    /// `metadata !"text"`: a `metadata`-typed argument of a call, as
    /// `llvm.experimental.constrained.*` takes its rounding mode, exception
    /// behaviour and predicate.
    MetadataString(String),
}

impl ConstantKind {
    /// `ConstantFP::get(Ty, double)`: the value of `kind` nearest `number`, in
    /// the form the type holds.
    pub fn float(
        kind: FloatKind,
        number: f64,
    ) -> ConstantKind {
        match kind {
            FloatKind::Float => ConstantKind::Float(u64::from((number as f32).to_bits())),
            FloatKind::Double | FloatKind::X86Fp80 => ConstantKind::Float(number.to_bits()),
            FloatKind::F128 => {
                let mut value = ApFloat::from_bits(IEEE_DOUBLE, u128::from(number.to_bits()));
                value.convert(IEEE_QUAD, RoundingMode::NearestTiesToEven);
                ConstantKind::Float128(value.to_bits())
            }
        }
    }

    /// +0.0 of a float type, in the form the type holds: an `fp128` is never
    /// `Float`.
    pub fn float_zero(kind: FloatKind) -> ConstantKind {
        match kind {
            FloatKind::F128 => ConstantKind::Float128(0),
            _ => ConstantKind::Float(0),
        }
    }
}

/// The constant expressions MIR keeps, for global initializers only.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum ConstantExpr {
    /// `nusw` includes what `inbounds` implies.
    GetElementPtr {
        source: TypeId,
        inbounds: bool,
        nusw: bool,
        nuw: bool,
        operands: Vec<ConstantId>,
    },
    Cast {
        op: CastOp,
        value: ConstantId,
    },
    /// `add`, `sub` and `xor` are the binary operators LLVM still has as
    /// constant expressions (`add (i32 ptrtoint (ptr @a to i32), i32 3)`).
    Binary {
        op: BinaryOp,
        lhs: ConstantId,
        rhs: ConstantId,
    },
    /// `blockaddress(@function, %block)`: the address of a block, which keeps
    /// the block alive and unmerged for as long as the constant is used.
    BlockAddress {
        function: GlobalId,
        block: crate::module::BlockId,
    },
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Constant {
    pub ty: TypeId,
    pub kind: ConstantKind,
}

#[derive(Debug, Default)]
pub struct Context {
    pub types: Types,
    constants: Arena<Constant>,
    interned: Box<RefCell<HashMap<Constant, ConstantId>>>,
    extensions: Extensions,
    /// Which numbering of ids this context was last joined to
    /// ([`Context::join`]); 0 for none: a copy, or one renumbered since.
    numbering: u64,
    /// How often its constants were renumbered or replaced.
    renumbered: usize,
}

impl Clone for Context {
    fn clone(&self) -> Self {
        crate::counts::bump(crate::counts::Event::ContextClones);
        Self {
            types: self.types.clone(),
            constants: self.constants.clone(),
            interned: self.interned.clone(),
            extensions: self.extensions.clone(),
            numbering: 0,
            renumbered: self.renumbered,
        }
    }
}

/// What a layer above MIR keeps in the context, one value per type, dropped
/// with it: LLVMContext's uniqued tables (an analysis's interned objects live
/// and die with the module, not in a global).
#[derive(Clone, Default)]
struct Extensions(std::cell::RefCell<crate::hash::HashMap<std::any::TypeId, std::rc::Rc<dyn std::any::Any>>>);

impl std::fmt::Debug for Extensions {
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        write!(formatter, "Extensions({})", self.0.borrow().len())
    }
}

impl Context {
    pub fn new() -> Self {
        Self::default()
    }

    /// Leaves the tables kept here to the contexts this one was cloned from:
    /// clones share them, though an id may come to name another thing in each.
    pub fn drop_extensions(&mut self) {
        self.extensions = Extensions::default();
    }

    /// This context's `T`, made by `Default` on the first ask. A clone of the
    /// context shares it.
    pub fn extension<T: std::any::Any + Default>(&self) -> std::rc::Rc<T> {
        let mut held = self.extensions.0.borrow_mut();
        let found = held.entry(std::any::TypeId::of::<T>()).or_insert_with(|| std::rc::Rc::new(T::default()));
        std::rc::Rc::clone(found).downcast::<T>().unwrap_or_else(|_| unreachable!("keyed by its type"))
    }

    /// LLVM's `ConstantInt::get` and kin: `constant`, made on the first ask.
    /// The table is borrowed for the lookup and again for the insert, never
    /// across a call.
    #[inline]
    pub fn constant(
        &self,
        mut constant: Constant,
    ) -> ConstantId {
        // `ConstantVector::get`: a vector of zeros is the zero value of its
        // type.
        if let ConstantKind::Aggregate(lanes) = &constant.kind
            && matches!(self.types.get(constant.ty), Type::Vector { .. })
            && !lanes.is_empty()
            && lanes.iter().all(|lane| matches!(self.get(*lane).kind, ConstantKind::Int(0)))
        {
            constant.kind = ConstantKind::Zero;
        }
        let found = self.interned.borrow().get(&constant).copied();
        if let Some(id) = found {
            return id;
        }
        let id = ConstantId(self.constants.push(constant.clone()) as u32);
        self.interned.borrow_mut().insert(constant, id);
        id
    }

    #[inline]
    pub fn get(
        &self,
        id: ConstantId,
    ) -> &Constant {
        self.constants.get(id.0 as usize)
    }

    /// The numbering [`Context::join`] gave, 0 for none.
    pub fn numbering(&self) -> u64 {
        self.numbering
    }

    /// How often its constants were renumbered or replaced: two builds of one
    /// module are at the same point where this is the same.
    pub fn renumbered(&self) -> usize {
        self.renumbered
    }

    /// What a [`Context::reserve`]d id holds until a join tells what it names:
    /// no code has a value of type void.
    fn reserved(&self) -> Constant {
        Constant { ty: self.types.void(), kind: ConstantKind::Poison }
    }

    /// Gives each id below `count` that has no constant a place no one can ask
    /// for, so that the next constant interned is of a later id.
    pub fn reserve(
        &self,
        count: usize,
    ) {
        while self.constants.len() < count {
            self.constants.push(self.reserved());
        }
    }

    /// Leaves no id of `other` to be given to something else here: its types
    /// are the same ones here, where the ids both have agree, and the ids of
    /// its constants are reserved.
    pub fn level_with(
        &self,
        other: &Context,
    ) {
        if self.types.version().0 < other.types.version().0 && self.types.agrees(&other.types) {
            self.types.append_from(&other.types);
        }
        self.reserve(other.constant_count());
    }

    pub fn constant_count(&self) -> usize {
        self.constants.len()
    }

    /// Whether no id names one constant here and another in `held`.
    pub fn agrees(
        &self,
        held: &Context,
    ) -> bool {
        let reserved = self.reserved();
        self.types.agrees(&held.types)
            && self
                .constants
                .iter()
                .zip(held.constants.iter())
                .all(|(ours, theirs)| ours == theirs || *ours == reserved || *theirs == reserved)
    }

    /// Makes an id of `held` name here what it names there, and the other way
    /// round: each gets the types and constants it lacks, and `numbering` is
    /// this one's from now on. The ids that name two things (a global one build
    /// dropped and the other kept moved the ids after it), or what this one
    /// interns under another id, those of what holds one included; None, and
    /// nothing changed, where a type's do.
    pub fn join(
        &mut self,
        held: &mut Context,
        numbering: u64,
    ) -> Option<IdSet<ConstantId>> {
        if !self.types.agrees(&held.types) {
            return None;
        }
        held.types.append_from(&self.types);
        self.types.append_from(&held.types);
        let count = self.constants.len().max(held.constants.len());
        self.reserve(count);
        held.reserve(count);
        let reserved = self.reserved();
        let mut split = IdSet::new();
        for at in 0..count {
            let (ours, theirs) = (self.constants.get(at), held.constants.get(at));
            let known = if *ours == reserved { theirs } else { ours };
            if members(&known.kind).iter().any(|one| split.contains(one)) {
                split.insert(ConstantId(at as u32));
            } else if *ours == reserved && *theirs != reserved {
                let theirs = theirs.clone();
                self.place(at, theirs);
            } else if *theirs == reserved && *ours != reserved {
                let ours = ours.clone();
                held.place(at, ours);
            } else if ours != theirs {
                split.insert(ConstantId(at as u32));
            }
            // One constant under two ids: a body made here holds the interned.
            let interned = self.interned.get_mut().get(self.constants.get(at));
            if interned.is_some_and(|one| one.0 as usize != at) {
                split.insert(ConstantId(at as u32));
            }
        }
        self.numbering = numbering;
        Some(split)
    }

    /// `constant` at the reserved id `at`.
    fn place(
        &mut self,
        at: usize,
        constant: Constant,
    ) {
        self.constants.set(at, constant.clone());
        self.interned.get_mut().entry(constant).or_insert(ConstantId(at as u32));
    }

    /// The types and constants `longer`, whose first ids are this one's, has
    /// past the last here.
    pub fn append_from(
        &self,
        longer: &Context,
    ) {
        self.types.append_from(&longer.types);
        for at in self.constants.len()..longer.constants.len() {
            let constant = longer.constants.get(at).clone();
            let id = ConstantId(self.constants.push(constant.clone()) as u32);
            self.interned.borrow_mut().entry(constant).or_insert(id);
        }
    }

    /// `constant` of `from`, interned here: none for one that names a
    /// global or a type only `from` defines.
    pub fn imported(
        &self,
        from: &Context,
        constant: ConstantId,
    ) -> Option<ConstantId> {
        let Constant { ty, kind } = from.get(constant).clone();
        let kind = match kind {
            ConstantKind::Global(_) | ConstantKind::Expr(_) => return None,
            ConstantKind::Aggregate(members) => {
                ConstantKind::Aggregate(members.iter().map(|&one| self.imported(from, one)).collect::<Option<_>>()?)
            }
            other => other,
        };
        let ty = self.types.imported(&from.types, ty)?;
        Some(self.constant(Constant { ty, kind }))
    }

    /// Each global's constant naming the global `renumbered` gives, or
    /// poison where it gives none: a global gone, as LLVM's RAUW with
    /// poison before erasing it.
    pub fn renumber_globals(
        &mut self,
        renumbered: &dyn Fn(GlobalId) -> Option<GlobalId>,
    ) {
        self.numbering = 0;
        self.renumbered += 1;
        for constant in self.constants.iter_mut() {
            match constant.kind {
                ConstantKind::Global(global) => {
                    constant.kind = renumbered(global).map_or(ConstantKind::Poison, ConstantKind::Global);
                }
                // The address of a block names its function by id, as an
                // operand of the constant: LLVM's RAUW of the function
                // reaches it too.
                ConstantKind::Expr(ConstantExpr::BlockAddress { function, block }) => {
                    constant.kind = renumbered(function).map_or(ConstantKind::Poison, |function| {
                        ConstantKind::Expr(ConstantExpr::BlockAddress { function, block })
                    });
                }
                _ => {}
            }
        }
        let interned =
            self.constants.iter().enumerate().rev().map(|(at, one)| (one.clone(), ConstantId(at as u32))).collect();
        self.interned = Box::new(RefCell::new(interned));
    }

    /// Replaces each `blockaddress(function, block)` that `index` numbers by
    /// `inttoptr (int_ty index)` (`IndirectBrExpandPass`'s
    /// `replaceAllUsesWith` of the block address): code and data that held the
    /// address hold the number.
    pub fn replace_block_addresses(
        &mut self,
        function: GlobalId,
        index: &dyn Fn(crate::module::BlockId) -> Option<u64>,
        int_ty: TypeId,
    ) {
        let numbered: crate::hash::HashMap<usize, ConstantId> = self
            .constants
            .iter()
            .enumerate()
            .filter_map(|(at, one)| match one.kind {
                ConstantKind::Expr(ConstantExpr::BlockAddress { function: named, block }) if named == function => {
                    Some((at, self.int(int_ty, i128::from(index(block)?))))
                }
                _ => None,
            })
            .collect();
        if numbered.is_empty() {
            return;
        }
        self.numbering = 0;
        self.renumbered += 1;
        for (at, constant) in self.constants.iter_mut().enumerate() {
            if let Some(&value) = numbered.get(&at) {
                constant.kind = ConstantKind::Expr(ConstantExpr::Cast { op: crate::opcode::CastOp::IntToPtr, value });
            }
        }
        let interned =
            self.constants.iter().enumerate().rev().map(|(at, one)| (one.clone(), ConstantId(at as u32))).collect();
        self.interned = Box::new(RefCell::new(interned));
    }

    /// `ConstantInt::get(Type *, ..)`: `value` as an integer of `ty`, or in
    /// every lane of a vector `ty`.
    pub fn int_splat(
        &self,
        ty: TypeId,
        value: i128,
    ) -> ConstantId {
        match self.types.get(ty) {
            Type::Vector { element, count } => {
                let lane = self.int(*element, value);
                self.constant(Constant { ty, kind: ConstantKind::Aggregate(vec![lane; *count as usize]) })
            }
            _ => self.int(ty, value),
        }
    }

    /// `value` modulo the width of the integer type `ty`.
    #[inline]
    pub fn int(
        &self,
        ty: TypeId,
        value: i128,
    ) -> ConstantId {
        // `ConstantInt::get` of a vector type is the splat of the lane's value.
        if let Type::Vector { element, count } = self.types.get(ty).clone() {
            let lane = self.int(element, value);
            let kind = if matches!(self.get(lane).kind, ConstantKind::Int(0)) {
                ConstantKind::Zero
            } else {
                ConstantKind::Aggregate(vec![lane; count as usize])
            };
            return self.constant(Constant { ty, kind });
        }
        let bits = self.types.int_bits(ty).expect("an integer constant has an integer type");
        self.constant(Constant { ty, kind: ConstantKind::Int(value as u128 & mask(bits)) })
    }

    /// `m_APInt` of a constant: a number, or the one every lane of a vector
    /// constant holds (a splat), and the width of the lane.
    pub fn splat_int(
        &self,
        id: ConstantId,
    ) -> Option<(u128, u32)> {
        let constant = self.get(id);
        let width = self.types.scalar_int_bits(constant.ty)?;
        match &constant.kind {
            ConstantKind::Int(bits) => Some((*bits, width)),
            ConstantKind::Null | ConstantKind::Zero => Some((0, width)),
            ConstantKind::Aggregate(lanes) if matches!(self.types.get(constant.ty), Type::Vector { .. }) => {
                let first = *lanes.first()?;
                let (bits, _) = self.splat_int(first)?;
                lanes
                    .iter()
                    .all(|lane| *lane == first || self.splat_int(*lane) == Some((bits, width)))
                    .then_some((bits, width))
            }
            _ => None,
        }
    }
}

/// The constants `kind` is made of.
fn members(kind: &ConstantKind) -> Vec<ConstantId> {
    match kind {
        ConstantKind::Aggregate(members) => members.clone(),
        ConstantKind::Expr(ConstantExpr::GetElementPtr { operands, .. }) => operands.clone(),
        ConstantKind::Expr(ConstantExpr::Cast { value, .. }) => vec![*value],
        ConstantKind::Expr(ConstantExpr::Binary { lhs, rhs, .. }) => vec![*lhs, *rhs],
        _ => Vec::new(),
    }
}

/// The low `bits` bits set.
pub fn mask(bits: u32) -> u128 {
    if bits >= 128 { u128::MAX } else { (1u128 << bits) - 1 }
}

/// `bits` as a two's-complement number `width` bits wide.
pub fn signed(
    bits: u128,
    width: u32,
) -> i128 {
    let shift = 128 - width.min(128);
    ((bits << shift) as i128) >> shift
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1.0 and the nearest value to 0.1, in each type's own form. An `fp128`
    /// took the 64 bits of the double (`x / x` and `x + x + x` of a 128-bit
    /// `long double` read a number near zero).
    #[test]
    fn a_float_constant_takes_the_form_of_its_type() {
        let float = ConstantKind::float;
        assert_eq!(float(FloatKind::Float, 0.1), ConstantKind::Float(0x3DCC_CCCD));
        assert_eq!(float(FloatKind::Double, 0.1), ConstantKind::Float(0x3FB9_9999_9999_999A));
        assert_eq!(float(FloatKind::X86Fp80, 0.1), ConstantKind::Float(0x3FB9_9999_9999_999A));
        assert_eq!(float(FloatKind::F128, 1.0), ConstantKind::Float128(0x3FFF << 112));
        assert_eq!(float(FloatKind::F128, -0.0), ConstantKind::Float128(1 << 127));
        assert_eq!(float(FloatKind::F128, 0.1), ConstantKind::Float128(0x3FFB_9999_9999_9999_A000_0000_0000_0000));
    }

    fn number(
        context: &Context,
        value: i128,
    ) -> ConstantId {
        context.int(context.types.int(16), value)
    }

    /// Two builds of a module each intern a constant of their own past what
    /// they began with: under one id, the first build's bodies named the
    /// second's. Joined, the later id is the later constant's.
    #[test]
    fn a_joined_context_gives_no_id_to_two_constants() {
        let mut held = Context::new();
        number(&held, 1);
        let mut build = held.clone();
        let first = number(&held, 2);
        assert!(build.join(&mut held, 1).expect("the types agree").is_empty());
        let second = number(&build, 3);
        assert_ne!(first, second);
        assert_eq!(number(&build, 2), first);
    }

    /// An id reserved for another numbering's constant is no constant's until
    /// a join brings it.
    #[test]
    fn a_reserved_id_is_filled_by_the_build_that_knows_it() {
        let mut held = Context::new();
        number(&held, 1);
        let mut build = held.clone();
        held.reserve(2);
        let late = number(&build, 2);
        assert!(build.join(&mut held, 1).expect("the types agree").is_empty());
        assert_eq!(held.get(late), build.get(late));
        assert_eq!(number(&held, 2), late);
    }

    /// A build that dropped another global names another one by the same id:
    /// that constant, and one made of it, are told apart; the rest are
    /// shared.
    #[test]
    fn an_id_that_names_two_globals_is_split_with_what_holds_it() {
        let made = |global: u32| {
            let context = Context::new();
            let ptr = context.types.ptr(0);
            let one = number(&context, 1);
            let named = context.constant(Constant { ty: ptr, kind: ConstantKind::Global(GlobalId(global)) });
            let cast = ConstantKind::Expr(ConstantExpr::Cast { op: CastOp::PtrToInt, value: named });
            let holds = context.constant(Constant { ty: context.types.int(16), kind: cast });
            (context, one, named, holds)
        };
        let ((mut held, ..), (mut build, one, named, holds)) = (made(4), made(5));
        let split = build.join(&mut held, 1).expect("the types agree");
        assert_eq!([one, named, holds].map(|id| split.contains(&id)), [false, true, true]);
    }

    /// A build that interned a constant before the join, past an id reserved
    /// for the same constant: both ids name it, and only the build's own is
    /// what it would give a body. The other passed for shared, and a kept
    /// body brought a switch's table under an id the build never makes
    /// (`LLRM_MEMO_VERIFY=1` at m32 -Os).
    #[test]
    fn an_id_the_build_has_the_constant_under_another_of_is_split() {
        let mut held = Context::new();
        number(&held, 1);
        let mut build = held.clone();
        let theirs = number(&held, 2);
        build.reserve(2);
        let ours = number(&build, 2);
        assert_ne!(ours, theirs);
        let split = build.join(&mut held, 1).expect("the types agree");
        assert_eq!(number(&build, 2), ours);
        assert_eq!([ours, theirs].map(|id| split.contains(&id)), [false, true]);
    }
}
