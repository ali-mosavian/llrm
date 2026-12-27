//! Modules, global values, functions, blocks and instructions, as LLVM has
//! them. A function's values, instructions and blocks live in arenas whose
//! ids are never reused; `layout` and each block's list give the order.

use crate::bodymemo::BodyMemo;
use crate::context::{ConstantId, Context, GlobalId};
use crate::metadatakind::MetadataKind;
use crate::opcode::{Attribute, Flags, Opcode};
use crate::shared::Shared;
use crate::types::{Type, TypeId};

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ValueId(pub u32);

impl crate::dense::Dense for ValueId {
    fn index(self) -> usize {
        self.0 as usize
    }
    fn at(index: usize) -> Self {
        Self(u32::try_from(index).expect("an id fits u32"))
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BlockId(pub u32);

impl crate::dense::Dense for BlockId {
    fn index(self) -> usize {
        self.0 as usize
    }
    fn at(index: usize) -> Self {
        Self(u32::try_from(index).expect("an id fits u32"))
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct InstId(pub u32);

impl crate::dense::Dense for InstId {
    fn index(self) -> usize {
        self.0 as usize
    }
    fn at(index: usize) -> Self {
        Self(u32::try_from(index).expect("an id fits u32"))
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct MetadataId(pub u32);

/// An instruction's operand: a local value, a constant (a global value is
/// one), or a block.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Operand {
    Value(ValueId),
    Constant(ConstantId),
    Block(BlockId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ValueDef {
    Argument(u32),
    Instruction(InstId),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ValueData {
    pub ty: TypeId,
    pub name: Option<String>,
    pub def: ValueDef,
}

/// The metadata kind of a load of an array descriptor's word: a frontend's
/// statement that a selector made from it names the array's segment, not a
/// forged one (`llrm_analysis::forging`).
pub const DESCRIPTOR_WORD: &str = "llrm.descriptor";

#[derive(Clone, Debug)]
pub struct Instruction {
    pub opcode: Opcode,
    /// The result's type; `void` when there is none.
    pub ty: TypeId,
    pub operands: Vec<Operand>,
    pub flags: Flags,
    pub result: Option<ValueId>,
    pub metadata: Vec<(MetadataKind, MetadataId)>,
    /// The previous and next instruction in its block, as an id + 1 (0: none):
    /// the block list's links, beside the payload they lead to so that a walk
    /// reads one record per instruction. Not part of what the instruction is.
    #[doc(hidden)]
    pub link: (u32, u32),
}

/// Two instructions are equal by what they are, not by where they stand.
impl PartialEq for Instruction {
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        self.opcode == other.opcode
            && self.ty == other.ty
            && self.operands == other.operands
            && self.flags == other.flags
            && self.result == other.result
            && self.metadata == other.metadata
    }
}

impl Instruction {
    /// `Instruction::isIdenticalToWhenDefined`
    /// ([Instruction.cpp:1008](https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/IR/Instruction.cpp#L1008)):
    /// the same operation on the same operands (a phi's blocks are among
    /// them), ignoring the flags and the metadata.
    pub fn is_identical_to_when_defined(
        &self,
        other: &Instruction,
    ) -> bool {
        self.opcode == other.opcode && self.ty == other.ty && self.operands == other.operands
    }
}

/// A basic block. Its instructions are a doubly linked list through the
/// function's `link` arena (LLVM's `simple_ilist`): the block holds the first,
/// the last and the count, so an insert, an erase or a move at a known
/// instruction is O(1). Read it with `Function::iter_block`, `first`, `last`
/// and `next_in_block`; no `Vec` of it is kept.
#[derive(Clone, Debug, Default)]
pub struct Block {
    pub name: Option<String>,
    /// The first and last instruction, as an id + 1 (0: none).
    pub(crate) head: u32,
    pub(crate) tail: u32,
    pub(crate) len: u32,
    pub(crate) erased: bool,
    /// In the function's layout.
    pub(crate) placed: bool,
}

/// Two blocks are equal by what they hold, not by whether their view is built.
impl PartialEq for Block {
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        self.name == other.name
            && self.head == other.head
            && self.tail == other.tail
            && self.len == other.len
            && self.erased == other.erased
            && self.placed == other.placed
    }
}

impl Block {
    /// `BasicBlock::front`.
    pub fn first(&self) -> Option<InstId> {
        (self.head != 0).then(|| InstId(self.head - 1))
    }

    /// `BasicBlock::back`.
    pub fn last(&self) -> Option<InstId> {
        (self.tail != 0).then(|| InstId(self.tail - 1))
    }

    /// `BasicBlock::size`.
    pub fn len(&self) -> usize {
        self.len as usize
    }

    /// `BasicBlock::empty`.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

/// `Function::iter_block`: the links from the head, its size hint the block's
/// `len`, so a collect allocates once.
struct BlockIter<'f> {
    function: &'f Function,
    at: u32,
    left: usize,
}

impl Iterator for BlockIter<'_> {
    type Item = InstId;

    fn next(&mut self) -> Option<InstId> {
        (self.at != 0).then(|| {
            let inst = InstId(self.at - 1);
            self.at = self.function.instructions[inst.0 as usize].link.1;
            self.left = self.left.saturating_sub(1);
            inst
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, None)
    }
}

/// Each instruction's place in its block, numbered lazily like LLVM's
/// `Instruction::Order` (`BasicBlock::renumberInstructions`): an edit of a
/// block invalidates it, the next ask renumbers the block once. Not part of
/// what a function is: a copy starts with none and two functions compare equal
/// whatever they hold.
#[derive(Default)]
pub(crate) struct OrderCache(pub(crate) std::cell::RefCell<OrderNumbers>);

#[derive(Default)]
pub(crate) struct OrderNumbers {
    /// By instruction.
    pub(crate) at: Vec<u32>,
    /// By block: whether the numbers of its instructions are true.
    pub(crate) valid: Vec<bool>,
}

impl OrderCache {
    pub(crate) fn invalidate(
        &self,
        block: BlockId,
    ) {
        let mut numbers = self.0.borrow_mut();
        if let Some(one) = numbers.valid.get_mut(block.0 as usize) {
            *one = false;
        }
    }
}

impl Clone for OrderCache {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl std::fmt::Debug for OrderCache {
    fn fmt(
        &self,
        out: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        out.write_str("OrderCache")
    }
}

impl PartialEq for OrderCache {
    fn eq(
        &self,
        _: &Self,
    ) -> bool {
        true
    }
}

/// Each block's index in the layout, by block number (`u32::MAX`: not
/// placed), made on the first ask after an edit of the layout. Not part of what
/// a function is: a copy starts with none and two functions compare equal
/// whatever they hold.
#[derive(Default)]
pub(crate) struct BlockPlaces(pub(crate) std::cell::RefCell<Option<Vec<u32>>>);

impl BlockPlaces {
    pub(crate) fn invalidate(&self) {
        *self.0.borrow_mut() = None;
    }
}

impl Clone for BlockPlaces {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl std::fmt::Debug for BlockPlaces {
    fn fmt(
        &self,
        out: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        out.write_str("BlockPlaces")
    }
}

impl PartialEq for BlockPlaces {
    fn eq(
        &self,
        _: &Self,
    ) -> bool {
        true
    }
}

thread_local! {
    static PLACES_BUILT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times this thread made a function's block places, for a test that
/// asking for k blocks' places does not walk the layout k times.
pub fn block_places_built() -> usize {
    PLACES_BUILT.with(std::cell::Cell::get)
}

/// What a debugger is told of a source variable, from a point of the code on:
/// where it lives in memory, what it is, or that nothing says. Not an
/// instruction: no pass counts it, and a use of a value in one keeps nothing
/// alive.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DebugWhat {
    /// The variable is in the memory this address names, from here on
    /// (`llvm.dbg.declare`).
    Declare(Operand),
    /// The variable is this value, from here until the next record of the
    /// variable (`llvm.dbg.value`).
    Value(Operand),
    /// The variable is what its expression makes of these values, from here
    /// until the next record of the variable (`llvm.dbg.value` with a
    /// `!DIArgList`, `DW_OP_LLVM_arg n` naming the n-th): the list is
    /// [`Function::debug_args`].
    Args(u32),
    /// `bytes` of the variable from byte `offset` are this value, from here on
    /// (`DW_OP_piece`): an aggregate the optimiser split.
    Piece { value: Operand, offset: u32, bytes: u32 },
    /// Nothing says where those bytes are: their value was deleted.
    GonePiece { offset: u32, bytes: u32 },
    /// Nothing says where it is: its value was deleted.
    Gone,
    /// The variable's assignment `id` stored `value`, or is in memory at
    /// `address` (`#dbg_assign`, assignment tracking): `value` is the
    /// record's value and the expression the record's own; a deleted value or
    /// address, or one written `poison` or `undef`, is none.
    Assign { value: Option<Operand>, address: Option<Operand>, id: MetadataId, address_expression: MetadataId },
}

/// One such statement, standing before the instruction it names. The variable
/// is a node of [`debuginfo`](crate::debuginfo).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DebugRecord {
    pub before: InstId,
    pub variable: MetadataId,
    pub what: DebugWhat,
    /// Of clang's `#dbg_declare(ptr %x, !var, !DIExpression(), !loc)`: the
    /// expression and the location it was written with.
    pub expression: Option<MetadataId>,
    pub location: Option<MetadataId>,
}

/// An operand slot: which instruction, and which of its operands.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Use {
    pub user: InstId,
    pub index: u32,
}

/// What a mutation did, in order, for the rewrite ledger. Positions are
/// where the instruction was or went: before `next` in `block`, or at its
/// end when `next` is `None`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Change {
    Inserted {
        inst: InstId,
        block: BlockId,
        next: Option<InstId>,
    },
    Cloned {
        from: InstId,
        to: InstId,
    },
    Moved {
        inst: InstId,
        block: BlockId,
        next: Option<InstId>,
        from: BlockId,
    },
    Rewritten(InstId),
    /// Every use of `value` is about to become an operand that is the same
    /// value (`replace_value`: a common subexpression, a load's stored value, a
    /// constant folded to), each as an `Operand` entry then a `Rewritten`
    /// one. What an analysis said of any value stays true.
    Substituted {
        from: ValueId,
        to: Operand,
    },
    /// Operand `index` of `inst` was `was`: logged before the `Rewritten` of
    /// the change, by what reads what an instruction read before (the
    /// liveness of a value it stopped reading, the edge a branch stopped
    /// taking).
    Operand {
        inst: InstId,
        index: u32,
        was: Operand,
    },
    /// The operands of `inst` were `was`, before the `Rewritten` that follows.
    Operands {
        inst: InstId,
        was: Box<[Operand]>,
    },
    Erased {
        inst: InstId,
        block: BlockId,
        next: Option<InstId>,
    },
    BlockCreated(BlockId),
    BlockErased(BlockId),
    /// Parameters were inserted or removed: what a body says of its arguments
    /// (a parameter's index, the function's type) is other than it was, though
    /// no instruction is.
    Parameters,
}

/// A function's log of changes. A copy is another function (`Lineage`), whose
/// edits from then on are its own: it starts with an empty log, as a copy that
/// carried the original's (up to 64k changes, cloned for each numbering of a
/// body) cost 16% of compiling a program with a hundred inlines. The log is no
/// part of what a function is, so two functions are equal whatever they logged.
#[derive(Debug, Default)]
pub(crate) struct ChangeLog(pub(crate) Vec<Change>);

impl Clone for ChangeLog {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for ChangeLog {
    fn eq(
        &self,
        _: &Self,
    ) -> bool {
        true
    }
}

thread_local! {
    static STAMPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many times this thread has hashed a function's attributes, for a test
/// that the manager does it once per invalidation, not once per result.
pub fn attribute_stamps() -> usize {
    STAMPS.with(std::cell::Cell::get)
}

static NEXT_LINEAGE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Which function a log of changes belongs to, and how many changes it has
/// held: `take_changes` drains the log and leaves the count. A copy of a
/// function is another one, as its edits from then on are its own.
#[derive(Debug)]
pub(crate) struct Lineage {
    uid: u64,
    /// Which fork of the history this is (`Function::fork` makes another).
    branch: u64,
    /// The branches this one forked from, each with the position it forked at:
    /// a mark in one of them, at or before that position, is a point in this
    /// history too.
    ancestors: Vec<(u64, usize)>,
    logged: usize,
}

impl Default for Lineage {
    fn default() -> Self {
        let uid = NEXT_LINEAGE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Self { uid, branch: uid, ancestors: Vec::new(), logged: 0 }
    }
}

impl Clone for Lineage {
    fn clone(&self) -> Self {
        crate::counts::bump(crate::counts::Event::FunctionClones);
        let uid = NEXT_LINEAGE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Self { uid, branch: uid, ancestors: Vec::new(), logged: self.logged }
    }
}

/// Equal whatever the history: two functions with the same body are equal.
impl PartialEq for Lineage {
    fn eq(
        &self,
        _: &Self,
    ) -> bool {
        true
    }
}

/// A point in one function's history, to ask what changed since.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Mark {
    uid: u64,
    /// The fork of the function this point is in: two forks edited apart share
    /// a `uid` and can both log a change at one `at`, and are not one point.
    branch: u64,
    at: usize,
}

impl Mark {
    /// How many changes the function had logged at this point.
    pub fn position(&self) -> usize {
        self.at
    }

    /// The function's history this is a point in: equal for the points of one
    /// function, other for a copy of it, which has its own.
    pub fn lineage(&self) -> u64 {
        self.uid
    }

    /// Whether `other` is a point in the same function's history: not a copy
    /// that took its own.
    pub fn same_history(
        self,
        other: Mark,
    ) -> bool {
        self.uid == other.uid
    }
}

/// A function: its values, instructions and blocks in arenas whose ids are
/// never reused, their use lists, and the log of what changed. The arenas
/// are private so that every change goes through `edit`, which keeps the
/// use lists true.
#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    /// The function type.
    pub ty: TypeId,
    pub parameter_attrs: Vec<Vec<Attribute>>,
    pub return_attrs: Vec<Attribute>,
    pub attrs: Vec<Attribute>,
    /// `define ... !dbg !10 {`: the function's metadata attachments.
    pub metadata: Vec<(MetadataKind, MetadataId)>,
    pub personality: Option<ConstantId>,
    /// LLVM's calling convention number; 0 is C's.
    pub calling_convention: u32,
    pub(crate) void: TypeId,
    pub(crate) parameters: Vec<ValueId>,
    /// Shared, as `instructions`, by the copies of the function until an edit.
    pub(crate) values: Shared<Vec<ValueData>>,
    pub(crate) instructions: Shared<Vec<Instruction>>,
    /// Each instruction's block; `None` while unplaced or once erased.
    pub(crate) parent: Vec<Option<BlockId>>,
    pub(crate) erased: Vec<bool>,
    pub(crate) blocks: Vec<Block>,
    /// The blocks in order, entry first; empty for a declaration.
    pub(crate) layout: Vec<BlockId>,
    pub(crate) uses: crate::uselist::UseLists,
    /// Each instruction's (previous, next) in its block, as an id + 1 (0:
    /// none): the block lists' links.
    pub(crate) order: OrderCache,
    /// Each placed block's index in `layout`, made when asked and dropped by an
    /// edit of the layout.
    pub(crate) places: BlockPlaces,
    /// The globals the body names but as a callee (`callgraph::named_by`).
    pub(crate) named: BodyMemo<std::sync::Arc<std::collections::BTreeSet<GlobalId>>>,
    pub(crate) changes: ChangeLog,
    /// How many edits of each kind the function has had: no part of what it is.
    pub(crate) epochs: crate::touched::Epochs,
    /// How many changes `take_changes` has handed out: the log keeps them, so
    /// an analysis computed before can still be brought up to date.
    pub(crate) taken: usize,
    /// What `-g` says of its variables, kept true by the edits that move,
    /// replace or erase what it names.
    pub(crate) debug_records: Vec<DebugRecord>,
    /// The variables a record of which went with the code it stood in (a block
    /// erased): what is said of them is not all that was.
    pub(crate) debug_dropped: Vec<MetadataId>,
    /// The values of each `!DIArgList` a record names ([`DebugWhat::Args`]).
    pub(crate) debug_arglists: Vec<Vec<Operand>>,
    /// The position each parameter had when the function was made, once one was
    /// removed or added; empty while none moved.
    pub(crate) parameter_origins: Vec<Option<usize>>,
    pub(crate) lineage: Lineage,
    /// The names of the live values and blocks, for `unique_name`.
    pub(crate) names: NameIndex,
    /// The blocks some `blockaddress` names (`BasicBlock::hasAddressTaken`):
    /// an `indirectbr` or a table may reach one by an address no edge shows.
    pub(crate) address_taken: Vec<BlockId>,
    /// Where the address of a block that was replaced by another now points
    /// (`BlockAddress::handleOperandChange`): (old, new).
    pub(crate) address_forward: Vec<(BlockId, BlockId)>,
}

/// A count per name held by a live value or block, made at the first new name
/// and kept by the edits after it, and per base name the number below which
/// every `base{n}` is taken. A cache: it is never part of what two functions
/// are equal by.
#[derive(Clone, Debug, Default)]
pub(crate) struct NameIndex(pub(crate) Option<Shared<Names>>);

#[derive(Clone, Debug, Default)]
pub(crate) struct Names {
    pub(crate) held: crate::hash::HashMap<String, u32>,
    pub(crate) taken_below: crate::hash::HashMap<String, u32>,
}

impl PartialEq for NameIndex {
    fn eq(
        &self,
        _: &Self,
    ) -> bool {
        true
    }
}

impl Function {
    /// The function is built for size (`optsize` or `minsize`).
    pub fn optimizes_for_size(&self) -> bool {
        self.attrs
            .iter()
            .any(
                |attr| matches!(
                    attr,
                    Attribute::Flag(name) if name == "optsize" || name == "minsize"
                ),
            )
    }

    /// Whether `inst` is a `llvm.experimental.noalias.scope.decl` call, which
    /// MIR spells as a `!noalias.scope.decl` attachment.
    pub fn is_noalias_scope_decl(
        &self,
        inst: InstId,
    ) -> bool {
        self.instruction(inst).metadata.iter().any(|(kind, _)| kind == crate::print::SCOPE_DECL_KIND)
    }

    pub(crate) fn new(
        ty: TypeId,
        void: TypeId,
    ) -> Self {
        Self {
            ty,
            parameter_attrs: Vec::new(),
            return_attrs: Vec::new(),
            attrs: Vec::new(),
            metadata: Vec::new(),
            personality: None,
            calling_convention: 0,
            void,
            parameters: Vec::new(),
            values: Shared::default(),
            instructions: Shared::default(),
            parent: Vec::new(),
            erased: Vec::new(),
            blocks: Vec::new(),
            layout: Vec::new(),
            uses: Default::default(),
            order: OrderCache::default(),
            places: BlockPlaces::default(),
            named: BodyMemo::default(),
            changes: ChangeLog::default(),
            epochs: crate::touched::Epochs::default(),
            taken: 0,
            debug_records: Vec::new(),
            debug_dropped: Vec::new(),
            debug_arglists: Vec::new(),
            parameter_origins: Vec::new(),
            lineage: Lineage::default(),
            names: NameIndex::default(),
            address_taken: Vec::new(),
            address_forward: Vec::new(),
        }
    }

    /// `BasicBlock::hasAddressTaken`: a `blockaddress` names `block`, so it
    /// may be reached from anywhere and its label must stay.
    #[inline]
    pub fn has_address_taken(
        &self,
        block: BlockId,
    ) -> bool {
        !self.address_taken.is_empty() && self.address_taken.contains(&block)
    }

    /// `isa<IndirectBrInst>(block->getTerminator())`: the edges out of the
    /// block go by an address, so none of them can be split.
    #[inline]
    pub fn ends_in_indirect_branch(
        &self,
        block: BlockId,
    ) -> bool {
        self.terminator(block).is_some_and(|last| self.instruction(last).opcode == Opcode::IndirectBr)
    }

    /// The blocks whose address is taken and that are still in the function:
    /// each is where a `blockaddress` of it, or of a block it replaced, lands.
    pub fn address_taken_blocks(&self) -> impl Iterator<Item = BlockId> + '_ {
        self.address_taken.iter().filter_map(|&block| self.resolve_block_address(block)).collect::<Vec<_>>().into_iter()
    }

    /// Whether any block has its address taken.
    #[inline]
    pub fn has_any_address_taken(&self) -> bool {
        !self.address_taken.is_empty()
    }

    /// The block `blockaddress(block)` is the address of now: `block` after the
    /// blocks it was replaced by, or `None` where it was erased with nothing
    /// to replace it (LLVM's `inttoptr 1`: an address no `indirectbr` lists).
    pub fn resolve_block_address(
        &self,
        block: BlockId,
    ) -> Option<BlockId> {
        let mut at = block;
        // Each forward is recorded once, so a chain is as short as the
        // forwards.
        for _ in 0..=self.address_forward.len() {
            match self.address_forward.iter().find(|(old, _)| *old == at) {
                Some(&(_, new)) => at = new,
                None => return self.is_placed(at).then_some(at),
            }
        }
        None
    }

    /// No block's address is taken: every `blockaddress` of this function was
    /// replaced (`IndirectBrExpandPass` makes them integers).
    pub fn clear_address_taken(&mut self) {
        self.address_taken.clear();
        self.address_forward.clear();
    }

    /// Records that a `blockaddress` names `block`.
    pub fn mark_address_taken(
        &mut self,
        block: BlockId,
    ) {
        if !self.address_taken.contains(&block) {
            self.address_taken.push(block);
        }
    }

    /// An operand's type; a block has none.
    #[inline]
    pub fn operand_type(
        &self,
        context: &Context,
        operand: Operand,
    ) -> Option<TypeId> {
        match operand {
            Operand::Value(id) => Some(self.value(id).ty),
            Operand::Constant(id) => Some(context.get(id).ty),
            Operand::Block(_) => None,
        }
    }

    pub fn is_declaration(&self) -> bool {
        self.layout.is_empty()
    }

    /// `Function::hasOptNone`: the source asked for no optimization of the
    /// body.
    pub fn has_opt_none(&self) -> bool {
        self.attrs.iter().any(|attr| matches!(attr, Attribute::Flag(flag) if flag == "optnone"))
    }

    /// The body is one `unreachable`: what the inliner leaves of a private
    /// function at its last inlined call, in place of the deletion the pin's
    /// CGSCC walk makes (`removeDeadFunctions`). No pass has a use for it.
    pub fn is_deleted(&self) -> bool {
        let mut body = self.walk();
        body.next().is_some_and(|(_, inst)| self.instruction(inst).opcode == Opcode::Unreachable)
            && body.next().is_none()
    }

    /// Its declaration: type, attributes and unnamed parameters, no body.
    pub fn declaration(&self) -> Function {
        let mut out = Function::new(self.ty, self.void);
        out.parameter_attrs = self.parameter_attrs.clone();
        out.return_attrs = self.return_attrs.clone();
        out.attrs = self.attrs.clone();
        out.calling_convention = self.calling_convention;
        for &parameter in &self.parameters {
            out.parameters.push(ValueId(out.values.len() as u32));
            out.values.push(ValueData { name: None, ..self.value(parameter).clone() });
            out.uses.push_value();
        }
        out
    }

    /// Whether `declared` is this function's `declaration()`, found without
    /// making one.
    pub fn declares(
        &self,
        declared: &Function,
    ) -> bool {
        self.ty == declared.ty
            && self.void == declared.void
            && self.calling_convention == declared.calling_convention
            && self.attrs == declared.attrs
            && self.return_attrs == declared.return_attrs
            && self.parameter_attrs == declared.parameter_attrs
            && self.parameters.len() == declared.parameters.len()
            && self.parameters.iter().zip(&declared.parameters).all(|(one, other)| {
                let (mine, theirs) = (self.value(*one), declared.value(*other));
                mine.ty == theirs.ty && mine.def == theirs.def && theirs.name.is_none()
            })
    }

    pub fn parameters(&self) -> &[ValueId] {
        &self.parameters
    }

    /// The position parameter `at` had when the function was made, none for one
    /// the passes added: what `-g` names a parameter by.
    pub fn parameter_origin(
        &self,
        at: usize,
    ) -> Option<usize> {
        if self.parameter_origins.is_empty() { Some(at) } else { self.parameter_origins.get(at).copied().flatten() }
    }

    pub fn value(
        &self,
        id: ValueId,
    ) -> &ValueData {
        &self.values[id.0 as usize]
    }

    /// How many instructions were ever made, erased ones too: the next is
    /// `InstId(count)`.
    /// How many values the function has made, parameters and results, the ids a
    /// table of them spans.
    pub fn value_count(&self) -> usize {
        self.values.len()
    }

    pub fn instruction_count(&self) -> usize {
        self.instructions.len()
    }

    /// How many instructions the function holds room for before it grows.
    pub fn instruction_capacity(&self) -> usize {
        self.instructions.capacity()
    }

    /// The instructions in the layout (`Function::getInstructionCount`): the
    /// erased and unplaced are not counted.
    pub fn live_instructions(&self) -> usize {
        self.layout.iter().map(|&block| self.iter_block(block).count()).sum()
    }

    /// Each instruction's index in its block, by id; erased and unplaced ones
    /// are zero.
    pub fn positions(&self) -> Vec<u32> {
        crate::counts::bump(crate::counts::Event::Positions);
        let mut positions = vec![0; self.instructions.len()];
        for &block in self.layout() {
            for (index, inst) in self.iter_block(block).enumerate() {
                positions[inst.0 as usize] = index as u32;
            }
        }
        positions
    }

    pub fn instruction(
        &self,
        id: InstId,
    ) -> &Instruction {
        &self.instructions[id.0 as usize]
    }

    pub fn block(
        &self,
        id: BlockId,
    ) -> &Block {
        &self.blocks[id.0 as usize]
    }

    /// `BasicBlock::begin` to `end`: a cursor over the links.
    pub fn iter_block(
        &self,
        id: BlockId,
    ) -> impl Iterator<Item = InstId> + '_ {
        let block = &self.blocks[id.0 as usize];
        BlockIter { function: self, at: block.head, left: block.len as usize }
    }

    /// `inst`'s number in its block, the block renumbered if an edit made its
    /// numbers false.
    fn number_of(
        &self,
        inst: InstId,
    ) -> Option<(BlockId, u32)> {
        let block = self.parent(inst)?;
        let mut numbers = self.order.0.borrow_mut();
        if numbers.valid.len() < self.blocks.len() {
            numbers.valid.resize(self.blocks.len(), false);
        }
        if numbers.at.len() < self.instructions.len() {
            numbers.at.resize(self.instructions.len(), 0);
        }
        if !numbers.valid[block.0 as usize] {
            for (at, one) in self.iter_block(block).enumerate() {
                numbers.at[one.0 as usize] = at as u32;
            }
            numbers.valid[block.0 as usize] = true;
        }
        Some((block, numbers.at[inst.0 as usize]))
    }

    /// `inst`'s index in its block, a block's numbers made once and kept until
    /// an edit of it: with the block's place in the layout, `inst`'s place in
    /// program order, without walking the function (`positions`).
    pub fn number_in_block(
        &self,
        inst: InstId,
    ) -> Option<u32> {
        self.number_of(inst).map(|(_, number)| number)
    }

    /// `Instruction::getNextNode`: what follows `inst` in its block.
    pub fn next_in_block(
        &self,
        inst: InstId,
    ) -> Option<InstId> {
        self.parent(inst)?;
        match self.instructions[inst.0 as usize].link.1 {
            0 => None,
            n => Some(InstId(n - 1)),
        }
    }

    /// `Instruction::getPrevNode`: what stands before `inst` in its block.
    pub fn prev_in_block(
        &self,
        inst: InstId,
    ) -> Option<InstId> {
        self.parent(inst)?;
        match self.instructions[inst.0 as usize].link.0 {
            0 => None,
            n => Some(InstId(n - 1)),
        }
    }

    /// `Instruction::comesBefore`: whether `a` stands before `b` in their one
    /// block (false for two in different blocks, or one that is not placed).
    pub fn comes_before(
        &self,
        a: InstId,
        b: InstId,
    ) -> bool {
        match (self.number_of(a), self.number_of(b)) {
            (Some((x, i)), Some((y, j))) => x == y && i < j,
            _ => false,
        }
    }

    pub fn layout(&self) -> &[BlockId] {
        &self.layout
    }

    /// `block`'s index in the layout: one walk of the layout after an edit of
    /// it, however many blocks are asked.
    pub fn layout_index(
        &self,
        block: BlockId,
    ) -> Option<usize> {
        let mut places = self.places.0.borrow_mut();
        let places = places.get_or_insert_with(|| {
            PLACES_BUILT.with(|built| built.set(built.get() + 1));
            let mut made = vec![u32::MAX; self.blocks.len()];
            for (at, one) in self.layout.iter().enumerate() {
                made[one.0 as usize] = at as u32;
            }
            made
        });
        places.get(block.0 as usize).copied().filter(|&at| at != u32::MAX).map(|at| at as usize)
    }

    /// Whether `block` is in the layout.
    pub fn is_placed(
        &self,
        block: BlockId,
    ) -> bool {
        self.blocks.get(block.0 as usize).is_some_and(|one| one.placed)
    }

    pub fn entry(&self) -> Option<BlockId> {
        self.layout.first().copied()
    }

    /// One more than the largest block number: LLVM's `getMaxNumber`.
    pub fn block_capacity(&self) -> usize {
        self.blocks.len()
    }

    /// The block holding `inst`, while it is placed.
    pub fn parent(
        &self,
        inst: InstId,
    ) -> Option<BlockId> {
        self.parent[inst.0 as usize]
    }

    pub fn is_erased(
        &self,
        inst: InstId,
    ) -> bool {
        self.erased[inst.0 as usize]
    }

    pub fn users(
        &self,
        value: ValueId,
    ) -> crate::uselist::Users<'_> {
        self.uses.users(crate::uselist::Held::Value(value.0))
    }

    /// The operand slots naming the interned `constant`.
    pub fn constant_users(
        &self,
        constant: crate::context::ConstantId,
    ) -> crate::uselist::Users<'_> {
        self.uses.users(crate::uselist::Held::Constant(constant.index() as u32))
    }

    /// The operand slots naming `block`: terminators'.
    pub fn block_users(
        &self,
        block: BlockId,
    ) -> crate::uselist::Users<'_> {
        self.uses.users(crate::uselist::Held::Block(block.0))
    }

