//! What a language promises of a program, as MIR carries it, and the one way
//! to read it.
//!
//! A fact is a promise a pass may use and may also ignore: dropping one never
//! changes what the program means. What changes meaning (volatile, a callee
//! that returns twice) is part of the IR proper, not a fact.
//!
//! Each fact is declared once, in `facts!`: its attribute or flag and the
//! kinds of subject it can be stated of. What a pass that merges or moves
//! instructions does with a fact is not declared here until a pass does it
//! and that is measured to pay. A frontend states facts through
//! `llrm_hir::facts`; a pass reads them through [`Facts`] and never parses an
//! attribute by name.

use crate::context::{ConstantKind, Context};
use crate::module::{Function, GlobalValue, InstId, MetadataNode, MetadataOperand, Operand, ValueDef, ValueId};
use crate::opcode::{Attribute, Flags, Opcode};
use crate::types::TypeId;

/// Whether `function` is `noipa`: no interprocedural pass uses its body for
/// anyone else or changes how it is called.
pub fn opaque(function: &Function) -> bool {
    Facts::of(&function.attrs).no_ipa()
}

/// Whether the call `inst` or its callee states `flagsresult`: the machine
/// flags are its result.
pub fn returns_flags(
    context: &Context,
    globals: &[GlobalValue],
    function: &Function,
    inst: InstId,
) -> bool {
    let (Opcode::Call(info) | Opcode::Invoke(info)) = &function.instruction(inst).opcode else { return false };
    Facts::states(&info.attrs, Fact::FlagsResult)
        || crate::memory::callee(context, function, inst)
            .and_then(|callee| globals.get(callee.0 as usize))
            .and_then(GlobalValue::function)
            .is_some_and(|callee| Facts::states(&callee.attrs, Fact::FlagsResult))
}

/// Whether `value` is a flags result, which only a comparison may read: a
/// fold that gives it another user (`sext (icmp slt v, 0)` to `ashr v`) leaves
/// instruction selection nothing to read the flags with. The verifier states
/// it and every fold that builds a user of a compared value asks it.
pub fn result_read_only_by_comparison(
    context: &Context,
    globals: &[GlobalValue],
    function: &Function,
    value: ValueId,
) -> bool {
    matches!(
        function.value(value).def,
        ValueDef::Instruction(call) if returns_flags(context, globals, function, call)
    )
}

/// Whether `inst` is a comparison of a flags result: a use the fold of
/// something that reads it would end.
pub fn compares_flags_result(
    context: &Context,
    globals: &[GlobalValue],
    function: &Function,
    inst: InstId,
) -> bool {
    matches!(function.instruction(inst).opcode, Opcode::ICmp(_))
        && function.instruction(inst).operands.iter().any(|operand| {
            matches!(
                operand,
                Operand::Value(value) if result_read_only_by_comparison(context, globals, function, *value)
            )
        })
}

/// The kind of thing a fact is stated of: a routine, one of its parameters,
/// or one of its instructions. HIR names them; MIR has the carriers alone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Callable,
    Param,
    Instruction,
    /// One operand of an instruction: a call argument, or a place.
    Operand,
    Object,
    /// The terminator of a block: a loop's back edge carries what the language
    /// says of the loop.
    Terminator,
    /// A place of a function: a variable, every access of which the fact
    /// reaches.
    Place,
    /// A member of an aggregate type: every access of that member, however
    /// reached.
    Field,
}

