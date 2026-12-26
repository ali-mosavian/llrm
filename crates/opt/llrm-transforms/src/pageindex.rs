//! Pointers that step through memory a byte at a time, as a base and a byte
//! index, before instruction selection.
//!
//! # How it works
//! A loop with a pointer `p` that starts at `s` and steps by `c` bytes is
//! `p = s + c * trips`. On a target whose indexed load adds an index of `n`
//! bits to a base (`Machine::index_register_bits`), the sum is cheaper kept in
//! two parts: an index `i` that steps by `c`, and a base that moves by `2^n`
//! where the index wraps. The loop's pointers share the one index. `c` is
//! positive or negative: a pointer that walks down moves its base down a page
//! where the index borrows.
//!
//! The pass rewrites the loops of one latch and one way in whose pointers are
//! used only as the address of a byte load or store (or of a constant offset
//! from it). Pointers it cannot rewrite keep their own steps. A loop rotated to
//! load the next byte before it tests steps in the latch at that load, and the
//! load reads the next page's base through a join block after it. A pointer
//! less its start, after the loop, is the pages walked up and the index.
//!
//! A pointer that walks down is most often read one step on (`*--p`): it is
//! the walk that starts a step down, read before its step, and needs no join.
//!
//! DEVIATE (6502-6): it is not LLVM's. `MOSIndexIV` (llvm-mos) rewrites a
//! pointer to a base and an 8-bit index only where `ScalarEvolution` proves the
//! index stays under 256; this one handles the wrap with a block run once every
//! `256 / c` trips. Reason: the string and memory routines of the C library
//! walk a pointer of unknown extent. Exit: `MOSIndexIV` translated for the case
//! `ScalarEvolution` proves under `2^n`; the wrap block stays as the deviation.
//!
//! # Example
//! `strcpy`'s loop, in IR:
//!
//! ```text
//! loop: %d1 = phi [%d, pre], [%d2, loop]    %s1 = phi [%s, pre], [%s2, loop]
//!       %c = load i8, ptr %s1 ; store i8 %c, ptr %d1
//!       %s2 = gep %s1, 1 ; %d2 = gep %d1, 1 ; br %c != 0, loop, exit
//! ```
//!
//! becomes
//!
//! ```text
//! loop: %bd = phi [%d, pre], [%bd, step], [%bd2, bump]    (same for %bs)
//!       %i = phi i8 [0, pre], [%i1, step], [%i1, bump]
//!       %ps = gep %bs, zext %i ; %pd = gep %bd, zext %i
//!       %c = load i8, ptr %ps ; store i8 %c, ptr %pd ; br %c != 0, step, exit
//! step: %i1 = add i8 %i, 1 ; br %i1 == 0, bump, loop
//! bump: %bd2 = gep %bd, 256 ; %bs2 = gep %bs, 256 ; br loop
//! ```
//!
//! # Runs
//! In a target's driver, after the mid-end, for a target whose
//! `Machine::index_register_bits` is set: the width of the index its indexed
//! addressing adds to a base (8 for `lda (base),y`).

use llrm_analysis::cfg::{self, loops_of};
use llrm_mir::context::{Constant, ConstantKind, Context};
use llrm_mir::edit::Position;
use llrm_mir::module::{
    BlockId, Function, GlobalKind, InstId, MetadataId, MetadataNode, MetadataOperand, Module, Operand, ValueDef,
    ValueId,
};
use llrm_mir::opcode::{BinaryOp, CastOp, Flags, IntPredicate, Opcode};
use llrm_mir::types::{Type, TypeId};

/// The bytes a pointer steps by on each trip, up or down.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Stride {
    bytes: u128,
    down: bool,
}

impl Stride {
    /// The stride of a step of `bits`, a constant `width` bits wide, where it
    /// is no longer than `longest` either way.
    fn of(
        bits: u128,
        width: u32,
        longest: u128,
    ) -> Option<Self> {
        let down = bits >> (width - 1) == 1;
        let bytes = if down { (1 << width) - bits } else { bits };
        (1..=longest).contains(&bytes).then_some(Self { bytes, down })
    }

    /// `bytes` in the stride's direction, as a constant `width` bits wide.
    fn along(
        self,
        bytes: u128,
        width: u32,
    ) -> u128 {
        if self.down { (1 << width) - bytes } else { bytes }
    }

    /// How a stepped index of `width` bits compares, and with what, on the trip
    /// that wrapped it.
    fn wrapped(
        self,
        width: u32,
    ) -> (IntPredicate, u128) {
        let top = (1 << width) - 1;
        match (self.down, self.bytes) {
            (false, 1) => (IntPredicate::Eq, 0),
            (false, bytes) => (IntPredicate::Ult, bytes),
            (true, 1) => (IntPredicate::Eq, top),
            (true, bytes) => (IntPredicate::Ugt, top - bytes),
        }
    }
}