    /// The incoming-block slots of phis naming `block`.
    pub fn phi_block_users(
        &self,
        block: BlockId,
    ) -> crate::uselist::Users<'_> {
        self.uses.users(crate::uselist::Held::PhiBlock(block.0))
    }

    pub fn terminator(
        &self,
        block: BlockId,
    ) -> Option<InstId> {
        #[cfg(test)]
        TERMINATOR_LOOKUPS.with(|count| count.set(count.get() + 1));
        self.blocks[block.0 as usize].last().filter(|&last| self.instruction(last).opcode.is_terminator())
    }

    /// `succ_size`: how many blocks `block`'s terminator names, repeats
    /// counted, by its kind and not by a walk of its operands.
    pub fn num_successors(
        &self,
        block: BlockId,
    ) -> usize {
        let Some(last) = self.terminator(block) else { return 0 };
        let instruction = self.instruction(last);
        let operands = instruction.operands.len();
        match instruction.opcode {
            // `[to]` or `[condition, taken, other]`.
            Opcode::Br => operands.div_ceil(2),
            // `[value, default, (case, to)...]`.
            Opcode::Switch => operands / 2,
            // `[address, to...]`.
            Opcode::IndirectBr => operands - 1,
            Opcode::Invoke(_) => 2,
            _ => 0,
        }
    }

    /// The blocks `block`'s terminator names, in operand order, once each.
    pub fn successors(
        &self,
        block: BlockId,
    ) -> crate::blocklist::BlockList {
        let Some(last) = self.terminator(block) else { return crate::blocklist::BlockList::new() };
        let instruction = self.instruction(last);
        // The branches are nearly every terminator: their targets go straight
        // into the list, with no scan for a repeat.
        if instruction.opcode == Opcode::Br {
            let mut out = crate::blocklist::BlockList::new();
            match instruction.operands[..] {
                [Operand::Block(only)] => {
                    out.push(only);
                    return out;
                }
                [_, Operand::Block(taken), Operand::Block(other)] => {
                    out.push(taken);
                    if other != taken {
                        out.push(other);
                    }
                    return out;
                }
                _ => {}
            }
        }
        #[cfg(test)]
        GENERIC_SUCCESSOR_SCANS.with(|count| count.set(count.get() + 1));
        let operands = instruction.operands.as_slice();
        if operands.len() > SCAN {
            return Self::listed_once(operands);
        }
        let mut out = crate::blocklist::BlockList::new();
        for operand in operands {
            if let Operand::Block(target) = operand
                && !out.contains(target)
            {
                out.push(*target);
            }
        }
        out
    }

    /// The one block `block`'s terminator names, if it names no other: LLVM's
    /// `getSingleSuccessor`, which stops at the first block that differs
    /// where `successors` lists a switch of N cases whole.
    pub fn sole_successor(
        &self,
        block: BlockId,
    ) -> Option<BlockId> {
        let last = self.terminator(block)?;
        let mut blocks = self
            .instruction(last)
            .operands
            .iter()
            .filter_map(
                |operand| match operand {
                    Operand::Block(target) => Some(*target),
                    _ => None,
                },
            );
        let first = blocks.next()?;
        blocks.all(|other| other == first).then_some(first)
    }

    /// The blocks `operands` name, once each, by a set: a switch of N cases
    /// named N blocks, and a scan of what was listed for each was N^2.
    #[cold]
    fn listed_once(operands: &[Operand]) -> crate::blocklist::BlockList {
        let mut seen = crate::dense::IdSet::<u32>::new();
        operands
            .iter()
            .filter_map(|operand| if let Operand::Block(target) = operand { Some(*target) } else { None })
            .filter(|target| seen.insert(target.0))
            .collect()
    }

    /// The blocks whose terminators name `block`, once each.
    pub fn predecessors(
        &self,
        block: BlockId,
    ) -> crate::blocklist::BlockList {
        let mut out = crate::blocklist::BlockList::new();
        for one in self.block_users(block) {
            let user = one.user;
            if self.instruction(user).opcode.is_terminator()
                && let Some(parent) = self.parent(user)
                && !out.contains(&parent)
            {
                // Past `SCAN` blocks the repeats are found by a set.
                if out.len() == SCAN {
                    return self.parents_once(self.block_users(block));
                }
                out.push(parent);
            }
        }
        out
    }

    /// The one block whose terminators name `block`, if there is exactly one:
    /// `predecessors(block)` of one block, without the list.
    pub fn sole_predecessor(
        &self,
        block: BlockId,
    ) -> Option<BlockId> {
        let mut found = None;
        for one in self.block_users(block) {
            let user = one.user;
            if self.instruction(user).opcode.is_terminator()
                && let Some(parent) = self.parent(user)
            {
                match found {
                    None => found = Some(parent),
                    Some(earlier) if earlier == parent => {}
                    Some(_) => return None,
                }
            }
        }
        found
    }

    /// [`Self::predecessors`] once per edge, in use-list order: LLVM's
    /// `predecessors(block)` as GVN's scalar PRE walks it (a `switch` with two
    /// cases to `block` is two).
    pub fn predecessor_edges(
        &self,
        block: BlockId,
    ) -> Vec<BlockId> {
        self.block_users(block)
            .into_iter()
            .filter(|one| self.instruction(one.user).opcode.is_terminator())
            .filter_map(|one| self.parent(one.user))
            .collect()
    }

    /// LLVM's `successors(block)`: the blocks `block`'s terminator names, once
    /// per edge, in operand order (a `switch` with two cases to one block
    /// lists it twice).
    pub fn successor_edges(
        &self,
        block: BlockId,
    ) -> Vec<BlockId> {
        let Some(last) = self.terminator(block) else { return Vec::new() };
        self.instruction(last)
            .operands
            .iter()
            .filter_map(|operand| match operand {
                Operand::Block(target) => Some(*target),
                _ => None,
            })
            .collect()
    }

    /// LLVM's `predecessors(block)`: the blocks whose terminators name
    /// `block`, once per edge (a `switch` with two cases to it is two), by
    /// block id. A phi of `block` has one input for each.
    pub fn edge_predecessors(
        &self,
        block: BlockId,
    ) -> Vec<BlockId> {
        let mut out: Vec<BlockId> = self
            .block_users(block)
            .into_iter()
            .filter(|one| self.instruction(one.user).opcode.is_terminator())
            .filter_map(|one| self.parent(one.user))
            .collect();
        out.sort_unstable();
        out
    }

    /// The blocks whose terminators are among `users`, once each, by a set.
    #[cold]
    fn parents_once(
        &self,
        users: crate::uselist::Users<'_>,
    ) -> crate::blocklist::BlockList {
        let mut seen = crate::dense::IdSet::<u32>::new();
        users
            .iter()
            .filter(|one| self.instruction(one.user).opcode.is_terminator())
            .filter_map(|one| self.parent(one.user))
            .filter(|parent| seen.insert(parent.0))
            .collect()
    }

    /// Instructions in layout order, with their block.
    pub fn walk(&self) -> impl Iterator<Item = (BlockId, InstId)> + '_ {
        self.layout.iter().flat_map(move |&block| self.links_of(block).map(move |one| (block, one)))
    }

    /// `iter_block` without its size: a walk of every block that collects none
    /// pays no count per instruction.
    fn links_of(
        &self,
        id: BlockId,
    ) -> impl Iterator<Item = InstId> + '_ {
        let mut at = self.blocks[id.0 as usize].head;
        std::iter::from_fn(move || {
            (at != 0).then(|| {
                let inst = InstId(at - 1);
                at = self.instructions[inst.0 as usize].link.1;
                inst
            })
        })
    }

    /// The log of changes since the last `take_changes`. They stay in the log,
    /// to `changes_since`, until it holds more than `LOG` of them.
    pub fn take_changes(&mut self) -> Vec<Change> {
        // Twice what it was: the entries that tell what an operand was go with
        // every rewrite.
        const LOG: usize = 1 << 17;
        let kept_from = self.lineage.logged - self.changes.0.len();
        let out = self.changes.0[self.taken.max(kept_from) - kept_from..].to_vec();
        self.taken = self.lineage.logged;
        if self.changes.0.len() > LOG {
            let from = self.changes.0.len() - LOG / 2;
            self.changes.0.drain(..from);
        }
        out
    }

    pub(crate) fn log(
        &mut self,
        change: Change,
    ) {
        let mut epochs = self.epochs;
        epochs.bump(self, &change);
        self.epochs = epochs;
        self.lineage.logged += 1;
        self.changes.0.push(change);
    }

    /// How many edits of each kind the function has had: a memo that read
    /// these is true while they are as they were.
    pub fn epochs(&self) -> crate::touched::Epochs {
        self.epochs
    }

    /// Where the function stands now.
    /// A number for the attributes the function carries, which are written
    /// through the `pub` fields and move no mark: equal before and after means
    /// no analysis that reads them has anything new to read.
    pub fn attributes_stamp(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        STAMPS.with(|count| count.set(count.get() + 1));
        let mut hasher = crate::hash::Fx::default();
        self.ty.hash(&mut hasher);
        self.parameter_attrs.hash(&mut hasher);
        self.return_attrs.hash(&mut hasher);
        self.attrs.hash(&mut hasher);
        self.personality.hash(&mut hasher);
        self.calling_convention.hash(&mut hasher);
        hasher.finish()
    }

    /// Whether every pass finds in `other` what it finds here: equal, each
    /// instruction where it stands and each arena slot included, in contexts
    /// whose ids name the same.
    pub fn is_the_same_as(
        &self,
        other: &Function,
    ) -> bool {
        self == other && self.links_as(other)
    }

    /// Whether each instruction stands where `other`'s does.
    fn links_as(
        &self,
        other: &Function,
    ) -> bool {
        self.instructions.iter().zip(&other.instructions).all(|(a, b)| a.link == b.link)
    }

    /// The constants its code, personality and debug records name.
    pub fn named_constants(&self) -> impl Iterator<Item = ConstantId> + '_ {
        let records = self.debug_records.iter().flat_map(|one| match one.what {
            DebugWhat::Declare(one) | DebugWhat::Value(one) | DebugWhat::Piece { value: one, .. } => [Some(one), None],
            DebugWhat::Assign { value, address, .. } => [value, address],
            DebugWhat::Args(_) | DebugWhat::GonePiece { .. } | DebugWhat::Gone => [None, None],
        });
        let operands = self.instructions.iter().flat_map(|one| one.operands.iter().copied());
        operands
            .chain(records.flatten())
            .chain(self.debug_arglists.iter().flatten().copied())
            .filter_map(|one| match one {
                Operand::Constant(id) => Some(id),
                _ => None,
            })
            .chain(self.personality)
    }

    /// The metadata nodes it names: attached to it or an instruction, in a
    /// debug record.
    pub fn named_nodes(&self) -> impl Iterator<Item = MetadataId> + '_ {
        let records = self
            .debug_records
            .iter()
            .flat_map(
                |one| {
                    let assigned = match one.what {
                        DebugWhat::Assign { id, address_expression, .. } => [Some(id), Some(address_expression)],
                        _ => [None, None],
                    };
                    [Some(one.variable), one.expression, one.location].into_iter().chain(assigned).flatten()
                },
            );
        self.metadata
            .iter()
            .chain(self.instructions.iter().flat_map(|one| &one.metadata))
            .map(|(_, node)| *node)
            .chain(records)
            .chain(self.debug_dropped.iter().copied())
    }

    /// A number equal for functions that are [`Function::is_the_same_as`] each
    /// other.
    pub fn digest(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = crate::hash::Fx::default();
        (self.values.len(), self.blocks.len(), &self.layout, self.debug_records.len()).hash(&mut hasher);
        for one in &self.instructions {
            (&one.opcode, one.ty, &one.operands, one.link).hash(&mut hasher);
        }
        hasher.finish()
    }

    pub fn mark(&self) -> Mark {
        Mark { uid: self.lineage.uid, branch: self.lineage.branch, at: self.lineage.logged }
    }

    /// A copy to edit and put in this function's place, which carries on its
    /// history: a mark taken of this one is a point in the copy's, and what
    /// the copy logs follows it. For a copy that replaces the function, not
    /// one kept beside it (`clone` is that: its edits are its own).
    pub fn fork(&self) -> Self {
        crate::counts::bump(crate::counts::Event::FunctionForks);
        let mut copy = self.clone();
        let mut ancestors = self.lineage.ancestors.clone();
        ancestors.push((self.lineage.branch, self.lineage.logged));
        copy.lineage = Lineage {
            uid: self.lineage.uid,
            branch: NEXT_LINEAGE.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            ancestors,
            logged: self.lineage.logged,
        };
        copy
    }

    /// Puts `fork`, a `fork` of this function that was edited, in its place
    /// with the history both made: a mark taken before the fork still
    /// resolves, and what an analysis kept past it is brought up to date
    /// from.
    pub fn adopt(
        &mut self,
        mut fork: Self,
    ) {
        debug_assert!(fork.lineage.uid == self.lineage.uid, "a fork of this function");
        let mut history = std::mem::take(&mut self.changes.0);
        history.append(&mut fork.changes.0);
        fork.changes.0 = history;
        fork.taken = self.taken;
        // A fork that changed nothing is the function: its points are the
        // function's own.
        if fork.lineage.ancestors.last() == Some(&(self.lineage.branch, fork.lineage.logged)) {
            fork.lineage.branch = self.lineage.branch;
            fork.lineage.ancestors = std::mem::take(&mut self.lineage.ancestors);
        }
        *self = fork;
    }

    /// What changed since `mark`, in order; none where `mark` is of another
    /// function or what followed it has been taken.
    pub fn changes_since(
        &self,
        mark: Mark,
    ) -> Option<&[Change]> {
        let kept_from = self.lineage.logged - self.changes.0.len();
        // A point of this branch, or of one it forked from at or before where
        // it forked.
        let ours = mark.uid == self.lineage.uid
            && (mark.branch == self.lineage.branch
                || self.lineage.ancestors.iter().any(|&(branch, at)| branch == mark.branch && mark.at <= at));
        (ours && (kept_from..=self.lineage.logged).contains(&mark.at)).then(|| &self.changes.0[mark.at - kept_from..])
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Linkage {
    #[default]
    External,
    Internal,
    Private,
    Weak,
    WeakOdr,
    LinkOnce,
    LinkOnceOdr,
    Common,
    ExternWeak,
    AvailableExternally,
    /// A global array that linking concatenates with the others of its name
    /// (`llvm.global_ctors`, `llvm.used`).
    Appending,
}

impl Linkage {
    /// `GlobalValue::isInterposable` by linkage: another definition of the name
    /// may replace this one at link time, so no pass may rely on its body
    /// (`weak`, `linkonce`, `common`, `extern_weak`; the `_odr` forms
    /// promise an equivalent body).
    pub fn is_interposable(self) -> bool {
        matches!(
            self,
            Linkage::Weak | Linkage::LinkOnce | Linkage::Common | Linkage::ExternWeak
        )
    }
}

pub const LINKAGE: [(Linkage, &str); 10] = [
    (Linkage::Internal, "internal"),
    (Linkage::Private, "private"),
    (Linkage::Weak, "weak"),
    (Linkage::WeakOdr, "weak_odr"),
    (Linkage::LinkOnce, "linkonce"),
    (Linkage::LinkOnceOdr, "linkonce_odr"),
    (Linkage::Common, "common"),
    (Linkage::ExternWeak, "extern_weak"),
    (Linkage::AvailableExternally, "available_externally"),
    (Linkage::Appending, "appending"),
];

/// A global's visibility (`GlobalValue::VisibilityTypes`): whether another
/// module may bind the name once linking is done.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum Visibility {
    #[default]
    Default,
    Hidden,
    Protected,
}

