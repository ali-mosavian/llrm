//! Byte copies as the bare `ldir`: a byte-copy loop, and a copy of a known
//! nonzero count.
//!
//! # How it works
//! [`copy_loops_to_ldir`] takes a block that is its own loop and does nothing
//! but
//!
//! ```text
//! a = load (s);  store a -> (d);  s' = s + 1;  d' = d + 1;  n' = n - 1;  again unless n' == 0
//! ```
//!
//! where a pointer may also be a stepped value plus an offset the loop leaves
//! alone (`load (d + k)`, as LSR writes a match copy). It copies `n` bytes
//! forward one at a time, an overlap repeating what was just written; `ldir`
//! does the same in 21 T a byte with no register for the byte or the test. The
//! loop becomes its three values copied into `ldir`'s registers, the
//! instruction, and the ends of the source and the destination copied out of
//! what it leaves (`hl` and `de`).
//!
//! A count of zero takes the loop once round its whole range: 65536 trips of a
//! word, as `ldir`'s own zero, and 256 of a byte. No test of the count is
//! needed; a byte the way in has tested is widened as it is. A volatile access
//! is no candidate: `ldir` does not promise the loop's accesses, one each, in
//! this order.
//!
//! DEVIATE Z80-LDIR-LOOP (owner z80, exit 2027-03-25): no LLVM pass. The pin's
//! `LoopIdiomRecognize` forms a `memcpy` or a `memmove` where it proves no
//! overlap or a direction, and the overlap of an LZ77 match copy is neither.
//! The form is priced against the loop and kept only where it is cheaper
//! (`compile::lines_made`): bytes first, so no function grows for it. Exit: the
//! row's review.
//!
//! # See also
//! `llvm/lib/Transforms/Scalar/LoopIdiomRecognize.cpp`.

use llrm_spike_mf::cfg::Cfg;
use llrm_support::hash::{HashMap, HashSet};

use crate::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
use crate::reg;
use crate::regalloc::Class;

/// Whether `function` has a loop [`copy_loops_to_ldir`] rewrites.
pub fn has_copy_loop(function: &MFunction) -> bool {
    (0..function.blocks.len()).any(|at| CopyLoop::of(function, at).is_some())
}

/// Every byte-copy loop of `function` as an `ldir`.
pub fn copy_loops_to_ldir(function: &mut MFunction) {
    for at in 0..function.blocks.len() {
        if let Some(copy) = CopyLoop::of(function, at) {
            copy.replace(function, at);
        }
    }
}

/// The width of a loop's counter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Width {
    Byte,
    Word,
}

/// A step of a register by one: the instruction, its result and what it steps.
#[derive(Clone, Copy)]
struct Step {
    at: usize,
    out: Reg,
    from: Reg,
}

/// What a register of the loop holds, each value under its first name: a value,
/// the sum of two, or the byte being copied.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Held {
    Value(Reg),
    Sum(Reg, Reg),
    Byte,
}

/// The instructions of a loop that copies a byte a trip, without its jumps.
struct Body {
    /// The pointer of the one load, and of the one store of what it loaded.
    from: Held,
    to: Held,
    /// The pointers' steps, and the count's.
    ups: Vec<Step>,
    down: Step,
    width: Width,
    held: HashMap<Reg, Held>,
}