macro_rules! facts {
    (
        flags { $($flag:ident $fmethod:ident $fkey:literal on [$($fkind:ident),+];)* }
        valued { $($valued:ident($vty:ty) $vmethod:ident $vkey:literal on [$($vkind:ident),+];)* }
        custom { $($custom:ident($cty:ty) $cmethod:ident $ckey:literal on [$($ckind:ident),+];)* }
        bits { $($bit:ident $bmethod:ident $bkey:literal $bflag:expr, on [$($bkind:ident),+];)* }
    ) => {
        /// A promise of the language, stated once per subject.
        #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
        pub enum Fact {
            $($flag,)*
            $($valued($vty),)*
            $($custom($cty),)*
            $($bit,)*
        }

        impl Fact {
            /// The name the codec and diagnostics use, and, for a flag or a
            /// valued fact, its MIR attribute's.
            pub fn key(self) -> &'static str {
                match self {
                    $(Fact::$flag => $fkey,)*
                    $(Fact::$valued(_) => $vkey,)*
                    $(Fact::$custom(_) => $ckey,)*
                    $(Fact::$bit => $bkey,)*
                }
            }

            /// The attribute a flag fact is stated by, none for any other fact.
            #[inline]
            fn flag_key(self) -> Option<&'static str> {
                match self { $(Fact::$flag => Some($fkey),)* _ => None }
            }

            /// The kinds of subject it can be stated of.
            pub fn kinds(self) -> &'static [Kind] {
                match self {
                    $(Fact::$flag => &[$(Kind::$fkind),+],)*
                    $(Fact::$valued(_) => &[$(Kind::$vkind),+],)*
                    $(Fact::$custom(_) => &[$(Kind::$ckind),+],)*
                    $(Fact::$bit => &[$(Kind::$bkind),+],)*
                }
            }

            /// Whether the name is a fact's.
            pub fn is_named(key: &str) -> bool {
                [$($fkey,)* $($vkey,)* $($ckey,)* $($bkey,)*].contains(&key)
            }

            /// The fact of a flag's name.
            pub fn flag(key: &str) -> Option<Fact> {
                crate::counts::bump(crate::counts::Event::FlagNamesResolved);
                match key { $($fkey => Some(Fact::$flag),)* _ => None }
            }

            /// The fact of a valued fact's name and value.
            pub fn valued(key: &str, value: u64) -> Option<Fact> {
                match key { $($vkey => Some(Fact::$valued(value as $vty)),)* _ => None }
            }

            /// The value a fact carries on the wire, and the second one a pair
            /// carries, if it carries any.
            pub fn wire_value(self) -> Option<(i64, Option<i64>)> {
                match self {
                    $(Fact::$flag => None,)*
                    $(Fact::$bit => None,)*
                    $(Fact::$valued(value) => Some((value as i64, None)),)*
                    $(Fact::$custom(value) => Some(Wire::wire(value)),)*
                }
            }

            /// The fact of a wire name and values; none where either is not
            /// one's.
            pub fn from_wire(key: &str, value: Option<i64>, second: Option<i64>) -> Option<Fact> {
                match (key, value, second) {
                    $(($fkey, None, None) => Some(Fact::$flag),)*
                    $(($bkey, None, None) => Some(Fact::$bit),)*
                    $(($vkey, Some(value), None) => Some(Fact::$valued(value as $vty)),)*
                    $(($ckey, Some(value), second) => <$cty as Wire>::unwire(value, second).map(Fact::$custom),)*
                    _ => None,
                }
            }

            /// The instruction flags a fact is, none where it is an attribute.
            pub fn flags(self) -> Flags {
                match self {
                    $(Fact::$bit => $bflag,)*
                    _ => Flags::default(),
                }
            }

            /// The facts that flags state.
            pub fn of_flags(flags: Flags) -> Vec<Fact> {
                let mut facts = Vec::new();
                $(if flags.contains($bflag) { facts.push(Fact::$bit); })*
                facts
            }

            /// One of each fact, for tests that must name every one.
            pub fn examples() -> Vec<Fact> {
                vec![$(Fact::$flag,)* $(Fact::$valued(Default::default()),)* $(Fact::$custom(Default::default()),)* $(Fact::$bit,)*]
            }
        }

        impl Facts {
            $(pub fn $fmethod(&self) -> bool {
                self.contains(Fact::$flag)
            })*
            $(pub fn $vmethod(&self) -> Option<$vty> {
                self.0.iter().find_map(|fact| if let Fact::$valued(value) = fact { Some(*value) } else { None })
            })*
            $(pub fn $bmethod(&self) -> bool {
                self.contains(Fact::$bit)
            })*
            $(pub fn $cmethod(&self) -> Option<$cty> {
                self.0.iter().find_map(|fact| if let Fact::$custom(value) = fact { Some(*value) } else { None })
            })*
        }
    };
}

/// A fact's value as one number on the wire, or a pair.
pub trait Wire: Sized {
    fn wire(self) -> (i64, Option<i64>);
    fn unwire(
        value: i64,
        second: Option<i64>,
    ) -> Option<Self>;
}

/// What a call may do to memory, as `memory(...)` states it.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Effect {
    /// It neither reads nor writes.
    #[default]
    None,
    /// It may read, not write.
    Read,
    /// It may write, not read.
    Write,
    /// It may read and write only memory the program cannot name: a routine
    /// that ends the program touches nothing a caller's loop could read back.
    Inaccessible,
}

/// What a language says an access reaches, for the alias analysis: the
/// descriptor that describes an array, or an element of the array's own
/// allocation. The two never overlap, whatever pointer reaches either.
/// `Absolute` is memory the program owns nothing in (a literal DEF SEG's
/// segment), apart from everything else; `Referent` is what a reference
/// parameter points at, a variable or an element of the program: it may be
/// either of the first two and is never `Absolute`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Region {
    #[default]
    Descriptor,
    Element,
    Absolute,
    Referent,
}