pub const VISIBILITY: [(Visibility, &str); 2] = [(Visibility::Hidden, "hidden"), (Visibility::Protected, "protected")];

/// `@name = linkage visibility alias type, ptr @aliasee`: a second name for a
/// global (LLVM's `GlobalAlias`).
///
/// DEVIATE: a definition only. LLVM lets a `GlobalAlias` be a constant
/// operand
/// (https://github.com/llvm/llvm-project/blob/d1106deb71cc/llvm/include/llvm/IR/GlobalAlias.h);
/// the parser reads an operand that names an alias as its aliasee, which has
/// the same address, and refuses one that names an alias a linker may replace
/// (`weak`). No operand names an alias, so the analyses that say "MIR has no
/// `GlobalAlias`" stay true. Exit: the first pass that must tell a call of an
/// alias from a call of its aliasee.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Alias {
    pub name: String,
    pub linkage: Linkage,
    pub visibility: Visibility,
    pub unnamed_addr: UnnamedAddr,
    pub address_space: u32,
    /// The value type, as written before the comma.
    pub ty: TypeId,
    pub aliasee: GlobalId,
    /// Bytes from the start of the aliasee: `getelementptr (i8, @aliasee,
    /// offset)`. Only `GlobalMerge` makes one that is not 0 (the name of a
    /// merged external).
    pub offset: i64,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum UnnamedAddr {
    #[default]
    None,
    Local,
    Global,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GlobalVariable {
    pub ty: TypeId,
    pub constant: bool,
    /// `externally_initialized`: the initializer may change before the program
    /// runs.
    pub externally_initialized: bool,
    pub initializer: Option<ConstantId>,
    pub align: Option<u64>,
    /// An alignment a pass found the accesses want where size is preferred:
    /// given only where the padding costs the image no byte
    /// (`DataLayout::free_padding`).
    pub align_if_free: Option<u64>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GlobalKind {
    Variable(GlobalVariable),
    Function(Box<Function>),
}

/// A global's name with the intrinsic it declares, found once when the name
/// is made (LLVM's `Function::IntID`, set by `updateAfterNameChange`). The
/// fields are private: a rename builds a new `GlobalName`, so the cached
/// intrinsic cannot go stale.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GlobalName {
    text: Option<String>,
    intrinsic: Option<crate::intrinsics::Intrinsic>,
    /// `pattern::intrinsic_id_of_name` of the text, found once with it: the
    /// combiner asked it of every call it visited.
    intrinsic_id: Option<crate::valuetracking::pattern::IntrinsicId>,
}

/// Bumped each time a `GlobalName` is made from text: the fields are private,
/// so a global's name changes only through one, and a table of names made at
/// one count is current while the count stands.
static NAMES_MADE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

thread_local! {
    static SYMBOL_BUILDS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// How many symbol tables `Module::named` has made on this thread: a test
/// that counts them is not told of the tables other tests make beside it.
pub fn symbol_builds() -> u64 {
    SYMBOL_BUILDS.with(std::cell::Cell::get)
}

/// `LLRM_CHECK_SYMBOLS` compares each lookup with a scan of the globals.
fn checking_symbols() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| llrm_env::set("LLRM_CHECK_SYMBOLS"))
}