/// A pointer of the loop that steps by a constant: its phi in the header, its
/// start, the step instruction, the stride.
struct Walker {
    phi: InstId,
    value: ValueId,
    start: Operand,
    next: InstId,
    stride: Stride,
    /// The type of its step's constant: the width of an offset from a pointer.
    offset: TypeId,
    /// The instructions that read it as an address.
    accesses: Vec<(InstId, usize)>,
    /// The loads and stores that read its next value, in the latch.
    ahead: Vec<(InstId, usize)>,
    /// The instructions outside the loop that read it.
    after: Vec<(InstId, usize)>,
    /// The one-armed phis outside the loop that read it.
    exits: Vec<InstId>,
    /// The arms of phis outside the loop that read it: a loop-closed phi with
    /// other ways in.
    lands: Vec<Landing>,
}

impl Walker {
    /// Whether the loop reads only the pointer's next value: `*--p`.
    fn reads_only_ahead(&self) -> bool {
        !self.ahead.is_empty()
            && self.accesses.is_empty()
            && self.after.is_empty()
            && self.exits.is_empty()
            && self.lands.iter().all(|one| one.onward)
    }

    /// The same walk as a pointer that starts at `start`, one step on, and is
    /// read before its step.
    fn read_before_its_step(
        &mut self,
        start: Operand,
    ) {
        self.start = start;
        self.accesses = std::mem::take(&mut self.ahead);
        self.lands.iter_mut().for_each(|one| one.onward = false);
    }
}

/// An arm of a phi outside the loop that reads a pointer of the loop.
struct Landing {
    phi: InstId,
    /// The operand of the phi: its value; the block is the next operand.
    at: usize,
    /// The block of the loop the arm comes from.
    from: BlockId,
    /// Whether it is the pointer's next value, one step past its last access.
    onward: bool,
}

/// Every loop of `module`'s functions that can walk by page; the names of the
/// functions that have one.
pub fn indexed(
    module: &mut Module,
    index_bits: u32,
) -> Result<Vec<String>, String> {
    walked(module, index_bits, false).map(|(names, _)| names)
}

/// [`indexed`], with the loops' counters ended on the walk's own index and a
/// page count (see [`crate::pagecount`]); the names of the functions that had
/// a counter to end so.
pub fn indexed_counting(
    module: &mut Module,
    index_bits: u32,
) -> Result<Vec<String>, String> {
    walked(module, index_bits, true).map(|(_, counted)| counted)
}

fn walked(
    module: &mut Module,
    index_bits: u32,
    count_pages: bool,
) -> Result<(Vec<String>, Vec<String>), String> {
    let context = &mut module.context;
    let metadata = &mut module.metadata;
    let mut changed = Vec::new();
    let mut counted = Vec::new();
    for global in &mut module.globals {
        let GlobalKind::Function(function) = &mut global.kind else { continue };
        if function.is_declaration() {
            continue;
        }
        let mut done = false;
        let mut ended = false;
        let loops = loops_of(function);
        // innermost loops only: their blocks are not another loop's header
        let headers: Vec<i64> = loops.iter().map(|one| one.header).collect();
        for one in loops
            .iter()
            .filter(|one| one.body.iter().filter(|at| **at != one.header && headers.contains(at)).count() == 0)
        {
            done |= rewrite(
                context,
                metadata,
                function,
                one.header,
                one.latches.iter().copied().collect(),
                &one.body,
                index_bits,
                count_pages,
                &mut ended,
            )?;
        }
        if let (true, Some(name)) = (done, global.name.as_deref()) {
            changed.push(name.to_owned());
            if ended {
                counted.push(name.to_owned());
            }
        }
    }
    Ok((changed, counted))
}

fn int(
    context: &mut Context,
    ty: TypeId,
    value: u128,
) -> Operand {
    Operand::Constant(context.constant(Constant { ty, kind: ConstantKind::Int(value) }))
}

fn constant(
    context: &Context,
    operand: Operand,
) -> Option<u128> {
    match operand {
        Operand::Constant(id) => match context.get(id).kind {
            ConstantKind::Int(bits) => Some(bits),
            _ => None,
        },
        _ => None,
    }
}