impl Wire for Region {
    fn wire(self) -> (i64, Option<i64>) {
        (self as i64, None)
    }

    fn unwire(
        value: i64,
        second: Option<i64>,
    ) -> Option<Region> {
        [Region::Descriptor, Region::Element, Region::Absolute, Region::Referent]
            .into_iter()
            .find(|one| *one as i64 == value && second.is_none())
    }
}

/// What the language says of inlining a routine; `Never` outranks the rest.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Inlining {
    /// Not at any call (`noinline`).
    Never,
    /// Worth a larger body than usual (`inlinehint`, C's `inline`).
    #[default]
    Hint,
    /// At every call it can be (`alwaysinline`).
    Always,
}

impl Inlining {
    fn flag(self) -> &'static str {
        match self {
            Inlining::Never => "noinline",
            Inlining::Hint => "inlinehint",
            Inlining::Always => "alwaysinline",
        }
    }

    fn of_flag(name: &str) -> Option<Inlining> {
        [Inlining::Never, Inlining::Hint, Inlining::Always].into_iter().find(|one| one.flag() == name)
    }
}

impl Wire for Inlining {
    fn wire(self) -> (i64, Option<i64>) {
        (self as i64, None)
    }

    fn unwire(
        value: i64,
        second: Option<i64>,
    ) -> Option<Inlining> {
        [Inlining::Never, Inlining::Hint, Inlining::Always]
            .into_iter()
            .find(|one| *one as i64 == value && second.is_none())
    }
}

facts! {
    flags {
        // Of a routine, its result: a pointer to memory nothing else names.
        NoAlias no_alias "noalias" on [Param, Callable];
        // The load reads what nothing writes after it is initialised.
        Invariant invariant "invariant" on [Instruction];
        ReadOnly read_only "readonly" on [Param];
        // Touches no memory through the pointer, or at all, of a routine.
        ReadNone read_none "readnone" on [Param, Callable];
        NonNull non_null "nonnull" on [Param];
        // The value is never `undef` or `poison` where the routine is called:
        // clang's `noundef` of a scalar or an indirect parameter.
        NoUndef no_undef "noundef" on [Param, Operand];
        NoCapture no_capture "nocapture" on [Param, Operand];
        // Of a pointer argument: the callee keeps neither it nor any pointer it
        // reads out of the memory it reaches, once it returns. `nocapture` says
        // the first only, so an object whose address sits in that memory (an
        // array behind a descriptor) still escapes through a `nocapture` call.
        NoRetain no_retain "noretain" on [Param, Operand];
        // Of a string argument: the routine frees it where the runtime
        // allocated it, a temporary, which a copy of its body cannot. A copy
        // stands in only where the actual is no such object.
        Releases releases "releases" on [Param];
        WriteOnly write_only "writeonly" on [Operand];
        NoReturn no_return "noreturn" on [Callable];
        // Every loop of it that does nothing observable ends: the language says
        // so of every loop, as LLVM's function-level `mustprogress`. C's
        // promise is per loop (C11 6.8.5p6), as `llvm.loop.mustprogress`, not
        // this.
        MustProgress must_progress "mustprogress" on [Callable];
        // Of a routine: it raises nothing, comes back, calls nothing of the
        // module, is rare.
        NoUnwind no_unwind "nounwind" on [Callable];
        // Of a routine: it frees no memory, directly or through what it calls;
        // of a pointer argument: it is not freed through it.
        NoFree no_free "nofree" on [Callable, Param];
        // Of a routine: it does no synchronizing, directly or through what it
        // calls.
        NoSync no_sync "nosync" on [Callable];
        WillReturn will_return "willreturn" on [Callable];
        // It is never entered again while it runs: in no cycle of calls, and
        // nothing it reaches calls what may call back.
        NoRecurse no_recurse "norecurse" on [Callable];
        // GCC's `noipa`: no interprocedural pass uses the routine's body for
        // anyone else, or changes how it is called (it is never inlined,
        // cloned, specialised on its callers' constants or given a new
        // convention, and its callers read only the attributes the source
        // declared). LLVM has no IR form of it; a named deviation (D9), for
        // bench kernels.
        NoIpa no_ipa "noipa" on [Callable];
        NoCallback no_callback "nocallback" on [Callable];
        Cold cold "cold" on [Callable];
        // The result is a three-way compare of the data: its sign says which
        // is greater, nothing about how often. LLVM knows strcmp's by name
        // (LibFunc); here the language states it of the routine.
        ThreeWayCompare three_way_compare "threeway" on [Callable];
        // Of a routine: its result is the machine flags of a comparison, so
        // only a comparison can read it (`result_read_only_by_comparison`).
        // The runtime's description says which routines (QB's B$SCMP).
        FlagsResult flags_result "flagsresult" on [Callable];
        // Of a routine: it compares SP with its runtime's stack limit on entry
        // (`-fsanitize=stack`). The runtime's description says where the limit
        // is.
        StackCheck stack_check "stackcheck" on [Callable];
        // Of a routine: its runtime's entry builds its frame (QB's B$ENRA),
        // reading registers the routine's arguments would arrive in, so it
        // keeps the convention it is declared with.
        RuntimeFrame runtime_frame "runtimeframe" on [Callable];
        // Of a loop's back edge: nothing the loop reaches, in it or through the
        // routines it calls, allocates, moves or frees a far array (QB's DIM,
        // REDIM, ERASE, SHELL), so a far array's descriptor keeps its words
        // for as long as the loop runs. It brackets the loop's descriptor
        // loads with `llvm.invariant.start`/`end` where a consumer reads it.
        NoFarAllocation no_far_allocation "nofarallocation" on [Terminator];
    }
    valued {
        Dereferenceable(u64) dereferenceable "dereferenceable" on [Param];
        Align(u64) align "align" on [Param, Object, Instruction, Place, Field];
        Initializes(u64) initializes "initializes" on [Operand];
        // Of a loop's back edge: most copies the language lets be made. 0
        // forbids, `u32::MAX` is all.
        Unroll(u32) unroll "unroll" on [Terminator];
    }
    custom {
        Memory(Effect) memory "memory" on [Callable];
        // Of a routine, its result.
        Range(Bounds) range "range" on [Param, Callable, Instruction, Place, Field];
        Inline(Inlining) inline "inline" on [Callable];
        // Of a load or store: the region of memory it reaches, which `!tbaa`
        // carries.
        Access(Region) access "access" on [Instruction];
    }
    bits {
        NoSignedWrap no_signed_wrap "nsw" Flags::NSW, on [Instruction];
        NoUnsignedWrap no_unsigned_wrap "nuw" Flags::NUW, on [Instruction];
        InBounds in_bounds "inbounds" Flags::INBOUNDS, on [Instruction, Operand];
        // What the language lets a pass do to a floating operation: sums and
        // products regroup, no operand is NaN or infinite, a zero's sign is
        // not observed, a division is a multiply by the reciprocal.
        Reassoc reassoc "reassoc" Flags::REASSOC, on [Instruction];
        NoNaNs no_nans "nnan" Flags::NNAN, on [Instruction];
        NoInfs no_infs "ninf" Flags::NINF, on [Instruction];
        NoSignedZeros no_signed_zeros "nsz" Flags::NSZ, on [Instruction];
        AllowReciprocal allow_reciprocal "arcp" Flags::ARCP, on [Instruction];
    }
}