/// The count of `GlobalName`s made so far, in any module.
pub fn names_made() -> u64 {
    NAMES_MADE.load(std::sync::atomic::Ordering::Relaxed)
}

impl From<Option<String>> for GlobalName {
    fn from(text: Option<String>) -> Self {
        NAMES_MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let intrinsic = text.as_deref().and_then(crate::intrinsics::Intrinsic::named);
        let intrinsic_id = text.as_deref().and_then(crate::valuetracking::pattern::intrinsic_id_of_name);
        GlobalName { text, intrinsic, intrinsic_id }
    }
}

impl From<String> for GlobalName {
    fn from(text: String) -> Self {
        Some(text).into()
    }
}

impl GlobalName {
    /// The name as an owned `Option<String>`.
    pub fn owned(&self) -> Option<String> {
        self.text.clone()
    }

    /// `Function::getIntrinsicID` for the intrinsics of `pattern::IntrinsicId`.
    pub fn intrinsic_id(&self) -> Option<crate::valuetracking::pattern::IntrinsicId> {
        self.intrinsic_id
    }
}

impl std::ops::Deref for GlobalName {
    type Target = Option<String>;

    fn deref(&self) -> &Option<String> {
        &self.text
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GlobalValue {
    pub name: GlobalName,
    pub linkage: Linkage,
    pub visibility: Visibility,
    pub unnamed_addr: UnnamedAddr,
    pub address_space: u32,
    pub kind: GlobalKind,
}

thread_local! {
    static DECLARATIONS_MADE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many global declarations this thread has made, for a test that a
/// pipeline does not list every global's for each function.
pub fn declarations_made() -> usize {
    DECLARATIONS_MADE.with(std::cell::Cell::get)
}

impl GlobalValue {
    /// This global as its declaration: a function without its body.
    pub fn declaration(&self) -> GlobalValue {
        DECLARATIONS_MADE.with(|made| made.set(made.get() + 1));
        GlobalValue {
            name: self.name.clone(),
            linkage: self.linkage,
            visibility: self.visibility,
            unnamed_addr: self.unnamed_addr,
            address_space: self.address_space,
            kind: match &self.kind {
                GlobalKind::Function(function) => GlobalKind::Function(Box::new(function.declaration())),
                GlobalKind::Variable(variable) => GlobalKind::Variable(variable.clone()),
            },
        }
    }

    /// Whether `declared` is this global's `declaration()`, found without
    /// making one: what `Declarations` holds of it still stands.
    pub fn declares(
        &self,
        declared: &GlobalValue,
    ) -> bool {
        self.name == declared.name
            && self.linkage == declared.linkage
            && self.visibility == declared.visibility
            && self.unnamed_addr == declared.unnamed_addr
            && self.address_space == declared.address_space
            && match (&self.kind, &declared.kind) {
                (GlobalKind::Function(one), GlobalKind::Function(other)) => one.declares(other),
                (GlobalKind::Variable(one), GlobalKind::Variable(other)) => one == other,
                _ => false,
            }
    }

    /// The intrinsic this global's name declares, as `Intrinsic::named`
    /// says, read from the name's cache.
    pub fn intrinsic(&self) -> Option<crate::intrinsics::Intrinsic> {
        self.name.intrinsic
    }

    pub fn function(&self) -> Option<&Function> {
        match &self.kind {
            GlobalKind::Function(function) => Some(function),
            GlobalKind::Variable(_) => None,
        }
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum MetadataOperand {
    Null,
    Node(MetadataId),
    String(String),
    Constant(ConstantId),
    /// A bare word of a [`Special`] node, as written: an enumerator
    /// (`DW_ATE_signed`), a flag set (`DIFlagA | DIFlagB`), `true`.
    Ident(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetadataNode {
    pub distinct: bool,
    pub operands: Vec<MetadataOperand>,
}

/// What a node written `!Kind(field: value, ...)` is (LLVM's specialized
/// metadata, `DILocation`, `DISubprogram`...): its operands are the values in
/// order, `fields` their names, empty for one given by position
/// (`!DIExpression(DW_OP_plus_uconst, 4)`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Special {
    pub kind: String,
    pub fields: Vec<String>,
}

/// The metadata of a [`Module`] borrowed apart from its functions, so a pass
/// can read it while it edits one.
#[derive(Clone, Copy)]
pub struct Metadata<'a> {
    pub nodes: &'a [MetadataNode],
    pub special: &'a std::collections::BTreeMap<MetadataId, Special>,
}

/// The module's symbol table (LLVM's `ValueSymbolTable`): the first global of
/// each name, made at the first lookup and used while no `GlobalName` has been
/// made and no global added or removed since. A cache: never part of what two
/// modules are equal by, and a clone starts without one.
#[derive(Debug, Default)]
pub struct SymbolIndex(std::sync::Mutex<Option<Symbols>>);

#[derive(Debug)]
struct Symbols {
    made: u64,
    len: usize,
    ids: crate::hash::HashMap<String, GlobalId>,
}

impl Clone for SymbolIndex {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for SymbolIndex {
    fn eq(
        &self,
        _: &Self,
    ) -> bool {
        true
    }
}

#[derive(Clone, Debug, Default)]
pub struct Module {
    pub context: Context,
    /// `llc -relocation-model`: `Some(false)` static, `Some(true)` pic. clang
    /// writes no module flag for `-fno-pic -fno-asynchronous-unwind-tables`,
    /// which reads as a module that is not clang's; the driver says it.
    pub relocation_pic: Option<bool>,
    pub datalayout: Option<String>,
    /// Variables and functions, in definition order.
    pub globals: Vec<GlobalValue>,
    /// The aliases, in definition order; no instruction names one.
    pub aliases: Vec<Alias>,
    pub metadata: Vec<MetadataNode>,
    pub named_metadata: Vec<(String, Vec<MetadataId>)>,
    /// The nodes of `metadata` written as specialized metadata.
    pub special: std::collections::BTreeMap<MetadataId, Special>,
    /// The attachments of a variable (`@g = global i32 3, !dbg !0`), by the
    /// global's index in `globals`.
    pub global_metadata: std::collections::BTreeMap<u32, Vec<(MetadataKind, MetadataId)>>,
    /// The `section "NAME"` of a global, by its name (`#pragma data_seg`,
    /// `#pragma code_seg`). Printing does not carry it.
    pub sections: std::collections::BTreeMap<String, String>,
    /// The comdats `$name = comdat KIND` declares, by name, with their
    /// selection kind (`any`, `exactmatch`, `largest`, `nodeduplicate`,
    /// `samesize`).
    pub comdats: std::collections::BTreeMap<String, String>,
    /// The comdat of a global or function, by its name.
    pub comdat_of: std::collections::BTreeMap<String, String>,
    #[doc(hidden)]
    pub symbols: SymbolIndex,
}

impl Module {
    /// Whether every pass finds in `other` what it finds here: each part the
    /// same, but for what their contexts hold, whose ids name the same. Every
    /// field is named, so that a new one does not compile until it is placed.
    pub fn is_the_same_as(
        &self,
        other: &Module,
    ) -> bool {
        let Module {
            context: _,
            relocation_pic,
            datalayout,
            globals,
            aliases,
            metadata,
            named_metadata,
            special,
            global_metadata,
            sections,
            comdats,
            comdat_of,
            symbols: _,
        } = self;
        let same = |(a, b): (&GlobalValue, &GlobalValue)| match (&a.kind, &b.kind) {
            (GlobalKind::Function(one), GlobalKind::Function(two)) => a == b && one.links_as(two),
            _ => a == b,
        };
        (relocation_pic, datalayout, aliases) == (&other.relocation_pic, &other.datalayout, &other.aliases)
            && (metadata, named_metadata, special) == (&other.metadata, &other.named_metadata, &other.special)
            && (global_metadata, sections) == (&other.global_metadata, &other.sections)
            && (comdats, comdat_of) == (&other.comdats, &other.comdat_of)
            && globals.len() == other.globals.len()
            && globals.iter().zip(&other.globals).all(same)
    }
}

/// One operation of a `!DIExpression`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DwOp {
    /// `DW_OP_plus_uconst, n`.
    PlusUconst(u64),
    /// `DW_OP_stack_value`: the expression's result is the variable's value,
    /// not its address.
    StackValue,
    /// `DW_OP_LLVM_fragment, offset, size`, in bits.
    Fragment { offset: u64, size: u64 },
    /// `DW_OP_LLVM_arg, n`: the `n`th value of the record's `!DIArgList`.
    Arg(u32),
    /// `DW_OP_constu, n`.
    Constu(u64),
    /// `DW_OP_consts, n`.
    Consts(i64),
    /// `DW_OP_deref`.
    Deref,
    /// An operation of two stack entries.
    Binary(DwBinary),
    /// An operation of one stack entry.
    Unary(DwUnary),
    /// Any other operation: not read.
    Other,
}

/// `DW_OP_plus` and its kin.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DwBinary {
    Plus,
    Minus,
    Mul,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    Shra,
}

/// `DW_OP_not`, `DW_OP_neg`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DwUnary {
    Not,
    Neg,
}

impl Module {
    /// The line a function's `!DISubprogram` says its body starts at
    /// (`scopeLine`, the line of the `{`): the line of the first row
    /// (`DwarfDebug::beginFunctionImpl`).
    pub fn subprogram_line(
        &self,
        function: &Function,
    ) -> Option<u32> {
        let (_, node) = function.metadata.iter().find(|(kind, _)| kind == "dbg")?;
        let fields = &self.special.get(node)?.fields;
        let at = fields.iter().position(|one| one == "scopeLine")?;
        match self.metadata.get(node.0 as usize)?.operands.get(at)? {
            MetadataOperand::Constant(value) => match self.context.get(*value).kind {
                crate::context::ConstantKind::Int(number) => u32::try_from(number).ok(),
                _ => None,
            },
            _ => None,
        }
    }

    /// The operations of the `!DIExpression` node `id`, `None` for any other
    /// node. An operation of a kind not listed stands as [`DwOp::Other`], with
    /// its operands.
    pub fn expression(
        &self,
        id: MetadataId,
    ) -> Option<Vec<DwOp>> {
        if self.special.get(&id)?.kind != "DIExpression" {
            return None;
        }
        let operands = &self.metadata[id.0 as usize].operands;
        let number = |at: usize| match operands.get(at) {
            Some(MetadataOperand::Constant(value)) => match self.context.get(*value).kind {
                crate::ConstantKind::Int(number) => u64::try_from(number).ok(),
                _ => None,
            },
            _ => None,
        };
        let mut ops = Vec::new();
        let mut at = 0;
        while at < operands.len() {
            let MetadataOperand::Ident(name) = &operands[at] else {
                ops.push(DwOp::Other);
                at += 1;
                continue;
            };
            at += 1;
            let wanted = match name.as_str() {
                "DW_OP_plus_uconst" | "DW_OP_LLVM_arg" | "DW_OP_constu" | "DW_OP_consts" => 1,
                "DW_OP_LLVM_fragment" => 2,
                _ => 0,
            };
            let op = match (name.as_str(), number(at), number(at + 1)) {
                ("DW_OP_plus_uconst", Some(n), _) => DwOp::PlusUconst(n),
                ("DW_OP_stack_value", ..) => DwOp::StackValue,
                ("DW_OP_LLVM_arg", Some(n), _) => u32::try_from(n).map_or(DwOp::Other, DwOp::Arg),
                ("DW_OP_constu", Some(n), _) => DwOp::Constu(n),
                ("DW_OP_consts", Some(n), _) => DwOp::Consts(n as i64),
                ("DW_OP_deref", ..) => DwOp::Deref,
                ("DW_OP_plus", ..) => DwOp::Binary(DwBinary::Plus),
                ("DW_OP_minus", ..) => DwOp::Binary(DwBinary::Minus),
                ("DW_OP_mul", ..) => DwOp::Binary(DwBinary::Mul),
                ("DW_OP_and", ..) => DwOp::Binary(DwBinary::And),
                ("DW_OP_or", ..) => DwOp::Binary(DwBinary::Or),
                ("DW_OP_xor", ..) => DwOp::Binary(DwBinary::Xor),
                ("DW_OP_shl", ..) => DwOp::Binary(DwBinary::Shl),
                ("DW_OP_shr", ..) => DwOp::Binary(DwBinary::Shr),
                ("DW_OP_shra", ..) => DwOp::Binary(DwBinary::Shra),
                ("DW_OP_not", ..) => DwOp::Unary(DwUnary::Not),
                ("DW_OP_neg", ..) => DwOp::Unary(DwUnary::Neg),
                ("DW_OP_LLVM_fragment", Some(offset), Some(size)) => DwOp::Fragment { offset, size },
                _ => DwOp::Other,
            };
            ops.push(op);
            at += wanted;
        }
        Some(ops)
    }

    pub fn global(
        &self,
        id: GlobalId,
    ) -> &GlobalValue {
        &self.globals[id.0 as usize]
    }

    /// Every global as its declaration, by id.
    pub fn declarations(&self) -> Vec<GlobalValue> {
        self.globals.iter().map(GlobalValue::declaration).collect()
    }

    pub fn named(
        &self,
        name: &str,
    ) -> Option<GlobalId> {
        let mut held = self.symbols.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let (made, len) = (names_made(), self.globals.len());
        let current = |table: &Symbols| table.made == made && table.len == len;
        if held.as_ref().is_none_or(|table| !current(table)) {
            *held = Some(self.symbols_made(made));
        }
        let mut found = held.as_ref().and_then(|table| table.ids.get(name).copied());
        // A global that moved under a table made at this count and length:
        // the table is made again.
        if found.is_some_and(|id| self.globals[id.0 as usize].name.as_deref() != Some(name)) {
            *held = Some(self.symbols_made(made));
            found = held.as_ref().and_then(|table| table.ids.get(name).copied());
        }
        if checking_symbols() {
            let scanned =
                self.globals.iter().position(|one| one.name.as_deref() == Some(name)).map(|at| GlobalId(at as u32));
            assert_eq!(found, scanned, "the symbol table differs from the globals for @{name}");
        }
        found
    }

    /// The first global of each name, at the count `made` of names made.
    fn symbols_made(
        &self,
        made: u64,
    ) -> Symbols {
        SYMBOL_BUILDS.with(|builds| builds.set(builds.get() + 1));
        let mut ids = crate::hash::HashMap::default();
        for (at, global) in self.globals.iter().enumerate() {
            if let Some(text) = global.name.as_deref() {
                ids.entry(text.to_owned()).or_insert(GlobalId(at as u32));
            }
        }
        Symbols { made, len: self.globals.len(), ids }
    }

    pub fn functions(&self) -> impl Iterator<Item = (GlobalId, &GlobalValue, &Function)> + '_ {
        self.globals
            .iter()
            .enumerate()
            .filter_map(|(at, global)| global.function().map(|function| (GlobalId(at as u32), global, function)))
    }

    /// The function named `name`, with the context its types live in.
    pub fn function_mut(
        &mut self,
        name: &str,
    ) -> Option<(&mut Context, &mut Function)> {
        let global = self.globals.iter_mut().find(|one| one.name.as_deref() == Some(name))?;
        match &mut global.kind {
            GlobalKind::Function(function) => Some((&mut self.context, function)),
            GlobalKind::Variable(_) => None,
        }
    }

    /// `function_mut`, with the module's metadata apart from it.
    pub fn function_and_metadata_mut(
        &mut self,
        name: &str,
    ) -> Option<(&mut Context, &mut Function, Metadata<'_>)> {
        let Module { context, globals, metadata, special, .. } = self;
        let global = globals.iter_mut().find(|one| one.name.as_deref() == Some(name))?;
        match &mut global.kind {
            GlobalKind::Function(function) => Some((context, function, Metadata { nodes: metadata, special })),
            GlobalKind::Variable(_) => None,
        }
    }

    /// The module without the globals `keep` refuses, the rest renumbered
    /// in their order; a constant naming one gone, or one only another build
    /// of the module declared ([`Context::join`]), becomes poison.
    pub fn retain_globals(
        &mut self,
        keep: &dyn Fn(GlobalId) -> bool,
    ) {
        let mut renumbered = Vec::with_capacity(self.globals.len());
        let mut next = 0;
        for at in 0..self.globals.len() as u32 {
            renumbered.push(keep(GlobalId(at)).then(|| {
                next += 1;
                GlobalId(next - 1)
            }));
        }
        self.context.renumber_globals(&|global| renumbered.get(global.0 as usize).copied().flatten());
        // An alias follows its aliasee, and goes with it.
        self.aliases.retain_mut(|alias| match renumbered[alias.aliasee.0 as usize] {
            Some(now) => {
                alias.aliasee = now;
                true
            }
            None => false,
        });
        let mut at = 0;
        self.globals.retain(|_| {
            at += 1;
            renumbered[at - 1].is_some()
        });
    }

    /// An error where the module defines an alias and `target`'s writer emits
    /// none: dropping the symbol would link as an undefined reference later.
    pub fn refuse_aliases(
        &self,
        target: &str,
    ) -> Result<(), String> {
        match self.aliases.first() {
            Some(alias) => Err(format!("{target} cannot emit the alias @{}", alias.name)),
            None => Ok(()),
        }
    }

    /// Whether the code is position independent: the driver's relocation model
    /// where it gave one (`llc -relocation-model`), else clang's "PIC Level"
    /// module flag. A module that carries no flags at all (not clang's) is.
    pub fn position_independent(&self) -> bool {
        if let Some(pic) = self.relocation_pic {
            return pic;
        }
        let Some((_, flags)) = self.named_metadata.iter().find(|(name, _)| name == "llvm.module.flags") else {
            return true;
        };
        flags.iter().any(|id| self.flag_named(id, "PIC Level"))
    }

    /// Whether the module is shared-library code whose default-visibility
    /// definitions another module may interpose: it states "PIC Level" and no
    /// "PIE Level" (clang `-fPIC`, not `-fPIE`), as `shouldAssumeDSOLocal`
    /// reads them. A module with no flags (not clang's) is static here.
    pub fn preempts_default_visibility(&self) -> bool {
        let Some((_, flags)) = self.named_metadata.iter().find(|(name, _)| name == "llvm.module.flags") else {
            return false;
        };
        flags.iter().any(|id| self.flag_named(id, "PIC Level"))
            && !flags.iter().any(|id| self.flag_named(id, "PIE Level"))
    }

    /// The "direct-access-external-data" module flag (clang
    /// `-fdirect-access-external-data`): `Module::getDirectAccessExternalData`.
    pub fn direct_access_external_data(&self) -> bool {
        let Some((_, flags)) = self.named_metadata.iter().find(|(name, _)| name == "llvm.module.flags") else {
            return false;
        };
        flags.iter().any(|id| self.flag_named(id, "direct-access-external-data"))
    }

    fn flag_named(
        &self,
        id: &MetadataId,
        flag: &str,
    ) -> bool {
        matches!(
            self.metadata[id.0 as usize].operands.get(1),
            Some(MetadataOperand::String(name)) if name == flag
        )
    }

    /// A function type's return type and parameters.
    pub fn signature(
        &self,
        function_type: TypeId,
    ) -> (TypeId, &[TypeId], bool) {
        match self.context.types.get(function_type) {
            Type::Function { returns, parameters, variadic } => (*returns, parameters, *variadic),
            other => panic!("{other:?} is not a function type"),
        }
    }
}

/// Operands scanned for a repeat before a set is used.
const SCAN: usize = 16;

#[cfg(test)]
thread_local! {
    /// `Function::terminator` calls, for the tests that count them.
    pub(crate) static TERMINATOR_LOOKUPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// `Function::successors` calls that read a terminator's operands the long
    /// way.
    pub(crate) static GENERIC_SUCCESSOR_SCANS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