/// States how often each successor of the conditional `branch` runs, as LLVM's
/// loop passes do for a block they make (`!prof`).
pub(crate) fn weigh(
    context: &mut Context,
    metadata: &mut Vec<MetadataNode>,
    function: &mut Function,
    branch: InstId,
    weights: [u32; 2],
) -> Result<(), String> {
    let weight_ty = context.types.int(32);
    let mut operands = vec![MetadataOperand::String("branch_weights".to_owned())];
    for weight in weights {
        operands.push(MetadataOperand::Constant(context.int(weight_ty, i128::from(weight))));
    }
    metadata.push(MetadataNode { distinct: false, operands });
    function.annotate(branch, "prof", MetadataId(u32::try_from(metadata.len() - 1).map_err(|_| "metadata ids")?));
    Ok(())
}

pub(crate) fn arms(
    function: &Function,
    phi: InstId,
) -> Vec<(Operand, BlockId)> {
    function
        .instruction(phi)
        .operands
        .chunks(2)
        .map(|pair| match pair {
            [value, Operand::Block(from)] => (*value, *from),
            _ => unreachable!("a phi's arms are value and block"),
        })
        .collect()
}

pub(crate) fn set_arms(
    function: &mut Function,
    phi: InstId,
    arms: &[(Operand, BlockId)],
) {
    function.set_operands(phi, arms.iter().flat_map(|(value, from)| [*value, Operand::Block(*from)]).collect());
}

/// The pointers of the loop (`header`, one `latch`) that step by a constant and
/// are read only as addresses.
fn walkers(
    context: &Context,
    byte: TypeId,
    max_step: u128,
    function: &Function,
    header: BlockId,
    preheader: BlockId,
    latch: BlockId,
    in_loop: &dyn Fn(BlockId) -> bool,
) -> Vec<Walker> {
    let byte = Some(byte);
    let mut found = Vec::new();
    for phi in crate::edges::phis(function, header) {
        let Some(value) = function.instruction(phi).result else { continue };
        let [(first, from_first), (second, from_second)] = arms(function, phi)[..] else { continue };
        let (start, next_value) = if from_first == preheader && from_second == latch {
            (first, second)
        } else if from_second == preheader && from_first == latch {
            (second, first)
        } else {
            continue;
        };
        let Operand::Value(next_value) = next_value else { continue };
        let ValueDef::Instruction(next) = function.value(next_value).def else { continue };
        let (stride, offset) = match (&function.instruction(next).opcode, &function.instruction(next).operands[..]) {
            (Opcode::GetElementPtr { source }, [base, index])
                if Some(*source) == byte && *base == Operand::Value(value) =>
            {
                let Some(offset) = function.operand_type(context, *index) else { continue };
                let stride = constant(context, *index)
                    .zip(context.types.int_bits(offset))
                    .and_then(|(bits, width)| Stride::of(bits, width, max_step));
                let Some(stride) = stride else { continue };
                (stride, offset)
            }
            _ => continue,
        };
        if function.parent(next) != Some(latch) {
            continue;
        }
        // the next pointer is read by this phi and by loads and stores after
        // it in the latch (a loop rotated to read the next element ahead)
        let mut ahead = Vec::new();
        let mut lands = Vec::new();
        let mut kept = true;
        for one in function.users(next_value) {
            let user = function.instruction(one.user);
            match (&user.opcode, one.index) {
                _ if one.user == phi => {}
                (Opcode::Load { .. }, 0) if Some(user.ty) == byte && function.parent(one.user) == Some(latch) => {
                    ahead.push((one.user, 0))
                }
                (Opcode::Store { .. }, 1)
                    if function.operand_type(context, user.operands[0]) == byte
                        && function.parent(one.user) == Some(latch) =>
                {
                    ahead.push((one.user, 1))
                }
                (Opcode::Phi, at)
                    if function.parent(one.user).is_some_and(|block| !in_loop(block))
                        && user.operands.get(at as usize + 1) == Some(&Operand::Block(latch)) =>
                {
                    lands.push(Landing { phi: one.user, at: at as usize, from: latch, onward: true })
                }
                _ => kept = false,
            }
        }
        if !kept {
            continue;
        }
        let mut accesses = Vec::new();
        let mut after = Vec::new();
        let mut exits = Vec::new();
        let mut plain = true;
        for one in function.users(value) {
            let user = function.instruction(one.user);
            let at = function.parent(one.user);
            match (&user.opcode, one.index) {
                _ if one.user == next => {}
                (Opcode::Load { .. }, 0) if Some(user.ty) == byte => accesses.push((one.user, 0)),
                (Opcode::Store { .. }, 1) if function.operand_type(context, user.operands[0]) == byte => {
                    accesses.push((one.user, 1))
                }
                (Opcode::Phi, _) if at.is_some_and(|at| !in_loop(at)) && user.operands.len() == 2 => {
                    exits.push(one.user)
                }
                (Opcode::Phi, arm)
                    if at.is_some_and(|at| !in_loop(at))
                        && matches!(
                            user.operands.get(arm as usize + 1),
                            Some(Operand::Block(from)) if in_loop(*from)
                        ) =>
                {
                    let Some(Operand::Block(from)) = user.operands.get(arm as usize + 1) else { unreachable!() };
                    lands.push(Landing { phi: one.user, at: arm as usize, from: *from, onward: false })
                }
                (opcode, _) if *opcode != Opcode::Phi && at.is_some_and(|at| !in_loop(at)) => {
                    after.push((one.user, one.index as usize))
                }
                _ => plain = false,
            }
        }
        if plain && !(accesses.is_empty() && ahead.is_empty()) {
            found.push(Walker { phi, value, start, next, stride, offset, accesses, ahead, after, exits, lands });
        }
    }
    found
}

