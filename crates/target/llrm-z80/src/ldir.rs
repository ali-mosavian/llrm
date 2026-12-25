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
//! Instead of a count of its own the loop may step a value, a pointer or not,
//! up to a bound (`again unless s' == end`): the bound less the start is the
//! count, again with zero for the whole range.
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

/// A step of a register by one: the instruction, its operation, its result and
/// what it steps.
#[derive(Clone, Copy)]
struct Step {
    at: usize,
    op: &'static str,
    out: Reg,
    from: Reg,
}

/// The value the loop is left at.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Bound {
    Constant(i64),
    Value(Reg),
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
    steps: Vec<Step>,
    /// The result of a step the jump tests, and what for.
    tested: (Reg, Bound),
    held: HashMap<Reg, Held>,
}

impl Body {
    /// `insts` as the body of a copy loop whose jump reads whether a stepped
    /// value is at its bound: nothing else is in it.
    fn of(insts: &[Inst]) -> Option<Body> {
        let mut held: HashMap<Reg, Held> = HashMap::default();
        let (mut from, mut to, mut steps, mut tested) = (None, None, Vec::<Step>::new(), None);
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
                (Kind::Op(op @ ("INC16" | "DEC16" | "DEC8")), &[Operand::Def(out), Operand::Use(of)]) => {
                    steps.push(Step { at, op, out, from: value(of)? });
                    // `dec r` tests its result, the words' steps leave the
                    // flags alone
                    if inst.sets_flags() {
                        tested = Some((out, Bound::Constant(0)));
                    }
                }
                (Kind::Op("CP8i" | "CP16i"), &[_, Operand::Use(of), Operand::Imm(bound), ..]) => {
                    tested = Some((value(of)?, Bound::Constant(bound)));
                    // the word's test goes through `a`
                    held.remove(&Reg::Phys(reg::A));
                }
                (Kind::Op("CP16"), &[_, Operand::Use(one), Operand::Use(other), ..]) => {
                    let (one, other) = (value(one)?, value(other)?);
                    let stepped = |reg: Reg| steps.iter().any(|step| step.out == reg);
                    tested = Some(if stepped(one) { (one, Bound::Value(other)) } else { (other, Bound::Value(one)) });
                    held.remove(&Reg::Phys(reg::A));
                }
                _ => return None,
            }
        }
        Some(Body { from: from?, to: to?, steps, tested: tested?, held })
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
    /// The phi of `block` for `value`, stepped by `step` and coming back as its
    /// result from the block `back`.
    fn of(
        block: &Block,
        body: &Body,
        step: Step,
        back: usize,
    ) -> Option<Carried> {
        let phi = block.phis.iter().find(|phi| phi.result == step.from)?;
        let [one, other] = phi.incoming[..] else { return None };
        let (entered, looped) = if one.0 == back { (other, one) } else { (one, other) };
        (looped.0 == back && entered.0 != back && body.first_name(looped.1) == step.out).then_some(Carried {
            entry: entered.1,
            entered: entered.0,
            step,
        })
    }
}

impl Carried {
    /// The load of a constant as wide as the value.
    fn load(&self) -> &'static str {
        if self.step.op == "DEC8" { "LD8ri" } else { "LD16ri" }
    }
}

/// The address of one side of the copy: a carried value, plus an offset the
/// loop leaves alone where it has one.
struct Pointer {
    carried: Carried,
    offset: Option<Reg>,
}

/// What a value read after the loop is the last value of.
#[derive(Clone, Copy, Eq, PartialEq)]
enum End {
    Source,
    Destination,
    /// The value tested: the bound.
    Tested,
}