impl Fact {
    /// The MIR attribute that carries the fact, none where it is an
    /// instruction flag.
    pub fn attribute(self) -> Option<Attribute> {
        match self {
            Fact::Memory(Effect::Inaccessible) => {
                Some(Attribute::Memory(vec![(Some("inaccessiblemem".to_owned()), "readwrite".to_owned())]))
            }
            Fact::Dereferenceable(value) | Fact::Align(value) => Some(Attribute::Int(self.key().into(), value)),
            Fact::Memory(effect) => Some(Attribute::Memory(vec![(None, effect.spelled().to_owned())])),
            Fact::Initializes(bytes) => Some(Attribute::Initializes(vec![(0, bytes as i64)])),
            Fact::Inline(how) => Some(Attribute::Flag(how.flag().into())),
            // A range wants the width of what it bounds: `typed_attribute`.
            Fact::Invariant
            | Fact::Unroll(_)
            | Fact::NoFarAllocation
            | Fact::Range(_)
            | Fact::Access(_)
            | Fact::NoSignedWrap
            | Fact::NoUnsignedWrap
            | Fact::InBounds
            | Fact::Reassoc
            | Fact::NoNaNs
            | Fact::NoInfs
            | Fact::NoSignedZeros
            | Fact::AllowReciprocal => None,
            _ => Some(Attribute::Flag(self.key().into())),
        }
    }

    /// Whether it is carried as metadata (`!range`, `!llvm.loop`) or by the
    /// width of what it bounds, where it is neither an attribute nor an
    /// instruction flag.
    pub fn is_metadata(self) -> bool {
        matches!(
            self,
            Fact::Range(_) | Fact::Invariant | Fact::Unroll(_) | Fact::NoFarAllocation | Fact::Access(_)
        )
    }

    /// Whether, stated of a routine, it is of the routine's result.
    pub fn of_result(self) -> bool {
        matches!(self, Fact::NoAlias | Fact::Range(_))
    }