/// The `p - start` of `walker`'s pointer `p` after the loop: the
/// subtractions, which the pages and the index of a walk up state without `p`.
fn distances(
    function: &Function,
    walker: &Walker,
) -> Vec<InstId> {
    if walker.stride.down {
        return Vec::new();
    }
    let pointer = |ptrtoint: InstId| {
        let made = function.instruction(ptrtoint);
        (made.opcode == Opcode::Cast(CastOp::PtrToInt) && made.ty == walker.offset).then(|| made.operands[0])
    };
    let exits = walker.exits.iter().filter_map(|&phi| function.instruction(phi).result);
    let read = walker
        .after
        .iter()
        .map(|&(user, _)| user)
        .chain(exits.flat_map(|value| function.users(value).iter().map(|one| one.user).collect::<Vec<_>>()));
    let mut found = Vec::new();
    for from in read.filter(|&one| pointer(one).is_some()) {
        let Some(address) = function.instruction(from).result else { continue };
        for one in function.users(address) {
            let user = function.instruction(one.user);
            let start = match (&user.opcode, one.index, user.operands.get(1)) {
                (Opcode::Binary(BinaryOp::Sub), 0, Some(&Operand::Value(start))) => start,
                _ => continue,
            };
            if let ValueDef::Instruction(start) = function.value(start).def {
                if pointer(start) == Some(walker.start) {
                    found.push(one.user);
                }
            }
        }
    }
    found
}

/// `pointer` moved by `by` bytes, made at `at`.
fn offset(
    context: &mut Context,
    function: &mut Function,
    at: Position,
    pointer: Operand,
    by: Operand,
) -> Result<Operand, String> {
    let ty = function.operand_type(context, pointer).ok_or("a typed pointer")?;
    let gep = Opcode::GetElementPtr { source: context.types.int(8) };
    crate::pagecount::put(function, at, gep, ty, vec![pointer, by])
}

/// `operand` less the constants added to it, and their sum, `width` bits wide.
fn plus_constant(
    context: &Context,
    function: &Function,
    mut operand: Operand,
    width: u32,
) -> (Operand, u128) {
    let mut sum = 0u128;
    while let Some((of, by)) = added(context, function, operand)
        && let Some(by) = constant(context, by)
    {
        sum = sum.wrapping_add(by) & ((1 << width) - 1);
        operand = of;
    }
    (operand, sum)
}

/// The two parts of an integer sum or of a pointer moved by bytes.
fn added(
    context: &Context,
    function: &Function,
    operand: Operand,
) -> Option<(Operand, Operand)> {
    let Operand::Value(value) = operand else { return None };
    let ValueDef::Instruction(made) = function.value(value).def else { return None };
    let made = function.instruction(made);
    match (&made.opcode, &made.operands[..]) {
        (Opcode::Binary(BinaryOp::Add), &[of, by]) => Some((of, by)),
        (Opcode::GetElementPtr { source }, &[of, by]) if context.types.int_bits(*source) == Some(8) => Some((of, by)),
        _ => None,
    }
}

