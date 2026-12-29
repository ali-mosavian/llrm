//! Instruction selection: one MIR function becomes LIR over virtual registers,
//! as LLVM's SelectionDAG makes MachineInstrs.
//!
//! # How it works
//! Selection chooses instructions and addressing. Two-address form, registers
//! and the frame's size are left to the machine phases. The rules that choose
//! are data, not code in this file: they are generated at build time and run by
//! `isel/matcher.rs`.
//!
//! ```mermaid
//! %%{init: {'theme':'base','themeVariables':{'fontFamily':'Segoe UI, Helvetica Neue, Arial, DejaVu Sans, sans-serif','fontSize':'15px','primaryColor':'#475569','primaryTextColor':'#ffffff','primaryBorderColor':'#334155','lineColor':'#64748b','secondaryColor':'#475569','tertiaryColor':'transparent','clusterBkg':'transparent','clusterBorder':'#64748b','edgeLabelBackground':'#334155','textColor':'#64748b','titleColor':'#64748b'},'flowchart':{'curve':'basis','nodeSpacing':38,'rankSpacing':52,'padding':16,'wrappingWidth':360,'htmlLabels':true,'useMaxWidth':true}}}%%
//! flowchart TB
//!   classDef mid fill:#475569,stroke:#334155,stroke-width:2px,color:#ffffff,rx:12px,ry:12px
//!   linkStyle default stroke:#64748b,stroke-width:2.2px
//!   s["<b>family.isel +</b><br/><small>target patterns.isel +<br/>x86.instr</small>"]:::mid
//!   c["<b>Compiled: automaton states,</b><br/><small>holds, cost, emit<br/>(one per target)</small>"]:::mid
//!   m["<b>MIR function</b>"]:::mid
//!   bd["<b>Selector::body: frame</b><br/><small>objects, edges,<br/>entry instructions</small>"]:::mid
//!   bl["<b>blocks of LIR, phis,</b><br/><small>terminators</small>"]:::mid
//!   l["<b>LirBody</b>"]:::mid
//!   s -->|"llrm-iselgen"| c
//!   m -->|"selected_with: analyses,<br/>convention, parameters"| bd
//!   bd -->|"each instruction, in reverse<br/>postorder: features, automaton,<br/>candidates, holds/cost, emit"| bl
//!   bl -->|"unread halves dropped,<br/>combined, widen,<br/>landing-pad root"| l
//! ```
//!
//! *Instruction selection: build time (build.rs, top), run time per function
//! (bottom)*
//!
//! ## Rules from generated definitions
//! A target's `patterns.isel` is spliced into the x86 family's file, and
//! `llrm-iselgen` checks every `emit` against the forms in `x86.instr`. Each
//! pattern has one `match` line (opcode, result type, operand kinds and types,
//! nested defining instructions), optional `when` predicates, `let` operand
//! constructors, and a body: `emit` a form, `call` a hook written by hand
//! (`hook_` in `matcher.rs`), `chain` an operation on a wide integer as its
//! halves, `refuse` or `nothing`. `group` members with a `cost` compete; a
//! pattern with `cover` takes over a nested instruction. The generator turns
//! the `match` lines into a decision automaton, as TableGen merges common
//! prefixes, and the rest into `holds`, `cost` and `emit` functions.
//!
//! ## Matching
//! For an instruction the matcher computes its features (opcode, result type,
//! and each operand's kind and type, up to three operands; a constant first
//! operand of a commutative opcode is swapped second) and walks the automaton
//! to a leaf: the patterns still standing, in file order. The first whose
//! `when` predicates hold is chosen; if it is in a group, the cheapest holding
//! member of the group is. Its `emit` appends LIR. A shape no pattern takes is
//! refused, by the opcode's name.
//!
//! ```mermaid
//! %%{init: {'theme':'base','themeVariables':{'fontFamily':'Segoe UI, Helvetica Neue, Arial, DejaVu Sans, sans-serif','fontSize':'15px','primaryColor':'#475569','primaryTextColor':'#ffffff','primaryBorderColor':'#334155','lineColor':'#64748b','secondaryColor':'#475569','tertiaryColor':'transparent','clusterBkg':'transparent','clusterBorder':'#64748b','edgeLabelBackground':'#334155','textColor':'#64748b','titleColor':'#64748b'},'flowchart':{'curve':'basis','nodeSpacing':38,'rankSpacing':52,'padding':16,'wrappingWidth':360,'htmlLabels':true,'useMaxWidth':true}}}%%
//! flowchart TB
//!   classDef mid fill:#475569,stroke:#334155,stroke-width:2px,color:#ffffff,rx:12px,ry:12px
//!   linkStyle default stroke:#64748b,stroke-width:2.2px
//!   i["<b>add i16 %a, 7</b>"]:::mid
//!   f["<b>features</b><br/><small>[add, i16, value, i16, int,<br/>i16, none, none ...]</small>"]:::mid
//!   l["<b>leaf</b><br/><small>[selected_elsewhere,<br/>arithmetic_promoted,<br/>arithmetic]</small>"]:::mid
//!   e["<b>arithmetic</b><br/><small>emit add result #lt;- x, y<br/>x = held(a), y = source(7)</small>"]:::mid
//!   i --> f
//!   f -->|"automaton: opcode? -#gt;<br/>type? -#gt; operand kinds? ..."| l
//!   l -->|"holds(): first that holds<br/>(when promoted may fail)"| e
//! ```
//!
//! *Selecting add i16 %a, 7*
//!
//! Decisions that need more than the instruction are made first, per
//! instruction, before any is emitted: a comparison read only by its block's
//! branch stays flags (`fuse`); a dword load read only through `trunc` is two
//! word loads (`narrowed`); a quotient and a remainder of the same operands are
//! one division (`pair`); the first covering pattern that holds marks what it
//! covers (`covered_by_pattern`), and that instruction is then selected by the
//! cover alone.
//!
//! ## What the hooks cover
//! What is not pattern-shaped is in this file: calls (the convention decides
//! what is pushed, passed in registers and popped, `called`), `memcpy` and
//! `memset` (by pieces or `rep`), float conversions and compares, far pointers
//! as an offset and a selector (`fars`), address arithmetic folded into memory
//! operands (`indexed`), `switch`, and branch conditions merged into one chain.
//! Allocas get frame cells (`alloca_groups`, `Selected::extents`); a parameter
//! arrives in a cell or in registers, delivered by an entry instruction.
//!
//! ## Wide integers
//! An integer wider than the target's native one is two halves, low first
//! (`wide.rs`, `expand.rs`): `chain` patterns for add, sub and the bit
//! operations, hooks for the rest. A value's sign bits can show that a product
//! or quotient of 32-bit values needs one instruction.
//!
//! ```text
//!  add i64 %a, %b  (32-bit target)
//!    add  lo <- a.lo, b.lo
//!    adc  hi <- a.hi, b.hi        takes the carry of the half below
//! ```
//!
//! ## After the instructions
//! Wide halves nothing reads are dropped. `combined` then makes the selections
//! that need neighbours; `widen` marks exact address sums and makes a word
//! value used as a dword address component a dword one
//! (`addressforms::promote`); if the function has a landing pad, `rooted` adds
//! a root block that reaches it. Block frequencies and branch odds are set from
//! the MIR's.
//!
//! # Example
//! Before, the loop of `Acc.run` inlined into `main` (the MIR `-O2` leaves):
//!
//! ```mir
//! 2:
//!   %lsr.iv1 = phi i16 [ -7, %b1 ], [ %lsr.iv.next, %2 ]
//!   %3 = load i16, ptr addrspace(5) %1
//!   %4 = add i16 %3, 3
//!   store i16 %4, ptr addrspace(5) %1
//!   %lsr.iv.next = add i16 %lsr.iv1, 1
//!   %5 = icmp ne i16 %lsr.iv.next, 0
//!   br i1 %5, label %2, label %6
//! ```
//!
//! After, the block as the first machine phase receives it:
//!
//! ```lir
//!     block 0x0004
//!       v5 := phi 0x0000:v1 0x0004:v4
//!       ; ...
//!       0x0007  [[abs+0x0] v2@unplaced] := add [[abs+0x0] v2@unplaced], 0x3  ; inserted
//!       0x0008  v4 := add v5, 0x1  ; inserted
//!       0x000a  cmp v4, 0x0  ; inserted
//!       0x000a  jne   ; inserted
//! ```
//!
//! The load, add and store of one cell are one `add` on memory, and the
//! compare and branch are `cmp` and `jne`; registers are still virtual.
//!
//! From `ISEL_DUMP=1` of a nib program (a struct method with a `while` loop,
//! called from `main`) at `-m16 -O2`, stage `FarIndirectCalls`.
//!
//! # Runs
//! First of the staged phases in `assemble::staged`, once per function and
//! again at -Omax where a callee's known register effects were used (the second
//! run selects without them and the cheaper is kept). Its output is the input
//! of `framefree` and `frame::of`.
//!
//! # Needs
//! `llrm_analysis` (CFG shape, memory, constants, ranges) for what the
//! patterns' predicates ask; [`crate::backend::calleefacts`] for the registers
//! a callee writes; the target's [`crate::backend::isel::Compiled`].
//!
//! # See also
//! `docs/machine/targets.md`; LLVM `SelectionDAGISel`.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use llrm_analysis::aa::MemoryLocation;
use llrm_analysis::cfg;
use llrm_analysis::memory::Unit;
use llrm_analysis::scev::analysis::ScevSession;
use llrm_lir::registers::RegId;
use llrm_lir::registers::Regs;
use llrm_mir::datalayout::DataLayout;
use llrm_mir::dense::IdSet;
use llrm_mir::intrinsics::{FloatFunction, Intrinsic};
use llrm_mir::module::{BlockId, Function, GlobalValue, InstId, Operand, ValueDef, ValueId};
use llrm_mir::types::Types;
use llrm_mir::{
    BinaryOp, CastOp, ConstantKind, FloatKind, FloatPredicate, GlobalId, IntPredicate, Module, Opcode, Type, TypeId,
};

use crate::backend::assemble::Abi;
use crate::backend::calleefacts::CalleeFacts;
use crate::backend::callregs::{call_clobbered_high_keeping, call_clobbers};
use crate::backend::constpool::{self, Pool};
use crate::backend::cpu::Profile;
use crate::backend::peep;
use crate::backend::target::Segments;
use crate::backend::valuefacts::{self, Span, ValueFacts};
use crate::backend::{addressforms, division};
use crate::model::ir::{self, Addr, AddressRef, Held, Imm, Loc, Mem, Operation, Reg, Semantics, Space};
use crate::model::lir::SrcLoc;
use crate::model::lir::{
    Block, BlockOdds, DebugNote, DebugPlace, DebugTags, DebugVariable, Insn, LirBlock, LirBody, NoteArg, NoteExpr,
    NoteValue, Phi,
};
use crate::model::passes::AddressForm;
use crate::support::hash::IndexMap;

mod combined;
/// The abstract values an operand list names, `ir.values` deciding.
fn _named_values(where_: &[Loc]) -> Vec<u32> {
    let mut out = Vec::with_capacity(where_.iter().map(|operand| ir::values(operand).len()).sum());
    out.extend(where_.iter().flat_map(|operand| ir::values(operand).into_iter().map(|one| one.value)));
    out
}

/// The values an instruction writes: a destination that *is* a value.
pub fn _written(dests: &[Loc]) -> Vec<u32> {
    dests
        .iter()
        .filter_map(|one| match one {
            Loc::Held(one) => Some(one.value),
            _ => None,
        })
        .collect()
}

/// The values an instruction reads: its sources, and the addresses its
/// destinations are reached by. Sized for what it holds: a list grown a push
/// at a time was reallocated twice (107,000 growths in memory_expansion).
pub fn _read(what: &ir::Semantics) -> Vec<u32> {
    let addressed = || what.dests.iter().filter(|where_| !matches!(where_, Loc::Held(_)));
    let count: usize = what.sources.iter().chain(addressed()).map(|operand| ir::values(operand).len()).sum();
    let mut out = Vec::with_capacity(count);
    out.extend(
        what.sources.iter().chain(addressed()).flat_map(|operand| ir::values(operand).into_iter().map(|one| one.value)),
    );
    out
}

mod matcher;

/// What a target's generated selector is written against: the selector it
/// drives, the match it is asked about, the automaton's state, and what it
/// emits.
pub mod api {
    pub use std::sync::Arc;

    pub use super::matcher::{Compiled, Match, OPERANDS, State};
    pub use super::{Selector, Unselected, refuse};
    pub use crate::model::ir::Operation;
    pub use crate::model::lir::Insn;
}
mod unwind;

pub use matcher::Compiled;
/// Each loop of `shape` with a trip count `induction` proves, or else
/// ScalarEvolution does (`getSmallConstantTripCount`), as (the LIR address of
/// its header, the trips): what the executed-work estimate scales the loop by.
/// `header_at` names the LIR block a MIR block became.
pub fn proven_trips(
    unit: &Unit,
    shape: &llrm_analysis::cfg::Shape,
    facts: &IndexMap<llrm_mir::module::ValueId, llrm_analysis::consts::Known>,
    header_at: impl Fn(BlockId) -> Option<i64>,
) -> Vec<(i64, i64)> {
    // The body's assumptions are found once, as LLVM's `AssumptionCache`, not
    // for every loop's proof.
    let assumed = llrm_analysis::assumptions::Assumptions::of(unit);
    let unit = &(*unit).with_assumptions(&assumed);
    let mut session = ScevSession::within(unit.context, unit.globals, unit.metadata, unit.function);
    let mut counts: Vec<(i64, i64)> = shape
        .loops
        .iter()
        .filter_map(|one| {
            let header = header_at(cfg::block(one.header))?;
            let count = match llrm_analysis::induction::trip_count(unit, one, facts) {
                Some(count) => i64::try_from(count).expect("a trip count fits an int64"),
                None => llrm_transforms::profit::scev_trips(&mut session, unit, one)?,
            };
            Some((header, count))
        })
        .collect();
    counts.sort();
    counts
}

#[cfg(test)]
pub(crate) use matcher::OPCODE_SCANS;
pub(crate) use matcher::reads_invariant_memory;
#[cfg(feature = "fixtures")]
pub use matcher::selector;
#[cfg(test)]
pub(crate) use matcher::{HOOKED, m16};
mod expand;
mod huge;
mod wide;

/// Where one parameter arrives: a cell in the frame, by its displacement from
/// BP, or the registers its convention passes it in (an i64's low half first).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Parameter {
    Cell(i64),
    /// A `byval` aggregate: its bytes are the stack's from here up, and the
    /// parameter is their address.
    Bytes(i64),
    Registers(Vec<RegId>),
}

/// Where a function's parameters arrive and its result leaves, as its
/// calling convention and address space say: LLVM's CC_X86 for ia16.
#[derive(Clone, Debug)]
pub struct Convention {
    pub parameters: Vec<Parameter>,
    /// The registers a result leaves in, low part first.
    pub returns: Vec<RegId>,
    /// The vector register a `float`, `double` or 128-bit vector result leaves
    /// in, where the convention has one (SysV: `xmm0`); else a float is st(0).
    pub float_result: Option<RegId>,
    /// The bytes the function pops as it returns.
    pub popped: i64,
    /// The registers its prologue may save: the convention's, but those its
    /// parameters arrive in.
    pub saved: Vec<(RegId, RegId)>,
    /// Where the first stack argument the function does not name lies, by its
    /// displacement from the frame register.
    pub stack_arguments: i64,
    /// Where its first stack argument lies before any hidden pointer
    /// (`Target::first_argument_offset`): a far function's is past the longer
    /// return address.
    pub first: i64,
}

/// A variadic function's `va_list` under `sysv-amd64`: what `va_start` writes.
#[derive(Clone, Copy, Debug)]
struct VaList {
    /// The frame displacement of the register save area, one quadword for each
    /// argument register.
    save: i64,
    /// The offset in the area of the first unnamed integer register.
    gp_offset: i64,
    /// The offset past the integer registers, where the vector registers' part
    /// begins.
    fp_offset: i64,
    /// The frame displacement of the first unnamed stack argument.
    overflow: i64,
}

/// How a calling convention pushes arguments and who pops them. C pushes
/// right to left and its caller pops; BASIC pushes left to right and pops
/// its own.

/// A branch's condition taken apart: a compare, or an `and` (`conjunction`) or
/// `or` of two such, as FindMergedConditions walks one.
#[derive(Clone)]
enum Merge {
    /// An integer compare.
    Leaf(InstId),
    Node {
        conjunction: bool,
        /// The `and`, `or` or `select` that joins the two.
        join: InstId,
        left: Box<Merge>,
        right: Box<Merge>,
    },
}

impl Merge {
    /// The instructions the tree's blocks stand for, to leave out of the one
    /// block they were in.
    fn consumed(
        &self,
        out: &mut impl Extend<InstId>,
    ) {
        match self {
            Merge::Leaf(compare) => out.extend([*compare]),
            Merge::Node { join, left, right, .. } => {
                out.extend([*join]);
                left.consumed(out);
                right.consumed(out);
            }
        }
    }
}

struct Passing {
    in_order: bool,
    pops: bool,
    /// The description's entry, where the convention passes arguments in
    /// registers.
    registers: Option<&'static llrm_target::calling::Convention>,
    /// The description's entry, where the convention keeps the stack for every
    /// argument but those marked `inreg`.
    inreg: Option<&'static llrm_target::calling::Convention>,
}

/// The entry of the target's `calling.toml` that `convention` is: `ccc` is the
/// C one, a name MIR gives is the entry that states it by `cc`, and a variadic
/// call takes the one its entry names.
fn entry(
    arch: &dyn llrm_target::Target,
    convention: u32,
    variadic: bool,
) -> Option<&'static llrm_target::calling::Convention> {
    let calling = arch.calling();
    let found = calling.by_number(convention)?;
    match found.variadic.as_deref().filter(|_| variadic) {
        Some(name) => calling.named(name),
        None => Some(found),
    }
}

/// The register a float result named `name` leaves in where it is a vector
/// register; `None`: the x87 stack top.
pub fn vector_float_result(
    arch: &dyn llrm_target::Target,
    name: &str,
) -> Option<RegId> {
    let register = arch.register_named(name);
    llrm_lir::registers::Regs(arch.registers()).in_class(register, llrm_lir::registers::class::XMM).then_some(register)
}

/// What a value is to a calling convention, whether it is a source type or the
/// operand of a routine the legalizer calls.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScalarKind {
    Integer,
    Pointer,
    /// A `float` or `double`: the vector registers carry it where the
    /// convention has them.
    Float,
    /// An x87 extended real: in memory as an argument, in `st(0)` as a result,
    /// whatever vector registers the convention has.
    Extended,
    Vector,
    Other,
}

/// What a `bytes`-wide value of `kind` is to a convention's registers; `memory`
/// is its `llrm-argument` class, `soft_float` makes a float the integer of its
/// width.
pub fn scalar_argument(
    kind: ScalarKind,
    bytes: u32,
    memory: bool,
    soft_float: bool,
) -> llrm_mir::target::Argument {
    let soft = soft_float && kind == ScalarKind::Float;
    llrm_mir::target::Argument {
        bytes: i64::from(bytes),
        integer: soft || kind == ScalarKind::Integer,
        pointer: kind == ScalarKind::Pointer,
        floating: !soft && kind == ScalarKind::Float,
        vector: kind == ScalarKind::Vector,
        memory,
    }
}

/// Where `arguments` go under `entry`, the slots as the target's: the one
/// placement of a source call, a callee's parameters and a routine the
/// legalizer calls. `reserved` registers are taken (a struct result's hidden
/// pointer).
pub fn place_arguments(
    arch: &dyn llrm_target::Target,
    entry: &llrm_target::calling::Convention,
    arguments: &[llrm_mir::target::Argument],
    reserved: &[&str],
) -> llrm_target::calling::Placement {
    let slot = arch.stack_slot_bytes();
    let kinds: Vec<_> = arguments.iter().map(|&argument| entry.kind(argument, slot)).collect();
    entry.place_reserving(&kinds, reserved)
}

/// The vector register a result of `kind` leaves in, where the convention has
/// one and the kind travels in it; `None`: the x87 stack top (or no float
/// result at all, which `entry.float_result_register()` says).
pub fn result_vector_register(
    arch: &dyn llrm_target::Target,
    entry: &llrm_target::calling::Convention,
    kind: ScalarKind,
) -> Option<RegId> {
    matches!(kind, ScalarKind::Float | ScalarKind::Vector)
        .then(|| entry.float_result_register())
        .flatten()
        .and_then(|name| vector_float_result(arch, name))
}

fn passing(
    arch: &dyn llrm_target::Target,
    convention: u32,
    variadic: bool,
) -> Result<Passing, Unselected> {
    use llrm_target::calling::{Cleanup, Order};
    match convention {
        llrm_mir::opcode::BASIC => Ok(Passing { in_order: true, pops: true, registers: None, inreg: None }),
        // Its parameters are the registers its frame saved; iret pops the rest.
        llrm_mir::opcode::X86_INTR => Ok(Passing { in_order: false, pops: false, registers: None, inreg: None }),
        // The compiler's own, for a function it sees every caller of: the
        // target's order, the callee pops.
        _ => {
            let Some(found) = entry(arch, convention, variadic) else {
                return refuse(format!("calling convention {convention}"));
            };
            // `fastcc` is C's callee-pop twin unless the description states a
            // `fastcc` of its own, or says C has no such twin (x86-64).
            let twin = convention == llrm_mir::opcode::FAST
                && found.cc.as_deref() != Some("fast")
                && arch.calling().callee_pop(0) == Some(llrm_mir::opcode::FAST);
            let pops = twin || found.cleanup == Cleanup::Callee;
            Ok(Passing {
                in_order: found.order == Order::LeftToRight,
                pops,
                registers: Some(found).filter(|found| !found.argument_registers.is_empty()),
                inreg: Some(found).filter(|found| !found.inreg_registers.is_empty()),
            })
        }
    }
}

/// The bytes an argument of `width` takes on the stack: a byte is pushed
/// as a slot.
fn slot(
    arch: &dyn llrm_target::Target,
    width: u32,
) -> i64 {
    let unit = arch.stack_slot_bytes();
    // A whole number of stack slots: a long double is 12 bytes at m32.
    (i64::from(width) + unit - 1) / unit * unit
}

/// Whether a function's code is far: in addrspace(1), entered by a far call.
pub fn far(global: &GlobalValue) -> Result<bool, Unselected> {
    match global.address_space {
        0 => Ok(false),
        1 => Ok(true),
        other => refuse(format!("code in address space {other}")),
    }
}

/// A word of inline code that names a symbol: the byte it is at, how
/// (`offset`, `segment`, `reloff`), the global by its place in the module's
/// names, and the displacement from it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InlineSymbol {
    pub at: usize,
    pub kind: String,
    pub global: (Space, i64),
    pub addend: i64,
}

/// What a call calls: a named routine, far or near, the code a pointer
/// addresses, or inline code laid down in its place.
enum Callee {
    Direct(String, bool),
    Indirect(Loc),
    Inline(String, Vec<u8>),
}

/// The type a parameter or argument is passed by value in memory (`byval`): its
/// bytes are the stack's, rounded to a slot.
fn byval_type(attributes: &[llrm_mir::Attribute]) -> Option<TypeId> {
    attributes
        .iter()
        .find_map(
            |one| match one {
                llrm_mir::Attribute::Type(name, ty) if name == "byval" => Some(*ty),
                _ => None,
            },
        )
}

/// The bytes of a `byval` argument on the stack: its type's size, up to a whole
/// slot.
fn byval_bytes(
    module: &Module,
    layout: &DataLayout,
    arch: &dyn llrm_target::Target,
    ty: TypeId,
) -> Result<u32, Unselected> {
    let slot = arch.stack_slot_bytes() as u32;
    Ok((layout.alloc_size(&module.context.types, ty) as u32).next_multiple_of(slot))
}

/// An argument's `llrm-argument` class: `byval` is memory.
fn class_of(attributes: &[llrm_mir::Attribute]) -> Option<&str> {
    byval_type(attributes).map(|_| llrm_mir::opcode::MEMORY).or_else(|| llrm_mir::opcode::argument_class(attributes))
}

/// Refuses an argument passed in the frame's own bytes: its slot would be
/// addressable, which `sealed_arguments` denies, and the bytes are not what
/// a push of the pointer passes.
fn in_the_frame(attributes: &[Vec<llrm_mir::Attribute>]) -> Result<(), Unselected> {
    for attribute in attributes.iter().flatten() {
        if let llrm_mir::Attribute::Type(name, _) = attribute {
            if matches!(name.as_str(), "inalloca" | "byref") {
                return refuse(format!("a {name} argument"));
            }
        }
    }
    Ok(())
}

/// `function`'s convention: the return address, BP, then its arguments,
/// the last pushed nearest.
pub fn convention(
    module: &Module,
    layout: &DataLayout,
    global: GlobalId,
    arch: &dyn llrm_target::Target,
) -> Result<Convention, Unselected> {
    let global = module.global(global);
    let Some(function) = global.function() else { return refuse("a variable has no convention") };
    let interrupt = function.calling_convention == llrm_mir::opcode::X86_INTR;
    if interrupt && arch.calling().interrupt().is_none() {
        return refuse("an interrupt handler: the target has no interrupt calling convention");
    }
    let first = match () {
        _ if interrupt => crate::backend::masm::interrupt_parameters(&crate::backend::masm::Interrupt::of(
            arch,
            crate::model::ir::Addr::new(crate::model::ir::Space::Group, 0),
        )),
        _ => arch.first_argument_offset(far(global)?),
    };
    let param_types: Vec<TypeId> = function.parameters().iter().map(|&one| function.value(one).ty).collect();
    let (result, _, variadic) = module.signature(function.ty);
    convention_for_abi(
        module,
        layout,
        arch,
        first,
        function.calling_convention,
        result,
        variadic,
        &param_types,
        &function.parameter_attrs,
        soft_float(&function.attrs),
    )
}

/// The convention of a function type's `types`, which is `function`'s
/// parameters or, for a call, its arguments': where each arrives, where the
/// result leaves, and what is popped. `first` is the displacement of the
/// first stack argument.
pub fn convention_for(
    module: &Module,
    layout: &DataLayout,
    arch: &dyn llrm_target::Target,
    first: i64,
    calling_convention: u32,
    result: TypeId,
    variadic: bool,
    param_types: &[TypeId],
    parameter_attrs: &[Vec<llrm_mir::Attribute>],
) -> Result<Convention, Unselected> {
    convention_for_abi(
        module,
        layout,
        arch,
        first,
        calling_convention,
        result,
        variadic,
        param_types,
        parameter_attrs,
        false,
    )
}

/// Whether `attrs` ask for no FPU: clang's `-mno-80387` states `-x87` among
/// the target features (`X86Subtarget::hasX87`), and `"use-soft-float"="true"`
/// or `+soft-float` is the generic spelling. The floats of such a function
/// travel as the integers of their width.
pub fn soft_float(attrs: &[llrm_mir::Attribute]) -> bool {
    attrs
        .iter()
        .any(
            |one| match one {
                llrm_mir::Attribute::Str(key, Some(value)) if key == "use-soft-float" => value == "true",
                llrm_mir::Attribute::Str(key, Some(value)) if key == "target-features" => {
                    value.split(',').any(|feature| feature == "-x87" || feature == "+soft-float")
                }
                _ => false,
            },
        )
}

/// `convention_for`, where `soft_float` makes a `float` or `double` an integer
/// of its width for the registers and the result.
pub fn convention_for_abi(
    module: &Module,
    layout: &DataLayout,
    arch: &dyn llrm_target::Target,
    first: i64,
    calling_convention: u32,
    result: TypeId,
    variadic: bool,
    param_types: &[TypeId],
    parameter_attrs: &[Vec<llrm_mir::Attribute>],
    soft_float: bool,
) -> Result<Convention, Unselected> {
    in_the_frame(parameter_attrs)?;
    let interrupt = calling_convention == llrm_mir::opcode::X86_INTR;
    let Passing { in_order, pops, registers, inreg } = passing(arch, calling_convention, variadic)?;
    let types = &module.context.types;
    // A 128-bit vector is a vector register's value where the convention has
    // vector argument registers (SysV x86-64); anywhere else it is refused.
    let vector_registers =
        registers.is_some_and(|entry| !entry.positional && !entry.float_argument_registers.is_empty());
    let size_in_registers = |ty: TypeId| {
        if vector_registers && is_register_vector(module, layout, ty) { Ok(16) } else { size_of(module, layout, ty) }
    };
    let sizes = param_types
        .iter()
        .enumerate()
        .map(|(index, &ty)| match byval_type(parameter_attrs.get(index).map_or(&[], Vec::as_slice)) {
            Some(ty) => byval_bytes(module, layout, arch, ty),
            None => size_in_registers(ty),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut widths = sizes.iter().map(|&width| slot(arch, width)).collect::<Vec<_>>();
    // The last pushed is nearest: C's first argument, BASIC's last.
    if in_order {
        widths.reverse();
    }
    if interrupt && widths.iter().any(|&one| one != 2) {
        return refuse("an interrupt handler's parameter that is not a register");
    }
    // Row W64-1 (owner x86-m64, exit 2026-11-14): Win64's by-value structs and
    // vectors are passed by the ABI's own rules (a pointer to a caller copy,
    // XMM0, ...), not probed: refused, not guessed. A 128-bit integer is two
    // i64 words (CC_X86_Win64_C has no rule for it): refused only where the
    // pair would straddle the fourth register, which the pin splits between
    // R9 and the stack. Row W64-2 (owner object-refactor, exit when vectors
    // open): clang hands `__int128` over as `ptr align 16` arguments and a
    // `<2 x i64>` result in XMM0, which the vector refusal below still stops.
    if registers.is_some_and(|entry| entry.positional) {
        let wide = |ty: TypeId| matches!(types.get(ty), Type::Int(128));
        let unprobed = |ty: TypeId| match types.get(ty) {
            Type::Int(bits) => *bits > 128,
            Type::Vector { .. } => true,
            _ => false,
        };
        let shape = |index: usize| byval_type(parameter_attrs.get(index).map_or(&[], Vec::as_slice)).is_some();
        if param_types.iter().enumerate().any(|(index, &ty)| unprobed(ty) || shape(index)) || unprobed(result) {
            return refuse("a Win64 by-value struct, vector or integer wider than 128 bits (row W64-1)");
        }
        let registers_len = registers.map_or(0, |entry| entry.argument_registers.len());
        let mut position = usize::from(param_types.iter().enumerate().any(|(index, _)| {
            class_of(parameter_attrs.get(index).map_or(&[], Vec::as_slice)) == Some(llrm_mir::opcode::RESULT_POINTER)
        }));
        for (index, &ty) in param_types.iter().enumerate() {
            if class_of(parameter_attrs.get(index).map_or(&[], Vec::as_slice)) == Some(llrm_mir::opcode::RESULT_POINTER)
            {
                continue;
            }
            if wide(ty) {
                if position + 1 == registers_len {
                    return refuse("a Win64 128-bit integer split between R9 and the stack (row W64-1)");
                }
                position += 2;
            } else {
                position += 1;
            }
        }
    }
    let mut parameters = Vec::new();
    let mut cursor = first;
    if let Some(entry) = registers {
        let classes: Vec<Option<&str>> = (0..param_types.len())
            .map(|index| class_of(parameter_attrs.get(index).map_or(&[], Vec::as_slice)))
            .collect();
        let arguments: Vec<_> = param_types
            .iter()
            .zip(&sizes)
            .zip(&classes)
            .filter(|(_, class)| **class != Some(llrm_mir::opcode::RESULT_POINTER))
            .map(|((&ty, &size), class)| argument_of(types, ty, size, *class, soft_float))
            .collect();
        // A struct result's address held in a register is not one of the
        // arguments, but takes that register.
        let hidden_register: Vec<&str> = if classes.contains(&Some(llrm_mir::opcode::RESULT_POINTER)) {
            entry.aggregate.as_ref().and_then(|one| one.pointer_register.as_deref()).into_iter().collect()
        } else {
            Vec::new()
        };
        let placed = place_arguments(arch, entry, &arguments, &hidden_register);
        let mut places = placed.places.iter();
        let mut used = placed.used.clone();
        // A struct result's address the convention does not hold in a register
        // is pushed after every argument: the stack's first.
        let hidden = if classes.contains(&Some(llrm_mir::opcode::RESULT_POINTER))
            && entry.aggregate.as_ref().is_some_and(|one| one.pointer_register.is_none())
        {
            hidden_bytes(arch, entry)
        } else {
            0
        };
        for class in &classes {
            if *class == Some(llrm_mir::opcode::RESULT_POINTER) {
                let Some(register) = entry.aggregate.as_ref().and_then(|one| one.pointer_register.as_deref()) else {
                    parameters.push(Parameter::Cell(first));
                    continue;
                };
                used.push(register.to_owned());
                parameters.push(Parameter::Registers(vec![arch.register_named(register)]));
                continue;
            }
            parameters.push(match places.next().expect("a place for each parameter") {
                llrm_target::calling::Place::Registers(names) => {
                    Parameter::Registers(names.iter().map(|name| arch.register_named(name)).collect())
                }
                llrm_target::calling::Place::Stack(offset) => Parameter::Cell(first + hidden + offset),
            });
        }
        cursor = first + hidden + placed.stack_bytes;
    } else if let Some(entry) = inreg.filter(|_| !variadic && !in_order) {
        // `CC_X86_32_C`: an `inreg` integer or pointer takes the next of the
        // registers while one is free (an i64 is two i32 parts, both in
        // registers or, here, both on the stack); the rest is on the stack.
        let mut free = entry.inreg_registers.iter();
        for (index, &ty) in param_types.iter().enumerate() {
            let attrs = parameter_attrs.get(index).map_or(&[][..], Vec::as_slice);
            let class = class_of(attrs);
            let marked = marked_inreg(attrs);
            let wanted = if marked {
                let argument = argument_of(types, ty, sizes[index], class, soft_float);
                (!argument.memory && !argument.floating && (argument.integer || argument.pointer))
                    .then(|| (argument.bytes as usize).div_ceil(arch.stack_slot_bytes() as usize))
            } else {
                None
            };
            let taken: Option<Vec<String>> = wanted
                .filter(|parts| (1..=2).contains(parts))
                .and_then(
                    |parts| {
                        let rest = free.clone();
                        (rest.len() >= parts).then(|| free.by_ref().take(parts).cloned().collect())
                    },
                );
            match taken {
                Some(names) => {
                    parameters.push(Parameter::Registers(names.iter().map(|name| arch.register_named(name)).collect()))
                }
                None => {
                    parameters.push(Parameter::Cell(cursor));
                    cursor += widths[index];
                }
            }
        }
    } else {
        for width in widths {
            parameters.push(Parameter::Cell(cursor));
            cursor += width;
        }
        if in_order {
            parameters.reverse();
        }
    }
    if interrupt {
        // Each parameter is the low word of the frame slot the description
        // names.
        if let Some(handler) = arch.calling().interrupt().filter(|one| !one.interrupt_parameters.is_empty()) {
            if parameters.len() > handler.interrupt_parameters.len() {
                return refuse("an interrupt handler with more parameters than the description names");
            }
            for (parameter, name) in parameters.iter_mut().zip(&handler.interrupt_parameters) {
                let mut at = 0;
                let mut found = false;
                for (slot, bytes) in &handler.interrupt_frame {
                    if slot == name {
                        found = true;
                        break;
                    }
                    at += bytes;
                }
                if !found {
                    return refuse(format!("an interrupt parameter {name} that the frame does not hold"));
                }
                *parameter = Parameter::Cell(first + at);
            }
        }
    }
    for (index, parameter) in parameters.iter_mut().enumerate() {
        if let (Parameter::Cell(disp), Some(_)) =
            (&*parameter, byval_type(parameter_attrs.get(index).map_or(&[], Vec::as_slice)))
        {
            *parameter = Parameter::Bytes(*disp);
        }
    }
    if interrupt && !types.is_void(result) {
        return refuse("an interrupt handler that returns a value");
    }
    // A float leaves in st(0), which no register names.
    let described = entry(arch, calling_convention, variadic);
    let answer = lone_float(types, result);
    // A convention with address registers names one for a pointer result
    // (m68k's `a0`, class `address`); `pointer` is the width-keyed x86 entry,
    // which a far pointer's two words outgrow.
    let pointer_result = described
        .filter(|_| matches!(types.get(answer), Type::Pointer(_)))
        .and_then(|one| one.results.get("address"))
        .map(|names| names.iter().map(|name| arch.register_named(name)).collect::<Vec<_>>());
    let vector_result = vector_registers && is_register_vector(module, layout, result);
    let returns =
        if types.is_void(result) || vector_result || (!soft_float && matches!(types.get(answer), Type::Float(_))) {
            Vec::new()
        } else if let Some(registers) = pointer_result {
            registers
        } else {
            results(arch, described, size_of(module, layout, result)?)
        };
    // A struct result's address, a stack argument the callee pops though the
    // caller removes the rest.
    let result_slot = described.is_some_and(|one| {
        hidden_slot_popped_by_callee(
            one,
            variadic,
            (0..param_types.len()).map(|index| parameter_attrs.get(index).map_or(&[][..], Vec::as_slice)),
        )
    });
    let popped = if pops {
        cursor - first
    } else if result_slot {
        arch.stack_slot_bytes()
    } else {
        0
    };
    let saved = saved(arch, described, &parameters, &returns);
    let float_result = described.and_then(|one| {
        let kind = match types.get(answer) {
            Type::Float(llrm_mir::types::FloatKind::Float | llrm_mir::types::FloatKind::Double) => ScalarKind::Float,
            _ if vector_result => ScalarKind::Vector,
            _ => ScalarKind::Other,
        };
        result_vector_register(arch, one, kind)
    });
    Ok(Convention { parameters, returns, float_result, popped, saved, stack_arguments: cursor, first })
}

/// What a result is answered as: a struct of one float is that float
/// (`ComputeValueVTs` gives it one leaf, which leaves where a lone float does).
fn lone_float(
    types: &llrm_mir::types::Types,
    ty: TypeId,
) -> TypeId {
    match (types.get(ty), types.fields(ty)) {
        (Type::Struct { .. } | Type::Named(_), Some([only])) if matches!(types.get(*only), Type::Float(_)) => *only,
        _ => ty,
    }
}

/// The stack bytes the address of a struct result takes where `entry` passes it
/// on the stack: a far pointer's two slots, or a near one's.
fn hidden_bytes(
    arch: &dyn llrm_target::Target,
    entry: &llrm_target::calling::Convention,
) -> i64 {
    let bytes = if entry.aggregate.as_ref().is_some_and(|one| one.pointer_far) {
        2 * arch.stack_slot_bytes()
    } else {
        arch.stack_slot_bytes()
    };
    bytes.max(entry.slot_bytes)
}

/// The registers a result `width` bytes wide leaves in under `entry`, low part
/// first: its description's, the target's where the convention is no entry of
/// it (BASIC's).
fn results(
    arch: &dyn llrm_target::Target,
    entry: Option<&llrm_target::calling::Convention>,
    width: u32,
) -> Vec<RegId> {
    entry.map_or_else(|| arch.results(width), |one| arch.convention_results(one, width))
}

/// Whether `ty` is a vector that fills a vector register: 16 bytes of integer,
/// `float` or `double` lanes (`v16i8`, `v8i16`, `v4i32`, `v2i64`, `v4f32`,
/// `v2f64`).
fn is_register_vector(
    module: &Module,
    layout: &DataLayout,
    ty: TypeId,
) -> bool {
    let types = &module.context.types;
    let Type::Vector { element, count } = types.get(ty) else { return false };
    // A pointer lane is the integer of its width (`<2 x ptr>` is `v2i64`).
    let lane = matches!(
        types.get(*element),
        Type::Int(8 | 16 | 32 | 64) | Type::Pointer(0)
    )
        || matches!(
            types.get(*element),
            Type::Float(FloatKind::Float | FloatKind::Double)
        );
    lane && *count > 1 && count.is_power_of_two() && layout.store_size(types, ty) <= 16
}

/// What `ty`, `size` bytes, is to a convention's registers (`class` its
/// `llrm-argument` attribute).
fn argument_of(
    types: &llrm_mir::types::Types,
    ty: TypeId,
    size: u32,
    class: Option<&str>,
    soft_float: bool,
) -> llrm_mir::target::Argument {
    scalar_argument(scalar_kind_of(types, ty), size, class == Some(llrm_mir::opcode::MEMORY), soft_float)
}

fn scalar_kind_of(
    types: &llrm_mir::types::Types,
    ty: TypeId,
) -> ScalarKind {
    match types.get(ty) {
        _ if types.int_bits(ty).is_some() => ScalarKind::Integer,
        Type::Pointer(_) => ScalarKind::Pointer,
        Type::Float(llrm_mir::types::FloatKind::X86Fp80) => ScalarKind::Extended,
        Type::Float(_) => ScalarKind::Float,
        Type::Vector { .. } => ScalarKind::Vector,
        _ => ScalarKind::Other,
    }
}

/// Whether `attrs` mark an argument `inreg`.
fn marked_inreg(attrs: &[llrm_mir::Attribute]) -> bool {
    attrs.iter().any(|one| matches!(one, llrm_mir::Attribute::Flag(name) if name == "inreg"))
}

/// Whether `entry` passes a struct result's address in a stack slot that its
/// callee pops, and one of the arguments with `attrs` is that address: not one
/// marked `inreg` where the convention places those (it is in a register, and
/// there is nothing to pop).
fn hidden_slot_popped_by_callee<'a>(
    entry: &llrm_target::calling::Convention,
    variadic: bool,
    mut arguments: impl Iterator<Item = &'a [llrm_mir::Attribute]>,
) -> bool {
    let in_register =
        |attrs: &[llrm_mir::Attribute]| !variadic && !entry.inreg_registers.is_empty() && marked_inreg(attrs);
    entry.aggregate.as_ref().is_some_and(|one| one.pointer_register.is_none() && one.pointer_popped_by == "callee")
        && arguments.any(|attrs| {
            llrm_mir::opcode::argument_class(attrs) == Some(llrm_mir::opcode::RESULT_POINTER) && !in_register(attrs)
        })
}

/// The registers `entry` keeps for its caller that a function with these
/// parameters and results need save: all it keeps, but those its own parameters
/// arrive in and its result leaves in.
fn saved(
    arch: &dyn llrm_target::Target,
    entry: Option<&llrm_target::calling::Convention>,
    parameters: &[Parameter],
    returns: &[RegId],
) -> Vec<(RegId, RegId)> {
    // What the function's own convention keeps, not the target's default's.
    let Some(entry) = entry else { return arch.callee_saved() };
    let kept = arch.convention_callee_saved(entry);
    if !(entry.arguments_clobbered || entry.results_clobbered) {
        return kept;
    }
    let changed: Vec<RegId> = parameters
        .iter()
        .filter_map(
            |one| if let Parameter::Registers(registers) = one { Some(registers.iter().copied()) } else { None },
        )
        .flatten()
        .chain(returns.iter().copied().filter(|_| entry.results_clobbered))
        .collect();
    let regs = Regs(arch.registers());
    kept.into_iter().filter(|(whole, _)| !changed.iter().any(|one| regs.root(*one) == *whole)).collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unselected(pub String);

/// A function's LIR, and the calls it makes: each call's callee by the
/// call's `at`, and which of them are far.
#[derive(Clone, Debug)]
pub struct Selected {
    pub body: LirBody,
    pub convention: Convention,
    pub calls: IndexMap<i64, String>,
    /// The code laid down in place of each call to an inline helper.
    pub inline: IndexMap<i64, Vec<u8>>,
    /// Where the frame places an inline site's code names were patched in, by
    /// site: (byte, displacement, addend).
    pub inline_places: IndexMap<i64, Vec<(usize, i64, i64)>>,
    /// The symbols the inline code of a site names, by site.
    pub inline_symbols: IndexMap<i64, Vec<InlineSymbol>>,
    pub far: BTreeSet<i64>,
    /// The argument bytes each direct call's callee pops as it returns, where
    /// it does.
    pub pops: IndexMap<i64, i64>,
    /// The bytes below BP its allocas and stack temporaries take: an
    /// indexed access names no frame slot the frame could find it by.
    pub depth: i64,
    /// The widest alignment of what it laid out below BP: the hole above them
    /// is a multiple of it, or laying them again moves them further.
    pub align: i64,
    /// The slots it laid out below BP, as (first byte, size): allocas, homes of
    /// arguments, stack temporaries. Temporaries of different statements
    /// may share bytes.
    pub extents: Vec<(i64, i64)>,
    /// How many of the last `extents` are scratch temporaries that live only
    /// between a store and a load (a rounded float's slot): they lie below
    /// `depth` and are handed to the frame as spill slots, which
    /// `slots::slots_colored` shares by their live ranges.
    pub temporaries: usize,
    /// The locals wanting more than the stack's alignment: (displacement,
    /// alignment).
    pub over_aligned: Vec<(i64, i64)>,
    /// The `at` of what starts the landing pad, which the runtime enters.
    pub landing: Option<i64>,
}

/// What the selector tells MIR types apart by: the one place a type's layout is
/// read for the patterns' type classes, the register width and the size in
/// memory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TypeClass {
    None,
    Void,
    I1,
    I8,
    I16,
    I32,
    I64,
    /// A pointer held in one register.
    Ptr,
    /// A pointer that is two: an offset and a selector.
    Far,
    Float,
    Other,
}

/// The low and high 16-bit words of a dword constant, as numbers.
fn dword_halves(bits: i64) -> [i64; 2] {
    [i64::from(bits as u16), i64::from((bits >> 16) as u16)]
}

impl TypeClass {
    pub(super) const ALL: [Self; 11] = [
        Self::None,
        Self::Void,
        Self::I1,
        Self::I8,
        Self::I16,
        Self::I32,
        Self::I64,
        Self::Ptr,
        Self::Far,
        Self::Float,
        Self::Other,
    ];

    pub(super) fn of(
        types: &Types,
        layout: &DataLayout,
        ty: Option<TypeId>,
    ) -> Self {
        let Some(ty) = ty else { return Self::None };
        match types.get(ty) {
            Type::Void => Self::Void,
            Type::Int(1) => Self::I1,
            Type::Int(8) => Self::I8,
            Type::Int(16) => Self::I16,
            Type::Int(32) => Self::I32,
            Type::Int(64) => Self::I64,
            Type::Pointer(space) if layout.is_pair(*space) => Self::Far,
            Type::Pointer(_) => Self::Ptr,
            Type::Float(_) => Self::Float,
            _ => Self::Other,
        }
    }

    /// How `patterns.isel` spells it.
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Void => "void",
            Self::I1 => "i1",
            Self::I8 => "i8",
            Self::I16 => "i16",
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::Ptr => "ptr",
            Self::Far => "far",
            Self::Float => "float",
            Self::Other => "other",
        }
    }
}

/// The bytes a value of `ty` takes in a register.
pub(super) fn width_of(
    module: &Module,
    layout: &DataLayout,
    ty: TypeId,
) -> Result<u32, Unselected> {
    let types = &module.context.types;
    match (TypeClass::of(types, layout, Some(ty)), types.get(ty)) {
        // An i1 is a byte holding 0 or 1, as LLVM stores one.
        (TypeClass::I1 | TypeClass::I8, _) => Ok(1),
        (TypeClass::I16, _) => Ok(2),
        (TypeClass::I32, _) => Ok(4),
        // A quadword is a value where the datalayout has a legal i64; otherwise
        // it is two halves (`is_wide`).
        (TypeClass::I64, _) if layout.largest_legal_integer() >= 64 => Ok(8),
        (TypeClass::Ptr, Type::Pointer(space)) => Ok(layout.pointer(*space).bits / 8),
        // An integer between the legal widths (`i24`, a three-byte struct
        // coerced) is promoted to the next one.
        (TypeClass::Other, Type::Int(bits))
            if *bits > 0 && bits.next_power_of_two() <= layout.largest_legal_integer() =>
        {
            Ok(bits.next_power_of_two().max(8) / 8)
        }
        // An x87 register holds any float, extended.
        (TypeClass::Float, Type::Float(FloatKind::Float | FloatKind::Double | FloatKind::X86Fp80)) => Ok(FLOAT),
        _ => refuse(format!("a {} value", types.display(ty))),
    }
}

/// The alignment the hardware wants of an object of `ty`: its widest scalar's
/// size, up to 8, whatever the data layout promises (it gives a double 1).
pub fn natural_align(
    types: &llrm_mir::types::Types,
    layout: &DataLayout,
    ty: TypeId,
) -> i64 {
    match types.get(ty) {
        Type::Array { element, .. } | Type::Vector { element, .. } => natural_align(types, layout, *element),
        Type::Struct { .. } | Type::Named(_) => {
            types.fields(ty).unwrap_or_default().iter().map(|&one| natural_align(types, layout, one)).max().unwrap_or(1)
        }
        Type::Int(_) | Type::Float(_) | Type::Pointer(_) => {
            i64::try_from(layout.store_size(types, ty).clamp(1, 8).next_power_of_two()).unwrap_or(1)
        }
        _ => 1,
    }
}

/// The conditions of the flags that answer a comparison: one, both of two,
/// or either of two.
#[derive(Clone, Copy, Debug)]
enum Test {
    One(&'static str),
    Both(&'static str, &'static str),
    Either(&'static str, &'static str),
}

/// How `fcom`'s answer, in the flags as sahf leaves it, decides each float
/// predicate, as LLVM's x87 lowering does: whether the operands are
/// compared the other way, and the conditions. Its flags are an unsigned
/// compare's, and unordered sets ZF, PF and CF: `a > b` is `ja`, false
/// when unordered, and a less-than compares the other way to stay false.
/// An unordered predicate is the carry or zero that unordered also sets:
/// `a < b` or unordered is `jb`, as the old route branched on each BASIC
/// comparison (`lower::_unordered`).
const FLOAT_CONDITIONS: [(FloatPredicate, bool, Test); 12] = [
    (FloatPredicate::Ogt, false, Test::One("ja")),
    (FloatPredicate::Oge, false, Test::One("jae")),
    (FloatPredicate::Olt, true, Test::One("ja")),
    (FloatPredicate::Ole, true, Test::One("jae")),
    (FloatPredicate::Oeq, false, Test::Both("je", "jnp")),
    (FloatPredicate::Une, false, Test::Either("jne", "jp")),
    (FloatPredicate::Ult, false, Test::One("jb")),
    (FloatPredicate::Ule, false, Test::One("jbe")),
    (FloatPredicate::Ugt, true, Test::One("jb")),
    (FloatPredicate::Uge, true, Test::One("jbe")),
    (FloatPredicate::Ueq, false, Test::One("je")),
    (FloatPredicate::One, false, Test::One("jne")),
];

fn float_conditions(predicate: FloatPredicate) -> Option<(bool, Test)> {
    FLOAT_CONDITIONS.iter().find(|(one, _, _)| *one == predicate).map(|&(_, swapped, test)| (swapped, test))
}

/// The x87 operation on st(0) each float function is. One no x87
/// instruction is -- `fatan`, `flog2`, `fexp2` -- a frontend's finalizer
/// spells as the sequence that computes it.
pub(crate) const FLOAT_FUNCTIONS: [(FloatFunction, &str); 10] = [
    (FloatFunction::Fabs, "fabs"),
    (FloatFunction::Sqrt, "fsqrt"),
    (FloatFunction::Rint, "frndint"),
    (FloatFunction::Sin, "fsin"),
    (FloatFunction::Cos, "fcos"),
    (FloatFunction::Atan, "fatan"),
    (FloatFunction::Log2, "flog2"),
    (FloatFunction::Exp2, "fexp2"),
    (FloatFunction::Log, "fln"),
    (FloatFunction::Exp, "fexp"),
];

/// The width of a float value in LIR: x87's extended precision.
const FLOAT: u32 = 10;

/// The most stores a memset expands to where the CPU states no ratio, as
/// LLVM's x86 MaxStoresPerMemset.
const MEMSET_STORES: i64 = 16;

/// The most load and store pairs a memcpy expands to, as LLVM's x86
/// MaxStoresPerMemcpy; past it, `rep movs`.
const MEMCPY_MOVES: i64 = 8;
/// `MaxStoresPerMemcpyOptSize` (X86ISelLowering.cpp#L2939 at d1106deb71cc): a
/// copy tuned for size is inline moves up to this many pairs, else `rep movs`.
const MEMCPY_MOVES_SIZE: i64 = 4;

/// The bytes a value of `ty` takes in memory or on the stack: a far
/// pointer is its offset and selector, in two registers.
pub(super) fn size_of(
    module: &Module,
    layout: &DataLayout,
    ty: TypeId,
) -> Result<u32, Unselected> {
    match (TypeClass::of(&module.context.types, layout, Some(ty)), module.context.types.get(ty)) {
        (TypeClass::Far, _) => Ok(4),
        (TypeClass::I64, _) => Ok(8),
        (TypeClass::Float, Type::Float(FloatKind::Float)) => Ok(4),
        (TypeClass::Float, Type::Float(FloatKind::Double)) => Ok(8),
        (TypeClass::Float, Type::Float(FloatKind::X86Fp80)) => Ok(10),
        // An aggregate of scalars answered in registers is as big as it is in
        // memory.
        (_, Type::Struct { .. } | Type::Named(_)) => {
            u32::try_from(layout.store_size(&module.context.types, ty)).map_err(|_| Unselected("a struct".into()))
        }
        // Two eightbytes where the datalayout has a legal i64.
        (_, Type::Int(128)) if layout.largest_legal_integer() >= 64 => Ok(16),
        _ => width_of(module, layout, ty),
    }
}

/// Whether `inst` indexes an address by a variable dword.
fn dword_indexed(
    module: &Module,
    function: &Function,
    inst: InstId,
) -> bool {
    let instruction = function.instruction(inst);
    matches!(instruction.opcode, Opcode::GetElementPtr { .. })
        && instruction.operands[1..].iter().any(|&operand| {
            matches!(operand, Operand::Value(_))
                && function
                    .operand_type(&module.context, operand)
                    .is_some_and(|ty| matches!(module.context.types.get(ty), Type::Int(32)))
        })
}

pub fn refuse<T>(what: impl Into<String>) -> Result<T, Unselected> {
    let what = what.into();
    // `LLRM_REFUSE_BACKTRACE=1`: where a refusal is made, as a panic carries
    // it.
    if llrm_support::env_flag!("LLRM_REFUSE_BACKTRACE") {
        panic!("refused: {what}");
    }
    Err(Unselected(what))
}

/// Where a pointer points, when it need not be a register: a frame slot
/// is an addressing mode, and a constant offset is its displacement.
#[derive(Clone, Copy, Debug)]
///
/// An `index` is a register the address adds, `[bp+si+disp]` or
/// `[bx+si+disp]`, where only accesses read the address: see `indexed`;
/// `scale` multiplies it in the 67h form, `[ebx+esi*4]`.
enum Pointer {
    Frame {
        disp: i64,
        index: Option<Held>,
        scale: i64,
        /// The frame object the address was made from, where `disp` may lie
        /// outside it (a strength-reduced index): the slot its cells belong to.
        /// None: the slot `disp` lies in.
        home: Option<i64>,
    },
    /// `segment` is the register a stack pointer is read through; none, DS.
    Based { base: Held, index: Option<Held>, scale: i64, offset: i64, segment: Option<RegId> },
    /// A near global's symbol, a displacement from it, and a register
    /// holding a variable one, times `scale`: a scaled one is a dword index.
    /// A second register `plus`, added unscaled, makes the `[bx+si+symbol]`
    /// form, or beside a scaled index the 386's `[plus+index*scale+symbol]`.
    Global { space: Space, index: i64, offset: i64, base: Option<Held>, scale: i64, plus: Option<Held> },
    /// A far pointer's selector and offset, and a displacement from it; no
    /// offset register is offset 0, as a segment's pointer has.
    Far { selector: Held, base: Option<Held>, index: Option<Held>, scale: i64, offset: i64 },
    /// A near address no global owns, a constant: `[disp16]`, `[disp32]` on a
    /// flat target (`bytes`, the width of a near pointer).
    Absolute { offset: i64, bytes: u32 },
}

/// `LLRM_CHECK_CALLEES=1`: the callees' effects selection was given are what a
/// scan of the module gives.
fn checking_callees() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| llrm_support::env_flag!("LLRM_CHECK_CALLEES"))
}

/// `hole` bytes below BP are left free, above the allocas, for spill slots.
pub fn selected<'c>(
    module: &Module,
    name: &str,
    abi: &'c dyn Abi,
    pool: &mut Pool,
    cpu: &'c Profile,
    segments: &'c Segments,
    compiled: &'static Compiled,
    arch: &'c dyn llrm_target::Target,
    zeroed: bool,
    hole: i64,
) -> Result<Selected, Unselected> {
    selected_with(module, name, abi, pool, cpu, segments, compiled, arch, zeroed, hole, &CalleeFacts::none())
}

/// `selected`, a function that takes part in `facts` saving nothing and its
/// calls of one that does clobbering what it wrote.
pub fn selected_with<'c>(
    module: &Module,
    name: &str,
    abi: &'c dyn Abi,
    pool: &mut Pool,
    cpu: &'c Profile,
    segments: &'c Segments,
    compiled: &'static Compiled,
    arch: &'c dyn llrm_target::Target,
    zeroed: bool,
    hole: i64,
    callee_facts: &'c CalleeFacts,
) -> Result<Selected, Unselected> {
    let Some(global) = module.named(name) else { return refuse(format!("no function @{name}")) };
    let Some(function) = module.global(global).function().filter(|one| !one.is_declaration()) else {
        return refuse(format!("@{name} has no body"));
    };
    let Some(layout) = module.datalayout.as_deref() else { return refuse("a module with no datalayout") };
    let layout = DataLayout::parse(layout).map_err(Unselected)?;
    let convention = convention(module, &layout, global, arch)?;
    let unit = Unit::of(module, &layout, function).with_spaces(arch.layout().spaces.roles);
    // The body is not changed while it is selected: what is known of it without
    // memory is found once.
    let shape = llrm_analysis::cfg::Shape::of(function);
    let unit = unit.with_shape(&shape);
    // Which allocas' addresses are exposed, for every query that names one:
    // found for all of them in one pass, not by a scan of the body for
    // each.
    let exposed = llrm_analysis::memory::exposed_frames(&unit);
    let unit = unit.with_exposed(&exposed);
    let registers = llrm_analysis::consts::known(&unit);
    let unit = unit.with_registers(&registers);
    // The ranges of the values the selector asks, worked out at the first ask,
    // serve the exact offsets and, below, the dword-indexed accesses.
    let table = ValueFacts::new(module, &layout, function);
    let exact = valuefacts::exact_offsets(&unit, &table);
    let wide = cpu.dword_address_form();
    let secondary = wide.filter(|form| form.before_spill(&cpu.operations));
    let dword_indexed = wide.is_some() && function.walk().any(|(_, inst)| dword_indexed(module, function, inst));
    let (facts, typed) = match secondary.is_some() || dword_indexed {
        false => (table, BTreeSet::new()),
        true => {
            let typed = function
                .walk()
                .map(|(_, inst)| inst)
                .filter(|&inst| MemoryLocation::get(&unit, inst).is_some_and(|place| place.aa_info.tbaa.is_some()))
                .collect();
            (table, typed)
        }
    };
    let mut selector = Selector {
        pc_relative: arch.object().pc_relative,
        got_external: arch.object().got_external,
        module,
        function,
        arch,
        promote: arch.layout().promote,
        in_cells: llrm_mir::dense::IdSet::new(),
        regs: Regs(arch.registers()),
        callee_facts,
        spaces: arch.layout().spaces.roles,
        layout,
        values: IndexMap::default(),
        next: 0,
        pointers: IndexMap::default(),
        fars: IndexMap::default(),
        far_dwords: IndexMap::default(),
        fields: IndexMap::default(),
        wides: IndexMap::default(),
        halves: BTreeSet::new(),
        folded: BTreeSet::new(),
        depth: hole,
        extents: Vec::new(),
        alloca_align: 1,
        allocas: 0,
        frame_objects: Vec::new(),
        over_aligned: Vec::new(),
        scratch: 0,
        ats: IndexMap::default(),
        fused: BTreeSet::new(),
        covered: IndexMap::default(),
        inverted: false,
        words: IndexMap::default(),
        joins: IndexMap::default(),
        consumed: BTreeSet::new(),
        paired: IndexMap::default(),
        callees: callee_facts
            .callees()
            .filter(|held| !checking_callees() || **held == llrm_mir::memory::callees(module))
            .unwrap_or_else(|| std::rc::Rc::new(llrm_mir::memory::callees(module))),
        private: Vec::new(),
        cpu,
        compiled,
        opcodes: Default::default(),
        type_at: TypeClass::ALL.map(|one| matcher::position(compiled.types, one.name())),
        kind_at: matcher::KINDS.map(|one| matcher::position(compiled.kinds, one)),
        segments,
        exact,
        registers,
        shape: shape.clone(),
        exact_sums: BTreeSet::new(),
        secondary,
        wide,
        facts,
        typed,
        promoted: BTreeSet::new(),
        pending: IndexMap::default(),
        phi_inputs: IndexMap::default(),
        pair_inputs: IndexMap::default(),
        pair_phi_inputs: IndexMap::default(),
        stand_ins: IndexMap::default(),
        current: None,
        symbol_registers: BTreeMap::new(),
        far_globals: IndexMap::default(),
        far_symbols: IndexMap::default(),
        materialized: Vec::new(),
        edges: IndexMap::default(),
        chains: IndexMap::default(),
        merges: IndexMap::default(),
        zeroed,
        pins: IndexMap::default(),
        inputs: BTreeSet::new(),
        abi,
        calls: IndexMap::default(),
        inline: IndexMap::default(),
        inline_places: IndexMap::default(),
        inline_symbols: IndexMap::default(),
        far: BTreeSet::new(),
        pops: IndexMap::default(),
        landing: None,
        reachable: BTreeSet::new(),
        flagged: BTreeSet::new(),
        pool,
        unsealed: false,
        variadic: None,
        va: None,
        variables: Vec::new(),
        homed: BTreeSet::new(),
        homes: IndexMap::default(),
    };
    let body = selector.body(name, &convention)?;
    let mut body = lined(module, function, &selector.ats, body);
    if !selector.homes.is_empty() {
        body = entry_stores_unlined(body, &selector.homes);
    }
    if cpu.rounds_float_spills || cpu.spills_extended {
        let types = float_bytes(module, function, &selector.values);
        body.float_bytes = Arc::new(crate::greedy::inlinespiller::spill_bytes(types, &body, cpu.spills_extended));
    }
    body.variables = parameters(module, function, name, &convention, &selector.homes);
    body.cfa_variables = true;
    let mut body = {
        let ats = selector.ats.iter().map(|(&inst, &at)| (inst, at)).collect();
        let values = selector.values.iter().map(|(&id, &vreg)| (id, vreg)).collect();
        let wides = selector.wides.iter().map(|(&id, &pair)| (id, pair)).collect();
        noted(module, function, name, &ats, &values, &wides, &selector.variables, body)
    };
    // An argument the caller pushed is in its cell from the entry.
    let named = body.named_values();
    let cells: Vec<(u32, i64, u32)> = function
        .parameters()
        .iter()
        .zip(&convention.parameters)
        .filter_map(|(&parameter, place)| {
            let (Parameter::Cell(disp), Some(&vreg)) = (place, selector.values.get(&parameter)) else { return None };
            let bytes = u32::try_from(size_of(module, &selector.layout, function.value(parameter).ty).ok()?).ok()?;
            named.contains(&vreg).then_some((vreg, *disp, bytes))
        })
        .collect();
    body.arguments_in_cells = Arc::new(cells);
    body.returns_twice = llrm_mir::memory::calls_returns_twice(module, function);
    body.min_size = cpu.min_size || llrm_mir::memory::has(&function.attrs, "minsize");
    // An inlined callee's variables are not this procedure's.
    body.variables.extend(selector.variables.into_iter().filter(|(scope, _)| scope == name).map(|(_, one)| one));
    // A parameter's home is written after the entry: until then its argument is
    // in the register the convention gives.
    for one in &mut body.variables {
        if let (Some(argument), DebugPlace::At(_)) = (one.argument, &one.place) {
            one.arrives = match usize::try_from(argument).ok().and_then(|argument| convention.parameters.get(argument))
            {
                Some(Parameter::Registers(registers)) if registers.len() == 1 => Some(registers[0]),
                _ => None,
            };
        }
    }
    Ok(Selected {
        body,
        convention,
        calls: selector.calls,
        inline: selector.inline,
        inline_places: selector.inline_places,
        inline_symbols: selector.inline_symbols,
        far: selector.far,
        pops: selector.pops,
        depth: selector.depth,
        align: selector.alloca_align,
        extents: selector.extents,
        temporaries: 0,
        over_aligned: selector.over_aligned,
        landing: selector.landing,
    })
}

/// `-g`'s parameters of the function `name`, in the cells `convention` passes
/// them in.
pub fn parameters(
    module: &Module,
    function: &Function,
    name: &str,
    convention: &Convention,
    homes: &IndexMap<usize, i64>,
) -> Vec<DebugVariable> {
    let Some(named) = llrm_mir::debuginfo::functions(module).into_iter().find(|one| one.function == name) else {
        return Vec::new();
    };
    named
        .parameters
        .into_iter()
        .filter_map(|(index, name, r#type)| {
            // The parameter the source named `index`th is wherever the passes
            // left it.
            let at = usize::try_from(index)
                .ok()
                .and_then(
                    |index| (0..convention.parameters.len()).find(|&at| function.parameter_origin(at) == Some(index)),
                );
            let place = match at.and_then(|at| convention.parameters.get(at)) {
                Some(Parameter::Cell(disp) | Parameter::Bytes(disp)) => DebugPlace::At(Addr::new(Space::Frame, *disp)),
                // Stored at the entry, so the cell is where it is.
                Some(Parameter::Registers(_)) if at.is_some_and(|at| homes.contains_key(&at)) => {
                    DebugPlace::At(Addr::new(Space::Frame, homes[&at.unwrap_or_default()]))
                }
                // One register holds it; a value in two (a long in dx:ax) is no
                // register's, and is left out.
                Some(Parameter::Registers(registers)) if registers.len() == 1 => DebugPlace::Register(registers[0]),
                Some(Parameter::Registers(_)) => return None,
                // The function has no such argument any more: the optimiser
                // took it out.
                None => DebugPlace::Gone,
            };
            // A parameter in a register says which of the registers the entry
            // delivers it is, as they come in the order of
            // the parameters (a register's name there is the allocator's, and
            // is not the convention's).
            let argument = match (&place, at) {
                (DebugPlace::Register(_), Some(at)) => Some(
                    convention.parameters[..at]
                        .iter()
                        .map(|one| if let Parameter::Registers(registers) = one { registers.len() as i64 } else { 0 })
                        .sum(),
                ),
                _ => None,
            };
            Some(DebugVariable { name, r#type, place, parameter: true, argument, arrives: None, scope: None })
        })
        .collect()
}

/// The bytes of each float value's type, by the number selection gave it. A
/// widening or a narrowing that rounds nothing (`fpext`, `fptrunc` under fast
/// float) shares its operand's number: the number is as wide as the widest.
fn float_bytes(
    module: &Module,
    function: &Function,
    values: &IndexMap<ValueId, u32>,
) -> std::collections::BTreeMap<u32, u32> {
    let mut bytes = std::collections::BTreeMap::new();
    for (&id, &number) in values {
        let Type::Float(kind) = module.context.types.get(function.value(id).ty) else { continue };
        let size = match kind {
            FloatKind::Float => 4,
            FloatKind::Double => 8,
            FloatKind::X86Fp80 => 10,
            FloatKind::F128 => 16,
        };
        let widest = bytes.entry(number).or_insert(0);
        *widest = size.max(*widest);
    }
    bytes
}

/// The source line the `!dbg` of `inst` names.
pub fn dbg_line(
    module: &Module,
    function: &Function,
    inst: InstId,
) -> Option<SrcLoc> {
    let (_, node) = function.instruction(inst).metadata.iter().find(|(kind, _)| kind == "dbg")?;
    let operands = &module.metadata[node.0 as usize].operands;
    let number = |at: usize| match operands.get(at) {
        Some(llrm_mir::MetadataOperand::Constant(value)) => match module.context.get(*value).kind {
            llrm_mir::ConstantKind::Int(number) => u32::try_from(number).ok(),
            _ => None,
        },
        _ => None,
    };
    let named =
        |field: &str| module.special.get(node).and_then(|special| special.fields.iter().position(|one| one == field));
    let node_of = |field: &str| match named(field).and_then(|at| operands.get(at)) {
        Some(llrm_mir::MetadataOperand::Node(id)) => id.0 + 1,
        _ => 0,
    };
    Some(SrcLoc {
        line: number(named("line").unwrap_or(0))?,
        column: named("column").and_then(number).unwrap_or(0),
        scope: node_of("scope"),
        inlined_at: node_of("inlinedAt"),
    })
}

/// `body` with each instruction's source line: that of the MIR instruction
/// its `at` was selected from, as its `!dbg` names it.
fn lined(
    module: &Module,
    function: &Function,
    ats: &IndexMap<InstId, i64>,
    body: LirBody,
) -> LirBody {
    let mut lines: IndexMap<i64, SrcLoc> = IndexMap::default();
    for (&inst, &at) in ats {
        let line = dbg_line(module, function, inst);
        if let Some(line) = line {
            lines.insert(at, line);
        }
    }
    if lines.is_empty() {
        return body;
    }
    let blocks = body
        .blocks
        .iter()
        .map(|block| {
            block.with_insns(
                block
                    .insns
                    .iter()
                    .map(|one| match lines.get(&one.at) {
                        Some(&line) if one.line.is_none() => Arc::new(Insn { line: Some(line), ..(**one).clone() }),
                        _ => Arc::clone(one),
                    })
                    .collect(),
            )
        })
        .collect();
    body.with_blocks(blocks)
}

/// What `ops` make of `args`, as a note: the part of the variable they say (a
/// trailing `DW_OP_LLVM_fragment`) and the value. Without `listed`, the
/// one argument is pushed first. A leading `DW_OP_deref` of the lone argument
/// makes the place it addresses, not a value.
pub(crate) fn expression_note(
    args: Vec<NoteValue>,
    ops: Vec<llrm_mir::DwOp>,
    listed: bool,
) -> (NoteValue, Option<(u32, u32)>) {
    use llrm_debug::ExprOp as E;
    use llrm_mir::DwOp;
    use llrm_mir::module::{DwBinary as B, DwUnary as U};
    let nothing = (NoteValue::Nothing, None);
    let mut ops = ops.as_slice();
    let piece = match ops {
        [rest @ .., DwOp::Fragment { offset, size }] if offset % 8 == 0 && size % 8 == 0 => {
            let (Ok(offset), Ok(bytes)) = (u32::try_from(offset / 8), u32::try_from(size / 8)) else { return nothing };
            ops = rest;
            Some((offset, bytes))
        }
        _ => None,
    };
    let stacked = ops.last() == Some(&DwOp::StackValue);
    if stacked {
        ops = &ops[..ops.len() - 1];
    }
    let place = !stacked && !listed && ops.first() == Some(&DwOp::Deref);
    if place {
        ops = &ops[1..];
    }
    let mut made = Vec::new();
    if !listed {
        made.push(E::Arg(0));
    }
    for op in ops {
        made.push(match *op {
            DwOp::Arg(n) => E::Arg(n),
            DwOp::Constu(n) => E::Constu(n),
            DwOp::Consts(n) => E::Consts(n),
            DwOp::PlusUconst(n) => E::PlusUconst(n),
            DwOp::Deref => E::Deref,
            DwOp::Binary(B::Plus) => E::Plus,
            DwOp::Binary(B::Minus) => E::Minus,
            DwOp::Binary(B::Mul) => E::Mul,
            DwOp::Binary(B::And) => E::And,
            DwOp::Binary(B::Or) => E::Or,
            DwOp::Binary(B::Xor) => E::Xor,
            DwOp::Binary(B::Shl) => E::Shl,
            DwOp::Binary(B::Shr) => E::Shr,
            DwOp::Binary(B::Shra) => E::Shra,
            DwOp::Unary(U::Not) => E::Not,
            DwOp::Unary(U::Neg) => E::Neg,
            _ => return nothing,
        });
    }
    let mut named = Vec::new();
    for arg in args {
        named.push(match arg {
            NoteValue::Value(vreg) => NoteArg::Value(vreg),
            NoteValue::Constant(value) => NoteArg::Constant(value),
            _ => return nothing,
        });
    }
    let uses = |n: u32| (n as usize) < named.len();
    if made.iter().any(|op| matches!(op, E::Arg(n) if !uses(*n))) {
        return nothing;
    }
    (NoteValue::Expr(Arc::new(NoteExpr { args: named, ops: made, value: !place })), piece)
}

/// `body` with what `-g` says of the values a variable has, as notes: each
/// `dbg_value` record is a note, standing before the first instruction selected
/// from the MIR instruction it stands before; and each instruction that defines
/// a value a note names is told so. A variable a note names that no frame cell
/// holds is a variable of the body, found over the code from the notes.
pub fn noted(
    module: &Module,
    function: &Function,
    name: &str,
    ats: &llrm_mir::dense::IdMap<InstId, i64>,
    values: &llrm_mir::dense::IdMap<ValueId, u32>,
    wides: &llrm_mir::dense::IdMap<ValueId, (Held, Held)>,
    declared: &[(String, DebugVariable)],
    body: LirBody,
) -> LirBody {
    let mut body = body;
    let mut notes = Vec::new();
    let mut before: IndexMap<i64, Vec<u32>> = IndexMap::default();
    let mut named: BTreeSet<u32> = BTreeSet::new();
    let said = |operand: llrm_mir::Operand| match operand {
        llrm_mir::Operand::Value(one) => values.get(&one).map_or(NoteValue::Nothing, |&vreg| NoteValue::Value(vreg)),
        llrm_mir::Operand::Constant(id) => match module.context.get(id).kind {
            llrm_mir::ConstantKind::Int(bits) => {
                let width = module.context.types.int_bits(module.context.get(id).ty).unwrap_or(64);
                let extended = if width < 128 && bits >> (width - 1) & 1 == 1 {
                    bits as i128 - (1_i128 << width)
                } else {
                    bits as i128
                };
                i64::try_from(extended).map_or(NoteValue::Nothing, NoteValue::Constant)
            }
            _ => NoteValue::Nothing,
        },
        _ => NoteValue::Nothing,
    };
    // What the records say, by where each stands.
    let mut said_at: Vec<(i64, u32, Option<(u32, u32)>, NoteValue)> = Vec::new();
    // A parameter whose every record says its own argument is said where the
    // function is entered, wherever the passes left the records
    // (`SelectionDAGBuilder::EmitFuncArgumentDbgValue`): the argument is in
    // its register from the entry, and a record the code folded away from
    // stands past the last use.
    let entered = function
        .entry()
        .and_then(|entry| function.iter_block(entry).find(|&inst| function.instruction(inst).opcode != Opcode::Phi))
        .and_then(|first| ats.get(&first).copied());
    let own_argument = |record: &llrm_mir::DebugRecord| match record.what {
        llrm_mir::DebugWhat::Value(llrm_mir::Operand::Value(one)) => function.parameters().contains(&one),
        _ => false,
    };
    let at_entry: BTreeSet<_> = function
        .debug_records()
        .iter()
        .map(|record| record.variable)
        .filter(|&variable| {
            llrm_mir::debuginfo::read_variable(module, variable).is_some_and(|one| one.parameter)
                && function
                    .debug_records()
                    .iter()
                    .filter(|record| record.variable == variable)
                    .all(|record| own_argument(record))
        })
        .collect();
    for record in function.debug_records() {
        // A value held in two registers (an i64's dwords on a 32-bit target, a
        // long's words on a 16-bit one) is said as the two pieces it is.
        if let llrm_mir::DebugWhat::Value(llrm_mir::Operand::Value(one)) = record.what
            && let Some(&(low, high)) = wides.get(&one)
            && let Some(&at) = ats.get(&record.before)
        {
            let bytes = low.width;
            said_at.push((at, record.variable.0, Some((0, bytes)), NoteValue::Value(low.value)));
            said_at.push((at, record.variable.0, Some((bytes, high.width)), NoteValue::Value(high.value)));
            continue;
        }
        let (value, piece) = match record.what {
            llrm_mir::DebugWhat::Declare(_) => continue,
            // Read by the assignment tracking analysis, not by the notes.
            llrm_mir::DebugWhat::Assign { .. } => continue,
            llrm_mir::DebugWhat::Value(one) => {
                // What the expression does to the value: nothing, add to it, or
                // say a part of the variable; any other is not read, and the
                // value it would make is not said.
                let ops_all = record.expression.and_then(|node| module.expression(node)).unwrap_or_default();
                let ops = ops_all.strip_suffix(&[llrm_mir::DwOp::StackValue]).unwrap_or(&ops_all);
                let ops_all = ops_all.clone();
                match (ops, said(one)) {
                    ([], value) => (value, None),
                    ([llrm_mir::DwOp::PlusUconst(add)], NoteValue::Value(vreg)) => {
                        (i64::try_from(*add).map_or(NoteValue::Nothing, |add| NoteValue::Offset(vreg, add)), None)
                    }
                    ([llrm_mir::DwOp::PlusUconst(add)], NoteValue::Constant(value)) => {
                        (i64::try_from(*add).map_or(NoteValue::Nothing, |add| NoteValue::Constant(value + add)), None)
                    }
                    ([llrm_mir::DwOp::Fragment { offset, size }], value) if offset % 8 == 0 && size % 8 == 0 => {
                        match (u32::try_from(offset / 8), u32::try_from(size / 8)) {
                            (Ok(offset), Ok(bytes)) => (value, Some((offset, bytes))),
                            _ => (NoteValue::Nothing, None),
                        }
                    }
                    _ => expression_note(vec![said(one)], ops_all, false),
                }
            }
            llrm_mir::DebugWhat::Args(list) => {
                let ops = record.expression.and_then(|node| module.expression(node)).unwrap_or_default();
                let operands = function.debug_args(list);
                if operands.iter().any(|operand| {
                    matches!(
                        operand,
                        llrm_mir::Operand::Value(one) if wides.contains_key(one)
                    )
                }) {
                    (NoteValue::Nothing, None)
                } else {
                    expression_note(operands.iter().map(|&operand| said(operand)).collect(), ops, true)
                }
            }
            llrm_mir::DebugWhat::Piece { value, offset, bytes } => (said(value), Some((offset, bytes))),
            llrm_mir::DebugWhat::GonePiece { offset, bytes } => (NoteValue::Nothing, Some((offset, bytes))),
            llrm_mir::DebugWhat::Gone => (NoteValue::Nothing, None),
        };
        let Some(&at) = ats.get(&record.before) else { continue };
        let at = if at_entry.contains(&record.variable) { entered.unwrap_or(at) } else { at };
        said_at.push((at, record.variable.0, piece, value));
    }
    // Records of one variable that stand together and disagree (the statements
    // of code that was erased and folded into one place, where which came
    // last is no longer known) say nothing of it.
    let mut seen: BTreeSet<(i64, u32, Option<(u32, u32)>, NoteValue)> = BTreeSet::new();
    let mut unsure: BTreeSet<(i64, u32)> = BTreeSet::new();
    for (at, variable, piece, value) in &said_at {
        let (at, variable, piece) = (*at, *variable, *piece);
        let clash = said_at
            .iter()
            .any(
                |(other_at, other_variable, other_piece, other_value)| *other_at == at
                    && *other_variable == variable
                    && (*other_piece, other_value) != (piece, value)
                    && (*other_piece == piece || other_piece.is_none() || piece.is_none()),
            );
        if clash {
            unsure.insert((at, variable));
        }
    }
    // The register each parameter arrives in, by the number its value has.
    let arrivals: Vec<(RegId, u32)> = body
        .blocks
        .iter()
        .flat_map(|block| block.insns.iter())
        .find(|one| one.arrival())
        .map(|one| one.delivers.iter().map(|(held, register)| (*register, held.value)).collect())
        .unwrap_or_default();
    for (at, variable, piece, value) in said_at {
        let (piece, value) = if unsure.contains(&(at, variable)) { (None, NoteValue::Nothing) } else { (piece, value) };
        // Said twice by two passes: said once.
        // A parameter said to be its own value, whole, is also what it arrived
        // as: where it is held nowhere, it is the value the function was
        // entered with.
        let value = match value {
            NoteValue::Value(vreg)
                if piece.is_none()
                    && llrm_mir::debuginfo::read_variable(module, llrm_mir::MetadataId(variable))
                        .is_some_and(|one| one.parameter) =>
            {
                arrivals
                    .iter()
                    .find(|(_, arrived)| *arrived == vreg)
                    .map_or(NoteValue::Value(vreg), |&(register, _)| NoteValue::Arrived(vreg, register))
            }
            other => other,
        };
        if !seen.insert((at, variable, piece, value.clone())) {
            continue;
        }
        let note = u32::try_from(notes.len()).expect("a few notes");
        match &value {
            NoteValue::Value(vreg) | NoteValue::Offset(vreg, _) | NoteValue::Arrived(vreg, _) => {
                named.insert(*vreg);
            }
            NoteValue::Expr(expr) => named.extend(expr.args.iter().filter_map(|arg| match arg {
                NoteArg::Value(vreg) => Some(*vreg),
                NoteArg::Constant(_) => None,
            })),
            _ => {}
        }
        notes.push(DebugNote { variable, piece, value });
        before.entry(at).or_default().push(note);
    }
    // A variable some of whose records went with deleted code is said to be
    // nowhere: a note that stands before no instruction is one that was
    // lost, and a variable with one has no place.
    for variable in function.debug_dropped() {
        notes.push(DebugNote { variable: variable.0, piece: None, value: NoteValue::Nothing });
    }
    // A parameter that arrives in a register has no record of its own where
    // nothing was optimised (it is no cell's): it is said to be in its
    // register from the entry, as a note, and the tracking that follows a
    // variable the code moves says for how long. Its number is past the
    // metadata's.
    let mut entry_notes: Vec<u32> = Vec::new();
    for (index, variable) in body.variables.iter_mut().enumerate() {
        let (DebugPlace::Register(_), Some(delivered)) = (&variable.place, variable.argument) else { continue };
        let Some(&(register, vreg)) = usize::try_from(delivered).ok().and_then(|delivered| arrivals.get(delivered))
        else {
            continue;
        };
        let node = u32::MAX - u32::try_from(index).expect("a few variables");
        entry_notes.push(u32::try_from(notes.len()).expect("a few notes"));
        notes.push(DebugNote { variable: node, piece: None, value: NoteValue::Arrived(vreg, register) });
        named.insert(vreg);
        variable.place = DebugPlace::Tracked(node);
    }
    if notes.is_empty() {
        return body;
    }
    // A note stands before the first instruction selected from its MIR
    // instruction, or else from the next one that was.
    let mut taken: BTreeSet<i64> = BTreeSet::new();
    // A note of a value some instruction of the block defines stands right
    // after that instruction, where the pin emits a `DBG_VALUE` of an SDNode's
    // value (`InstrEmitter::EmitDbgValue`, after the node), not before the
    // instruction selected from the record's own place: a two-address
    // instruction in between has overwritten the register by then.
    let mut anchored: BTreeSet<u32> = BTreeSet::new();
    let blocks = body
        .blocks
        .iter()
        .map(|block| {
            let after_definer = after_definers(&block.insns, &before, &notes);
            anchored.extend(after_definer.values().flatten());
            let insns = block
                .insns
                .iter()
                .enumerate()
                .map(|(index, one)| {
                    let ats_here: Vec<i64> =
                        before.keys().copied().filter(|&at| at <= one.at && !taken.contains(&at)).collect();
                    let mut ahead: Vec<u32> = ats_here
                        .iter()
                        .flat_map(|at| before[at].iter().copied())
                        .filter(|id| !anchored.contains(id))
                        .collect();
                    ahead.extend(after_definer.get(&index).into_iter().flatten());
                    if one.arrival() {
                        ahead.extend(&entry_notes);
                    }
                    // An argument is made where the function is entered, by the
                    // instruction that says where each
                    // arrives: it tells which, by position, as the registers it
                    // names are renumbered by the allocator
                    // but stay in their order.
                    let defined: Vec<u32> = if one.arrival() {
                        one.delivers
                            .iter()
                            .map(|(held, _)| if named.contains(&held.value) { held.value } else { u32::MAX })
                            .collect()
                    } else {
                        one.defines
                            .iter()
                            .copied()
                            .chain(one.delivers.iter().map(|(held, _)| held.value))
                            .filter(|vreg| named.contains(vreg))
                            .collect()
                    };
                    let defined = if defined.iter().all(|one| *one == u32::MAX) { Vec::new() } else { defined };
                    if ahead.is_empty() && defined.is_empty() {
                        return Arc::clone(one);
                    }
                    taken.extend(ats_here);
                    Arc::new(Insn {
                        debug: DebugTags { defines: defined, before: ahead, slot: None },
                        ..(**one).clone()
                    })
                })
                .collect();
            block.with_insns(insns)
        })
        .collect();
    body = body.with_blocks(blocks);
    // The variables the notes name that no cell holds.
    let held: BTreeSet<(String, String)> = declared
        .iter()
        .map(|(scope, one)| (scope.clone(), one.name.clone()))
        .chain(body.variables.iter().map(|one| (name.to_owned(), one.name.clone())))
        .collect();
    let mut seen = BTreeSet::new();
    for note in &notes {
        if !seen.insert(note.variable) {
            continue;
        }
        let Some(variable) = llrm_mir::debuginfo::read_variable(module, llrm_mir::MetadataId(note.variable)) else {
            continue;
        };
        if variable.scope == name && !held.contains(&(variable.scope.clone(), variable.name.clone())) {
            body.variables.push(DebugVariable {
                name: variable.name,
                r#type: variable.r#type,
                place: DebugPlace::Tracked(note.variable),
                parameter: variable.parameter,
                argument: variable.argument,
                arrives: None,
                scope: variable.block,
            });
        }
    }
    body.notes = Arc::new(notes);
    body
}

/// `body` with the stores of arguments to their cells (`homes`) belonging to no
/// source line: they are the prologue's, so the body a debugger stops at begins
/// after them and the cell holds the value there.
fn entry_stores_unlined(
    body: LirBody,
    homes: &IndexMap<usize, i64>,
) -> LirBody {
    let cells: BTreeSet<i64> = homes.values().copied().collect();
    let is_home_store = |one: &Insn| {
        // The entry's delivery of the arguments in their registers, which comes
        // first, is the prologue's too.
        !one.delivers.is_empty() || one.volatile && one.what.as_ref().is_some_and(|what| matches!(
            what.dests.as_slice(),
            [Loc::Mem(cell)] if cell.addr.as_ref().is_some_and(|addr| addr.space == Space::Frame && cells.contains(&addr.disp))
        ))
    };
    let blocks = body
        .blocks
        .iter()
        .map(|block| {
            block.with_insns(
                block
                    .insns
                    .iter()
                    .map(|one| {
                        if is_home_store(one) && one.line.is_some() {
                            Arc::new(Insn { line: None, ..(**one).clone() })
                        } else {
                            Arc::clone(one)
                        }
                    })
                    .collect(),
            )
        })
        .collect();
    body.with_blocks(blocks)
}

pub struct Selector<'m, 'c, 'p> {
    module: &'m Module,
    function: &'m Function,
    arch: &'c dyn llrm_target::Target,
    /// The operations (`and.i16`) `arch` would rather run on the whole
    /// register (its description's `promote`).
    promote: Vec<String>,
    /// The parameters the caller pushed: each is in its cell, which an
    /// operation can read in place.
    in_cells: llrm_mir::dense::IdSet<ValueId>,
    /// The register file of `arch`.
    regs: Regs,
    /// Whether `arch` reaches a symbol from the instruction pointer (its object
    /// description, read once).
    pc_relative: bool,
    /// Whether `arch` loads the address of a symbol defined elsewhere from a
    /// table the linker fills.
    got_external: bool,
    /// What the functions that take part leave different.
    callee_facts: &'c CalleeFacts,
    layout: DataLayout,
    values: IndexMap<ValueId, u32>,
    next: u32,
    pointers: IndexMap<ValueId, Pointer>,
    /// Each far pointer value's offset and selector, as LLVM's type
    /// legalizer expands a value no register holds into two; no offset
    /// register is offset 0.
    fars: IndexMap<ValueId, (Option<Held>, Held)>,
    /// A far pointer made from, or returned as, one dword: the dword, which a
    /// return in one register is.
    far_dwords: IndexMap<ValueId, Held>,
    /// The target's address spaces by role.
    spaces: llrm_mir::spaces::Spaces,
    /// Each aggregate a call answers in registers: a register per field.
    fields: IndexMap<ValueId, Vec<Held>>,
    /// Each i64 value's low and high dwords, expanded likewise.
    wides: IndexMap<ValueId, (Held, Held)>,
    /// The registers holding those halves.
    halves: BTreeSet<u32>,
    /// Products an address's scale took, made only where something else reads
    /// them.
    folded: BTreeSet<u32>,
    depth: i64,
    extents: Vec<(i64, i64)>,
    /// The widest alignment of the groups laid out.
    alloca_align: i64,
    /// Where the allocas end, below which the stack temporaries go.
    allocas: i64,
    /// Each alloca's frame displacement and size.
    frame_objects: Vec<(i64, i64)>,
    /// The groups' slots wanting more than the stack's alignment.
    over_aligned: Vec<(i64, i64)>,
    /// The temporaries' bytes the instruction being selected has taken:
    /// a temporary lives only within the instruction that made it.
    scratch: i64,
    ats: IndexMap<InstId, i64>,
    /// Comparisons a branch reads as flags, made beside it.
    fused: BTreeSet<InstId>,
    /// Instructions a pattern rooted elsewhere selects: each one's root.
    covered: IndexMap<InstId, InstId>,
    /// The next `compare` makes the opposite condition: a `not` of it.
    inverted: bool,
    /// Dword loads read only as words: each word's offset and the value it is.
    words: IndexMap<InstId, Vec<(i64, ValueId)>>,
    /// A dword joined from two words: those words, low then high.
    joins: IndexMap<u32, (Held, Held)>,
    /// What another instruction's selection made: a narrowed load's
    /// readers, the second of a quotient and remainder.
    consumed: BTreeSet<InstId>,
    /// A division whose remainder, or remainder whose quotient, a later
    /// instruction of its block is: that instruction's value.
    paired: IndexMap<InstId, ValueId>,
    /// What each callee does to memory.
    callees: std::rc::Rc<llrm_mir::memory::Callees>,
    /// The frame bytes no exposed alloca occupies, which no call reaches.
    private: Vec<(crate::model::ir::Addr, u32)>,
    /// What each instruction costs, where a choice depends on it.
    cpu: &'c Profile,
    compiled: &'static Compiled,
    /// Where each opcode, type class and operand kind stands in the domains of
    /// `compiled`: the opcodes by the address of their mnemonic, as found.
    opcodes: std::cell::RefCell<llrm_mir::hash::HashMap<usize, u16>>,
    type_at: [u16; TypeClass::ALL.len()],
    kind_at: [u16; 6],
    /// Which segment registers the machine's program model leaves free.
    segments: &'c Segments,
    /// Index values every access names exactly at any wider width.
    exact: IdSet<ValueId>,
    /// What is known of the function without memory: found once, for the body
    /// as selected.
    registers: IndexMap<ValueId, llrm_analysis::consts::Known>,
    /// The body's dominance and loops, found once: the body is not changed
    /// while it is selected.
    shape: llrm_analysis::cfg::Shape,
    /// The registers indexing cells `exact` proves: each such cell is
    /// `Mem::exact`, for `exactaddress`.
    exact_sums: BTreeSet<u32>,
    /// The 67h form, where the target prices it below a spill.
    secondary: Option<&'c AddressForm>,
    /// The 67h form, which a dword index needs whatever it costs: the MIR
    /// chose that index.
    wide: Option<&'c AddressForm>,
    /// Each block's interval facts, where a scaled index asks them.
    facts: ValueFacts<'m>,
    /// The accesses of a typed lvalue.
    typed: BTreeSet<InstId>,
    /// Word values a scaled address reads as dwords, widened where defined.
    promoted: BTreeSet<u32>,
    /// What each block computes for its successors' phis, before its
    /// terminator.
    pending: IndexMap<BlockId, Vec<Arc<Insn>>>,
    /// The register each (phi, predecessor) reads, where that block made it.
    phi_inputs: IndexMap<(InstId, BlockId), u32>,
    /// A split phi's halves each predecessor brings, and the value it
    /// copies into them before its terminator: as the old route split a far
    /// pointer into two words and an i64 into two dwords, each its own phi.
    pair_inputs: IndexMap<BlockId, Vec<(Operand, Held, Held)>>,
    pair_phi_inputs: IndexMap<(InstId, BlockId), (u32, u32)>,
    /// What each split phi input's stand-in is.
    stand_ins: IndexMap<u32, u32>,
    /// The block being selected.
    current: Option<BlockId>,
    /// A global's address register, and the block it was made in.
    symbol_registers: BTreeMap<(Space, i64, i64), (Option<BlockId>, Held)>,
    /// Each far global's offset and selector, where a block made them.
    far_globals: IndexMap<(BlockId, GlobalId, i64), (Held, Held)>,
    /// The symbol each `far_globals` base register holds, by its value: a
    /// base read as a value is `mov r, sym+offset`, not an `add` held across
    /// the block.
    far_symbols: IndexMap<u32, (Space, i64)>,
    /// What `global` made for the instruction being selected, placed before it.
    materialized: Vec<Arc<Insn>>,
    /// The LIR blocks each MIR edge leaves from: a switch's cases leave
    /// from blocks of their own.
    edges: IndexMap<(BlockId, BlockId), Vec<i64>>,
    /// The blocks a switch's compare chain adds after its own.
    chains: IndexMap<InstId, Vec<i64>>,
    /// Branches on a tree of `and`s or of `or`s of compares: a compare and a
    /// branch each, the blocks after the first those of `chains`.
    merges: IndexMap<InstId, Merge>,
    /// The frame starts its locals zeroed, as B$ENRA zero-fills them.
    zeroed: bool,
    pins: IndexMap<u32, RegId>,
    inputs: BTreeSet<u32>,
    /// Each call's contract and register interface, from the ABI that
    /// knows the callee.
    abi: &'c dyn Abi,
    calls: IndexMap<i64, String>,
    /// The code laid down in place of each call to an inline helper.
    inline: IndexMap<i64, Vec<u8>>,
    inline_places: IndexMap<i64, Vec<(usize, i64, i64)>>,
    inline_symbols: IndexMap<i64, Vec<InlineSymbol>>,
    far: BTreeSet<i64>,
    pops: IndexMap<i64, i64>,
    /// The `at` of what starts the landing pad.
    landing: Option<i64>,
    /// The blocks execution can reach.
    reachable: BTreeSet<BlockId>,
    /// Calls whose result is the flags their contract says they leave.
    flagged: BTreeSet<ValueId>,
    /// Where a float constant is loaded from, as LLVM's constant pool.
    pool: &'p mut Pool,
    /// The body addresses an argument's own slot.
    unsealed: bool,
    /// Where the first variadic argument is, by its displacement from BP:
    /// past the last parameter's slot.
    variadic: Option<i64>,
    /// The `va_list` of a function whose convention keeps a register save area.
    va: Option<VaList>,
    /// `-g`'s frame variables, each with the function declaring it.
    variables: Vec<(String, DebugVariable)>,
    /// The arguments `-g` names that the debug format cannot say are in their
    /// register until stored: each is stored to a frame cell at the entry
    /// (when the format can say it, none is).
    homed: BTreeSet<usize>,
    /// The cell each of those was stored to, by argument.
    homes: IndexMap<usize, i64>,
}

impl Selector<'_, '_, '_> {
    /// Whether a symbol is reached from the instruction pointer, so that no
    /// address adds a register to it.
    fn pc_relative(&self) -> bool {
        self.pc_relative
    }

    /// The register file of the target being compiled for.
    pub(crate) fn regs(&self) -> Regs {
        self.regs
    }

    fn body(
        &mut self,
        name: &str,
        convention: &Convention,
    ) -> Result<LirBody, Unselected> {
        let regs = self.regs();
        let function = self.function;
        if let (Some(&last), Some(&Parameter::Cell(disp))) =
            (function.parameters().last(), convention.parameters.last())
        {
            self.variadic = Some(disp + slot(self.arch, size_of(self.module, &self.layout, function.value(last).ty)?));
        }
        // Only what execution can reach is selected, as LLVM's code generator
        // drops unreachable blocks.
        // A landing pad is entered by the runtime, not by an edge.
        let pads = self.pads();
        let mut work: Vec<BlockId> =
            std::iter::once(function.entry().expect("a body")).chain(pads.iter().copied()).collect();
        while let Some(block) = work.pop() {
            if self.reachable.insert(block) {
                work.extend(self.successors(block));
            }
        }
        let layout: Vec<BlockId> =
            function.layout().iter().copied().filter(|block| self.reachable.contains(block)).collect();
        let layout = &layout[..];
        let mut at = 0;
        let mut block_at = IndexMap::default();
        let mut reach = BTreeSet::new();
        let (group_of, capacity) = self.alloca_groups(layout);
        let mut homes = IndexMap::<usize, i64>::default();
        // Every alloca whose address is exposed, in one pass: the scan for each
        // asked the whole body of it.
        let exposed = llrm_analysis::frameescape::exposed_allocas(function, |inst, _| self.marker(inst));
        // An object lies on its type's alignment, or its size's largest power
        // of two where the front end typed it as bytes, at most the stack slot
        // or where the function keeps the stack, which is wider: a local
        // `double[4]` at 4 mod 8 costs a 486 3 clocks an access (nbody -O2:
        // 18,404), and so does a `long[8]` at 2 mod 4.
        let kept = self.callee_facts.object_alignment(self.arch, name);
        let mut align_of = IndexMap::<usize, i64>::default();
        for &block in layout {
            for inst in function.iter_block(block) {
                if let (&Opcode::Alloca { allocated, align: wanted, .. }, Some(size)) =
                    (&function.instruction(inst).opcode, self.alloca_bytes(inst))
                {
                    let align = natural_align(&self.module.context.types, &self.layout, allocated)
                        .max(size & size.wrapping_neg())
                        .min(kept.max(i64::from(self.arch.stack_slot_bytes())))
                        .max(1);
                    // The declared alignment wins over the natural one; above
                    // what the frame keeps the stack aligned to, the frame
                    // realigns the stack pointer.
                    let align = align.max(wanted.map_or(0, |one| one as i64));
                    let widest = align_of.entry(group_of[&inst]).or_insert(1);
                    *widest = (*widest).max(align);
                }
            }
        }
        let order: Vec<(usize, i64)> = align_of.into_iter().collect();
        // An object that needs more alignment than the one above it leaves a
        // gap; a later, smaller one takes it.
        let mut holes = Vec::<(i64, i64)>::new();
        for (group, align) in order {
            self.alloca_align = self.alloca_align.max(align);
            let size = capacity[group];
            let fit = holes.iter().position(|&(low, high)| (high - size).div_euclid(align) * align >= low);
            let disp = if let Some(at) = fit {
                let (low, high) = holes.remove(at);
                let disp = (high - size).div_euclid(align) * align;
                if disp + size < high {
                    holes.insert(at, (disp + size, high));
                }
                if low < disp {
                    holes.insert(at, (low, disp));
                }
                disp
            } else {
                let above = -self.depth;
                self.depth = (self.depth + size + align - 1).div_euclid(align) * align;
                if -self.depth + size < above {
                    holes.push((-self.depth + size, above));
                }
                -self.depth
            };
            self.extents.push((disp, size));
            // The pin realigns where `MaxAlignment > StackAlignment`
            // (https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/include/llvm/CodeGen/MachineFrameInfo.h#L641),
            // DEVIATE OA-1 (owner x86-m32, exit: x86-m32's sysv32
            // stack_alignment = 16 lands, then the pin's threshold
            // is this value): the threshold is the target's stack
            // alignment, at least two slots. The m32 native
            // alignment is 4, and the pin's rule would realign
            // every 8-aligned double or i64 local the frame lays on its own
            // alignment (the 486 clocks): +775 B in fcmp_all -O0.
            if self.arch.can_realign_stack()
                && align > self.arch.stack_alignment().max(2 * i64::from(self.arch.stack_slot_bytes()))
            {
                self.over_aligned.push((disp, align));
            }
            homes.insert(group, disp);
        }
        for &block in layout {
            block_at.insert(block, at);
            for inst in function.iter_block(block) {
                self.ats.insert(inst, at);
                at += 1;
                if let (Opcode::Alloca { .. }, Some(size)) =
                    (&function.instruction(inst).opcode, self.alloca_bytes(inst))
                {
                    let disp = homes[&group_of[&inst]];
                    let address = function.instruction(inst).result.expect("an address");
                    self.pointers.insert(address, Pointer::Frame { disp, index: None, scale: 1, home: Some(disp) });
                    self.frame_objects.push((disp, size));
                    if exposed.contains(&address) {
                        reach.insert((disp, disp + size));
                    }
                }
            }
        }
        // A `byval` parameter's bytes are reached through its address: no call
        // or store spares them.
        for (index, place) in convention.parameters.iter().enumerate() {
            if let (Parameter::Bytes(disp), Some(ty)) =
                (place, byval_type(function.parameter_attrs.get(index).map_or(&[], Vec::as_slice)))
            {
                reach.insert((*disp, *disp + i64::from(byval_bytes(self.module, &self.layout, self.arch, ty)?)));
            }
        }
        self.private = crate::model::lir::outside(&reach);
        self.allocas = self.depth;
        // What `-g` says of each variable in memory, now that the allocas have
        // their cells.
        for record in function.debug_records() {
            if let llrm_mir::DebugWhat::Declare(address) = record.what {
                self.declare_variable(record.variable, address)?;
            }
        }
        if self.zeroed {
            let prezeroed = crate::backend::prezeroed::prezeroed(self.module, self.function);
            self.consumed.extend(prezeroed.iter());
        }
        for &block in layout {
            let from = block_at[&block];
            let terminator = function.terminator(block).expect("a terminator");
            if function.instruction(terminator).opcode == Opcode::Switch {
                let (default, cases) = self.cases(terminator);
                let mut leaving = from;
                for (index, &(_, target)) in cases.iter().enumerate() {
                    self.edge(block, target, leaving);
                    if index + 1 < cases.len() {
                        leaving = at;
                        at += 1;
                        self.chains.entry(terminator).or_default().push(leaving);
                    }
                }
                self.edge(block, default, leaving);
            } else if let Some(merge) = self.merged_condition(terminator) {
                let [_, Operand::Block(taken), Operand::Block(otherwise)] =
                    function.instruction(terminator).operands[..]
                else {
                    unreachable!("a branch")
                };
                merge.consumed(&mut self.consumed);
                self.merge_edges(block, terminator, &merge, from, Some(taken), Some(otherwise), &mut at);
                self.merges.insert(terminator, merge);
            } else {
                for successor in self.successors(block) {
                    self.edge(block, successor, from);
                }
            }
        }
        let entry = function.entry().expect("a body");
        let mut prologue = Vec::new();
        let mut arrived: Vec<(Held, RegId)> = Vec::new();
        for (index, (&parameter, place)) in function.parameters().iter().zip(&convention.parameters).enumerate() {
            // Only a used argument is loaded, as a DAG has no node for an
            // unused one; one `-g` names and a debug format
            // cannot follow in its register is stored to its cell whether the
            // code reads it or not.
            if function.users(parameter).is_empty()
                && function.calling_convention != llrm_mir::opcode::X86_INTR
                && !self.homed.contains(&index)
            {
                continue;
            }
            let ty = function.value(parameter).ty;
            let disp = match place {
                // Its own bytes are the stack's: the value is their address,
                // and the body reaches the frame through it.
                Parameter::Bytes(disp) => {
                    self.pointers.insert(parameter, Pointer::Frame { disp: *disp, index: None, scale: 1, home: None });
                    self.unsealed = true;
                    continue;
                }
                Parameter::Cell(disp) => {
                    self.in_cells.insert(parameter);
                    *disp
                }
                // It arrives in registers: an instruction at entry delivers
                // each value in its register.
                Parameter::Registers(registers) => {
                    // A pair holds two halves: an i64's dwords, a far pointer's
                    // offset and selector, or a long's words.
                    let width = if registers.len() == 1 { self.width(ty)? } else { registers[0].size() as u32 };
                    let mut halves = Vec::new();
                    for &register in registers {
                        let own = if registers.len() == 1 {
                            Held { value: self.value(parameter), width, offset: 0 }
                        } else {
                            self.fresh_held(width)
                        };
                        arrived.push((own, regs.named(register, i64::from(width))));
                        halves.push(own);
                        if registers.len() == 1 && self.homed.contains(&index) {
                            // Below the allocas, where the frame has room: a
                            // cell of its own for the value, written at
                            // the entry and never read by the code (`volatile`:
                            // no pass takes it for
                            // a dead store).
                            self.depth += i64::from(width);
                            self.allocas = self.depth;
                            let disp = -self.depth;
                            self.extents.push((disp, i64::from(width)));
                            self.homes.insert(index, disp);
                            let what = semantics(
                                Operation::Move,
                                "mov",
                                vec![Loc::Mem(frame(disp, width))],
                                vec![Loc::Held(own)],
                            );
                            prologue.push(Arc::new(Insn { volatile: true, ..(*insn(block_at[&entry], what)).clone() }));
                        }
                    }
                    if let [low, high] = halves[..] {
                        if self.is_wide(ty) {
                            self.wides.insert(parameter, (low, high));
                        } else if self.is_far(ty) {
                            self.fars.insert(parameter, (Some(low), high));
                        } else {
                            let into = Held { value: self.value(parameter), width: 4, offset: 0 };
                            self.joined(into, low, high, block_at[&entry], &mut prologue);
                        }
                    }
                    continue;
                }
            };
            // An interrupt handler's one parameter is the address of the
            // registers it saved.
            if function.calling_convention == llrm_mir::opcode::X86_INTR {
                self.pointers.insert(parameter, Pointer::Frame { disp, index: None, scale: 1, home: None });
                self.unsealed = true;
                continue;
            }
            if self.is_float(ty) {
                let (held, size) = (Held { value: self.value(parameter), width: FLOAT, offset: 0 }, self.size(ty)?);
                self.float_loaded(
                    held,
                    "fld",
                    Pointer::Frame { disp, index: None, scale: 1, home: None },
                    size,
                    false,
                    block_at[&entry],
                    &mut prologue,
                );
                continue;
            }
            if self.is_far(function.value(parameter).ty) {
                let (offset, selector) = self.far_loaded(
                    Pointer::Frame { disp, index: None, scale: 1, home: None },
                    false,
                    block_at[&entry],
                    &mut prologue,
                );
                self.fars.insert(parameter, (Some(offset), selector));
                continue;
            }
            // Its low dword at the lower address.
            if self.is_wide(ty) {
                let (low, high) = (self.fresh_held(4), self.fresh_held(4));
                for (held, by) in [(low, 0), (high, 4)] {
                    prologue.push(insn(
                        block_at[&entry],
                        semantics(Operation::Move, "mov", vec![Loc::Held(held)], vec![Loc::Mem(frame(disp + by, 4))]),
                    ));
                }
                self.wides.insert(parameter, (low, high));
                continue;
            }
            let width = self.width(function.value(parameter).ty)?;
            let held = Held { value: self.value(parameter), width, offset: 0 };
            let what = semantics(Operation::Move, "mov", vec![Loc::Held(held)], vec![Loc::Mem(frame(disp, width))]);
            prologue.push(insn(block_at[&entry], what));
        }
        let (_, _, is_variadic) = self.module.signature(function.ty);
        let described = self::entry(self.arch, function.calling_convention, is_variadic);
        if let Some(one) = described.filter(|one| is_variadic && one.va_list.as_deref() == Some("sysv-amd64")) {
            // The unnamed argument registers are stored at entry in a register
            // save area, one quadword each; the list `va_start`
            // makes names the area and the first unnamed stack argument.
            let named: usize = convention
                .parameters
                .iter()
                .map(|place| if let Parameter::Registers(registers) = place { registers.len() } else { 0 })
                .sum();
            let slot_bytes = self.arch.stack_slot_bytes();
            let Pointer::Frame { disp: save, .. } = self.temporary(slot_bytes * one.argument_registers.len() as i64)
            else {
                unreachable!("a temporary is a frame cell")
            };
            for (index, name) in one.argument_registers.iter().enumerate().skip(named) {
                let held = self.fresh_held(slot_bytes as u32);
                arrived.push((held, regs.named(llrm_x86::calling::register(name), slot_bytes)));
                let what = semantics(
                    Operation::Move,
                    "mov",
                    vec![Loc::Mem(frame(save + slot_bytes * index as i64, slot_bytes as u32))],
                    vec![Loc::Held(held)],
                );
                prologue.push(Arc::new(Insn { volatile: true, ..(*insn(block_at[&entry], what)).clone() }));
            }
            let registers = slot_bytes * one.argument_registers.len() as i64;
            self.va = Some(VaList {
                save,
                gp_offset: slot_bytes * named as i64,
                fp_offset: registers,
                overflow: convention.stack_arguments,
            });
            self.unsealed = true;
        }
        if !arrived.is_empty() {
            let at = block_at[&entry];
            let what = semantics(Operation::Nothing, "", vec![], vec![]);
            prologue.insert(
                0,
                Arc::new(Insn {
                    defines: arrived.iter().map(|(held, _)| held.value).collect(),
                    delivers: arrived,
                    ..Insn::new(at, Some((at, at)), Some(what), vec![], vec![])
                }),
            );
        }
        for &block in layout {
            for inst in function.iter_block(block) {
                self.fuse(block, inst);
                self.covered_by_pattern(inst, &block_at, convention);
                self.narrowed(inst);
                self.pair(inst);
            }
            self.phis_from(block)?;
        }
        // Selected in reverse postorder, so every definition before its
        // readers, as a folded address must be; laid out as the function is.
        // A pad's blocks come after what the entry reaches: its code reads
        // nothing the entry's code made but memory.
        let mut order = Vec::new();
        let mut seen = BTreeSet::new();
        for root in std::iter::once(entry).chain(pads.iter().copied()) {
            if !seen.insert(root) {
                continue;
            }
            let (mut finished, mut stack) = (Vec::new(), vec![(root, 0)]);
            while let Some((block, next)) = stack.pop() {
                let successors = self.successors(block);
                match successors.get(next) {
                    Some(&one) => {
                        stack.push((block, next + 1));
                        if seen.insert(one) {
                            stack.push((one, 0));
                        }
                    }
                    None => finished.push(block),
                }
            }
            order.extend(finished.into_iter().rev());
        }
        let mut made: IndexMap<BlockId, Vec<Block>> = IndexMap::default();
        for &block in &order {
            self.current = Some(block);
            let blocks = made.entry(block).or_default();
            let mut insns = if block == entry { std::mem::take(&mut prologue) } else { Vec::new() };
            let mut phis = Vec::new();
            for inst in function.iter_block(block) {
                let instruction = function.instruction(inst);
                if instruction.opcode == Opcode::Phi && (self.is_far(instruction.ty) || self.is_wide(instruction.ty)) {
                    let result = instruction.result.expect("a phi's value");
                    let (low, high) = match self.fars.get(&result) {
                        Some(&(Some(offset), selector)) => (offset, selector),
                        _ => self.wides[&result],
                    };
                    for (half, one) in [(low, 0), (high, 1)] {
                        let incoming = self.incoming_by(inst, |selector, inst, from, _| {
                            let pair = selector.pair_phi_inputs[&(inst, from)];
                            if one == 0 { pair.0 } else { pair.1 }
                        })?;
                        phis.push(Phi { result: half.value, incoming });
                    }
                    continue;
                }
                if instruction.opcode == Opcode::Phi {
                    let result = instruction.result.expect("a phi's value");
                    let incoming = self.incoming(inst)?;
                    self.width(instruction.ty)?;
                    phis.push(Phi { result: self.value(result), incoming });
                    continue;
                }
                if instruction.opcode.is_terminator() {
                    insns.extend(self.pending.swap_remove(&block).unwrap_or_default());
                    let start = insns.len();
                    self.pair_copies(block, self.ats[&inst], &mut insns)?;
                    insns.splice(start..start, std::mem::take(&mut self.materialized));
                }
                if instruction.opcode == Opcode::Switch && instruction.flags.contains(llrm_mir::opcode::Flags::TABLE) {
                    self.table_switch(
                        inst,
                        &block_at,
                        block_at[&block],
                        std::mem::take(&mut insns),
                        std::mem::take(&mut phis),
                        blocks,
                    )?;
                    break;
                }
                if instruction.opcode == Opcode::Switch {
                    self.switch(
                        inst,
                        &block_at,
                        block_at[&block],
                        std::mem::take(&mut insns),
                        std::mem::take(&mut phis),
                        blocks,
                    )?;
                    break;
                }
                if self.merges.contains_key(&inst) {
                    self.merged(
                        inst,
                        &block_at,
                        block_at[&block],
                        std::mem::take(&mut insns),
                        std::mem::take(&mut phis),
                        blocks,
                    )?;
                    break;
                }
                let start = insns.len();
                self.scratch = 0;
                self.instruction(inst, &block_at, &mut insns, convention)?;
                insns.splice(start..start, std::mem::take(&mut self.materialized));
            }
            self.scratch = 0;
            let terminator = function.terminator(block).expect("a terminator");
            if function.instruction(terminator).opcode == Opcode::Switch || self.merges.contains_key(&terminator) {
                continue;
            }
            let mut succ: Vec<i64> = Vec::new();
            for one in self.successors(block) {
                if !succ.contains(&block_at[&one]) {
                    succ.push(block_at[&one]);
                }
            }
            blocks.push(
                LirBlock { succ: succ.into(), phis: phis.into(), ..LirBlock::new(block_at[&block], insns) }.into(),
            );
        }
        for block in made.values_mut().flatten() {
            for phi in block.phis.iter_mut() {
                for (_, value) in &mut phi.incoming {
                    *value = self.stand_ins.get(value).copied().unwrap_or(*value);
                }
            }
        }
        let cold = self.cold(&order);
        let odds = self.odds(&made, &block_at);
        let blocks = layout
            .iter()
            .flat_map(|block| {
                let chain = made.swap_remove(block).unwrap_or_default();
                chain.into_iter().map(|one| LirBlock { cold: cold.contains(block), ..one.into_inner() })
            })
            .collect();
        let blocks = self.widen(combined::combined(
            regs,
            self.arch.object().bitness,
            self.unread_halves_dropped(blocks),
            self.cpu,
            self.compiled.rules(),
        ))?;
        let (blocks, root) = self.rooted(blocks, block_at[&entry], pads.first().map(|pad| block_at[pad]), at);
        let mut body = LirBody::new(name, root, blocks, IndexMap::default(), self.pins.clone());
        body.bits = self.arch.object().bitness;
        body.registers = Some(llrm_lir::registers::Regs(self.arch.registers()));
        body.float_stack = self.arch.float_stack();
        body.sealed_arguments = !self.unsealed;
        body.inputs = self.inputs.clone();
        body.ordered = true;
        body.loop_trip_counts = self.trip_counts(&block_at);
        body.odds = odds;
        body.frequencies = Some(crate::analysis::frequency::Frequency::over(&body, &body.blocks).table());
        Ok(body)
    }

    /// `BranchProbabilityInfo` over the LIR blocks each MIR block became
    /// (`MachineBranchProbabilityInfo` from the IR's, as SelectionDAG builds
    /// it): a branch takes its MIR edges', shared out among the successors it
    /// has.
    fn odds(
        &self,
        made: &IndexMap<BlockId, Vec<Block>>,
        block_at: &IndexMap<BlockId, i64>,
    ) -> BlockOdds {
        let bpi = llrm_analysis::bpi::BranchProbabilityInfo::of(
            llrm_analysis::bpi::Module {
                context: &self.module.context,
                declarations: &self.module.globals,
                metadata: &self.module.metadata,
                layout: &self.layout,
            },
            self.function,
        );
        let mut odds = BlockOdds::default();
        // A branch on a tree of compares is several branches; the probabilities
        // of the one are shared out among them as FindMergedConditions does,
        // so that the chain leaves by each target with the probability the
        // branch gave it.
        let mut merged: IndexMap<(i64, i64), f64> = IndexMap::default();
        for block in made.keys() {
            let terminator = self.function.terminator(*block).expect("a terminator");
            let Some(merge) = self.merges.get(&terminator) else { continue };
            let [_, Operand::Block(taken), Operand::Block(otherwise)] =
                self.function.instruction(terminator).operands[..]
            else {
                continue;
            };
            let (on_taken, on_otherwise) = (
                bpi.get_edge_probability_to(self.function, *block, taken).to_f64(),
                bpi.get_edge_probability_to(self.function, *block, otherwise).to_f64(),
            );
            let chain = self.chains.get(&terminator).cloned().unwrap_or_default();
            merged_odds(
                merge,
                block_at[block],
                [block_at[&taken], block_at[&otherwise]],
                [on_taken, on_otherwise],
                &mut chain.iter().copied(),
                &mut merged,
            );
        }
        for (block, chain) in made {
            let taken: IndexMap<i64, f64> = self
                .successors(*block)
                .into_iter()
                .map(|to| (block_at[&to], bpi.get_edge_probability_to(self.function, *block, to).to_f64()))
                .collect();
            // An edge within the chain, as a switch's compares make, carries
            // what the block's own MIR edges do not.
            for one in chain {
                if one.succ.len() < 2 {
                    continue;
                }
                if one.succ.iter().all(|to| merged.contains_key(&(one.at, *to))) {
                    let total: f64 = one.succ.iter().map(|to| merged[&(one.at, *to)]).sum();
                    if total > 0.0 {
                        for to in &one.succ {
                            odds.taken.insert(
                                (one.at, *to),
                                (merged[&(one.at, *to)] / total * BlockOdds::CERTAIN).round().min(f64::from(u32::MAX))
                                    as u32,
                            );
                        }
                        continue;
                    }
                }
                let known: f64 = one.succ.iter().filter_map(|to| taken.get(to)).sum();
                let inner = one.succ.iter().filter(|to| !taken.contains_key(*to)).count();
                let weight = |to: &i64| taken.get(to).copied().unwrap_or((1.0 - known).max(0.0) / inner.max(1) as f64);
                let total: f64 = one.succ.iter().map(weight).sum();
                if total <= 0.0 {
                    continue;
                }
                for to in &one.succ {
                    odds.taken.insert(
                        (one.at, *to),
                        (weight(to) / total * BlockOdds::CERTAIN).round().min(f64::from(u32::MAX)) as u32,
                    );
                }
            }
        }
        odds
    }

    /// Each loop's header and constant trips, as `induction` proves them.
    fn trip_counts(
        &self,
        block_at: &IndexMap<BlockId, i64>,
    ) -> Vec<(i64, i64)> {
        let unit = Unit::of(self.module, &self.layout, self.function)
            .with_spaces(self.spaces)
            .with_registers(&self.registers)
            .with_shape(&self.shape);
        let exposed = llrm_analysis::memory::exposed_frames(&unit);
        let unit = unit.with_exposed(&exposed);
        proven_trips(&unit, &self.shape, &self.registers, |block| block_at.get(&block).copied())
    }

    /// Blocks from which every path ends in `unreachable`, as the old
    /// route's noreturn::cold finds those ending in a terminal call: a least
    /// fixed point, so a loop that never exits is not cold, and none is
    /// when the entry is.
    fn cold(
        &self,
        blocks: &[BlockId],
    ) -> BTreeSet<BlockId> {
        let function = self.function;
        let mut found = BTreeSet::new();
        let mut changed = true;
        while changed {
            changed = false;
            for &block in blocks {
                let ends = match function.instruction(function.terminator(block).expect("a terminator")).opcode {
                    Opcode::Unreachable => true,
                    Opcode::Ret => false,
                    _ => {
                        let successors = self.successors(block);
                        !successors.is_empty() && successors.iter().all(|one| found.contains(one))
                    }
                };
                if ends && found.insert(block) {
                    changed = true;
                }
            }
        }
        if found.contains(&function.entry().expect("a body")) { BTreeSet::new() } else { found }
    }

    /// A comparison whose only reader is its block's branch stays flags.
    fn fuse(
        &mut self,
        block: BlockId,
        inst: InstId,
    ) {
        let function = self.function;
        let instruction = function.instruction(inst);
        match instruction.opcode {
            Opcode::ICmp(_) => {}
            // A branch reads one condition of the flags.
            Opcode::FCmp(predicate)
                if float_conditions(predicate).is_some_and(|(_, test)| matches!(test, Test::One(_))) => {}
            // `X86TargetLowering::LowerBRCOND` tests a boolean truncation's low
            // bit (`TEST8ri`, X86InstrArithmetic.td#L1330): `test x, 1`, not
            // an `and` made first.
            Opcode::Cast(CastOp::Trunc)
                if self.types().int_bits(instruction.ty) == Some(1)
                    && function.operand_type(&self.module.context, instruction.operands[0]).is_some_and(|ty| {
                        self.types().int_bits(ty).is_some_and(|bits| bits <= 32)
                            && !self.is_wide(ty)
                            && !self.is_far(ty)
                    }) => {}
            _ => return,
        }
        let result = instruction.result.expect("a comparison's value");
        // A conditional move reads the flags where it stands: its comparison is
        // made there.
        if let Some(only) = function.users(result).only()
            && function.instruction(only.user).opcode == Opcode::Select
            && function.instruction(only.user).operands.first() == Some(&Operand::Value(result))
            && function.parent(only.user) == Some(block)
            && matches!(instruction.opcode, Opcode::ICmp(_))
        {
            self.fused.insert(inst);
            return;
        }
        if let Some(only) = function.users(result).only()
            && function.terminator(block) == Some(only.user)
            && function.instruction(only.user).opcode == Opcode::Br
            // A call's flags are read where the call leaves them: a compare
            // with anything between it and the branch is not fused.
            && (function.next_in_block(inst) == Some(only.user) || !self.reads_call_flags(inst))
        {
            self.fused.insert(inst);
        }
    }

    /// Whether the comparison `inst` reads the flags a call returns.
    fn reads_call_flags(
        &self,
        inst: InstId,
    ) -> bool {
        let function = self.function;
        let Some(&Operand::Value(value)) = function.instruction(inst).operands.first() else { return false };
        let ValueDef::Instruction(call) = function.value(value).def else { return false };
        let Some(&Operand::Constant(callee)) = function.instruction(call).operands.last() else { return false };
        let ConstantKind::Global(global) = self.module.context.get(callee).kind else { return false };
        let name = self.module.global(global).name.as_deref().unwrap_or_default();
        llrm_qbruntime::flags_result(name.strip_prefix(crate::hir::mir::RUNTIME).unwrap_or(name))
    }

    /// A dword load read only through its words is those words loaded, as
    /// the old route's narrow selects: `trunc` reads the low word, `trunc`
    /// of a shift right by 16 the high.
    fn narrowed(
        &mut self,
        inst: InstId,
    ) {
        let function = self.function;
        let instruction = function.instruction(inst);
        if !matches!(instruction.opcode, Opcode::Load { volatile: false, .. })
            || self.types().int_bits(instruction.ty) != Some(32)
        {
            return;
        }
        let Some(loaded) = instruction.result else { return };
        let word = |reader: InstId| {
            let reading = function.instruction(reader);
            (reading.opcode == Opcode::Cast(CastOp::Trunc) && self.types().int_bits(reading.ty) == Some(16))
                .then(|| reading.result)
                .flatten()
        };
        let mut halves = Vec::new();
        let mut readers = Vec::new();
        for one in function.users(loaded) {
            let reading = function.instruction(one.user);
            if let Some(result) = word(one.user) {
                halves.push((0, result));
                readers.push(one.user);
                continue;
            }
            let high = matches!(
                reading.opcode,
                Opcode::Binary(BinaryOp::LShr | BinaryOp::AShr)
            )
                && one.index == 0
                && self.constant(reading.operands[1], 4) == Some(16);
            let Some(shifted) = reading.result.filter(|_| high) else { return };
            let Some(only) = function.users(shifted).only() else { return };
            let Some(result) = word(only.user) else { return };
            halves.push((2, result));
            readers.extend([one.user, only.user]);
        }
        if !halves.is_empty() {
            self.words.insert(inst, halves);
            self.consumed.extend(readers);
        }
    }

    /// A quotient and a remainder of the same operands in one block are
    /// one division, which leaves both, as the old route's divmod is.
    fn pair(
        &mut self,
        inst: InstId,
    ) {
        let function = self.function;
        let instruction = function.instruction(inst);
        let partner = match instruction.opcode {
            Opcode::Binary(BinaryOp::SDiv) => BinaryOp::SRem,
            Opcode::Binary(BinaryOp::SRem) => BinaryOp::SDiv,
            Opcode::Binary(BinaryOp::UDiv) => BinaryOp::URem,
            Opcode::Binary(BinaryOp::URem) => BinaryOp::UDiv,
            _ => return,
        };
        if self.consumed.contains(&inst) || !matches!(self.types().int_bits(instruction.ty), Some(16 | 32 | 64)) {
            return;
        }
        if function.parent(inst).is_none() {
            return;
        }
        let mut later = std::iter::successors(function.next_in_block(inst), |&one| function.next_in_block(one));
        let found = later.find(|&one| {
            let other = function.instruction(one);
            other.opcode == Opcode::Binary(partner)
                && other.operands == instruction.operands
                && !self.consumed.contains(&one)
        });
        if let Some(one) = found {
            self.paired.insert(inst, function.instruction(one).result.expect("a result"));
            self.consumed.insert(one);
        }
    }

    /// Whether `value` is read once, by `user` in the block that defines it.
    fn only_reader(
        &self,
        value: ValueId,
        user: InstId,
    ) -> bool {
        let function = self.function;
        let ValueDef::Instruction(definition) = function.value(value).def else { return false };
        function.users(value).only().is_some_and(|only| only.user == user)
            && function.parent(definition) == function.parent(user)
    }

    /// Whether `value` is read once, by `user`, and is not live around a loop
    /// `user` is in (`only_reader`, for an argument or a value made elsewhere
    /// too): its register is free after `user`, so a two-address operation
    /// updates it in place and needs no copy.
    fn dies_at(
        &self,
        value: ValueId,
        user: InstId,
    ) -> bool {
        let function = self.function;
        if self.only_reader(value, user) {
            return true;
        }
        if !function.users(value).only().is_some_and(|only| only.user == user) {
            return false;
        }
        let Some(at) = function.parent(user).map(cfg::id) else { return false };
        let made = match function.value(value).def {
            ValueDef::Instruction(definition) => function.parent(definition).map(cfg::id),
            ValueDef::Argument(_) => None,
        };
        self.shape.loops.iter().all(|one| !one.body.contains(&at) || made.is_some_and(|made| one.body.contains(&made)))
    }

    /// Whether nothing after `from` and before `to`, in one block, may write
    /// memory.
    fn unwritten(
        &self,
        from: InstId,
        to: InstId,
    ) -> bool {
        let function = self.function;
        function.comes_before(from, to)
            && std::iter::successors(function.next_in_block(from), |&one| function.next_in_block(one))
                .take_while(|&one| one != to)
                .all(|one| !crate::backend::reads::effects(&self.module.context, &self.callees, function, one).writes)
    }

    /// Whether `inst` is a call of `llvm.lifetime.start` or `.end`.
    fn marker(
        &self,
        inst: InstId,
    ) -> bool {
        self.lifetime(inst).is_some()
    }

    /// The local a call of `llvm.lifetime.start` or `.end` is about.
    fn lifetime(
        &self,
        inst: InstId,
    ) -> Option<crate::backend::lifetimes::Marker> {
        let global = llrm_mir::memory::callee(&self.module.context, self.function, inst)?;
        let starts = match self.module.global(global).intrinsic()? {
            Intrinsic::LifetimeStart => true,
            Intrinsic::LifetimeEnd => false,
            _ => return None,
        };
        let Operand::Value(object) = *self.function.instruction(inst).operands.get(1)? else { return None };
        Some(crate::backend::lifetimes::Marker { object, starts })
    }

    /// The bytes an `alloca` reserves in the frame; none where its element
    /// count is a value, which is the stack's to make room for when it runs
    /// (`hook_dynamic_alloca`).
    fn alloca_bytes(
        &self,
        inst: InstId,
    ) -> Option<i64> {
        let instruction = self.function.instruction(inst);
        let Opcode::Alloca { allocated, .. } = instruction.opcode else { return None };
        let element = self.layout.alloc_size(self.types(), allocated) as i64;
        match instruction.operands.first() {
            None => Some(element),
            Some(&count) => self.constant(count, 8).map(|count| element * count.max(0)),
        }
    }

    /// Each alloca's frame slot, and each slot's bytes: locals never live
    /// together, by their lifetime markers, share one. A local with no markers
    /// has a slot of its own.
    fn alloca_groups(
        &self,
        layout: &[BlockId],
    ) -> (IndexMap<InstId, usize>, Vec<i64>) {
        let function = self.function;
        let positions: IndexMap<InstId, i64> = layout
            .iter()
            .flat_map(|&block| function.iter_block(block))
            .enumerate()
            .map(|(at, inst)| (inst, at as i64))
            .collect();
        // After a second return from `setjmp` a slot another local used holds
        // that local's value.
        let live = if llrm_mir::memory::calls_returns_twice(self.module, function) {
            llrm_mir::dense::IdMap::new()
        } else {
            crate::backend::lifetimes::intervals(function, layout, &positions, |inst| self.lifetime(inst)).live
        };
        let allocas: Vec<(InstId, i64)> = positions
            .keys()
            .filter_map(|&inst| match function.instruction(inst).opcode {
                Opcode::Alloca { .. } => self.alloca_bytes(inst).map(|size| (inst, size + size % 2)),
                _ => None,
            })
            .collect();
        let mut order: Vec<usize> = (0..allocas.len()).collect();
        order.sort_by_key(|&at| (-allocas[at].1, at));
        let mut colors: Vec<crate::backend::slots::Color> = Vec::new();
        let mut group_of = IndexMap::default();
        for at in order {
            let (inst, size) = allocas[at];
            let interval = function.instruction(inst).result.and_then(|object| live.get(&object));
            let color =
                interval.and_then(|interval| crate::backend::slots::choose(&colors, interval, size as u32, &[]));
            let color = color.unwrap_or_else(|| {
                colors.push((colors.len() as i64, size as u32, Vec::new()));
                colors.len() - 1
            });
            if let Some(interval) = interval {
                colors[color].2.push(interval.clone());
            } else {
                // Live throughout: it fits no other.
                colors[color]
                    .2
                    .push(
                        crate::analysis::intervals::Interval::new(
                            0,
                            vec![crate::analysis::intervals::Segment { start: i64::MIN, end: i64::MAX }],
                        ),
                    );
            }
            group_of.insert(inst, color);
        }
        (group_of, colors.iter().map(|one| i64::from(one.1)).collect())
    }

    /// Whether `inst` is a call of `llvm.lrint`.
    fn lrint(
        &self,
        inst: InstId,
    ) -> bool {
        let Some(&Operand::Constant(callee)) = self.function.instruction(inst).operands.last() else { return false };
        let ConstantKind::Global(global) = self.module.context.get(callee).kind else { return false };
        self.module
            .global(global)
            .name
            .as_deref()
            .is_some_and(
                |name| llrm_mir::intrinsics::is_reserved(name)
                    && matches!(
                        Intrinsic::named(name),
                        Some(Intrinsic::LRint | Intrinsic::LLRint)
                    ),
            )
    }

    /// What each phi in `block` reads that is no register -- a constant,
    /// an address -- made in the predecessor, before its terminator.
    fn phis_from(
        &mut self,
        block: BlockId,
    ) -> Result<(), Unselected> {
        let function = self.function;
        for inst in function.iter_block(block) {
            let instruction = function.instruction(inst);
            if instruction.opcode != Opcode::Phi {
                break;
            }
            if self.is_far(instruction.ty) || self.is_wide(instruction.ty) {
                self.pair_phi(inst);
                continue;
            }
            for pair in instruction.operands.chunks(2) {
                let [value, Operand::Block(from)] = *pair else { unreachable!("a phi's pairs") };
                if !self.reachable.contains(&from) || !self.successors(from).contains(&block) {
                    continue;
                }
                let at = self.ats[&function.terminator(from).expect("a terminator")];
                let mut made = Vec::new();
                let Some(held) = self.phi_input(value, instruction.ty, at, &mut made)? else { continue };
                self.pending.entry(from).or_default().extend(made);
                self.phi_inputs.insert((inst, from), held.value);
            }
        }
        Ok(())
    }

    /// What a phi reads that is no register, held; none for a value that is
    /// one.
    fn phi_input(
        &mut self,
        value: Operand,
        ty: TypeId,
        at: i64,
        made: &mut Vec<Arc<Insn>>,
    ) -> Result<Option<Held>, Unselected> {
        if let Operand::Value(one) = value
            && self.folded(one)?.is_none()
        {
            return Ok(None);
        }
        self.held(value, ty, at, made).map(Some)
    }

    /// A far or i64 phi as two, one per half: each input a pair its
    /// predecessor makes before its terminator, when the value it copies is
    /// selected.
    fn pair_phi(
        &mut self,
        inst: InstId,
    ) {
        let function = self.function;
        let instruction = function.instruction(inst);
        let block = function.parent(inst).expect("a placed phi");
        let width = if self.is_far(instruction.ty) { 2 } else { 4 };
        let (low, high) = (self.fresh_held(width), self.fresh_held(width));
        let result = instruction.result.expect("a phi's value");
        if width == 2 {
            self.fars.insert(result, (Some(low), high));
        } else {
            self.wides.insert(result, (low, high));
        }
        for pair in instruction.operands.chunks(2) {
            let [value, Operand::Block(from)] = *pair else { unreachable!("a phi's pairs") };
            if !self.reachable.contains(&from)
                || !self.successors(from).contains(&block)
                || self.pair_phi_inputs.contains_key(&(inst, from))
            {
                continue;
            }
            let (low, high) = (self.fresh_held(width), self.fresh_held(width));
            self.pair_inputs.entry(from).or_default().push((value, low, high));
            self.pair_phi_inputs.insert((inst, from), (low.value, high.value));
        }
    }

    /// The halves split phis' inputs from `block` are, once selected: what
    /// `block` makes of a constant before its terminator, and each input's
    /// stand-in renamed to them.
    fn pair_copies(
        &mut self,
        block: BlockId,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        for (value, low, high) in self.pair_inputs.swap_remove(&block).unwrap_or_default() {
            let (from_low, from_high) =
                if low.width == 2 { self.far(value, at, out)? } else { self.wide(value, at, out)? };
            self.stand_ins.extend([(low.value, from_low.value), (high.value, from_high.value)]);
        }
        Ok(())
    }

    /// Each LIR edge into the phi's block, and the register it brings.
    fn incoming(
        &mut self,
        inst: InstId,
    ) -> Result<Vec<(i64, u32)>, Unselected> {
        self.incoming_by(inst, |selector, inst, from, value| match (selector.phi_inputs.get(&(inst, from)), value) {
            (Some(&made), _) => made,
            (None, Operand::Value(one)) => selector.value(one),
            (None, _) => unreachable!("phis_from made every other input"),
        })
    }

    /// Each LIR edge into the phi's block, and the register `input` says
    /// the edge from `from` brings.
    fn incoming_by(
        &mut self,
        inst: InstId,
        input: impl Fn(&mut Self, InstId, BlockId, Operand) -> u32,
    ) -> Result<Vec<(i64, u32)>, Unselected> {
        let function = self.function;
        let instruction = function.instruction(inst);
        let block = function.parent(inst).expect("a placed phi");
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        for pair in instruction.operands.chunks(2) {
            let [value, Operand::Block(from)] = *pair else { unreachable!("a phi's pairs") };
            // A block that reaches this one by two edges is listed once per
            // edge. An edge execution never takes brings nothing.
            let Some(edges) = self.edges.get(&(from, block)).cloned() else { continue };
            if !seen.insert(from) {
                continue;
            }
            let held = input(self, inst, from, value);
            out.extend(edges.iter().map(|&at| (at, held)));
        }
        Ok(out)
    }

    /// The blocks `block` can leave for: a branch on a constant takes one.
    fn successors(
        &self,
        block: BlockId,
    ) -> llrm_mir::blocklist::BlockList {
        let function = self.function;
        let terminator = function.instruction(function.terminator(block).expect("a terminator"));
        match terminator.operands[..] {
            [condition @ Operand::Constant(_), Operand::Block(taken), Operand::Block(otherwise)]
                if terminator.opcode == Opcode::Br =>
            {
                std::iter::once(if self.constant(condition, 1) == Some(0) { otherwise } else { taken }).collect()
            }
            // The unwind edge is the runtime's, not the machine's.
            [.., Operand::Block(normal), Operand::Block(_), _] if matches!(terminator.opcode, Opcode::Invoke(_)) => {
                std::iter::once(normal).collect()
            }
            _ => function.successors(block),
        }
    }

    fn edge(
        &mut self,
        from: BlockId,
        to: BlockId,
        leaving: i64,
    ) {
        let ats = self.edges.entry((from, to)).or_default();
        if !ats.contains(&leaving) {
            ats.push(leaving);
        }
    }

    /// A switch's default, and each case that goes elsewhere.
    fn cases(
        &self,
        inst: InstId,
    ) -> (BlockId, Vec<(Operand, BlockId)>) {
        let operands = &self.function.instruction(inst).operands;
        let Operand::Block(default) = operands[1] else { unreachable!("a switch's default") };
        let cases = operands[2..]
            .chunks(2)
            .filter_map(|pair| match *pair {
                [value, Operand::Block(target)] if target != default => Some((value, target)),
                _ => None,
            })
            .collect();
        (default, cases)
    }

    /// The branch `inst`'s condition as a tree of `and`s (or of `or`s) of
    /// integer compares each read only by its parent, all from its own block,
    /// as LLVM's FindMergedConditions takes a condition apart. A call's
    /// flags must be read beside the call, so a compare of a call's value
    /// is left whole.
    fn merged_condition(
        &self,
        inst: InstId,
    ) -> Option<Merge> {
        let function = self.function;
        let branch = function.instruction(inst);
        let [condition, Operand::Block(taken), Operand::Block(otherwise)] = branch.operands[..] else {
            return None;
        };
        if branch.opcode != Opcode::Br || taken == otherwise {
            return None;
        }
        match self.merge_of(function.parent(inst)?, condition, inst, None, 0)? {
            Merge::Leaf(_) => None,
            tree => Some(tree),
        }
    }

    /// `operand`, read by `reader` alone, as a node of the tree: an `and` or
    /// `or` of the kind `within` (any at the root), or a compare.
    fn merge_of(
        &self,
        block: BlockId,
        operand: Operand,
        reader: InstId,
        within: Option<bool>,
        depth: usize,
    ) -> Option<Merge> {
        // The pin recurses without a bound; a body with a condition this deep
        // keeps it whole.
        const MAX_DEPTH: usize = 64;
        let function = self.function;
        let Operand::Value(value) = operand else { return None };
        let ValueDef::Instruction(def) = function.value(value).def else { return None };
        if function.parent(def) != Some(block) || !function.users(value).only().is_some_and(|only| only.user == reader)
        {
            return None;
        }
        let instruction = function.instruction(def);
        let operands = &instruction.operands;
        // `m_LogicalAnd` and `m_LogicalOr`: the two operands, for an `and` or
        // `or` of them or for the `select` form of either.
        let one = |operand: Operand, value: u128| {
            matches!(
                operand,
                Operand::Constant(id) if self.module.context.get(id).kind == ConstantKind::Int(value)
            )
        };
        let (conjunction, first, second) = match instruction.opcode {
            Opcode::Binary(BinaryOp::And) => (true, operands[0], operands[1]),
            Opcode::Binary(BinaryOp::Or) => (false, operands[0], operands[1]),
            Opcode::Select if one(operands[1], 1) => (false, operands[0], operands[2]),
            Opcode::Select if one(operands[2], 0) => (true, operands[0], operands[1]),
            Opcode::ICmp(_) => {
                let narrow = operands
                    .iter()
                    .all(
                        |&one| {
                            let ty = function.operand_type(&self.module.context, one).expect("a typed operand");
                            matches!(self.types().int_bits(ty), Some(8 | 16 | 32))
                                || matches!(self.types().get(ty), Type::Pointer(0))
                        },
                    );
                let called = operands
                    .iter()
                    .any(
                        |&one| matches!(
                            one,
                            Operand::Value(value) if matches!(function.value(value).def, ValueDef::Instruction(def) if matches!(function.instruction(def).opcode, Opcode::Call(_)))
                        ),
                    );
                return (narrow && !called).then_some(Merge::Leaf(def));
            }
            _ => return None,
        };
        // A node of the other kind is a leaf of the pin's, a branch on its
        // value; the whole condition is kept whole here.
        if within.is_some_and(|kind| kind != conjunction) || depth >= MAX_DEPTH {
            return None;
        }
        Some(Merge::Node {
            conjunction,
            join: def,
            left: Box::new(self.merge_of(block, first, def, Some(conjunction), depth + 1)?),
            right: Box::new(self.merge_of(block, second, def, Some(conjunction), depth + 1)?),
        })
    }

    /// The edges of a merged condition's blocks, a block of `chains` for the
    /// second operand of each node: where `merge`, started in `cur`, goes to
    /// `taken` or `otherwise` (a block `merge` makes, None). LLVM's
    /// FindMergedConditions.
    #[allow(clippy::too_many_arguments)]
    fn merge_edges(
        &mut self,
        block: BlockId,
        terminator: InstId,
        merge: &Merge,
        cur: i64,
        taken: Option<BlockId>,
        otherwise: Option<BlockId>,
        at: &mut i64,
    ) {
        match merge {
            Merge::Leaf(_) => {
                for target in [taken, otherwise].into_iter().flatten() {
                    self.edge(block, target, cur);
                }
            }
            Merge::Node { conjunction, left, right, .. } => {
                let next = *at;
                *at += 1;
                self.chains.entry(terminator).or_default().push(next);
                if *conjunction {
                    self.merge_edges(block, terminator, left, cur, None, otherwise, at);
                } else {
                    self.merge_edges(block, terminator, left, cur, taken, None, at);
                }
                self.merge_edges(block, terminator, right, next, taken, otherwise, at);
            }
        }
    }

    /// A branch on a tree of compares as a compare and a branch each: a node's
    /// first operand leaves for its second's block, or for the target it alone
    /// decides.
    fn merged(
        &mut self,
        inst: InstId,
        block_at: &IndexMap<BlockId, i64>,
        from: i64,
        insns: Vec<Arc<Insn>>,
        phis: Vec<Phi>,
        blocks: &mut Vec<Block>,
    ) -> Result<(), Unselected> {
        let at = self.ats[&inst];
        let merge = self.merges[&inst].clone();
        let [_, Operand::Block(taken), Operand::Block(otherwise)] = self.function.instruction(inst).operands[..] else {
            unreachable!("a branch")
        };
        let chain = self.chains[&inst].clone();
        let mut first = Some((insns, phis));
        self.merged_blocks(
            &merge,
            at,
            from,
            block_at[&taken],
            block_at[&otherwise],
            &mut chain.iter().copied(),
            &mut first,
            blocks,
        )
    }

    /// The blocks of `merge` started in `cur`, in the order of `merge_edges`:
    /// `first` is what block `from` holds before the compare, which only the
    /// leftmost leaf's block takes.
    #[allow(clippy::too_many_arguments)]
    fn merged_blocks(
        &mut self,
        merge: &Merge,
        at: i64,
        cur: i64,
        taken: i64,
        otherwise: i64,
        chain: &mut impl Iterator<Item = i64>,
        first: &mut Option<(Vec<Arc<Insn>>, Vec<Phi>)>,
        blocks: &mut Vec<Block>,
    ) -> Result<(), Unselected> {
        match merge {
            Merge::Leaf(compare) => {
                let (mut insns, phis) = first.take().unwrap_or_default();
                let start = insns.len();
                let Test::One(code) = self.compare(*compare, at, &mut insns)? else {
                    unreachable!("an integer compare is one condition")
                };
                // An address the compare reads is made in the leaf's block,
                // before it: left in `materialized` it would
                // land after the branch, in the next block.
                insns.splice(start..start, std::mem::take(&mut self.materialized));
                insns.push(insn(
                    at,
                    Semantics { target: Some(taken), ..semantics(Operation::Branch, code, vec![], vec![]) },
                ));
                blocks.push(
                    LirBlock { succ: vec![taken, otherwise].into(), phis: phis.into(), ..LirBlock::new(cur, insns) }
                        .into(),
                );
                Ok(())
            }
            Merge::Node { conjunction, left, right, .. } => {
                let next = chain.next().expect("a block for each node");
                let (left_taken, left_otherwise) = if *conjunction { (next, otherwise) } else { (taken, next) };
                self.merged_blocks(left, at, cur, left_taken, left_otherwise, chain, first, blocks)?;
                self.merged_blocks(right, at, next, taken, otherwise, chain, first, blocks)
            }
        }
    }

    /// A switch the middle end made a table of: the index, in a register of
    /// the pointer's width, picks the block from a table of code addresses.
    /// Each case is a block of its own, as the index's value, so the table's
    /// cell is `$J` plus the index times the address's bytes (a 16-bit index
    /// is doubled first: only the 386's 32-bit addressing scales).
    fn table_switch(
        &mut self,
        inst: InstId,
        block_at: &IndexMap<BlockId, i64>,
        from: i64,
        mut insns: Vec<Arc<Insn>>,
        phis: Vec<Phi>,
        blocks: &mut Vec<Block>,
    ) -> Result<(), Unselected> {
        let at = self.ats[&inst];
        let operands = self.function.instruction(inst).operands.clone();
        let ty = self.function.operand_type(&self.module.context, operands[0]).expect("a typed value");
        let targets: Vec<i64> = operands[2..]
            .chunks(2)
            .map(|pair| match pair[1] {
                Operand::Block(target) => block_at[&target],
                _ => unreachable!("a case's block"),
            })
            .collect();
        let index = self.held(operands[0], ty, at, &mut insns)?;
        let bytes = self.address_bytes();
        let (base, scale) = if bytes == 2 {
            let doubled = self.fresh_held(index.width);
            insns.push(insn(
                at,
                semantics(Operation::Binary, "add", vec![Loc::Held(doubled)], vec![Loc::Held(index), Loc::Held(index)]),
            ));
            (doubled, 1)
        } else {
            (index, i64::from(bytes))
        };
        let id = self.pool.table();
        let cell = Self::memory(
            self.regs(),
            Pointer::Global { space: Space::Segment, index: id, offset: 0, base: Some(base), scale, plus: None },
            bytes,
        );
        let table = targets.clone();
        let jump =
            Semantics { indirect: true, table, ..semantics(Operation::Jump, "jmp", vec![], vec![Loc::Mem(cell)]) };
        insns.push(insn(at, jump));
        let mut succ: Vec<i64> = Vec::new();
        for target in targets {
            if !succ.contains(&target) {
                succ.push(target);
            }
        }
        blocks.push(LirBlock { succ: succ.into(), phis: phis.into(), ..LirBlock::new(from, insns) }.into());
        Ok(())
    }

    /// A switch as a chain of compares, as SelectionDAGBuilder makes one
    /// short of a jump table: each case its own block, the last falling to
    /// the default.
    fn switch(
        &mut self,
        inst: InstId,
        block_at: &IndexMap<BlockId, i64>,
        from: i64,
        mut insns: Vec<Arc<Insn>>,
        mut phis: Vec<Phi>,
        blocks: &mut Vec<Block>,
    ) -> Result<(), Unselected> {
        let at = self.ats[&inst];
        let operand = self.function.instruction(inst).operands[0];
        let ty = self.function.operand_type(&self.module.context, operand).expect("a typed value");
        let (default, cases) = self.cases(inst);
        if cases.is_empty() {
            insns.push(insn(at, jump(block_at[&default])));
            blocks.push(
                LirBlock { succ: vec![block_at[&default]].into(), phis: phis.into(), ..LirBlock::new(from, insns) }
                    .into(),
            );
            return Ok(());
        }
        // A selector wider than a register (an i64 on a 32-bit target) is
        // compared by its halves.
        let wide = self.is_wide(ty);
        let value = if wide { None } else { Some(Loc::Held(self.held(operand, ty, at, &mut insns)?)) };
        let chain: Vec<i64> =
            std::iter::once(from).chain(self.chains.get(&inst).cloned().unwrap_or_default()).collect();
        for (index, (case, target)) in cases.into_iter().enumerate() {
            let next = chain.get(index + 1).copied().unwrap_or(block_at[&default]);
            match &value {
                Some(value) => {
                    let case = self.source(case, ty, at, &mut insns)?;
                    insns.push(insn(at, semantics(Operation::Compare, "cmp", vec![], vec![value.clone(), case])));
                }
                None => {
                    self.wide_compare(IntPredicate::Eq, operand, case, at, &mut insns)?;
                }
            }
            let branch =
                Semantics { target: Some(block_at[&target]), ..semantics(Operation::Branch, "je", vec![], vec![]) };
            insns.push(insn(at, branch));
            let succ = vec![block_at[&target], next];
            blocks.push(
                LirBlock {
                    succ: succ.into(),
                    phis: std::mem::take(&mut phis).into(),
                    ..LirBlock::new(chain[index], std::mem::take(&mut insns))
                }
                .into(),
            );
        }
        Ok(())
    }

    fn value(
        &mut self,
        value: ValueId,
    ) -> u32 {
        let next = &mut self.next;
        *self
            .values
            .entry(value)
            .or_insert_with(
                || {
                    *next += 1;
                    *next
                },
            )
    }

    fn fresh(&mut self) -> u32 {
        self.next += 1;
        self.next
    }

    /// Bytes of an address held in a register: the space-0 pointer's.
    /// A memory intrinsic's constant length or count: llrm_mir's one reading,
    /// unsigned at its own type's width.
    fn length(
        &self,
        operand: Operand,
    ) -> Option<i64> {
        llrm_mir::intrinsics::length(&self.module.context, operand).and_then(|length| i64::try_from(length).ok())
    }

    fn address_bytes(&self) -> u32 {
        self.layout.pointer(0).bits / 8
    }

    /// A far pointer constant that is a number: selector:offset as one
    /// dword. A plain address constant, or a segment's selector widened to a
    /// far pointer (`addrspacecast (ptr addrspace(2) inttoptr N to ptr
    /// addrspace(1))`, `N:0`).
    fn far_number(
        &self,
        id: llrm_mir::context::ConstantId,
    ) -> Option<i64> {
        if let Some(bits) = crate::backend::globals::absolute(self.module, &self.layout, id) {
            return Some(bits);
        }
        let context = &self.module.context;
        // A constant offset from one wraps within the segment.
        if let ConstantKind::Expr(llrm_mir::context::ConstantExpr::GetElementPtr { source, operands, .. }) =
            &context.get(id).kind
        {
            let base = self.far_number(operands[0])?;
            let moved =
                crate::backend::globals::constant_offset(self.module, &self.layout, *source, &operands[1..]).ok()?;
            let Type::Pointer(space) = *self.types().get(context.get(id).ty) else { return None };
            // A huge pointer carries past its offset into the selector, a
            // stride at a time; a far one wraps within the segment.
            if self.spaces.huge_space().is_ok_and(|huge| huge == space) {
                let shift = self.segments.huge_shift?;
                let total = (base & 0xffff) + moved;
                let selector = (base >> 16 & 0xffff) + ((total >> 16) << shift);
                return Some((selector & 0xffff) << 16 | total & 0xffff);
            }
            let wrap = (1i64 << self.layout.offset_bits(space)) - 1;
            return Some(base & !wrap | (base + moved) & wrap);
        }
        let ConstantKind::Expr(llrm_mir::context::ConstantExpr::Cast { op: CastOp::AddrSpaceCast, value }) =
            &context.get(id).kind
        else {
            return None;
        };
        let Type::Pointer(from) = self.types().get(context.get(*value).ty) else { return None };
        if !self.spaces.is_segment(Some(*from)) {
            return None;
        }
        let selector = crate::backend::globals::absolute(self.module, &self.layout, *value)?;
        Some(i64::from(selector as u16) << 16)
    }

    /// `ptrtoint (ptr C to iN)` of a near pointer constant, N the pointer's
    /// width, is that address: the pointer constant, which a link-time
    /// address is. Any other operand is itself.
    fn through_ptrtoint(
        &self,
        operand: Operand,
    ) -> Operand {
        let Operand::Constant(id) = operand else { return operand };
        let context = &self.module.context;
        let ConstantKind::Expr(llrm_mir::context::ConstantExpr::Cast { op: CastOp::PtrToInt, value }) =
            &context.get(id).kind
        else {
            return operand;
        };
        let near = matches!(self.types().get(context.get(*value).ty), Type::Pointer(0));
        if near && self.types().int_bits(context.get(id).ty) == Some(self.address_bytes() * 8) {
            Operand::Constant(*value)
        } else {
            operand
        }
    }

    fn fresh_held(
        &mut self,
        width: u32,
    ) -> Held {
        Held { value: self.fresh(), width, offset: 0 }
    }

    fn types(&self) -> &llrm_mir::Types {
        &self.module.context.types
    }

    /// A value's width in bytes, if a register holds it.
    fn width(
        &self,
        ty: TypeId,
    ) -> Result<u32, Unselected> {
        width_of(self.module, &self.layout, ty)
    }

    fn constant(
        &self,
        operand: Operand,
        width: u32,
    ) -> Option<i64> {
        let Operand::Constant(id) = operand else { return None };
        let bits = match self.module.context.get(id).kind {
            ConstantKind::Int(bits) => bits,
            // Poison is any value: zero.
            ConstantKind::Null | ConstantKind::Zero | ConstantKind::Poison => 0,
            _ => return None,
        };
        let shift = 128 - 8 * width;
        Some(((bits << shift) as i128 >> shift) as i64)
    }

    /// An operand an instruction reads: a register, or an immediate.
    fn source(
        &mut self,
        operand: Operand,
        ty: TypeId,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<Loc, Unselected> {
        let width = self.width(ty)?;
        // A quadword immediate is a sign-extended dword: only `mov r64, imm64`
        // takes more, so any other reader gets a register the constant
        // is loaded into.
        if let Some(value) = self.constant(operand, width).filter(|&value| width < 8 || i32::try_from(value).is_ok()) {
            return Ok(Loc::Imm(Imm { value, width, address: None }));
        }
        // A symbol is an immediate only where an instruction can hold one: from
        // the instruction pointer it cannot, and its address is a
        // register (`lea`).
        if !self.pc_relative()
            && let Some(symbol) = self.symbol(self.through_ptrtoint(operand))?
        {
            return Ok(symbol);
        }
        Ok(Loc::Held(self.held(operand, ty, at, out)?))
    }

    /// A near address the linker resolves, as an immediate: a global's,
    /// at a constant offset.
    fn symbol(
        &mut self,
        operand: Operand,
    ) -> Result<Option<Loc>, Unselected> {
        let ty = self.function.operand_type(&self.module.context, operand).expect("a typed operand");
        if !matches!(self.types().get(ty), Type::Pointer(0)) {
            return Ok(None);
        }
        let pointer = match operand {
            Operand::Value(value) => self.folded(value)?,
            _ => Some(self.global(operand)?),
        };
        Ok(match pointer {
            Some(Pointer::Global { space, index, offset, base: None, .. }) => Some(Loc::Imm(Imm {
                value: 0,
                width: self.address_bytes(),
                address: Some(Addr { index, ..Addr::new(space, offset) }),
            })),
            _ => None,
        })
    }

    /// The global a constant address is in.
    fn named(
        &self,
        operand: Operand,
    ) -> Option<GlobalId> {
        let Operand::Constant(id) = operand else { return None };
        crate::backend::globals::target(self.module, &self.layout, id).ok().map(|(global, _)| global)
    }

    /// `globals::segment` of this module.
    fn segment(
        &self,
        global: Option<GlobalId>,
    ) -> (Space, i64) {
        crate::backend::globals::segment(self.module, &self.spaces, global)
    }

    /// A far pointer's offset and selector words as immediates, where the
    /// pointer is a constant: a number, null among them, or near data's
    /// address in DGROUP.
    fn far_words(
        &mut self,
        operand: Operand,
    ) -> Result<Option<[Loc; 2]>, Unselected> {
        if let Some(bits) = self.constant(operand, 4) {
            return Ok(Some(dword_halves(bits).map(|value| Loc::Imm(Imm { value, width: 2, address: None }))));
        }
        let Operand::Value(value) = operand else { return Ok(None) };
        let ValueDef::Instruction(inst) = self.function.value(value).def else { return Ok(None) };
        let instruction = self.function.instruction(inst);
        if instruction.opcode != Opcode::Cast(CastOp::AddrSpaceCast) {
            return Ok(None);
        }
        let Some(offset) = self.symbol(instruction.operands[0])? else { return Ok(None) };
        let (space, index) = self.segment(self.named(instruction.operands[0]));
        Ok(Some([offset, Loc::Imm(Imm { value: 0, width: 2, address: Some(Addr { index, ..Addr::new(space, 0) }) })]))
    }

    /// Whether every reader of `value` stores it.
    fn only_stored(
        &self,
        value: ValueId,
    ) -> bool {
        let users = self.function.users(value);
        !users.is_empty()
            && users
                .iter()
                .all(|one| matches!(
                    self.function.instruction(one.user).opcode,
                    Opcode::Store { .. }
                ) && one.index == 0)
    }

    /// An operand in a register, made there if it is not one already.
    fn held(
        &mut self,
        operand: Operand,
        ty: TypeId,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<Held, Unselected> {
        if self.is_float(ty) {
            return self.float(operand, at, out);
        }
        let width = self.width(ty)?;
        // Poison and undef are any value: an `implicit_def`, which
        // `ProcessImplicitDefs` turns into undef reads (isel's `IMPLICIT_DEF`).
        if let Operand::Constant(id) = operand
            && matches!(
                self.module.context.get(id).kind,
                ConstantKind::Poison | ConstantKind::Undef
            )
        {
            let held = Held { value: self.fresh(), width, offset: 0 };
            let what =
                semantics(Operation::Nothing, crate::processimpdefs::IMPLICIT_DEF, vec![Loc::Held(held)], vec![]);
            out.push(insn(at, what));
            return Ok(held);
        }
        if let Some(value) = self.constant(operand, width) {
            let held = Held { value: self.fresh(), width, offset: 0 };
            // A narrow zero is written whole where the target runs narrow
            // operations on the whole register: `xor r32,r32` has no operand-
            // size prefix, and the half above is what no reader of the word
            // looks at. Another constant stays a word: `mov r32,imm32` is a
            // byte longer, and widening it moved allocations (shellsort at
            // m32 -O2 lost a folded load: +63 instructions).
            let whole = self.layout.largest_legal_integer() / 8;
            let wide = if width < whole && self.types().int_bits(ty).is_some() && !self.promote.is_empty() && value == 0
            {
                whole
            } else {
                width
            };
            let what = semantics(
                Operation::Move,
                "mov",
                vec![Loc::Held(Held { width: wide, ..held })],
                vec![Loc::Imm(Imm { value, width: wide, address: None })],
            );
            out.push(insn(at, what));
            return Ok(held);
        }
        // `ptrtoint` of a far pointer constant: its two words, joined.
        if let Operand::Constant(id) = operand
            && let ConstantKind::Expr(llrm_mir::context::ConstantExpr::Cast { op: CastOp::PtrToInt, value }) =
                self.module.context.get(id).kind.clone()
            && self.is_far(self.module.context.get(value).ty)
        {
            let (offset, selector) = self.far(Operand::Constant(value), at, out)?;
            // Narrower than the pair, the integer is its offset word.
            if width == offset.width {
                return Ok(offset);
            }
            if width == 4 {
                let joined = Held { value: self.fresh(), width, offset: 0 };
                self.joined(joined, offset, selector, at, out);
                return Ok(joined);
            }
        }
        // `ptrtoint` of a segment-space pointer constant: the segment word of
        // the global it addresses, a link-time address (the data initializer's
        // `SegmentWord`). A near global's segment is DGROUP.
        if let Operand::Constant(id) = operand
            && let ConstantKind::Expr(llrm_mir::context::ConstantExpr::Cast { op: CastOp::PtrToInt, value }) =
                self.module.context.get(id).kind.clone()
            && let Type::Pointer(space) = self.types().get(self.module.context.get(value).ty).clone()
            && self.spaces.is_segment(Some(space))
            && matches!(width, 2 | 4)
        {
            let (global, _) = crate::backend::globals::target(self.module, &self.layout, value)
                .map_err(|error| Unselected(format!("{error}: {:?}", self.module.context.get(id).kind)))?;
            let (space, index) = self.segment(Some(global));
            let word = Held { value: self.fresh(), width: 2, offset: 0 };
            let symbol = Loc::Imm(Imm { value: 0, width: 2, address: Some(Addr { index, ..Addr::new(space, 0) }) });
            out.push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(word)], vec![symbol])));
            if width == 2 {
                return Ok(word);
            }
            // The integer is wider than the segment word: zero-extended.
            let wide = Held { value: self.fresh(), width, offset: 0 };
            out.push(insn(at, semantics(Operation::Extend, "movzx", vec![Loc::Held(wide)], vec![Loc::Held(word)])));
            return Ok(wide);
        }
        let operand = self.through_ptrtoint(operand);
        let pointer = match operand {
            Operand::Value(value) => self.folded(value)?,
            _ => Some(self.global(operand)?),
        };
        match pointer {
            None => {
                let Operand::Value(value) = operand else { unreachable!("a constant is folded") };
                Ok(Held { value: self.value(value), width, offset: 0 })
            }
            // No offset from a register: that register.
            Some(Pointer::Based { base, index: None, offset: 0, .. }) if base.width == width => Ok(base),
            Some(pointer) => {
                let held = Held { value: self.fresh(), width, offset: 0 };
                out.push(insn(at, self.address(pointer, held)));
                Ok(held)
            }
        }
    }

    /// `-g`: the variable `node` names is in the frame slot `address` points
    /// at, from the entry on. No code.
    fn declare_variable(
        &mut self,
        node: llrm_mir::MetadataId,
        address: Operand,
    ) -> Result<(), Unselected> {
        let Some(variable) = llrm_mir::debuginfo::read_variable(self.module, node) else { return Ok(()) };
        if let Ok(Pointer::Frame { disp, index: None, .. }) = self.pointer(address) {
            let addr = Addr::new(Space::Frame, disp + variable.offset);
            self.variables.push((
                variable.scope,
                DebugVariable {
                    name: variable.name,
                    r#type: variable.r#type,
                    place: DebugPlace::At(addr),
                    parameter: variable.parameter,
                    argument: variable.argument,
                    arrives: None,
                    scope: variable.block,
                },
            ));
        }
        Ok(())
    }

    /// `llvm.va_start`: the list made to point at the first variadic
    /// argument, which leaves the argument slots addressable.
    fn va_start(
        &mut self,
        arguments: &[Operand],
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let regs = self.regs();
        if let Some(va) = self.va {
            return self.va_start_with_save_area(va, arguments, at, out);
        }
        let Some(disp) = self.variadic else {
            return refuse("va_start with no parameter before the variadic arguments");
        };
        self.unsealed = true;
        let width = self.va_list_bytes();
        let held = Held { value: self.fresh(), width, offset: 0 };
        out.push(insn(at, self.address(Pointer::Frame { disp, index: None, scale: 1, home: None }, held)));
        let list = self.pointer(arguments[0])?;
        out.push(insn(
            at,
            semantics(Operation::Move, "mov", vec![Loc::Mem(Self::memory(regs, list, width))], vec![Loc::Held(held)]),
        ));
        Ok(())
    }

    /// The bytes a `va_list` takes: a near data pointer.
    fn va_list_bytes(&self) -> u32 {
        self.layout.pointer(self.spaces.data).bits / 8
    }

    /// `llvm.stacksave`: the stack pointer, a near data pointer.
    fn stack_save(
        &mut self,
        inst: InstId,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let width = self.address_bytes();
        let value = self.function.instruction(inst).result.expect("a saved stack pointer");
        let saved = Held { value: self.value(value), width, offset: 0 };
        let sp = Loc::Reg(Reg { register: self.arch.stack_pointer(), width });
        out.push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(saved)], vec![sp])));
        Ok(())
    }

    /// `llvm.stackrestore`: the stack pointer a `stacksave` returned made the
    /// stack pointer again.
    fn stack_restore(
        &mut self,
        arguments: &[Operand],
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let width = self.address_bytes();
        let ty = self.function.operand_type(&self.module.context, arguments[0]).expect("a typed pointer");
        let saved = self.held(arguments[0], ty, at, out)?;
        let sp = Loc::Reg(Reg { register: self.arch.stack_pointer(), width });
        out.push(insn(at, semantics(Operation::Move, "mov", vec![sp], vec![Loc::Held(saved)])));
        Ok(())
    }

    /// `llvm.va_copy`: the whole list, the pointer it is or the structure of a
    /// register save area, moved a slot at a time through a register.
    fn va_copy(
        &mut self,
        arguments: &[Operand],
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let regs = self.regs();
        let width = self.layout.pointer(self.spaces.data).bits / 8;
        let slots = if self.va.is_some() { 3 } else { 1 };
        let (to, from) = (self.pointer(arguments[0])?, self.pointer(arguments[1])?);
        for slot in 0..slots {
            let by = i64::from(width) * slot;
            let held = Held { value: self.fresh(), width, offset: 0 };
            let load = semantics(
                Operation::Move,
                "mov",
                vec![Loc::Held(held)],
                vec![Loc::Mem(Self::memory(regs, from.moved(by), width))],
            );
            out.push(insn(at, load));
            let store = semantics(
                Operation::Move,
                "mov",
                vec![Loc::Mem(Self::memory(regs, to.moved(by), width))],
                vec![Loc::Held(held)],
            );
            out.push(insn(at, store));
        }
        Ok(())
    }

    /// `llvm.va_start` of a list with a register save area: `{ i32 gp_offset,
    /// i32 fp_offset, ptr overflow_arg_area, ptr reg_save_area }`, written
    /// field by field as X86's `LowerVASTART` does.
    fn va_start_with_save_area(
        &mut self,
        va: VaList,
        arguments: &[Operand],
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let regs = self.regs();
        let list = self.pointer(arguments[0])?;
        let stored = |this: &mut Self, by: i64, width: u32, value: Loc, out: &mut Vec<Arc<Insn>>| {
            let cell = Self::memory(regs, list.moved(by), width);
            out.push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Mem(cell)], vec![value])));
            let _ = this;
        };
        for (by, offset) in [(0, va.gp_offset), (4, va.fp_offset)] {
            stored(self, by, 4, Loc::Imm(Imm { value: offset, width: 4, address: None }), out);
        }
        let width = self.layout.pointer(self.spaces.data).bits / 8;
        for (by, disp) in [(8, va.overflow), (16, va.save)] {
            let held = Held { value: self.fresh(), width, offset: 0 };
            out.push(insn(at, self.address(Pointer::Frame { disp, index: None, scale: 1, home: None }, held)));
            stored(self, by, width, Loc::Held(held), out);
        }
        Ok(())
    }

    /// `held` made the address `pointer` names.
    fn address(
        &self,
        pointer: Pointer,
        held: Held,
    ) -> Semantics {
        match pointer {
            Pointer::Frame { index: Some(_), .. }
            | Pointer::Based { index: Some(_), .. }
            | Pointer::Far { index: Some(_), .. } => {
                unreachable!("an indexed address is read only by accesses")
            }
            Pointer::Global { scale, plus, .. } if scale != 1 || plus.is_some() => {
                unreachable!("a scaled or two-register address is read only by accesses")
            }
            Pointer::Frame { disp, index: None, .. } => {
                let address = AddressRef {
                    // `FRAME` names the frame in every
                    // width: `bodyfacts`, `remat` and `floatassign` find a
                    // frame cell by it, and the prologue resolves it to the
                    // target's frame register.
                    through: llrm_lir::registers::FRAME,
                    disp_width: 2,
                    ..AddressRef::new(Some(Addr::new(Space::Frame, disp)))
                };
                semantics(Operation::Address, "lea", vec![Loc::Held(held)], vec![Loc::Address(address)])
            }
            Pointer::Far { base: Some(base), offset, .. } if self.far_symbols.contains_key(&base.value) => {
                let (space, index) = self.far_symbols[&base.value];
                let symbol = Loc::Imm(Imm {
                    value: 0,
                    width: held.width,
                    address: Some(Addr { index, ..Addr::new(space, offset) }),
                });
                semantics(Operation::Move, "mov", vec![Loc::Held(held)], vec![symbol])
            }
            // A far pointer's offset.
            Pointer::Based { base, offset, .. } | Pointer::Far { base: Some(base), offset, .. } => {
                let step = Loc::Imm(Imm { value: offset, width: held.width, address: None });
                semantics(Operation::Binary, "add", vec![Loc::Held(held)], vec![Loc::Held(base), step])
            }
            Pointer::Far { base: None, offset, .. } | Pointer::Absolute { offset, .. } => semantics(
                Operation::Move,
                "mov",
                vec![Loc::Held(held)],
                vec![Loc::Imm(Imm { value: offset, width: held.width, address: None })],
            ),
            Pointer::Global { space, index, offset, base, .. } => {
                let symbol = Loc::Imm(Imm {
                    value: 0,
                    width: held.width,
                    address: Some(Addr { index, ..Addr::new(space, offset) }),
                });
                match base {
                    None => semantics(Operation::Move, "mov", vec![Loc::Held(held)], vec![symbol]),
                    Some(base) => {
                        semantics(Operation::Binary, "add", vec![Loc::Held(held)], vec![Loc::Held(base), symbol])
                    }
                }
            }
        }
    }

    /// The register holding a global's address in this block: made by the
    /// first access, shared by the rest.
    fn symbol_register(
        &mut self,
        pointer: Pointer,
        width: u32,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Held {
        let Pointer::Global { space, index, offset, .. } = pointer else { unreachable!("a global") };
        let key = (space, index, offset);
        if let Some(&(block, held)) = self.symbol_registers.get(&key)
            && block == self.current
        {
            return held;
        }
        let held = Held { value: self.fresh(), width, offset: 0 };
        out.push(insn(at, self.address(pointer, held)));
        self.symbol_registers.insert(key, (self.current, held));
        held
    }

    /// Where a pointer operand points.
    fn pointer(
        &mut self,
        operand: Operand,
    ) -> Result<Pointer, Unselected> {
        let regs = self.regs();
        let Operand::Value(value) = operand else { return self.global(operand) };
        if let Some(pointer) = self.folded(value)? {
            return Ok(pointer);
        }
        let ty = self.function.value(value).ty;
        if let Some(&(base, selector)) = self.fars.get(&value) {
            return Ok(Pointer::Far { selector, base, index: None, scale: 1, offset: 0 });
        }
        let segment = match self.types().get(ty) {
            Type::Pointer(space) if *space == self.spaces.data => None,
            Type::Pointer(space) if *space == self.spaces.stack => Some(regs.stack_segment_register()),
            _ => return refuse(format!("an access through a {}", self.types().display(ty))),
        };
        let width = self.width(ty)?;
        Ok(Pointer::Based {
            base: Held { value: self.value(value), width, offset: 0 },
            index: None,
            scale: 1,
            offset: 0,
            segment,
        })
    }

    /// Where `value` points, if it is an address an access folds: an
    /// alloca's slot, or a constant offset from any pointer.
    fn folded(
        &mut self,
        value: ValueId,
    ) -> Result<Option<Pointer>, Unselected> {
        if let Some(pointer) = self.pointers.get(&value) {
            return Ok(Some(*pointer));
        }
        let ValueDef::Instruction(inst) = self.function.value(value).def else { return Ok(None) };
        let instruction = self.function.instruction(inst);
        let Opcode::GetElementPtr { source } = instruction.opcode else { return Ok(None) };
        // A displacement that may carry into the selector is no address mode's.
        if self.carries(instruction.ty) {
            return Ok(None);
        }
        let (offset, variable) = self.layout.collect_offset(self.types(), source, &self.indices(inst));
        if !variable.is_empty() {
            return Ok(None);
        }
        let offset = offset as i64;
        let base = self.pointer(instruction.operands[0])?;
        let pointer = self.within_object(base, base.moved(offset), instruction.ty);
        self.pointers.insert(value, pointer);
        Ok(Some(pointer))
    }

    /// `moved`, a frame address a constant GEP reached from `base`, as the one
    /// address of its residue modulo 2^w (w the address space's offset
    /// bits, which a far pointer's 16-bit offset has too) that lies in the
    /// object `base` is in. An index is a signed pointer-width integer:
    /// 32798 into a 32,800-byte object on a 16-bit target is -32738
    /// in an i16, the same address below the object, where it made the frame
    /// twice as big; an index a wrap past the object's top is brought back
    /// the same way. An offset of 32 bits or more never wraps an object.
    fn within_object(
        &self,
        base: Pointer,
        moved: Pointer,
        ty: TypeId,
    ) -> Pointer {
        let (Pointer::Frame { disp: from, .. }, Pointer::Frame { disp: to, index, scale, home }) = (base, moved) else {
            return moved;
        };
        let Type::Pointer(space) = self.types().get(ty) else { return moved };
        let bits = self.layout.offset_bits(*space);
        if bits >= 32 {
            return moved;
        }
        let wrap = 1i64 << bits;
        let Some(&(object, size)) =
            self.frame_objects.iter().find(|&&(object, size)| (object..=object + size).contains(&from))
        else {
            return moved;
        };
        let inside = object + (to - object).rem_euclid(wrap);
        if inside <= object + size { Pointer::Frame { disp: inside, index, scale, home } } else { moved }
    }

    /// A global's address, and a constant displacement from it. A far
    /// global's selector and offset are made once in each block that
    /// reads them, as a DAG materializes a constant per block, before the
    /// instruction being selected.
    fn global(
        &mut self,
        operand: Operand,
    ) -> Result<Pointer, Unselected> {
        let Operand::Constant(id) = operand else { unreachable!("a constant") };
        // An address no global owns, far: its selector:offset number, in two
        // registers.
        if self.is_far(self.module.context.get(id).ty)
            && let Some(bits) = self.far_number(id)
        {
            let Some(block) = self.current else { return refuse("a far constant outside a block") };
            let at = self.ats[&self.function.block(block).first().expect("a block with instructions")];
            // The offset is the displacement of whatever address the pointer
            // ends up in (`matchAddress` of a constant: `AM.Disp += Val`),
            // not a register that holds it.
            let [offset, high] = dword_halves(bits);
            let selector = self.fresh_held(2);
            let word = Loc::Imm(Imm { value: high, width: 2, address: None });
            self.materialized.push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(selector)], vec![word])));
            return Ok(Pointer::Far { selector, base: None, index: None, scale: 1, offset });
        }
        // A selector alone cast back to a far pointer is that selector:0 (the
        // offset the near address had was dropped when the selector was
        // taken).
        if let ConstantKind::Expr(llrm_mir::context::ConstantExpr::Cast { op: CastOp::AddrSpaceCast, value }) =
            &self.module.context.get(id).kind
            && let Type::Pointer(from) = self.types().get(self.module.context.get(*value).ty)
            && self.layout.is_non_integral_address_space(*from)
            && let Ok((global, _)) = crate::backend::globals::target(self.module, &self.layout, *value)
        {
            let Some(block) = self.current else { return refuse("a far constant outside a block") };
            let at = self.ats[&self.function.block(block).first().expect("a block with instructions")];
            let (space, index) = self.segment(Some(global));
            let selector = self.fresh_held(2);
            let word = Loc::Imm(Imm { value: 0, width: 2, address: Some(Addr { index, ..Addr::new(space, 0) }) });
            self.materialized.push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(selector)], vec![word])));
            return Ok(Pointer::Far { selector, base: None, index: None, scale: 1, offset: 0 });
        }
        // An address no global owns, near: its number, read as a direct
        // address.
        if let Some(offset) = crate::backend::globals::absolute(self.module, &self.layout, id)
            .filter(|_| !self.is_far(self.module.context.get(id).ty))
        {
            return Ok(Pointer::Absolute { offset, bytes: self.address_bytes() });
        }
        let (global, offset) = crate::backend::globals::target(self.module, &self.layout, id)
            .map_err(|error| Unselected(format!("{error}: {:?}", self.module.context.get(id).kind)))?;
        let space = crate::backend::globals::space(self.module, global);
        // A symbol defined elsewhere is reached through the table the linker
        // fills: its address is loaded, once in each block that reads
        // it, and the access is through that register.
        if space == Space::External && self.got_external {
            let Some(block) = self.current else { return refuse("a global outside a block") };
            let at = self.ats[&self.function.block(block).first().expect("a block with instructions")];
            let width = self.address_bytes();
            let base = self.fresh_held(width);
            let address = Addr { index: i64::from(global.0), ..Addr::new(space, 0) };
            let symbol = Loc::Imm(Imm { value: 0, width, address: Some(address) });
            self.materialized.push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(base)], vec![symbol])));
            return Ok(Pointer::Based { base, index: None, scale: 1, offset, segment: None });
        }
        // A near global cast to a far pointer (`addrspacecast (ptr @g to ptr
        // addrspace(1))`) is its segment and its offset, as the cast
        // instruction makes it.
        let widened =
            self.module.global(global).address_space == self.spaces.near && self.is_far(self.module.context.get(id).ty);
        if self.module.global(global).address_space != self.spaces.near || widened {
            let Some(block) = self.current else { return refuse("a far global outside a block") };
            // A carried pointer is canonical: whole 64K strides of its offset
            // are in the selector, so a constant past 64K is a
            // stepped selector.
            let carried = self.carries(self.module.context.get(id).ty);
            let bits = if carried { self.offset_bits(self.module.context.get(id).ty) } else { 0 };
            let (carry, offset) = if carried { (offset >> bits, offset & ((1 << bits) - 1)) } else { (0, offset) };
            let (base, selector) = match self.far_globals.get(&(block, global, carry)) {
                Some(&pair) => pair,
                None => {
                    let (base, selector) = (self.fresh_held(2), self.fresh_held(2));
                    let at = self.ats[&self.function.block(block).first().expect("a block with instructions")];
                    let symbol = |space, index| {
                        Loc::Imm(Imm { value: 0, width: 2, address: Some(Addr { index, ..Addr::new(space, 0) }) })
                    };
                    let (group, number) = self.segment(Some(global));
                    for (into, from) in [(selector, symbol(group, number)), (base, symbol(space, i64::from(global.0)))]
                    {
                        self.materialized
                            .push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(into)], vec![from])));
                    }
                    self.far_symbols.insert(base.value, (space, i64::from(global.0)));
                    if carry != 0 {
                        let Some(shift) = self.segments.huge_shift else {
                            return refuse("a huge pointer on a machine that states no selector stride");
                        };
                        let step =
                            Loc::Imm(Imm { value: (carry << shift) & ((1 << bits) - 1), width: 2, address: None });
                        let stepped = self.fresh_held(2);
                        self.materialized.push(insn(
                            at,
                            semantics(
                                Operation::Binary,
                                "add",
                                vec![Loc::Held(stepped)],
                                vec![Loc::Held(selector), step],
                            ),
                        ));
                        self.far_globals.insert((block, global, carry), (base, stepped));
                        return Ok(Pointer::Far { selector: stepped, base: Some(base), index: None, scale: 1, offset });
                    }
                    self.far_globals.insert((block, global, carry), (base, selector));
                    (base, selector)
                }
            };
            return Ok(Pointer::Far { selector, base: Some(base), index: None, scale: 1, offset });
        }
        Ok(Pointer::Global { space, index: i64::from(global.0), offset, base: None, scale: 1, plus: None })
    }

    /// A GEP's indices, each a constant or `None`.
    fn indices(
        &self,
        inst: InstId,
    ) -> Vec<Option<i128>> {
        let context = &self.module.context;
        self.function.instruction(inst).operands[1..]
            .iter()
            .map(|&one| {
                let bits =
                    self.function.operand_type(context, one).and_then(|ty| self.types().int_bits(ty)).unwrap_or(64);
                self.constant(one, bits.div_ceil(8)).map(i128::from)
            })
            .collect()
    }

    /// A GEP with a variable index, computed into a register: each index
    /// taken to the pointer's index width, as LLVM sign-extends or
    /// truncates it, scaled, and added to the base.
    fn indexed(
        &mut self,
        inst: InstId,
        source: TypeId,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let regs = self.regs();
        let function = self.function;
        let instruction = function.instruction(inst);
        if self.carries(instruction.ty) {
            return self.carried(inst, source, at, out);
        }
        // A far pointer's index is its 16-bit offset, as `p1:32:16:16:16` says.
        let far = self.is_far(instruction.ty);
        let width = if far { 2 } else { self.width(instruction.ty)? };
        let (offset, variable) = self.layout.collect_offset(self.types(), source, &self.indices(inst));
        let pointer = self.pointer(instruction.operands[0])?;
        let address = instruction.result.expect("an address");
        let one = match variable[..] {
            [(position, scale)] => Some((instruction.operands[1 + position], scale as i64)),
            _ => None,
        };
        if let Some(scaled) =
            one.map(|(index, scale)| self.unscaled(index, scale)).and_then(|(index, scale, factor)| {
                self.widened(inst, index, pointer.moved(offset as i64), scale, factor, false)
            })
        {
            self.pointers.insert(address, scaled);
            // A product the scale took is computed only if something else reads
            // it.
            if let Some((Operand::Value(product), _)) = one
                && matches!(function.value(product).def, ValueDef::Instruction(_))
            {
                let product = self.value(product);
                self.folded.insert(product);
            }
            return Ok(());
        }
        // A pointer something else than an access reads is one `lea` of the
        // same form where the target has it: base + index * scale, not
        // the index shifted and then added.
        if !self.only_addressed(address)
            && self.width(instruction.ty).ok() == Some(4)
            && let Some(valued) =
                one.map(|(index, scale)| self.unscaled(index, scale)).and_then(|(index, scale, factor)| {
                    self.widened(inst, index, pointer.moved(offset as i64), scale, factor, true)
                })
            && let Pointer::Based { index: Some(_), segment: None, .. } = valued
        {
            let cell = Self::memory(regs, valued, 4);
            let held = Held { value: self.value(address), width: 4, offset: 0 };
            out.push(insn(at, semantics(Operation::Address, "lea", vec![Loc::Held(held)], vec![Loc::Mem(cell)])));
            if let Some((Operand::Value(product), _)) = one
                && matches!(function.value(product).def, ValueDef::Instruction(_))
            {
                let product = self.value(product);
                self.folded.insert(product);
            }
            return Ok(());
        }
        // A constant added to an index is a displacement, as LLVM's address
        // matcher folds it: `[base + index*scale + c*scale]`.
        let mut offset = offset;
        let mut peeled = Vec::new();
        let mut taken = Vec::new();
        for &(position, scale) in &variable {
            let (index, constant, adds) = self.peeled(instruction.operands[1 + position], width);
            offset += i128::from(constant) * i128::from(scale);
            taken.extend(adds);
            peeled.push((position, scale, index));
        }
        // An unscaled index that is a sum of two registers nothing else reads
        // is both: the base and the index of the address.
        if let [(position, 1, index)] = peeled[..]
            && let Some((first, second, add)) = self.sum_of(index, width)
        {
            peeled = vec![(position, 1, first), (position, 1, second)];
            taken.push(add);
        }
        let one = match peeled[..] {
            [(_, scale, index)] => Some((index, scale as i64)),
            _ => None,
        };
        if !taken.is_empty() {
            if let Some(scaled) =
                one.map(|(index, scale)| self.unscaled(index, scale)).and_then(|(index, scale, factor)| {
                    self.widened(inst, index, pointer.moved(offset as i64), scale, factor, false)
                })
            {
                self.pointers.insert(address, scaled);
                for &add in &taken {
                    let add = self.value(add);
                    self.folded.insert(add);
                }
                return Ok(());
            }
            for &add in &taken {
                let add = self.value(add);
                self.folded.insert(add);
            }
        }
        let exact = one.is_some_and(|(index, _)| matches!(index, Operand::Value(index) if self.exact.contains(&index)));
        let mut sum: Option<Held> = None;
        let mut parts: Vec<Held> = Vec::new();
        // The scale an address takes of the one index's constant factor where
        // the factor is `3`, `5` or `9` times one of the address's own: the
        // `lea` makes the first and the address the second, `[base+t*4]`.
        let mut tail = 1;
        let absorbs = width == 4
            && one.is_some()
            && self.only_addressed(address)
            && matches!(
                pointer.moved(offset as i64),
                Pointer::Based { index: None, .. }
                    | Pointer::Frame { index: None, .. }
                    | Pointer::Global { base: None, plus: None, .. }
            );
        for (_, scale, index) in peeled {
            let (index, scale) = if absorbs { self.absorbable(index, scale as i64) } else { (index, scale as i64) };
            let index_ty = function.operand_type(&self.module.context, index).expect("a typed index");
            let mut held = self.held(index, index_ty, at, out)?;
            if held.width > width {
                held.width = width;
            } else if held.width < width {
                let wide = Held { value: self.fresh(), width, offset: 0 };
                out.push(insn(at, semantics(Operation::Extend, "movsx", vec![Loc::Held(wide)], vec![Loc::Held(held)])));
                held = wide;
            }
            if scale != 1 {
                let mut scaled = Held { value: self.fresh(), width, offset: 0 };
                if absorbs && matches!(scale, 2 | 4 | 8) {
                    // The address's own scale: no instruction.
                    tail = scale;
                    scaled = held;
                } else if scale.count_ones() == 1 {
                    let shift = Loc::Imm(Imm { value: i64::from(scale.trailing_zeros()), width: 1, address: None });
                    let what =
                        semantics(Operation::Binary, "shl", vec![Loc::Held(scaled)], vec![Loc::Held(held), shift]);
                    out.push(insn(at, what));
                } else if let Some((lea, rest)) = absorbs.then(|| Self::lea_factor(scale)).flatten() {
                    // One `lea` for the factor, and the rest is the address's
                    // scale: no instruction for it, the same bytes as the
                    // `imul` and one clock.
                    let cell = Mem { base: Some(held), index: Some(held), scale: lea, ..Mem::new(None, width) };
                    out.push(insn(
                        at,
                        semantics(Operation::Address, "lea", vec![Loc::Held(scaled)], vec![Loc::Mem(cell)]),
                    ));
                    tail = rest;
                } else if scale.count_ones() != 1
                    && width == 4
                    && let Some(chain) = self.cheaper_chain(scale, i64::from(width))
                {
                    self.emit_chain(at, out, Loc::Held(held), &chain, scaled);
                } else {
                    let factor = Loc::Imm(Imm { value: scale, width, address: None });
                    let what =
                        semantics(Operation::Multiply, "imul", vec![Loc::Held(scaled)], vec![Loc::Held(held), factor]);
                    out.push(insn(at, what));
                }
                held = scaled;
            }
            parts.push(held);
        }
        // Two registers over a pointer with no register of its own are its
        // base and its index: `fs:[bx+di]`, not their sum made first.
        if let [first, second] = parts[..]
            && self.only_addressed(address)
        {
            let two = match pointer.moved(offset as i64) {
                Pointer::Far { selector, base: None, index: None, offset, .. } => {
                    Some(Pointer::Far { selector, base: Some(first), index: Some(second), scale: 1, offset })
                }
                Pointer::Global { space, index, offset, base: None, plus: None, .. } if !self.pc_relative() => {
                    Some(Pointer::Global { space, index, offset, base: Some(first), scale: 1, plus: Some(second) })
                }
                _ => None,
            };
            if let Some(two) = two {
                self.pointers.insert(address, two);
                return Ok(());
            }
        }
        for held in parts {
            sum = Some(match sum {
                None => held,
                Some(before) => {
                    let added = Held { value: self.fresh(), width, offset: 0 };
                    out.push(insn(
                        at,
                        semantics(
                            Operation::Binary,
                            "add",
                            vec![Loc::Held(added)],
                            vec![Loc::Held(before), Loc::Held(held)],
                        ),
                    ));
                    added
                }
            });
        }
        let sum = sum.expect("a variable index");
        if exact {
            self.exact_sums.insert(sum.value);
        }
        // A global's symbol is the displacement of the register holding the
        // index, [index+symbol], and the address as a value their sum.
        if let Pointer::Global { space, index, offset: start, base: None, .. } = pointer
            && !self.pc_relative()
        {
            let indexed = Pointer::Global {
                space,
                index,
                offset: start + offset as i64,
                base: Some(sum),
                scale: tail,
                plus: None,
            };
            if self.only_addressed(address) || self.indexed_by_bytes(address) {
                self.pointers.insert(address, indexed);
            } else {
                let held = Held { value: self.value(address), width, offset: 0 };
                out.push(insn(at, self.address(indexed, held)));
            }
            return Ok(());
        }
        // A constant address plus the sum: the sum is the base.
        if let Pointer::Absolute { offset: start, .. } = pointer {
            let indexed =
                Pointer::Based { base: sum, index: None, scale: 1, offset: start + offset as i64, segment: None };
            if self.only_addressed(address) {
                self.pointers.insert(address, indexed);
            } else {
                let held = Held { value: self.value(address), width, offset: 0 };
                out.push(insn(at, self.address(indexed, held)));
            }
            return Ok(());
        }
        // An address only accesses read is their base plus the sum as an
        // index, as the old route's addressforms folds `b + (c << k)` read
        // only by cells: the add goes. Word addressing has no scale.
        let chained = self.chained(address);
        if self.only_addressed(address) || chained {
            let indexed = match pointer.moved(offset as i64) {
                Pointer::Based { base, index: None, offset, segment, .. } => {
                    Some(Pointer::Based { base, index: Some(sum), scale: tail, offset, segment })
                }
                _ if chained && !self.only_addressed(address) => None,
                Pointer::Frame { disp, index: None, home, .. } => {
                    Some(Pointer::Frame { disp, index: Some(sum), scale: tail, home })
                }
                Pointer::Far { selector, base: Some(base), index: None, offset, .. } => {
                    Some(Pointer::Far { selector, base: Some(base), index: Some(sum), scale: 1, offset })
                }
                Pointer::Far { selector, base: None, index: None, offset, .. } => {
                    Some(Pointer::Far { selector, base: Some(sum), index: None, scale: 1, offset })
                }
                // A global and a register already added: the second register
                // beside it.
                Pointer::Global { space, index, offset, base: Some(base), scale: 1, plus: None } => {
                    Some(Pointer::Global { space, index, offset, base: Some(base), scale: 1, plus: Some(sum) })
                }
                _ => None,
            };
            if let Some(indexed) = indexed {
                self.pointers.insert(address, indexed);
                return Ok(());
            }
        }
        // A base and an index already, and a third register: the two are added,
        // and the displacement stays the access's, `[sum+index+disp]`.
        if self.only_addressed(address)
            && let Pointer::Based { base, index: Some(index), scale: 1, offset: start, segment } = pointer
        {
            let both = Held { value: self.fresh(), width, offset: 0 };
            out.push(insn(
                at,
                semantics(Operation::Binary, "add", vec![Loc::Held(both)], vec![Loc::Held(base), Loc::Held(index)]),
            ));
            self.pointers.insert(
                address,
                Pointer::Based { base: both, index: Some(sum), scale: 1, offset: start + offset as i64, segment },
            );
            return Ok(());
        }
        // From the instruction pointer a symbol's address is a register: one
        // per block, and the sum an access reads is its index, `[sym+idx*s]`.
        if self.pc_relative()
            && let Pointer::Global { base: None, plus: None, .. } = pointer
        {
            if self.only_addressed(address) {
                let Pointer::Global { space, index, offset: start, .. } = pointer else { unreachable!("a global") };
                let symbol = Pointer::Global { space, index, offset: 0, base: None, scale: 1, plus: None };
                let base = self.symbol_register(symbol, width, at, out);
                let offset = start + offset as i64;
                self.pointers
                    .insert(address, Pointer::Based { base, index: Some(sum), scale: tail, offset, segment: None });
                return Ok(());
            }
            let start = self.symbol_register(pointer.moved(offset as i64), width, at, out);
            let result = Held { value: self.value(address), width, offset: 0 };
            let scaled = Loc::Held(sum);
            out.push(insn(
                at,
                semantics(Operation::Binary, "add", vec![Loc::Held(result)], vec![Loc::Held(start), scaled]),
            ));
            return Ok(());
        }
        let start = match pointer {
            Pointer::Based { base, index: None, offset: 0, .. }
            | Pointer::Far { base: Some(base), index: None, offset: 0, .. }
                if offset == 0 =>
            {
                Some(base)
            }
            Pointer::Far { base: None, index: None, offset: 0, .. } if offset == 0 => None,
            pointer => {
                let moved = pointer.moved(offset as i64);
                let start = Held { value: self.fresh(), width, offset: 0 };
                out.push(insn(at, self.address(moved, start)));
                Some(start)
            }
        };
        let result = match (pointer, start) {
            // Offset 0 plus the index is the index.
            (Pointer::Far { selector, .. }, None) => {
                self.fars.insert(address, (Some(sum), selector));
                return Ok(());
            }
            (Pointer::Far { selector, .. }, Some(_)) if far => {
                let offset = self.fresh_held(2);
                self.fars.insert(address, (Some(offset), selector));
                offset
            }
            _ => Held { value: self.value(address), width, offset: 0 },
        };
        let start = start.expect("a near pointer's register");
        out.push(insn(
            at,
            semantics(Operation::Binary, "add", vec![Loc::Held(result)], vec![Loc::Held(start), Loc::Held(sum)]),
        ));
        Ok(())
    }

    /// A GEP whose displacement carries into the selector (a huge pointer):
    /// the offset widened and added to the displacement as a dword, the
    /// offset the low word of the sum, the selector stepped by the sum's high
    /// word at the target's stride (`Machine::huge_shift`). Every huge
    /// pointer comes out of this, so selector:offset is canonical within an
    /// object, and comparing and subtracting are lexicographic.
    fn carried(
        &mut self,
        inst: InstId,
        source: TypeId,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let Some(shift) = self.segments.huge_shift else {
            return refuse("a huge pointer on a machine that states no selector stride");
        };
        let function = self.function;
        let instruction = function.instruction(inst);
        let address = instruction.result.expect("an address");
        let (constant, variable) = self.layout.collect_offset(self.types(), source, &self.indices(inst));
        let (offset, selector) = self.far(instruction.operands[0], at, out)?;
        if constant == 0 && variable.is_empty() {
            self.fars.insert(address, (Some(offset), selector));
            return Ok(());
        }
        let bits = self.offset_bits(instruction.ty);
        let magnitude = (constant as i64).unsigned_abs();
        if variable.is_empty() && magnitude < 1 << bits {
            // A constant moves the offset, and its carry, or its borrow, the
            // selector by one stride: the borrow spread to a mask, cut to it.
            let (moving, stepping) = if constant > 0 { ("add", "add") } else { ("sub", "sub") };
            let word = |value: i64| Loc::Imm(Imm { value, width: 2, address: None });
            let moved = self.fresh_held(2);
            out.push(insn(
                at,
                semantics(
                    Operation::Binary,
                    moving,
                    vec![Loc::Held(moved)],
                    vec![Loc::Held(offset), word(magnitude as i64)],
                ),
            ));
            let mask = self.fresh_held(2);
            out.push(insn(at, semantics(Operation::Binary, "sbb", vec![Loc::Held(mask)], vec![word(0), word(0)])));
            let stride = self.fresh_held(2);
            out.push(insn(
                at,
                semantics(Operation::Binary, "and", vec![Loc::Held(stride)], vec![Loc::Held(mask), word(1 << shift)]),
            ));
            let stepped = self.fresh_held(2);
            out.push(insn(
                at,
                semantics(
                    Operation::Binary,
                    stepping,
                    vec![Loc::Held(stepped)],
                    vec![Loc::Held(selector), Loc::Held(stride)],
                ),
            ));
            self.fars.insert(address, (Some(moved), stepped));
            return Ok(());
        }
        let dword = |value: i64| Loc::Imm(Imm { value, width: 4, address: None });
        let byte = |value: i64| Loc::Imm(Imm { value, width: 1, address: None });
        let mut sum = self.fresh_held(4);
        out.push(insn(at, semantics(Operation::Extend, "movzx", vec![Loc::Held(sum)], vec![Loc::Held(offset)])));
        for (position, scale) in variable {
            let index = instruction.operands[1 + position];
            let ty = function.operand_type(&self.module.context, index).expect("a typed index");
            let mut held = self.held(index, ty, at, out)?;
            if held.width > 4 {
                return refuse("an index wider than a dword in a huge pointer");
            }
            if held.width < 4 {
                let wide = self.fresh_held(4);
                out.push(insn(at, semantics(Operation::Extend, "movsx", vec![Loc::Held(wide)], vec![Loc::Held(held)])));
                held = wide;
            }
            if scale != 1 {
                let scaled = self.fresh_held(4);
                let what = if scale.is_power_of_two() {
                    semantics(
                        Operation::Binary,
                        "shl",
                        vec![Loc::Held(scaled)],
                        vec![Loc::Held(held), byte(i64::from(scale.trailing_zeros()))],
                    )
                } else {
                    semantics(
                        Operation::Multiply,
                        "imul",
                        vec![Loc::Held(scaled)],
                        vec![Loc::Held(held), dword(scale as i64)],
                    )
                };
                out.push(insn(at, what));
                held = scaled;
            }
            let added = self.fresh_held(4);
            out.push(insn(
                at,
                semantics(Operation::Binary, "add", vec![Loc::Held(added)], vec![Loc::Held(sum), Loc::Held(held)]),
            ));
            sum = added;
        }
        if constant != 0 {
            let added = self.fresh_held(4);
            out.push(insn(
                at,
                semantics(
                    Operation::Binary,
                    "add",
                    vec![Loc::Held(added)],
                    vec![Loc::Held(sum), dword(constant as i64)],
                ),
            ));
            sum = added;
        }
        let carry = self.fresh_held(4);
        let steps = [("sar", self.offset_bits(instruction.ty)), ("shl", i64::from(shift))];
        let mut from = sum;
        for (name, count) in steps {
            let into = if name == "shl" { carry } else { self.fresh_held(4) };
            out.push(insn(
                at,
                semantics(Operation::Binary, name, vec![Loc::Held(into)], vec![Loc::Held(from), byte(count)]),
            ));
            from = into;
        }
        let stepped = self.fresh_held(2);
        out.push(insn(
            at,
            semantics(
                Operation::Binary,
                "add",
                vec![Loc::Held(stepped)],
                vec![Loc::Held(selector), Loc::Held(Held { width: 2, ..carry })],
            ),
        ));
        self.fars.insert(address, (Some(Held { width: 2, ..sum }), stepped));
        Ok(())
    }

    /// A huge pointer normalized: whole selector steps of its offset moved
    /// into the selector, at the target's stride, leaving an offset below one.
    fn window(
        &mut self,
        inst: InstId,
        arguments: &[Operand],
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let Some(shift) = self.segments.huge_shift else {
            return refuse("a window on a machine that states no selector stride");
        };
        let huge = self.function.operand_type(&self.module.context, arguments[0]).expect("a typed pointer");
        let below = self.offset_bits(huge) - i64::from(shift);
        let (offset, selector) = self.far(arguments[0], at, out)?;
        let word = |value: i64| Loc::Imm(Imm { value, width: 2, address: None });
        let steps = self.fresh_held(2);
        out.push(insn(
            at,
            semantics(
                Operation::Binary,
                "shr",
                vec![Loc::Held(steps)],
                vec![Loc::Held(offset), Loc::Imm(Imm { value: below, width: 1, address: None })],
            ),
        ));
        let stepped = self.fresh_held(2);
        out.push(insn(
            at,
            semantics(Operation::Binary, "add", vec![Loc::Held(stepped)], vec![Loc::Held(selector), Loc::Held(steps)]),
        ));
        let low = self.fresh_held(2);
        out.push(insn(
            at,
            semantics(Operation::Binary, "and", vec![Loc::Held(low)], vec![Loc::Held(offset), word((1 << below) - 1)]),
        ));
        let result = self.function.instruction(inst).result.expect("a window's value");
        self.fars.insert(result, (Some(low), stepped));
        Ok(())
    }

    /// Whether every reader of `value` indexes it by one register, a byte
    /// GEP whose own address only accesses read: the address `[register +
    /// register + symbol]` those make is never built.
    fn indexed_by_bytes(
        &self,
        value: ValueId,
    ) -> bool {
        let function = self.function;
        let users = function.users(value);
        !users.is_empty()
            && users.iter().all(|one| {
                let instruction = function.instruction(one.user);
                let Opcode::GetElementPtr { source } = instruction.opcode else { return false };
                let (_, variable) = self.layout.collect_offset(self.types(), source, &self.indices(one.user));
                one.index == 0
                    && matches!(variable[..], [(_, 1)])
                    && instruction.result.is_some_and(|result| self.only_addressed(result))
            })
    }

    /// Whether a phi, or an instruction of another block, reads `value` as
    /// a value: an access there folds it into its address instead.
    fn read_elsewhere(
        &self,
        value: ValueId,
    ) -> bool {
        let function = self.function;
        let ValueDef::Instruction(made) = function.value(value).def else { return false };
        let block = function.parent(made);
        function.users(value).iter().any(|one| {
            let user = function.instruction(one.user);
            let accessed = match (&user.opcode, one.index) {
                (Opcode::Load { .. }, 0) | (Opcode::Store { .. }, 1) => true,
                (Opcode::GetElementPtr { .. }, 0) => user.result.is_some_and(|result| self.only_addressed(result)),
                _ => false,
            };
            user.opcode == Opcode::Phi || function.parent(one.user) != block && !accessed
        })
    }

    /// Whether every reader of `value` takes it as the address of a load or
    /// a store, directly or through a constant offset.
    fn only_addressed(
        &self,
        value: ValueId,
    ) -> bool {
        let function = self.function;
        let users = function.users(value);
        !users.is_empty()
            && users.iter().all(|one| match &function.instruction(one.user).opcode {
                Opcode::Load { .. } => one.index == 0,
                Opcode::Store { .. } => one.index == 1,
                Opcode::GetElementPtr { source } => {
                    let constant =
                        self.layout.collect_offset(self.types(), *source, &self.indices(one.user)).1.is_empty();
                    one.index == 0
                        && constant
                        && function.instruction(one.user).result.is_some_and(|result| self.only_addressed(result))
                }
                _ => false,
            })
    }

    /// Whether every reader of `value` is an access, or a `getelementptr`, in
    /// its own block, of an address only accesses read: one more index over a
    /// lazy address. Across blocks the sum is made again in each, where it may
    /// be a loop's, not once outside it.
    fn chained(
        &self,
        value: ValueId,
    ) -> bool {
        let function = self.function;
        let block = match function.value(value).def {
            ValueDef::Instruction(def) => function.parent(def),
            _ => None,
        };
        let users = function.users(value);
        !users.is_empty()
            && users.iter().all(|one| match &function.instruction(one.user).opcode {
                Opcode::Load { .. } => one.index == 0,
                Opcode::Store { .. } => one.index == 1,
                Opcode::GetElementPtr { .. } => {
                    one.index == 0
                        && function.parent(one.user) == block
                        && function.instruction(one.user).result.is_some_and(|result| self.only_addressed(result))
                }
                _ => false,
            })
    }

    /// `pointer` indexed by `index` times `scale` in the 67h form, as the old
    /// route's addressforms folds a word product only cells read:
    /// `[ebx+esi*4]`. The index and the base are widened where a load
    /// defines them (`addressforms::promote`), so no register is added. The
    /// wider sum names the same byte where the index is a non-negative word
    /// at every access, and the access is typed or its offset exact.
    fn widened(
        &mut self,
        inst: InstId,
        index: Operand,
        pointer: Pointer,
        scale: i64,
        factor: i64,
        valued: bool,
    ) -> Option<Pointer> {
        let Operand::Value(index) = index else { return None };
        let function = self.function;
        // A dword index is already the wide register; a word one is widened
        // where defined, which the target must price below a spill.
        let dword = self.width(function.value(index).ty).ok() == Some(4);
        let form = if dword { self.wide? } else { self.secondary? };
        let address = function.instruction(inst).result?;
        let scaled = scale > 1 || (dword && matches!(pointer, Pointer::Frame { .. }));
        if !scaled
            || !form.scales.contains(&scale)
            || !(valued || self.only_addressed(address))
            || !(dword || self.promotable(index))
        {
            return None;
        }
        // A word index is zero-extended, so it must be non-negative; a dword
        // one is truncated to the word the gep adds, so it must be one.
        let bits = if dword { 32 } else { 16 };
        // The wide sum names the byte the pointer's own offset sum does where
        // that sum is as wide: a dword pointer needs no proof, a word
        // one the facts below.
        let exact = matches!(
            self.types().get(function.value(address).ty),
            Type::Pointer(space) if self.layout.pointer(*space).index_bits >= 32
        );
        let proven = exact
            || self.accesses(address).into_iter().all(|access| {
                let fact = self.facts.get(access, index);
                let word = |fact: &Span| {
                    fact.low.clone() * factor >= i16::MIN.into() && fact.high.clone() * factor <= i16::MAX.into()
                };
                let sound = |fact: &Span| {
                    if dword { word(fact) } else { fact.low >= 0.into() && (factor == 1 || word(fact)) }
                };
                fact.is_some_and(|fact| fact.width == bits && sound(&fact))
                    && (self.typed.contains(&access) || self.exact.contains(&index))
            });
        if !proven {
            return None;
        }
        let root = match self.root(function.instruction(inst).operands[0]) {
            Operand::Value(root) => Some(root),
            _ => None,
        };
        let wide = Held { value: self.value(index), width: 4, offset: 0 };
        let (scaled, base) = match pointer {
            Pointer::Frame { disp, index: None, home, .. } => {
                (Pointer::Frame { disp, index: Some(wide), scale, home }, None)
            }
            // A dword base is the wide register already; a word one is widened
            // where defined.
            Pointer::Based { base, index: None, offset, segment, .. }
                if base.width == 4 || root.is_some_and(|root| self.promotable(root)) =>
            {
                (
                    Pointer::Based { base: Held { width: 4, ..base }, index: Some(wide), scale, offset, segment },
                    (base.width != 4).then_some(base),
                )
            }
            Pointer::Far { selector, base: Some(base), index: None, offset, .. }
                if root.is_some_and(|root| self.promotable(root)) =>
            {
                (
                    Pointer::Far { selector, base: Some(Held { width: 4, ..base }), index: Some(wide), scale, offset },
                    Some(base),
                )
            }
            // No base: twice the index is the index added to itself.
            Pointer::Far { selector, base: None, index: None, offset, .. } if scale == 2 => {
                (Pointer::Far { selector, base: Some(wide), index: Some(wide), scale: 1, offset }, None)
            }
            Pointer::Far { selector, base: None, index: None, offset, .. } => {
                (Pointer::Far { selector, base: None, index: Some(wide), scale, offset }, None)
            }
            Pointer::Global { space, index, offset, base: None, plus: None, .. } if !self.pc_relative() => {
                (Pointer::Global { space, index, offset, base: Some(wide), scale, plus: None }, None)
            }
            // A register already added to the symbol: the scaled index beside
            // it,
            // `[base+index*scale+symbol]`.
            Pointer::Global { space, index, offset, base: Some(base), scale: 1, plus: None }
                if base.width == 4 && wide.width == 4 =>
            {
                (Pointer::Global { space, index, offset, base: Some(wide), scale, plus: Some(base) }, None)
            }
            _ => return None,
        };
        self.promoted.extend(base.map(|base| base.value).into_iter().chain((!dword).then_some(wide.value)));
        Some(scaled)
    }

    /// The two registers `index` adds, where an add nothing else reads makes it
    /// at the pointer's index `width`, and that add.
    fn sum_of(
        &self,
        index: Operand,
        width: u32,
    ) -> Option<(Operand, Operand, ValueId)> {
        let Operand::Value(value) = index else { return None };
        let ValueDef::Instruction(inst) = self.function.value(value).def else { return None };
        let instruction = self.function.instruction(inst);
        let (Opcode::Binary(BinaryOp::Add), [first @ Operand::Value(_), second @ Operand::Value(_)]) =
            (&instruction.opcode, &instruction.operands[..])
        else {
            return None;
        };
        (self.width(instruction.ty).ok()? >= width && self.function.users(value).has_one_use())
            .then_some((*first, *second, value))
    }

    /// `index` less the constants added to it at the pointer's index
    /// `width` by adds nothing else reads, their sum, and those adds:
    /// truncation keeps a sum a sum, but an add narrower than the index may
    /// wrap where the sum does not.
    fn peeled(
        &self,
        index: Operand,
        width: u32,
    ) -> (Operand, i64, Vec<ValueId>) {
        let (mut at, mut total, mut adds) = (index, 0i64, Vec::new());
        while let Operand::Value(value) = at
            && let ValueDef::Instruction(inst) = self.function.value(value).def
        {
            let instruction = self.function.instruction(inst);
            let own = self.width(instruction.ty).unwrap_or(0);
            let (Opcode::Binary(kind @ (BinaryOp::Add | BinaryOp::Sub)), [from, by]) =
                (&instruction.opcode, &instruction.operands[..])
            else {
                break;
            };
            let Some(constant) = self.constant(*by, own) else { break };
            // An add something else reads is made anyway: the address uses it.
            if own < width || !self.function.users(value).has_one_use() {
                break;
            }
            total += if *kind == BinaryOp::Add { constant } else { -constant };
            adds.push(value);
            at = *from;
        }
        (at, total, adds)
    }

    /// `scale` as `lea`'s factor, `2`, `4` or `8` plus one... that is `f` in
    /// {3, 5, 9}, times an address scale `s` in {1, 2, 4, 8}: `(f - 1, s)`, the
    /// scale `lea r,[x+x*(f-1)]` takes and the scale left for the address.
    /// The index of `index * scale` with the index's own constant factor taken
    /// into the scale where the address can take what is left: `x * 3` over
    /// elements of 4 bytes is `x` at 12, which is `lea` by 3 and an address
    /// scale of 4. The product is then made only if something else reads it.
    fn absorbable(
        &mut self,
        index: Operand,
        scale: i64,
    ) -> (Operand, i64) {
        let (inner, merged, _) = self.unscaled(index, scale);
        let Operand::Value(product) = index else { return (index, scale) };
        let fits = matches!(merged, 1 | 2 | 4 | 8) || Self::lea_factor(merged).is_some();
        let dword =
            self.function.operand_type(&self.module.context, inner).is_some_and(|ty| self.width(ty).ok() == Some(4));
        if inner == index || !fits || !dword {
            return (index, scale);
        }
        let product = self.value(product);
        self.folded.insert(product);
        (inner, merged)
    }

    fn lea_factor(scale: i64) -> Option<(i64, i64)> {
        [3, 5, 9].into_iter().find_map(|f| [1, 2, 4, 8].into_iter().find(|s| f * s == scale).map(|s| (f - 1, s)))
    }

    /// `index` times `scale` with the index's own multiply by a constant
    /// taken into the scale, as LLVM's address matcher folds a `mul` or
    /// `shl` into it; and the factor the index's range must keep from
    /// wrapping, 1 where `nsw` already does.
    fn unscaled(
        &self,
        index: Operand,
        scale: i64,
    ) -> (Operand, i64, i64) {
        let Operand::Value(value) = index else { return (index, scale, 1) };
        let ValueDef::Instruction(inst) = self.function.value(value).def else { return (index, scale, 1) };
        let instruction = self.function.instruction(inst);
        let (Opcode::Binary(_), [_, by]) = (&instruction.opcode, &instruction.operands[..]) else {
            return (index, scale, 1);
        };
        let width = self.width(instruction.ty).unwrap_or(0);
        // A product's constant is either factor: `mul 12, x` is `mul x, 12`.
        let (factor, inner) = match (&instruction.opcode, self.constant(*by, width)) {
            (Opcode::Binary(BinaryOp::Mul), Some(factor)) if factor > 0 => (factor, instruction.operands[0]),
            (Opcode::Binary(BinaryOp::Mul), None) => match self.constant(instruction.operands[0], width) {
                Some(factor) if factor > 0 => (factor, *by),
                _ => return (index, scale, 1),
            },
            (Opcode::Binary(BinaryOp::Shl), Some(count)) if (0..8).contains(&count) => {
                (1 << count, instruction.operands[0])
            }
            _ => return (index, scale, 1),
        };
        let wraps = if instruction.flags.contains(llrm_mir::opcode::Flags::NSW) { 1 } else { factor };
        (inner, scale * factor, wraps)
    }

    /// The pointer `operand` offsets by constants.
    fn root(
        &self,
        mut operand: Operand,
    ) -> Operand {
        while let Operand::Value(value) = operand {
            let ValueDef::Instruction(inst) = self.function.value(value).def else { break };
            let instruction = self.function.instruction(inst);
            let Opcode::GetElementPtr { source } = instruction.opcode else { break };
            if !self.layout.collect_offset(self.types(), source, &self.indices(inst)).1.is_empty() {
                break;
            }
            operand = instruction.operands[0];
        }
        operand
    }

    /// Whether `value` is a word a load or a parameter defines: its
    /// definition can be `movzx`, as `addressforms::promote` rewrites it.
    fn promotable(
        &self,
        value: ValueId,
    ) -> bool {
        let function = self.function;
        let ty = function.value(value).ty;
        let word = self.is_far(ty) || (!self.is_float(ty) && matches!(self.width(ty), Ok(2)));
        word && match function.value(value).def {
            ValueDef::Argument(_) => true,
            ValueDef::Instruction(inst) => {
                matches!(function.instruction(inst).opcode, Opcode::Load { .. })
                    && !self.covered.contains_key(&inst)
                    && !self.consumed.contains(&inst)
                    && !self.words.contains_key(&inst)
            }
        }
    }

    /// The loads and stores through `address`, directly or at a constant
    /// offset.
    fn accesses(
        &self,
        address: ValueId,
    ) -> Vec<InstId> {
        let function = self.function;
        function
            .users(address)
            .iter()
            .flat_map(|one| match function.instruction(one.user).opcode {
                Opcode::GetElementPtr { .. } => {
                    function.instruction(one.user).result.map_or_else(Vec::new, |result| self.accesses(result))
                }
                _ => vec![one.user],
            })
            .collect()
    }

    /// `blocks` with each cell `exact_sums` indexes marked exact, and each
    /// word value a scaled address reads widened where it is defined.
    fn widen(
        &mut self,
        blocks: Vec<Block>,
    ) -> Result<Vec<Block>, Unselected> {
        let regs = self.regs();
        let marked = |what: &Semantics| {
            let exact = |operand: &Loc| match operand {
                Loc::Mem(cell)
                    if [cell.base, cell.index].iter().flatten().any(|one| self.exact_sums.contains(&one.value)) =>
                {
                    Loc::Mem(Mem { exact: true, ..cell.clone() })
                }
                _ => operand.clone(),
            };
            Semantics {
                dests: what.dests.iter().map(exact).collect(),
                sources: what.sources.iter().map(exact).collect(),
                ..what.clone()
            }
        };
        let blocks: Vec<Block> = blocks
            .into_iter()
            .map(|block| {
                let insns = block
                    .insns
                    .iter()
                    .map(|one| Arc::new(Insn { what: one.what.as_ref().map(marked), ..(**one).clone() }))
                    .collect();
                block.with_insns(insns)
            })
            .collect();
        if self.promoted.is_empty() {
            return Ok(blocks);
        }
        let by_at: IndexMap<i64, Vec<Arc<Insn>>> =
            blocks.iter().map(|block| (block.at, block.insns.to_vec())).collect();
        assert_eq!(by_at.len(), blocks.len(), "a block per address");
        let mut next = self.next;
        let mut fresh = || {
            next += 1;
            next
        };
        let mut promoted = addressforms::promote(regs, &by_at, &self.promoted, &mut fresh).map_err(Unselected)?;
        self.next = next;
        Ok(blocks
            .into_iter()
            .map(|block| block.with_insns(promoted.swap_remove(&block.at).expect("each block")))
            .collect())
    }

    /// `div` and `idiv` divide dx:ax, the high word made by `cwd` or zero,
    /// and leave both quotient and remainder.
    fn divide(
        &mut self,
        op: BinaryOp,
        inst: InstId,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let instruction = self.function.instruction(inst);
        let at = self.ats[&inst];
        let ty = instruction.ty;
        let width = self.width(ty)?;
        if width == 1 {
            return self.divide_byte(op, inst, out);
        }
        if !matches!(width, 2 | 4 | 8) {
            return refuse("a wide division");
        }
        let dividend = self.held(instruction.operands[0], ty, at, out)?;
        let signed = matches!(op, BinaryOp::SDiv | BinaryOp::SRem);
        let other = match self.paired.get(&inst) {
            Some(&partner) => self.value(partner),
            None => self.fresh(),
        };
        let (result, other) = (
            Held { value: self.value(instruction.result.expect("a result")), width, offset: 0 },
            Held { value: other, width, offset: 0 },
        );
        let (quotient, remainder) =
            if matches!(op, BinaryOp::SDiv | BinaryOp::UDiv) { (result, other) } else { (other, result) };
        // A signed division by a constant is a multiply by its reciprocal
        // where the target prices that cheaper, as the old route's
        // division::reciprocal selects.
        if let Some(constant) = self.constant(instruction.operands[1], width).filter(|_| width < 8) {
            let mut next = self.next;
            let mut fresh = || {
                next += 1;
                next
            };
            let both = remainder == result || self.paired.contains_key(&inst);
            let bits = self.significant_bits(instruction.operands[0], signed, inst);
            let reciprocal = if signed {
                division::reciprocal(dividend, constant, &[quotient, remainder], &mut fresh, self.cpu, both, bits)
            } else {
                division::unsigned_reciprocal(
                    dividend,
                    constant,
                    &[quotient, remainder],
                    &mut fresh,
                    self.cpu,
                    both,
                    bits,
                )
            }
            .map_err(Unselected)?;
            self.next = next;
            if let Some(parts) = reciprocal {
                out.extend(parts.into_iter().map(|what| insn(at, what)));
                return Ok(());
            }
        }
        let divisor = self.held(instruction.operands[1], ty, at, out)?;
        let high = Held { value: self.fresh(), width, offset: 0 };
        out.push(insn(
            at,
            if signed {
                semantics(
                    Operation::Extend,
                    match width {
                        2 => "cwd",
                        4 => "cdq",
                        _ => "cqo",
                    },
                    vec![Loc::Held(high)],
                    vec![Loc::Held(dividend)],
                )
            } else {
                semantics(
                    Operation::Move,
                    "mov",
                    vec![Loc::Held(high)],
                    vec![Loc::Imm(Imm { value: 0, width, address: None })],
                )
            },
        ));
        let what = semantics(
            Operation::Divide,
            if signed { "idiv" } else { "div" },
            vec![Loc::Held(quotient), Loc::Held(remainder)],
            vec![Loc::Held(high), Loc::Held(dividend), Loc::Held(divisor)],
        );
        out.push(insn(at, what));
        Ok(())
    }

    /// A byte division, by the operand size's own of both operands extended
    /// (as x86 selects `div r/m8` for LLVM: a byte quotient overflows only
    /// where the word's is truncated, which LLVM leaves poison).
    fn divide_byte(
        &mut self,
        op: BinaryOp,
        inst: InstId,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let instruction = self.function.instruction(inst);
        let (at, ty) = (self.ats[&inst], instruction.ty);
        let wide = self.cpu.operand_bytes as u32;
        let signed = matches!(op, BinaryOp::SDiv | BinaryOp::SRem);
        // CVP narrows `udiv i32 x, 5` to a byte: as LLVM promotes the byte to
        // a legal width before multiplying by the reciprocal, so is the
        // dividend taken to a dword here.
        if let Some(constant) = self.constant(instruction.operands[1], 1).filter(|_| !signed) {
            let byte = self.held(instruction.operands[0], ty, at, out)?;
            let (dividend, quotient, remainder) = (self.fresh_held(4), self.fresh_held(4), self.fresh_held(4));
            let mut parts =
                vec![semantics(Operation::Extend, "movzx", vec![Loc::Held(dividend)], vec![Loc::Held(byte)])];
            let mut next = self.next;
            let mut fresh = || {
                next += 1;
                next
            };
            let both = self.paired.contains_key(&inst) || matches!(op, BinaryOp::URem);
            let bits = self.significant_bits(instruction.operands[0], false, inst);
            let reciprocal = division::unsigned_reciprocal(
                dividend,
                i64::from(constant as u8),
                &[quotient, remainder],
                &mut fresh,
                self.cpu,
                both,
                bits,
            )
            .map_err(Unselected)?;
            self.next = next;
            if let Some(reciprocal) = reciprocal {
                parts.extend(reciprocal);
                out.extend(parts.into_iter().map(|what| insn(at, what)));
                let quotient_of = matches!(op, BinaryOp::UDiv);
                let keep = |value: u32, from: Held, out: &mut Vec<Arc<Insn>>| {
                    let low = Held { width: 1, ..from };
                    let into = Held { value, width: 1, offset: 0 };
                    out.push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(into)], vec![Loc::Held(low)])));
                };
                keep(
                    self.value(instruction.result.expect("a result")),
                    if quotient_of { quotient } else { remainder },
                    out,
                );
                if let Some(&partner) = self.paired.get(&inst) {
                    keep(self.value(partner), if quotient_of { remainder } else { quotient }, out);
                }
                return Ok(());
            }
        }
        let extend = if signed { "movsx" } else { "movzx" };
        let mut widened = |this: &mut Self, operand: Operand| -> Result<Held, Unselected> {
            let byte = this.held(operand, ty, at, out)?;
            let into = this.fresh_held(wide);
            out.push(insn(at, semantics(Operation::Extend, extend, vec![Loc::Held(into)], vec![Loc::Held(byte)])));
            Ok(into)
        };
        let dividend = widened(self, instruction.operands[0])?;
        let divisor = widened(self, instruction.operands[1])?;
        let (quotient, remainder, high) = (self.fresh_held(wide), self.fresh_held(wide), self.fresh_held(wide));
        out.push(insn(
            at,
            if signed {
                let sign = if wide == 2 { "cwd" } else { "cdq" };
                semantics(Operation::Extend, sign, vec![Loc::Held(high)], vec![Loc::Held(dividend)])
            } else {
                let zero = Loc::Imm(Imm { value: 0, width: wide, address: None });
                semantics(Operation::Move, "mov", vec![Loc::Held(high)], vec![zero])
            },
        ));
        out.push(insn(
            at,
            semantics(
                Operation::Divide,
                if signed { "idiv" } else { "div" },
                vec![Loc::Held(quotient), Loc::Held(remainder)],
                vec![Loc::Held(high), Loc::Held(dividend), Loc::Held(divisor)],
            ),
        ));
        let own = self.value(instruction.result.expect("a result"));
        let quotient_of = matches!(op, BinaryOp::SDiv | BinaryOp::UDiv);
        let keep = |value: u32, from: Held, out: &mut Vec<Arc<Insn>>| {
            let low = Held { width: 1, ..from };
            let into = Held { value, width: 1, offset: 0 };
            out.push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(into)], vec![Loc::Held(low)])));
        };
        keep(own, if quotient_of { quotient } else { remainder }, out);
        if let Some(&partner) = self.paired.get(&inst) {
            let partner = self.value(partner);
            keep(partner, if quotient_of { remainder } else { quotient }, out);
        }
        Ok(())
    }

    /// The bits an integer operand needs, from what MIR proves of it
    /// How many low bits hold the dividend, where known to be fewer than its
    /// width less the sign: the 486's multiply ends early on a short r/m
    /// operand, so a reciprocal is priced by them. From its known bits and,
    /// at the division, a range the middle end proves that needs the whole
    /// width. None: not proven.
    fn significant_bits(
        &self,
        operand: Operand,
        signed: bool,
        at: InstId,
    ) -> Option<i64> {
        let context = &self.module.context;
        let width = i64::from(self.function.operand_type(context, operand).and_then(|ty| context.types.int_bits(ty))?);
        let bits = if signed {
            width - i64::from(llrm_mir::valuetracking::sign_bits(context, self.function, operand)) + 1
        } else {
            // The leading bits proven zero: the mask's top ones within the
            // width.
            let zero = llrm_mir::valuetracking::known_zero(context, self.function, operand);
            width - i64::from((zero << (128 - width as u32)).leading_ones().min(width as u32))
        };
        // A range of values that all need the whole width says the multiplier
        // is that long; a narrower one says no more than not knowing, which is
        // priced at the early-out minimum, as gcc does.
        if let Operand::Value(value) = operand
            && let Some(interval) = self.facts.get(at, value).filter(|interval| i64::from(interval.width) == width)
        {
            let low = interval.low.to_big();
            let needs = i64::try_from(low.bits()).unwrap_or(width) + i64::from(signed);
            if low.sign() != num_bigint::Sign::Minus && needs >= width {
                return Some(width);
            }
        }
        // A count that says no more than the type's own is not about the
        // length.
        (bits + 1 < width).then_some(bits)
    }

    fn memory(
        regs: Regs,
        pointer: Pointer,
        width: u32,
    ) -> Mem {
        match pointer {
            Pointer::Frame { disp, index: None, .. } => frame(disp, width),
            // A frame cell and an index: the frame's until layout resolves it,
            // through BP, or EBP for a dword index (the 67h form's base).
            // A frame cell and an index: the frame's until layout resolves it,
            // through BP, or EBP for a dword index (the 67h form's base). It
            // reaches the whole object its address was made from, which a based
            // address says (`overlap`): the register is its `base`.
            Pointer::Frame { disp, index: Some(index), scale, home } => {
                let through = if index.width == 4 { RegId::EBP } else { RegId::BP };
                let cell = frame(disp, width);
                Mem {
                    through,
                    index: Some(index),
                    scale,
                    addr: cell
                        .addr
                        .map(
                            |addr| {
                                let addr = Addr { base: through.iced(), ..addr };
                                home.map_or(addr, |home| addr.in_slot(home))
                            },
                        ),
                    ..cell
                }
            }
            Pointer::Global { space, index, offset, base, scale: 1, plus } => Mem {
                disp_width: 2,
                base,
                index: plus,
                ..Mem::new(Some(Addr { index, ..Addr::new(space, offset) }), width)
            },
            // A scaled index, and a register added unscaled beside it where
            // there is one:
            // `[plus+index*scale+symbol]`.
            Pointer::Global { space, index, offset, base, scale, plus } => Mem {
                disp_width: 2,
                base: plus,
                index: base,
                scale,
                ..Mem::new(Some(Addr { index, ..Addr::new(space, offset) }), width)
            },
            Pointer::Absolute { offset, bytes } => {
                let kept = if bytes >= 8 { -1 } else { (1_i64 << (8 * bytes)) - 1 };
                Mem { disp_width: bytes.max(2), ..Mem::new(Some(Addr::new(Space::Literal, offset & kept)), width) }
            }
            Pointer::Based { base, index: None, offset, segment: None, .. } => {
                Mem { base: Some(base), offset, ..Mem::new(None, width) }
            }
            // Through the stack segment: the override is the address's.
            Pointer::Based { base, index: None, offset, segment: Some(segment), .. } => Mem {
                base: Some(base),
                offset,
                disp_width: 2,
                ..Mem::new(Some(Addr { segment: segment.iced(), ..Addr::new(Space::Literal, offset) }), width)
            },
            // An indexed cell's displacement is a literal, as a based cell's is
            // in addressforms.
            Pointer::Based { base, index: Some(index), scale, offset, segment } => Mem {
                base: Some(base),
                index: Some(index),
                scale,
                offset,
                disp_width: 2,
                ..Mem::new(
                    Some(Addr {
                        segment: (segment.unwrap_or(RegId::from(Addr::new(Space::Literal, offset).segment))).iced(),
                        ..Addr::new(Space::Literal, offset)
                    }),
                    width,
                )
            },
            Pointer::Far { selector, base, index, scale, offset } => Mem {
                offset,
                scale,
                disp_width: 2,
                base,
                index,
                selector: Some(selector),
                ..Mem::new(Some(Addr { segment: regs.far().iced(), ..Addr::new(Space::Far, offset) }), width)
            },
        }
    }

    /// Whether `ty` is a selector and an offset, two words in two registers.
    fn is_far(
        &self,
        ty: TypeId,
    ) -> bool {
        matches!(
            self.types().get(ty),
            Type::Pointer(space) if self.layout.is_pair(*space)
        )
    }

    /// The bits of a `ty` pair's offset word: its selector steps by what
    /// carries out of them.
    fn offset_bits(
        &self,
        ty: TypeId,
    ) -> i64 {
        match self.types().get(ty) {
            Type::Pointer(space) => i64::from(self.layout.offset_bits(*space)),
            _ => unreachable!("a pointer's offset"),
        }
    }

    /// Whether a displacement added to a `ty` pointer carries into its
    /// selector.
    fn carries(
        &self,
        ty: TypeId,
    ) -> bool {
        matches!(
            self.types().get(ty),
            Type::Pointer(space) if self.layout.carries(*space)
        )
    }

    fn is_float(
        &self,
        ty: TypeId,
    ) -> bool {
        matches!(self.types().get(ty), Type::Float(_))
    }

    /// A value's bytes in memory.
    fn size(
        &self,
        ty: TypeId,
    ) -> Result<u32, Unselected> {
        size_of(self.module, &self.layout, ty)
    }

    /// A far pointer's two words at `pointer`, offset first.
    fn far_loaded(
        &mut self,
        pointer: Pointer,
        volatile: bool,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> (Held, Held) {
        let regs = self.regs();
        let (offset, selector) = (self.fresh_held(2), self.fresh_held(2));
        for (held, by) in [(offset, 0), (selector, 2)] {
            let what = semantics(
                Operation::Move,
                "mov",
                vec![Loc::Held(held)],
                vec![Loc::Mem(Self::memory(regs, pointer.moved(by), 2))],
            );
            out.push(Arc::new(Insn { volatile, ..insn_of(at, what) }));
        }
        (offset, selector)
    }

    /// A far pointer operand's offset and selector, each in a register.
    fn far(
        &mut self,
        operand: Operand,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(Held, Held), Unselected> {
        // A numeric constant, null among them: selector:offset as one dword.
        // An `inttoptr` constant is one as well.
        let numeric = self
            .constant(operand, 4)
            .or_else(
                || match operand {
                    Operand::Constant(id) => self.far_number(id),
                    _ => None,
                },
            );
        if let Some(bits) = numeric {
            let halves = dword_halves(bits).map(|value| {
                let held = self.fresh_held(2);
                let word = Loc::Imm(Imm { value, width: 2, address: None });
                out.push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(held)], vec![word])));
                held
            });
            return Ok((halves[0], halves[1]));
        }
        // An address made once where it is defined is that value wherever read.
        if let Operand::Value(value) = operand
            && let Some(&(Some(base), selector)) = self.fars.get(&value)
        {
            return Ok((base, selector));
        }
        match self.pointer(operand)? {
            Pointer::Far { selector, base: Some(base), index: None, offset: 0, .. } => Ok((base, selector)),
            pointer @ Pointer::Far { selector, .. } => {
                let moved = self.fresh_held(2);
                out.push(insn(at, self.address(pointer, moved)));
                Ok((moved, selector))
            }
            _ => refuse("a far constant"),
        }
    }

    /// A cast to or from a far pointer: its halves taken apart or put
    /// together. A near pointer is into DGROUP; a segment is offset 0.
    fn far_cast(
        &mut self,
        op: CastOp,
        inst: InstId,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let regs = self.regs();
        let instruction = self.function.instruction(inst);
        let (operand, to) = (instruction.operands[0], instruction.ty);
        let from = self.function.operand_type(&self.module.context, operand).expect("a typed operand");
        let result = instruction.result.expect("a cast's value");
        let _word = |value| Loc::Imm(Imm { value, width: 2, address: None });
        let mov =
            |into: Held, from: Loc| insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(into)], vec![from]));
        if self.is_far(to) {
            if self.only_stored(result) && self.far_words(Operand::Value(result))?.is_some() {
                return Ok(());
            }
            let joined = match operand {
                Operand::Value(value) => {
                    let held = self.value(value);
                    self.joins.get(&held).copied()
                }
                _ => None,
            };
            let pair = match (op, self.types().get(from).clone()) {
                (CastOp::AddrSpaceCast, Type::Pointer(space)) if space == self.spaces.near => {
                    let offset = self.held(operand, from, at, out)?;
                    let selector = self.fresh_held(2);
                    // A frame object is in the stack's segment, which need not
                    // be DGROUP.
                    let (base, _) =
                        llrm_mir::valuetracking::underlying(&self.module.context, &self.layout, self.function, operand);
                    let framed = matches!(
                        base,
                        Operand::Value(value) if matches!(self.function.value(value).def, ValueDef::Instruction(def) if matches!(self.function.instruction(def).opcode, Opcode::Alloca { .. }))
                    );
                    let segment = if framed {
                        Loc::Reg(Reg { register: regs.stack_segment_register(), width: 2 })
                    } else {
                        let (space, index) = self.segment(self.named(base));
                        Loc::Imm(Imm { value: 0, width: 2, address: Some(Addr { index, ..Addr::new(space, 0) }) })
                    };
                    out.push(mov(selector, segment));
                    (Some(offset), selector)
                }
                (CastOp::AddrSpaceCast, Type::Pointer(space)) if space == self.spaces.stack => {
                    let offset = self.held(operand, from, at, out)?;
                    let selector = self.fresh_held(2);
                    out.push(mov(selector, Loc::Reg(Reg { register: regs.stack_segment_register(), width: 2 })));
                    (Some(offset), selector)
                }
                (CastOp::AddrSpaceCast, Type::Pointer(2)) => (None, self.held(operand, from, at, out)?),
                // Far and huge pointers are the same two words.
                (CastOp::AddrSpaceCast, Type::Pointer(space)) if self.layout.is_pair(space) => {
                    let (offset, selector) = self.far(operand, at, out)?;
                    (Some(offset), selector)
                }
                // A joined dword's words are the pointer's, as they are.
                // Copied: the join's words are the call's dword registers,
                // and a selector must be a word a segment register can take.
                (CastOp::IntToPtr, Type::Int(32)) if let Some((low, high)) = joined => {
                    let [offset, selector] = [low, high].map(|word| {
                        let copy = self.fresh_held(2);
                        out.push(mov(copy, Loc::Held(word)));
                        copy
                    });
                    (Some(offset), selector)
                }
                (CastOp::IntToPtr, Type::Int(32)) => {
                    let dword = self.held(operand, from, at, out)?;
                    self.far_dwords.insert(result, dword);
                    let (offset, selector) = self.far_of(dword, at, out);
                    (Some(offset), selector)
                }
                _ => return refuse(format!("{op:?} to a far pointer")),
            };
            self.fars.insert(result, pair);
            return Ok(());
        }
        if op == CastOp::PtrToInt && self.carries(from) {
            return refuse("a huge pointer as an integer: its packed bits are not its address");
        }
        let (offset, selector) = self.far(operand, at, out)?;
        match (op, self.types().get(to).clone()) {
            (CastOp::AddrSpaceCast, Type::Pointer(space)) if self.spaces.is_segment(Some(space)) => {
                out.push(mov(Held { value: self.value(result), width: 2, offset: 0 }, Loc::Held(selector)))
            }
            (CastOp::AddrSpaceCast, Type::Pointer(space))
                if space == self.spaces.near || space == self.spaces.stack =>
            {
                out.push(mov(Held { value: self.value(result), width: 2, offset: 0 }, Loc::Held(offset)))
            }
            (CastOp::PtrToInt, Type::Int(32)) => {
                let joined = Held { value: self.value(result), width: 4, offset: 0 };
                self.joined(joined, offset, selector, at, out);
            }
            // Truncated, as LLVM's is: segment:offset's low word.
            (CastOp::PtrToInt, Type::Int(16)) => {
                out.push(mov(Held { value: self.value(result), width: 2, offset: 0 }, Loc::Held(offset)))
            }
            _ => return refuse(format!("{op:?} of a far pointer")),
        }
        Ok(())
    }

    /// A conversion to, from or between floats, through a stack temporary
    /// where x87 reads or writes only memory: `fild`, `fistp`, and a
    /// narrowing's `fstp`, as LLVM's x87 lowering goes through the stack.
    fn float_cast(
        &mut self,
        op: CastOp,
        inst: InstId,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let regs = self.regs();
        let instruction = self.function.instruction(inst);
        let (operand, to) = (instruction.operands[0], instruction.ty);
        let from = self.function.operand_type(&self.module.context, operand).expect("a typed operand");
        let result = instruction.result.expect("a cast's value");
        // A `uitofp nneg` is a `sitofp` of the same bits (LangRef).
        let op = if op == CastOp::UIToFP && instruction.flags.contains(llrm_mir::opcode::Flags::NNEG) {
            CastOp::SIToFP
        } else {
            op
        };
        match op {
            // Exact: the register already holds it extended.
            CastOp::FPExt => {
                let held = self.float(operand, at, out)?;
                self.values.insert(result, held.value);
            }
            // Narrowing is exact where the register already holds the value
            // wider, as gcc's `-fexcess-precision=fast` leaves it, unless the
            // rounding is asked for.
            CastOp::FPTrunc if !self.cpu.float_store => {
                let held = self.float(operand, at, out)?;
                self.values.insert(result, held.value);
            }
            // A float's own precision: the narrower format's rounding, to the
            // same width.
            CastOp::FPTrunc | CastOp::FPRound => {
                // Rounded to the narrower format's width: a float's 4 bytes, a
                // double's 8.
                let size = self.size(to)? as u32;
                let held = self.float(operand, at, out)?;
                let cell = self.float_stored(held, "fstp", size, at, out);
                let into = Held { value: self.value(result), width: FLOAT, offset: 0 };
                self.float_loaded(into, "fld", cell, size, false, at, out);
            }
            CastOp::SIToFP => {
                let mut held = self.held(operand, from, at, out)?;
                // fild reads a word, a dword or a qword.
                if held.width == 1 {
                    let word = self.fresh_held(2);
                    out.push(insn(
                        at,
                        semantics(Operation::Extend, "movsx", vec![Loc::Held(word)], vec![Loc::Held(held)]),
                    ));
                    held = word;
                }
                let cell = self.temporary(i64::from(held.width));
                out.push(insn(
                    at,
                    semantics(
                        Operation::Move,
                        "mov",
                        vec![Loc::Mem(Self::memory(regs, cell, held.width))],
                        vec![Loc::Held(held)],
                    ),
                ));
                self.integer_made_float(held.width, result, to, cell, held.width, at, out)?;
            }
            // An unsigned integer of n bytes is exactly a signed one of 2n,
            // zero-extended: fild reads a word, a dword or a qword.
            CastOp::UIToFP => {
                let held = self.held(operand, from, at, out)?;
                let width = (2 * held.width).max(2);
                let cell = self.temporary(i64::from(width));
                if width <= 4 {
                    let wide = self.fresh_held(width);
                    out.push(insn(
                        at,
                        semantics(Operation::Extend, "movzx", vec![Loc::Held(wide)], vec![Loc::Held(held)]),
                    ));
                    out.push(insn(
                        at,
                        semantics(
                            Operation::Move,
                            "mov",
                            vec![Loc::Mem(Self::memory(regs, cell, width))],
                            vec![Loc::Held(wide)],
                        ),
                    ));
                } else if width == 8 {
                    let zero = Loc::Imm(Imm { value: 0, width: 4, address: None });
                    out.push(insn(
                        at,
                        semantics(
                            Operation::Move,
                            "mov",
                            vec![Loc::Mem(Self::memory(regs, cell, 4))],
                            vec![Loc::Held(held)],
                        ),
                    ));
                    out.push(insn(
                        at,
                        semantics(
                            Operation::Move,
                            "mov",
                            vec![Loc::Mem(Self::memory(regs, cell.moved(4), 4))],
                            vec![zero],
                        ),
                    ));
                } else {
                    return refuse(format!(
                        "an unsigned {}-byte integer to a float: x87 reads no signed integer wider than 8 bytes",
                        held.width
                    ));
                }
                self.integer_made_float(held.width, result, to, cell, width, at, out)?;
            }
            CastOp::FPToSI => self.float_to_integer(operand, "fisttp", result, to, false, at, out)?,
            CastOp::FPToUI => self.float_to_integer(operand, "fisttp", result, to, true, at, out)?,
            // The same bits through a stack temporary: x87 has no move
            // between a float register and an integer one.
            CastOp::BitCast if self.is_float(from) && matches!(self.size(from)?, 4 | 8) => {
                let size = self.size(from)? as u32;
                let held = self.float(operand, at, out)?;
                let cell = self.float_stored(held, "fstp", size, at, out);
                let into = Held { value: self.value(result), width: self.width(to)?, offset: 0 };
                out.push(insn(
                    at,
                    semantics(
                        Operation::Move,
                        "mov",
                        vec![Loc::Held(into)],
                        vec![Loc::Mem(Self::memory(regs, cell, size))],
                    ),
                ));
            }
            CastOp::BitCast if self.is_float(to) && matches!(self.size(to)?, 4 | 8) => {
                let size = self.size(to)? as u32;
                let held = self.held(operand, from, at, out)?;
                let cell = self.temporary(i64::from(size));
                out.push(insn(
                    at,
                    semantics(
                        Operation::Move,
                        "mov",
                        vec![Loc::Mem(Self::memory(regs, cell, size))],
                        vec![Loc::Held(held)],
                    ),
                ));
                let into = Held { value: self.value(result), width: FLOAT, offset: 0 };
                self.float_loaded(into, "fld", cell, size, false, at, out);
            }
            _ => return refuse(format!("{op:?} of a float")),
        }
        Ok(())
    }

    /// `fild` of the integer in `cell`, as the float or double `to` it is
    /// converted to: a source of a dword or more has bits a float's 24 (a
    /// double's 53 for a qword) do not hold, and the conversion rounds to the
    /// type's width where the x87's register would keep them (C11
    /// 6.3.1.4p2): through a store of that width.
    #[allow(clippy::too_many_arguments)]
    fn integer_made_float(
        &mut self,
        source_bytes: u32,
        result: ValueId,
        to: TypeId,
        cell: Pointer,
        width: u32,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let size = self.size(to)?;
        let into = Held { value: self.value(result), width: FLOAT, offset: 0 };
        let mantissa = match size {
            4 => 24,
            8 => 53,
            _ => 64,
        };
        if source_bytes * 8 <= mantissa || !self.cpu.float_store {
            self.float_loaded(into, "fild", cell, width, false, at, out);
            return Ok(());
        }
        let loaded = self.fresh_held(FLOAT);
        self.float_loaded(loaded, "fild", cell, width, false, at, out);
        let rounded = self.float_stored(loaded, "fstp", size as u32, at, out);
        self.float_loaded(into, "fld", rounded, size as u32, false, at, out);
        Ok(())
    }

    /// A float stored as an integer of `to` by `name`, and loaded back. x87
    /// stores only signed words, dwords and qwords: an unsigned integer is
    /// stored twice as wide, a byte as a word, and the low part read.
    fn float_to_integer(
        &mut self,
        operand: Operand,
        name: &str,
        result: ValueId,
        to: TypeId,
        unsigned: bool,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let regs = self.regs();
        let width = self.width(to)?;
        let held = self.float(operand, at, out)?;
        let cell = self.float_stored(held, name, (if unsigned { 2 * width } else { width }).max(2), at, out);
        let into = Held { value: self.value(result), width, offset: 0 };
        out.push(insn(
            at,
            semantics(Operation::Move, "mov", vec![Loc::Held(into)], vec![Loc::Mem(Self::memory(regs, cell, width))]),
        ));
        Ok(())
    }

    /// The load `operand` is, if its cell is its reader's operand.
    fn cell(
        &self,
        operand: Operand,
    ) -> Option<InstId> {
        let Operand::Value(value) = operand else { return None };
        match self.function.value(value).def {
            ValueDef::Instruction(load) if self.covered.contains_key(&load) => Some(load),
            _ => None,
        }
    }

    /// `into` made of a low and a high word, and dropped if only its words
    /// are read: they are remembered.
    fn joined(
        &mut self,
        into: Held,
        low: Held,
        high: Held,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) {
        let (wide_low, wide_high, shifted) = (self.half(), self.half(), self.half());
        self.halves.insert(into.value);
        self.joins.insert(into.value, (low, high));
        let sixteen = Loc::Imm(Imm { value: 16, width: 1, address: None });
        for what in [
            semantics(Operation::Extend, "movzx", vec![Loc::Held(wide_low)], vec![Loc::Held(low)]),
            semantics(Operation::Extend, "movzx", vec![Loc::Held(wide_high)], vec![Loc::Held(high)]),
            semantics(Operation::Binary, "shl", vec![Loc::Held(shifted)], vec![Loc::Held(wide_high), sixteen]),
            semantics(Operation::Binary, "or", vec![Loc::Held(into)], vec![Loc::Held(shifted), Loc::Held(wide_low)]),
        ] {
            out.push(insn(at, what));
        }
    }

    fn instruction(
        &mut self,
        inst: InstId,
        block_at: &IndexMap<BlockId, i64>,
        out: &mut Vec<Arc<Insn>>,
        convention: &Convention,
    ) -> Result<(), Unselected> {
        self.selected_by_pattern(inst, block_at, out, convention)
    }

    fn branch(
        &mut self,
        inst: InstId,
        block_at: &IndexMap<BlockId, i64>,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let function = self.function;
        let operands = &function.instruction(inst).operands;
        match operands[..] {
            [Operand::Block(target)] => {
                out.push(insn(at, jump(block_at[&target])));
            }
            [Operand::Value(_), Operand::Block(taken), Operand::Block(otherwise)] if taken == otherwise => {
                out.push(insn(at, jump(block_at[&taken])));
            }
            [Operand::Value(condition), Operand::Block(taken), Operand::Block(_)] => {
                let code = match self.fused_compare(condition) {
                    Some(compare) => match self.compare(compare, at, out)? {
                        Test::One(code) => code,
                        _ => unreachable!("only a one-condition compare is fused"),
                    },
                    None => {
                        let tested = Loc::Held(Held { value: self.value(condition), width: 1, offset: 0 });
                        let zero = Loc::Imm(Imm { value: 0, width: 1, address: None });
                        out.push(insn(at, semantics(Operation::Compare, "cmp", vec![], vec![tested, zero])));
                        "jne"
                    }
                };
                let branch =
                    Semantics { target: Some(block_at[&taken]), ..semantics(Operation::Branch, code, vec![], vec![]) };
                out.push(insn(at, branch));
            }
            [Operand::Constant(_), ..] => {
                let block = function.parent(inst).expect("a placed branch");
                out.push(insn(at, jump(block_at[&self.successors(block)[0]])));
            }
            _ => return refuse("a branch of no form"),
        }
        Ok(())
    }

    fn ret(
        &mut self,
        inst: InstId,
        convention: &Convention,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let function = self.function;
        let operands = &function.instruction(inst).operands;
        let type_of = |operand: Operand| function.operand_type(&self.module.context, operand).expect("a typed operand");
        let what = semantics(Operation::Return, "", vec![], vec![]);
        let mut one = Insn { reads_complete: true, ..Insn::new(at, Some((at, at)), Some(what), vec![], vec![]) };
        if let Some(&value) = operands.first().filter(|&&one| self.is_float(type_of(one))) {
            // Left in st(0).
            let held = self.float(value, at, out)?;
            out.push(insn(at, semantics(Operation::FloatStore, "", vec![], vec![Loc::Held(held)])));
        } else if let Some(&value) = operands.first().filter(|&&one| self.is_wide(type_of(one))) {
            // The convention's pair, low half first.
            let (low, high) = self.wide(value, at, out)?;
            let [low_register, high_register] = convention.returns[..] else {
                return refuse("a wide result the convention has no register pair for");
            };
            one.requires = vec![(low, self.regs().root(low_register)), (high, self.regs().root(high_register))];
            one.uses = vec![low.value, high.value];
        } else if let Some(&value) = operands.first().filter(|&&one| self.is_far(type_of(one))) {
            // One register holds both, offset low and selector high: the dword
            // the pointer was made from, if it was.
            let made_of = match value {
                Operand::Value(id) => self.far_dwords.get(&id).copied(),
                _ => None,
            };
            if let ([whole], Some(dword)) = (&convention.returns[..], made_of) {
                one.requires = vec![(dword, *whole)];
                one.uses = vec![dword.value];
                out.push(Arc::new(one));
                return Ok(());
            }
            // A constant is the dword it is: one move.
            if let ([whole], Operand::Constant(id)) = (&convention.returns[..], value)
                && let Some(number) = self.far_number(id)
            {
                let dword = self.fresh_held(4);
                let word = Loc::Imm(Imm { value: number, width: 4, address: None });
                out.push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(dword)], vec![word])));
                one.requires = vec![(dword, *whole)];
                one.uses = vec![dword.value];
                out.push(Arc::new(one));
                return Ok(());
            }
            let (offset, selector) = self.far(value, at, out)?;
            match convention.returns[..] {
                [low, high] => {
                    one.requires = vec![(offset, low), (selector, high)];
                    one.uses = vec![offset.value, selector.value];
                }
                // One register holds both: the offset low, the selector high.
                [whole] => {
                    let dword = self.fresh_held(4);
                    self.joined(dword, offset, selector, at, out);
                    one.requires = vec![(dword, whole)];
                    one.uses = vec![dword.value];
                }
                _ => return refuse("a far result the convention has no registers for"),
            }
        } else if let Some(fields) = operands
            .first()
            .and_then(|&one| if let Operand::Value(value) = one { self.fields.get(&value).cloned() } else { None })
        {
            // An aggregate of scalars: each field in the register the
            // convention names for it.
            if fields.len() != convention.returns.len() {
                return refuse("an aggregate result the convention has no registers for");
            }
            one.requires = fields.iter().copied().zip(convention.returns.iter().copied()).collect();
            one.uses = fields.iter().map(|held| held.value).collect();
        } else if let Some(&value) = operands.first() {
            // A constant in a register pair is a half each: the second is its
            // high half, not a shift of the register that holds the whole.
            if let ([low, high], Operand::Constant(id)) = (&convention.returns[..], value)
                && let Ok(whole) = self.width(type_of(value))
                && whole % 2 == 0
                && let ConstantKind::Int(bits) = self.module.context.get(id).kind
            {
                let half = whole / 2;
                let (shift, mask) = (8 * half, (1i128 << (8 * half)) - 1);
                let word = |part: i128| Loc::Imm(Imm { value: (part & mask) as i64, width: half, address: None });
                let (low_word, high_word) = (self.fresh_held(half), self.fresh_held(half));
                for (into, part) in [(low_word, bits as i128), (high_word, (bits >> shift) as i128)] {
                    out.push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(into)], vec![word(part)])));
                }
                one.requires = vec![(low_word, *low), (high_word, *high)];
                one.uses = vec![low_word.value, high_word.value];
                out.push(Arc::new(one));
                return Ok(());
            }
            let held = self.held(value, type_of(value), at, out)?;
            one.requires = match convention.returns[..] {
                [register] => vec![(held, register)],
                // A dword result in a word pair: the words it was joined from.
                [low, high] if held.width == 4 && self.joins.contains_key(&held.value) => {
                    let (low_word, high_word) = self.joins[&held.value];
                    vec![(low_word, low), (high_word, high)]
                }
                // Else its low word, and its high word shifted down.
                [low, high] if held.width == 4 => {
                    let top = Held { value: self.fresh(), width: 4, offset: 0 };
                    let sixteen = Loc::Imm(Imm { value: 16, width: 1, address: None });
                    out.push(insn(
                        at,
                        semantics(Operation::Binary, "shr", vec![Loc::Held(top)], vec![Loc::Held(held), sixteen]),
                    ));
                    vec![(Held { width: 2, ..held }, low), (Held { width: 2, ..top }, high)]
                }
                _ => return refuse("a result the convention has no registers for"),
            };
            one.uses = one.requires.iter().map(|(held, _)| held.value).collect();
        }
        out.push(Arc::new(one));
        Ok(())
    }

    /// What a call may read and write: `effects`, and never the frame bytes
    /// no exposed alloca occupies.
    fn listed(
        &self,
        effects: llrm_mir::memory::Effects,
        disturbs: BTreeSet<RegId>,
    ) -> Arc<crate::model::lir::CallMemory> {
        Arc::new(crate::model::lir::CallMemory { effects, private: self.private.clone(), disturbs, block: false })
    }

    /// A direct call: its arguments pushed as its convention orders them,
    /// its result delivered in ax or dx:ax, and what its contract says it
    /// destroys and who pops.
    fn call(
        &mut self,
        inst: InstId,
        convention: u32,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let function = self.function;
        let instruction = function.instruction(inst);
        let (callee, arguments) = instruction.operands.split_last().expect("a callee");
        // An invoke's two destinations are not arguments.
        let arguments =
            if matches!(instruction.opcode, Opcode::Invoke(_)) { &arguments[..arguments.len() - 2] } else { arguments };
        let global = match *callee {
            Operand::Constant(constant) => match self.module.context.get(constant).kind {
                ConstantKind::Global(global) => Some(self.module.global(global)),
                _ => None,
            },
            Operand::Value(_) => None,
            Operand::Block(_) => return refuse("a call of a block"),
        };
        let Some(global) = global else { return self.indirect(inst, convention, *callee, arguments, at, out) };
        let name = global.name.owned().unwrap_or_default();
        if let Some(info) = llrm_mir::atomic::decode(&name) {
            return self.atomic_exchange(inst, info, arguments, at, out);
        }
        if llrm_mir::intrinsics::is_reserved(&name) {
            return match Intrinsic::named(&name) {
                Some(Intrinsic::MemSet) => self.memset(arguments, at, out),
                Some(Intrinsic::MemSetPattern) => self.memset_pattern(arguments, at, out),
                Some(Intrinsic::MemCpy) => self.memcpy(arguments, false, at, out),
                Some(Intrinsic::MemMove) => {
                    let proved = |kind: &str| instruction.metadata.iter().any(|(one, _)| one == kind);
                    match (proved(llrm_mir::intrinsics::FORWARD), proved(llrm_mir::intrinsics::BACKWARD)) {
                        (true, false) => self.memcpy(arguments, false, at, out),
                        (false, true) => self.memcpy(arguments, true, at, out),
                        _ => self.memmove_loads_then_stores(arguments, at, out),
                    }
                }
                Some(Intrinsic::Unary(function)) => {
                    let Some(&(_, name)) = FLOAT_FUNCTIONS.iter().find(|(one, _)| *one == function) else {
                        return refuse(format!("{function:?}"));
                    };
                    let a = self.float(arguments[0], at, out)?;
                    let result =
                        Held { value: self.value(instruction.result.expect("a result")), width: FLOAT, offset: 0 };
                    let mut one = insn_of(
                        at,
                        semantics(Operation::FloatUnary, name, vec![Loc::Held(result)], vec![Loc::Held(a)]),
                    );
                    // The sequence pushes above its operand: the stack's top
                    // slots are not free for a value live across it.
                    let scratch = llrm_x86::select::x87_scratch(name);
                    one.clobbers.extend(self.regs().rfp_registers().iter().rev().take(scratch).copied());
                    out.push(Arc::new(one));
                    Ok(())
                }
                // Rounds as the machine's default mode does: fistp.
                Some(Intrinsic::LRint | Intrinsic::LLRint) => {
                    let result = instruction.result.expect("lrint's value");
                    self.float_to_integer(arguments[0], "fistp", result, instruction.ty, false, at, out)
                }
                Some(intrinsic @ (Intrinsic::PortIn | Intrinsic::PortOut)) => {
                    self.port(intrinsic == Intrinsic::PortIn, inst, arguments, at, out)
                }
                Some(Intrinsic::Fixed { divide }) => self.fixed(divide, inst, arguments, at, out),
                Some(Intrinsic::Code) => self.inline_code(inst, convention, name, arguments, at, out),
                Some(Intrinsic::Asm) => {
                    let Some(block) = llrm_mir::intrinsics::asm(&name) else {
                        return refuse(format!("@{name} does not parse"));
                    };
                    // The symbols the block names come first, as addresses.
                    let (symbols, arguments) = arguments.split_at(block.fixups.len());
                    let mut named = Vec::new();
                    for (operand, fixup) in symbols.iter().zip(&block.fixups) {
                        // The constant, seen through a cast of its address
                        // space.
                        let mut operand = *operand;
                        while let Operand::Value(value) = operand
                            && let ValueDef::Instruction(inst) = self.function.value(value).def
                            && self.function.instruction(inst).opcode == Opcode::Cast(CastOp::AddrSpaceCast)
                        {
                            operand = self.function.instruction(inst).operands[0];
                        }
                        let Operand::Constant(id) = operand else {
                            return refuse(format!("@{name} names a symbol by a computed address"));
                        };
                        let (global, offset) = crate::backend::globals::target(self.module, &self.layout, id)
                            .map_err(|error| Unselected(format!("{error}: {:?}", self.module.context.get(id).kind)))?;
                        named.push(InlineSymbol {
                            at: fixup.at,
                            kind: fixup.kind.clone(),
                            global: (crate::backend::globals::space(self.module, global), i64::from(global.0)),
                            addend: offset as i64 + fixup.addend,
                        });
                    }
                    self.inline_symbols.insert(at, named);
                    self.called(inst, convention, Callee::Inline(name, block.code), arguments, at, out)
                }
                Some(Intrinsic::PtrDiff) => self.pointer_difference(inst, arguments, at, out),
                Some(Intrinsic::Window) => self.window(inst, arguments, at, out),
                Some(Intrinsic::VaStart) => self.va_start(arguments, at, out),
                // A list that is a pointer owns nothing to release.
                Some(Intrinsic::VaEnd) => Ok(()),
                Some(Intrinsic::VaCopy) => self.va_copy(arguments, at, out),
                Some(Intrinsic::StackSave) => self.stack_save(inst, at, out),
                Some(Intrinsic::StackRestore) => self.stack_restore(arguments, at, out),
                // Where a local's bytes are live: read by the frame layout, no
                // code.
                Some(Intrinsic::LifetimeStart | Intrinsic::LifetimeEnd) => Ok(()),
                // A fact for the passes: no code.
                Some(Intrinsic::Assume) => Ok(()),
                // A fact for the passes (SelectionDAGBuilder.cpp#L7680): no
                // code.
                Some(Intrinsic::InvariantStart | Intrinsic::InvariantEnd) => Ok(()),
                // A hint; the 386 and 486 have no prefetch instruction.
                Some(Intrinsic::Prefetch | Intrinsic::FakeUse) => Ok(()),
                _ => refuse(format!("@{name}")),
            };
        }
        if let Some(declared) = global.function() {
            in_the_frame(&declared.parameter_attrs)?;
        }
        self.called(inst, convention, Callee::Direct(name, far(global)?), arguments, at, out)
    }

    /// The bytes between two carried pointers into one object: each is
    /// canonical, so the selectors differ by whole strides and the offsets by
    /// the rest, `((selector - selector) >> stride << 16) + (offset - offset)`.
    fn pointer_difference(
        &mut self,
        inst: InstId,
        arguments: &[Operand],
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let Some(shift) = self.segments.huge_shift else {
            return refuse("a huge pointer difference on a machine that states no selector stride");
        };
        let instruction = self.function.instruction(inst);
        let result = instruction.result.expect("a difference");
        if self.width(instruction.ty)? != 4 {
            return refuse("a huge pointer difference that is not a dword");
        }
        let ((a_offset, a_selector), (b_offset, b_selector)) =
            (self.far(arguments[0], at, out)?, self.far(arguments[1], at, out)?);
        let widened = |selector: &mut Self, held: Held, out: &mut Vec<Arc<Insn>>| {
            let wide = selector.fresh_held(4);
            out.push(insn(at, semantics(Operation::Extend, "movzx", vec![Loc::Held(wide)], vec![Loc::Held(held)])));
            wide
        };
        let binary =
            |selector: &mut Self, name: &str, into: Option<Held>, sources: Vec<Loc>, out: &mut Vec<Arc<Insn>>| {
                let into = into.unwrap_or_else(|| selector.fresh_held(4));
                out.push(insn(at, semantics(Operation::Binary, name, vec![Loc::Held(into)], sources)));
                into
            };
        let byte = |value: i64| Loc::Imm(Imm { value, width: 1, address: None });
        let (a, b) = (widened(self, a_offset, out), widened(self, b_offset, out));
        let within = binary(self, "sub", None, vec![Loc::Held(a), Loc::Held(b)], out);
        let (a, b) = (widened(self, a_selector, out), widened(self, b_selector, out));
        let between = binary(self, "sub", None, vec![Loc::Held(a), Loc::Held(b)], out);
        let strides = binary(self, "sar", None, vec![Loc::Held(between), byte(i64::from(shift))], out);
        let offset_bits =
            self.offset_bits(self.function.operand_type(&self.module.context, arguments[0]).expect("a typed operand"));
        let high = binary(self, "shl", None, vec![Loc::Held(strides), byte(offset_bits)], out);
        let into = Held { value: self.value(result), width: 4, offset: 0 };
        binary(self, "add", Some(into), vec![Loc::Held(within), Loc::Held(high)], out);
        Ok(())
    }

    /// A call through a code pointer: near through its word, far through a
    /// stack temporary holding offset then selector, the only operand
    /// `call m16:16` has.
    fn indirect(
        &mut self,
        inst: InstId,
        convention: u32,
        callee: Operand,
        arguments: &[Operand],
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let regs = self.regs();
        let ty = self.function.operand_type(&self.module.context, callee).expect("a typed callee");
        let target = if self.is_far(ty) {
            let (offset, selector) = self.far(callee, at, out)?;
            let cell = self.temporary(4);
            for (held, by) in [(offset, 0), (selector, 2)] {
                out.push(insn(
                    at,
                    semantics(
                        Operation::Move,
                        "mov",
                        vec![Loc::Mem(Self::memory(regs, cell.moved(by), 2))],
                        vec![Loc::Held(held)],
                    ),
                ));
            }
            Loc::Mem(Self::memory(regs, cell, 4))
        } else {
            Loc::Held(self.held(callee, ty, at, out)?)
        };
        self.called(inst, convention, Callee::Indirect(target), arguments, at, out)
    }

    /// Inline code, its bytes laid down at the site with each frame place
    /// its arguments name patched in as a displacement from BP.
    fn inline_code(
        &mut self,
        inst: InstId,
        convention: u32,
        name: String,
        arguments: &[Operand],
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let Some((mut bytes, places)) = llrm_mir::intrinsics::code(&name) else {
            return refuse(format!("@{name} does not parse"));
        };
        let mut patched = Vec::new();
        for (&argument, (offset, addend)) in arguments.iter().zip(places) {
            let Pointer::Frame { disp, index: None, .. } = self.pointer(argument)? else {
                return refuse("inline code naming other than a frame place");
            };
            bytes[offset..offset + 2].copy_from_slice(&((disp + addend) as u16).to_le_bytes());
            patched.push((offset, disp, addend));
        }
        let pushed = arguments.get(patched.len()..).unwrap_or_default();
        self.inline_places.insert(at, patched);
        self.called(inst, convention, Callee::Inline(name, bytes), pushed, at, out)
    }

    /// The low and the high word of a dword: the words it was joined from, else
    /// its low word and its high word shifted down.
    fn words(
        &mut self,
        held: Held,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> (Held, Held) {
        if let Some(&(low, high)) = self.joins.get(&held.value).filter(|_| held.width == 4) {
            return (low, high);
        }
        let top = Held { value: self.fresh(), width: 4, offset: 0 };
        let sixteen = Loc::Imm(Imm { value: 16, width: 1, address: None });
        out.push(insn(at, semantics(Operation::Binary, "shr", vec![Loc::Held(top)], vec![Loc::Held(held), sixteen])));
        (Held { width: 2, ..held }, Held { width: 2, ..top })
    }

    /// The offset and the selector of the far pointer a dword is: its low word
    /// and its high word, which a segment register takes from a word of its
    /// own. The selector as a view of the shifted dword was a second width of
    /// one value, which the allocator did not hoist out of a loop.
    fn far_of(
        &mut self,
        dword: Held,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> (Held, Held) {
        let (offset, top) = self.words(dword, at, out);
        let selector = self.fresh_held(2);
        out.push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(selector)], vec![Loc::Held(top)])));
        (offset, selector)
    }

    /// `held` widened to `width` bytes, as its `signext` says, where it is
    /// narrower.
    fn extended(
        &mut self,
        held: Held,
        width: u32,
        signed: bool,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Held {
        if held.width >= width {
            return held;
        }
        let word = Held { value: self.fresh(), width, offset: 0 };
        out.push(insn(
            at,
            semantics(
                Operation::Extend,
                if signed { "movsx" } else { "movzx" },
                vec![Loc::Held(word)],
                vec![Loc::Held(held)],
            ),
        ));
        word
    }

    fn called(
        &mut self,
        inst: InstId,
        convention: u32,
        callee: Callee,
        arguments: &[Operand],
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let regs = self.regs();
        let function = self.function;
        let instruction = function.instruction(inst);
        let name = match &callee {
            Callee::Direct(name, _) | Callee::Inline(name, _) => name.clone(),
            Callee::Indirect(_) => String::new(),
        };
        let variadic = matches!(
            &instruction.opcode,
            Opcode::Call(info) | Opcode::Invoke(info) if self.module.signature(info.function_type).2
        );
        let Passing { in_order, pops, registers: entry, inreg } = passing(self.arch, convention, variadic)?;
        // This path places every argument by its position: an `inreg` one
        // would be left on the stack (the DAG builder places them).
        if inreg.is_some()
            && matches!(
                &instruction.opcode,
                Opcode::Call(info) | Opcode::Invoke(info)
                    if info.argument_attrs.iter().flatten().any(
                        |one| matches!(one, llrm_mir::Attribute::Flag(name) if name == "inreg")
                    )
            )
        {
            return refuse("an `inreg` argument on this path");
        }
        if convention == llrm_mir::opcode::X86_INTR {
            // An interrupt handler is entered with the flags pushed; its iret
            // takes them.
            out.push(insn(at, semantics(Operation::Nothing, "pushf", vec![], vec![])));
        }
        // The arguments the ABI passes in registers are the call's last.
        let registers = self.abi.registers(&name).unwrap_or_default();
        let Some(stacked) = arguments.len().checked_sub(registers.arguments.len()) else {
            return refuse(format!("@{name} takes {} arguments in registers", registers.arguments.len()));
        };
        let (arguments, in_registers) = arguments.split_at(stacked);
        let mut requires = Vec::new();
        for (&argument, &register) in in_registers.iter().zip(&registers.arguments) {
            let ty = function.operand_type(&self.module.context, argument).expect("a typed argument");
            let held = self.held(argument, ty, at, out)?;
            if held.width as usize != register.size() {
                return refuse(format!("@{name}'s {register:?} argument of {} bytes", held.width));
            }
            requires.push((held, register));
        }
        // A call of a function with more arguments than it declares parameters
        // (an old-style `()` definition): the callee pops what it
        // declares, and the rest, which were pushed first, are the caller's to
        // remove.
        let declared = llrm_mir::memory::callee(&self.module.context, function, inst)
            .and_then(|id| self.module.global(id).function())
            .map(|one| one.parameters().len());
        let extra = match declared {
            Some(declared) if pops && !variadic && registers.arguments.is_empty() => {
                (arguments.len() + in_registers.len()).saturating_sub(declared).min(arguments.len())
            }
            _ => 0,
        };
        let described = arguments.len() - extra;
        // The convention's own: each argument by where the description puts it.
        let mut placed = None;
        let mut stack_only: Vec<usize> = (0..arguments.len()).collect();
        if let Some(entry) = entry {
            let attrs = match &instruction.opcode {
                Opcode::Call(info) | Opcode::Invoke(info) => info.argument_attrs.as_slice(),
                _ => &[],
            };
            let class = |index: usize| class_of(attrs.get(index).map_or(&[], Vec::as_slice));
            let mut placed_arguments = Vec::new();
            for (index, &argument) in arguments.iter().enumerate().take(described) {
                if class(index) == Some(llrm_mir::opcode::RESULT_POINTER) {
                    continue;
                }
                let ty = function.operand_type(&self.module.context, argument).expect("a typed argument");
                let size = match byval_type(attrs.get(index).map_or(&[], Vec::as_slice)) {
                    Some(bytes) => byval_bytes(self.module, &self.layout, self.arch, bytes)?,
                    None => self.size(ty)?,
                };
                placed_arguments.push(argument_of(self.types(), ty, size, class(index), false));
            }
            let mut placement = place_arguments(self.arch, entry, &placed_arguments, &[]);
            let mut next = placement.places.clone().into_iter();
            let mut places = Vec::new();
            for index in 0..arguments.len() {
                if index >= described {
                    places.push(llrm_target::calling::Place::Stack(0));
                } else if class(index) == Some(llrm_mir::opcode::RESULT_POINTER) {
                    // In its register, else pushed with the stack arguments.
                    match entry.aggregate.as_ref().and_then(|one| one.pointer_register.clone()) {
                        Some(register) => {
                            placement.used.push(register.clone());
                            places.push(llrm_target::calling::Place::Registers(vec![register]));
                        }
                        None => places.push(llrm_target::calling::Place::Stack(0)),
                    }
                } else {
                    places.push(next.next().expect("a place for each argument"));
                }
            }
            placement.places = places;
            for (index, place) in placement.places.iter().enumerate() {
                let llrm_target::calling::Place::Registers(names) = place else { continue };
                let argument = arguments[index];
                let ty = function.operand_type(&self.module.context, argument).expect("a typed argument");
                let registers: Vec<RegId> = names.iter().map(|name| self.arch.register_named(name)).collect();
                if let [low, high] = registers[..] {
                    // A pair: an i64's dwords, a far pointer's offset and
                    // selector, or a long's words.
                    let (lo, hi) = if self.is_wide(ty) {
                        self.wide(argument, at, out)?
                    } else if self.is_far(ty) {
                        self.far(argument, at, out)?
                    } else {
                        let held = self.held(argument, ty, at, out)?;
                        self.words(held, at, out)
                    };
                    requires.extend([(lo, low), (hi, high)]);
                } else {
                    let held = self.held(argument, ty, at, out)?;
                    let signed = matches!(
                        &instruction.opcode,
                        Opcode::Call(info) if info.argument_attrs.get(index).is_some_and(|attrs| llrm_mir::memory::has(attrs, "signext"))
                    );
                    if entry.sized_arguments {
                        // The register is the value's own width: AL, AX or EAX.
                        requires.push((held, regs.named(registers[0], i64::from(held.width))));
                    } else {
                        let held = self.extended(held, registers[0].size() as u32, signed, at, out);
                        requires.push((held, registers[0]));
                    }
                }
            }
            // The vector registers a variadic call passes in, which the
            // callee's prologue saves: none yet.
            if let Some(name) = entry.variadic_vector_register.as_ref().filter(|_| variadic) {
                let count = self.fresh_held(1);
                let zero = Loc::Imm(Imm { value: 0, width: 1, address: None });
                out.push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(count)], vec![zero])));
                requires.push((count, regs.named(llrm_x86::calling::register(name), 1)));
            }
            stack_only.retain(|&index| matches!(placement.places[index], llrm_target::calling::Place::Stack(_)));
            placed = Some((entry, placement));
        }
        let mut order = stack_only;
        if !in_order {
            order.reverse();
        }
        let first_push = out.len();
        let mut pushed = 0;
        let mut spans: Vec<(usize, i64)> = Vec::new();
        for index in order {
            spans.push((index, pushed));
            let argument = arguments[index];
            let ty = function.operand_type(&self.module.context, argument).expect("a typed argument");
            let attrs = match &instruction.opcode {
                Opcode::Call(info) | Opcode::Invoke(info) => {
                    info.argument_attrs.get(index).map_or(&[][..], Vec::as_slice)
                }
                _ => &[],
            };
            if let Some(aggregate) = byval_type(attrs) {
                pushed += self.pushed_bytes(argument, aggregate, at, out)?;
                continue;
            }
            if self.is_float(ty) {
                // Its bytes from a stack temporary, the high dword pushed
                // first; a constant's bits pushed as they are.
                let size = self.size(ty)?;
                if let Operand::Constant(id) = argument
                    && matches!(size, 4 | 8)
                    && let ConstantKind::Float(bits) = self.module.context.get(id).kind
                {
                    let bits = if size == 4 { u64::from(bits as u32) } else { bits };
                    for by in (0..i64::from(size) / 4).rev() {
                        let value = (bits >> (32 * by)) as u32 as i64;
                        // Tuned for size, the two words where they are fewer
                        // bytes.
                        let words =
                            if self.cpu.size && peep::guards::split_push_smaller(self.arch.object().bitness, value) {
                                vec![(value >> 16, 2), (value & 0xFFFF, 2)]
                            } else {
                                vec![(value, 4)]
                            };
                        for (value, width) in words {
                            let push = Loc::Imm(Imm { value, width, address: None });
                            out.push(insn(at, semantics(Operation::Push, "push", vec![], vec![push])));
                        }
                    }
                    pushed += i64::from(size);
                    continue;
                }
                let held = self.float(argument, at, out)?;
                // A float or double goes to the stack where the target
                // addresses it (`[esp]`; 16-bit addressing has no
                // stack pointer base): the space made, then the value stored
                // into it, as gcc does, and not stored to a
                // cell and pushed from it.
                if matches!(size, 4 | 8 | 10) && self.arch.object().bitness == 32 {
                    // An extended float takes whole slots (12 bytes), its 10
                    // stored at the lower addresses: the
                    // callee reads the next argument 12 bytes on.
                    let slot = (i64::from(size) + self.arch.stack_slot_bytes() - 1) / self.arch.stack_slot_bytes()
                        * self.arch.stack_slot_bytes();
                    let sp = Loc::Reg(Reg { register: self.arch.stack_pointer(), width: self.address_bytes() });
                    let count = Loc::Imm(Imm { value: slot, width: 2, address: None });
                    out.push(insn(at, semantics(Operation::Binary, "sub", vec![sp.clone()], vec![sp, count])));
                    let top = Mem { through: self.arch.stack_pointer(), disp_width: 0, ..Mem::new(None, size) };
                    out.push(insn(
                        at,
                        semantics(Operation::FloatStore, "fstp", vec![Loc::Mem(top)], vec![Loc::Held(held)]),
                    ));
                    pushed += slot;
                    continue;
                }
                let cell = self.float_stored(held, "fstp", size, at, out);
                // Its highest bytes pushed first: dwords, and an extended
                // float's last word.
                let dwords = (0..i64::from(size) / 4).map(|dword| (dword * 4, 4));
                let word = (size % 4 == 2).then(|| (i64::from(size) - 2, 2));
                for (by, width) in dwords.chain(word).collect::<Vec<_>>().into_iter().rev() {
                    out.push(insn(
                        at,
                        semantics(
                            Operation::Push,
                            "push",
                            vec![],
                            vec![Loc::Mem(Self::memory(regs, cell.moved(by), width))],
                        ),
                    ));
                }
                pushed += i64::from(size);
                continue;
            }
            if self.is_wide(ty) {
                // Its low dword at the lower address: the high pushed first.
                let (low, high) = self.wide(argument, at, out)?;
                for held in [high, low] {
                    out.push(insn(at, semantics(Operation::Push, "push", vec![], vec![Loc::Held(held)])));
                }
                pushed += 8;
                continue;
            }
            if self.is_far(ty) {
                // Its offset at the lower address: the selector pushed first.
                let (offset, selector) = self.far(argument, at, out)?;
                for held in [selector, offset] {
                    out.push(insn(at, semantics(Operation::Push, "push", vec![], vec![Loc::Held(held)])));
                }
                pushed += 4;
                continue;
            }
            let mut held = self.held(argument, ty, at, out)?;
            if i64::from(held.width) < self.arch.stack_slot_bytes() {
                // A value narrower than a stack slot goes as one, extended as
                // its signext says.
                let signed = matches!(
                    &instruction.opcode,
                    Opcode::Call(info) if info.argument_attrs.get(index).is_some_and(|attrs| llrm_mir::memory::has(attrs, "signext"))
                );
                let word = Held { value: self.fresh(), width: self.arch.stack_slot_bytes() as u32, offset: 0 };
                out.push(insn(
                    at,
                    semantics(
                        Operation::Extend,
                        if signed { "movsx" } else { "movzx" },
                        vec![Loc::Held(word)],
                        vec![Loc::Held(held)],
                    ),
                ));
                held = word;
            }
            // A dword joined from two words goes as those words, high first.
            if let Some(&(low, high)) = self.joins.get(&held.value).filter(|_| held.width == 4) {
                for word in [high, low] {
                    out.push(insn(at, semantics(Operation::Push, "push", vec![], vec![Loc::Held(word)])));
                }
                pushed += 4;
                continue;
            }
            pushed += slot(self.arch, held.width);
            out.push(insn(at, semantics(Operation::Push, "push", vec![], vec![Loc::Held(held)])));
        }
        // The stack a multiple of the target's alignment at the call, as the
        // callee assumes it: what the arguments leave short is pushed first,
        // above them, and the caller removes it with them. A callee that pops
        // its own arguments cannot be told to leave a pad.
        let align = self.callee_facts.stack_alignment(self.arch, &name);
        let pad = if pops || align <= self.arch.stack_slot_bytes() || self.arch.object().bitness < 32 {
            0
        } else {
            (align - pushed % align) % align
        };
        for _ in 0..pad / self.arch.stack_slot_bytes() {
            out.insert(
                first_push,
                insn(
                    at,
                    semantics(
                        Operation::Push,
                        "push",
                        vec![],
                        vec![Loc::Imm(Imm { value: 0, width: self.arch.stack_slot_bytes() as u32, address: None })],
                    ),
                ),
            );
        }
        let excess: i64 = spans
            .iter()
            .enumerate()
            .filter(|(_, (index, _))| *index >= described)
            .map(|(at, (_, from))| spans.get(at + 1).map_or(pushed, |(_, next)| *next) - from)
            .sum();
        // A struct result's address the callee pops is not the caller's to
        // remove.
        let pushed = pushed + pad;
        let hidden_popped = match (&instruction.opcode, self::entry(self.arch, convention, variadic)) {
            (Opcode::Call(info) | Opcode::Invoke(info), Some(one))
                if hidden_slot_popped_by_callee(one, variadic, info.argument_attrs.iter().map(Vec::as_slice)) =>
            {
                self.arch.stack_slot_bytes()
            }
            _ => 0,
        };
        let contract = match callee {
            Callee::Inline(..) if Intrinsic::named(&name) == Some(Intrinsic::Asm) => {
                self.abi.contract(&name, pops, pushed - hidden_popped).map_err(Unselected)?
            }
            // Arguments the code finds on the stack are popped after it.
            Callee::Inline(..) => {
                crate::abi::runtime::Contract { caller_cleanup: pushed, ..crate::abi::runtime::inline_code(&name) }
            }
            _ if extra > 0 => self.abi.contract(&name, false, excess).map_err(Unselected)?,
            _ => self.abi.contract(&name, pops, pushed - hidden_popped).map_err(Unselected)?,
        };
        // A convention that passes in registers states what a call destroys, by
        // the registers it used.
        let changed = placed.as_ref().map(|(entry, placement)| {
            // A float comes back in st(0): no general register holds it.
            let float = self.arch.float_stack() > 0 && matches!(self.types().get(instruction.ty), Type::Float(_));
            let result = (!self.types().is_void(instruction.ty) && !float)
                .then(|| self.size(instruction.ty))
                .transpose()?
                .map(i64::from);
            let names = entry.clobbers(&placement.used, result);
            // The selectors the description names no more than a contract does
            // (FS, GS) are as much the callee's to use.
            let unnamed =
                crate::backend::callregs::unnamed_selectors_clobbered(&contract, self.segments, &self.cpu.general);
            Ok::<_, Unselected>(
                names
                    .iter()
                    .filter(|name| !matches!(name.as_str(), "flags") && !name.starts_with("st"))
                    .map(|name| self.arch.register_named(name))
                    .map(|register| if register.is_gpr() { self.regs().root(register) } else { register })
                    .chain(unnamed)
                    .collect::<BTreeSet<RegId>>(),
            )
        });
        let changed = changed.transpose()?;
        // What its convention says it disturbs, which a caller that keeps those
        // for its own caller saves before it.
        let disturbs: BTreeSet<RegId> = changed.clone().unwrap_or_else(|| {
            let named =
                self::entry(self.arch, convention, variadic).map(|entry| entry.clobbers(&[], None)).unwrap_or_default();
            named
                .iter()
                .filter(|name| !matches!(name.as_str(), "flags") && !name.starts_with("st"))
                .map(|name| self.arch.register_named(name))
                .map(|register| if register.is_gpr() { self.regs().root(register) } else { register })
                .collect()
        });
        // Inline code changes what its block declares, which a function that
        // keeps those registers for its own caller saves before it.
        let disturbs: BTreeSet<RegId> = match &callee {
            Callee::Inline(..) => {
                disturbs.into_iter().chain(call_clobbers(&contract, self.segments, &self.cpu.general)).collect()
            }
            _ => disturbs,
        };
        // A callee that takes part clobbers what it wrote, and no more.
        let (changed, disturbs, known) = match &callee {
            Callee::Direct(name, _) => match self.callee_facts.written(name) {
                Some(written) => (Some(written.whole.clone()), written.whole.clone(), Some(written.high)),
                None => (changed, disturbs, None),
            },
            _ => (changed, disturbs, None),
        };
        let mut delivers = Vec::new();
        let mut result = None;
        let mut far_result = None;
        let mut float = None;
        if contract.flags_result {
            if let Some(value) = instruction.result {
                if !function
                    .users(value)
                    .iter()
                    .all(|one| matches!(function.instruction(one.user).opcode, Opcode::ICmp(_)))
                {
                    return refuse(format!("@{name}'s flags read other than by a comparison"));
                }
                self.flagged.insert(value);
            }
        } else if let Some(value) = instruction.result.filter(|_| {
            registers.results.len() == 1 && !matches!(self.types().get(instruction.ty), Type::Struct { .. })
        }) {
            // One register answers a scalar.
            let held = Held { value: self.value(value), width: self.width(instruction.ty)?, offset: 0 };
            delivers = vec![(held, registers.results[0])];
        } else if let Some(value) = instruction.result.filter(|_| !registers.results.is_empty()) {
            // Each field of the answer in the register the ABI names.
            let Type::Struct { fields, .. } = self.types().get(instruction.ty).clone() else {
                return refuse(format!("@{name} answers in registers but returns no aggregate"));
            };
            if fields.len() != registers.results.len() {
                return refuse(format!(
                    "@{name} answers {} registers for {} fields",
                    registers.results.len(),
                    fields.len()
                ));
            }
            let mut held = Vec::new();
            for (field, &register) in fields.into_iter().zip(&registers.results) {
                let one = self.fresh_held(self.width(field)?);
                delivers.push((one, register));
                held.push(one);
            }
            self.fields.insert(value, held);
        } else if let Some(value) = instruction.result.filter(|_| self.is_float(instruction.ty)) {
            float = Some(Held { value: self.value(value), width: FLOAT, offset: 0 });
        } else if let Some(value) = instruction.result.filter(|_| self.is_wide(instruction.ty)) {
            let (low, high) = (self.fresh_held(4), self.fresh_held(4));
            let [low_register, high_register] = results(self.arch, self::entry(self.arch, convention, variadic), 8)[..]
            else {
                return refuse(format!("@{name}'s wide result"));
            };
            delivers = vec![(low, self.regs().root(low_register)), (high, self.regs().root(high_register))];
            self.wides.insert(value, (low, high));
        } else if let Some(value) = instruction.result.filter(|_| self.is_far(instruction.ty)) {
            match results(self.arch, self::entry(self.arch, convention, variadic), 4)[..] {
                [low_register, high_register] => {
                    let (offset, selector) = (self.fresh_held(2), self.fresh_held(2));
                    delivers =
                        vec![(offset, self.regs().root(low_register)), (selector, self.regs().root(high_register))];
                    self.fars.insert(value, (Some(offset), selector));
                }
                // One register holds both: the offset low, the selector high,
                // taken apart after the call.
                [whole] => {
                    let dword = self.fresh_held(4);
                    delivers = vec![(dword, whole)];
                    far_result = Some((value, dword));
                }
                _ => return refuse(format!("@{name}'s far result")),
            }
        } else if let (Some(value), Type::Struct { fields, .. }) =
            (instruction.result, self.types().get(instruction.ty).clone())
        {
            // An aggregate of scalars the convention answers in registers, one
            // for each field.
            let size = self.size(instruction.ty)?;
            let named = results(self.arch, self::entry(self.arch, convention, variadic), size);
            if named.len() != fields.len() {
                return refuse(format!("@{name} answers {} registers for {} fields", named.len(), fields.len()));
            }
            let mut held = Vec::new();
            for (field, register) in fields.into_iter().zip(named) {
                let one = self.fresh_held(self.width(field)?);
                delivers.push((one, register));
                held.push(one);
            }
            self.fields.insert(value, held);
        } else if let Some(value) = instruction.result {
            let width = self.width(instruction.ty)?;
            let held = Held { value: self.value(value), width, offset: 0 };
            match results(self.arch, self::entry(self.arch, convention, variadic), width)[..] {
                // dx:ax, joined into the dword register the value lives in.
                // Delivered as dwords: `shrd` reads each whole register, and
                // neither upper word reaches the joined value.
                [low_register, high_register] => {
                    let (low, high) = (self.fresh_held(4), self.fresh_held(4));
                    delivers = vec![(low, self.regs().root(low_register)), (high, self.regs().root(high_register))];
                    result = Some((held, low, high));
                }
                ref registers => delivers = vec![(held, registers[0])],
            }
        }
        let (what, through) = match &callee {
            Callee::Direct(..) | Callee::Inline(..) => (semantics(Operation::Call, "call", vec![], vec![]), None),
            Callee::Indirect(target) => {
                let through = match target {
                    Loc::Held(held) => Some(held.value),
                    _ => None,
                };
                (
                    Semantics { indirect: true, ..semantics(Operation::Call, "call", vec![], vec![target.clone()]) },
                    through,
                )
            }
        };
        let whole: BTreeSet<RegId> = self
            .arch
            .callee_saved()
            .into_iter()
            .filter(|(full, pushed)| full == pushed)
            .map(|(full, _)| self.regs().root(full))
            .collect();
        let effects = crate::backend::reads::effects(&self.module.context, &self.callees, function, inst);
        out.push(Arc::new(Insn {
            call: Some(self.listed(effects, disturbs)),
            clobbers: changed.clone().unwrap_or_else(|| call_clobbers(&contract, self.segments, &self.cpu.general)),
            clobbers_high: match &placed {
                _ if known.is_some() => known.clone().unwrap_or_default(),
                // What the convention keeps only the pushed part of (a 16-bit
                // push of a 32-bit register) loses its upper half.
                Some((entry, _)) => self
                    .arch
                    .convention_callee_saved(entry)
                    .into_iter()
                    .filter(|(full, pushed)| self.regs().bytes(*pushed) < self.regs().bytes(*full))
                    .map(|(full, _)| full)
                    .collect(),
                None => call_clobbered_high_keeping(&contract, self.segments, &self.cpu.general, &whole),
            },
            defines: delivers.iter().map(|(held, _)| held.value).collect(),
            delivers,
            uses: requires.iter().map(|(held, _)| held.value).chain(through).collect(),
            requires,
            ..Insn::new(at, Some((at, at)), Some(what), vec![], vec![])
        }));
        // A float result is in st(0).
        if let Some(held) = float {
            out.push(insn(at, semantics(Operation::FloatLoad, "", vec![Loc::Held(held)], vec![])));
        }
        match callee {
            Callee::Direct(name, far) => {
                // What the callee takes back is what the caller does not.
                if pushed > contract.caller_cleanup {
                    self.pops.insert(at, pushed - contract.caller_cleanup);
                }
                self.calls.insert(at, name);
                if far {
                    self.far.insert(at);
                }
            }
            Callee::Inline(name, bytes) => {
                self.calls.insert(at, name);
                self.inline.insert(at, bytes);
            }
            Callee::Indirect(_) => {}
        }
        if contract.caller_cleanup > 0 {
            let sp = Loc::Reg(Reg { register: self.arch.stack_pointer(), width: self.address_bytes() });
            let count = Loc::Imm(Imm { value: contract.caller_cleanup, width: 2, address: None });
            out.push(insn(at, semantics(Operation::Binary, "add", vec![sp.clone()], vec![sp, count])));
        }
        if let Some((value, dword)) = far_result {
            let (offset, selector) = self.far_of(dword, at, out);
            self.fars.insert(value, (Some(offset), selector));
            self.far_dwords.insert(value, dword);
        }
        if let Some((into, low, high)) = result {
            let shifted = self.half();
            self.halves.insert(into.value);
            self.joins.insert(into.value, (Held { width: 2, ..low }, Held { width: 2, ..high }));
            let sixteen = Loc::Imm(Imm { value: 16, width: 1, address: None });
            out.push(insn(
                at,
                semantics(Operation::Binary, "shl", vec![Loc::Held(shifted)], vec![Loc::Held(low), sixteen.clone()]),
            ));
            out.push(insn(
                at,
                semantics(
                    Operation::Funnel,
                    "shrd",
                    vec![Loc::Held(into)],
                    vec![Loc::Held(shifted), Loc::Held(high), sixteen],
                ),
            ));
        }
        Ok(())
    }

    /// A `byval` argument: the bytes of `source`, an `aggregate`, made the next
    /// on the stack (the callee's own copy). The stack grows by their size,
    /// rounded to a slot, and they are copied in by `memcpy`'s lowering: its
    /// moves, or `rep movs`. The layout is what that many pushes made, so a
    /// callee compiled by another compiler reads the same bytes.
    fn pushed_bytes(
        &mut self,
        source: Operand,
        aggregate: TypeId,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<i64, Unselected> {
        let regs = self.regs();
        let bytes = i64::from(byval_bytes(self.module, &self.layout, self.arch, aggregate)?);
        let copy = self.layout.alloc_size(self.types(), aggregate) as i64;
        let from = self.pointer(source)?;
        let sp = Loc::Reg(Reg { register: self.arch.stack_pointer(), width: self.address_bytes() });
        let count = Loc::Imm(Imm { value: bytes, width: if bytes > 0x7FFF { 4 } else { 2 }, address: None });
        out.push(insn(at, semantics(Operation::Binary, "sub", vec![sp.clone()], vec![sp.clone(), count])));
        let base = self.fresh_held(self.address_bytes());
        out.push(insn(at, semantics(Operation::Move, "mov", vec![Loc::Held(base)], vec![sp])));
        let to =
            Pointer::Based { base, index: None, scale: 1, offset: 0, segment: Some(regs.stack_segment_register()) };
        self.copied(to, from, Some(copy), None, false, false, at, out)?;
        Ok(bytes)
    }

    /// Whether a constant memset of `length` bytes is stores rather than a
    /// fill: gcc's by-pieces rule (`default_use_by_pieces_infrastructure_p`,
    /// targhooks.cc:1983): the stores are as many as the dwords and the pieces
    /// of the tail, and are taken while they number under the CPU's ratio
    /// (`CLEAR_RATIO` for zero, `SET_RATIO` for any other byte; the size
    /// table's when tuned for size), else the CPU's stringop algorithm, `rep
    /// stos`. A CPU whose ratios the description does not state (gcc's
    /// algorithm for it is a loop or a call) keeps `MEMSET_STORES`.
    fn stored_by_pieces(
        &self,
        zero: bool,
        length: i64,
    ) -> bool {
        let stores = length / 4 + (length % 4).count_ones() as i64;
        let ratio = self.cpu.operations.pieces(self.cpu.size, zero);
        match ratio {
            0 => {
                stores <= MEMSET_STORES
                    && !(self.cpu.size
                        && crate::backend::memcpycall::stored_bytes(length) > crate::backend::memcpycall::FILL_BYTES)
            }
            ratio => stores < ratio,
        }
    }

    /// Whether a string operation names its segments: the target has selector
    /// registers.
    fn segmented(&self) -> bool {
        !self.segments.selectors.is_empty()
    }

    /// A memcpy, as LLVM's getMemcpy lowers one: a constant length in at
    /// most `MEMCPY_MOVES` pairs (`MEMCPY_MOVES_SIZE` tuned for size), each a
    /// load into a register and a store from it, widest first, where only the
    /// bytes it names are read; else `rep movsd` through es:di, the tail by
    /// `movsw` and `movsb`, as `memset` does its fill.
    ///
    /// DEVIATE I1 (AM-I1, priced): beyond the moves the pin's
    /// `EmitTargetCodeForMemcpy` (X86SelectionDAGInfo.cpp#L328-L421) returns
    /// the generic path, a `memcpy` libcall, for a size over
    /// `getMaxInlineSizeThreshold` (128) and for an alignment under 4; ours is
    /// `rep movsd` for both, the runtime having no `memcpy`. Price at -Os,
    /// 2026-10-23: corpus 5 `rep movsd` copies, none over 128 bytes (0 modules
    /// would change); tests/run/c and bench m16 16 copies, 5 over 128 bytes
    /// (scroll 3840, 3840, 4000; es_across_copy 200; mem_length_boundaries_m32
    /// 20000), m32 36 and 10 (those and huge_runs 65536 x2,
    /// mem_length_boundaries 32764 and 32768); `scroll` is a vsgcc row a
    /// libcall would move. Exit: a runtime `_memcpy` in each C target and a
    /// target "has memcpy" fact, then the libcall here, queued after the
    /// tuning phase. Progress: the libcall is `memcpycall.rs`, a MIR rewrite
    /// run where the target's `c.toml` names `libcalls = ["memcpy"]`; off
    /// until the m32 runtimes ship the routine (#3977).
    ///
    /// DEVIATE I2 (no number yet): under `minsize` (-Oz) the pin copies by
    /// `rep movsb` of the whole length (#L333-L335), saving the tail moves;
    /// ours is `rep movsd` and a tail, `cpu.size` not telling -Os from -Oz.
    /// Exit: a minsize flag from the driver options to the selector.
    fn memcpy(
        &mut self,
        arguments: &[Operand],
        backward: bool,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let &[destination, source, length, volatile] = arguments else {
            return refuse("a memcpy of other than four operands");
        };
        if self.is_huge(destination) || self.is_huge(source) {
            return self.huge_copy(destination, source, length, backward, at, out);
        }
        let volatile = self.constant(volatile, 1) != Some(0);
        let (to, from) = (self.pointer(destination)?, self.pointer(source)?);
        let constant = self.length(length);
        self.copied(to, from, constant, Some(length), volatile, backward, at, out)
    }

    /// `llvm.memmove` whose direction no pass proved, of a constant length that
    /// fits the inline limit: every chunk is loaded before any is stored, so
    /// the sides may overlap however they lie
    /// (`getMemmoveLoadsAndStores`,
    /// [SelectionDAG.cpp#L9687](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/SelectionDAG/SelectionDAG.cpp#L9687)).
    /// DEVIATE: past the limit LLVM calls `memmove`; here the call is refused,
    /// as before. The limit is `MEMCPY_MOVES` (x86's `MaxStoresPerMemmove` is
    /// 8, 4 when optimizing for size; the memcpy expansion does not tell
    /// them apart either).
    fn memmove_loads_then_stores(
        &mut self,
        arguments: &[Operand],
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let &[destination, source, length, volatile] = arguments else {
            return refuse("a memmove of other than four operands");
        };
        let refused = || refuse("a memmove whose direction no pass proved");
        if self.is_huge(destination) || self.is_huge(source) {
            return refused();
        }
        let Some(length) = self.length(length) else { return refused() };
        let most = if self.cpu.size { MEMCPY_MOVES_SIZE } else { MEMCPY_MOVES };
        if length / 4 + (length % 4).count_ones() as i64 > most {
            return refused();
        }
        let volatile = self.constant(volatile, 1) != Some(0);
        let (to, from) = (self.pointer(destination)?, self.pointer(source)?);
        let regs = self.regs();
        let mut chunks = Vec::new();
        let mut offset = 0;
        for width in [4, 2, 1] {
            while length - offset >= i64::from(width) {
                chunks.push((offset, width));
                offset += i64::from(width);
            }
        }
        let mut held = Vec::new();
        for &(offset, width) in &chunks {
            let value = self.fresh_held(width);
            let load = semantics(
                Operation::Move,
                "mov",
                vec![Loc::Held(value)],
                vec![Loc::Mem(Self::memory(regs, from.moved(offset), width))],
            );
            out.push(Arc::new(Insn { volatile, ..insn_of(at, load) }));
            held.push(value);
        }
        for (&(offset, width), value) in chunks.iter().zip(held) {
            let store = semantics(
                Operation::Move,
                "mov",
                vec![Loc::Mem(Self::memory(regs, to.moved(offset), width))],
                vec![Loc::Held(value)],
            );
            out.push(Arc::new(Insn { volatile, ..insn_of(at, store) }));
        }
        Ok(())
    }

    /// `memcpy`'s lowering, between pointers made by the caller: a constant
    /// `length` (or the operand that holds it).
    #[allow(clippy::too_many_arguments)]
    fn copied(
        &mut self,
        to: Pointer,
        from: Pointer,
        constant: Option<i64>,
        length: Option<Operand>,
        volatile: bool,
        backward: bool,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let regs = self.regs();
        let length = length.filter(|_| constant.is_none());
        let counted_operand = || length.expect("a length that is no constant is an operand");
        let most = if self.cpu.size { MEMCPY_MOVES_SIZE } else { MEMCPY_MOVES };
        if let Some(length) = constant
            && length / 4 + (length % 4).count_ones() as i64 <= most
        {
            let mut offset = 0;
            let mut chunks = Vec::new();
            for width in [4, 2, 1] {
                while length - offset >= i64::from(width) {
                    chunks.push((offset, width));
                    offset += i64::from(width);
                }
            }
            // Downward, so that no store lands on bytes yet to be read.
            if backward {
                chunks.reverse();
            }
            for (offset, width) in chunks {
                let held = self.fresh_held(width);
                let load = semantics(
                    Operation::Move,
                    "mov",
                    vec![Loc::Held(held)],
                    vec![Loc::Mem(Self::memory(regs, from.moved(offset), width))],
                );
                let store = semantics(
                    Operation::Move,
                    "mov",
                    vec![Loc::Mem(Self::memory(regs, to.moved(offset), width))],
                    vec![Loc::Held(held)],
                );
                out.push(Arc::new(Insn { volatile, ..insn_of(at, load) }));
                out.push(Arc::new(Insn { volatile, ..insn_of(at, store) }));
            }
            return Ok(());
        }
        let put =
            |what: Semantics, out: &mut Vec<Arc<Insn>>| out.push(Arc::new(Insn { volatile, ..insn_of(at, what) }));
        // Each side's cell address in a register, as `memset` takes its
        // destination's.
        let through = |this: &mut Self, pointer: Pointer, out: &mut Vec<Arc<Insn>>| match pointer {
            Pointer::Based { base, index: None, offset: 0, .. }
            | Pointer::Far { base: Some(base), index: None, offset: 0, .. } => base,
            _ => {
                let held = this.fresh_held(this.address_bytes());
                out.push(Arc::new(Insn { volatile, ..insn_of(at, this.address(pointer, held)) }));
                held
            }
        };
        // Downward, each side starts at its last byte: `std` steps the string
        // down.
        let counted = match (constant, backward) {
            (None, true) => {
                let length = counted_operand();
                let ty = self.function.operand_type(&self.module.context, length).expect("a typed length");
                Some(self.held(length, ty, at, out)?)
            }
            _ => None,
        };
        let top = |this: &mut Self, pointer: Pointer, out: &mut Vec<Arc<Insn>>| -> Held {
            match (constant, counted) {
                // A tail of no bytes starts at the last dword's own first byte:
                // no step to take.
                (Some(length), _) => {
                    through(this, pointer.moved(length - 1 - if length >= 4 && length % 4 == 0 { 3 } else { 0 }), out)
                }
                (None, Some(counted)) => {
                    let (start, end, last) = (
                        through(this, pointer, out),
                        this.fresh_held(this.address_bytes()),
                        this.fresh_held(this.address_bytes()),
                    );
                    let word = this.address_bytes();
                    let imm = |value: i64| Loc::Imm(Imm { value, width: word, address: None });
                    out.push(Arc::new(Insn {
                        volatile,
                        ..insn_of(
                            at,
                            semantics(
                                Operation::Binary,
                                "add",
                                vec![Loc::Held(end)],
                                vec![Loc::Held(start), Loc::Held(counted)],
                            ),
                        )
                    }));
                    out.push(Arc::new(Insn {
                        volatile,
                        ..insn_of(
                            at,
                            semantics(Operation::Binary, "sub", vec![Loc::Held(last)], vec![Loc::Held(end), imm(1)]),
                        )
                    }));
                    last
                }
                (None, None) => through(this, pointer, out),
            }
        };
        let (mut si, mut di) = if backward {
            (top(self, from, out), top(self, to, out))
        } else {
            (through(self, from, out), through(self, to, out))
        };
        // The source is read through its own segment, the destination's is es.
        let source_segment = match from {
            Pointer::Far { selector, .. } => Loc::Held(selector),
            Pointer::Frame { .. } | Pointer::Based { segment: Some(_), .. } => {
                Loc::Reg(Reg { register: regs.stack_segment_register(), width: 2 })
            }
            _ => Loc::Reg(Reg { register: regs.data(), width: 2 }),
        };
        // A near destination's selector is made just ahead of the first move,
        // so that it is live across nothing else.
        let mut destination_segment = match to {
            Pointer::Far { selector, .. } => Some(Loc::Held(selector)),
            _ => None,
        };
        // Each step: a string move (its cells moved, how many, none for one)
        // or, downward, the step from the last byte of the tail to the
        // last dword.
        let mut parts: Vec<(&str, Option<Loc>)> = Vec::new();
        let imm = |value: i64, width: u32| Loc::Imm(Imm { value, width, address: None });
        match (constant, backward) {
            (Some(length), false) => {
                match length / 4 {
                    0 => {}
                    1 => parts.push(("movsd", None)),
                    bulk => parts.push(("movsd", Some(imm(bulk, self.address_bytes())))),
                }
                let mut tail = length % 4;
                for (name, width) in [("movsw", 2), ("movsb", 1)] {
                    if tail >= width {
                        parts.push((name, None));
                        tail -= width;
                    }
                }
            }
            (Some(length), true) => {
                parts.extend((0..length % 4).map(|_| ("movsb", None)));
                // With no tail the start is already the last dword's first
                // byte.
                if length % 4 != 0 && length >= 4 {
                    parts.push(("back", None));
                }
                match length / 4 {
                    0 => {}
                    1 => parts.push(("movsd", None)),
                    bulk => parts.push(("movsd", Some(imm(bulk, self.address_bytes())))),
                }
            }
            (None, false) => {
                let length = counted_operand();
                let ty = self.function.operand_type(&self.module.context, length).expect("a typed length");
                let counted = self.held(length, ty, at, out)?;
                let (bulk, tail) = (self.fresh_held(self.address_bytes()), self.fresh_held(self.address_bytes()));
                put(
                    semantics(Operation::Binary, "shr", vec![Loc::Held(bulk)], vec![Loc::Held(counted), imm(2, 1)]),
                    out,
                );
                put(
                    semantics(
                        Operation::Binary,
                        "and",
                        vec![Loc::Held(tail)],
                        vec![Loc::Held(counted), imm(3, self.address_bytes())],
                    ),
                    out,
                );
                parts.extend([("movsd", Some(Loc::Held(bulk))), ("movsb", Some(Loc::Held(tail)))]);
            }
            (None, true) => {
                let counted = counted.expect("a counted backward move");
                let (bulk, tail) = (self.fresh_held(self.address_bytes()), self.fresh_held(self.address_bytes()));
                put(
                    semantics(Operation::Binary, "shr", vec![Loc::Held(bulk)], vec![Loc::Held(counted), imm(2, 1)]),
                    out,
                );
                put(
                    semantics(
                        Operation::Binary,
                        "and",
                        vec![Loc::Held(tail)],
                        vec![Loc::Held(counted), imm(3, self.address_bytes())],
                    ),
                    out,
                );
                parts.extend([("movsb", Some(Loc::Held(tail))), ("back", None), ("movsd", Some(Loc::Held(bulk)))]);
            }
        }
        if backward {
            put(semantics(Operation::Nothing, "std", vec![], vec![]), out);
        }
        for (name, count) in parts {
            if name == "back" {
                let (si_after, di_after) =
                    (self.fresh_held(self.address_bytes()), self.fresh_held(self.address_bytes()));
                put(
                    semantics(
                        Operation::Binary,
                        "sub",
                        vec![Loc::Held(si_after)],
                        vec![Loc::Held(si), imm(3, self.address_bytes())],
                    ),
                    out,
                );
                put(
                    semantics(
                        Operation::Binary,
                        "sub",
                        vec![Loc::Held(di_after)],
                        vec![Loc::Held(di), imm(3, self.address_bytes())],
                    ),
                    out,
                );
                (si, di) = (si_after, di_after);
                continue;
            }
            let (si_after, di_after) = (self.fresh_held(self.address_bytes()), self.fresh_held(self.address_bytes()));
            let counted = count.map(|count| match count {
                Loc::Held(held) => held,
                other => {
                    let held = self.fresh_held(self.address_bytes());
                    put(semantics(Operation::Move, "mov", vec![Loc::Held(held)], vec![other]), out);
                    held
                }
            });
            // The segments are operands of the form where the target has
            // selector registers.
            let segments: Vec<Loc> = if self.segmented() {
                let destination_segment =
                    destination_segment.get_or_insert_with(|| self.near_selector(to, volatile, at, out)).clone();
                vec![source_segment.clone(), destination_segment]
            } else {
                Vec::new()
            };
            let what = match counted {
                None => semantics(
                    Operation::Copy,
                    name,
                    vec![Loc::Mem(Mem::new(None, 0)), Loc::Held(si_after), Loc::Held(di_after)],
                    [vec![Loc::Held(si), Loc::Held(di)], segments].concat(),
                ),
                Some(counted) => {
                    let emptied = self.fresh_held(self.address_bytes());
                    semantics(
                        Operation::Copy,
                        name,
                        vec![Loc::Mem(Mem::new(None, 0)), Loc::Held(si_after), Loc::Held(di_after), Loc::Held(emptied)],
                        [vec![Loc::Held(counted), Loc::Held(si), Loc::Held(di)], segments].concat(),
                    )
                }
            };
            put(what, out);
            (si, di) = (si_after, di_after);
        }
        if backward {
            put(semantics(Operation::Nothing, "cld", vec![], vec![]), out);
        }
        Ok(())
    }

    /// A memset, as LLVM's getMemset lowers one: a constant byte over a
    /// constant length in at most `MEMSET_STORES` stores, widest first,
    /// where tuned for size only where they are no larger than the fill, or
    /// else `rep stos` through es:di, as the old route's `_fill` makes it:
    /// a constant byte's dwords first, then its tail's bytes. A far
    /// destination's selector is ES; a near one's segment is set in ES
    /// around the fill.
    fn memset(
        &mut self,
        arguments: &[Operand],
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let regs = self.regs();
        let &[destination, value, length, volatile] = arguments else {
            return refuse("a memset of other than four operands");
        };
        if self.is_huge(destination) {
            return self.huge_fill(destination, value, length, at, out);
        }
        let volatile = self.constant(volatile, 1) != Some(0);
        let byte = self.constant(value, 1);
        let pattern = |byte: i64, width: u32| (0..width).fold(0i64, |word, _| (word << 8) | (byte & 0xFF));
        let pointer = self.pointer(destination)?;
        let put =
            |what: Semantics, out: &mut Vec<Arc<Insn>>| out.push(Arc::new(Insn { volatile, ..insn_of(at, what) }));
        let imm = |value: i64, width: u32| Loc::Imm(Imm { value, width, address: None });
        let constant = byte.zip(self.length(length));
        if let Some((byte, length)) = constant
            && self.stored_by_pieces(byte == 0, length)
        {
            // Two or more dwords store one register, as LLVM keeps a
            // memset's value in one: a dword immediate is four more bytes
            // of each store in 16-bit code.
            let dwords = if length / 4 > 1 {
                let held = self.fresh_held(4);
                put(semantics(Operation::Move, "mov", vec![Loc::Held(held)], vec![imm(pattern(byte, 4), 4)]), out);
                Loc::Held(held)
            } else {
                imm(pattern(byte, 4), 4)
            };
            let mut offset = 0;
            for width in [4, 2, 1] {
                while length - offset >= i64::from(width) {
                    let cell = Self::memory(regs, pointer.moved(offset), width);
                    let value = if width == 4 { dwords.clone() } else { imm(pattern(byte, width), width) };
                    put(semantics(Operation::Move, "mov", vec![Loc::Mem(cell)], vec![value]), out);
                    offset += i64::from(width);
                }
            }
            return Ok(());
        }
        // Each part: the value stored, how many (none for one store), its
        // width.
        let mut parts: Vec<(Held, Option<Loc>, u32)> = Vec::new();
        match (byte, constant) {
            // Tuned for size, one `rep stosb`: no dword count, tail or
            // operand-size prefix.
            // Where the dwords fill is as short: zeros through a 32-bit
            // segment, `xor eax, eax` for `mov al, 0` and no operand-size
            // prefix on `stosd`, the count an immediate of the same width, no
            // tail.
            (Some(byte), _)
                if self.cpu.size
                    && !(byte == 0
                        && self.arch.object().bitness == 32
                        && constant.is_some_and(|(_, length)| length % 4 == 0)) =>
            {
                let count = match constant {
                    Some((_, length)) => imm(length, self.address_bytes()),
                    None => Loc::Held(self.held(
                        length,
                        self.function.operand_type(&self.module.context, length).expect("a typed length"),
                        at,
                        out,
                    )?),
                };
                let stored = self.fresh_held(1);
                put(semantics(Operation::Move, "mov", vec![Loc::Held(stored)], vec![imm(pattern(byte, 1), 1)]), out);
                parts.push((stored, Some(count), 1));
            }
            (Some(byte), Some((_, length))) => {
                let stored = self.fresh_held(4);
                put(semantics(Operation::Move, "mov", vec![Loc::Held(stored)], vec![imm(pattern(byte, 4), 4)]), out);
                parts.push((stored, Some(imm(length / 4, self.address_bytes())), 4));
                let mut tail = length % 4;
                for width in [2, 1] {
                    if tail >= width {
                        parts.push((stored, None, width as u32));
                        tail -= width;
                    }
                }
            }
            (Some(byte), None) => {
                let counted = self.held(
                    length,
                    self.function.operand_type(&self.module.context, length).expect("a typed length"),
                    at,
                    out,
                )?;
                let (bulk, tail, stored) =
                    (self.fresh_held(self.address_bytes()), self.fresh_held(self.address_bytes()), self.fresh_held(4));
                put(
                    semantics(Operation::Binary, "shr", vec![Loc::Held(bulk)], vec![Loc::Held(counted), imm(2, 1)]),
                    out,
                );
                put(
                    semantics(
                        Operation::Binary,
                        "and",
                        vec![Loc::Held(tail)],
                        vec![Loc::Held(counted), imm(3, self.address_bytes())],
                    ),
                    out,
                );
                put(semantics(Operation::Move, "mov", vec![Loc::Held(stored)], vec![imm(pattern(byte, 4), 4)]), out);
                parts.extend([(stored, Some(Loc::Held(bulk)), 4), (stored, Some(Loc::Held(tail)), 1)]);
            }
            (None, _) => {
                let ty = self.function.operand_type(&self.module.context, value).expect("a typed byte");
                let stored = self.held(value, ty, at, out)?;
                let counted = self.held(
                    length,
                    self.function.operand_type(&self.module.context, length).expect("a typed length"),
                    at,
                    out,
                )?;
                parts.push((stored, Some(Loc::Held(counted)), 1));
            }
        }
        self.string_fill(pointer, parts, volatile, at, out);
        Ok(())
    }

    /// A pattern fill: a word or dword in as many cells as its count says, in
    /// at most `MEMSET_STORES` stores, else one `rep stosw` or `stosd`.
    fn memset_pattern(
        &mut self,
        arguments: &[Operand],
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let regs = self.regs();
        let &[destination, value, count, volatile] = arguments else {
            return refuse("a pattern fill of other than four operands");
        };
        if self.is_huge(destination) {
            return self.huge_fill(destination, value, count, at, out);
        }
        let volatile = self.constant(volatile, 1) != Some(0);
        let ty = self.function.operand_type(&self.module.context, value).expect("a typed cell");
        let width = match self.module.context.types.int_bits(ty) {
            Some(width @ (16 | 32)) => width / 8,
            _ => return refuse("a pattern fill of a cell other than a word or dword"),
        };
        let pointer = self.pointer(destination)?;
        let stored = self.held(value, ty, at, out)?;
        let counted = self.function.operand_type(&self.module.context, count).expect("a typed count");
        if self.module.context.types.int_bits(counted).is_some_and(|bits| bits > self.address_bytes() * 8) {
            return refuse("a pattern fill counted past an address");
        }
        if let Some(count) = self.length(count).filter(|&count| count <= MEMSET_STORES) {
            for cell in 0..count {
                let memory = Self::memory(regs, pointer.moved(cell * i64::from(width)), width);
                out.push(Arc::new(Insn {
                    volatile,
                    ..insn_of(at, semantics(Operation::Move, "mov", vec![Loc::Mem(memory)], vec![Loc::Held(stored)]))
                }));
            }
            return Ok(());
        }
        let count = match self.length(count) {
            Some(count) => Loc::Imm(Imm { value: count, width: 2, address: None }),
            None => Loc::Held(self.held(count, counted, at, out)?),
        };
        self.string_fill(pointer, vec![(stored, Some(count), width)], volatile, at, out);
        Ok(())
    }

    /// `parts` of a fill, each a `rep stos` of its width through `pointer`'s
    /// cell in es:di; a near destination's segment is set in ES around them.
    fn string_fill(
        &mut self,
        pointer: Pointer,
        parts: Vec<(Held, Option<Loc>, u32)>,
        volatile: bool,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) {
        let put =
            |what: Semantics, out: &mut Vec<Arc<Insn>>| out.push(Arc::new(Insn { volatile, ..insn_of(at, what) }));
        let mut through = match pointer {
            Pointer::Based { base, index: None, offset: 0, .. }
            | Pointer::Far { base: Some(base), index: None, offset: 0, .. } => base,
            _ => {
                let through = self.fresh_held(self.address_bytes());
                put(self.address(pointer, through), out);
                through
            }
        };
        // A near selector is made just ahead of the first store, live across
        // nothing else.
        let mut segment = match pointer {
            Pointer::Far { selector, .. } => Some(Loc::Held(selector)),
            _ => None,
        };
        for (stored, count, width) in parts {
            let name = match width {
                1 => "stosb",
                2 => "stosw",
                _ => "stosd",
            };
            let stepped = self.fresh_held(self.address_bytes());
            let count = count.map(|count| match count {
                Loc::Held(held) => held,
                other => {
                    let held = self.fresh_held(self.address_bytes());
                    put(semantics(Operation::Move, "mov", vec![Loc::Held(held)], vec![other]), out);
                    held
                }
            });
            let segment: Vec<Loc> = if self.segmented() {
                vec![segment.get_or_insert_with(|| self.near_selector(pointer, volatile, at, out)).clone()]
            } else {
                Vec::new()
            };
            let what = match count {
                // One store needs neither a count nor REP.
                None => semantics(
                    Operation::Fill,
                    name,
                    vec![Loc::Mem(Mem::new(None, 0)), Loc::Held(stepped)],
                    [vec![Loc::Held(stored), Loc::Held(through)], segment].concat(),
                ),
                Some(count) => {
                    let emptied = self.fresh_held(self.address_bytes());
                    semantics(
                        Operation::Fill,
                        name,
                        vec![Loc::Mem(Mem::new(None, 0)), Loc::Held(stepped), Loc::Held(emptied)],
                        [vec![Loc::Held(stored), Loc::Held(count), Loc::Held(through)], segment].concat(),
                    )
                }
            };
            put(what, out);
            through = stepped;
        }
    }

    /// The selector a near pointer's string op addresses through: its
    /// segment register's value, held like a far pointer's so that the
    /// allocator places it in ES, hoists it and saves ES only where it is live.
    fn near_selector(
        &mut self,
        pointer: Pointer,
        volatile: bool,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Loc {
        let regs = self.regs();
        // The stack's segment need not be DGROUP; DGROUP is a constant, made
        // again wherever read.
        let from = if matches!(
            pointer,
            Pointer::Frame { .. } | Pointer::Based { segment: Some(_), .. }
        ) {
            Loc::Reg(Reg { register: regs.stack_segment_register(), width: 2 })
        } else {
            let (space, index) = crate::hir::symbols::DGROUP;
            Loc::Imm(Imm { value: 0, width: 2, address: Some(Addr { index, ..Addr::new(space, 0) }) })
        };
        let selector = self.fresh_held(self.address_bytes());
        out.push(Arc::new(Insn {
            volatile,
            ..insn_of(at, semantics(Operation::Move, "mov", vec![Loc::Held(selector)], vec![from]))
        }));
        Loc::Held(selector)
    }

    /// `cmp` of a comparison's operands, a constant second; the predicate
    /// that holds of them as ordered.
    fn compare(
        &mut self,
        inst: InstId,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<Test, Unselected> {
        let inverted = std::mem::take(&mut self.inverted);
        let instruction = self.function.instruction(inst);
        if instruction.opcode == Opcode::Cast(CastOp::Trunc) {
            let operand = instruction.operands[0];
            let ty = self.function.operand_type(&self.module.context, operand).expect("a typed operand");
            let held = self.held(operand, ty, at, out)?;
            let low = Loc::Held(Held { width: 1, ..held });
            let one = Loc::Imm(Imm { value: 1, width: 1, address: None });
            out.push(insn(at, semantics(Operation::Compare, "test", vec![], vec![low, one])));
            return Ok(Test::One(if inverted { "je" } else { "jne" }));
        }
        if let Opcode::FCmp(predicate) = instruction.opcode {
            return self.float_compare(if inverted { predicate.inverse() } else { predicate }, inst, at, out);
        }
        let Opcode::ICmp(mut predicate) = instruction.opcode else { unreachable!("a comparison") };
        if inverted {
            predicate = predicate.inverse();
        }
        let (mut a, mut b) = (instruction.operands[0], instruction.operands[1]);
        let ty = self.function.operand_type(&self.module.context, a).expect("a typed operand");
        if matches!(a, Operand::Constant(_)) {
            std::mem::swap(&mut a, &mut b);
            predicate = swapped(predicate);
        }
        // An i1 is a byte of 0 or 1 but true is -1 signed: the order reverses.
        if self.types().int_bits(ty) == Some(1) {
            predicate = unsigned_of_i1(predicate);
        }
        // A call's flags are its result compared with zero.
        if let Operand::Value(value) = a
            && self.flagged.contains(&value)
        {
            let against_zero = self.constant(b, 2).and_then(|constant| against_zero(predicate, constant));
            let Some(predicate) = against_zero.filter(|_| self.flags_reach(value, inst)) else {
                return refuse("a call's flags read apart from its compare with zero");
            };
            // The flags are a REPE CMPSB's, which BC reads with JA and JB: the
            // signed order of the sign stands for the unsigned one.
            return Ok(Test::One(condition_code(match predicate {
                IntPredicate::Slt => IntPredicate::Ult,
                IntPredicate::Sle => IntPredicate::Ule,
                IntPredicate::Sgt => IntPredicate::Ugt,
                IntPredicate::Sge => IntPredicate::Uge,
                other => other,
            })));
        }
        if let Operand::Value(value) = a
            && let ValueDef::Instruction(and) = self.function.value(value).def
            && self.covered.contains_key(&and)
        {
            let mut operands = self.function.instruction(and).operands.clone();
            // The mask is the instruction's immediate: `test r, 1`, not a
            // register made to hold it.
            if matches!(operands[0], Operand::Constant(_)) {
                operands.swap(0, 1);
            }
            let x = Loc::Held(self.held(operands[0], ty, at, out)?);
            let y = if matches!(operands[1], Operand::Constant(_)) {
                self.source(operands[1], ty, at, out)?
            } else {
                Loc::Held(self.held(operands[1], ty, at, out)?)
            };
            out.push(insn(at, semantics(Operation::Compare, "test", vec![], vec![x, y])));
            return Ok(Test::One(condition_code(predicate)));
        }
        if self.is_wide(ty) {
            return self.wide_compare(predicate, a, b, at, out);
        }
        if self.is_far(ty) {
            return self.far_compare(predicate, a, b, at, out);
        }
        if matches!(predicate, IntPredicate::Eq | IntPredicate::Ne)
            && let Some(test) = self.compared_by_words(predicate, a, b, at, out)
        {
            return Ok(test);
        }
        let a = Loc::Held(self.held(a, ty, at, out)?);
        let b = self.source(b, ty, at, out)?;
        out.push(insn(at, semantics(Operation::Compare, "cmp", vec![], vec![a, b])));
        Ok(Test::One(condition_code(predicate)))
    }

    /// Far pointers compared: equal when offset and selector are; ordered by
    /// offset alone, which is a far pointer's index (`p1:32:16:16:16`).
    fn far_compare(
        &mut self,
        predicate: IntPredicate,
        a: Operand,
        b: Operand,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<Test, Unselected> {
        // Carried pointers are canonical within an object, so an order is the
        // selector's, then the offset's: the dword's, as one subtraction.
        if self.carries(self.function.operand_type(&self.module.context, a).expect("a typed operand"))
            && !matches!(predicate, IntPredicate::Eq | IntPredicate::Ne)
        {
            let predicate = match predicate {
                IntPredicate::Sgt | IntPredicate::Sle | IntPredicate::Ugt | IntPredicate::Ule => {
                    return self.far_compare(swapped(predicate), b, a, at, out);
                }
                predicate => predicate,
            };
            let ((a_offset, a_selector), (b_offset, b_selector)) = (self.far(a, at, out)?, self.far(b, at, out)?);
            for (name, sources) in [("sub", [a_offset, b_offset]), ("sbb", [a_selector, b_selector])] {
                let into = self.fresh_held(2);
                out.push(insn(
                    at,
                    semantics(Operation::Binary, name, vec![Loc::Held(into)], sources.map(Loc::Held).to_vec()),
                ));
            }
            return Ok(Test::One(condition_code(predicate)));
        }
        let (a_offset, a_selector) = self.far(a, at, out)?;
        if !matches!(predicate, IntPredicate::Eq | IntPredicate::Ne) {
            let (b_offset, _) = self.far(b, at, out)?;
            out.push(insn(
                at,
                semantics(Operation::Compare, "cmp", vec![], vec![Loc::Held(a_offset), Loc::Held(b_offset)]),
            ));
            return Ok(Test::One(condition_code(predicate)));
        }
        let word = |value: i64| Loc::Imm(Imm { value, width: 2, address: None });
        let second = match self.constant(b, 4) {
            Some(bits) => dword_halves(bits).map(word),
            None => {
                let (offset, selector) = self.far(b, at, out)?;
                [Loc::Held(offset), Loc::Held(selector)]
            }
        };
        Ok(self.words_equal([Loc::Held(a_offset), Loc::Held(a_selector)], second, predicate, at, out))
    }

    /// Two word pairs compared for equality: or-ed against zero, else each
    /// pair xor-ed and the two or-ed.
    fn words_equal(
        &mut self,
        a: [Loc; 2],
        b: [Loc; 2],
        predicate: IntPredicate,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Test {
        let mut word_op = |selector: &mut Self, name: &str, sources: Vec<Loc>| {
            let into = selector.fresh_held(2);
            let operation = if name == "mov" { Operation::Move } else { Operation::Binary };
            out.push(insn(at, semantics(operation, name, vec![Loc::Held(into)], sources)));
            Loc::Held(into)
        };
        let low = word_op(self, "mov", vec![a[0].clone()]);
        if b.iter().all(|one| matches!(one, Loc::Imm(Imm { value: 0, .. }))) {
            word_op(self, "or", vec![low, a[1].clone()]);
        } else {
            // A half the constant leaves zero is the word itself: xor with zero
            // changes nothing.
            let zero = |one: &Loc| matches!(one, Loc::Imm(Imm { value: 0, .. }));
            let low = if zero(&b[0]) { low } else { word_op(self, "xor", vec![low, b[0].clone()]) };
            let high = if zero(&b[1]) {
                a[1].clone()
            } else {
                let high = word_op(self, "mov", vec![a[1].clone()]);
                word_op(self, "xor", vec![high, b[1].clone()])
            };
            word_op(self, "or", vec![low, high]);
        }
        Test::One(condition_code(predicate))
    }

    /// Equality of a dword joined from two words, against a constant or
    /// another such dword, as its words: or-ed against zero, else each
    /// pair xor-ed and the two or-ed. Joining it costs more than the compare.
    fn compared_by_words(
        &mut self,
        predicate: IntPredicate,
        a: Operand,
        b: Operand,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Option<Test> {
        let words = |selector: &mut Self, operand: Operand| match operand {
            Operand::Value(value) => {
                let held = selector.value(value);
                selector.joins.get(&held).map(|&(low, high)| [Loc::Held(low), Loc::Held(high)])
            }
            _ => None,
        };
        let a = words(self, a)?;
        let word = |value: i64| Loc::Imm(Imm { value, width: 2, address: None });
        let b = match self.constant(b, 4) {
            Some(bits) => dword_halves(bits).map(word),
            None => words(self, b)?,
        };
        Some(self.words_equal(a, b, predicate, at, out))
    }

    /// Whether the flags `value`'s call leaves are still those the compare
    /// `inst` reads: it follows the call, and the branch reading it follows it.
    fn flags_reach(
        &self,
        value: ValueId,
        inst: InstId,
    ) -> bool {
        let function = self.function;
        let ValueDef::Instruction(call) = function.value(value).def else { return false };
        let Some(block) = function.parent(call) else { return false };
        function.next_in_block(call) == Some(inst)
            && (!self.fused.contains(&inst) || function.next_in_block(inst) == function.terminator(block))
    }

    /// An exchange `llrm_mir::atomic::lowered` left: `atomicrmw xchg`, or a
    /// `seq_cst` store, as `xchg` with the cell. The machine locks it without
    /// asking, so every ordering is met.
    fn atomic_exchange(
        &mut self,
        inst: InstId,
        info: llrm_mir::opcode::AtomicInfo,
        arguments: &[Operand],
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        use llrm_mir::opcode::{AtomicKind, RmwOp};
        let function = self.function;
        let (pointer, value) = match info.kind {
            AtomicKind::Rmw(RmwOp::Xchg) => (arguments[0], arguments[1]),
            AtomicKind::Store => (arguments[1], arguments[0]),
            _ => return refuse(format!("an atomic {:?}", info.kind)),
        };
        let ty = function.operand_type(&self.module.context, value).expect("a typed value");
        let width = self.width(ty)?;
        let regs = self.regs();
        let cell = match self.pointer(pointer)? {
            Pointer::Far { .. } => return refuse("an atomic access through a far pointer"),
            pointer => Self::memory(regs, pointer, width),
        };
        let from = self.held(value, ty, at, out)?;
        // The old value lands where the new one was read: the instruction is
        // tied, as an `add` is.
        let old = match function.instruction(inst).result {
            Some(result) => Held { value: self.value(result), width, offset: 0 },
            None => Held { value: self.fresh(), width, offset: 0 },
        };
        let what = semantics(
            Operation::Exchange,
            "xchg",
            vec![Loc::Held(old), Loc::Mem(cell.clone())],
            vec![Loc::Held(from), Loc::Mem(cell)],
        );
        let mut one = insn_of(at, what);
        one.volatile = true;
        out.push(Arc::new(one));
        Ok(())
    }

    /// A port read or written: `in` or `out`, a port below 256 immediate,
    /// any other in a register, as the machine's constraints pin them.
    fn port(
        &mut self,
        reading: bool,
        inst: InstId,
        arguments: &[Operand],
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<(), Unselected> {
        let function = self.function;
        let type_of = |operand| function.operand_type(&self.module.context, operand).expect("a typed argument");
        let port = match self.constant(arguments[0], 2) {
            Some(port) if (0..256).contains(&port) => Loc::Imm(Imm { value: port, width: 1, address: None }),
            _ => Loc::Held(self.held(arguments[0], type_of(arguments[0]), at, out)?),
        };
        let what = if reading {
            let instruction = function.instruction(inst);
            let result = Held {
                value: self.value(instruction.result.expect("a port's value")),
                width: self.width(instruction.ty)?,
                offset: 0,
            };
            semantics(Operation::Barrier, "in", vec![Loc::Held(result)], vec![port])
        } else {
            let value = self.held(arguments[1], type_of(arguments[1]), at, out)?;
            semantics(Operation::Barrier, "out", vec![], vec![port, Loc::Held(value)])
        };
        out.push(insn(at, what));
        Ok(())
    }

    /// `fcom` of a float comparison's operands, in the order its row in
    /// `FLOAT_CONDITIONS` compares them; the conditions that answer it.
    fn float_compare(
        &mut self,
        predicate: FloatPredicate,
        inst: InstId,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<Test, Unselected> {
        let regs = self.regs();
        let instruction = self.function.instruction(inst);
        let Some((swapped, test)) = float_conditions(predicate) else { return refuse(format!("fcmp {predicate:?}")) };
        let (a, b) = if swapped {
            (instruction.operands[1], instruction.operands[0])
        } else {
            (instruction.operands[0], instruction.operands[1])
        };
        let b = match self.cell(b) {
            Some(load) => {
                let loaded = self.function.instruction(load);
                Loc::Mem(Self::memory(regs, self.pointer(loaded.operands[0])?, self.size(loaded.ty)?))
            }
            None => Loc::Held(self.float(b, at, out)?),
        };
        let a = self.float(a, at, out)?;
        out.push(insn(at, semantics(Operation::Compare, "fcom", vec![], vec![Loc::Held(a), b])));
        Ok(test)
    }

    /// A float operand, in an x87 register.
    fn float(
        &mut self,
        operand: Operand,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Result<Held, Unselected> {
        let id = match operand {
            Operand::Value(value) => {
                let bytes = self.size(self.type_of(operand))?;
                return Ok(Held { value: self.value(value), width: self.arch.float_width(bytes), offset: 0 });
            }
            Operand::Constant(id) => id,
            Operand::Block(_) => unreachable!("a float is no block"),
        };
        // As LLVM's x87 lowering: +0 and +1 are `fldz` and `fld1`, and any
        // other constant loads from the pool.
        // Poison is any value: +0.0.
        let bits = match self.module.context.get(id).kind {
            ConstantKind::Float(bits) => bits,
            // An extended value no double holds is a 10-byte pool entry.
            ConstantKind::Float80(bits) => {
                let held = self.fresh_held(FLOAT);
                let cell = self.pool.cell(llrm_mir::types::x87_image(bits).to_vec());
                out.push(insn(at, semantics(Operation::FloatLoad, "fld", vec![Loc::Held(held)], vec![Loc::Mem(cell)])));
                return Ok(held);
            }
            ConstantKind::Poison | ConstantKind::Undef => 0,
            _ => return refuse("a float constant of no bits"),
        };
        let size = self.size(self.module.context.get(id).ty)?;
        let held = self.fresh_held(FLOAT);
        let value = if size == 4 { f64::from(f32::from_bits(bits as u32)) } else { f64::from_bits(bits) };
        // Tuned for size, -0.0 and -1.0 are the constant and an `fchs`
        // (4 bytes) where a pool load is 6; not otherwise, where `fchs` takes
        // more clocks.
        let x87 = crate::backend::constpool::x87_constant(value).filter(|(_, negated)| !negated || self.cpu.size);
        let Some((name, negated)) = x87 else {
            let cell = self.pool.cell(constpool::narrowest(value));
            out.push(insn(at, semantics(Operation::FloatLoad, "fld", vec![Loc::Held(held)], vec![Loc::Mem(cell)])));
            return Ok(held);
        };
        let loaded = if negated { self.fresh_held(FLOAT) } else { held };
        out.push(insn(at, semantics(Operation::FloatLoad, name, vec![Loc::Held(loaded)], vec![])));
        if negated {
            out.push(insn(
                at,
                semantics(Operation::FloatUnary, "fchs", vec![Loc::Held(held)], vec![Loc::Held(loaded)]),
            ));
        }
        Ok(held)
    }

    /// A fresh frame cell of `size` bytes, as a DAG's stack temporary.
    fn temporary(
        &mut self,
        size: i64,
    ) -> Pointer {
        self.scratch += size + size % 2;
        self.depth = self.depth.max(self.allocas + self.scratch);
        self.extents.push((-(self.allocas + self.scratch), size + size % 2));
        Pointer::Frame { disp: -(self.allocas + self.scratch), index: None, scale: 1, home: None }
    }

    /// A float's `size` bytes stored to a stack temporary, where a push or
    /// an integer load reads them: `fstp`, or `fistp` as an integer.
    fn float_stored(
        &mut self,
        held: Held,
        name: &str,
        size: u32,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) -> Pointer {
        let regs = self.regs();
        let cell = self.temporary(i64::from(size));
        out.push(insn(
            at,
            semantics(
                Operation::FloatStore,
                name,
                vec![Loc::Mem(Self::memory(regs, cell, size))],
                vec![Loc::Held(held)],
            ),
        ));
        cell
    }

    /// A float loaded from `size` bytes at `pointer`: `fld`, or `fild` of an
    /// integer.
    fn float_loaded(
        &mut self,
        into: Held,
        name: &str,
        pointer: Pointer,
        size: u32,
        volatile: bool,
        at: i64,
        out: &mut Vec<Arc<Insn>>,
    ) {
        let regs = self.regs();
        let what = semantics(
            Operation::FloatLoad,
            name,
            vec![Loc::Held(into)],
            vec![Loc::Mem(Self::memory(regs, pointer, size))],
        );
        out.push(Arc::new(Insn { volatile, ..insn_of(at, what) }));
    }

    fn fused_compare(
        &self,
        condition: ValueId,
    ) -> Option<InstId> {
        match self.function.value(condition).def {
            ValueDef::Instruction(inst) if self.fused.contains(&inst) => Some(inst),
            _ => None,
        }
    }
}

impl Pointer {
    fn moved(
        self,
        by: i64,
    ) -> Pointer {
        match self {
            Pointer::Frame { disp, index, scale, home } => Pointer::Frame { disp: disp + by, index, scale, home },
            Pointer::Based { base, index, scale, offset, segment } => {
                Pointer::Based { base, index, scale, offset: offset + by, segment }
            }
            Pointer::Global { space, index, offset, base, scale, plus } => {
                Pointer::Global { space, index, offset: offset + by, base, scale, plus }
            }
            Pointer::Far { selector, base, index, scale, offset } => {
                Pointer::Far { selector, base, index, scale, offset: offset + by }
            }
            Pointer::Absolute { offset, bytes } => Pointer::Absolute { offset: offset + by, bytes },
        }
    }
}

fn frame(
    disp: i64,
    width: u32,
) -> Mem {
    Mem { through: RegId::BP, disp_width: 2, ..Mem::new(Some(Addr::new(Space::Frame, disp)), width) }
}

pub fn semantics(
    op: Operation,
    name: &str,
    dests: Vec<Loc>,
    sources: Vec<Loc>,
) -> Semantics {
    Semantics { name: Some(name.into()), dests, sources, ..Semantics::new(op) }
}

fn jump(target: i64) -> Semantics {
    Semantics { target: Some(target), ..semantics(Operation::Jump, "jmp", vec![], vec![]) }
}

fn insn_of(
    at: i64,
    what: Semantics,
) -> Insn {
    let (defines, uses) = (_written(&what.dests), _read(&what));
    Insn::new(at, Some((at, at)), Some(what), defines, uses)
}

pub fn insn(
    at: i64,
    what: Semantics,
) -> Arc<Insn> {
    Arc::new(insn_of(at, what))
}

/// The probabilities of the blocks of `merge`, started in `cur`, which goes to
/// `targets` (taken, otherwise) with `probs`: FindMergedConditions'
/// ([SelectionDAGBuilder.cpp#L2661](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/CodeGen/SelectionDAG/SelectionDAGBuilder.cpp#L2661))
/// split. `X | Y` gives its first branch A/2 and A/2+B and normalises the same
/// pair for the second; `X & Y` gives A+B/2 and B/2 and normalises (A, B/2).
/// What the blocks leave by is added to `out` by edge.
fn merged_odds(
    merge: &Merge,
    cur: i64,
    [taken, otherwise]: [i64; 2],
    [on_taken, on_otherwise]: [f64; 2],
    chain: &mut impl Iterator<Item = i64>,
    out: &mut IndexMap<(i64, i64), f64>,
) {
    let normal = |a: f64, b: f64| if a + b > 0.0 { (a / (a + b), b / (a + b)) } else { (0.5, 0.5) };
    match merge {
        Merge::Leaf(_) => {
            *out.entry((cur, taken)).or_insert(0.0) += on_taken;
            *out.entry((cur, otherwise)).or_insert(0.0) += on_otherwise;
        }
        Merge::Node { conjunction, left, right, .. } => {
            let next = chain.next().expect("a block for each node");
            if *conjunction {
                let first = [on_taken + on_otherwise / 2.0, on_otherwise / 2.0];
                let (a, b) = normal(on_taken, on_otherwise / 2.0);
                merged_odds(left, cur, [next, otherwise], first, chain, out);
                merged_odds(right, next, [taken, otherwise], [a, b], chain, out);
            } else {
                let first = [on_taken / 2.0, on_taken / 2.0 + on_otherwise];
                let (a, b) = normal(on_taken / 2.0, on_otherwise);
                merged_odds(left, cur, [taken, next], first, chain, out);
                merged_odds(right, next, [taken, otherwise], [a, b], chain, out);
            }
        }
    }
}

/// The predicate of a compare of the flags of `x` against zero that tests
/// `x predicate constant`: the rewrites of X86's `TranslateX86CC`
/// ([X86ISelLowering.cpp:3261](https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/lib/Target/X86/X86ISelLowering.cpp#L3261))
/// for the constants InstCombine's canonical form uses: `x > -1` is `x >= 0`
/// (jump on no sign), `x < 1` is `x <= 0`; `x < 0` and `x >= 0` already read
/// the sign.
fn against_zero(
    predicate: IntPredicate,
    constant: i64,
) -> Option<IntPredicate> {
    match (predicate, constant) {
        (_, 0) => Some(predicate),
        (IntPredicate::Sgt, -1) => Some(IntPredicate::Sge),
        (IntPredicate::Slt, 1) => Some(IntPredicate::Sle),
        _ => None,
    }
}

fn condition_code(predicate: IntPredicate) -> &'static str {
    match predicate {
        IntPredicate::Eq => "je",
        IntPredicate::Ne => "jne",
        IntPredicate::Slt => "jl",
        IntPredicate::Sle => "jle",
        IntPredicate::Sgt => "jg",
        IntPredicate::Sge => "jge",
        IntPredicate::Ult => "jb",
        IntPredicate::Ule => "jbe",
        IntPredicate::Ugt => "ja",
        IntPredicate::Uge => "jae",
    }
}

/// `predicate` on an i1's byte (0 or 1): a signed order is the unsigned order
/// reversed, true being -1.
fn unsigned_of_i1(predicate: IntPredicate) -> IntPredicate {
    use IntPredicate::*;
    match predicate {
        Slt => Ugt,
        Sle => Uge,
        Sgt => Ult,
        Sge => Ule,
        other => other,
    }
}

/// The predicate that holds of `b, a` when `predicate` holds of `a, b`.
fn swapped(predicate: IntPredicate) -> IntPredicate {
    use IntPredicate::*;
    match predicate {
        Eq | Ne => predicate,
        Slt => Sgt,
        Sle => Sge,
        Sgt => Slt,
        Sge => Sle,
        Ult => Ugt,
        Ule => Uge,
        Ugt => Ult,
        Uge => Ule,
    }
}

/// The notes of a value an instruction of the block defines, by the index of
/// the instruction they stand before: the one after the definer, if the
/// definer is not the last. `before` is each note's place (`at`).
fn after_definers(
    insns: &[Arc<Insn>],
    before: &IndexMap<i64, Vec<u32>>,
    notes: &[DebugNote],
) -> IndexMap<usize, Vec<u32>> {
    let mut stands: IndexMap<usize, Vec<u32>> = IndexMap::default();
    let (Some(first), Some(last)) = (insns.first(), insns.last()) else { return stands };
    for (&at, ids) in before {
        if at < first.at || at > last.at {
            continue;
        }
        for &id in ids {
            let (NoteValue::Value(value) | NoteValue::Offset(value, _)) = notes[id as usize].value else { continue };
            let definer = insns.iter().position(|one| one.at < at && one.defines.contains(&value));
            if let Some(next) = definer.map(|index| index + 1).filter(|&next| next < insns.len()) {
                stands.entry(next).or_default().push(id);
            }
        }
    }
    stands
}

#[cfg(test)]
mod anchoring_tests {
    use super::*;
    use crate::model::ir::{Operation, Semantics};

    /// The record of `l` (gdb.c, x86 -O2) stood before the `shl`'s place, and
    /// the note went before whatever was selected from the instruction after
    /// it: past the `add v4, v4` that overwrites `l`, so `l` was listed from
    /// the wrong instruction (ours 7..11 against the pin's 5..7). It stands
    /// right after the instruction that defines it.
    #[test]
    fn test_a_note_of_a_defined_value_stands_after_its_definer() {
        let insn = |at: i64, defines: Vec<u32>| {
            Arc::new(Insn::new(at, None, Some(Semantics::new(Operation::Move)), defines, Vec::new()))
        };
        let insns = vec![insn(1, vec![2]), insn(2, vec![4]), insn(3, vec![5]), insn(4, vec![6])];
        let notes = vec![DebugNote { variable: 9, piece: None, value: NoteValue::Value(4) }];
        // the record's place is the fourth instruction's: past the one that
        // doubles `l`
        let before: IndexMap<i64, Vec<u32>> = [(4, vec![0])].into_iter().collect();
        let stands = after_definers(&insns, &before, &notes);
        assert_eq!(stands.get(&2), Some(&vec![0]), "{stands:?}");
    }
}

#[cfg(test)]
mod read_tests {
    use super::*;

    /// The list of values an instruction reads was grown by pushes: five
    /// values took a capacity of eight, and every selected instruction paid
    /// the reallocations (107,000 growths in memory_expansion). It is sized
    /// for the values it holds.
    #[test]
    fn test_the_values_an_instruction_reads_are_listed_in_one_allocation() {
        let held = |value: u32| Loc::Held(Held { value, width: 4, offset: 0 });
        let mut what = Semantics::new(Operation::Binary);
        what.dests = vec![held(9)];
        what.sources = (1..=5).map(held).collect();
        let read = _read(&what);
        assert_eq!(read, vec![1, 2, 3, 4, 5]);
        assert_eq!(read.capacity(), read.len());
    }
}

#[cfg(test)]
mod placement_tests {
    use llrm_target::calling::Place;

    use super::*;

    fn one(
        arch: &dyn llrm_target::Target,
        kinds: &[(ScalarKind, u32)],
    ) -> llrm_target::calling::Placement {
        let arguments: Vec<_> = kinds.iter().map(|&(kind, bytes)| scalar_argument(kind, bytes, false, false)).collect();
        place_arguments(arch, arch.calling().native(), &arguments, &[])
    }

    /// A routine the legalizer calls with an x87 value was refused ("convert
    /// node to libcall"): its own placement knew `float` and `double`. An x87
    /// extended real is a stack argument of the slots it fills, on both x86
    /// targets, and the integer after it is where the convention puts it.
    #[test]
    fn test_an_x87_argument_is_placed_in_memory_as_a_source_call_places_it() {
        let m32 = one(&llrm_x86_m32::M32, &[(ScalarKind::Extended, 10), (ScalarKind::Integer, 4)]);
        assert_eq!(m32.places, [Place::Stack(0), Place::Stack(12)]);
        assert_eq!(m32.stack_bytes, 16);
        let m64 = one(&llrm_x86_m64::M64, &[(ScalarKind::Extended, 10), (ScalarKind::Integer, 4)]);
        assert_eq!(m64.places[0], Place::Stack(0));
        assert!(matches!(&m64.places[1], Place::Registers(names) if names.len() == 1), "{:?}", m64.places);
        assert_eq!(m64.stack_bytes, 16);
    }

    /// A `double` goes in a vector register where the convention has them
    /// (m64), an extended real never does.
    #[test]
    fn test_only_a_float_or_double_is_a_vector_register_value() {
        let m64 = one(&llrm_x86_m64::M64, &[(ScalarKind::Float, 8), (ScalarKind::Extended, 10)]);
        assert!(matches!(&m64.places[0], Place::Registers(names) if names[0].starts_with("xmm")));
        assert_eq!(m64.places[1], Place::Stack(0));
    }

    /// An extended real result leaves in `st(0)` under SysV x86-64, whose
    /// `float` result is `xmm0`; a `double` leaves in `xmm0`.
    #[test]
    fn test_an_x87_result_is_never_a_vector_register() {
        let arch: &dyn llrm_target::Target = &llrm_x86_m64::M64;
        let native = arch.calling().native();
        assert_eq!(result_vector_register(arch, native, ScalarKind::Extended), None);
        assert!(result_vector_register(arch, native, ScalarKind::Float).is_some());
        let arch: &dyn llrm_target::Target = &llrm_x86_m32::M32;
        assert_eq!(result_vector_register(arch, arch.calling().native(), ScalarKind::Float), None);
    }
}