    /// The attribute of an integer of `bits` that carries the fact: as
    /// `attribute`, and a range as LLVM's half-open `[lo, hi + 1)` modulo
    /// 2^bits.
    pub fn typed_attribute(
        self,
        ty: TypeId,
        bits: u32,
    ) -> Option<Attribute> {
        match self {
            Fact::Range(Bounds { lo, hi }) => {
                let wrap = |value: i128| (value as u128) & (u128::MAX >> (128 - bits.clamp(1, 128)));
                Some(Attribute::Range { ty, lower: wrap(lo as i128), upper: wrap(hi as i128 + 1) })
            }
            other => other.attribute(),
        }
    }

    /// The fact a range attribute of an integer of `bits` states. `signed`
    /// reads its bounds as signed, as a frontend that stated `-1..=1` meant
    /// them.
    pub fn of_range(
        lower: u128,
        upper: u128,
        bits: u32,
        signed: bool,
    ) -> Option<Fact> {
        let mask = u128::MAX >> (128 - bits.clamp(1, 128));
        let value = |one: u128| {
            let one = one & mask;
            if signed && bits < 128 && one >> (bits - 1) & 1 == 1 { one as i128 - (1i128 << bits) } else { one as i128 }
        };
        let hi = value(upper.wrapping_sub(1));
        let lo = value(lower);
        (lo <= hi).then(|| Fact::Range(Bounds { lo: lo as i64, hi: hi as i64 }))
    }

    /// The attribute that carries a flag or valued fact; a fact that is carried
    /// otherwise has none.
    pub fn carrier(self) -> Attribute {
        self.attribute().unwrap_or_else(|| panic!("{} has no attribute", self.key()))
    }

    /// Whether `attributes` state this fact:
    /// `Facts::of(attributes).contains(self)` for any fact but inlining
    /// (which the strongest of wins), without building the facts.
    #[inline]
    pub fn stated_by(
        self,
        attributes: &[Attribute],
    ) -> bool {
        crate::counts::bump(crate::counts::Event::AttributeScans);
        match self.flag_key() {
            Some(_) => attributes.iter().any(|attr| matches!(attr, Attribute::Flag(name) if name.fact() == Some(self))),
            None => attributes.iter().filter_map(Fact::of_attribute).any(|fact| fact == self),
        }
    }

    /// The fact a carrier states, if it states one.
    pub fn of_attribute(attribute: &Attribute) -> Option<Fact> {
        match attribute {
            Attribute::Flag(name) => name.fact().or_else(|| Inlining::of_flag(name).map(Fact::Inline)),
            Attribute::Int(name, value) => Fact::valued(name, *value),
            Attribute::Initializes(ranges) => match ranges[..] {
                [(0, bytes)] => Some(Fact::Initializes(bytes as u64)),
                _ => None,
            },
            Attribute::Memory(locations) => match locations[..] {
                [(None, ref access)] => Effect::of_spelling(access).map(Fact::Memory),
                [(Some(ref location), ref access)] if location == "inaccessiblemem" && access == "readwrite" => {
                    Some(Fact::Memory(Effect::Inaccessible))
                }
                _ => None,
            },
            _ => None,
        }
    }
}

impl Wire for Effect {
    fn wire(self) -> (i64, Option<i64>) {
        (self as i64, None)
    }

    fn unwire(
        value: i64,
        second: Option<i64>,
    ) -> Option<Effect> {
        [Effect::None, Effect::Read, Effect::Write, Effect::Inaccessible]
            .into_iter()
            .find(|one| *one as i64 == value && second.is_none())
    }
}

/// The values an integer is within, both included, as the number it is: a
/// byte read as unsigned is 0..=255, not -128..=127.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Bounds {
    pub lo: i64,
    pub hi: i64,
}

impl Wire for Bounds {
    fn wire(self) -> (i64, Option<i64>) {
        (self.lo, Some(self.hi))
    }

    fn unwire(
        value: i64,
        second: Option<i64>,
    ) -> Option<Bounds> {
        second.filter(|&hi| value <= hi).map(|hi| Bounds { lo: value, hi })
    }
}

impl Effect {
    fn spelled(self) -> &'static str {
        match self {
            Effect::None => "none",
            Effect::Read => "read",
            Effect::Write => "write",
            Effect::Inaccessible => "inaccessible",
        }
    }

    fn of_spelling(access: &str) -> Option<Effect> {
        [Effect::None, Effect::Read, Effect::Write].into_iter().find(|one| one.spelled() == access)
    }
}

/// The facts stated of one thing, read from its attributes.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Facts(Vec<Fact>);

impl Facts {
    /// The facts listed, each once.
    pub fn from_facts(list: Vec<Fact>) -> Facts {
        let mut facts = Vec::new();
        for fact in list {
            if !facts.contains(&fact) {
                facts.push(fact);
            }
        }
        Facts::keeping_the_strongest_inlining(facts)
    }