/// `start` less `limit`'s low byte, made at `at`: the base of a walk down whose
/// index starts at that byte. `x + limit` less it is `x` and `limit`'s pages.
fn below(
    context: &mut Context,
    function: &mut Function,
    at: Position,
    start: Operand,
    limit: &crate::pagecount::Limit,
    word: TypeId,
    index_bits: u32,
) -> Result<Operand, String> {
    let width = context.types.int_bits(word).ok_or("an offset is an integer")?;
    let (moved, beyond) = plus_constant(context, function, start, width);
    if let Some((from, by)) = added(context, function, moved)
        && function.operand_type(context, limit.whole) == Some(word)
    {
        let (by, more) = plus_constant(context, function, by, width);
        let whole = plus_constant(context, function, limit.whole, width);
        if (by, beyond.wrapping_add(more) & ((1 << width) - 1)) == whole {
            let shift = int(context, word, u128::from(index_bits));
            let zext = Opcode::Cast(CastOp::ZExt);
            let high = crate::pagecount::put(function, at, zext, word, vec![limit.high])?;
            let shl = Opcode::Binary(BinaryOp::Shl);
            let pages = crate::pagecount::put(function, at, shl, word, vec![high, shift])?;
            return offset(context, function, at, from, pages);
        }
    }
    let less = match constant(context, limit.low) {
        Some(0) => return Ok(start),
        Some(low) => int(context, word, (1 << width) - low),
        None => {
            let none = int(context, word, 0);
            let low = crate::pagecount::put(function, at, Opcode::Cast(CastOp::ZExt), word, vec![limit.low])?;
            crate::pagecount::put(function, at, Opcode::Binary(BinaryOp::Sub), word, vec![none, low])?
        }
    };
    offset(context, function, at, start, less)
}

/// Has `phi` of the loop's header start at `value`, from `preheader`.
fn enter_with(
    function: &mut Function,
    phi: InstId,
    preheader: BlockId,
    value: Operand,
) {
    let arms: Vec<_> = arms(function, phi)
        .into_iter()
        .map(|(own, from)| if from == preheader { (value, from) } else { (own, from) })
        .collect();
    set_arms(function, phi, &arms);
}

/// Erases `inst` where nothing reads it.
fn erase_unread(
    function: &mut Function,
    operand: Operand,
) -> Result<bool, String> {
    let Operand::Value(value) = operand else { return Ok(false) };
    let ValueDef::Instruction(inst) = function.value(value).def else { return Ok(false) };
    if !function.users(value).is_empty() {
        return Ok(false);
    }
    function.erase(inst).map_err(|why| why.to_string())?;
    Ok(true)
}