impl Body {
    /// `insts` as the body of a copy loop whose jump reads whether the count is
    /// zero: nothing else is in it.
    fn of(insts: &[Inst]) -> Option<Body> {
        let mut held: HashMap<Reg, Held> = HashMap::default();
        let (mut from, mut to, mut ups, mut downs, mut tested) = (None, None, Vec::new(), Vec::new(), None);
        for (at, inst) in insts.iter().enumerate() {
            let what = |reg: Reg| held.get(&reg).copied().unwrap_or(Held::Value(reg));
            let value = |reg: Reg| match what(reg) {
                Held::Value(first) => Some(first),
                Held::Sum(..) | Held::Byte => None,
            };
            if inst.sets_flags() {
                tested = None;
            }
            match (inst.kind, &inst.operands[..]) {
                (Kind::Copy, &[Operand::Def(name), Operand::Use(of)]) => {
                    let copied = what(of);
                    held.insert(name, copied);
                }
                (Kind::Op("LD8Arp" | "LD8rm"), &[Operand::Def(byte), Operand::Use(pointer)])
                    if from.is_none() && !inst.side_effects =>
                {
                    from = Some(what(pointer));
                    held.insert(byte, Held::Byte);
                }
                (Kind::Op("LD8prA" | "LD8mr"), &[Operand::Use(byte), Operand::Use(pointer)])
                    if to.is_none() && !inst.side_effects && held.get(&byte) == Some(&Held::Byte) =>
                {
                    to = Some(what(pointer));
                }
                (Kind::Op("ADD16"), &[Operand::Def(out), Operand::Use(one), Operand::Use(other)]) => {
                    let sum = Held::Sum(value(one)?, value(other)?);
                    held.insert(out, sum);
                }
                (Kind::Op("INC16"), &[Operand::Def(out), Operand::Use(of)]) => {
                    ups.push(Step { at, out, from: value(of)? });
                }
                (Kind::Op(op @ ("DEC16" | "DEC8")), &[Operand::Def(out), Operand::Use(of)]) => {
                    downs.push((Step { at, out, from: value(of)? }, op));
                    // `dec r` tests its result, `dec rr` leaves the flags alone
                    if inst.sets_flags() {
                        tested = Some(out);
                    }
                }
                (Kind::Op("CP8i" | "CP16i"), &[_, Operand::Use(of), Operand::Imm(0), ..]) => {
                    tested = Some(value(of)?);
                    // the word's test goes through `a`
                    held.remove(&Reg::Phys(reg::A));
                }
                _ => return None,
            }
        }
        let &[(down, op)] = &downs[..] else { return None };
        let width = if op == "DEC8" { Width::Byte } else { Width::Word };
        (tested == Some(down.out)).then_some(Body { from: from?, to: to?, ups, down, width, held })
    }

    /// The first name of what `reg` holds.
    fn first_name(
        &self,
        reg: Reg,
    ) -> Reg {
        match self.held.get(&reg) {
            Some(Held::Value(first)) => *first,
            _ => reg,
        }
    }
}

/// A value the loop carries: a phi stepped once a trip.
struct Carried {
    /// What enters the loop as it, and the block it comes from.
    entry: Reg,
    entered: usize,
    step: Step,
}

impl Carried {
    /// The phi of `block` for `value`, stepped by one of `steps` and coming
    /// back as that step's result from the block `back`.
    fn of(
        block: &Block,
        body: &Body,
        value: Reg,
        steps: &[Step],
        back: usize,
    ) -> Option<Carried> {
        let phi = block.phis.iter().find(|phi| phi.result == value)?;
        let step = *steps.iter().find(|step| step.from == value)?;
        let [one, other] = phi.incoming[..] else { return None };
        let (entered, looped) = if one.0 == back { (other, one) } else { (one, other) };
        (looped.0 == back && entered.0 != back && body.first_name(looped.1) == step.out).then_some(Carried {
            entry: entered.1,
            entered: entered.0,
            step,
        })
    }
}

/// The address of one side of the copy: a carried value, plus an offset the
/// loop leaves alone where it has one.
struct Pointer {
    carried: Carried,
    offset: Option<Reg>,
}

/// The register `ldir` leaves what is read after the loop in.
#[derive(Clone, Copy, Eq, PartialEq)]
enum End {
    Source,
    Destination,
    /// The count, zero.
    Count,
}

/// A loop that copies bytes.
struct CopyLoop {
    /// Where the loop is left, a block id.
    exit: u32,
    source: Pointer,
    destination: Pointer,
    count: Carried,
    width: Width,
    /// The names read after the loop, and what each is the last value of.
    ends: Vec<(Reg, End)>,
}