    /// The facts `attributes` state; any other attribute is not a fact.
    pub fn of(attributes: &[Attribute]) -> Facts {
        crate::counts::bump(crate::counts::Event::FactSets);
        let mut facts = Vec::with_capacity(attributes.len());
        for fact in attributes.iter().filter_map(Fact::of_attribute) {
            if !facts.contains(&fact) {
                facts.push(fact);
            }
        }
        Facts::keeping_the_strongest_inlining(facts)
    }

    /// `Never` outranks the other ways to state inlining, whichever came first
    /// (`noinline alwaysinline` and `alwaysinline noinline` agree).
    fn keeping_the_strongest_inlining(mut facts: Vec<Fact>) -> Facts {
        let strongest =
            facts.iter().filter_map(|fact| if let Fact::Inline(how) = fact { Some(*how) } else { None }).min();
        facts.retain(|fact| !matches!(fact, Fact::Inline(how) if Some(*how) != strongest));
        Facts(facts)
    }

    /// As `of`, and the ranges too, which need the width of the integer
    /// `bits_of` names; read as signed where `signed` says.
    pub fn of_typed(
        attributes: &[Attribute],
        bits_of: impl Fn(TypeId) -> Option<u32>,
        signed: bool,
    ) -> Facts {
        let mut facts = Facts::of(attributes);
        for attribute in attributes {
            if let Attribute::Range { ty, lower, upper } = attribute
                && let Some(fact) = bits_of(*ty).and_then(|bits| Fact::of_range(*lower, *upper, bits, signed))
                && !facts.0.contains(&fact)
            {
                facts.0.push(fact);
            }
        }
        facts
    }

    /// The facts an instruction's flags state.
    pub fn of_flags(flags: Flags) -> Facts {
        Facts(Fact::of_flags(flags))
    }

    /// What the metadata of the terminator `branch` states: `Unroll`, from the
    /// `!llvm.loop` of the loop it closes
    /// (`llvm.loop.unroll.{disable,full,count}`).
    pub fn of_terminator(
        context: &Context,
        metadata: &[MetadataNode],
        function: &Function,
        branch: InstId,
    ) -> Facts {
        let mut facts = Vec::new();
        let Some((_, node)) = function.instruction(branch).metadata.iter().find(|(kind, _)| kind == "llvm.loop") else {
            return Facts(facts);
        };
        for operand in metadata.get(node.0 as usize).map_or(&[][..], |node| &node.operands[..]) {
            let MetadataOperand::Node(property) = operand else { continue };
            let Some(property) = metadata.get(property.0 as usize) else { continue };
            let copies = match property.operands.as_slice() {
                [MetadataOperand::String(name)] if name == "llvm.loop.unroll.disable" => Some(0),
                [MetadataOperand::String(name)] if name == "llvm.loop.unroll.full" => Some(u32::MAX),
                [MetadataOperand::String(name), MetadataOperand::Constant(count)]
                    if name == "llvm.loop.unroll.count" =>
                {
                    match context.get(*count).kind {
                        ConstantKind::Int(count) => u32::try_from(count).ok(),
                        _ => None,
                    }
                }
                _ => None,
            };
            if let Some(copies) = copies {
                facts.push(Fact::Unroll(copies));
            }
        }
        Facts::from_facts(facts)
    }

    /// What the metadata of `inst` states: `Invariant`, from `!invariant.load`.
    pub fn of_instruction(
        function: &Function,
        inst: InstId,
    ) -> Facts {
        Facts::from_facts(
            function
                .instruction(inst)
                .metadata
                .iter()
                .filter(|(kind, _)| kind == "invariant.load")
                .map(|_| Fact::Invariant)
                .collect(),
        )
    }

    /// Those of `function`'s `index`th parameter.
    pub fn param(
        function: &Function,
        index: usize,
    ) -> Facts {
        Facts::of(function.parameter_attrs.get(index).map(Vec::as_slice).unwrap_or_default())
    }

    pub fn contains(
        &self,
        fact: Fact,
    ) -> bool {
        self.0.contains(&fact)
    }

    /// Whether `attributes` state `fact`:
    /// `Facts::of(attributes).contains(fact)` without the set made (the
    /// pin's `hasFnAttr`). Not for `Fact::Inline`, where `of` keeps only
    /// the strongest.
    pub fn states(
        attributes: &[Attribute],
        fact: Fact,
    ) -> bool {
        attributes.iter().filter_map(Fact::of_attribute).any(|one| one == fact)
    }