/// A loop that copies bytes.
struct CopyLoop {
    /// Where the loop is left, a block id.
    exit: u32,
    source: Pointer,
    destination: Pointer,
    /// The value the loop tests, and what it is left at.
    tested: Carried,
    bound: Bound,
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

/// What `reg` is loaded with, if it is a constant.
fn known_constant(
    function: &MFunction,
    reg: Reg,
) -> Option<i64> {
    let reg = copied_from(function, reg);
    function
        .blocks
        .iter()
        .flat_map(|block| &block.insts)
        .find_map(
            |inst| match (inst.kind, &inst.operands[..]) {
                (Kind::Op("LD8ri" | "LD16ri"), &[Operand::Def(to), Operand::Imm(value)]) if to == reg => Some(value),
                _ => None,
            },
        )
}

/// What the flags at the end of `block` compare: the compare's place, a value
/// held in `a` or itself, and what with, both by the first name of a copy.
fn compared(
    function: &MFunction,
    block: &Block,
) -> Option<(usize, Reg, Bound)> {
    let at = block.insts.iter().rposition(|inst| inst.call || inst.sets_flags())?;
    let first_name = |reg: Reg| copied_from(function, reg);
    match (block.insts[at].kind, &block.insts[at].operands[..]) {
        (Kind::Op("CP8i" | "CP16i"), &[_, Operand::Use(of), Operand::Imm(with), ..]) => {
            let held = block.insts[..at].iter().rev().find(|inst| inst.operands.contains(&Operand::Def(of)));
            let value = match held.map(|inst| (inst.kind, &inst.operands[..])) {
                Some((Kind::Copy, &[_, Operand::Use(from)])) if matches!(of, Reg::Phys(_)) => from,
                _ => of,
            };
            Some((at, first_name(value), Bound::Constant(with)))
        }
        (Kind::Op("CP16"), &[_, Operand::Use(one), Operand::Use(other), ..]) => {
            Some((at, first_name(one), Bound::Value(first_name(other))))
        }
        _ => None,
    }
}

/// The guard of a `while` loop the mid-end turned: the block and the compare on
/// the only way to the edge from the block at `from` to the one at `to` that
/// takes another way where the two values it compares, `wanted`, are equal.
fn guard(
    function: &MFunction,
    mut from: usize,
    mut to: usize,
    wanted: impl Fn(Reg, Bound) -> bool,
) -> Option<(usize, usize)> {
    let cfg = Cfg::new(function);
    for _ in 0..function.blocks.len() {
        let block = &function.blocks[from];
        if zero_branch(block).is_some_and(|(equal, not)| not == function.blocks[to].id && equal != not) {
            if let Some((at, ..)) = compared(function, block).filter(|&(_, one, other)| wanted(one, other)) {
                return Some((from, at));
            }
        }
        let [before] = cfg.preds[from][..] else { return None };
        (from, to) = (before, from);
    }
    None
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
    /// The pointer as it enters the loop.
    fn start(
        &self,
        function: &mut MFunction,
        into: &mut Vec<Inst>,
    ) -> Reg {
        let Some(offset) = self.offset else { return self.carried.entry };
        let (hl, sum) = (Reg::Phys(reg::HL), fresh(function, Class::Gr16));
        let operands = vec![Operand::Def(hl), Operand::Use(hl), Operand::Use(offset)];
        into.extend([
            Inst::copy(hl, self.carried.entry),
            Inst { sets_flags: true, commutable: true, ..Inst::new(Kind::Op("ADD16"), operands) },
            Inst::copy(sum, hl),
        ]);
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
        let stays = |reg: Reg| matches!(reg, Reg::Virt(_)) && !defined.contains(&reg);
        let carried = |step: &Step| Carried::of(block, &body, *step, back);
        let pointer = |held: Held| {
            let up =
                |value: Reg| body.steps.iter().find(|step| step.from == value && step.op == "INC16").and_then(carried);
            let plus = |value: Reg, offset: Reg| {
                Some(Pointer { carried: up(value).filter(|_| stays(offset))?, offset: Some(offset) })
            };
            match held {
                Held::Value(value) => Some(Pointer { carried: up(value)?, offset: None }),
                Held::Sum(one, other) => plus(one, other).or_else(|| plus(other, one)),
                Held::Byte => None,
            }
        };
        let (source, destination) = (pointer(body.from)?, pointer(body.to)?);
        let (result, bound) = body.tested;
        let tested = carried(body.steps.iter().find(|step| step.out == result)?)?;
        let countable = match (tested.step.op, bound) {
            ("INC16", Bound::Value(bound)) => stays(bound),
            ("INC16", Bound::Constant(_)) => true,
            (_, bound) => matches!(bound, Bound::Constant(0)),
        };
        // every value the loop carries is one of the three
        let used: HashSet<usize> =
            [&source.carried, &destination.carried, &tested].into_iter().map(|one| one.step.at).collect();
        if !countable || body.from == body.to || used.len() != body.steps.len() || used.len() != block.phis.len() {
            return None;
        }
        let mut copy = CopyLoop { exit, source, destination, tested, bound, ends: Vec::new() };
        copy.ends = copy.read_after(function, at, &body, &defined)?;
        Some(copy)
    }

    /// The names of the loop, those `defined` in it, that are read after it.
    /// None where one is not the last value of a pointer or of what it tests:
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
            (Some(self.tested.step.out), End::Tested),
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
        let source = self.source.start(function, &mut insts);
        let destination = self.destination.start(function, &mut insts);
        let count = self.trips(function, at, &mut insts);
        // of the six orders, the one the allocator makes the smallest code of
        insts.extend([Inst::copy(de, source), Inst::copy(bc, count), Inst::copy(hl, destination), ldir()]);
        insts.extend(self.ends.iter().map(|&(name, end)| match (end, self.bound) {
            (End::Source, _) => Inst::copy(name, hl),
            (End::Destination, _) => Inst::copy(name, de),
            (End::Tested, Bound::Value(bound)) => Inst::copy(name, bound),
            (End::Tested, Bound::Constant(bound)) => constant(self.tested.load(), name, bound),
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

    /// The trips of the loop as a word, zero for all 65536.
    fn trips(
        &self,
        function: &mut MFunction,
        at: usize,
        into: &mut Vec<Inst>,
    ) -> Reg {
        let start = self.tested.entry;
        match (self.tested.step.op, self.bound) {
            ("DEC8", _) => self.trips_of_a_byte(function, at, into),
            ("DEC16", _) => start,
            (_, Bound::Value(bound)) => self.trips_to(bound, function, at, into),
            (_, Bound::Constant(bound)) => {
                let word = fresh(function, Class::Gr16);
                if let Some(start) = known_constant(function, start) {
                    into.push(constant("LD16ri", word, (bound - start) & 0xFFFF));
                    return word;
                }
                into.push(constant("LD16ri", word, bound & 0xFFFF));
                let trips = fresh(function, Class::Gr16);
                into.push(difference(trips, word, start));
                trips
            }
        }
    }

    /// The trips of a loop that steps its start up to `bound`. A guard that
    /// compares the two tests their difference for zero instead: 2 B for 6.
    fn trips_to(
        &self,
        bound: Reg,
        function: &mut MFunction,
        at: usize,
        into: &mut Vec<Inst>,
    ) -> Reg {
        let trips = fresh(function, Class::Gr16);
        let (one, other) = (copied_from(function, self.tested.entry), copied_from(function, bound));
        let both = |a: Reg, b: Bound| (a, b) == (one, Bound::Value(other)) || (a, b) == (other, Bound::Value(one));
        let Some((block, compare)) = guard(function, self.tested.entered, at, both) else {
            into.push(difference(trips, bound, self.tested.entry));
            return trips;
        };
        let insts = &mut function.blocks[block].insts;
        insts[compare].kind = Kind::Op("CP16i");
        insts[compare].operands[1] = Operand::Use(trips);
        insts[compare].operands[2] = Operand::Imm(0);
        // the names the compare reads: the loop's own may be made after it
        insts.insert(compare, difference(trips, other, one));
        trips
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
        let known = known_constant(function, self.tested.entry);
        let count = copied_from(function, self.tested.entry);
        let is_zero = |value: Reg, with: Bound| (value, with) == (count, Bound::Constant(0));
        let nonzero = guard(function, self.tested.entered, at, is_zero).is_some();
        let [less, wide, trips] = [Class::Gr8, Class::Gr16, Class::Gr16].map(|class| fresh(function, class));
        let widen = |byte: Reg| Inst::new(Kind::Op("ZEXT8"), vec![Operand::Def(wide), Operand::Use(byte)]);
        if let Some(count) = known {
            into.push(constant("LD16ri", trips, ((count - 1) & 0xFF) + 1));
            return trips;
        }
        if nonzero {
            into.push(widen(self.tested.entry));
            return wide;
        }
        let insts = &function.blocks[at].insts;
        let stepped = |step: Step, out: Reg, from: Reg| Inst {
            operands: vec![Operand::Def(out), Operand::Use(from)],
            ..insts[step.at].clone()
        };
        into.extend([
            stepped(self.tested.step, less, self.tested.entry),
            widen(less),
            stepped(self.source.carried.step, trips, wide),
        ]);
        trips
    }
}

/// `one` less `other` into `to`, byte by byte through `a`: the result is wanted
/// in `bc`, where `sbc hl` does not leave it.
fn difference(
    to: Reg,
    one: Reg,
    other: Reg,
) -> Inst {
    let clobbered = [reg::FLAGS, reg::A].map(|reg| Operand::Def(Reg::Phys(reg)));
    let operands = [Operand::Def(to), Operand::Use(one), Operand::Use(other)].into_iter().chain(clobbered);
    Inst { sets_flags: true, ..Inst::new(Kind::Op("SUB16A"), operands.collect()) }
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