/// Where `block` goes, as block ids, when the flags say zero and when they do
/// not, if that is how it ends.
fn zero_branch(block: &Block) -> Option<(u32, u32)> {
    let [.., branch, jump] = &block.insts[..] else { return None };
    let (Kind::Op(condition), Kind::Op("JP")) = (branch.kind, jump.kind) else { return None };
    let (Some(&Operand::Block(taken)), &[Operand::Block(other)]) = (branch.operands.first(), &jump.operands[..]) else {
        return None;
    };
    match condition {
        "JPZ" => Some((taken, other)),
        "JPNZ" => Some((other, taken)),
        _ => None,
    }
}

/// Where the block at `at` goes when it goes round again unless the flags say
/// zero: the block it leaves to, and the index of the block it comes back from
/// (its own, or one that only jumps back).
fn repeats_until_zero(
    function: &MFunction,
    at: usize,
) -> Option<(u32, usize)> {
    let block = &function.blocks[at];
    let (exit, again) = zero_branch(block)?;
    let back = function.blocks.iter().position(|one| one.id == again)?;
    let only_jumps_back = |latch: &Block| {
        latch.phis.is_empty()
            && matches!(
                &latch.insts[..],
                [one] if one.kind == Kind::Op("JP") && one.operands[..] == [Operand::Block(block.id)]
            )
    };
    (exit != block.id && exit != again && (back == at || only_jumps_back(&function.blocks[back])))
        .then_some((exit, back))
}

/// The register `reg` is a copy of, through every copy between virtual ones.
fn copied_from(
    function: &MFunction,
    mut reg: Reg,
) -> Reg {
    let source = |reg: Reg| {
        function
            .blocks
            .iter()
            .flat_map(|block| &block.insts)
            .find_map(
                |inst| match (inst.kind, &inst.operands[..]) {
                    (Kind::Copy, &[Operand::Def(to), Operand::Use(from @ Reg::Virt(_))]) if to == reg => Some(from),
                    _ => None,
                },
            )
    };
    while let Some(from) = source(reg).filter(|_| matches!(reg, Reg::Virt(_))) {
        reg = from;
    }
    reg
}

/// The byte `reg` is loaded with, if it is a constant.
fn constant_byte(
    function: &MFunction,
    reg: Reg,
) -> Option<u8> {
    let reg = copied_from(function, reg);
    function
        .blocks
        .iter()
        .flat_map(|block| &block.insts)
        .find_map(
            |inst| match (inst.kind, &inst.operands[..]) {
                (Kind::Op("LD8ri"), &[Operand::Def(to), Operand::Imm(value)]) if to == reg => Some(value as u8),
                _ => None,
            },
        )
}

/// Whether `value` was tested on the only way to the edge from the block at
/// `from` to the one at `to`, and is not zero there: the guard of a
/// `while (n--)` the mid-end turned.
fn known_nonzero(
    function: &MFunction,
    value: Reg,
    mut from: usize,
    mut to: usize,
) -> bool {
    let first_name = |reg: Reg| copied_from(function, reg);
    let value = first_name(value);
    // the value the flags at the end of `block` test, held in `a` or itself
    let tested = |block: &Block| {
        let test = block.insts.iter().rposition(|inst| inst.call || inst.sets_flags())?;
        let (Kind::Op("CP8i" | "CP16i"), &[_, Operand::Use(of), Operand::Imm(0), ..]) =
            (block.insts[test].kind, &block.insts[test].operands[..])
        else {
            return None;
        };
        let held = block.insts[..test].iter().rev().find(|inst| inst.operands.contains(&Operand::Def(of)));
        match held.map(|inst| (inst.kind, &inst.operands[..])) {
            Some((Kind::Copy, &[_, Operand::Use(from)])) if matches!(of, Reg::Phys(_)) => Some(first_name(from)),
            _ => Some(first_name(of)),
        }
    };
    let cfg = Cfg::new(function);
    for _ in 0..function.blocks.len() {
        let block = &function.blocks[from];
        if zero_branch(block).is_some_and(|(zero, not)| not == function.blocks[to].id && zero != not)
            && tested(block) == Some(value)
        {
            return true;
        }
        let [before] = cfg.preds[from][..] else { return false };
        (from, to) = (before, from);
    }
    false
}