    pub fn iter(&self) -> impl Iterator<Item = Fact> + '_ {
        self.0.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every fact reads back from its own carrier, and no carrier states two.
    #[test]
    fn every_fact_round_trips_through_its_attribute() {
        for fact in Fact::examples() {
            match fact.attribute() {
                Some(attribute) => assert_eq!(Fact::of_attribute(&attribute), Some(fact), "{}", fact.key()),
                None if fact.is_metadata() => {}
                None => assert!(Fact::of_flags(fact.flags()).contains(&fact), "{} is a flag", fact.key()),
            }
            assert!(Fact::is_named(fact.key()));
            assert_eq!(
                Fact::from_wire(
                    fact.key(),
                    fact.wire_value().map(|one| one.0),
                    fact.wire_value().and_then(|one| one.1)
                ),
                Some(fact),
                "{} on the wire",
                fact.key()
            );
            assert!(!fact.kinds().is_empty(), "{} is of no subject", fact.key());
        }
    }

    /// A pass asks the fact, not the attribute's spelling.
    #[test]
    fn facts_are_read_from_attributes_and_others_are_ignored() {
        let attributes = vec![
            Attribute::Flag("noalias".into()),
            Attribute::Flag("builtin".into()),
            Attribute::Flag("noalias".into()),
        ];
        let facts = Facts::of(&attributes);
        assert!(facts.no_alias());
        assert_eq!(facts.iter().count(), 1);
        assert!(!Facts::of(&[Attribute::Flag("readonly".into())]).no_alias());
    }

    /// A routine that ends the program states `inaccessiblemem`, and a pass
    /// reads it back as that fact.
    #[test]
    fn an_inaccessible_effect_reads_back_from_its_attribute() {
        let fact = Fact::Memory(Effect::Inaccessible);
        let attribute = fact.attribute().expect("an attribute");
        assert_eq!(Fact::of_attribute(&attribute), Some(fact));
        assert_eq!(
            Fact::from_wire(fact.key(), fact.wire_value().map(|one| one.0), fact.wire_value().and_then(|one| one.1)),
            Some(fact)
        );
    }

    /// A range reaches LLVM half-open and at its integer's width, and comes
    /// back the bounds it was stated with; an empty one says nothing.
    #[test]
    fn a_range_is_its_attribute_at_the_width_of_what_it_bounds() {
        let ty = crate::types::Types::default().int(16);
        let bounds = |lo, hi| Fact::Range(Bounds { lo, hi });
        assert_eq!(bounds(0, 1).typed_attribute(ty, 16), Some(Attribute::Range { ty, lower: 0, upper: 2 }));
        assert_eq!(bounds(-1, 1).typed_attribute(ty, 16), Some(Attribute::Range { ty, lower: 0xffff, upper: 2 }));
        assert_eq!(Fact::of_range(0xffff, 2, 16, true), Some(bounds(-1, 1)));
        assert_eq!(Fact::of_range(0, 2, 16, false), Some(bounds(0, 1)));
        let attributes = [bounds(3, 9).typed_attribute(ty, 8).unwrap(), Attribute::Flag("noalias".into())];
        let facts = Facts::of_typed(&attributes, |_| Some(8), false);
        assert_eq!((facts.range(), facts.no_alias()), (Some(Bounds { lo: 3, hi: 9 }), true));
        assert_eq!(Fact::from_wire("range", Some(5), Some(2)), None, "lo above hi is no range");
    }