fn rewrite(
    context: &mut Context,
    metadata: &mut Vec<MetadataNode>,
    function: &mut Function,
    header_at: i64,
    latches: Vec<i64>,
    body: &llrm_mir::forest::Body,
    index_bits: u32,
    count_pages: bool,
    counted: &mut bool,
) -> Result<bool, String> {
    let [latch_at] = latches[..] else { return Ok(false) };
    let (header, latch) = (cfg::block(header_at), cfg::block(latch_at));
    let in_loop = |at: BlockId| body.contains(&cfg::id(at));
    let outside: Vec<BlockId> = function.predecessors(header).into_iter().filter(|from| !in_loop(*from)).collect();
    let [preheader] = outside[..] else { return Ok(false) };
    let Some(jump) = function.terminator(latch) else { return Ok(false) };
    if function.instruction(jump).opcode != Opcode::Br
        || function.successors(latch).iter().filter(|to| **to == header).count() != 1
    {
        return Ok(false);
    }
    let byte = context.types.int(8);
    let mut found = walkers(context, byte, (1 << (index_bits - 1)) - 1, function, header, preheader, latch, &in_loop);
    // one stride for all: the first walker's
    let Some((stride, word)) = found.first().map(|one| (one.stride, one.offset)) else { return Ok(false) };
    found.retain(|one| one.stride == stride);
    let word_bits = context.types.int_bits(word).ok_or("an offset is an integer")?;

    // the pointers past the last access are made on the exit edge, not in the
    // loop: a block of its own for each exit block that reads one
    let mut bridges: Vec<((BlockId, BlockId), BlockId)> = Vec::new();
    for one in found.iter().flat_map(|one| &one.lands) {
        let exit = function.parent(one.phi).ok_or("a placed phi")?;
        if !bridges.iter().any(|(edge, _)| *edge == (one.from, exit)) {
            let bridge = crate::edges::split_edge(function, one.from, exit);
            function.set_block_name(bridge, "page-exit");
            bridges.push(((one.from, exit), bridge));
        }
    }

    let entry = Position::Before(function.terminator(preheader).ok_or("a terminated preheader")?);
    if stride.down {
        for walker in found.iter_mut().filter(|one| one.reads_only_ahead()) {
            let by = int(context, word, stride.along(stride.bytes, word_bits));
            let start = offset(context, function, entry, walker.start, by)?;
            walker.read_before_its_step(start);
        }
    }

    // a walk down ends where its index wraps, so its counter has to end the
    // loop there: in the latch, with no step before it
    let ends_at_wrap = |counter: &crate::pagecount::Counter, function: &Function| {
        found.iter().all(|one| one.ahead.is_empty()) && counter.ends_latch(function, latch, header)
    };
    let counter = if count_pages && stride.bytes == 1 {
        crate::pagecount::find(context, function, header, preheader, latch, index_bits, &in_loop)
            .filter(|counter| !stride.down || ends_at_wrap(counter, function))
    } else {
        None
    };
    let others: Vec<InstId> = crate::edges::phis(function, header)
        .into_iter()
        .filter(|phi| !found.iter().any(|one| one.phi == *phi) && counter.as_ref().is_none_or(|one| one.phi() != *phi))
        .collect();
    let index_ty = context.types.int(index_bits);
    let flag = context.types.int(1);
    let void = function.instruction(jump).ty;
    let new = |function: &mut Function, block: Position, opcode: Opcode, ty, operands: Vec<Operand>, flags| {
        let made = function.create_instruction(opcode, ty, operands, flags, None);
        function.insert(made, block).map_err(|why| why.to_string())?;
        Ok::<_, String>(made)
    };
    let value_of =
        |function: &Function, made: InstId| Operand::Value(function.instruction(made).result.expect("a result"));

    // A loop that reads a pointer's next value ahead steps in the latch at the
    // first such read and joins in a block after it. Any other steps on the
    // back edge: in the latch if it jumps to the header, else in a block of
    // its own.
    let order: Vec<InstId> = function.iter_block(latch).collect();
    let split = found
        .iter()
        .filter(|one| !one.ahead.is_empty())
        .filter_map(|one| order.iter().position(|&inst| inst == one.next))
        .min()
        .map(|at| order[at]);
    let (stepper, join) = match split {
        Some(at) => {
            let tail = crate::edges::split_block_at(function, latch, at);
            function.set_block_name(tail, "page-tail");
            let joined = function.terminator(latch).ok_or("a terminated latch")?;
            function.erase(joined).map_err(|why| why.to_string())?;
            (latch, tail)
        }
        None if function.instruction(jump).operands.len() == 1 => {
            function.erase(jump).map_err(|why| why.to_string())?;
            (latch, header)
        }
        None => {
            let step_block = function.create_block(Some("page-step"));
            function.insert_block(step_block, Some(latch)).map_err(|why| why.to_string())?;
            let at = function
                .instruction(jump)
                .operands
                .iter()
                .position(|one| *one == Operand::Block(header))
                .ok_or("a back edge")?;
            function.set_operand(jump, at, Operand::Block(step_block));
            (step_block, header)
        }
    };
    let bump = function.create_block(Some("page-bump"));
    function.insert_block(bump, Some(stepper)).map_err(|why| why.to_string())?;

    // after the split: it takes the header's first instruction with it when
    // the header is the latch and the step is its first, and leaves only phis
    let first = function
        .iter_block(header)
        .find(|&one| function.instruction(one).opcode != Opcode::Phi)
        .map_or(Position::End(header), Position::Before);

    // the index and the bases, phis at the top of the header and of the join
    let zero = int(context, index_ty, 0);
    let step_value = int(context, index_ty, stride.along(stride.bytes, index_bits));
    let index = new(function, first, Opcode::Phi, index_ty, Vec::new(), Flags::default())?;
    let mut bases = Vec::new();
    for walker in &found {
        let ty = function.operand_type(context, Operand::Value(walker.value)).ok_or("a typed pointer")?;
        bases.push(new(function, first, Opcode::Phi, ty, Vec::new(), Flags::default())?);
    }
    let gep = Opcode::GetElementPtr { source: byte };
    let mut onward = Vec::new();
    if join != header {
        let top = function.iter_block(join).next().ok_or("a terminated join")?;
        for walker in &found {
            let ty = function.operand_type(context, Operand::Value(walker.value)).ok_or("a typed pointer")?;
            onward.push(new(function, Position::Before(top), Opcode::Phi, ty, Vec::new(), Flags::default())?);
        }
    }

    // the stepper steps the index; where it wraps the bases move on a page
    let next_index = new(
        function,
        Position::End(stepper),
        Opcode::Binary(BinaryOp::Add),
        index_ty,
        vec![value_of(function, index), step_value],
        Flags::default(),
    )?;
    let (predicate, bound) = stride.wrapped(index_bits);
    let bound = int(context, index_ty, bound);
    let wrapped = new(
        function,
        Position::End(stepper),
        Opcode::ICmp(predicate),
        flag,
        vec![value_of(function, next_index), bound],
        Flags::default(),
    )?;
    let wrap = new(
        function,
        Position::End(stepper),
        Opcode::Br,
        void,
        vec![value_of(function, wrapped), Operand::Block(bump), Operand::Block(join)],
        Flags::default(),
    )?;
    // the index wraps once every `2^bits / stride` trips: the bump block runs
    // that often less than the stepper (`!prof`, as LLVM's loop passes state
    // the frequency of a block they make)
    let trips = u32::try_from((1u128 << index_bits) / stride.bytes).map_err(|_| "a page of trips")?;
    weigh(context, metadata, function, wrap, [1, trips.saturating_sub(1).max(1)])?;
    let page = int(context, word, stride.along(1 << index_bits, word_bits));
    let mut moved = Vec::new();
    for (walker, base) in found.iter().zip(&bases) {
        let ty = function.operand_type(context, Operand::Value(walker.value)).ok_or("a typed pointer")?;
        moved.push(new(
            function,
            Position::End(bump),
            gep.clone(),
            ty,
            vec![value_of(function, *base), page],
            Flags::default(),
        )?);
    }
    new(function, Position::End(bump), Opcode::Br, void, vec![Operand::Block(join)], Flags::default())?;

    // the other phis of the header now take the back edge from the step and
    // the bump
    if join == header {
        for &phi in &others {
            let arms: Vec<_> = arms(function, phi)
                .into_iter()
                .flat_map(
                    |(value, from)| {
                        if from == latch { vec![(value, stepper), (value, bump)] } else { vec![(value, from)] }
                    },
                )
                .collect();
            set_arms(function, phi, &arms);
        }
    }
    // the phis: the index starts at 0, a base at the pointer's start
    let next = value_of(function, next_index);
    if join == header {
        set_arms(function, index, &[(zero, preheader), (next, stepper), (next, bump)]);
        for ((walker, base), moved) in found.iter().zip(&bases).zip(&moved) {
            let own = value_of(function, *base);
            let page_on = value_of(function, *moved);
            set_arms(function, *base, &[(walker.start, preheader), (own, stepper), (page_on, bump)]);
        }
    } else {
        set_arms(function, index, &[(zero, preheader), (next, join)]);
        for (((walker, base), moved), onward) in found.iter().zip(&bases).zip(&moved).zip(&onward) {
            let (own, ahead) = (value_of(function, *base), value_of(function, *onward));
            set_arms(function, *base, &[(walker.start, preheader), (ahead, join)]);
            set_arms(function, *onward, &[(own, stepper), (value_of(function, *moved), bump)]);
        }
    }
    // A distance from a walker's start is its pages and its index: the pointer
    // is not made again to subtract, and the start need not be kept.
    let spans: Vec<Vec<InstId>> = found.iter().map(|walker| distances(function, walker)).collect();
    let pages = match found.iter().zip(&spans).find(|(_, spans)| !spans.is_empty()) {
        Some((walker, _)) => {
            let width = match context.types.get(walker.offset) {
                Type::Int(width) => *width,
                _ => return Err("an offset is an integer".to_owned()),
            };
            let pages_ty = context.types.int(width - index_bits);
            let (none, one) = (int(context, pages_ty, 0), int(context, pages_ty, 1));
            let count = new(function, first, Opcode::Phi, pages_ty, Vec::new(), Flags::default())?;
            let before = Position::Before(function.terminator(bump).ok_or("a terminated bump")?);
            let turned = new(
                function,
                before,
                Opcode::Binary(BinaryOp::Add),
                pages_ty,
                vec![value_of(function, count), one],
                Flags::default(),
            )?;
            let (own, turned) = (value_of(function, count), value_of(function, turned));
            if join == header {
                set_arms(function, count, &[(none, preheader), (own, stepper), (turned, bump)]);
            } else {
                let top = function.iter_block(join).next().ok_or("a terminated join")?;
                let joined = new(function, Position::Before(top), Opcode::Phi, pages_ty, Vec::new(), Flags::default())?;
                set_arms(function, joined, &[(own, stepper), (turned, bump)]);
                let joined = value_of(function, joined);
                set_arms(function, count, &[(none, preheader), (joined, join)]);
            }
            Some(count)
        }
        None => None,
    };
    for (walker, spans) in found.iter_mut().zip(&spans) {
        for &span in spans {
            let count = pages.expect("a page count where a distance is");
            let at = Position::Before(span);
            let ty = walker.offset;
            let low =
                new(function, at, Opcode::Cast(CastOp::ZExt), ty, vec![value_of(function, index)], Flags::default())?;
            let high =
                new(function, at, Opcode::Cast(CastOp::ZExt), ty, vec![value_of(function, count)], Flags::default())?;
            let by = int(context, ty, u128::from(index_bits));
            let high = new(
                function,
                at,
                Opcode::Binary(BinaryOp::Shl),
                ty,
                vec![value_of(function, high), by],
                Flags::default(),
            )?;
            let whole = new(
                function,
                at,
                Opcode::Binary(BinaryOp::Or),
                ty,
                vec![value_of(function, high), value_of(function, low)],
                Flags::default(),
            )?;
            let [from, start] = function.instruction(span).operands[..] else { return Err("a difference".to_owned()) };
            let result = function.instruction(span).result.ok_or("a difference's result")?;
            let whole = value_of(function, whole);
            function.replace_all_uses_with(result, whole);
            function.erase(span).map_err(|why| why.to_string())?;
            erase_unread(function, start)?;
            let Operand::Value(address) = from else { continue };
            let ValueDef::Instruction(address) = function.value(address).def else { continue };
            if erase_unread(function, from)? {
                walker.after.retain(|&(user, _)| user != address);
            }
        }
    }
    if let Some(counter) = counter {
        let limit = crate::pagecount::limit(context, function, &counter, entry, index_bits)?;
        let walk = crate::pagecount::Walk { preheader, header, join, stepper, bump, index, index_bits };
        if stride.down {
            // the index falls to 0 on the last trip: it starts at the limit's
            // low byte, and a base that much below its pointer
            enter_with(function, index, preheader, limit.low);
            for (walker, &base) in found.iter_mut().zip(&bases) {
                let below = below(context, function, entry, walker.start, &limit, word, index_bits)?;
                enter_with(function, base, preheader, below);
                erase_unread(function, std::mem::replace(&mut walker.start, below))?;
            }
            crate::pagecount::end_where_it_wraps(context, function, counter, &limit, &walk)?;
        } else {
            crate::pagecount::end_on_the_index(context, metadata, function, counter, &limit, &walk)?;
        }
        *counted = true;
    }
    // the sum is made where the pointer was read, for the selector to fold
    // into the access
    for (n, (walker, base)) in found.iter().zip(&bases).enumerate() {
        let ty = function.operand_type(context, Operand::Value(walker.value)).ok_or("a typed pointer")?;
        let sum = |function: &mut Function, position: Position, base: InstId, by: InstId| -> Result<Operand, String> {
            let wide = new(
                function,
                position,
                Opcode::Cast(CastOp::ZExt),
                word,
                vec![value_of(function, by)],
                Flags::default(),
            )?;
            let made = new(
                function,
                position,
                gep.clone(),
                ty,
                vec![value_of(function, base), value_of(function, wide)],
                Flags::default(),
            )?;
            Ok(value_of(function, made))
        };
        for &(user, at_operand) in walker.accesses.iter().chain(&walker.after) {
            let made = sum(function, Position::Before(user), *base, index)?;
            function.set_operand(user, at_operand, made);
        }
        for &(user, at_operand) in &walker.ahead {
            let made = sum(function, Position::Before(user), onward[n], next_index)?;
            function.set_operand(user, at_operand, made);
        }
        for &phi in &walker.exits {
            let result = function.instruction(phi).result.ok_or("a phi result")?;
            if function.users(result).is_empty() {
                function.erase(phi).map_err(|why| why.to_string())?;
                continue;
            }
            let block = function.parent(phi).ok_or("a placed phi")?;
            let top = function
                .iter_block(block)
                .find(|&one| function.instruction(one).opcode != Opcode::Phi)
                .ok_or("a terminated block")?;
            let made = sum(function, Position::Before(top), *base, index)?;
            function.replace_all_uses_with(result, made);
            function.erase(phi).map_err(|why| why.to_string())?;
        }
        // the pointer where the exit edge leaves the loop, made on the edge:
        // the index's place, or one step on from it
        for one in &walker.lands {
            let exit = function.parent(one.phi).ok_or("a placed phi")?;
            let bridge = bridges.iter().find(|(edge, _)| *edge == (one.from, exit)).ok_or("a bridge")?.1;
            let before = Position::Before(function.terminator(bridge).ok_or("a terminated bridge")?);
            let mut made = sum(function, before, *base, index)?;
            if one.onward {
                let by = int(context, word, stride.along(stride.bytes, word_bits));
                made = offset(context, function, before, made, by)?;
            }
            function.set_operand(one.phi, one.at, made);
        }
        // the step reads the pointer and the pointer reads the step: the
        // phi lets go of it first
        let entered = arms(function, walker.phi).into_iter().find(|&(_, from)| from == preheader);
        function.set_operands(walker.phi, Vec::new());
        function.erase(walker.next).map_err(|why| why.to_string())?;
        function.erase(walker.phi).map_err(|why| why.to_string())?;
        if let Some((start, _)) = entered {
            erase_unread(function, start)?;
        }
    }
    Ok(true)
}