/// A new virtual register.
fn fresh(
    function: &mut MFunction,
    class: Class,
) -> Reg {
    function.classes.push(class);
    Reg::Virt(function.classes.len() as u32 - 1)
}

/// The virtual registers `block` defines.
fn defined_in(block: &Block) -> HashSet<Reg> {
    let written = block
        .insts
        .iter()
        .flat_map(|inst| &inst.operands)
        .filter_map(
            |operand| match operand {
                Operand::Def(reg @ Reg::Virt(_)) => Some(*reg),
                _ => None,
            },
        );
    block.phis.iter().map(|phi| phi.result).chain(written).collect()
}

impl Pointer {
    /// The pointer as it enters the loop at `at`; an offset is added by the
    /// loop's own instruction.
    fn start(
        &self,
        function: &mut MFunction,
        at: usize,
        into: &mut Vec<Inst>,
    ) -> Reg {
        let Some(offset) = self.offset else { return self.carried.entry };
        let add = function.blocks[at].insts.iter().find(|inst| inst.kind == Kind::Op("ADD16"));
        let mut add = add.expect("an offset is added in the loop").clone();
        let (hl, sum) = (Reg::Phys(reg::HL), fresh(function, Class::Gr16));
        add.operands = vec![Operand::Def(hl), Operand::Use(hl), Operand::Use(offset)];
        into.extend([Inst::copy(hl, self.carried.entry), add, Inst::copy(sum, hl)]);
        sum
    }
}

impl CopyLoop {
    /// The copy loop the block at `at` is.
    fn of(
        function: &MFunction,
        at: usize,
    ) -> Option<CopyLoop> {
        let block = &function.blocks[at];
        let (exit, back) = repeats_until_zero(function, at)?;
        let body = Body::of(&block.insts[..block.insts.len() - 2])?;
        let defined = defined_in(block);
        let pointer = |held: Held| {
            let carried = |value: Reg| Carried::of(block, &body, value, &body.ups, back);
            let plus = |value: Reg, offset: Reg| {
                let stays = matches!(offset, Reg::Virt(_)) && !defined.contains(&offset);
                Some(Pointer { carried: carried(value).filter(|_| stays)?, offset: Some(offset) })
            };
            match held {
                Held::Value(value) => Some(Pointer { carried: carried(value)?, offset: None }),
                Held::Sum(one, other) => plus(one, other).or_else(|| plus(other, one)),
                Held::Byte => None,
            }
        };
        let (source, destination) = (pointer(body.from)?, pointer(body.to)?);
        let count = Carried::of(block, &body, body.down.from, &[body.down], back)?;
        // every value the loop carries is one of these
        let steps = [source.carried.step.at, destination.carried.step.at];
        if body.from == body.to
            || block.phis.len() != body.ups.len() + 1
            || body.ups.iter().any(|step| !steps.contains(&step.at))
        {
            return None;
        }
        let mut copy = CopyLoop { exit, source, destination, count, width: body.width, ends: Vec::new() };
        copy.ends = copy.read_after(function, at, &body, &defined)?;
        Some(copy)
    }

    /// The names of the loop, those `defined` in it, that are read after it.
    /// None where one is not the last value of a pointer or of the count:
    /// `ldir` leaves no other.
    fn read_after(
        &self,
        function: &MFunction,
        at: usize,
        body: &Body,
        defined: &HashSet<Reg>,
    ) -> Option<Vec<(Reg, End)>> {
        let last = |pointer: &Pointer| pointer.offset.is_none().then_some(pointer.carried.step.out);
        let lasts = [
            (last(&self.source), End::Source),
            (last(&self.destination), End::Destination),
            (Some(self.count.step.out), End::Count),
        ];
        let others = || function.blocks.iter().enumerate().filter(|(index, _)| *index != at).map(|(_, block)| block);
        let read =
            others().flat_map(|block| &block.insts).flat_map(|inst| &inst.operands).filter_map(
                |operand| match operand {
                    Operand::Use(reg) => Some(*reg),
                    _ => None,
                },
            );
        let incoming = others().flat_map(|block| &block.phis).flat_map(|phi| phi.incoming.iter().map(|(_, reg)| *reg));
        let mut ends: Vec<(Reg, End)> = Vec::new();
        for reg in read.chain(incoming).filter(|reg| defined.contains(reg)) {
            let (_, end) = lasts.iter().find(|(last, _)| *last == Some(body.first_name(reg)))?;
            if !ends.iter().any(|(named, _)| *named == reg) {
                ends.push((reg, *end));
            }
        }
        Some(ends)
    }

