//! HIR to MIR, as clang's CodeGen emits LLVM IR: data objects become
//! globals, local places allocas, HIR values SSA values. What MIR cannot
//! hold yet is refused whole with the reason: a function is left declared,
//! a data object an external global, so what refers to them still verifies.
//!
//! A branch on a comparison tests the comparison's `i1`, as clang's
//! `EmitBranchOnBoolExpr` does; the comparison's widened result is made only
//! where something else reads it.

use std::collections::hash_map::Entry;

use llrm_mir::build::Builder;
use llrm_mir::datalayout::{DataLayout, float_bits};
use llrm_mir::facts::{Fact, Inlining, Region};
use llrm_mir::stated;
use llrm_mir::{
    Attribute, BinaryOp, BlockId, CastOp, Constant, ConstantExpr, ConstantId, ConstantKind, Flags, FloatKind,
    FloatPredicate, Function, GlobalId, GlobalVariable, IntPredicate, Linkage, MetadataId, MetadataNode,
    MetadataOperand, Module, Opcode, Operand as Value, Position, Type, TypeId, Types,
};
use llrm_support::hash::{HashMap, HashSet};
use llrm_target::layout::{AddressSpaces, Layout};

use crate::facts::{Stated, Subject};
use crate::model::{self, AddressKind, Number, Op, Operand, Storage, TerminatorKind, TypeKind};
use crate::onerror::{self, Handled};

mod debug;
pub mod family;
mod handling;
mod meaning;

/// The prefix of a runtime routine's name: a callee the module does not
/// declare.
pub const RUNTIME: &str = "llrm.qb.";

/// One HIR module's MIR, and what it could not hold.
pub struct Emitted {
    pub module: Module,
    /// Each refused global's name, and why.
    pub refused: Vec<(String, String)>,
    /// Each HIR data object's global, by the object's id.
    pub data: HashMap<i64, GlobalId>,
}

/// `program` as MIR under `layout`: the data layout MIR is built in and the
/// address spaces the HIR's addresses are, which the target states.
pub fn emit(
    program: &model::Program,
    layout: &Layout,
) -> Vec<Emitted> {
    program
        .modules
        .iter()
        .map(|one| {
            let mut emitted = emit_module(one, program, &program.promises, layout);
            let entries = program.entries.iter().filter_map(|name| emitted.module.named(one.linked(name)));
            let entries = entries.map(|one| vec![one]).collect::<Vec<_>>();
            stated::state(&mut emitted.module, stated::ENTRIES, entries);
            family::Family::of(program).state(&mut emitted.module);
            if program.stack_check.is_some() {
                check_stack(&mut emitted.module);
            }
            evaluate_extended(&mut emitted.module);
            emitted
        })
        .collect()
}

/// Every function the module defines checks the stack on entry, but one that
/// runs on a stack of its own making: an interrupt handler's, a naked one's.
fn check_stack(module: &mut Module) {
    for global in &mut module.globals {
        if global.linkage == Linkage::AvailableExternally {
            continue;
        }
        let llrm_mir::GlobalKind::Function(function) = &mut global.kind else { continue };
        let naked = function.attrs.iter().any(|one| matches!(one, Attribute::Flag(flag) if flag == "naked"));
        if !function.is_declaration() && !naked && function.calling_convention != llrm_mir::opcode::X86_INTR {
            function.attrs.push(Fact::StackCheck.carrier());
        }
    }
}

/// Every function the module defines evaluates its float math on the x87, at
/// extended precision: `llvm.log` and its kin are not the host libm's doubles
/// (`llrm_mir::constantfolding::FP_EVAL`), so the constant folder leaves them.
fn evaluate_extended(module: &mut Module) {
    for global in &mut module.globals {
        let llrm_mir::GlobalKind::Function(function) = &mut global.kind else { continue };
        if !function.is_declaration() {
            function
                .attrs
                .push(
                    Attribute::Str(
                        llrm_mir::constantfolding::FP_EVAL.into(),
                        Some(llrm_mir::constantfolding::FP_EVAL_EXTENDED.to_owned()),
                    ),
                );
        }
    }
}

/// The runtime `emitted` links against, as `promises` states it: the
/// named cells are the data each HIR module shares with other modules and
/// marks unaddressed, which other code names but never takes the address of.
pub fn runtime(
    emitted: &[(&Emitted, &model::Module)],
    promises: &model::RuntimePromises,
) -> Emit<Module> {
    let named = emitted
        .iter()
        .map(
            |(emitted, hir)| {
                let shared = |one: &&model::DataObject| {
                    matches!(
                        one.linkage,
                        model::DataLinkage::External | model::DataLinkage::Exported
                    )
                };
                let cells = hir.data.iter().filter(shared).filter(|one| !one.addressed);
                (&emitted.module, cells.map(|one| (one.name.as_str(), emitted.data[&one.id])).collect())
            },
        );
    promised(&named.collect::<Vec<_>>(), promises)
}

/// The declarations-only runtime module `modules` link against, with
/// `promises` of each one's named cells, those only a reference naming
/// them reaches: `!llrm.named` has a node for each, and each routine a module
/// declares that runs no program code is `nocallback` with an
/// `!llrm.writes` node of the named cells it writes; one that raises no
/// error is `nounwind`. A routine in `reads_arguments` keeps none of
/// its pointer arguments, one in `no_retain` nothing they reach either:
/// `nocapture`, and `noretain`.
pub fn promised(
    modules: &[(&Module, HashMap<&str, GlobalId>)],
    promises: &model::RuntimePromises,
) -> Emit<Module> {
    let mut out =
        Module { datalayout: modules.first().and_then(|(module, _)| module.datalayout.clone()), ..Module::default() };
    let mut declared = HashMap::default();
    for (module, named) in modules {
        let mut cells = named.iter().map(|(&name, &cell)| (cell, name)).collect::<Vec<_>>();
        cells.sort();
        for (cell, name) in cells {
            let Some(global) = module.global(cell).name.as_deref() else { continue };
            let one = match out.named(global) {
                Some(one) => one,
                None => match out.declared(module, cell)? {
                    Some(one) => one,
                    None => continue,
                },
            };
            declared.insert(name, one);
        }
    }
    let mut listed = declared.values().copied().collect::<Vec<_>>();
    listed.sort();
    stated::state(&mut out, stated::NAMED, listed.into_iter().map(|cell| vec![cell]));
    let routines = modules.iter().flat_map(|(module, _)| {
        let declared = module
            .globals
            .iter()
            .enumerate()
            .filter(
                |(_, one)| one.function()
                    .is_some_and(|function| function.is_declaration() || one.linkage == Linkage::AvailableExternally),
            );
        declared.filter_map(move |(at, one)| {
            Some((*module, GlobalId(at as u32), one.name.as_deref()?, one.name.as_deref()?.strip_prefix(RUNTIME)?))
        })
    });
    let mut writes = Vec::new();
    for (module, global, name, routine) in routines {
        let cells = promises.writes(routine);
        let nounwind = promises.nounwind.iter().any(|one| one == routine);
        let no_return = promises.no_return.iter().any(|one| one == routine);
        let flags = promises.flags_results.iter().any(|one| one == routine);
        if cells.is_none() && !nounwind && !no_return && !flags || out.named(name).is_some() {
            continue;
        }
        let Some(one) = out.declared(module, global)? else { continue };
        let llrm_mir::GlobalKind::Function(function) = &mut out.globals[one.0 as usize].kind else {
            unreachable!("a routine")
        };
        function.attrs.extend(cells.is_some().then(|| Fact::NoCallback.carrier()));
        function.attrs.extend(nounwind.then(|| Fact::NoUnwind.carrier()));
        function.attrs.extend(no_return.then(|| Fact::NoReturn.carrier()));
        function.attrs.extend(flags.then(|| Fact::FlagsResult.carrier()));
        if let Some(cells) = cells {
            let written = std::iter::once(one)
                .chain(cells.iter().filter_map(|cell| declared.get(cell.as_str()).copied()))
                .collect();
            writes.push(written);
        }
    }
    stated::state(&mut out, stated::WRITES, writes);
    for (module, global) in modules.iter().flat_map(|(module, _)| {
        module
            .functions()
            .filter(|(_, global, one)| one.is_declaration() || global.linkage == Linkage::AvailableExternally)
            .map(move |(id, _, _)| (*module, id))
    }) {
        let Some(name) = module.global(global).name.as_deref() else { continue };
        let routine = name.strip_prefix(RUNTIME).unwrap_or(name);
        let reads = promises.reads_arguments.iter().any(|one| one == routine);
        let retains_nothing = promises.no_retain.iter().any(|one| one == routine);
        if !reads && !retains_nothing {
            continue;
        }
        let Some(one) = (match out.named(name) {
            Some(one) => Some(one),
            None => out.declared(module, global)?,
        }) else {
            continue;
        };
        let llrm_mir::GlobalKind::Function(function) = &mut out.globals[one.0 as usize].kind else {
            unreachable!("a routine")
        };
        if reads {
            function.attrs.push(Attribute::Memory(vec![(Some("argmem".to_owned()), "read".to_owned())]));
        }
        for at in 0..function.parameters().len() {
            if matches!(
                out.context.types.get(function.value(function.parameters()[at]).ty),
                Type::Pointer(_)
            ) {
                function.parameter_attrs[at].push(Fact::NoCapture.carrier());
                if retains_nothing {
                    function.parameter_attrs[at].push(Fact::NoRetain.carrier());
                }
            }
        }
    }
    Ok(out)
}

type Emit<T> = Result<T, String>;

/// A HIR type's MIR type as a value.
fn value_type(
    types: &mut Types,
    spaces: &AddressSpaces,
    hir: &model::Type,
) -> Emit<TypeId> {
    let bits = u32::try_from(hir.width * 8).map_err(|_| format!("type {} is {} bytes wide", hir.name, hir.width))?;
    Ok(match hir.kind {
        TypeKind::Void => types.void(),
        TypeKind::Boolean | TypeKind::Integer => types.int(bits),
        TypeKind::Float => match hir.width {
            4 => types.intern(Type::Float(FloatKind::Float)),
            8 => types.intern(Type::Float(FloatKind::Double)),
            10 => types.intern(Type::Float(FloatKind::X86Fp80)),
            _ => return Err(format!("a {}-byte float", hir.width)),
        },
        TypeKind::Pointer if hir.address == AddressKind::Segment => types.ptr(spaces.segment_space()?),
        TypeKind::Pointer if hir.address == AddressKind::Huge => types.ptr(spaces.huge_space()?),
        TypeKind::Pointer if hir.address == AddressKind::Fixed => types.ptr(spaces.fixed_space()?),
        // Else by its width: what the target says an unmarked pointer of it is.
        TypeKind::Pointer => types.ptr(spaces.unmarked(hir.width)?),
        TypeKind::Array | TypeKind::Opaque => return Err(format!("a value of type {}", hir.name)),
    })
}

/// The type a pointer step of `size` bytes steps over: an integer where the
/// size is one, else an array of bytes.
fn element_type(
    types: &mut Types,
    size: i64,
) -> TypeId {
    let byte = types.int(8);
    match size {
        1 | 2 | 4 | 8 => types.int(8 * size as u32),
        _ => types.intern(Type::Array { element: byte, count: size as u64 }),
    }
}

/// A HIR type's MIR type in memory: bytes where it is no value.
fn stored_type(
    types: &mut Types,
    spaces: &AddressSpaces,
    hir: &model::Type,
) -> Emit<TypeId> {
    match hir.kind {
        TypeKind::Array | TypeKind::Opaque => {
            let byte = types.int(8);
            Ok(types.intern(Type::Array { element: byte, count: hir.width as u64 }))
        }
        _ => value_type(types, spaces, hir),
    }
}

/// The `!tbaa` access tags that mark a frontend's promise that a far
/// allocation is disjoint from every place: two siblings, both under
/// `referent`, which is apart from `absolute`, memory the program owns nothing
/// in.
pub struct Tags {
    pub place: MetadataId,
    pub allocation: MetadataId,
    pub absolute: MetadataId,
    pub referent: MetadataId,
    /// The `!tbaa` access tag of each array allocation a function reaches
    /// through its descriptor, by function and descriptor place: a type of
    /// its own under `allocation`, so two arrays are apart and the generic
    /// tag, which a parameter's array carries, covers them all.
    pub arrays: HashMap<(i64, i64), MetadataId>,
}

impl Tags {
    pub fn new(module: &mut Module) -> Self {
        let zero = module.context.types.int(64);
        let zero = MetadataOperand::Constant(module.context.int(zero, 0));
        let mut node = |operands: Vec<MetadataOperand>| {
            module.metadata.push(MetadataNode { distinct: false, operands });
            MetadataId(module.metadata.len() as u32 - 1)
        };
        let root = node(vec![MetadataOperand::String("llrm hir".to_owned())]);
        let mut tag = |name: &str, parent: MetadataId| {
            let ty = node(vec![MetadataOperand::String(name.to_owned()), MetadataOperand::Node(parent), zero.clone()]);
            (ty, node(vec![MetadataOperand::Node(ty), MetadataOperand::Node(ty), zero.clone()]))
        };
        // `place` and `allocation` come first, naming the `referent` type that
        // follows them as their parent.
        let referent_type = MetadataId(root.0 + 5);
        let (_, place) = tag("place", referent_type);
        let (_, allocation) = tag("allocation", referent_type);
        let (program, referent) = tag("referent", root);
        assert_eq!(program, referent_type);
        let (_, absolute) = tag("absolute", root);
        Tags { place, allocation, absolute, referent, arrays: HashMap::default() }
    }

    /// A tag for each array a function of `hir` reaches through a descriptor
    /// it owns: a local, a static or a module's, not a parameter's, which may
    /// be any caller's array and keeps the generic tag. One array is one tag,
    /// however many functions name it.
    pub fn arrays(
        &mut self,
        module: &mut Module,
        hir: &model::Module,
    ) {
        let zero = module.context.types.int(64);
        let zero = MetadataOperand::Constant(module.context.int(zero, 0));
        // The type node `allocation` made: the first operand of its tag.
        let parent = match &module.metadata[self.allocation.0 as usize].operands[0] {
            MetadataOperand::Node(node) => *node,
            _ => return,
        };
        // Each tag is a descriptor, a place: sized once for them all, not grown
        // by doubling through hundreds of rehashes (`DenseMap::init`).
        let places: usize = hir.functions.iter().map(|function| function.places.len()).sum();
        self.arrays.reserve(places);
        let mut identities: HashMap<(i64, i64), MetadataId> = HashMap::default();
        identities.reserve(places);
        for function in &hir.functions {
            let places: HashMap<i64, &model::Place> = function.places.iter().map(|one| (one.id, one)).collect();
            let described =
                function.blocks.iter().flat_map(|block| &block.instructions).flat_map(|one| &one.operands).filter_map(
                    |operand| match operand {
                        Operand::IndirectPlace(one) => one.allocation,
                        _ => None,
                    },
                );
            for descriptor in described {
                let Some(place) = places.get(&descriptor) else { continue };
                // What names the array in every function: a data symbol, or
                // this local.
                let identity = match place.storage {
                    Storage::Static | Storage::Module => {
                        (-1 - i64::from(place.storage == Storage::Module), place.symbol)
                    }
                    Storage::Local => (function.id, place.id),
                    // Another module may name the same object under another
                    // tag: generic.
                    Storage::Parameter | Storage::External | Storage::Common => continue,
                };
                let tag = *identities.entry(identity).or_insert_with(|| {
                    let name = format!("allocation.{}", identities_len(&self.arrays));
                    module.metadata.push(MetadataNode {
                        distinct: false,
                        operands: vec![MetadataOperand::String(name), MetadataOperand::Node(parent), zero.clone()],
                    });
                    let ty = MetadataId(module.metadata.len() as u32 - 1);
                    module
                        .metadata
                        .push(
                            MetadataNode {
                                distinct: false,
                                operands: vec![MetadataOperand::Node(ty), MetadataOperand::Node(ty), zero.clone()],
                            },
                        );
                    MetadataId(module.metadata.len() as u32 - 1)
                });
                self.arrays.insert((function.id, descriptor), tag);
            }
        }
    }
}

/// How many distinct array tags `arrays` holds, for naming the next.
fn identities_len(arrays: &HashMap<(i64, i64), MetadataId>) -> usize {
    arrays.values().collect::<llrm_support::hash::HashSet<_>>().len()
}

/// The `!tbaa` access tag of each type the language's aliasing classes
/// cover, by HIR type id: a type node per class under its parent's, as
/// clang builds C's.
fn class_tags(
    module: &mut Module,
    classes: &[model::AliasClass],
) -> Emit<HashMap<i64, MetadataId>> {
    let zero = module.context.types.int(64);
    let zero = MetadataOperand::Constant(module.context.int(zero, 0));
    let mut nodes: HashMap<&str, MetadataId> = HashMap::default();
    let mut tags = HashMap::default();
    for class in classes {
        let mut operands = vec![MetadataOperand::String(class.name.clone())];
        if let Some(parent) = &class.parent {
            let parent = *nodes
                .get(parent.as_str())
                .ok_or_else(|| format!("alias class {} before its parent {parent}", class.name))?;
            operands.extend([MetadataOperand::Node(parent), zero.clone()]);
        }
        module.metadata.push(MetadataNode { distinct: false, operands });
        let node = MetadataId(module.metadata.len() as u32 - 1);
        nodes.insert(&class.name, node);
        if class.parent.is_some() {
            module
                .metadata
                .push(
                    MetadataNode {
                        distinct: false,
                        operands: vec![MetadataOperand::Node(node), MetadataOperand::Node(node), zero.clone()],
                    },
                );
            let tag = MetadataId(module.metadata.len() as u32 - 1);
            tags.extend(class.types.iter().map(|&one| (one, tag)));
        }
    }
    Ok(tags)
}

/// The `!prof` nodes `branch_weights` for a conditional branch whose first
/// target never runs, and for one whose second does not.
fn never_taken(module: &mut Module) -> [MetadataId; 2] {
    let word = module.context.types.int(32);
    let mut node = |weights: [u32; 2]| {
        let mut operands = vec![MetadataOperand::String("branch_weights".to_owned())];
        operands.extend(weights.map(|one| MetadataOperand::Constant(module.context.int(word, i128::from(one)))));
        module.metadata.push(MetadataNode { distinct: false, operands });
        MetadataId(module.metadata.len() as u32 - 1)
    };
    [node([1, NEVER_TAKEN_WEIGHT]), node([NEVER_TAKEN_WEIGHT, 1])]
}