    /// A pass asks the fact, never the attribute's spelling: no source outside
    /// the fact table, the parser and printer, and the tests names one as a
    /// flag. Every `Attribute::Flag("noalias")` or `has(attrs, "nocapture")`
    /// left behind is a second way to state a fact.
    #[test]
    fn no_pass_reads_a_fact_by_the_name_of_its_attribute() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let keys: Vec<&str> = Fact::examples()
            .into_iter()
            .filter(|fact| matches!(fact.attribute(), Some(Attribute::Flag(_))))
            .map(|fact| fact.key())
            .collect();
        let mut found = Vec::new();
        let mut directories = vec![root];
        while let Some(directory) = directories.pop() {
            for entry in std::fs::read_dir(&directory).expect("a directory").flatten() {
                let path = entry.path();
                let name = path.file_name().and_then(|one| one.to_str()).unwrap_or_default().to_owned();
                if path.is_dir() {
                    if !matches!(name.as_str(), "target" | "tests" | "fixtures") {
                        directories.push(path);
                    }
                } else if name.ends_with(".rs")
                    && !name.contains("test")
                    && !matches!(
                        name.as_str(),
                        "facts.rs" | "parse.rs" | "print.rs" | "opcode.rs"
                    )
                {
                    let text = std::fs::read_to_string(&path).expect("source");
                    // Test modules sit at the end of a file.
                    let source = text.split("#[cfg(test)]").next().unwrap_or_default();
                    for (at, line) in source.lines().enumerate() {
                        let reads =
                            line.contains("Attribute::Flag(") || line.contains("has(") || line.contains("states(");
                        if reads && keys.iter().any(|key| line.contains(&format!("\"{key}\""))) {
                            found.push(format!("{}:{}: {}", path.display(), at + 1, line.trim()));
                        }
                    }
                }
            }
        }
        assert_eq!(found, Vec::<String>::new());
    }

    /// Each way to state inlining is its own attribute, reads back, and `Never`
    /// outranks.
    #[test]
    fn each_inlining_has_its_attribute() {
        for (how, name) in
            [(Inlining::Never, "noinline"), (Inlining::Hint, "inlinehint"), (Inlining::Always, "alwaysinline")]
        {
            assert_eq!(Fact::Inline(how).attribute(), Some(Attribute::Flag(name.into())));
            assert_eq!(Facts::of(&[Attribute::Flag(name.into())]).inline(), Some(how));
            assert_eq!(
                Fact::from_wire("inline", Fact::Inline(how).wire_value().map(|one| one.0), None),
                Some(Fact::Inline(how))
            );
        }
        assert!(Inlining::Never < Inlining::Hint && Inlining::Hint < Inlining::Always);
    }

    /// Two ways stated at once: the stronger wins in either order.
    /// `alwaysinline noinline` read as `Always`, so a routine the language
    /// said never to inline was copied.
    #[test]
    fn never_outranks_always_in_either_order() {
        let flags =
            |names: &[&str]| -> Vec<Attribute> { names.iter().map(|name| Attribute::Flag((*name).into())).collect() };
        for names in [["noinline", "alwaysinline"], ["alwaysinline", "noinline"]] {
            assert_eq!(Facts::of(&flags(&names)).inline(), Some(Inlining::Never), "{names:?}");
        }
        assert_eq!(Facts::of(&flags(&["inlinehint", "alwaysinline"])).inline(), Some(Inlining::Hint));
    }

    /// Each spelling of the unroll hint, and of an invariant load, reads back
    /// as its fact.
    #[test]
    fn a_loops_unroll_hint_is_read_from_its_metadata() {
        let text = |hint: &str| {
            format!(
                "define void @f(i16 %n) {{\nb0:\n  br label %b1\n\nb1:\n  %i = phi i16 [ 0, %b0 ], [ %j, %b1 ]\n  %j = add i16 %i, 1\n  %c = icmp ult i16 %j, %n\n  br i1 %c, label %b1, label %b2, !llvm.loop !0\n\nb2:\n  ret void\n}}\n\n!0 = distinct !{{!0, !1}}\n!1 = !{{{hint}}}\n"
            )
        };
        for (hint, copies) in [
            ("!\"llvm.loop.unroll.disable\"", 0),
            ("!\"llvm.loop.unroll.full\"", u32::MAX),
            ("!\"llvm.loop.unroll.count\", i32 6", 6),
        ] {
            let module = crate::parse::module(&text(hint)).expect("parses");
            let function = module.global(module.named("f").expect("@f")).function().expect("a function");
            let branch = function.terminator(function.layout()[1]).expect("a branch");
            assert_eq!(
                Facts::of_terminator(&module.context, &module.metadata, function, branch).unroll(),
                Some(copies),
                "{hint}"
            );
        }
        let module = crate::parse::module(&text("!\"llvm.loop.mustprogress\"")).expect("parses");
        let function = module.global(module.named("f").expect("@f")).function().expect("a function");
        let branch = function.terminator(function.layout()[1]).expect("a branch");
        assert_eq!(Facts::of_terminator(&module.context, &module.metadata, function, branch).unroll(), None);
    }

    /// A load says it reads what is written once, as `!invariant.load`; a plain
    /// one says nothing.
    #[test]
    fn a_loads_invariance_is_read_from_its_metadata() {
        let module = crate::parse::module("@g = global i16 0\n\ndefine i16 @f() {\nb0:\n  %a = load i16, ptr @g, !invariant.load !0\n  %b = load i16, ptr @g\n  %r = add i16 %a, %b\n  ret i16 %r\n}\n\n!0 = !{}\n").expect("parses");
        let function = module.global(module.named("f").expect("@f")).function().expect("a function");
        let loads: Vec<_> = function
            .walk()
            .map(|(_, inst)| inst)
            .filter(|&inst| matches!(
                function.instruction(inst).opcode,
                crate::opcode::Opcode::Load { .. }
            ))
            .collect();
        assert_eq!(
            loads.iter().map(|&inst| Facts::of_instruction(function, inst).invariant()).collect::<Vec<_>>(),
            [true, false]
        );
    }
}