    /// Puts the `ldir` in the loop's block, `at`. The block takes a new id: it
    /// runs once an entry now, and the loop's frequency goes by the old one.
    fn replace(
        self,
        function: &mut MFunction,
        at: usize,
    ) {
        let (hl, de, bc) = (Reg::Phys(reg::HL), Reg::Phys(reg::DE), Reg::Phys(reg::BC));
        let mut insts = Vec::new();
        let source = self.source.start(function, at, &mut insts);
        let destination = self.destination.start(function, at, &mut insts);
        let count = match self.width {
            Width::Word => self.count.entry,
            Width::Byte => self.trips_of_a_byte(function, at, &mut insts),
        };
        // of the six orders, the one the allocator makes the smallest code of
        insts.extend([Inst::copy(de, source), Inst::copy(bc, count), Inst::copy(hl, destination), ldir()]);
        let zero = match self.width {
            Width::Byte => "LD8ri",
            Width::Word => "LD16ri",
        };
        insts.extend(self.ends.iter().map(|&(name, end)| match end {
            End::Source => Inst::copy(name, hl),
            End::Destination => Inst::copy(name, de),
            End::Count => constant(zero, name, 0),
        }));
        let (loop_id, id) = (function.blocks[at].id, function.fresh_block_id());
        for operand in function.blocks.iter_mut().flat_map(|block| &mut block.insts).flat_map(|inst| &mut inst.operands)
        {
            if *operand == Operand::Block(loop_id) {
                *operand = Operand::Block(id);
            }
        }
        let block = &mut function.blocks[at];
        block.id = id;
        let mut jump = block.insts.pop().expect("the loop ends in a jump");
        jump.operands = vec![Operand::Block(self.exit)];
        insts.push(jump);
        block.phis.clear();
        block.insts = insts;
    }

    /// The trips of a byte counter as a word, `((n - 1) & 255) + 1`: 256 for
    /// zero. A constant is worked out here, and the byte is widened as it is
    /// where the way in shows it is not zero; else the steps are the loop's own
    /// instructions on other registers.
    fn trips_of_a_byte(
        &self,
        function: &mut MFunction,
        at: usize,
        into: &mut Vec<Inst>,
    ) -> Reg {
        let known = constant_byte(function, self.count.entry);
        let nonzero = known_nonzero(function, self.count.entry, self.count.entered, at);
        let [less, wide, trips] = [Class::Gr8, Class::Gr16, Class::Gr16].map(|class| fresh(function, class));
        let widen = |byte: Reg| Inst::new(Kind::Op("ZEXT8"), vec![Operand::Def(wide), Operand::Use(byte)]);
        if let Some(count) = known {
            into.push(constant("LD16ri", trips, i64::from(count.wrapping_sub(1)) + 1));
            return trips;
        }
        if nonzero {
            into.push(widen(self.count.entry));
            return wide;
        }
        let insts = &function.blocks[at].insts;
        let stepped = |step: Step, out: Reg, from: Reg| Inst {
            operands: vec![Operand::Def(out), Operand::Use(from)],
            ..insts[step.at].clone()
        };
        into.extend([
            stepped(self.count.step, less, self.count.entry),
            widen(less),
            stepped(self.source.carried.step, trips, wide),
        ]);
        trips
    }
}