struct Tables<'h> {
    /// The target's address spaces: what the HIR's near, far, segment, huge and
    /// fixed addresses are.
    spaces: AddressSpaces,
    /// The bytes of a descriptor's words, which the program states
    /// (`Program::descriptor_word`).
    descriptor_word: i64,
    /// The flags facts state of each instruction, by function and instruction
    /// id.
    instruction_flags: HashMap<(i64, i64), Flags>,
    /// The facts stated of each call's arguments, by function and instruction
    /// id: the operand and the fact.
    argument_facts: HashMap<(i64, i64), Vec<(i64, Fact)>>,
    /// The flags facts state of each instruction's operands, by function,
    /// instruction and operand index.
    operand_flags: HashMap<(i64, i64, i64), Flags>,
    /// The region of memory a load or store reaches, by function and
    /// instruction.
    regions: HashMap<(i64, i64), Region>,
    array_order: model::ArrayOrder,
    /// The module body's ON ERROR GOTO handlers, which every procedure's pad
    /// calls.
    module_handler: Option<handling::ModuleHandler>,
    tags: Tags,
    /// The aliasing class tag of an access as a type, by its id.
    classes: HashMap<i64, MetadataId>,
    /// The functions whose frames start zeroed.
    zeroed: HashSet<i64>,
    layout: DataLayout,
    types: HashMap<i64, &'h model::Type>,
    callables: HashMap<&'h str, &'h model::Callable>,
    /// Each data object's global, by its id: a place's symbol.
    data: HashMap<i64, ConstantId>,
    /// The huge data objects, by id: their places are reached through huge
    /// pointers.
    huge: llrm_support::hash::HashSet<i64>,
    /// Each callee's function and its declared type, by HIR name.
    callees: HashMap<String, ConstantId>,
    /// Each callee's calling convention, which its calls repeat.
    conventions: HashMap<String, u32>,
    /// The runtime routines that raise no error.
    nounwind: &'h [String],
    /// `B$REAL` places the PC's low memory whatever the pointer's width.
    hosted: bool,
    /// Each source line's `!dbg` node, `!{i32 line}`.
    lines: HashMap<i64, MetadataId>,
    /// The metadata the language's facts give an instruction's result, by
    /// function and instruction id.
    fact_nodes: HashMap<(i64, i64), Vec<(&'static str, MetadataId)>>,
    /// The alignment the language states of an instruction's access.
    accesses: HashMap<(i64, i64), u64>,
    /// The metadata the language's facts give a block's terminator, by function
    /// and block id.
    terminator_nodes: HashMap<(i64, i64), Vec<(&'static str, MetadataId)>>,
    /// The facts stated of a place, by function and place: every access of it
    /// has them.
    place_facts: HashMap<(i64, i64), Vec<Fact>>,
    /// The facts stated of a member of an aggregate type, by type and offset:
    /// every access of it has them.
    field_facts: HashMap<(i64, i64), Vec<Fact>>,
    /// Each frame variable's `!var` node, by its function and place.
    variables: HashMap<(i64, i64), MetadataId>,
    /// `!prof` for a branch whose first target never runs, and whose second.
    never_taken: [MetadataId; 2],
}

/// The weight of an edge a program practically never takes, against 1 for the
/// other: a panic path ending `unreachable` (a failed bounds, shift,
/// conversion, division or key check). Clang's `EmitCheck` states `(1 << 20) -
/// 1` for a check (`CGExpr.cpp:4367` `createLikelyBranchWeights`,
/// `MDBuilder.h:46` `kLikelyBranchWeight`), the same ratio the pin's
/// unreachable heuristic gives the edge without a `!prof`. Branch odds are
/// 2^31sts (pin `BranchProbability.h:37`), so the edge keeps 2048 units. A
/// larger ratio is a DEVIATE (see the 2^26-1 change).
pub const NEVER_TAKEN_WEIGHT: u32 = (1 << 20) - 1;

/// The `!dbg` metadata kind: the source line an instruction came from.
pub const DEBUG_LINE: &str = "dbg";

/// Node numbers the lowering names `-g`'s nodes by until they are made, past
/// any a module has.
const PROVISIONAL_LINES: u32 = 0x6000_0000;
pub(crate) const PROVISIONAL_VARIABLES: u32 = 0x4000_0000;

/// A `!{i32 line}` node for each line `hir`'s instructions name.
fn line_nodes(
    module: &mut Module,
    hir: &model::Module,
) -> HashMap<i64, MetadataId> {
    let i32 = module.context.types.int(32);
    let mut nodes = HashMap::default();
    for line in
        hir.functions.iter().flat_map(|one| &one.blocks).flat_map(|one| &one.instructions).filter_map(|one| one.line)
    {
        nodes
            .entry(line)
            .or_insert_with(
                || {
                    let operand = MetadataOperand::Constant(module.context.int(i32, i128::from(line)));
                    module.metadata.push(MetadataNode { distinct: false, operands: vec![operand] });
                    MetadataId(module.metadata.len() as u32 - 1)
                },
            );
    }
    nodes
}

/// The metadata `!range` and the like the language's facts give instructions,
/// and the alignments they state of accesses.
fn fact_nodes(
    module: &mut Module,
    spaces: &AddressSpaces,
    hir: &model::Module,
    types: &HashMap<i64, &model::Type>,
) -> Emit<FactNodes> {
    let (mut nodes, mut accesses, mut terminators) = (HashMap::default(), HashMap::default(), HashMap::default());
    let index = crate::facts::Index::of(hir);
    for stated in &hir.facts {
        if let (Subject::Terminator { function, block }, Fact::Unroll(copies)) = (stated.subject, stated.fact) {
            terminators
                .entry((function, block))
                .or_insert_with(Vec::new)
                .push(("llvm.loop", loop_node(module, copies)));
            continue;
        }
        let Subject::Instruction { function, id } = stated.subject else { continue };
        match stated.fact {
            Fact::Invariant => {
                module.metadata.push(MetadataNode { distinct: false, operands: Vec::new() });
                nodes
                    .entry((function, id))
                    .or_insert_with(Vec::new)
                    .push(("invariant.load", MetadataId(module.metadata.len() as u32 - 1)));
            }
            Fact::Align(bytes) => {
                accesses.insert((function, id), bytes);
            }
            Fact::Range(bounds) => {
                let instruction = index.instruction(function, id).ok_or("a range of no instruction")?;
                let result = instruction.results.first().ok_or("a range of an instruction with no result")?;
                let hir_type =
                    index.value_type(function, *result).map(|one| types[&one]).ok_or("a range of an unknown value")?;
                let ty = value_type(&mut module.context.types, spaces, hir_type)?;
                let bits = module.context.types.int_bits(ty).ok_or("a range of what is no integer")?;
                let Some(llrm_mir::Attribute::Range { lower, upper, .. }) =
                    Fact::Range(bounds).typed_attribute(ty, bits)
                else {
                    continue;
                };
                let (lower, upper) = (module.context.int(ty, lower as i128), module.context.int(ty, upper as i128));
                module
                    .metadata
                    .push(
                        MetadataNode {
                            distinct: false,
                            operands: vec![MetadataOperand::Constant(lower), MetadataOperand::Constant(upper)],
                        },
                    );
                nodes
                    .entry((function, id))
                    .or_insert_with(Vec::new)
                    .push(("range", MetadataId(module.metadata.len() as u32 - 1)));
            }
            _ => {}
        }
    }
    Ok((nodes, accesses, terminators))
}

/// What `fact_nodes` finds: metadata of instructions, alignments of accesses,
/// metadata of terminators.
type FactNodes = (
    HashMap<(i64, i64), Vec<(&'static str, MetadataId)>>,
    HashMap<(i64, i64), u64>,
    HashMap<(i64, i64), Vec<(&'static str, MetadataId)>>,
);

/// A loop's `!llvm.loop` node: distinct, naming itself and what it says of
/// unrolling.
fn loop_node(
    module: &mut Module,
    copies: u32,
) -> MetadataId {
    let i32 = module.context.types.int(32);
    let hint = match copies {
        0 => vec![MetadataOperand::String("llvm.loop.unroll.disable".to_owned())],
        u32::MAX => vec![MetadataOperand::String("llvm.loop.unroll.full".to_owned())],
        count => vec![
            MetadataOperand::String("llvm.loop.unroll.count".to_owned()),
            MetadataOperand::Constant(module.context.int(i32, i128::from(count))),
        ],
    };
    module.metadata.push(MetadataNode { distinct: false, operands: hint });
    let hint = MetadataId(module.metadata.len() as u32 - 1);
    let this = MetadataId(module.metadata.len() as u32);
    module
        .metadata
        .push(
            MetadataNode {
                distinct: true,
                operands: vec![MetadataOperand::Node(this), MetadataOperand::Node(hint)],
            },
        );
    this
}

fn emit_module<'h>(
    hir: &'h model::Module,
    program: &model::Program,
    promises: &'h model::RuntimePromises,
    layout: &Layout,
) -> Emitted {
    let (array_order, runtime) = (program.array_order, program.runtime);
    // A procedure that frames itself zeroes locals with its own stores; its
    // frame holds garbage. The runtime's frame is zeroed, and a value read
    // before it is written is zero.
    let zeroed: HashSet<i64> = hir
        .functions
        .iter()
        .filter(|one| program.zeroed_locals && !hir.frames_itself(program.frames, one))
        .map(|one| one.id)
        .collect();
    let nounwind = promises.nounwind.as_slice();
    let mut module = Module { datalayout: Some(layout.datalayout.clone()), ..Module::default() };
    let mut refused = Vec::new();
    let mut instruction_flags: HashMap<(i64, i64), Flags> = HashMap::default();
    for one in &hir.facts {
        if let Subject::Instruction { function, id } = one.subject {
            let flags = instruction_flags.entry((function, id)).or_default();
            flags.insert(one.fact.flags());
        }
    }
    let mut regions: HashMap<(i64, i64), Region> = HashMap::default();
    for one in &hir.facts {
        if let (Subject::Instruction { function, id }, Fact::Access(region)) = (one.subject, one.fact) {
            regions.insert((function, id), region);
        }
    }
    let mut argument_facts: HashMap<(i64, i64), Vec<(i64, Fact)>> = HashMap::default();
    let mut operand_flags: HashMap<(i64, i64, i64), Flags> = HashMap::default();
    for one in &hir.facts {
        if let Subject::Operand { function, instruction, operand } = one.subject {
            match one.fact.attribute() {
                Some(_) => argument_facts.entry((function, instruction)).or_default().push((operand, one.fact)),
                None => operand_flags.entry((function, instruction, operand)).or_default().insert(one.fact.flags()),
            }
        }
    }
    let (mut place_facts, mut field_facts): (HashMap<(i64, i64), Vec<Fact>>, HashMap<(i64, i64), Vec<Fact>>) =
        (HashMap::default(), HashMap::default());
    for one in &hir.facts {
        match one.subject {
            Subject::Place { function, place } => place_facts.entry((function, place)).or_default().push(one.fact),
            Subject::Field { owner, offset } => field_facts.entry((owner, offset)).or_default().push(one.fact),
            _ => {}
        }
    }
    let mut tables = Tables {
        instruction_flags,
        argument_facts,
        operand_flags,
        regions,
        array_order,
        module_handler: None,
        zeroed,
        descriptor_word: program.descriptor_word,
        layout: DataLayout::parse(&layout.datalayout).expect("the target's layout"),
        spaces: layout.spaces.clone(),
        types: hir.types.iter().map(|one| (one.id, one)).collect(),
        callables: hir.callables.iter().map(|one| (one.name.as_str(), one)).collect(),
        data: HashMap::default(),
        huge: hir.data.iter().filter(|one| one.address == AddressKind::Huge).map(|one| one.id).collect(),
        callees: HashMap::default(),
        conventions: HashMap::default(),
        tags: Tags::new(&mut module),
        classes: HashMap::default(),
        nounwind,
        hosted: promises.hosted,
        lines: HashMap::default(),
        fact_nodes: HashMap::default(),
        accesses: HashMap::default(),
        terminator_nodes: HashMap::default(),
        place_facts,
        field_facts,
        variables: HashMap::default(),
        never_taken: [MetadataId(0); 2],
    };
    tables.tags.arrays(&mut module, hir);
    match fact_nodes(&mut module, &tables.spaces, hir, &tables.types) {
        Ok((nodes, accesses, terminators)) => {
            (tables.fact_nodes, tables.accesses, tables.terminator_nodes) = (nodes, accesses, terminators)
        }
        Err(why) => refused.push((hir.name.clone(), why)),
    }
    match class_tags(&mut module, &hir.alias_classes) {
        Ok(classes) => tables.classes = classes,
        Err(why) => refused.push((hir.name.clone(), why)),
    }
    // After the nodes the language states, so theirs keep their numbers.
    tables.never_taken = never_taken(&mut module);
    let objects: HashMap<i64, &model::DataObject> = hir.data.iter().map(|one| (one.id, one)).collect();
    let sizes = sizes(hir, &tables.types);
    let mut defined = Vec::new();
    let mut data = HashMap::default();
    for object in &hir.data {
        let element = match object.element.and_then(|id| tables.types.get(&id)) {
            Some(hir) => value_type(&mut module.context.types, &tables.spaces, hir).ok().map(|ty| (ty, hir.width)),
            None => None,
        };
        let layout = data_type(
            &mut module.context.types,
            &tables.spaces,
            &Widths::of(&tables.layout, &tables.spaces),
            object,
            sizes[&object.id],
            &objects,
            element,
        );
        let global = declare_data(&mut module, &tables.spaces, object, layout.as_ref().ok().copied());
        data.insert(object.id, global);
        match layout {
            // Another module's object, however much of it this module reads:
            // declared only.
            Ok(_) if object.linkage == model::DataLinkage::External => {}
            Ok(_) => defined.push((object, global)),
            Err(why) => refused.push((object.name.clone(), why)),
        }
        let reference = module.reference(global);
        tables.data.insert(object.id, reference);
    }
    let indexes: HashMap<i64, FunctionIndex> =
        hir.functions.iter().map(|one| (one.id, FunctionIndex::of(one))).collect();
    let mut functions = Vec::new();
    for function in &hir.functions {
        match declare(&mut module, &tables, function) {
            Ok((global, convention)) => {
                let reference = module.reference(global);
                tables.callees.insert(function.name.clone(), reference);
                tables.conventions.insert(function.name.clone(), convention);
                functions.push((function, Some(global)));
            }
            Err(why) => {
                refused.push((function.name.clone(), why));
                functions.push((function, None));
            }
        }
    }
    for (function, global) in &mut functions {
        if let Err(why) = declare_outside(&mut module, &mut tables, function, &indexes[&function.id]) {
            // What it calls is undeclared: it stays a declaration, external as
            // LLVM's `deleteBody` leaves one.
            if let Some(global) = global.take() {
                module.globals[global.0 as usize].linkage = Linkage::External;
            }
            refused.push((function.name.clone(), why));
        }
    }
    // A routine only addressed in code, as one only addressed in data (below),
    // is declared once every call has declared its own.
    for (function, _) in &functions {
        for instruction in function.blocks.iter().flat_map(|one| &one.instructions) {
            let (Op::Address, true, Some(callee)) =
                (instruction.op, instruction.operands.is_empty(), instruction.callee.as_deref())
            else {
                continue;
            };
            if tables.callees.contains_key(callee) {
                continue;
            }
            let returns = module.context.types.void();
            let ty = function_type(&mut module.context.types, returns, Vec::new());
            match module.add_function(callee, ty, Linkage::External) {
                Ok(global) => {
                    place_function(&mut module, global, (0, tables.spaces.far));
                    let reference = module.reference(global);
                    tables.callees.insert(callee.to_owned(), reference);
                    tables.conventions.insert(callee.to_owned(), 0);
                }
                Err(why) => refused.push((callee.to_owned(), why)),
            }
        }
    }
    let declared: HashMap<i64, GlobalId> =
        functions.iter().filter_map(|(function, global)| Some((function.id, (*global)?))).collect();
    for one in &hir.facts {
        if let Err(why) = lower_fact(&mut module, &tables, hir, &declared, &data, one) {
            refused.push((hir.name.clone(), why));
        }
    }
    // The runtime's frame has an exit (B$EXSA frees the temporaries the
    // procedure made, polls events, restores registers) that a copy of the
    // body inlined into another procedure would not run.
    for (function, global) in &functions {
        let Some(global) = global.filter(|_| tables.zeroed.contains(&function.id)) else { continue };
        if let llrm_mir::GlobalKind::Function(placed) = &mut module.globals[global.0 as usize].kind {
            placed.attrs.push(Fact::Inline(Inlining::Never).carrier());
        }
    }
    for (function, global) in &functions {
        let Some(global) = global.filter(|_| !promises.hosted && !hir.frames_itself(program.frames, function)) else {
            continue;
        };
        if let llrm_mir::GlobalKind::Function(placed) = &mut module.globals[global.0 as usize].kind {
            placed.attrs.push(Fact::RuntimeFrame.carrier());
        }
    }
    // What changes what the code after a call means is not a fact a pass may
    // drop.
    for callable in hir.callables.iter().filter(|one| one.returns_twice) {
        let Some(&reference) = tables.callees.get(&callable.name) else { continue };
        let llrm_mir::ConstantKind::Global(global) = module.context.get(reference).kind else { continue };
        if let llrm_mir::GlobalKind::Function(function) = &mut module.globals[global.0 as usize].kind {
            function.attrs.push(Attribute::Flag(RETURNS_TWICE.into()));
        }
    }
    // Initialized once every function its data addresses is declared: one only
    // addressed, far and C's.
    let mut code = HashMap::default();
    for callable in hir
        .data
        .iter()
        .flat_map(|one| &one.relocations)
        .filter(|one| one.code)
        .filter_map(|one| hir.callables.iter().find(|callable| callable.id == one.target))
    {
        let reference = match tables.callees.get(&callable.name) {
            Some(&reference) => reference,
            None => {
                let returns = module.context.types.void();
                let ty = function_type(&mut module.context.types, returns, Vec::new());
                match module.add_function(&callable.name, ty, Linkage::External) {
                    Ok(global) => {
                        place_function(&mut module, global, (0, tables.spaces.far));
                        let reference = module.reference(global);
                        tables.callees.insert(callable.name.clone(), reference);
                        tables.conventions.insert(callable.name.clone(), 0);
                        reference
                    }
                    Err(why) => {
                        refused.push((callable.name.clone(), why));
                        continue;
                    }
                }
            }
        };
        code.insert(callable.id, reference);
    }
    for (object, global) in defined {
        if object.relocations.iter().any(|one| one.code && !code.contains_key(&one.target)) {
            refused.push((object.name.clone(), "an address of undeclared code".to_owned()));
            continue;
        }
        let initializer = data_initializer(
            &mut module,
            &tables.spaces,
            &Widths::of(&tables.layout, &tables.spaces),
            object,
            sizes[&object.id],
            &objects,
            &tables.data,
            &code,
        );
        let llrm_mir::GlobalKind::Variable(variable) = &mut module.globals[global.0 as usize].kind else {
            unreachable!("a variable")
        };
        // Zeros of an element type (`DataObject::element`): zeros of the
        // array the global is.
        let initializer = if module.context.get(initializer).ty != variable.ty
            && matches!(module.context.get(initializer).kind, ConstantKind::Zero)
        {
            let ty = variable.ty;
            module.context.constant(Constant { ty, kind: ConstantKind::Zero })
        } else {
            initializer
        };
        variable.initializer = Some(initializer);
    }
    // What `-g` adds to the metadata comes after all that the code is made of,
    // so that the numbers of the nodes the optimiser reads are the same
    // with and without it (a pass that orders by node number would otherwise
    // order differently). The code is lowered naming those nodes by numbers
    // it chooses; the nodes are made last and the code renumbered.
    tables.variables = debug::provisional(hir);
    if !tables.variables.is_empty() {}
    tables.lines = hir
        .functions
        .iter()
        .flat_map(|one| &one.blocks)
        .flat_map(|one| &one.instructions)
        .filter_map(|one| one.line)
        .map(|line| (line, MetadataId(PROVISIONAL_LINES + line as u32)))
        .collect();
    let statements = hir.statements();
    let rows = statements.clone().unwrap_or_default();
    // A RESUME marker the body falls into raises; the handlers' markers do not.
    let raises = |callee: &str| handling::raises(callee, nounwind);
    let outlined = match module_handler(&mut module, &tables.spaces, &functions, runtime, &rows, &raises) {
        Ok(outlined) => outlined,
        Err((name, why)) => {
            refused.push((name, why));
            None
        }
    };
    tables.module_handler = outlined.as_ref().map(|(handler, _, _)| handler.clone());
    for (function, global) in functions {
        let Some(global) = global else { continue };
        let handled = match (function.error_handler.is_some() || tables.module_handler.is_some(), &statements) {
            (false, _) => Ok(None),
            (true, Ok(rows)) => {
                let numbered = handling::numbered(rows, function.id);
                let lines: Vec<i64> =
                    handling::sites(function, &numbered, nounwind).iter().map(|&site| numbered[site].line).collect();
                onerror::handled(&mut module, tables.spaces.far, global, &lines, function.error_handler_local).map(Some)
            }
            (true, Err(why)) => Err(why.clone()),
        };
        let handled = match handled {
            Ok(handled) => handled,
            Err(why) => {
                module.globals[global.0 as usize].linkage = Linkage::External;
                refused.push((function.name.clone(), why));
                continue;
            }
        };
        let mut builder = module.builder(global);
        let rows = statements.as_deref().unwrap_or_default();
        let emitted = Body::new(&mut builder, &tables, function, &indexes[&function.id])
            .and_then(|mut body| body.run(handled, rows));
        if emitted.is_err() {
            builder.function.delete_body();
        }
        builder.function.take_changes();
        if let Err(why) = emitted {
            // A declaration is external, as LLVM's `deleteBody` leaves it.
            module.globals[global.0 as usize].linkage = Linkage::External;
            refused.push((function.name.clone(), why));
        }
    }
    if let Some((handler, (global, handled), owner)) = outlined {
        let name = module.global(global).name.owned().unwrap_or_default();
        let mut builder = module.builder(global);
        let emitted = Body::new(&mut builder, &tables, owner, &indexes[&owner.id]).and_then(|mut body| {
            // The handler is its own function; the owner's parameters are not
            // its.
            body.destination = None;
            body.outline(handler, handled)
        });
        if emitted.is_err() {
            builder.function.delete_body();
        }
        builder.function.take_changes();
        if let Err(why) = emitted {
            module.globals[global.0 as usize].linkage = Linkage::External;
            refused.push((name, why));
        }
    }
    meaning::defined(&mut module, &layout.spaces, promises);
    // The nodes the lowering named by chosen numbers.
    let mut real: HashMap<MetadataId, MetadataId> = HashMap::default();
    match debug::emitted(&mut module, &tables, hir, &data, &declared) {
        Ok(variables) => real.extend(
            variables.into_iter().filter_map(|(key, node)| tables.variables.get(&key).map(|chosen| (*chosen, node))),
        ),
        Err(why) => refused.push((hir.name.clone(), why)),
    }
    real.extend(
        line_nodes(&mut module, hir)
            .into_iter()
            .map(|(line, node)| (MetadataId(PROVISIONAL_LINES + line as u32), node)),
    );
    for global in &mut module.globals {
        if let llrm_mir::GlobalKind::Function(function) = &mut global.kind {
            function.renumber_metadata(&|node| real.get(&node).copied().unwrap_or(node));
        }
    }
    Emitted { module, refused, data }
}

/// The module body's ON ERROR GOTO handlers, declared as the function they
/// run as, with what its code refers to, and the body's HIR function.
#[allow(clippy::type_complexity)]
fn module_handler<'h>(
    module: &mut Module,
    spaces: &AddressSpaces,
    functions: &[(&'h model::Function, Option<GlobalId>)],
    runtime: model::RuntimeProfile,
    rows: &[model::Statement],
    raises: &dyn Fn(&str) -> bool,
) -> Result<Option<(handling::ModuleHandler, (GlobalId, Handled), &'h model::Function)>, (String, String)> {
    let Some(&(owner, Some(_))) =
        functions.iter().find(|(one, _)| one.error_handler.is_some() && !one.error_handler_local)
    else {
        return Ok(None);
    };
    let refusal = |why: String| (owner.name.clone(), why);
    let i16 = module.context.types.int(16);
    let ty = function_type(&mut module.context.types, i16, vec![i16, i16]);
    let global = module.add_function(&format!("{}$handler", owner.name), ty, Linkage::Internal).map_err(refusal)?;
    place_function(module, global, (0, spaces.far));
    let handled = onerror::handled(module, spaces.far, global, &[], false).map_err(refusal)?;
    let active = Value::Constant(onerror::active_global(module).map_err(refusal)?);
    let last_erl = Value::Constant(onerror::last_erl_global(module).map_err(refusal)?);
    let outlined = (Value::Constant(module.reference(global)), ty);
    let handler =
        handling::ModuleHandler::of(owner, active, (last_erl, runtime.resume_clears_erl()), rows, raises, outlined)
            .map_err(refusal)?;
    Ok(Some((handler, (global, handled), owner)))
}

/// A data object's type: its bytes, with each relocation a pointer, a
/// segment, or, for a near one into far data, the far address's offset. A
/// far pointer's integer form is segment:offset, so its low word is the
/// offset.
/// Each data object's size: its bytes, or as far as a place over it
/// reaches, since the frontend puts each place inside its object. A
/// runtime's variable has no bytes here.
fn sizes(
    hir: &model::Module,
    types: &HashMap<i64, &model::Type>,
) -> HashMap<i64, i64> {
    let mut sizes: HashMap<i64, i64> = hir.data.iter().map(|one| (one.id, one.bytes.len() as i64)).collect();
    let places = hir
        .functions
        .iter()
        .flat_map(|function| &function.places)
        .filter(|place| !matches!(place.storage, Storage::Local | Storage::Parameter));
    for place in places {
        if let Some(size) = sizes.get_mut(&place.symbol) {
            *size = (*size).max(place.offset + place.extent.unwrap_or(types[&place.r#type].width));
        }
    }
    sizes
}

fn data_type(
    types: &mut Types,
    spaces: &AddressSpaces,
    widths: &Widths,
    object: &model::DataObject,
    size: i64,
    objects: &HashMap<i64, &model::DataObject>,
    element: Option<(TypeId, i64)>,
) -> Emit<TypeId> {
    if let Some(count) = zeroed_elements(object, size, element) {
        return Ok(types.intern(Type::Array { element: element.expect("counted").0, count }));
    }
    let byte = types.int(8);
    let mut fields = Vec::new();
    let mut at = 0;
    for relocation in relocations(object, widths)? {
        if relocation.at > at {
            fields.push(types.intern(Type::Array { element: byte, count: (relocation.at - at) as u64 }));
        }
        // Code is never addressed from DS: a near address of it is its offset.
        let space = if relocation.code {
            AddressKind::Far
        } else {
            objects
                .get(&relocation.target)
                .ok_or_else(|| format!("a relocation to object {}", relocation.target))?
                .address
        };
        fields.push(match (relocation.address, space) {
            (AddressKind::Near, AddressKind::Far) if spaces.far != spaces.near => types.int(16),
            (AddressKind::Near, _) => types.ptr(spaces.near),
            (AddressKind::Far, _) => types.ptr(spaces.far),
            (AddressKind::Segment, _) => types.ptr(spaces.segment_space()?),
            (other, _) => return Err(format!("a {other} relocation in its data")),
        });
        at = relocation.at + widths.of_relocation(relocation.address);
    }
    if fields.is_empty() || size > at {
        fields.push(types.intern(Type::Array { element: byte, count: (size - at) as u64 }));
    }
    Ok(if fields.len() == 1 { fields[0] } else { types.intern(Type::Struct { fields, packed: true }) })
}

/// How many `element`s a data object of `size` bytes holds, where it is
/// zeros of them only.
fn zeroed_elements(
    object: &model::DataObject,
    size: i64,
    element: Option<(TypeId, i64)>,
) -> Option<u64> {
    let (_, width) = element?;
    let whole = width > 0 && size > 0 && size % width == 0 && size == object.bytes.len() as i64;
    (whole && object.relocations.is_empty() && object.bytes.iter().all(|&one| one == 0)).then(|| (size / width) as u64)
}

/// The bytes of the cells a data object's relocations fill, by what they hold:
/// the target's pointers'.
struct Widths {
    near: i64,
    far: i64,
    segment: i64,
}

impl Widths {
    fn of(
        layout: &DataLayout,
        spaces: &AddressSpaces,
    ) -> Self {
        let bytes = |space: u32| i64::from(layout.pointer(space).bits / 8);
        Self {
            near: bytes(spaces.near),
            far: bytes(spaces.far),
            segment: spaces.segment.map_or(bytes(spaces.near), bytes),
        }
    }

    fn of_relocation(
        &self,
        address: AddressKind,
    ) -> i64 {
        match address {
            AddressKind::Far => self.far,
            AddressKind::Segment => self.segment,
            _ => self.near,
        }
    }
}

/// A data object's relocations in order, each over zero bytes: its addend
/// is the whole offset.
fn relocations<'o>(
    object: &'o model::DataObject,
    widths: &Widths,
) -> Emit<Vec<&'o model::DataRelocation>> {
    let mut out: Vec<&model::DataRelocation> = object.relocations.iter().collect();
    out.sort_by_key(|one| one.at);
    let mut end = 0;
    for relocation in &out {
        let width = widths.of_relocation(relocation.address);
        let site = object
            .bytes
            .get(relocation.at as usize..(relocation.at + width) as usize)
            .ok_or("a relocation past its data")?;
        if relocation.at < end || site.iter().any(|&one| one != 0) {
            return Err("overlapping or pre-added relocations".to_owned());
        }
        end = relocation.at + width;
    }
    Ok(out)
}

/// The address space of a data object's global: far data's, a huge object's
/// too.
fn data_space(
    spaces: &AddressSpaces,
    address: AddressKind,
) -> u32 {
    if matches!(address, AddressKind::Far | AddressKind::Huge) { spaces.far } else { spaces.near }
}

/// A data object's global, its initializer set once every global exists;
/// an external `[n x i8]` when its type is refused.
fn declare_data(
    module: &mut Module,
    spaces: &AddressSpaces,
    object: &model::DataObject,
    ty: Option<TypeId>,
) -> GlobalId {
    let byte = module.context.types.int(8);
    let bytes = module.context.types.intern(Type::Array { element: byte, count: object.bytes.len() as u64 });
    let linkage = match (ty, object.linkage) {
        (None, _) | (Some(_), model::DataLinkage::External | model::DataLinkage::Exported) => Linkage::External,
        (Some(_), model::DataLinkage::Internal) if object.exposed => Linkage::External,
        (Some(_), model::DataLinkage::Internal) => Linkage::Internal,
        (Some(_), model::DataLinkage::Private) => Linkage::Private,
    };
    // An external one has no type to lay out, and is constant as declared.
    let constant = object.readonly && (ty.is_some() || object.linkage == model::DataLinkage::External);
    let variable = GlobalVariable {
        externally_initialized: false,
        ty: ty.unwrap_or(bytes),
        constant,
        initializer: None,
        align: None,
        align_if_free: None,
    };
    let global = add_unique(module, &object.name, |module, name| module.add_variable(name, variable.clone(), linkage));
    module.globals[global.0 as usize].address_space = data_space(spaces, object.address);
    if let (Some(segment), Some(name)) = (&object.segment, module.global(global).name.owned()) {
        module.sections.insert(name, segment.clone());
    }
    global
}

fn data_initializer(
    module: &mut Module,
    spaces: &AddressSpaces,
    widths: &Widths,
    object: &model::DataObject,
    size: i64,
    objects: &HashMap<i64, &model::DataObject>,
    data: &HashMap<i64, ConstantId>,
    code: &HashMap<i64, ConstantId>,
) -> ConstantId {
    let context = &mut module.context;
    let (byte, i16) = (context.types.int(8), context.types.int(16));
    let bytes = |context: &mut llrm_mir::Context, from: i64, to: i64| {
        let slice: Vec<u8> =
            (from as usize..to as usize).map(|at| object.bytes.get(at).map_or(0, |&one| one as u8)).collect();
        let ty = context.types.intern(Type::Array { element: byte, count: slice.len() as u64 });
        let kind = if slice.iter().all(|&one| one == 0) { ConstantKind::Zero } else { ConstantKind::Bytes(slice) };
        context.constant(Constant { ty, kind })
    };
    let mut members = Vec::new();
    let mut at = 0;
    for relocation in relocations(object, widths).expect("its type was laid out") {
        if relocation.at > at {
            members.push(bytes(context, at, relocation.at));
        }
        let (target, space) = if relocation.code {
            let target = code[&relocation.target];
            let space = match context.types.get(context.get(target).ty) {
                Type::Pointer(space) => *space,
                _ => spaces.far,
            };
            (target, space)
        } else {
            (data[&relocation.target], data_space(spaces, objects[&relocation.target].address))
        };
        let mut address = target;
        if relocation.addend != 0 {
            let ty = context.types.ptr(space);
            // The offset is as wide as the near pointer (the datalayout's), as
            // an address is.
            let offset = context.types.int(8 * widths.near as u32);
            let index = context.int(offset, i128::from(relocation.addend));
            let operands = vec![target, index];
            address = context.constant(Constant {
                ty,
                kind: ConstantKind::Expr(ConstantExpr::GetElementPtr {
                    source: byte,
                    inbounds: false,
                    nusw: false,
                    nuw: false,
                    operands,
                }),
            });
        }
        let cast = |context: &mut llrm_mir::Context, op, ty| {
            context.constant(Constant { ty, kind: ConstantKind::Expr(ConstantExpr::Cast { op, value: address }) })
        };
        let wanted = match relocation.address {
            AddressKind::Far => spaces.far,
            AddressKind::Segment => spaces.segment_space().expect("its type was laid out"),
            _ => space,
        };
        members.push(match (relocation.address, space) {
            (AddressKind::Near, far) if far == spaces.far && far != spaces.near => cast(context, CastOp::PtrToInt, i16),
            // Where code is apart from near data (segments), a near address of
            // it is its offset; flat code is near.
            (AddressKind::Near, _) if relocation.code && spaces.far != spaces.near => {
                cast(context, CastOp::PtrToInt, i16)
            }
            _ if wanted != space => {
                let ty = context.types.ptr(wanted);
                cast(context, CastOp::AddrSpaceCast, ty)
            }
            _ => address,
        });
        at = relocation.at + widths.of_relocation(relocation.address);
    }
    if members.is_empty() || size > at {
        members.push(bytes(context, at, size));
    }
    if members.len() == 1 {
        return members[0];
    }
    let fields = members.iter().map(|&one| context.get(one).ty).collect();
    let ty = context.types.intern(Type::Struct { fields, packed: true });
    context.constant(Constant { ty, kind: ConstantKind::Aggregate(members) })
}

/// `name`, or `name.N` for the least N free, as LLVM uniques names.
fn add_unique(
    module: &mut Module,
    name: &str,
    mut add: impl FnMut(&mut Module, &str) -> Emit<GlobalId>,
) -> GlobalId {
    std::iter::once(name.to_owned())
        .chain((1..).map(|n| format!("{name}.{n}")))
        .find_map(|one| add(module, &one).ok())
        .expect("some name is free")
}

fn function_type(
    types: &mut Types,
    returns: TypeId,
    parameters: Vec<TypeId>,
) -> TypeId {
    types.intern(Type::Function { returns, parameters, variadic: false })
}

/// The calling convention and code address space an ABI gives: BASIC's
/// when the callee pops its arguments, C's when the caller does; a far
/// procedure's code in address space 1, as its pointers are.
fn convention(
    spaces: &AddressSpaces,
    cleanup: model::StackCleanup,
    distance: model::CallDistance,
    named: Option<&str>,
) -> Emit<(u32, u32)> {
    let convention = match (named, cleanup) {
        // The target's own, by the `cc` its description gives it.
        (Some(name), _) => llrm_mir::opcode::CONVENTIONS
            .iter()
            .find(|(spelled, _)| spelled.strip_suffix("cc") == Some(name))
            .map(|(_, number)| *number)
            .ok_or_else(|| format!("no calling convention {name:?}"))?,
        (None, model::StackCleanup::Callee) => llrm_mir::opcode::BASIC,
        (None, model::StackCleanup::Caller) => 0,
    };
    let space = match distance {
        model::CallDistance::Near => spaces.near,
        model::CallDistance::Far | model::CallDistance::Any => spaces.far,
        // Entered with the flags pushed and left by iret, as LLVM's x86_intrcc.
        model::CallDistance::Interrupt => return Ok((llrm_mir::opcode::X86_INTR, spaces.far)),
    };
    Ok((convention, space))
}

/// The string attribute of each argument, by position, that is passed in memory
/// or is where a struct result goes.
fn argument_classes(
    memory: &[i64],
    result_pointer: Option<i64>,
) -> Vec<(usize, Attribute)> {
    let attribute = |value: &str| Attribute::Str(llrm_mir::opcode::ARGUMENT.into(), Some(value.to_owned()));
    memory
        .iter()
        .map(|&at| (at as usize, attribute(llrm_mir::opcode::MEMORY)))
        .chain(result_pointer.map(|at| (at as usize, attribute(llrm_mir::opcode::RESULT_POINTER))))
        .collect()
}

/// The position of the `byval` parameter `place` is the bytes of: its symbol is
/// the parameter, the pointer to the caller's copy.
fn byval_home_at(
    function: &model::Function,
    place: &model::Place,
) -> Option<usize> {
    let abi = function.abi.as_ref()?;
    function.parameters.iter().position(|&one| one == place.symbol).filter(|&at| abi.byval.contains(&(at as i64)))
}

fn byval_home(
    function: &model::Function,
    place: &model::Place,
) -> bool {
    byval_home_at(function, place).is_some()
}

/// `byval([bytes x i8])` for each of `positions`: the aggregate its pointer
/// argument stands for.
fn byval_attributes(
    types: &mut Types,
    positions: &[i64],
    bytes: &[i64],
) -> Vec<(usize, Attribute)> {
    let byte = types.int(8);
    positions
        .iter()
        .zip(bytes)
        .map(|(&at, &count)| {
            (
                at as usize,
                Attribute::Type("byval".into(), types.intern(Type::Array { element: byte, count: count as u64 })),
            )
        })
        .collect()
}

/// The parameter `function`'s floating result is stored through and
/// returned in its place, where its ABI has one.
fn result_destination(
    tables: &Tables,
    function: &model::Function,
) -> Option<usize> {
    let values: HashMap<i64, i64> = function.values.iter().map(|one| (one.id, one.r#type)).collect();
    let parameters: Vec<&model::Type> = function.parameters.iter().map(|one| tables.types[&values[one]]).collect();
    function.abi.as_ref()?.result_destination(tables.types[&function.result_type], &parameters)
}

/// `global`, now a function of `convention` in code address space `space`.
fn place_function(
    module: &mut Module,
    global: GlobalId,
    (convention, space): (u32, u32),
) {
    let one = &mut module.globals[global.0 as usize];
    one.address_space = space;
    let llrm_mir::GlobalKind::Function(function) = &mut one.kind else { unreachable!("a function") };
    function.calling_convention = convention;
}

/// A defined function, far and C's unless its ABI says otherwise.
fn declare(
    module: &mut Module,
    tables: &Tables,
    function: &model::Function,
) -> Emit<(GlobalId, u32)> {
    let values: HashMap<i64, i64> = function.values.iter().map(|one| (one.id, one.r#type)).collect();
    let types = &mut module.context.types;
    // An interrupt handler is given the registers it saved, as LLVM's
    // x86_intrcc its frame.
    let parameters: Vec<TypeId> = match interrupted(function) {
        true => vec![types.ptr(0)],
        false => function
            .parameters
            .iter()
            .map(|one| value_type(types, &tables.spaces, tables.types[&values[one]]))
            .collect::<Emit<_>>()?,
    };
    if function.abi.as_ref().is_some_and(|abi| abi.float_return == model::FloatReturn::Address)
        && tables.types[&function.result_type].kind == model::TypeKind::Float
    {
        return Err(format!(
            "{}: a floating result returned as its address, which only a caller of Microsoft C's is",
            function.name
        ));
    }
    let returns = match result_destination(tables, function) {
        Some(at) => parameters[at],
        None => value_type(types, &tables.spaces, tables.types[&function.result_type])?,
    };
    let variadic = function.abi.as_ref().is_some_and(|abi| abi.variadic);
    let ty = types.intern(Type::Function { returns, parameters, variadic });
    let linkage = match function.linkage {
        model::FunctionLinkage::Internal => Linkage::Internal,
        model::FunctionLinkage::External => Linkage::External,
    };
    let abi = match &function.abi {
        Some(abi) => convention(&tables.spaces, abi.cleanup, abi.distance, abi.convention.as_deref())?,
        None => (0, tables.spaces.far),
    };
    let global = module.add_function(function.linked(), ty, linkage)?;
    place_function(module, global, abi);
    let byval = function
        .abi
        .as_ref()
        .map(|abi| byval_attributes(&mut module.context.types, &abi.byval, &abi.byval_bytes))
        .unwrap_or_default();
    if let (Some(model_abi), llrm_mir::GlobalKind::Function(placed)) =
        (&function.abi, &mut module.globals[global.0 as usize].kind)
    {
        for (index, class) in argument_classes(&model_abi.memory, model_abi.result_pointer).into_iter().chain(byval) {
            placed.parameter_attrs.get_mut(index).ok_or("a parameter class of no parameter")?.push(class);
        }
    }
    if function.abi.as_ref().is_some_and(|abi| abi.distance == model::CallDistance::Any) {
        if let llrm_mir::GlobalKind::Function(placed) = &mut module.globals[global.0 as usize].kind {
            placed.attrs.push(Attribute::Flag(llrm_mir::callgraph::NEAR_CODE.into()));
        }
    }
    Ok((global, abi.0))
}

/// A stated fact as its MIR carrier: the one place a fact becomes MIR. A
/// routine's or a parameter's is an attribute of its declaration; an
/// instruction's is its flags, made with the instruction.
fn lower_fact(
    module: &mut Module,
    tables: &Tables,
    hir: &model::Module,
    declared: &HashMap<i64, GlobalId>,
    data: &HashMap<i64, GlobalId>,
    stated: &Stated,
) -> Emit<()> {
    let attribute = || {
        stated
            .fact
            .attribute()
            .ok_or_else(
                || format!(
                    "{} is an instruction flag, not of a {}",
                    stated.fact.key(),
                    Subject::kind_key(stated.subject.kind())
                ),
            )
    };
    let (global, parameter) = match stated.subject {
        // A call's arguments' facts are attributes of the call, made with it.
        // Made at the accesses they reach.
        Subject::Instruction { .. }
        | Subject::Operand { .. }
        | Subject::Terminator { .. }
        | Subject::Place { .. }
        | Subject::Field { .. } => return Ok(()),
        Subject::Object(id) => {
            let Some(&global) = data.get(&id) else { return Ok(()) };
            let llrm_mir::GlobalKind::Variable(variable) = &mut module.globals[global.0 as usize].kind else {
                return Err("a fact of a data object that is no variable".to_owned());
            };
            return match stated.fact {
                Fact::Align(bytes) => {
                    variable.align = Some(bytes);
                    Ok(())
                }
                other => Err(format!("{} is not lowered for a data object", other.key())),
            };
        }
        Subject::Param { function, index } => match declared.get(&function) {
            Some(&global) => (global, Some(index)),
            None => return Ok(()),
        },
        Subject::Function(id) => match declared.get(&id) {
            Some(&global) => (global, None),
            None => return Err("a fact of no function".to_owned()),
        },
        Subject::Callable(id) => {
            let callable = hir.callables.iter().find(|one| one.id == id).ok_or("a fact of no callable")?;
            // A routine the module never calls has no declaration to carry it.
            let Some(&reference) = tables.callees.get(&callable.name) else { return Ok(()) };
            let llrm_mir::ConstantKind::Global(global) = module.context.get(reference).kind else {
                return Err(format!("{}: a callee that is no function", callable.name));
            };
            (global, None)
        }
    };
    let llrm_mir::GlobalKind::Function(function) = &mut module.globals[global.0 as usize].kind else {
        return Err("a fact of what is no function".to_owned());
    };
    let Type::Function { returns, parameters, .. } = module.context.types.get(function.ty).clone() else {
        return Err("a fact of a function with no function type".to_owned());
    };
    // What the fact bounds, when it is a range or states of a result.
    let subject_type = match parameter {
        Some(index) => *parameters.get(index as usize).ok_or("a fact of no parameter")?,
        None => returns,
    };
    let attrs = match (parameter, stated.fact.of_result()) {
        (Some(index), _) => function.parameter_attrs.get_mut(index as usize).ok_or("a fact of no parameter")?,
        (None, true) => &mut function.return_attrs,
        (None, false) => &mut function.attrs,
    };
    let attribute = match module.context.types.int_bits(subject_type) {
        Some(bits) => match stated.fact.typed_attribute(subject_type, bits) {
            Some(typed) => typed,
            None => attribute()?,
        },
        None => attribute()?,
    };
    if !attrs.contains(&attribute) {
        attrs.push(attribute);
    }
    Ok(())
}

/// Local places that overlap, since they share their bytes: one alloca.
struct FrameGroup<'h> {
    start: i64,
    size: i64,
    places: Vec<&'h model::Place>,
    ty: TypeId,
}

fn frame_groups<'h>(
    types: &mut Types,
    tables: &Tables<'h>,
    function: &'h model::Function,
) -> Emit<Vec<FrameGroup<'h>>> {
    let mut locals: Vec<(i64, i64, &model::Place)> = function
        .places
        .iter()
        .filter(|one| one.storage == Storage::Local)
        .map(|one| (one.offset, one.offset + one.extent.unwrap_or(tables.types[&one.r#type].width), one))
        .collect();
    locals.sort_by_key(|&(start, end, place)| (start, end, place.id));
    let mut spans: Vec<(i64, i64, Vec<&model::Place>)> = Vec::new();
    for (start, end, place) in locals {
        match spans.last_mut() {
            Some(span) if start < span.1 => {
                span.1 = span.1.max(end);
                span.2.push(place);
            }
            _ => spans.push((start, end, vec![place])),
        }
    }
    spans
        .into_iter()
        .map(|(start, end, places)| {
            let ty = match places[..] {
                [place] => stored_type(types, &tables.spaces, tables.types[&place.r#type])?,
                _ => {
                    let byte = types.int(8);
                    types.intern(Type::Array { element: byte, count: (end - start) as u64 })
                }
            };
            Ok(FrameGroup { start, size: end - start, places, ty })
        })
        .collect()
}

/// The places of `function` some instruction may write: every place an
/// instruction names, but as the operand an `Op::Load` or `Op::Copy` reads.
fn written_places(function: &model::Function) -> HashSet<i64> {
    let mut written = HashSet::default();
    let named = |operand: &Operand, written: &mut HashSet<i64>| match operand {
        Operand::PlaceRef(one) => {
            written.insert(one.place);
        }
        Operand::ArrayElement(one) => {
            written.insert(one.place);
        }
        Operand::ProjectedPlace(one) => {
            written.insert(one.place);
        }
        _ => {}
    };
    for block in &function.blocks {
        for one in &block.instructions {
            let read_only = matches!(one.op, Op::Load | Op::Copy);
            for (at, operand) in one.operands.iter().enumerate() {
                if !(read_only && at == 0) {
                    named(operand, &mut written);
                }
            }
            if one.callee.is_some() || one.asm.is_some() {
                one.operands.iter().for_each(|operand| named(operand, &mut written));
            }
        }
    }
    written
}

/// The frame groups an error handler can read, by index: those live at a
/// statement RESUME or RESUME NEXT continues at (the statement a call may
/// raise in, and the one after it) or at a handler of the function, and those
/// something may write through an address. A group a statement makes and
/// reads before the next begins is in none: the runtime enters the handler
/// with nothing restored, and RESUME starts a statement afresh. None where
/// the groups cannot be told (a place read as a whole).
fn resumable_groups(
    function: &model::Function,
    groups: &[FrameGroup<'_>],
    statements: &[model::Statement],
    handlers: &[i64],
) -> Option<HashSet<usize>> {
    let group_of: HashMap<i64, usize> = groups
        .iter()
        .enumerate()
        .flat_map(|(at, group)| group.places.iter().map(move |place| (place.id, at)))
        .collect();
    let single: Vec<bool> = groups.iter().map(|group| group.places.len() == 1).collect();
    let rows = handling::numbered(statements, function.id);
    // The group a place operand reads or writes, and whether the whole of it.
    let named = |operand: &Operand| -> Option<(usize, bool)> {
        match operand {
            Operand::PlaceRef(one) => group_of.get(&one.place).map(|at| (*at, single[*at])),
            Operand::ArrayElement(one) => group_of.get(&one.place).map(|at| (*at, false)),
            Operand::ProjectedPlace(one) => group_of.get(&one.place).map(|at| (*at, false)),
            _ => None,
        }
    };
    let mut escaped: HashSet<usize> = HashSet::default();
    // Per block: the groups read before the block writes them, and those it
    // writes whole.
    let mut used: HashMap<i64, HashSet<usize>> = HashMap::default();
    let mut killed: HashMap<i64, HashSet<usize>> = HashMap::default();
    for block in &function.blocks {
        let (mut read, mut wrote): (HashSet<usize>, HashSet<usize>) = Default::default();
        for one in &block.instructions {
            let reads = |operand: &Operand, read: &mut HashSet<usize>, wrote: &HashSet<usize>| {
                if let Some((at, _)) = named(operand) {
                    if !wrote.contains(&at) {
                        read.insert(at);
                    }
                }
            };
            match one.op {
                Op::Load | Op::Copy => one.operands.iter().for_each(|operand| reads(operand, &mut read, &wrote)),
                Op::Store if one.callee.is_none() && one.asm.is_none() && one.operands.len() == 2 => {
                    reads(&one.operands[1], &mut read, &wrote);
                    if let Some((at, whole)) = named(&one.operands[0]) {
                        if whole && matches!(one.operands[0], Operand::PlaceRef(_)) {
                            wrote.insert(at);
                        } else if !wrote.contains(&at) {
                            // Part of a group: what is not written stays read.
                            read.insert(at);
                        }
                    }
                }
                _ => {
                    for operand in &one.operands {
                        if let Some((at, _)) = named(operand) {
                            escaped.insert(at);
                        }
                    }
                }
            }
        }
        for operand in &block.terminator.operands {
            if let Some((at, _)) = named(operand) {
                if !wrote.contains(&at) {
                    read.insert(at);
                }
            }
        }
        used.insert(block.id, read);
        killed.insert(block.id, wrote);
    }
    // Live into each block, to a fixpoint.
    let mut live_in: HashMap<i64, HashSet<usize>> =
        function.blocks.iter().map(|one| (one.id, used[&one.id].clone())).collect();
    loop {
        let mut changed = false;
        for block in function.blocks.iter().rev() {
            let mut now = used[&block.id].clone();
            let after = block.terminator.targets.iter().chain(block.terminator.cases.iter().map(|(_, target)| target));
            for target in after {
                for at in live_in.get(target)? {
                    if !killed[&block.id].contains(at) {
                        now.insert(*at);
                    }
                }
            }
            if now.len() != live_in[&block.id].len() {
                live_in.insert(block.id, now);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // Where RESUME continues: the statement a call may raise in, and the next.
    let mut targets: Vec<i64> = handlers.to_vec();
    let mut raising = vec![false; rows.len()];
    for one in function.blocks.iter().flat_map(|block| &block.instructions) {
        if one.callee.is_some() || matches!(
            one.op,
            Op::Div | Op::Rem | Op::Udiv | Op::Urem | Op::Divmod | Op::Udivmod
        )
        {
            if let Some(row) = rows.partition_point(|row| row.instruction <= one.id).checked_sub(1) {
                raising[row] = true;
            }
        }
    }
    for (row, _) in raising.iter().enumerate().filter(|(_, raises)| **raises) {
        targets.push(rows[row].block);
        targets.push(rows[(row + 1).min(rows.len() - 1)].block);
    }
    let mut needed = escaped;
    for target in targets {
        needed.extend(live_in.get(&target)?.iter().copied());
    }
    Some(needed)
}

/// The memset a zeroed aggregate local calls.
const MEMSET: &str = "llvm.memset.p0.i16";

/// The memcpy of bytes from a pointer in address space `from` to one in `to`.
fn memcpy_name(
    to: u32,
    from: u32,
) -> String {
    format!("llvm.memcpy.p{to}.p{from}.i16")
}

fn memcpy_type(
    types: &mut Types,
    to: u32,
    from: u32,
) -> TypeId {
    let (void, to, from, size, flag) = (types.void(), types.ptr(to), types.ptr(from), types.int(16), types.int(1));
    function_type(types, void, vec![to, from, size, flag])
}

/// The address space the pointer to `operand`'s place is in.
fn place_space(
    module: &mut Module,
    tables: &Tables,
    function: &model::Function,
    operand: &model::Operand,
) -> Emit<u32> {
    let place = |module: &Module, id: i64| -> Emit<u32> {
        let place = function.places.iter().find(|one| one.id == id).ok_or("a copy of an unknown place")?;
        match place.storage {
            Storage::Local | Storage::Parameter => Ok(0),
            _ if tables.huge.contains(&place.symbol) => tables.spaces.huge_space(),
            _ => match module.context.types.get(module.context.get(tables.data[&place.symbol]).ty) {
                Type::Pointer(space) => Ok(*space),
                _ => Err("a data object that is no pointer".to_owned()),
            },
        }
    };
    let held = |module: &mut Module, value: i64| -> Emit<u32> {
        let typed = function.values.iter().find(|one| one.id == value).ok_or("a copy through an unknown value")?.r#type;
        let ty = value_type(&mut module.context.types, &tables.spaces, tables.types[&typed])?;
        match module.context.types.get(ty) {
            Type::Pointer(space) => Ok(*space),
            _ => Err("a copy through a value that is no pointer".to_owned()),
        }
    };
    match operand {
        model::Operand::PlaceRef(one) => place(module, one.place),
        model::Operand::ArrayElement(one) => place(module, one.place),
        model::Operand::ProjectedPlace(one) => place(module, one.place),
        model::Operand::IndirectPlace(one) => held(module, one.base),
        model::Operand::DescriptorPlace(one) => held(module, one.base),
        _ => Err("a copy of what is no place".to_owned()),
    }
}

/// What a scope's markers call: the lifetime of a local's bytes begins or ends.
const LIFETIMES: [(Op, &str); 2] =
    [(Op::LifetimeStart, "llvm.lifetime.start.p0"), (Op::LifetimeEnd, "llvm.lifetime.end.p0")];

fn lifetime_type(types: &mut Types) -> TypeId {
    let (void, pointer, size) = (types.void(), types.ptr(0), types.int(64));
    function_type(types, void, vec![size, pointer])
}

fn memset_type(types: &mut Types) -> TypeId {
    let (void, pointer, byte, size, flag) = (types.void(), types.ptr(0), types.int(8), types.int(16), types.int(1));
    function_type(types, void, vec![pointer, byte, size, flag])
}

/// Declares what `function` calls or names outside the module: runtime
/// routines, typed as the first call gives them, and external places.
fn declare_outside(
    module: &mut Module,
    tables: &mut Tables,
    function: &model::Function,
    index: &FunctionIndex,
) -> Emit<()> {
    let FunctionIndex { values, places, sites } = index;
    if function.error_handler.is_some() && !function.error_handler_local {
        // The module handler run to the module's end raises "No RESUME".
        declare_runtime(module, tables, handling::RAISE, 1)?;
    }
    for place in &function.places {
        if !matches!(place.storage, Storage::Local | Storage::Parameter) && !tables.data.contains_key(&place.symbol) {
            let ty = stored_type(&mut module.context.types, &tables.spaces, tables.types[&place.r#type])?;
            let variable = GlobalVariable {
                externally_initialized: false,
                ty,
                constant: false,
                initializer: None,
                align: None,
                align_if_free: None,
            };
            let global = add_unique(module, &place.name, |module, name| {
                module.add_variable(name, variable.clone(), Linkage::External)
            });
            let reference = module.reference(global);
            tables.data.insert(place.symbol, reference);
        }
    }
    for (op, name) in LIFETIMES {
        if !tables.callees.contains_key(name)
            && function.blocks.iter().any(|block| block.instructions.iter().any(|one| one.op == op))
        {
            let ty = lifetime_type(&mut module.context.types);
            let global = module.add_function(name, ty, Linkage::External)?;
            let reference = module.reference(global);
            tables.callees.insert(name.to_owned(), reference);
        }
    }
    for instruction in
        function.blocks.iter().flat_map(|block| &block.instructions).filter(|one| one.op == Op::CopyBytes)
    {
        let to = place_space(module, tables, function, &instruction.operands[0])?;
        let from = place_space(module, tables, function, &instruction.operands[1])?;
        let name = memcpy_name(to, from);
        if !tables.callees.contains_key(&name) {
            let ty = memcpy_type(&mut module.context.types, to, from);
            let global = module.add_function(&name, ty, Linkage::External)?;
            let reference = module.reference(global);
            tables.callees.insert(name, reference);
        }
    }
    if tables.zeroed.contains(&function.id) && !tables.callees.contains_key(MEMSET) {
        let groups = frame_groups(&mut module.context.types, tables, function)?;
        if groups.iter().any(|group| {
            !matches!(
                module.context.types.get(group.ty),
                Type::Int(_) | Type::Float(_) | Type::Pointer(_)
            )
        }) {
            let ty = memset_type(&mut module.context.types);
            let global = module.add_function(MEMSET, ty, Linkage::External)?;
            let reference = module.reference(global);
            tables.callees.insert(MEMSET.to_owned(), reference);
        }
    }
    if !interrupted(function)
        && function.places.iter().any(|one| one.storage == Storage::Parameter && !byval_home(function, one))
        && !tables.callees.contains_key(VA_START)
    {
        let types = &mut module.context.types;
        let (void, pointer) = (types.void(), types.ptr(0));
        let ty = function_type(types, void, vec![pointer]);
        let global = module.add_function(VA_START, ty, Linkage::External)?;
        let reference = module.reference(global);
        tables.callees.insert(VA_START.to_owned(), reference);
    }
    for instruction in function.blocks.iter().flat_map(|one| &one.instructions) {
        if let (Some(operand), Some(result)) = (instruction.operands.first(), instruction.results.first())
            && names_intrinsic(instruction.op)
        {
            let types = &mut module.context.types;
            let from = value_type(types, &tables.spaces, tables.types[&operand_type(operand, &values, &places)]);
            let to = value_type(types, &tables.spaces, tables.types[&values[result]]);
            if let (Ok(from), Ok(to)) = (from, to)
                && let Some((name, parameters)) = intrinsic(types, instruction.op, from, to)
                    .map(|name| (name, vec![from]))
                    .or_else(|| fixed(types, instruction.op, from))
                    .or_else(|| {
                        ptrdiff(types, from, to)
                            .filter(|_| instruction.op == Op::PtrDiff)
                            .map(|name| (name, vec![from, from]))
                    })
                && let Entry::Vacant(slot) = tables.callees.entry(name)
            {
                let ty = function_type(types, to, parameters);
                let global = module.add_function(slot.key(), ty, Linkage::External)?;
                slot.insert(module.reference(global));
            }
        }
        if instruction.op == Op::Concat
            && tables.spaces.segment_space().is_err()
            && !tables.callees.contains_key(REAL_ADDRESS)
            && let Ok(to) =
                value_type(&mut module.context.types, &tables.spaces, tables.types[&values[&instruction.results[0]]])
            && let Type::Pointer(space) = *module.context.types.get(to)
            && let pointer_bits = tables.layout.pointer(space).bits
            && tables.hosted
        {
            let wide = module.context.types.int(pointer_bits);
            let ty = function_type(&mut module.context.types, to, vec![wide]);
            let global = module.add_function(REAL_ADDRESS, ty, Linkage::External)?;
            let reference = module.reference(global);
            tables.callees.insert(REAL_ADDRESS.to_owned(), reference);
        }
        if instruction.op == Op::TruncateChecked
            && let (Some(operand), Some(result)) = (instruction.operands.first(), instruction.results.first())
        {
            let types = &mut module.context.types;
            let from = value_type(types, &tables.spaces, tables.types[&operand_type(operand, &values, &places)]);
            let to = value_type(types, &tables.spaces, tables.types[&values[result]]);
            let signed = tables.types[&values[result]].signed != Some(false);
            if let (Ok(from), Ok(to)) = (from, to)
                && let Some((name, returns)) = checked_conversion(types, from, to, signed)
                && let Entry::Vacant(slot) = tables.callees.entry(name)
            {
                let ty = function_type(types, returns, vec![from]);
                let global = module.add_function(slot.key(), ty, Linkage::External)?;
                slot.insert(module.reference(global));
            }
        }
        if instruction.op == Op::Assume {
            let types = &mut module.context.types;
            let (void, i1) = (types.void(), types.int(1));
            if let Entry::Vacant(slot) = tables.callees.entry(ASSUME.to_owned()) {
                let ty = function_type(types, void, vec![i1]);
                let global = module.add_function(slot.key(), ty, Linkage::External)?;
                slot.insert(module.reference(global));
            }
        }
        if let Some(called) = called(instruction.op) {
            let types = &mut module.context.types;
            let hir = |operand| tables.types[&operand_type(operand, &values, &places)];
            let (parameters, returns) = called_type(
                types,
                &tables.spaces,
                instruction.operands.iter().map(hir).collect(),
                instruction.results.first().map(|one| tables.types[&values[one]]),
            )?;
            let name = called_name(types, called, parameters.last().copied(), returns);
            if let Entry::Vacant(slot) = tables.callees.entry(name) {
                let ty = function_type(types, returns, parameters);
                let global = module.add_function(slot.key(), ty, Linkage::External)?;
                slot.insert(module.reference(global));
            }
        }
        if let Some(asm) = &instruction.asm {
            let types = &mut module.context.types;
            let parameters: Vec<TypeId> = instruction
                .operands
                .iter()
                .map(|operand| {
                    value_type(types, &tables.spaces, tables.types[&operand_type(operand, &values, &places)])
                })
                .collect::<Emit<_>>()?;
            let fields: Vec<TypeId> = instruction
                .results
                .iter()
                .map(|result| value_type(types, &tables.spaces, tables.types[&values[result]]))
                .collect::<Emit<_>>()?;
            let name = asm_name(asm);
            if let Entry::Vacant(slot) = tables.callees.entry(name) {
                let returns = asm_returns(types, fields);
                let ty = function_type(types, returns, parameters);
                let global = module.add_function(slot.key(), ty, Linkage::External)?;
                slot.insert(module.reference(global));
            }
        }
        let Some(callee) =
            instruction.callee.as_deref().filter(|_| instruction.op == Op::Call || three_way(instruction.op).is_some())
        else {
            continue;
        };
        if handling::resumes(callee) {
            // A RESUME fallen into raises its error as ERROR does.
            declare_runtime(module, tables, handling::RAISE, 1)?;
        }
        if handling::owns(callee) {
            continue;
        }
        let abi = match sites.get(&instruction.id).copied() {
            Some(site) => {
                let abi = convention(&tables.spaces, site.cleanup, site.distance, site.convention.as_deref())?;
                passed(site, instruction.operands.len())
                    .ok_or_else(|| format!("a call to {callee} pushing {:?}", site.order))?;
                abi
            }
            None => (0, tables.spaces.far),
        };
        if tables.callees.contains_key(callee) {
            if tables.conventions.get(callee) != Some(&abi.0) {
                return Err(format!("calls to {callee} by two conventions"));
            }
            continue;
        }
        let types = &mut module.context.types;
        let site = sites.get(&instruction.id).copied();
        let order = site
            .and_then(|site| passed(site, instruction.operands.len()))
            .unwrap_or_else(|| (0..instruction.operands.len()).collect());
        let parameters: Vec<TypeId> = order
            .iter()
            .map(|&one| {
                value_type(
                    types,
                    &tables.spaces,
                    tables.types[&operand_type(&instruction.operands[one], &values, &places)],
                )
            })
            .collect::<Emit<_>>()?;
        let answer = site
            .map_or(Answer::Value, |site| answer(site, &instruction.results, |result| tables.types[&values[&result]]));
        let returns = match instruction.results[..] {
            // A comparison's callee returns the sign of the first against the
            // second.
            [_] if three_way(instruction.op).is_some() => types.int(16),
            [_] if answer == Answer::Through => *parameters.last().ok_or("a floating result with no destination")?,
            [_] if answer == Answer::Address => types.ptr(0),
            [result] => value_type(types, &tables.spaces, tables.types[&values[&result]])?,
            [] => types.void(),
            // Answered in several registers: one aggregate, as LLVM returns
            // them.
            ref results => {
                let fields = results
                    .iter()
                    .map(|result| value_type(types, &tables.spaces, tables.types[&values[result]]))
                    .collect::<Emit<_>>()?;
                types.intern(Type::Struct { fields, packed: false })
            }
        };
        let ty = function_type(types, returns, parameters);
        let name = if tables.callables.contains_key(callee) { callee.to_owned() } else { format!("{RUNTIME}{callee}") };
        let global = module.add_function(&name, ty, Linkage::External)?;
        place_function(module, global, abi);
        // A string comparison's callee answers a three-way compare: its
        // result's sign says which is greater, not how often.
        if three_way(instruction.op).is_some()
            && let llrm_mir::GlobalKind::Function(function) = &mut module.globals[global.0 as usize].kind
            && let Some(attribute) = llrm_mir::facts::Fact::ThreeWayCompare.attribute()
        {
            function.attrs.push(attribute);
        }
        let reference = module.reference(global);
        tables.callees.insert(callee.to_owned(), reference);
        tables.conventions.insert(callee.to_owned(), abi.0);
    }
    Ok(())
}

/// The runtime routine `name`, far and cleaning up its `words` word
/// arguments, returning nothing, where the module does not declare it yet:
/// one the ON ERROR lowering calls where the HIR does not.
fn declare_runtime(
    module: &mut Module,
    tables: &mut Tables,
    name: &str,
    words: usize,
) -> Emit<()> {
    if tables.callees.contains_key(name) {
        return Ok(());
    }
    let abi = convention(&tables.spaces, model::StackCleanup::Callee, model::CallDistance::Far, None)?;
    let types = &mut module.context.types;
    let (void, word) = (types.void(), types.int(16));
    let ty = function_type(types, void, vec![word; words]);
    let global = module.add_function(&format!("{RUNTIME}{name}"), ty, Linkage::External)?;
    place_function(module, global, abi);
    tables.callees.insert(name.to_owned(), module.reference(global));
    tables.conventions.insert(name.to_owned(), abi.0);
    Ok(())
}

/// A call's operands in the order its arguments are passed: as `site`
/// pushes them, BASIC's first pushed first and C's last pushed first, so the
/// convention's own order pushes them as the site does. None where `order`
/// is no permutation of the operands.
fn passed(
    site: &model::CallAbi,
    count: usize,
) -> Option<Vec<usize>> {
    let mut order: Vec<usize> = site.order.iter().map(|&one| usize::try_from(one).ok()).collect::<Option<_>>()?;
    let mut sorted = order.clone();
    sorted.sort_unstable();
    if sorted != (0..count).collect::<Vec<_>>() {
        return None;
    }
    if site.cleanup == model::StackCleanup::Caller {
        order.reverse();
    }
    Some(order)
}

/// The intrinsic a HIR instruction from a `from` to a `to` calls, if any:
/// a float function, or a float converted to an integer, which rounds as
/// the machine's default mode does, to nearest, ties to even.
pub(crate) fn intrinsic(
    types: &Types,
    op: Op,
    from: TypeId,
    to: TypeId,
) -> Option<String> {
    let float = match types.get(from) {
        Type::Float(FloatKind::Float) => "f32",
        Type::Float(FloatKind::Double) => "f64",
        Type::Float(FloatKind::X86Fp80) => "f80",
        _ => return None,
    };
    let function = match op {
        Op::Convert => return types.int_bits(to).map(|bits| format!("llvm.lrint.i{bits}.{float}")),
        Op::Fabs => "fabs",
        Op::Fsqrt => "sqrt",
        Op::Fsin => "sin",
        Op::Fcos => "cos",
        Op::Fatan => "atan",
        Op::Flog2 => "log2",
        Op::Fexp2 => "exp2",
        Op::Fln => "log",
        Op::Fexp => "exp",
        Op::Fround => "rint",
        _ => return None,
    };
    Some(format!("llvm.{function}.{float}"))
}

/// The ops `intrinsic`, `fixed` and `ptrdiff` can name a callee for: the rest
/// need no value type worked out to find that out.
pub(crate) fn names_intrinsic(op: Op) -> bool {
    matches!(
        op,
        Op::Convert
            | Op::Fabs
            | Op::Fsqrt
            | Op::Fsin
            | Op::Fcos
            | Op::Fatan
            | Op::Flog2
            | Op::Fexp2
            | Op::Fln
            | Op::Fexp
            | Op::Fround
            | Op::FixedMul
            | Op::FixedDiv
            | Op::PtrDiff
    )
}

/// The intrinsic that answers the bytes between two pointers of one type
/// into an object, as an integer of `to`'s width.
pub(crate) fn ptrdiff(
    types: &Types,
    from: TypeId,
    to: TypeId,
) -> Option<String> {
    let Type::Pointer(space) = types.get(from) else { return None };
    Some(format!("llrm.ia16.ptrdiff.i{}.p{space}", types.int_bits(to)?))
}

/// The fixed-point intrinsic a HIR instruction on `ty` calls, and its
/// parameters: the two operands and the fraction's bits.
pub(crate) fn fixed(
    types: &mut Types,
    op: Op,
    ty: TypeId,
) -> Option<(String, Vec<TypeId>)> {
    let name = match op {
        Op::FixedMul => "llvm.smul.fix",
        Op::FixedDiv => "llvm.sdiv.fix",
        _ => return None,
    };
    let bits = types.int_bits(ty)?;
    Some((format!("{name}.i{bits}"), vec![ty, ty, types.int(32)]))
}

/// How a call's result comes back: as the value; as the address of the
/// destination the call passes last; or as the address of the callee's copy.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    Value,
    Through,
    Address,
}

/// How `site`'s one floating result, typed as `hir_type` says, comes back.
fn answer<'t>(
    site: &model::CallAbi,
    results: &[i64],
    hir_type: impl Fn(i64) -> &'t model::Type,
) -> Answer {
    match results {
        [result] if site.returns_through(hir_type(*result)) => Answer::Through,
        [result] if site.returns_address(hir_type(*result)) => Answer::Address,
        _ => Answer::Value,
    }
}

/// Whether an interrupt enters `function`.
fn interrupted(function: &model::Function) -> bool {
    function.abi.as_ref().is_some_and(|abi| abi.distance == model::CallDistance::Interrupt)
}

/// A routine that may return twice, LLVM's attribute: not a fact, since
/// dropping it changes what the code means.
pub const RETURNS_TWICE: &str = "returns_twice";

/// What the language promises holds, LLVM's intrinsic.
const ASSUME: &str = "llvm.assume";
/// The runtime routine that places a byte of the PC's low memory on a 64-bit
/// host.
const REAL_ADDRESS: &str = "B$REAL";

/// Where a variadic function's variadic arguments start, stored in a list.
const VA_START: &str = "llvm.va_start.p0";

/// The target intrinsic a HIR instruction is a call of, its operands the
/// arguments: an I/O port's.
fn called(op: Op) -> Option<&'static str> {
    const CALLED: [(Op, &str); 2] = [(Op::PortIn, "llrm.ia16.in"), (Op::PortOut, "llrm.ia16.out")];
    CALLED.iter().find(|&&(one, _)| one == op).map(|&(_, name)| name)
}

/// The intrinsic a HIR inline block is a call of, named by its bytes and
/// registers: it reaches memory only if it declares it.
fn asm_name(asm: &model::Asm) -> String {
    llrm_mir::intrinsics::asm_name(&llrm_mir::intrinsics::AsmBlock {
        bits: 16,
        code: asm.code.iter().map(|&byte| byte as u8).collect(),
        inputs: asm.inputs.clone(),
        outputs: asm.outputs.clone(),
        clobbers: asm.clobbers.clone(),
        memory: asm.memory,
        fixups: asm
            .fixups
            .iter()
            .map(|one| llrm_mir::intrinsics::AsmFixup {
                at: one.at as usize,
                kind: one.kind.clone(),
                addend: one.addend,
            })
            .collect(),
    })
}

/// What a block answers: nothing, its one register's value, or each as a field.
/// `llvm.experimental.fp{to}{s,u}i.checked`'s name and signature for a float
/// `from` taken to the integer `to`: `{ to, i1 }`.
fn checked_conversion(
    types: &mut Types,
    from: TypeId,
    to: TypeId,
    signed: bool,
) -> Option<(String, TypeId)> {
    let float = match types.get(from) {
        Type::Float(FloatKind::Float) => "f32",
        Type::Float(FloatKind::Double) => "f64",
        Type::Float(FloatKind::X86Fp80) => "f80",
        _ => return None,
    };
    let bits = types.int_bits(to)?;
    let flag = types.int(1);
    let returns = types.intern(Type::Struct { fields: vec![to, flag], packed: false });
    Some((format!("llvm.experimental.fpto{}i.checked.i{bits}.{float}", if signed { 's' } else { 'u' }), returns))
}

fn asm_returns(
    types: &mut Types,
    mut fields: Vec<TypeId>,
) -> TypeId {
    match fields.len() {
        0 => types.void(),
        1 => fields.remove(0),
        _ => types.intern(Type::Struct { fields, packed: false }),
    }
}

/// The parameters and result of a `called` intrinsic: a port is a word,
/// the data as HIR types it.
fn called_type(
    types: &mut Types,
    spaces: &AddressSpaces,
    operands: Vec<&model::Type>,
    result: Option<&model::Type>,
) -> Emit<(Vec<TypeId>, TypeId)> {
    let mut parameters = operands.into_iter().map(|one| value_type(types, spaces, one)).collect::<Emit<Vec<_>>>()?;
    parameters[0] = types.int(16);
    let returns = match result {
        Some(one) => value_type(types, spaces, one)?,
        None => types.void(),
    };
    Ok((parameters, returns))
}

/// `called` mangled by its data's type: what it returns, or its last argument.
fn called_name(
    types: &Types,
    called: &str,
    last: Option<TypeId>,
    returns: TypeId,
) -> String {
    let data = if types.is_void(returns) { last.expect("a written value") } else { returns };
    format!("{called}.i{}", types.int_bits(data).unwrap_or(0))
}

/// The comparison a string comparison makes of its callee's sign with zero.
fn three_way(op: Op) -> Option<Op> {
    const THREE_WAY: [(Op, Op); 6] = [
        (Op::StringEq, Op::Eq),
        (Op::StringNe, Op::Ne),
        (Op::StringLt, Op::Lt),
        (Op::StringLe, Op::Le),
        (Op::StringGt, Op::Gt),
        (Op::StringGe, Op::Ge),
    ];
    THREE_WAY.iter().find(|&&(one, _)| one == op).map(|&(_, compared)| compared)
}

/// An operand's HIR type: a place's is what it holds.
/// What the emitter looks up by id in one function, built once: the types of
/// its values, its places, and each call's ABI by its instruction.
/// `declare_outside` and the body each built their own.
struct FunctionIndex<'h> {
    values: HashMap<i64, i64>,
    places: HashMap<i64, &'h model::Place>,
    sites: HashMap<i64, &'h model::CallAbi>,
}

impl<'h> FunctionIndex<'h> {
    fn of(function: &'h model::Function) -> Self {
        Self {
            values: function.values.iter().map(|one| (one.id, one.r#type)).collect(),
            places: function.places.iter().map(|one| (one.id, one)).collect(),
            sites: call_sites(function),
        }
    }
}

/// Each call's ABI by the instruction it is of: found once for a function,
/// where every call instruction used to read all of `calls`.
fn call_sites(function: &model::Function) -> HashMap<i64, &model::CallAbi> {
    let mut sites = HashMap::default();
    for one in &function.calls {
        sites.entry(one.instruction).or_insert(one);
    }
    sites
}

fn operand_type(
    operand: &Operand,
    values: &HashMap<i64, i64>,
    places: &HashMap<i64, &model::Place>,
) -> i64 {
    match operand {
        Operand::ValueRef(one) => values[&one.value],
        Operand::Constant(one) => one.r#type,
        Operand::PlaceRef(one) => places[&one.place].r#type,
        Operand::ArrayElement(one) => places[&one.place].r#type,
        Operand::ProjectedPlace(one) => one.r#type,
        Operand::IndirectPlace(one) => one.r#type,
        Operand::DescriptorPlace(one) => one.r#type,
    }
}

/// `function`'s blocks, each after its dominators -- reverse postorder from
/// the entry and every external entry, the unreachable ones last -- so a
/// value is emitted before its uses whatever the HIR's block order.
/// The results of the comparisons that nothing but a branch reads: C's
/// `if (a < b)` tests the `i1`, as clang's `EmitBranchOnBoolExpr` does, and
/// the widened result is never made. Two passes over the body, bit-indexed by
/// value (a body of a thousand statements pays for no hashing), and none at
/// all when it compares nothing.
fn branch_only_comparisons(function: &model::Function) -> HashMap<i64, Option<(Value, CastOp, TypeId)>> {
    let size = function.values.iter().map(|one| one.id).max().map_or(0, |most| most as usize + 1);
    let mut compared = vec![false; size];
    let mut any = false;
    for instruction in function.blocks.iter().flat_map(|block| &block.instructions) {
        if let Some(&result) = instruction.results.first()
            && comparison(three_way(instruction.op).unwrap_or(instruction.op)).is_some()
            && let Some(slot) = compared.get_mut(result as usize)
        {
            *slot = true;
            any = true;
        }
    }
    if !any {
        return HashMap::default();
    }
    fn read(
        compared: &mut [bool],
        value: i64,
    ) {
        if let Some(slot) = compared.get_mut(value as usize) {
            *slot = false;
        }
    }
    fn note(
        compared: &mut [bool],
        operands: &[Operand],
    ) {
        for operand in operands {
            match operand {
                Operand::ValueRef(one) => read(compared, one.value),
                Operand::ArrayElement(one) => note(compared, &one.indices),
                Operand::ProjectedPlace(one) => note(compared, &one.indices),
                Operand::IndirectPlace(one) => {
                    read(compared, one.base);
                    if let Some(origin) = one.origin {
                        read(compared, origin);
                    }
                }
                Operand::DescriptorPlace(one) => read(compared, one.base),
                Operand::Constant(_) | Operand::PlaceRef(_) => {}
            }
        }
    }
    for block in &function.blocks {
        for instruction in &block.instructions {
            note(&mut compared, &instruction.operands);
        }
        match block.terminator.kind {
            TerminatorKind::Branch => note(&mut compared, &block.terminator.operands[1..]),
            _ => note(&mut compared, &block.terminator.operands),
        }
    }
    compared.iter().enumerate().filter(|(_, only)| **only).map(|(value, _)| (value as i64, None)).collect()
}

fn emission_order(function: &model::Function) -> Vec<&model::Block> {
    let blocks: HashMap<i64, &model::Block> = function.blocks.iter().map(|block| (block.id, block)).collect();
    let successors = |block: &model::Block| {
        let terminator = &block.terminator;
        terminator.targets.iter().chain(terminator.cases.iter().map(|(_, target)| target)).copied().collect::<Vec<_>>()
    };
    let mut seen = llrm_support::hash::HashSet::default();
    let mut postorder = Vec::new();
    // The entry walked last comes first.
    let roots = function.external_entries.iter().rev().chain(std::iter::once(&function.entry));
    for root in roots.filter_map(|one| blocks.get(one)) {
        if !seen.insert(root.id) {
            continue;
        }
        let mut stack = vec![(*root, successors(root).into_iter())];
        while let Some((block, next)) = stack.last_mut() {
            match next.find(|target| seen.insert(*target)) {
                Some(target) => {
                    let target = blocks[&target];
                    stack.push((target, successors(target).into_iter()));
                }
                None => {
                    postorder.push(*block);
                    stack.pop();
                }
            }
        }
    }
    let unreachable = function.blocks.iter().filter(|block| !seen.contains(&block.id));
    postorder.into_iter().rev().chain(unreachable).collect()
}

/// Marks each call in `block` `cold`, as LLVM marks a call site on a path
/// the frontend expects never to run.
fn mark_cold(
    function: &mut Function,
    block: BlockId,
) {
    for inst in function.iter_block(block).collect::<Vec<_>>() {
        let old = function.instruction(inst).clone();
        let Opcode::Call(mut info) = old.opcode else { continue };
        info.attrs.push(Fact::Cold.carrier());
        let new = function.create_instruction(Opcode::Call(info), old.ty, old.operands, old.flags, None);
        function.insert(new, Position::Before(inst)).expect("its call is placed");
        for (kind, node) in old.metadata {
            function.annotate(new, &kind, node);
        }
        if let (Some(from), Some(to)) = (old.result, function.instruction(new).result) {
            function.replace_all_uses_with(from, Value::Value(to));
        }
        function.erase(inst).expect("its uses moved to the cold call");
    }
}

impl Body<'_, '_, '_> {
    /// The flags the language's facts give an instruction.
    fn stated_flags(
        &self,
        instruction: &model::Instruction,
    ) -> Flags {
        self.tables.instruction_flags.get(&(self.function.id, instruction.id)).copied().unwrap_or_default()
    }
}

struct Body<'b, 'm, 'h> {
    b: &'b mut Builder<'m>,
    tables: &'b Tables<'h>,
    function: &'h model::Function,
    value_types: &'b HashMap<i64, i64>,
    /// The MIR type of each HIR type this function asked for, by id: `ty` is
    /// asked once per operand and result (`CodeGenTypes::TypeCache`).
    type_ids: HashMap<i64, TypeId>,
    places: &'b HashMap<i64, &'h model::Place>,
    /// Each call's ABI by its instruction.
    sites: &'b HashMap<i64, &'h model::CallAbi>,
    blocks: HashMap<i64, BlockId>,
    values: HashMap<i64, Value>,
    /// The `i1` each comparison's result was widened from: what an assumption
    /// is made of.
    truths: HashMap<i64, Value>,
    /// Comparisons whose widened result only a branch reads: not made, the
    /// branch takes the `i1` (`truths`). Each is its `i1`, the cast and the
    /// type it would have been widened to, for a reader that asks anyway.
    branch_only: HashMap<i64, Option<(Value, CastOp, TypeId)>>,
    /// Each local place's frame object, and its offset in it.
    frame: HashMap<i64, (usize, i64)>,
    /// Where a variadic function's variadic arguments start, if a parameter
    /// lives with them.
    passed: Option<Value>,
    objects: Vec<Value>,
    /// Of those, the ones a place of the program lives in, not a statement's
    /// own argument box (`$arg`): what a handler can read.
    variables: Vec<Value>,
    /// Each value that is a place's address, and that place's size.
    addresses: HashMap<i64, i64>,
    /// The addresses of the variables `-g` declares.
    declared_addresses: HashSet<i64>,
    /// Of those, the ones that are an address into a variable, with the
    /// variable, how far into it, and how many bytes it is.
    declared_offsets: HashMap<i64, (MetadataId, i64, i64)>,
    handling: Option<handling::Handling>,
    /// The module handler, where this emits its own function.
    outlined: Option<handling::Outlined>,
    /// Where a floating result is stored, returned in its place.
    destination: Option<Value>,
    /// The instruction being lowered, and where each of its operands is, to
    /// know which operand a place is.
    at_instruction: i64,
    operands_at: Vec<usize>,
    /// The `!range` node of each bounds at each integer type, made on the first
    /// access that wants it.
    range_nodes: HashMap<(i64, i64, TypeId), MetadataId>,
    descriptor_node: Option<MetadataId>,
    /// The results of the loads through a pointer, which is where a
    /// descriptor's words are read (a `DEF SEG` selector is read from a
    /// variable's place).
    indirect_loads: HashSet<i64>,
}

impl<'b, 'm, 'h> Body<'b, 'm, 'h> {
    fn new(
        b: &'b mut Builder<'m>,
        tables: &'b Tables<'h>,
        function: &'h model::Function,
        index: &'b FunctionIndex<'h>,
    ) -> Emit<Self> {
        let values = match interrupted(function) {
            // Its parameters are only ever its saved registers' memory.
            true => HashMap::default(),
            false => function.parameters.iter().enumerate().map(|(at, &one)| (one, b.parameter(at))).collect(),
        };
        let destination = result_destination(tables, function).map(|at| b.parameter(at));
        b.function.reserve_instructions(function.blocks.iter().map(|one| one.instructions.len() + 1).sum());
        Ok(Self {
            b,
            tables,
            function,
            value_types: &index.values,
            type_ids: HashMap::default(),
            places: &index.places,
            sites: &index.sites,
            blocks: HashMap::default(),
            values,
            truths: HashMap::default(),
            branch_only: branch_only_comparisons(function),
            frame: HashMap::default(),
            passed: None,
            objects: Vec::new(),
            variables: Vec::new(),
            addresses: HashMap::default(),
            declared_addresses: HashSet::default(),
            declared_offsets: HashMap::default(),
            handling: None,
            outlined: None,
            destination,
            at_instruction: 0,
            operands_at: Vec::new(),
            range_nodes: HashMap::default(),
            descriptor_node: None,
            indirect_loads: HashSet::default(),
        })
    }

    fn run(
        &mut self,
        handled: Option<Handled>,
        statements: &[model::Statement],
    ) -> Emit<()> {
        // The runtime enters a handled function's statements where RESUME
        // continues; any other entry is not selected.
        if handled.is_none() && self.function.external_entries.iter().any(|&one| one != self.function.entry) {
            return Err("an alternate entry".to_owned());
        }
        let elsewhere = self.elsewhere();
        // RESUME may continue at the first statement: an entry of its own
        // keeps the frame's allocas where it cannot.
        let frame = handled.is_some().then(|| self.b.block("frame"));
        let entry = self.function.blocks.iter().find(|one| one.id == self.function.entry).ok_or("no entry block")?;
        let order = std::iter::once(entry).chain(
            self.function.blocks.iter().filter(|one| one.id != self.function.entry && !elsewhere.contains(&one.id)),
        );
        for block in order {
            let id = self.b.block(&format!("b{}", block.id));
            self.blocks.insert(block.id, id);
        }
        self.b.position(frame.unwrap_or(self.blocks[&entry.id]));
        self.allocate(handled.map(|one| one.frame), statements)?;
        self.declare_variables();
        if let Some(handled) = handled {
            self.handle(handled, statements)?;
            self.b.br(self.blocks[&entry.id]);
        }
        for block in emission_order(self.function).into_iter().filter(|one| !elsewhere.contains(&one.id)) {
            self.emit_block(block)?;
        }
        self.close_handling()
    }

    /// A debugger reads a declared variable from its cell at any time, so every
    /// store into one stays, in order, as a volatile one does: not only
    /// those the language writes as stores to the variable, but any through an
    /// address into it. The optimiser asks nothing else; `-g` of a variable
    /// the allocator keeps in a register will not need it. A store of
    /// `value` to the declared place `place` says so to the debugger from the
    /// next instruction on: the variable, or the bytes of it a member is,
    /// has the value. A store the optimiser may delete leaves that,
    /// where it left the cell.
    fn say_stored(
        &mut self,
        place: &Operand,
        value: llrm_mir::Operand,
    ) {
        // The variable, how far into it the store is, how many bytes it writes,
        // and how many the variable is.
        let (variable, at, bytes, whole) = match place {
            Operand::PlaceRef(one) => {
                let Some(&variable) = self.tables.variables.get(&(self.function.id, one.place)) else { return };
                let place = self.places[&one.place];
                let width = place.extent.unwrap_or(self.tables.types[&place.r#type].width);
                (variable, 0, width, width)
            }
            Operand::ProjectedPlace(one) if one.indices.iter().all(|index| matches!(index, Operand::Constant(_))) => {
                let Some(&variable) = self.tables.variables.get(&(self.function.id, one.place)) else { return };
                let place = self.places[&one.place];
                (
                    variable,
                    one.offset,
                    self.tables.types[&one.r#type].width,
                    place.extent.unwrap_or(self.tables.types[&place.r#type].width),
                )
            }
            Operand::IndirectPlace(one) => {
                let Some(&(variable, at, whole)) = self.declared_offsets.get(&one.base) else { return };
                (variable, at + one.offset, self.tables.types[&one.r#type].width, whole)
            }
            _ => return,
        };
        let what = if at == 0 && bytes == whole {
            llrm_mir::DebugWhat::Value(value)
        } else {
            match (u32::try_from(at), u32::try_from(bytes)) {
                (Ok(offset), Ok(bytes)) => llrm_mir::DebugWhat::Piece { value, offset, bytes },
                _ => return,
            }
        };
        self.b.debug_say(variable, what);
    }

    fn emit_block(
        &mut self,
        block: &model::Block,
    ) -> Emit<()> {
        self.b.position(self.blocks[&block.id]);
        self.enter_block(block.id);
        let mut line = None;
        for instruction in &block.instructions {
            let first = self.b.function.instruction_count();
            self.instruction(instruction)?;
            self.stated(first, instruction);
            line = instruction.line.or(line);
            self.lined(first, line);
        }
        // RESUME label ended the block itself.
        let current = self.b.current().expect("a placed block");
        if self.b.function.terminator(current).is_none() {
            let first = self.b.function.instruction_count();
            self.terminator(&block.terminator)?;
            self.lined(first, line);
            if let Some(nodes) = self.tables.terminator_nodes.get(&(self.function.id, block.id))
                && let Some(inst) = self.b.function.terminator(self.b.current().expect("a placed block"))
            {
                for &(kind, node) in nodes {
                    self.b.function.annotate(inst, kind, node);
                }
            }
            if let TerminatorKind::Branch = block.terminator.kind
                && let Some(inst) = self.b.function.terminator(self.b.current().expect("a placed block"))
            {
                let ends = |target: &i64| {
                    self.function
                        .blocks
                        .iter()
                        .any(|one| one.id == *target && matches!(one.terminator.kind, TerminatorKind::Unreachable))
                };
                if let [first, second] = block.terminator.targets[..] {
                    // Both targets unreachable states nothing.
                    match (ends(&first), ends(&second)) {
                        (true, false) => self.b.function.annotate(inst, "prof", self.tables.never_taken[0]),
                        (false, true) => self.b.function.annotate(inst, "prof", self.tables.never_taken[1]),
                        _ => {}
                    }
                }
            }
        }
        if block.cold {
            mark_cold(self.b.function, self.blocks[&block.id]);
        }
        Ok(())
    }

    /// What the language's facts say of the instruction lowered as the ones
    /// made since the `first`th: metadata on its result's, an alignment on its
    /// accesses.
    fn stated(
        &mut self,
        first: usize,
        instruction: &model::Instruction,
    ) {
        let key = (self.function.id, instruction.id);
        if let Some(nodes) = self.tables.fact_nodes.get(&key)
            && let Some(Value::Value(value)) =
                instruction.results.first().and_then(|result| self.values.get(result)).copied()
            && let llrm_mir::ValueDef::Instruction(inst) = self.b.function.value(value).def
        {
            for &(kind, node) in nodes {
                self.b.function.annotate(inst, kind, node);
            }
        }
        if let Some(&bytes) = self.tables.accesses.get(&key) {
            for at in first..self.b.function.instruction_count() {
                self.b.function.set_access_align(llrm_mir::InstId(at as u32), bytes);
            }
        }
    }

    /// Each instruction made since the `first`th, `line`'s: `!dbg`.
    fn lined(
        &mut self,
        first: usize,
        line: Option<i64>,
    ) {
        let Some(&node) = line.and_then(|line| self.tables.lines.get(&line)) else { return };
        for at in first..self.b.function.instruction_count() {
            let inst = llrm_mir::InstId(at as u32);
            if !self.b.function.instruction(inst).metadata.iter().any(|(kind, _)| kind == DEBUG_LINE) {
                self.b.function.annotate(inst, DEBUG_LINE, node);
            }
        }
    }

    /// An alloca for each group of local places that overlap, each zeroed
    /// as HIR's frame starts: a scalar by a store, an aggregate by memset,
    /// as clang zeroes one.
    fn allocate(
        &mut self,
        frame: Option<(ConstantId, TypeId)>,
        statements: &[model::Statement],
    ) -> Emit<()> {
        let groups = frame_groups(&mut self.b.context.types, self.tables, self.function)?;
        // A zeroed place nothing writes always holds zero: nothing to hand the
        // handler, and the optimiser folds what reads it.
        let written = self.tables.zeroed.contains(&self.function.id).then(|| written_places(self.function));
        // What the handler can read: the groups live where RESUME continues.
        // The module handler runs as a function of its own, which reads none of
        // the owner's locals; the owner's RESUME labels are scanned for
        // like any.
        let owner = matches!(
            &self.tables.module_handler,
            Some(handler) if handler.owner == self.function.id
        );
        let needed = handling::handlers(self.function)
            .ok()
            .and_then(
                |handlers| resumable_groups(self.function, &groups, statements, if owner { &[] } else { &handlers }),
            );
        for (at, group) in groups.iter().enumerate() {
            for place in &group.places {
                self.frame.insert(place.id, (self.objects.len(), place.offset - group.start));
            }
            let object = self.b.alloca(group.ty, "");
            let constant = written
                .as_ref()
                .is_some_and(|written| group.places.iter().all(|one| !one.volatile && !written.contains(&one.id)));
            let dead = needed.as_ref().is_some_and(|needed| !needed.contains(&at));
            if !constant && !dead && group.places.iter().any(|one| !one.name.starts_with("$arg")) {
                self.variables.push(object);
            }
            self.objects.push(object);
        }
        // The handler reads the variables whenever a call raises.
        if let Some((routine, ty)) = frame {
            for object in self.variables.clone() {
                self.b.call(ty, Value::Constant(routine), &[object], "");
            }
        }
        if interrupted(self.function) {
            self.passed = Some(self.b.parameter(0));
        } else if self
            .function
            .places
            .iter()
            .any(|one| one.storage == Storage::Parameter && !byval_home(self.function, one))
        {
            let pointer = self.b.context.types.ptr(0);
            let list = self.b.alloca(pointer, "");
            let (void, callee) = (self.b.context.types.void(), Value::Constant(self.tables.callees[VA_START]));
            let ty = function_type(&mut self.b.context.types, void, vec![pointer]);
            self.b.call(ty, callee, &[list], "");
            self.passed = Some(self.b.load(pointer, list, false, ""));
        }
        if !self.tables.zeroed.contains(&self.function.id) {
            return Ok(());
        }
        for (group, object) in groups.iter().zip(self.objects.clone()) {
            let kind = match self.b.context.types.get(group.ty) {
                Type::Int(_) => ConstantKind::Int(0),
                Type::Float(kind) => ConstantKind::float_zero(*kind),
                Type::Pointer(_) => ConstantKind::Null,
                _ => {
                    let callee = Value::Constant(self.tables.callees[MEMSET]);
                    let ty = memset_type(&mut self.b.context.types);
                    let (zero, size, volatile) =
                        (self.b.int(8, 0), self.b.int(16, i128::from(group.size)), self.b.int(1, 0));
                    self.b.call(ty, callee, &[object, zero, size, volatile], "");
                    continue;
                }
            };
            let zero = Value::Constant(self.b.context.constant(Constant { ty: group.ty, kind }));
            self.b.store(zero, object, false);
        }
        Ok(())
    }

    fn hir_type(
        &self,
        id: i64,
    ) -> &'h model::Type {
        self.tables.types[&id]
    }

    fn ty(
        &mut self,
        id: i64,
    ) -> Emit<TypeId> {
        if let Some(&known) = self.type_ids.get(&id) {
            return Ok(known);
        }
        let made = value_type(&mut self.b.context.types, &self.tables.spaces, self.tables.types[&id])?;
        self.type_ids.insert(id, made);
        Ok(made)
    }

    fn result_type(
        &mut self,
        result: i64,
    ) -> Emit<TypeId> {
        self.ty(self.value_types[&result])
    }

    fn operand_hir_type(
        &self,
        operand: &Operand,
    ) -> &'h model::Type {
        self.hir_type(operand_type(operand, &self.value_types, &self.places))
    }

    fn block(
        &self,
        id: i64,
    ) -> BlockId {
        self.blocks[&id]
    }

    /// An operand's value; a place's is loaded.
    fn value(
        &mut self,
        operand: &Operand,
    ) -> Emit<Value> {
        match operand {
            Operand::ValueRef(one) => match (self.values.get(&one.value), self.branch_only.get(&one.value)) {
                (Some(&value), _) => Ok(value),
                // A reader the scan did not see: widened where it asks.
                (None, Some(&Some((truth, cast, ty)))) => Ok(self.b.cast(cast, truth, ty, "")),
                _ => Err(format!("value {} used before its definition", one.value)),
            },
            Operand::Constant(one) => self.constant(one),
            place => {
                let (pointer, ty, volatile, tag) = self.place(place)?;
                let loaded = self.b.load(ty, pointer, volatile, "");
                self.tagged(tag);
                self.stated_access(place, true);
                Ok(loaded)
            }
        }
    }

    fn constant(
        &mut self,
        constant: &model::Constant,
    ) -> Emit<Value> {
        let ty = self.ty(constant.r#type)?;
        let kind = match (self.b.context.types.get(ty), constant.value) {
            (Type::Int(_), Number::Int(n)) => ConstantKind::Int(n as u128),
            (Type::Float(FloatKind::Float), Number::Int(n)) => ConstantKind::Float(u64::from((n as f32).to_bits())),
            (Type::Float(FloatKind::Float), Number::Float(x)) => ConstantKind::Float(u64::from((x as f32).to_bits())),
            (Type::Float(FloatKind::Double | FloatKind::X86Fp80), Number::Int(n)) => {
                ConstantKind::Float((n as f64).to_bits())
            }
            (Type::Float(FloatKind::Double | FloatKind::X86Fp80), Number::Float(x)) => ConstantKind::Float(x.to_bits()),
            (Type::Pointer(_), Number::Int(0)) => ConstantKind::Null,
            (other, value) => return Err(format!("a constant {value:?} of {other:?}")),
        };
        let kind = match kind {
            ConstantKind::Int(bits) => ConstantKind::Int(
                bits & llrm_mir::context::mask(self.b.context.types.int_bits(ty).expect("an integer")),
            ),
            other => other,
        };
        Ok(Value::Constant(self.b.context.constant(Constant { ty, kind })))
    }

    /// Whether `operand` names a variable `-g` declares, or part of one.
    fn declared_place(
        &self,
        operand: &Operand,
    ) -> bool {
        match operand {
            Operand::PlaceRef(one) => self.tables.variables.contains_key(&(self.function.id, one.place)),
            Operand::ArrayElement(one) => self.tables.variables.contains_key(&(self.function.id, one.place)),
            Operand::ProjectedPlace(one) => self.tables.variables.contains_key(&(self.function.id, one.place)),
            Operand::IndirectPlace(one) => self.declared_addresses.contains(&one.base),
            _ => false,
        }
    }

    /// A place's address, what it holds, whether it is volatile, and the
    /// `!tbaa` tag its accesses carry.
    fn place(
        &mut self,
        operand: &Operand,
    ) -> Emit<(Value, TypeId, bool, Option<MetadataId>)> {
        let accessed = match operand {
            Operand::PlaceRef(one) => Some(self.places[&one.place].r#type),
            Operand::ArrayElement(one) => self.tables.types[&self.places[&one.place].r#type].element,
            Operand::ProjectedPlace(model::ProjectedPlace { r#type, .. })
            | Operand::IndirectPlace(model::IndirectPlace { r#type, .. })
            | Operand::DescriptorPlace(model::DescriptorPlace { r#type, .. }) => Some(*r#type),
            Operand::ValueRef(_) | Operand::Constant(_) => None,
        };
        let (pointer, ty, volatile, tag) = self.untyped_place(operand)?;
        // The language's aliasing class says more than where the place is.
        let class = accessed.and_then(|one| self.tables.classes.get(&one).copied());
        Ok((pointer, ty, volatile, class.or(tag)))
    }

    /// The tag of an element of a named array: `allocation` where the language
    /// says the access reaches array elements, as an access through the array's
    /// descriptor does, so the two are not called apart.
    fn element_tag(&self) -> MetadataId {
        match self.tables.regions.get(&(self.function.id, self.at_instruction)) {
            Some(Region::Element) => self.tables.tags.allocation,
            _ => self.tables.tags.place,
        }
    }

    fn untyped_place(
        &mut self,
        operand: &Operand,
    ) -> Emit<(Value, TypeId, bool, Option<MetadataId>)> {
        match operand {
            Operand::PlaceRef(one) => {
                let place = self.places[&one.place];
                let ty = stored_type(&mut self.b.context.types, &self.tables.spaces, self.tables.types[&place.r#type])?;
                Ok((self.base(place)?, ty, place.volatile, Some(self.tables.tags.place)))
            }
            Operand::ArrayElement(one) => {
                let place = self.places[&one.place];
                let element = self.tables.types[&place.r#type].element.ok_or("an array element of a non-array")?;
                let (pointer, ty) = self.element(place, &one.indices, 0, element)?;
                Ok((pointer, ty, place.volatile, Some(self.element_tag())))
            }
            Operand::ProjectedPlace(one) => {
                let place = self.places[&one.place];
                let (pointer, ty) = self.element(place, &one.indices, one.offset, one.r#type)?;
                let tag = if one.indices.is_empty() { self.tables.tags.place } else { self.element_tag() };
                Ok((pointer, ty, place.volatile, Some(tag)))
            }
            Operand::IndirectPlace(one) => {
                let base = self
                    .values
                    .get(&one.base)
                    .copied()
                    .ok_or_else(|| format!("value {} used before its definition", one.base))?;
                let ty = stored_type(&mut self.b.context.types, &self.tables.spaces, self.tables.types[&one.r#type])?;
                let inside = self
                    .addresses
                    .get(&one.base)
                    .is_some_and(|&size| one.offset >= 0 && one.offset + self.tables.types[&one.r#type].width <= size);
                let region = self.tables.regions.get(&(self.function.id, self.at_instruction));
                let tag = match one.allocation {
                    _ if region == Some(&Region::Absolute) => Some(self.tables.tags.absolute),
                    _ if region == Some(&Region::Referent) => Some(self.tables.tags.referent),
                    Some(descriptor) => Some(
                        self.tables
                            .tags
                            .arrays
                            .get(&(self.function.id, descriptor))
                            .copied()
                            .unwrap_or(self.tables.tags.allocation),
                    ),
                    None => match self.tables.regions.get(&(self.function.id, self.at_instruction)) {
                        // The array is a parameter's: any caller's, so the
                        // generic tag covers it.
                        Some(Region::Element) => Some(self.tables.tags.allocation),
                        Some(Region::Descriptor) => Some(self.tables.tags.place),
                        Some(Region::Absolute | Region::Referent) => None,
                        None => inside.then_some(self.tables.tags.place),
                    },
                };
                Ok((
                    self.offset(base, one.offset, self.operand_flags(operand).contains(Flags::INBOUNDS)),
                    ty,
                    one.volatile,
                    tag,
                ))
            }
            Operand::DescriptorPlace(one) => {
                let base = self
                    .values
                    .get(&one.base)
                    .copied()
                    .ok_or_else(|| format!("value {} used before its definition", one.base))?;
                let pointee =
                    self.tables.types[&self.value_types[&one.base]].element.map(|element| self.tables.types[&element]);
                let ty = stored_type(&mut self.b.context.types, &self.tables.spaces, self.tables.types[&one.r#type])?;
                Ok((self.offset(base, one.offset(pointee, self.tables.descriptor_word), false), ty, false, None))
            }
            Operand::ValueRef(_) | Operand::Constant(_) => Err("a value where a place belongs".to_owned()),
        }
    }

    /// The access just emitted, tagged `tag`.
    /// What the language's facts say of the place or member `operand` names, on
    /// the access just emitted: a range on a load, an alignment on either.
    fn stated_access(
        &mut self,
        operand: &Operand,
        load: bool,
    ) {
        let facts: Vec<Fact> = match operand {
            Operand::PlaceRef(one) => {
                self.tables.place_facts.get(&(self.function.id, one.place)).cloned().unwrap_or_default()
            }
            Operand::ArrayElement(one) => {
                self.tables.place_facts.get(&(self.function.id, one.place)).cloned().unwrap_or_default()
            }
            Operand::ProjectedPlace(model::ProjectedPlace { member: Some(member), .. })
            | Operand::IndirectPlace(model::IndirectPlace { member: Some(member), .. }) => {
                self.tables.field_facts.get(&(member.owner, member.offset)).cloned().unwrap_or_default()
            }
            _ => Vec::new(),
        };
        let Some(inst) = self.b.function.block(self.b.current().expect("a placed block")).last() else {
            return;
        };
        for fact in facts {
            match fact {
                Fact::Align(bytes) => self.b.function.set_access_align(inst, bytes),
                Fact::Range(bounds) if load => {
                    let ty = self.b.function.instruction(inst).ty;
                    if let Some(node) = self.range_node(bounds, ty) {
                        self.b.function.annotate(inst, "range", node);
                    }
                }
                _ => {}
            }
        }
    }

    /// The inclusive signed bounds `value` is known to have: its own, if a
    /// constant, or its defining instruction's `!range`.
    fn signed_bounds(
        &self,
        value: Value,
    ) -> Option<(i128, i128)> {
        let signed = |constant: ConstantId| -> Option<i128> {
            let constant = self.b.context.get(constant);
            let width = self.b.context.types.int_bits(constant.ty)?;
            let llrm_mir::ConstantKind::Int(bits) = constant.kind else { return None };
            let shift = 128 - width;
            Some(((bits << shift) as i128) >> shift)
        };
        match value {
            Value::Constant(constant) => signed(constant).map(|one| (one, one)),
            Value::Value(id) => {
                let llrm_mir::ValueDef::Instruction(inst) = self.b.function.value(id).def else { return None };
                let (_, node) = self.b.function.instruction(inst).metadata.iter().find(|(kind, _)| kind == "range")?;
                let [MetadataOperand::Constant(low), MetadataOperand::Constant(high)] =
                    self.b.metadata[node.0 as usize].operands[..]
                else {
                    return None;
                };
                let (low, high) = (signed(low)?, signed(high)?);
                (low < high).then_some((low, high - 1))
            }
            _ => None,
        }
    }

    /// The `!range` node saying a value of `ty` is within `bounds`, if `ty` is
    /// an integer.
    fn range_node(
        &mut self,
        bounds: llrm_mir::facts::Bounds,
        ty: TypeId,
    ) -> Option<MetadataId> {
        if let Some(&node) = self.range_nodes.get(&(bounds.lo, bounds.hi, ty)) {
            return Some(node);
        }
        let bits = self.b.context.types.int_bits(ty)?;
        let Some(llrm_mir::Attribute::Range { lower, upper, .. }) = Fact::Range(bounds).typed_attribute(ty, bits)
        else {
            return None;
        };
        let (lower, upper) = (self.b.context.int(ty, lower as i128), self.b.context.int(ty, upper as i128));
        self.b
            .metadata
            .push(
                MetadataNode {
                    distinct: false,
                    operands: vec![MetadataOperand::Constant(lower), MetadataOperand::Constant(upper)],
                },
            );
        let node = MetadataId(self.b.metadata.len() as u32 - 1);
        self.range_nodes.insert((bounds.lo, bounds.hi, ty), node);
        Some(node)
    }

    /// Marks the `inttoptr` `cast` as making an array's own segment from a
    /// descriptor word, which `forging::forges_selector` does not take for a
    /// forged one.
    fn described(
        &mut self,
        cast: Value,
    ) {
        let Value::Value(cast) = cast else { return };
        let llrm_mir::ValueDef::Instruction(inst) = self.b.function.value(cast).def else { return };
        let node = *self
            .descriptor_node
            .get_or_insert_with(
                || {
                    self.b.metadata.push(MetadataNode { distinct: false, operands: Vec::new() });
                    MetadataId(self.b.metadata.len() as u32 - 1)
                },
            );
        self.b.function.annotate(inst, llrm_mir::module::DESCRIPTOR_WORD, node);
    }

    fn tagged(
        &mut self,
        tag: Option<MetadataId>,
    ) {
        if let Some(tag) = tag {
            self.b.attach("tbaa", tag);
        }
    }

    /// Where a place starts.
    fn base(
        &mut self,
        place: &model::Place,
    ) -> Emit<Value> {
        match place.storage {
            Storage::Local => {
                let (object, offset) = self.frame[&place.id];
                Ok(self.offset(self.objects[object], offset, true))
            }
            Storage::Parameter => {
                if let Some(at) = byval_home_at(self.function, place) {
                    let parameter = self.b.parameter(at);
                    return Ok(self.offset(parameter, place.offset, false));
                }
                let area = self.passed.ok_or("a parameter's storage in a function that is not variadic")?;
                Ok(self.offset(area, place.offset, false))
            }
            _ => {
                let mut global = Value::Constant(self.tables.data[&place.symbol]);
                if self.tables.huge.contains(&place.symbol) {
                    let huge = self.b.context.types.ptr(self.tables.spaces.huge_space()?);
                    global = self.b.cast(CastOp::AddrSpaceCast, global, huge, "");
                }
                Ok(self.offset(global, place.offset, false))
            }
        }
    }

    /// The element of an array place that `indices` name, `offset` bytes
    /// in, holding `ty`; no index names the place itself. The frontend
    /// promises the element is inside the array.
    fn element(
        &mut self,
        place: &model::Place,
        indices: &[Operand],
        offset: i64,
        ty: i64,
    ) -> Emit<(Value, TypeId)> {
        let base = self.base(place)?;
        let stored = stored_type(&mut self.b.context.types, &self.tables.spaces, self.tables.types[&ty])?;
        if indices.is_empty() {
            return Ok((self.offset(base, offset, true), stored));
        }
        let array = self.tables.types[&place.r#type];
        let element = self.tables.types[&array.element.ok_or("an indexed non-array")?];
        let element = stored_type(&mut self.b.context.types, &self.tables.spaces, element)?;
        let mut dimensions: Vec<(&Operand, &(i64, i64))> = indices.iter().zip(&array.bounds).collect();
        if self.tables.array_order == model::ArrayOrder::ColumnMajor {
            dimensions.reverse();
        }
        // An index is the pointer's index width, as C promotes one: a
        // narrower one a GEP would sign-extend.
        let space = match self.b.context.types.get(self.b.type_of(base)) {
            Type::Pointer(space) => *space,
            _ => 0,
        };
        let bits = self.tables.layout.pointer(space).index_bits;
        let width = self.b.context.types.int(bits);
        let mut linear: Option<Value> = None;
        for (operand, &(lower, upper)) in dimensions {
            let index = self.value(operand)?;
            let signed = self.operand_hir_type(operand).signed != Some(false);
            let index = self.convert(index, signed, width)?;
            let first = self.b.int(bits, i128::from(lower));
            let adjusted = self.b.binary(BinaryOp::Sub, index, first, Flags::default(), "");
            linear = Some(match linear {
                None => adjusted,
                Some(previous) => {
                    let count = self.b.int(bits, i128::from(upper - lower + 1));
                    let scaled = self.b.binary(BinaryOp::Mul, previous, count, Flags::default(), "");
                    self.b.binary(BinaryOp::Add, scaled, adjusted, Flags::default(), "")
                }
            });
        }
        let linear = linear.expect("an index");
        let pointer = self.b.gep(element, base, &[linear], Flags::INBOUNDS, "");
        Ok((self.offset(pointer, offset, true), stored))
    }

    /// `pointer` advanced by `offset` bytes.
    fn offset(
        &mut self,
        pointer: Value,
        offset: i64,
        inbounds: bool,
    ) -> Value {
        if offset == 0 {
            return pointer;
        }
        let byte = self.b.context.types.int(8);
        let index = self.b.int(16, i128::from(offset));
        let flags = if inbounds { Flags::INBOUNDS } else { Flags::default() };
        self.b.gep(byte, pointer, &[index], flags, "")
    }

    fn define(
        &mut self,
        instruction: &model::Instruction,
        value: Value,
    ) {
        if let Some(&result) = instruction.results.first() {
            self.values.insert(result, value);
        }
    }

    fn operands(
        &mut self,
        instruction: &model::Instruction,
    ) -> Emit<Vec<Value>> {
        instruction.operands.iter().map(|one| self.value(one)).collect()
    }

    /// The flags facts state of `operand`, one of the operands of the
    /// instruction being lowered.
    fn operand_flags(
        &self,
        operand: &Operand,
    ) -> Flags {
        let at = operand as *const Operand as usize;
        let Some(index) = self.operands_at.iter().position(|&one| one == at) else { return Flags::default() };
        self.tables
            .operand_flags
            .get(&(self.function.id, self.at_instruction, index as i64))
            .copied()
            .unwrap_or_default()
    }

    fn instruction(
        &mut self,
        instruction: &model::Instruction,
    ) -> Emit<()> {
        self.at_instruction = instruction.id;
        self.operands_at = instruction.operands.iter().map(|one| one as *const Operand as usize).collect();
        let op = instruction.op;
        let binary = match op {
            Op::Add => Some(BinaryOp::Add),
            Op::Sub => Some(BinaryOp::Sub),
            Op::Mul => Some(BinaryOp::Mul),
            Op::Div => Some(BinaryOp::SDiv),
            Op::Rem => Some(BinaryOp::SRem),
            Op::Udiv => Some(BinaryOp::UDiv),
            Op::Urem => Some(BinaryOp::URem),
            Op::And => Some(BinaryOp::And),
            Op::Or => Some(BinaryOp::Or),
            Op::Xor => Some(BinaryOp::Xor),
            Op::Shl => Some(BinaryOp::Shl),
            Op::Shr => Some(BinaryOp::LShr),
            Op::Sar => Some(BinaryOp::AShr),
            Op::Fadd => Some(BinaryOp::FAdd),
            Op::Fsub => Some(BinaryOp::FSub),
            Op::Fmul => Some(BinaryOp::FMul),
            Op::Fdiv => Some(BinaryOp::FDiv),
            _ => None,
        };
        if let Some(binary) = binary {
            let [a, b] = self.operands(instruction)?[..] else { return Err(format!("{op} without two operands")) };
            // A shift count is its own width; LLVM's is the shifted value's.
            let b = if matches!(op, Op::Shl | Op::Shr | Op::Sar) { self.count(b, self.b.type_of(a))? } else { b };
            let flags = match op {
                Op::Add | Op::Sub | Op::Mul => self.stated_flags(instruction),
                // A floating operation's flags are its fast-math ones.
                Op::Fadd | Op::Fsub | Op::Fmul | Op::Fdiv => self.stated_flags(instruction).intersect(Flags::FAST),
                _ => Flags::default(),
            };
            if matches!(op, Op::Div | Op::Rem | Op::Udiv | Op::Urem)
                && !matches!(
                    &instruction.operands[1],
                    Operand::Constant(one) if !matches!(one.value, Number::Int(0))
                )
            {
                self.trapping(instruction.id, b)?;
            }
            let result = self.b.binary(binary, a, b, flags, "");
            // An address of a declared variable moved by an offset is an
            // address into it: a store through it is a store to it.
            if matches!(op, Op::Add | Op::Sub)
                && instruction.operands.iter().any(|one| {
                    matches!(
                        one,
                        Operand::ValueRef(value) if self.declared_addresses.contains(&value.value)
                    )
                })
            {
                self.declared_addresses.insert(instruction.results[0]);
                if let [
                    Operand::ValueRef(base),
                    Operand::Constant(model::Constant { value: model::Number::Int(step), .. }),
                ] = &instruction.operands[..]
                    && let Some(&(variable, at, bytes)) = self.declared_offsets.get(&base.value)
                    && let Ok(step) = i64::try_from(*step)
                {
                    self.declared_offsets.insert(
                        instruction.results[0],
                        (variable, at + if op == Op::Sub { -step } else { step }, bytes),
                    );
                }
            }
            self.define(instruction, result);
            return Ok(());
        }
        if let Some((signed, unsigned, float)) = comparison(three_way(op).unwrap_or(op)) {
            let [mut a, mut b] = self.operands(instruction)?[..] else {
                return Err(format!("{op} without two operands"));
            };
            if three_way(op).is_some() {
                let callee = instruction.callee.as_deref().ok_or("a string comparison without a callee")?;
                let i16 = self.b.context.types.int(16);
                a = self.call(callee, &[a, b], i16).ok_or("a comparison's callee returns nothing")?;
                b = self.b.int(16, 0);
            }
            let is_float = matches!(self.b.context.types.get(self.b.type_of(a)), Type::Float(_));
            let truth = match (is_float, instruction.op) {
                (true, _) => self.b.fcmp(float, a, b, ""),
                (false, Op::Below | Op::BelowEq | Op::Above | Op::AboveEq) => self.b.icmp(unsigned, a, b, ""),
                (false, _) => self.b.icmp(signed, a, b, ""),
            };
            let ty = self.result_type(instruction.results[0])?;
            // BASIC's truth is all ones; an unsigned boolean's, as C's, is one.
            let one = self.hir_type(self.value_types[&instruction.results[0]]).signed == Some(false);
            let cast = if one { CastOp::ZExt } else { CastOp::SExt };
            self.truths.insert(instruction.results[0], truth);
            if let Some(deferred) = self.branch_only.get_mut(&instruction.results[0]) {
                *deferred = Some((truth, cast, ty));
                return Ok(());
            }
            let result = self.b.cast(cast, truth, ty, "");
            self.define(instruction, result);
            return Ok(());
        }
        if let Some(asm) = &instruction.asm {
            let arguments = self.operands(instruction)?;
            let parameters: Vec<TypeId> = arguments.iter().map(|&one| self.b.type_of(one)).collect();
            let fields =
                instruction.results.iter().map(|&result| self.result_type(result)).collect::<Emit<Vec<_>>>()?;
            let name = asm_name(asm);
            let returns = asm_returns(&mut self.b.context.types, fields);
            let ty = function_type(&mut self.b.context.types, returns, parameters);
            let callee = Value::Constant(*self.tables.callees.get(&name).ok_or_else(|| format!("@{name} undeclared"))?);
            if let Some(result) = self.b.call(ty, callee, &arguments, "") {
                match instruction.results[..] {
                    [_] => self.define(instruction, result),
                    ref results => {
                        for (index, &one) in results.iter().enumerate() {
                            let field = self.b.extract_value(result, index as u32, "");
                            self.values.insert(one, field);
                        }
                    }
                }
            }
            return Ok(());
        }
        if op == Op::Assume {
            // A comparison's own `i1`, so that a reader before instcombine sees
            // the test.
            let made = match &instruction.operands[0] {
                Operand::ValueRef(one) => self.truths.get(&one.value).copied(),
                _ => None,
            };
            let holds = match made {
                Some(truth) => truth,
                None => {
                    let condition = self.value(&instruction.operands[0])?;
                    let ty = self.b.type_of(condition);
                    let zero =
                        self.b.int(self.b.context.types.int_bits(ty).ok_or("an assumption that is no integer")?, 0);
                    self.b.icmp(IntPredicate::Ne, condition, zero, "")
                }
            };
            let i1 = self.b.context.types.int(1);
            let void = self.b.context.types.void();
            let ty = function_type(&mut self.b.context.types, void, vec![i1]);
            let callee = Value::Constant(*self.tables.callees.get(ASSUME).ok_or("@llvm.assume undeclared")?);
            self.b.call(ty, callee, &[holds], "");
            return Ok(());
        }
        if let Some(called) = called(op) {
            let mut arguments = self.operands(instruction)?;
            let i16 = self.b.context.types.int(16);
            arguments[0] = self.convert(arguments[0], false, i16)?;
            let returns = match instruction.results.first() {
                Some(&result) => self.result_type(result)?,
                None => self.b.context.types.void(),
            };
            let name =
                called_name(&self.b.context.types, called, arguments.last().map(|&one| self.b.type_of(one)), returns);
            let parameters = arguments.iter().map(|&one| self.b.type_of(one)).collect();
            let ty = function_type(&mut self.b.context.types, returns, parameters);
            let callee = Value::Constant(*self.tables.callees.get(&name).ok_or_else(|| format!("@{name} undeclared"))?);
            if let Some(result) = self.b.call(ty, callee, &arguments, "") {
                self.define(instruction, result);
            }
            return Ok(());
        }
        match op {
            Op::LifetimeStart | Op::LifetimeEnd => {
                let Operand::PlaceRef(one) = &instruction.operands[0] else {
                    return Err("a lifetime of what is no place".to_owned());
                };
                let place = self.places[&one.place];
                let bytes = place.extent.unwrap_or(self.tables.types[&place.r#type].width);
                let (pointer, _, _, _) = self.place(&instruction.operands[0])?;
                let name = LIFETIMES.iter().find(|(one, _)| *one == op).expect("a lifetime op").1;
                let callee = Value::Constant(self.tables.callees[name]);
                let ty = lifetime_type(&mut self.b.context.types);
                let size = self.b.int(64, i128::from(bytes));
                self.b.call(ty, callee, &[size, pointer], "");
            }
            Op::CopyBytes => {
                let (to, ..) = self.place(&instruction.operands[0])?;
                let (from, ..) = self.place(&instruction.operands[1])?;
                let Operand::Constant(model::Constant { value: model::Number::Int(bytes), .. }) =
                    &instruction.operands[2]
                else {
                    return Err("a byte copy of no constant length".to_owned());
                };
                let space = |this: &Self, pointer| match this.b.context.types.get(this.b.type_of(pointer)) {
                    Type::Pointer(space) => *space,
                    _ => 0,
                };
                let (to_space, from_space) = (space(self, to), space(self, from));
                let callee = Value::Constant(self.tables.callees[&memcpy_name(to_space, from_space)]);
                let ty = memcpy_type(&mut self.b.context.types, to_space, from_space);
                let (size, volatile) = (self.b.int(16, i128::from(*bytes)), self.b.int(1, 0));
                self.b.call(ty, callee, &[to, from, size, volatile], "");
            }
            Op::Copy | Op::Load => {
                let value = self.value(&instruction.operands[0])?;
                if matches!(instruction.op, Op::Load) && matches!(instruction.operands[0], Operand::IndirectPlace(_)) {
                    self.indirect_loads.extend(instruction.results.iter().copied());
                }
                self.define(instruction, value);
            }
            Op::Store => {
                let (pointer, _, volatile, tag) = self.place(&instruction.operands[0])?;
                let value = self.value(&instruction.operands[1])?;
                self.b.store(value, pointer, volatile);
                if !volatile && self.declared_place(&instruction.operands[0]) {
                    self.say_stored(&instruction.operands[0], value);
                }
                self.tagged(tag);
                self.stated_access(&instruction.operands[0], false);
            }
            Op::Address if instruction.operands.is_empty() => {
                let callee = instruction.callee.as_deref().ok_or("an address of nothing")?;
                let function =
                    Value::Constant(*self.tables.callees.get(callee).ok_or_else(|| format!("@{callee} undeclared"))?);
                let ty = self.result_type(instruction.results[0])?;
                let pointer = match (self.b.context.types.get(self.b.type_of(function)), self.b.context.types.get(ty)) {
                    (Type::Pointer(from), Type::Pointer(to)) if from == to => function,
                    (Type::Pointer(_), Type::Pointer(_)) => self.b.cast(CastOp::AddrSpaceCast, function, ty, ""),
                    (_, other) => return Err(format!("a function's address as {other:?}")),
                };
                self.define(instruction, pointer);
            }
            Op::Address => {
                let (pointer, _, _, _) = self.place(&instruction.operands[0])?;
                let ty = self.result_type(instruction.results[0])?;
                let pointer = match (self.b.context.types.get(self.b.type_of(pointer)), self.b.context.types.get(ty)) {
                    (Type::Pointer(from), Type::Pointer(to)) if from == to => pointer,
                    (Type::Pointer(_), Type::Pointer(_)) => self.b.cast(CastOp::AddrSpaceCast, pointer, ty, ""),
                    (_, other) => return Err(format!("an address as {other:?}")),
                };
                if let (true, Some(&result)) =
                    (self.declared_place(&instruction.operands[0]), instruction.results.first())
                {
                    self.declared_addresses.insert(result);
                    // Where in which variable the address is, if it is a place
                    // or a member of one.
                    let (id, at) = match &instruction.operands[0] {
                        Operand::PlaceRef(one) => (Some(one.place), 0),
                        Operand::ProjectedPlace(one)
                            if one.indices.iter().all(|index| matches!(index, Operand::Constant(_))) =>
                        {
                            (Some(one.place), one.offset)
                        }
                        _ => (None, 0),
                    };
                    if let Some(id) = id
                        && let Some(&variable) = self.tables.variables.get(&(self.function.id, id))
                    {
                        let place = self.places[&id];
                        self.declared_offsets.insert(
                            result,
                            (variable, at, place.extent.unwrap_or(self.tables.types[&place.r#type].width)),
                        );
                    }
                }
                if let (Operand::PlaceRef(one), Some(&result)) = (&instruction.operands[0], instruction.results.first())
                {
                    let place = self.places[&one.place];
                    self.addresses.insert(result, place.extent.unwrap_or(self.tables.types[&place.r#type].width));
                }
                self.define(instruction, pointer);
            }
            Op::TruncateChecked => {
                let value = self.value(&instruction.operands[0])?;
                let from = self.b.type_of(value);
                let to = self.result_type(instruction.results[0])?;
                let signed = self.hir_type(self.value_types[&instruction.results[0]]).signed != Some(false);
                let (name, returns) = checked_conversion(&mut self.b.context.types, from, to, signed)
                    .ok_or("a truncate_checked of something that is not a float to an integer")?;
                let callee =
                    Value::Constant(*self.tables.callees.get(&name).ok_or_else(|| format!("@{name} undeclared"))?);
                let ty = function_type(&mut self.b.context.types, returns, vec![from]);
                let pair = self.b.call(ty, callee, &[value], "").ok_or("a checked conversion with no result")?;
                let converted = self.b.extract_value(pair, 0, "");
                let fits = self.b.extract_value(pair, 1, "");
                self.values.insert(instruction.results[0], converted);
                self.values.insert(instruction.results[1], fits);
            }
            Op::Truncate | Op::SignExtend | Op::ZeroExtend | Op::Convert => {
                let value = self.value(&instruction.operands[0])?;
                let signed = self.operand_hir_type(&instruction.operands[0]).signed != Some(false);
                let ty = self.result_type(instruction.results[0])?;
                let result = if op == Op::Truncate
                    && matches!(
                        self.b.context.types.get(self.b.type_of(value)),
                        Type::Float(_)
                    )
                {
                    // Toward zero; the result's signedness picks the cast.
                    let unsigned = self.hir_type(self.value_types[&instruction.results[0]]).signed == Some(false);
                    self.b.cast(if unsigned { CastOp::FPToUI } else { CastOp::FPToSI }, value, ty, "")
                } else {
                    self.convert(value, signed, ty)?
                };
                self.define(instruction, result);
            }
            Op::Round => {
                let value = self.value(&instruction.operands[0])?;
                let ty = self.result_type(instruction.results[0])?;
                if ty != self.b.type_of(value) || !matches!(self.b.context.types.get(ty), Type::Float(_)) {
                    return Err("a round of something that is not a float of its own type".into());
                }
                let result = self.b.cast(CastOp::FPRound, value, ty, "");
                self.define(instruction, result);
            }
            Op::Divmod | Op::Udivmod => {
                let [a, b] = self.operands(instruction)?[..] else { return Err(format!("{op} without two operands")) };
                let (quotient, remainder) =
                    if op == Op::Divmod { (BinaryOp::SDiv, BinaryOp::SRem) } else { (BinaryOp::UDiv, BinaryOp::URem) };
                let q = self.b.binary(quotient, a, b, Flags::default(), "");
                let r = self.b.binary(remainder, a, b, Flags::default(), "");
                self.values.insert(instruction.results[0], q);
                self.values.insert(instruction.results[1], r);
            }
            Op::Neg => {
                let value = self.value(&instruction.operands[0])?;
                let bits = self.b.context.types.int_bits(self.b.type_of(value)).ok_or("a negated non-integer")?;
                let zero = self.b.int(bits, 0);
                let flags = self.stated_flags(instruction);
                let result = self.b.binary(BinaryOp::Sub, zero, value, flags, "");
                self.define(instruction, result);
            }
            Op::Not => {
                let value = self.value(&instruction.operands[0])?;
                let bits = self.b.context.types.int_bits(self.b.type_of(value)).ok_or("a complemented non-integer")?;
                // An unsigned boolean is 0 or 1, as C's: its negation flips
                // that one bit.
                let one = self.hir_type(self.value_types[&instruction.results[0]]).kind == model::TypeKind::Boolean
                    && self.hir_type(self.value_types[&instruction.results[0]]).signed == Some(false);
                let ones = self.b.int(bits, if one { 1 } else { -1 });
                let result = self.b.binary(BinaryOp::Xor, value, ones, Flags::default(), "");
                self.define(instruction, result);
            }
            // A segment's integer form is its selector, a far pointer's
            // segment:offset.
            // One space: a segment means nothing and is always 0.
            Op::PointerSegment if self.tables.spaces.segment_space().is_err() => {
                let ty = self.result_type(instruction.results[0])?;
                let zero = self.convert_constant_zero(ty)?;
                self.define(instruction, zero);
            }
            Op::PointerSegment => {
                let far = self.value(&instruction.operands[0])?;
                let segment = self.b.context.types.ptr(self.tables.spaces.segment_space()?);
                let segment = self.b.cast(CastOp::AddrSpaceCast, far, segment, "");
                let ty = self.result_type(instruction.results[0])?;
                let result = self.b.cast(CastOp::PtrToInt, segment, ty, "");
                self.define(instruction, result);
            }
            Op::PointerOffset => {
                let pointer = self.value(&instruction.operands[0])?;
                let ty = self.result_type(instruction.results[0])?;
                let result = self.b.cast(CastOp::PtrToInt, pointer, ty, "");
                self.define(instruction, result);
            }
            // At the pointer's index width: 16 bits for a far pointer, which
            // moves the offset alone; 32 for a huge one, which carries.
            Op::PtrOffset => {
                let operands = self.operands(instruction)?;
                let (pointer, displacement) = match operands[..] {
                    [pointer, displacement] | [pointer, displacement, _] => (pointer, displacement),
                    _ => return Err("ptr_offset without two operands".to_owned()),
                };
                let signed = self.operand_hir_type(&instruction.operands[1]).signed != Some(false);
                let space = match self.b.context.types.get(self.b.type_of(pointer)) {
                    Type::Pointer(space) => *space,
                    _ => 0,
                };
                let index = self.b.context.types.int(self.tables.layout.pointer(space).index_bits);
                let displacement = self.convert(displacement, signed, index)?;
                // A third operand is the element size in bytes, and the
                // displacement counts elements: clang's `a[i]`.
                let element = match instruction.operands.get(2) {
                    Some(Operand::Constant(model::Constant { value: Number::Int(size), .. })) => {
                        element_type(&mut self.b.context.types, *size)
                    }
                    Some(_) => return Err("a ptr_offset scale that is no constant".to_owned()),
                    None => self.b.context.types.int(8),
                };
                let flags = self.stated_flags(instruction);
                let result = self.b.gep(element, pointer, &[displacement], flags, "");
                self.define(instruction, result);
            }
            Op::PtrDiff => {
                let [a, b] = self.operands(instruction)?[..] else {
                    return Err("ptr_diff without two operands".to_owned());
                };
                let ty = self.result_type(instruction.results[0])?;
                let from = self.b.type_of(a);
                let name = ptrdiff(&self.b.context.types, from, ty).ok_or("a pointer difference of non-pointers")?;
                let callee =
                    Value::Constant(*self.tables.callees.get(&name).ok_or_else(|| format!("@{name} undeclared"))?);
                let function = function_type(&mut self.b.context.types, ty, vec![from, from]);
                let result = self.b.call(function, callee, &[a, b], "").expect("a difference");
                self.define(instruction, result);
            }
            Op::Concat if self.tables.spaces.segment_space().is_err() => {
                let [selector, offset] = self.operands(instruction)?[..] else {
                    return Err("concat without two operands".to_owned());
                };
                // One space: DEF SEG's paragraph (0 unless the program names
                // one, such as video memory) times 16, plus the
                // offset, which is as wide as a pointer: the address.
                let ty = self.result_type(instruction.results[0])?;
                let Type::Pointer(space) = *self.b.context.types.get(ty) else {
                    return Err("a concat that is no pointer".to_owned());
                };
                let pointer_bits = self.tables.layout.pointer(space).bits;
                let wide = self.b.context.types.int(pointer_bits);
                let selector = self.convert(selector, false, wide)?;
                let four = self.b.int(pointer_bits, 4);
                let paragraph = self.b.binary(BinaryOp::Shl, selector, four, Flags::default(), "");
                let offset = self.convert(offset, false, wide)?;
                let address = self.b.binary(BinaryOp::Add, paragraph, offset, Flags::default(), "");
                // A host has no memory at the PC's low addresses: the
                // runtime gives the place of the byte `address` in its image
                // of them.
                let result = if self.tables.hosted {
                    let callee = Value::Constant(
                        *self.tables.callees.get(REAL_ADDRESS).ok_or_else(|| format!("@{REAL_ADDRESS} undeclared"))?,
                    );
                    let function = function_type(&mut self.b.context.types, ty, vec![wide]);
                    self.b.call(function, callee, &[address], "").expect("an address")
                } else {
                    self.b.cast(CastOp::IntToPtr, address, ty, "")
                };
                self.define(instruction, result);
            }
            Op::Concat => {
                let [selector, offset] = self.operands(instruction)?[..] else {
                    return Err("concat without two operands".to_owned());
                };
                let segment = self.b.context.types.ptr(self.tables.spaces.segment_space()?);
                let segment = self.b.cast(CastOp::IntToPtr, selector, segment, "");
                if matches!(
                    &instruction.operands[0],
                    Operand::ValueRef(one) if self.indirect_loads.contains(&one.value)
                ) {
                    self.described(segment);
                }
                let ty = self.result_type(instruction.results[0])?;
                let base = self.b.cast(CastOp::AddrSpaceCast, segment, ty, "");
                let byte = self.b.context.types.int(8);
                let result = self.b.gep(byte, base, &[offset], Flags::default(), "");
                self.define(instruction, result);
            }
            Op::FixedMul | Op::FixedDiv => {
                let [a, b, _] = self.operands(instruction)?[..] else {
                    return Err(format!("{op} without three operands"));
                };
                let fraction = match &instruction.operands[2] {
                    Operand::Constant(model::Constant { value: Number::Int(n), .. }) => i128::from(*n),
                    Operand::Constant(model::Constant { value: Number::Float(x), .. }) => *x as i128,
                    _ => return Err(format!("{op} by a variable fraction")),
                };
                let ty = self.b.type_of(a);
                if op == Op::FixedDiv && self.b.context.types.int_bits(ty) == Some(32) {
                    // A fixed-point `/` truncates toward zero (the language
                    // spec) and `llvm.sdiv.fix` rounds down: the divide the
                    // spec states, `(a << fraction) / b` in 64 bits, is
                    // truncating by itself, where `sdiv.fix` took a floor
                    // and a correction (115 bytes a divide at m16 -Os).
                    //
                    // DEVIATE FD-1 (owner m16, exit 2027-03-31 or CVP at -O1;
                    // the pin's -O1 has no CVP; measured 2026-12-29, without
                    // it: m16 nbody_fixed Nib -O1 +14.8% clocks and +181 B,
                    // the other levels and programs the same): where the
                    // dividend's known bounds (a
                    // constant, or the language's range fact) shifted by the
                    // fraction stay inside i32 without INT_MIN, the quotient
                    // fits 32 bits and `/ -1` cannot overflow, so the divide
                    // is `sdiv i32`; a 64-bit divide at m16 is ~170 B inline.
                    if let Some((low, high)) = self.signed_bounds(a)
                        && (0..32).contains(&fraction)
                        && (low << fraction) > i128::from(i32::MIN)
                        && (high << fraction) <= i128::from(i32::MAX)
                    {
                        let shift = self.b.int(32, fraction);
                        let scaled = self.b.binary(BinaryOp::Shl, a, shift, Flags::default(), "");
                        let quotient = self.b.binary(BinaryOp::SDiv, scaled, b, Flags::default(), "");
                        self.define(instruction, quotient);
                        return Ok(());
                    }
                    let wide = self.b.context.types.int(64);
                    let shift = self.b.int(64, fraction);
                    let (a, b) = (self.b.cast(CastOp::SExt, a, wide, ""), self.b.cast(CastOp::SExt, b, wide, ""));
                    let scaled = self.b.binary(BinaryOp::Shl, a, shift, Flags::default(), "");
                    let quotient = self.b.binary(BinaryOp::SDiv, scaled, b, Flags::default(), "");
                    let result = self.b.cast(CastOp::Trunc, quotient, ty, "");
                    self.define(instruction, result);
                    return Ok(());
                }
                let (name, parameters) =
                    fixed(&mut self.b.context.types, op, ty).ok_or("fixed point of a non-integer")?;
                let callee =
                    Value::Constant(*self.tables.callees.get(&name).ok_or_else(|| format!("@{name} undeclared"))?);
                let fraction_value = fraction;
                let fraction = self.b.int(32, fraction);
                let function = function_type(&mut self.b.context.types, ty, parameters);
                let mut result = self.b.call(function, callee, &[a, b, fraction], "").expect("a fixed-point value");
                if op == Op::FixedDiv {
                    // `llvm.sdiv.fix` rounds toward negative infinity; a fixed
                    // point `/` truncates toward zero (the language spec). A
                    // negative quotient that is not exact is one too low: it
                    // is exact when `q * b == a << fraction` (the remainder is
                    // smaller than `b`, so the difference cannot wrap to zero).
                    let bits = self.b.context.types.int_bits(ty).ok_or("fixed point of a non-integer")?;
                    let zero = self.b.int(bits, 0);
                    let shift = self.b.int(bits, fraction_value);
                    let signs = self.b.binary(BinaryOp::Xor, a, b, Flags::default(), "");
                    let negative = self.b.icmp(IntPredicate::Slt, signs, zero, "");
                    let scaled = self.b.binary(BinaryOp::Shl, a, shift, Flags::default(), "");
                    let product = self.b.binary(BinaryOp::Mul, result, b, Flags::default(), "");
                    let inexact = self.b.icmp(IntPredicate::Ne, scaled, product, "");
                    let low = self.b.binary(BinaryOp::And, negative, inexact, Flags::default(), "");
                    let one = self.b.cast(CastOp::ZExt, low, ty, "");
                    result = self.b.binary(BinaryOp::Add, result, one, Flags::default(), "");
                }
                self.define(instruction, result);
            }
            Op::Fabs
            | Op::Fsqrt
            | Op::Fsin
            | Op::Fcos
            | Op::Fatan
            | Op::Flog2
            | Op::Fexp2
            | Op::Fln
            | Op::Fexp
            | Op::Fround => {
                let value = self.value(&instruction.operands[0])?;
                let ty = self.result_type(instruction.results[0])?;
                let result = self.intrinsic(op, value, ty)?.ok_or_else(|| format!("{op} of a non-float"))?;
                self.define(instruction, result);
            }
            Op::Fneg => {
                let value = self.value(&instruction.operands[0])?;
                let result = self.b.fneg(value, "");
                self.define(instruction, result);
            }
            Op::Call if instruction.callee.is_none() => {
                let site = self
                    .function
                    .calls
                    .iter()
                    .find(|one| one.instruction == instruction.id)
                    .ok_or("an indirect call without its ABI")?;
                let (convention, _) =
                    convention(&self.tables.spaces, site.cleanup, site.distance, site.convention.as_deref())?;
                let operands = self.operands(instruction)?;
                let [callee, ref arguments @ ..] = operands[..] else {
                    return Err("an indirect call of nothing".to_owned());
                };
                let through = self.answer(instruction);
                let returns = match instruction.results.first() {
                    Some(_) if through == Answer::Through => {
                        self.b.type_of(*arguments.last().ok_or("a floating result with no destination")?)
                    }
                    Some(_) if through == Answer::Address => self.b.context.types.ptr(0),
                    Some(&result) => self.result_type(result)?,
                    None => self.b.context.types.void(),
                };
                let parameters = arguments.iter().map(|&one| self.b.type_of(one)).collect();
                let ty = function_type(&mut self.b.context.types, returns, parameters);
                let order: Vec<usize> = (1..instruction.operands.len()).collect();
                let mut attributes = self.extensions(instruction, &order);
                attributes.extend(self.byval_arguments(instruction));
                if let Some(answer) =
                    self.raising_call(instruction.id, true, convention, ty, callee, arguments, &attributes)?
                {
                    let result = self.answered(instruction, through, answer)?;
                    self.define(instruction, result);
                }
            }
            Op::Call => {
                let callee = instruction.callee.as_deref().ok_or("a call without a callee")?;
                let operands = self.operands(instruction)?;
                let site = self.sites.get(&instruction.id).copied();
                let order =
                    site.and_then(|site| passed(site, operands.len())).unwrap_or_else(|| (0..operands.len()).collect());
                let arguments: Vec<Value> = order.iter().map(|&one| operands[one]).collect();
                let mut attributes = self.extensions(instruction, &order);
                attributes.extend(self.byval_arguments(instruction));
                for &(operand, fact) in
                    self.tables.argument_facts.get(&(self.function.id, instruction.id)).into_iter().flatten()
                {
                    let index = order
                        .iter()
                        .position(|&at| at as i64 == operand)
                        .ok_or("a fact of an argument the call does not pass")?;
                    attributes.push((index, fact.attribute().ok_or("an instruction flag of an argument")?));
                }
                let through = self.answer(instruction);
                let returns = match instruction.results[..] {
                    [_] if through == Answer::Through => {
                        self.b.type_of(*arguments.last().ok_or("a floating result with no destination")?)
                    }
                    [_] if through == Answer::Address => self.b.context.types.ptr(0),
                    [result] => self.result_type(result)?,
                    [] => self.b.context.types.void(),
                    ref results => {
                        let fields = results.iter().map(|&result| self.result_type(result)).collect::<Emit<_>>()?;
                        self.b.context.types.intern(Type::Struct { fields, packed: false })
                    }
                };
                if self.fallen_resume(callee) {
                    // Falling through, not by an error: "RESUME without
                    // error", raised as ERROR raises it, which the runtime
                    // places at this call.
                    let (convention, _) =
                        convention(&self.tables.spaces, model::StackCleanup::Callee, model::CallDistance::Far, None)?;
                    let number = self.b.int(16, handling::RESUME_WITHOUT_ERROR);
                    let (void, word) = (self.b.context.types.void(), self.b.context.types.int(16));
                    let ty = function_type(&mut self.b.context.types, void, vec![word]);
                    let raise = Value::Constant(self.tables.callees[handling::RAISE]);
                    self.raising_call(instruction.id, true, convention, ty, raise, &[number], &[])?;
                    return Ok(());
                }
                let result = match self.handling_call(callee, returns)? {
                    Some(result) => result,
                    None => {
                        let parameters = arguments.iter().map(|&one| self.b.type_of(one)).collect();
                        let ty = function_type(&mut self.b.context.types, returns, parameters);
                        let convention = self.tables.conventions[callee];
                        let raises = !self.tables.nounwind.iter().any(|one| one == callee);
                        let callee = Value::Constant(self.tables.callees[callee]);
                        self.raising_call(instruction.id, raises, convention, ty, callee, &arguments, &attributes)?
                    }
                };
                if let Some(result) = result {
                    if instruction.results.len() > 1 {
                        for (index, &one) in instruction.results.iter().enumerate() {
                            let field = self.b.extract_value(result, index as u32, "");
                            self.values.insert(one, field);
                        }
                    } else {
                        let result = self.answered(instruction, through, result)?;
                        self.define(instruction, result);
                    }
                }
            }
            other => return Err(format!("HIR {other}")),
        }
        Ok(())
    }

    /// Each argument narrower than the target's word (a near pointer), extended
    /// to it (the callee, clang's `signext`, trusts the caller's: a word
    /// zero-extended printed 49536 for -16000 at m32). The extension to a
    /// stack word, as its HIR type's signedness says: LLVM's signext and
    /// zeroext. `order` is the operands in argument order.
    fn extensions(
        &self,
        instruction: &model::Instruction,
        order: &[usize],
    ) -> Vec<(usize, Attribute)> {
        let (values, places) = (&self.value_types, &self.places);
        let classes = self
            .sites
            .get(&instruction.id)
            .map(|site| argument_classes(&site.memory, site.result_pointer))
            .unwrap_or_default();
        order
            .iter()
            .enumerate()
            .filter_map(|(index, &at)| {
                let ty = self.hir_type(operand_type(&instruction.operands[at], values, places));
                let signed = ty.signed.filter(|_| {
                    ty.kind == model::TypeKind::Integer && ty.width * 8 < i64::from(self.tables.layout.pointer(0).bits)
                })?;
                Some((index, Attribute::Flag(if signed { "signext" } else { "zeroext" }.into())))
            })
            .chain(classes)
            .collect()
    }

    /// The `byval` attribute of each argument of `instruction`'s call that is a
    /// large aggregate's address.
    fn byval_arguments(
        &mut self,
        instruction: &model::Instruction,
    ) -> Vec<(usize, Attribute)> {
        let Some(site) = self.sites.get(&instruction.id).copied() else {
            return Vec::new();
        };
        byval_attributes(&mut self.b.context.types, &site.byval, &site.byval_bytes)
    }

    /// How `instruction`'s result comes back.
    fn answer(
        &self,
        instruction: &model::Instruction,
    ) -> Answer {
        let Some(site) = self.sites.get(&instruction.id).copied() else {
            return Answer::Value;
        };
        answer(site, &instruction.results, |result| self.hir_type(self.value_types[&result]))
    }

    /// The call's answer: the float loaded from where it returned the
    /// address of, where it returned one.
    fn answered(
        &mut self,
        instruction: &model::Instruction,
        through: Answer,
        answer: Value,
    ) -> Emit<Value> {
        if through == Answer::Value {
            return Ok(answer);
        }
        let ty = self.result_type(instruction.results[0])?;
        Ok(self.b.load(ty, answer, false, ""))
    }

    /// A call of the declared `callee` by its convention.
    fn call(
        &mut self,
        callee: &str,
        arguments: &[Value],
        returns: TypeId,
    ) -> Option<Value> {
        let parameters = arguments.iter().map(|&one| self.b.type_of(one)).collect();
        let ty = function_type(&mut self.b.context.types, returns, parameters);
        let convention = self.tables.conventions[callee];
        let callee = Value::Constant(self.tables.callees[callee]);
        self.b.call_as(convention, ty, callee, arguments, "")
    }

    /// The call of the intrinsic `op` from `value` to `to` makes, declared
    /// before the body.
    fn intrinsic(
        &mut self,
        op: Op,
        value: Value,
        to: TypeId,
    ) -> Emit<Option<Value>> {
        let from = self.b.type_of(value);
        let Some(name) = intrinsic(&self.b.context.types, op, from, to) else { return Ok(None) };
        let callee = Value::Constant(*self.tables.callees.get(&name).ok_or_else(|| format!("@{name} undeclared"))?);
        let ty = function_type(&mut self.b.context.types, to, vec![from]);
        Ok(self.b.call(ty, callee, &[value], ""))
    }

    /// A shift count at the shifted value's width.
    fn count(
        &mut self,
        value: Value,
        ty: TypeId,
    ) -> Emit<Value> {
        let from = self.b.type_of(value);
        if from == ty {
            return Ok(value);
        }
        let types = &self.b.context.types;
        match (types.int_bits(from), types.int_bits(ty)) {
            (Some(a), Some(b)) if a < b => Ok(self.b.cast(CastOp::ZExt, value, ty, "")),
            (Some(_), Some(_)) => Ok(self.b.cast(CastOp::Trunc, value, ty, "")),
            _ => Err(format!("operands of {} and {}", types.display(from), types.display(ty))),
        }
    }

    /// The constant 0 of integer type `ty`.
    fn convert_constant_zero(
        &mut self,
        ty: TypeId,
    ) -> Emit<Value> {
        let bits = self.b.context.types.int_bits(ty).ok_or("a zero of a non-integer")?;
        Ok(self.b.int(bits, 0))
    }

    fn convert(
        &mut self,
        value: Value,
        signed: bool,
        to: TypeId,
    ) -> Emit<Value> {
        let from = self.b.type_of(value);
        if from == to {
            return Ok(value);
        }
        let types = &self.b.context.types;
        let op = match (types.get(from), types.get(to)) {
            (Type::Int(a), Type::Int(b)) if a > b => CastOp::Trunc,
            (Type::Int(_), Type::Int(_)) if signed => CastOp::SExt,
            (Type::Int(_), Type::Int(_)) => CastOp::ZExt,
            (Type::Int(_), Type::Float(_)) if signed => CastOp::SIToFP,
            (Type::Int(_), Type::Float(_)) => CastOp::UIToFP,
            (Type::Float(a), Type::Float(b)) if float_bits(*a) < float_bits(*b) => CastOp::FPExt,
            (Type::Float(a), Type::Float(b)) if float_bits(*a) > float_bits(*b) => CastOp::FPTrunc,
            (Type::Float(_), Type::Int(_)) => return Ok(self.intrinsic(Op::Convert, value, to)?.expect("a rounding")),
            (Type::Int(_), Type::Pointer(_)) => CastOp::IntToPtr,
            (Type::Pointer(_), Type::Int(_)) => CastOp::PtrToInt,
            (Type::Pointer(_), Type::Pointer(_)) => CastOp::AddrSpaceCast,
            (a, b) => return Err(format!("a conversion from {a:?} to {b:?}")),
        };
        Ok(self.b.cast(op, value, to, ""))
    }

    fn terminator(
        &mut self,
        terminator: &model::Terminator,
    ) -> Emit<()> {
        match terminator.kind {
            TerminatorKind::Jump => self.b.br(self.block(terminator.targets[0])),
            TerminatorKind::Branch => {
                // A comparison's own `i1`, as clang branches
                // (`EmitBranchOnBoolExpr`): its widened result
                // is nonzero exactly when it holds.
                let truth = match &terminator.operands[0] {
                    Operand::ValueRef(one) => self.truths.get(&one.value).copied(),
                    _ => None,
                };
                let condition = match truth {
                    Some(truth) => truth,
                    None => {
                        let value = self.value(&terminator.operands[0])?;
                        let bits =
                            self.b.context.types.int_bits(self.b.type_of(value)).ok_or("a branch on a non-integer")?;
                        let zero = self.b.int(bits, 0);
                        self.b.icmp(IntPredicate::Ne, value, zero, "")
                    }
                };
                self.b.cond_br(condition, self.block(terminator.targets[0]), self.block(terminator.targets[1]));
            }
            TerminatorKind::Switch => {
                let value = self.value(&terminator.operands[0])?;
                let bits = self.b.context.types.int_bits(self.b.type_of(value)).ok_or("a switch on a non-integer")?;
                let cases: Vec<(Value, BlockId)> = terminator
                    .cases
                    .iter()
                    .map(|&(case, target)| (self.b.int(bits, i128::from(case)), self.block(target)))
                    .collect();
                self.b.switch(value, self.block(terminator.targets[0]), &cases);
            }
            TerminatorKind::Return if self.outlined.is_some() => {
                // The module handler run to the module's end is "No
                // RESUME", raised with trapping off: it ends the program.
                let (convention, _) =
                    convention(&self.tables.spaces, model::StackCleanup::Callee, model::CallDistance::Far, None)?;
                let (void, word) = (self.b.context.types.void(), self.b.context.types.int(16));
                let ty = function_type(&mut self.b.context.types, void, vec![word]);
                let raise = Value::Constant(self.tables.callees[handling::RAISE]);
                let number = self.b.int(16, handling::NO_RESUME);
                self.b.call_as(convention, ty, raise, &[number], "");
                self.b.unreachable();
            }
            TerminatorKind::Return => {
                let mut value = terminator.operands.first().map(|one| self.value(one)).transpose()?;
                if let Some(destination) = self.destination {
                    // No value stores nothing, and the caller still loads
                    // through what comes back.
                    if let Some(result) = value {
                        self.b.store(result, destination, false);
                    }
                    value = Some(destination);
                }
                let Type::Function { returns, .. } = self.b.context.types.get(self.b.function.ty).clone() else {
                    unreachable!("a function type")
                };
                if value.is_none() && !self.b.context.types.is_void(returns) {
                    // No value from a function that has one: nothing the caller
                    // may read.
                    value = Some(Value::Constant(
                        self.b.context.constant(Constant { ty: returns, kind: ConstantKind::Poison }),
                    ));
                }
                self.b.ret(value);
            }
            TerminatorKind::Unreachable => self.b.unreachable(),
        }
        Ok(())
    }
}

/// A comparison's signed, unsigned and floating predicates.
fn comparison(op: Op) -> Option<(IntPredicate, IntPredicate, FloatPredicate)> {
    Some(match op {
        Op::Eq => (IntPredicate::Eq, IntPredicate::Eq, FloatPredicate::Oeq),
        Op::Ne => (IntPredicate::Ne, IntPredicate::Ne, FloatPredicate::Une),
        Op::Lt | Op::Below => (IntPredicate::Slt, IntPredicate::Ult, FloatPredicate::Olt),
        Op::Le | Op::BelowEq => (IntPredicate::Sle, IntPredicate::Ule, FloatPredicate::Ole),
        Op::Gt | Op::Above => (IntPredicate::Sgt, IntPredicate::Ugt, FloatPredicate::Ogt),
        Op::Ge | Op::AboveEq => (IntPredicate::Sge, IntPredicate::Uge, FloatPredicate::Oge),
        _ => return None,
    })
}