/// `load`, `LD8ri` or `LD16ri`, of `value` into `to`.
fn constant(
    load: &'static str,
    to: Reg,
    value: i64,
) -> Inst {
    Inst {
        rematerializable: true,
        cheap_as_move: true,
        ..Inst::new(Kind::Op(load), vec![Operand::Def(to), Operand::Imm(value)])
    }
}

/// `LDIR`: the destination in `hl`, the source in `de`, the count in `bc`. It
/// leaves the source's end in `hl` and the destination's in `de`.
fn ldir() -> Inst {
    let pairs = [reg::HL, reg::DE, reg::BC].map(Reg::Phys);
    let writes = pairs.into_iter().chain([Reg::Phys(reg::FLAGS)]).map(Operand::Def);
    Inst {
        sets_flags: true,
        may_load: true,
        may_store: true,
        ..Inst::new(Kind::Op("LDIR"), pairs.into_iter().map(Operand::Use).chain(writes).collect())
    }
}

/// A copy of a constant, nonzero count as the bare `ldir`.
///
/// `EmitTargetCodeForMemcpy` emits the guarded `LDIRG` for any size, which
/// tests `bc` (`ld a,b; or a,c; jr z`: 3 B, 15 T) before a copy whose count is
/// a constant that cannot be zero. The unguarded `LDIR` is the form for a count
/// known to be nonzero (`z80.td`); its count is the immediate that reaches `bc`
/// through the copy before it, in the block or as the one definition of the
/// register copied.
///
/// DEVIATE Z80-LDIR-KNOWN-COUNT (owner z80, exit 2027-01-14: closes when the
/// memcpy lowering picks the bare form at DAG time; today the pass is -476 B
/// on memory_expansion and -4..-8 B on four more at O2): no LLVM pass; X86's
/// `rep movs` has no guard to drop. `ldir` of zero copies 65536, and the
/// combine that sees the constant runs before the count is a register.
/// Renewed 2026-12-15 on memory_expansion -476 B, four more -4..-8 B at O2
/// (first recorded in #11047, 2026-12-01); re-measure by 2027-01-07, owner z80.
pub fn known_counts_to_bare_ldir(function: &mut MFunction) -> bool {
    let mut defs: HashMap<u32, u32> = HashMap::default();
    let mut constants: HashMap<u32, i64> = HashMap::default();
    for block in &function.blocks {
        for inst in &block.insts {
            for operand in &inst.operands {
                if let Operand::Def(Reg::Virt(v)) = operand {
                    *defs.entry(*v).or_default() += 1;
                }
            }
            if let (Kind::Op("LD16ri"), [Operand::Def(Reg::Virt(v)), Operand::Imm(value)]) =
                (inst.kind, &inst.operands[..])
            {
                constants.insert(*v, *value);
            }
        }
    }
    let nonzero = |value: i64| value & 0xFFFF != 0;
    let mut changed = false;
    for block in &mut function.blocks {
        for at in 0..block.insts.len() {
            if block.insts[at].kind != Kind::Op("LDIRG") {
                continue;
            }
            // what last wrote `bc` before the copy
            let Some(writer) =
                block.insts[..at].iter().rposition(|inst| inst.operands.contains(&Operand::Def(Reg::Phys(reg::BC))))
            else {
                continue;
            };
            let known = match (block.insts[writer].kind, &block.insts[writer].operands[..]) {
                (Kind::Copy, [Operand::Def(Reg::Phys(_)), Operand::Use(Reg::Virt(v))]) => {
                    defs.get(v) == Some(&1) && constants.get(v).copied().is_some_and(nonzero)
                }
                (Kind::Op("LD16ri"), [Operand::Def(Reg::Phys(_)), Operand::Imm(value)]) => nonzero(*value),
                _ => false,
            };
            if !known {
                continue;
            }
            // the bare form leaves `a` alone
            let inst = &mut block.insts[at];
            inst.kind = Kind::Op("LDIR");
            inst.operands.retain(|operand| *operand != Operand::Def(Reg::Phys(reg::A)));
            changed = true;
        }
    }
    changed
}
