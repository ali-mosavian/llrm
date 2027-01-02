//! After allocation: the pseudos become Z80 instructions, printed in sdasz80
//! syntax.
//!
//! # How it works
//! Every expansion is `ld` only where the pseudo is a move (`LO`, `HI`,
//! `PACK`, a copy, a spill), so none touches the flags a branch reads. A pseudo
//! that needs a scratch register the allocator has no way to name is refused
//! (`Err`), not expanded into whatever register happens to be free.
//!
//! DEVIATE: the text is written by hand per instruction, not from the `.td` asm
//! strings (they name no operands after allocation). Reason: nothing else reads
//! them yet. Exit: the MC printer.

use llrm_codegen::backend::frameobjects::{Sorting, order_frame_objects};
use llrm_lir::registers::RegId;
use llrm_spike_mf::livephys::PhysLiveness;
use llrm_spike_mf::regalloc::{Assignment, Target};

use crate::mfunc::{Inst, Kind, MFunction, Operand, Reg, moves_stack_pointer};
use crate::regalloc::Z80Registers;
use crate::{REGISTER_INFO, reg};

/// A line of the function: a label or an instruction.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Line {
    Label(String),
    Inst(String),
    /// The source line of the instructions that follow (`-g`); no code.
    Loc(u32),
}

/// The label of block `id` of the function numbered `number`.
pub fn label(
    number: usize,
    id: u32,
) -> String {
    format!("L{number}_{id}")
}

/// The stack frame addressed through IX: IX points at the saved IX, the
/// return address is above it, the arguments above that, and the frame objects
/// and spill slots below.
#[derive(Default)]
struct Frame {
    /// Bytes below IX.
    size: i64,
    /// The offset from IX of each object, by frame index.
    offsets: llrm_support::hash::HashMap<i32, i64>,
    /// Whether the function sets IX up at all.
    active: bool,
    /// Whether the body moves SP (`moves_stack_pointer`).
    moves_sp: bool,
}

impl Frame {
    /// How far the prologue leaves SP below IX.
    fn below_ix(&self) -> i64 {
        let pushes = (self.size + 1) / 2;
        if pushes <= 3 { 2 * pushes } else { self.size }
    }

    /// [`Self::below_ix`] in the body, unless the body moves SP.
    fn sp_below_ix(&self) -> Option<i64> {
        (!self.moves_sp).then(|| self.below_ix())
    }
}

/// The register a stack address is worked out from.
#[derive(Clone, Copy)]
enum StackBase {
    Sp,
    Ix,
}

/// Bytes of return address and saved IX before the first argument
/// (`calling.toml`'s `first_argument_offset`).
const FIRST_ARGUMENT: i64 = 4;

struct Printer<'a> {
    assignment: &'a Assignment,
    number: usize,
    out: Vec<Line>,
    frame: Frame,
    /// The blocks that are only a `ret`.
    returns_bare: Vec<u32>,
    /// The jump tables to print after the function: the index and the block of
    /// each entry.
    tables: Vec<(i64, Vec<u32>)>,
    /// How many times each virtual register is read.
    reads: llrm_support::hash::HashMap<u32, usize>,
    /// A reload the next instruction reads from the frame itself: the register
    /// it would have gone to, and the cell.
    folded: Option<(RegId, String)>,
    /// The same for a word reloaded into a pair that an `and`/`or`/`xor` of
    /// words reads: the cell of each byte.
    folded_word: Option<(RegId, [String; 2])>,
    /// Instructions after the current one that were printed with it.
    skip: usize,
    /// Bytes of stack arguments reserved below the frame, while a call is being
    /// set up.
    call_bytes: i64,
    /// Bytes of spills pushed (`PUSHP`) and not yet popped: they lie above the
    /// stack arguments of a call.
    spill_bytes: i64,
    /// The live lanes of the allocated function, and the block and
    /// instruction being printed.
    liveness: llrm_spike_mf::livephys::PhysLiveness,
    function: &'a MFunction,
    at: (usize, usize),
}

fn name(register: RegId) -> &'static str {
    REGISTER_INFO.name(register).expect("a register of the file")
}

/// The low and high byte of a pair.
pub(crate) fn lanes(pair: RegId) -> Result<(RegId, RegId), String> {
    if pair == reg::BC {
        Ok((reg::C, reg::B))
    } else if pair == reg::DE {
        Ok((reg::E, reg::D))
    } else if pair == reg::HL {
        Ok((reg::L, reg::H))
    } else {
        Err(format!("{} has no byte halves", name(pair)))
    }
}

/// SDCC's register list of a value held in `register`: `[l,h]` for a pair.
pub(crate) fn register_list(register: RegId) -> String {
    match lanes(register) {
        Ok((low, high)) => format!("[{},{}]", name(low), name(high)),
        Err(_) => format!("[{}]", name(register)),
    }
}

/// `hl`, `bc` or `de` as the pointer of an `ld a,(rr)`.
fn pointer(register: RegId) -> Result<&'static str, String> {
    if is_pair(register) { Ok(name(register)) } else { Err(format!("{} is no pointer pair", name(register))) }
}

thread_local! {
    /// Set while a variant is priced: the printer leaves its peepholes out.
    pub static PRICING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

thread_local! {
    /// Set for the size levels, where bytes decide and clocks may not grow
    /// (-O0, -O1, -Os, -Oz); at -O2 and -O3 one byte is three clocks.
    pub static BYTES_FIRST: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
}

fn is_pair(register: RegId) -> bool {
    register == reg::BC || register == reg::DE || register == reg::HL
}

impl Printer<'_> {
    fn push(
        &mut self,
        text: impl Into<String>,
    ) {
        let text = text.into();
        // `ld r, a` then `ld a, r`: `a` still holds what `r` was just given and
        // neither load touches the flags (an `and`/`or` chain on one byte went
        // `ld c, a; ld a, c` between its steps). Registers only: a memory
        // cell may be volatile. Not while pricing: the price at the speed
        // levels is taken before the peepholes.
        if let Some(from) = text.strip_prefix("ld a, ").filter(|from| from.len() == 1)
            && matches!(
                self.out.last(),
                Some(Line::Inst(last)) if *last == format!("ld {from}, a")
            )
            && !PRICING.with(|one| one.get())
        {
            return;
        }
        // `ex de, hl` twice is nothing; the flags are untouched
        if text == "ex de, hl"
            && matches!(self.out.last(), Some(Line::Inst(last)) if last == "ex de, hl")
            && !PRICING.with(|one| one.get())
        {
            self.out.pop();
            return;
        }
        self.out.push(Line::Inst(text));
    }

    fn physical(
        &self,
        register: Reg,
    ) -> RegId {
        match register {
            Reg::Phys(id) => id,
            Reg::Virt(v) => self.assignment.0[v as usize],
        }
    }

    /// The register of operand `at`, a def or a use.
    fn register(
        &self,
        inst: &Inst,
        at: usize,
    ) -> Result<RegId, String> {
        match inst.operands.get(at) {
            Some(Operand::Def(r) | Operand::Use(r)) => Ok(self.physical(*r)),
            other => Err(format!("operand {at} of {:?} is {other:?}, not a register", inst.kind)),
        }
    }

    fn immediate(
        &self,
        inst: &Inst,
        at: usize,
        mask: i64,
    ) -> Result<String, String> {
        match inst.operands.get(at) {
            Some(Operand::Imm(value)) => Ok(format!("#{}", value & mask)),
            Some(Operand::Symbol(symbol, 0)) => Ok(format!("#{}", self.symbol(symbol))),
            Some(Operand::Symbol(symbol, offset)) => Ok(format!("#{symbol}+{offset}")),
            other => Err(format!("operand {at} of {:?} is {other:?}, not an immediate", inst.kind)),
        }
    }

    /// A symbol as printed: a jump table's placeholder is the function's own
    /// label.
    fn symbol(
        &self,
        symbol: &str,
    ) -> String {
        match symbol.strip_prefix("$JT") {
            Some(index) => format!("L{}_JT{index}", self.number),
            None => symbol.to_owned(),
        }
    }

    fn byte_move(
        &mut self,
        to: RegId,
        from: RegId,
    ) {
        if to != from {
            self.push(format!("ld {}, {}", name(to), name(from)));
        }
    }

    /// Whether `a` holds 0 or 255 here: the last write to it in this straight
    /// line is `sbc a, a`, and the lines since only store it.
    fn a_is_mask(&self) -> bool {
        for line in self.out.iter().rev() {
            match line {
                Line::Loc(_) => continue,
                Line::Label(_) => return false,
                Line::Inst(text) if text == "sbc a, a" => return true,
                Line::Inst(text) => {
                    let stores = text
                        .strip_prefix("ld ")
                        .and_then(split_operands)
                        .is_some_and(|(to, from)| from == "a" && to != "a" && (to.len() == 1 || to.starts_with('(')));
                    if !stores {
                        return false;
                    }
                }
            }
        }
        false
    }

    /// Whether byte register `lane` holds 0 here: its last write in this
    /// straight line is `ld lane, #0`, and nothing since names its pair,
    /// jumps, calls or enters a label.
    fn lane_is_zero(
        &self,
        lane: RegId,
    ) -> bool {
        let want = name(lane);
        let pair = match want {
            "b" | "c" => "bc",
            "d" | "e" => "de",
            "h" | "l" => "hl",
            _ => return false,
        };
        for line in self.out.iter().rev() {
            match line {
                Line::Loc(_) => continue,
                Line::Label(_) => return false,
                Line::Inst(text) => {
                    if text == &format!("ld {want}, #0") {
                        return true;
                    }
                    // the other byte of the pair may be read or written; this
                    // one and the pair may not be named
                    let named = text
                        .split([' ', ',', '(', ')', '+'])
                        .filter(|word| !word.is_empty())
                        .skip(1)
                        .any(|word| word == want || word == pair);
                    if named || HIDDEN.contains(&text.split(' ').next().unwrap_or("")) {
                        return false;
                    }
                }
            }
        }
        false
    }

    /// A copy: bytes with `ld`, a pair as its two bytes.
    fn copy(
        &mut self,
        to: RegId,
        from: RegId,
        rest: &[Inst],
    ) -> Result<(), String> {
        if to == reg::HL && is_pair(from) && self.through_own_pair(from, rest)? {
            return Ok(());
        }
        match (is_pair(to), is_pair(from)) {
            // iy has no halves the Z80 can move: through the stack
            _ if to == reg::IY && is_pair(from) => {
                self.push(format!("push {}", name(from)));
                self.push("pop iy");
            }
            _ if from == reg::IY && is_pair(to) => {
                self.push("push iy");
                self.push(format!("pop {}", name(to)));
            }
            (false, false) => self.byte_move(to, from),
            (true, true) if to == from => {}
            // `de` and `hl` trade places in one byte; the source is dead, so
            // what lands in it is too
            (true, true) if to != reg::BC && from != reg::BC && self.pair_dead_after(from, rest) => {
                self.push("ex de, hl");
            }
            (true, true) => {
                let ((dl, dh), (sl, sh)) = (lanes(to)?, lanes(from)?);
                // a half nothing reads before it is written again is not moved
                let after = self
                    .liveness
                    .live_before::<Z80Registers>(
                        self.function,
                        self.assignment,
                        &REGISTER_INFO,
                        self.at.0,
                        self.at.1 + 1,
                    );
                if after.is_live(&REGISTER_INFO, dl) {
                    self.byte_move(dl, sl);
                }
                if after.is_live(&REGISTER_INFO, dh) {
                    self.byte_move(dh, sh);
                }
            }
            _ => return Err(format!("a copy of {} to {}", name(from), name(to))),
        }
        Ok(())
    }

    /// A pointer copied into `hl` only for the next instruction to load into
    /// or store from `a`, with `hl` dead after it, is read through its own
    /// pair (`ld a, (bc)`): no copy. Emits the access and skips the
    /// instruction; false when the pattern does not hold.
    fn through_own_pair(
        &mut self,
        from: RegId,
        rest: &[Inst],
    ) -> Result<bool, String> {
        let Some(next) = rest.first() else { return Ok(false) };
        let load = match next.kind {
            Kind::Op("LD8rm") => true,
            Kind::Op("LD8mr") => false,
            _ => return Ok(false),
        };
        if self.register(next, 0)? != reg::A || self.register(next, 1)? != reg::HL {
            return Ok(false);
        }
        let after = self
            .liveness
            .live_before::<Z80Registers>(self.function, self.assignment, &REGISTER_INFO, self.at.0, self.at.1 + 2);
        if after.is_live(&REGISTER_INFO, reg::HL) {
            return Ok(false);
        }
        let pair = pointer(from)?;
        self.push(if load { format!("ld a, ({pair})") } else { format!("ld ({pair}), a") });
        self.skip = 1;
        Ok(true)
    }

    /// `PACK pair, lo, hi`: two byte moves, ordered so that neither reads a
    /// byte the other wrote.
    fn pack(
        &mut self,
        pair: RegId,
        lo: RegId,
        hi: RegId,
        rest: &[Inst],
    ) -> Result<(), String> {
        let (dl, dh) = lanes(pair)?;
        if dl == hi && dh == lo && lo != hi {
            // the two bytes of a pair trade places: through `a`, if nothing
            // needs it
            if !self.dead_after(reg::A, rest) {
                return Err(format!("PACK swapping {} and {} needs a, which is live", name(lo), name(hi)));
            }
            self.push(format!("ld a, {}", name(dl)));
            self.push(format!("ld {}, {}", name(dl), name(dh)));
            self.push(format!("ld {}, a", name(dh)));
            return Ok(());
        }
        if dl == hi {
            self.byte_move(dh, hi);
            self.byte_move(dl, lo);
        } else {
            self.byte_move(dl, lo);
            self.byte_move(dh, hi);
        }
        Ok(())
    }

    fn instruction(
        &mut self,
        inst: &Inst,
        next: Option<u32>,
        rest: &[Inst],
    ) -> Result<(), String> {
        let name_of = |this: &Self, at| this.register(inst, at).map(name);
        let Kind::Op(op) = inst.kind else {
            let (to, from) = (self.register(inst, 0)?, self.register(inst, 1)?);
            return self.copy(to, from, rest);
        };
        match op {
            "LO" | "HI" => {
                let (lo, hi) = lanes(self.register(inst, 1)?)?;
                let to = self.register(inst, 0)?;
                self.byte_move(to, if op == "LO" { lo } else { hi });
            }
            "PACK" => {
                let (pair, lo, hi) = (self.register(inst, 0)?, self.register(inst, 1)?, self.register(inst, 2)?);
                self.pack(pair, lo, hi, rest)?;
            }
            "ZEXT8" => {
                let (pair, from) = (self.register(inst, 0)?, self.register(inst, 1)?);
                let (dl, dh) = lanes(pair)?;
                // the byte is read before the high half is cleared
                self.byte_move(dl, from);
                self.push(format!("ld {}, #0", name(dh)));
            }
            "SEXT8" => {
                let (pair, _) = (self.register(inst, 0)?, self.register(inst, 1)?);
                let (dl, dh) = lanes(pair)?;
                self.push(format!("ld {}, a", name(dl)));
                // `a` is 0 or 255 already: its sign is itself
                if !self.a_is_mask() {
                    self.push("rla");
                    self.push("sbc a, a");
                }
                self.push(format!("ld {}, a", name(dh)));
            }
            "SUBZX8" => {
                // the subtraction's low byte, then its borrow as the high byte
                let (pair, from) = (self.register(inst, 0)?, self.source(inst, 2)?);
                let (dl, dh) = lanes(pair)?;
                self.push(format!("sub a, {from}"));
                self.push(format!("ld {}, a", name(dl)));
                self.push("sbc a, a");
                self.push(format!("ld {}, a", name(dh)));
            }
            "ADD8r" | "SUB8r" | "AND8r" | "OR8r" | "XOR8r" => {
                let mnemonic = op[..op.len() - 2].to_lowercase();
                let source = self.source(inst, 2)?;
                self.push(format!("{mnemonic} a, {source}"));
            }
            "ADD8m" | "SUB8m" | "AND8m" | "OR8m" | "XOR8m" => {
                let mnemonic = op[..op.len() - 2].to_lowercase();
                self.push(format!("{mnemonic} a, (hl)"));
            }
            "CP8m" => self.push("cp a, (hl)"),
            "ADD8i" | "SUB8i" | "AND8i" | "OR8i" | "XOR8i" => {
                let mnemonic = op[..op.len() - 2].to_lowercase();
                let value = self.immediate(inst, 2, 0xFF)?;
                self.push(format!("{mnemonic} a, {value}"));
            }
            "INC8" | "DEC8" | "INC16" | "DEC16" => {
                let mnemonic = op[..3].to_lowercase();
                let to = name_of(self, 0)?;
                self.push(format!("{mnemonic} {to}"));
            }
            // the word stepped when the condition holds: `jr` over the step
            // on its opposite (a step leaves the flags alone)
            "INC16c" | "DEC16c" => {
                let Some(Operand::Imm(cond)) = inst.operands.get(2) else {
                    return Err("a conditional step without a condition".to_owned());
                };
                let opposite =
                    ["z", "nz", "c", "nc"].get(*cond as usize).ok_or("a conditional step on an unknown condition")?;
                let to = name_of(self, 0)?;
                let skip = format!("{}$", self.out.iter().filter(|line| !matches!(line, Line::Loc(_))).count());
                self.push(format!("jr {opposite}, {skip}"));
                self.push(format!("{} {to}", op[..3].to_lowercase()));
                self.out.push(Line::Label(skip));
            }
            "INC16x2" | "INC16x3" | "DEC16x2" | "DEC16x3" => {
                let mnemonic = op[..3].to_lowercase();
                let to = name_of(self, 0)?;
                for _ in 0..op[6..].parse::<u32>().map_err(|_| format!("{op} is not a step"))? {
                    self.push(format!("{mnemonic} {to}"));
                }
            }
            "ADD16" => {
                let source = self.register(inst, 2)?;
                if !self.add_small_constant(source, rest) && !self.step_pair_through_hl(source, rest) {
                    self.push(format!("add hl, {}", name(source)));
                }
            }
            "ADC16" | "SBC16" => {
                let source = name_of(self, 2)?;
                self.push(format!("{} hl, {source}", op[..3].to_lowercase()));
            }
            // the words of a long, the carry in the flags: `add hl, rr` and `or
            // a, a; sbc hl, rr` start,
            // `adc hl, rr` and `sbc hl, rr` carry on (the destination and the
            // flags come first)
            "ADD16F" | "ADC16F" | "SBC16F" => {
                let source = name_of(self, 3)?;
                self.push(format!("{} hl, {source}", op[..3].to_lowercase()));
            }
            // a long doubled in the pairs of its words: the carry runs from the
            // low word's bytes into the high's;
            // `hl` doubles in one instruction
            "SHL32" => {
                for (word, first) in [(0, true), (1, false)] {
                    let pair = self.register(inst, word)?;
                    if pair == reg::HL {
                        self.push(if first { "add hl, hl" } else { "adc hl, hl" });
                    } else {
                        let (low, high) = lanes(pair)?;
                        self.push(format!("{} {}", if first { "sla" } else { "rl" }, name(low)));
                        self.push(format!("rl {}", name(high)));
                    }
                }
            }
            "SUB16F" => {
                let source = name_of(self, 3)?;
                self.push("or a, a");
                self.push(format!("sbc hl, {source}"));
            }
            "SUB16" => {
                let source = name_of(self, 2)?;
                self.push("or a, a");
                self.push(format!("sbc hl, {source}"));
            }
            "SHL8" | "SRL8" => {
                let (to, count) = (name_of(self, 0)?, shift_count(inst)?);
                let left = op == "SHL8";
                if !self.shift_byte(left, &to, &to, count, rest) {
                    for _ in 0..count {
                        self.push(plain_byte_shift(left, &to));
                    }
                }
            }
            // the sign of the accumulator: its bit 7 into the carry and
            // out again (`sra a` seven times is 14 B)
            "SRA8" if shift_count(inst)? == 7 && name_of(self, 0)? == "a" => {
                self.push("add a, a");
                self.push("sbc a, a");
            }
            // the same in another register, through `a` where nothing reads
            // it or the flags afterwards: 4 B against 14
            "SRA8" if shift_count(inst)? == 7 && self.dead_after(reg::A, rest) && self.flags_dead(rest) => {
                let to = name_of(self, 0)?;
                self.push(format!("ld a, {to}"));
                self.push("add a, a");
                self.push("sbc a, a");
                self.push(format!("ld {to}, a"));
            }
            "SRA8" => {
                let to = name_of(self, 0)?;
                for _ in 0..shift_count(inst)? {
                    self.push(format!("sra {to}"));
                }
            }
            "SHL16" | "SRL16" if shift_count(inst)? >= 8 => {
                // a whole byte moves across: the other byte is cleared, the
                // rest is a byte shift
                let count = shift_count(inst)?;
                let left = op == "SHL16";
                let (lo, hi) = lanes(self.register(inst, 0)?)?;
                let (kept, cleared) = if left { (name(lo), name(hi)) } else { (name(hi), name(lo)) };
                if count > 8 && self.shift_byte(left, kept, cleared, count - 8, rest) {
                    self.push(format!("ld {kept}, #0"));
                } else {
                    // `ld cleared, kept; ld kept, #0` stay adjacent:
                    // `forward_high_bytes` reads them
                    self.push(format!("ld {cleared}, {kept}"));
                    self.push(format!("ld {kept}, #0"));
                    for _ in 8..count {
                        self.push(plain_byte_shift(left, cleared));
                    }
                }
            }
            // `add hl, hl` is a doubling: 1 B / 11 T a bit against `sla l; rl
            // h`'s 4 B / 16 T
            // the low bit of the second word through the carry into the top of
            // the first: `a` is read, not kept
            "FSHR1" => {
                let (lo, hi) = lanes(self.register(inst, 0)?)?;
                let (from, _) = lanes(self.register(inst, 2)?)?;
                self.push(format!("ld a, {}", name(from)));
                self.push("rra");
                self.push(format!("rr {}", name(hi)));
                self.push(format!("rr {}", name(lo)));
            }
            "SHL16" if self.register(inst, 0)? == reg::HL => {
                for _ in 0..shift_count(inst)? {
                    self.push("add hl, hl");
                }
            }
            "SHL16" | "SRL16" | "SRA16" => {
                if op == "SHL16"
                    && let Some(copy) = self.shifted_in_hl_instead(self.register(inst, 0)?, shift_count(inst)?, rest)
                {
                    // the copy is what `hl` held before the doublings only
                    // where `hl` is read again; otherwise it follows them
                    let kept = if copy { vec![] } else { self.take_copy_of_hl(self.register(inst, 0)?) };
                    for _ in 0..shift_count(inst)? {
                        self.push("add hl, hl");
                    }
                    for line in kept {
                        self.push(line);
                    }
                    return Ok(());
                }
                if op == "SHL16"
                    && let Some(lines) =
                        word_double_through_hl(&name_of(self, 0)?, shift_count(inst)?, self.dead_after(reg::HL, rest))
                {
                    for line in lines {
                        self.push(line);
                    }
                    return Ok(());
                }
                let (lo, hi) = lanes(self.register(inst, 0)?)?;
                let (lo, hi) = (name(lo), name(hi));
                for _ in 0..shift_count(inst)? {
                    match op {
                        "SHL16" => {
                            self.push(format!("sla {lo}"));
                            self.push(format!("rl {hi}"));
                        }
                        _ => {
                            self.push(format!("{} {hi}", if op == "SRL16" { "srl" } else { "sra" }));
                            self.push(format!("rr {lo}"));
                        }
                    }
                }
            }
            "LD8ri" => {
                let (to, value) = (name_of(self, 0)?, self.immediate(inst, 1, 0xFF)?);
                // `xor a, a` is a byte and three clocks less, and sets the
                // flags
                if to == "a" && value == "#0" && self.flags_dead(rest) {
                    self.push("xor a, a");
                } else {
                    self.push(format!("ld {to}, {value}"));
                }
            }
            "LD16ri" => {
                let (to, value) = (name_of(self, 0)?, self.immediate(inst, 1, 0xFFFF)?);
                self.push(format!("ld {to}, {value}"));
            }
            "LD8rm" => {
                // a byte widened at once is loaded into the low half of the
                // pair: no byte register, no copy
                let widened = match (inst.operands.first(), rest.first()) {
                    (Some(Operand::Def(Reg::Virt(loaded))), Some(next))
                        if next.kind == Kind::Op("ZEXT8")
                            && next.operands.get(1) == Some(&Operand::Use(Reg::Virt(*loaded)))
                            && self.reads.get(loaded) == Some(&1) =>
                    {
                        Some(self.register(next, 0)?)
                    }
                    _ => None,
                };
                if let Some(pair) = widened {
                    let (lo, hi) = lanes(pair)?;
                    self.push(format!("ld {}, (hl)", name(lo)));
                    self.push(format!("ld {}, #0", name(hi)));
                    self.skip = 1;
                    return Ok(());
                }
                let to = name_of(self, 0)?;
                self.push(format!("ld {to}, (hl)"));
            }
            "LD8Arp" => {
                let p = self.register(inst, 1)?;
                self.push(format!("ld a, ({})", pointer(p)?));
            }
            "LD8prA" => {
                let p = self.register(inst, 1)?;
                self.push(format!("ld ({}), a", pointer(p)?));
            }
            "LD8mr" => {
                let from = name_of(self, 0)?;
                self.push(format!("ld (hl), {from}"));
            }
            "LD8mi" => {
                let value = self.immediate(inst, 0, 0xFF)?;
                self.push(format!("ld (hl), {value}"));
            }
            "LD16rm" => {
                let to = self.register(inst, 0)?;
                if to == reg::HL {
                    // the pointer is overwritten: the low byte waits in a,
                    // which the pseudo clobbers
                    self.push("ld a, (hl)");
                    self.push("inc hl");
                    self.push("ld h, (hl)");
                    self.push("ld l, a");
                } else {
                    let (lo, hi) = lanes(to)?;
                    self.push(format!("ld {}, (hl)", name(lo)));
                    self.push("inc hl");
                    self.push(format!("ld {}, (hl)", name(hi)));
                    self.restore_pointer(rest);
                }
            }
            "LD16mr" => {
                let from = self.register(inst, 0)?;
                if from == reg::HL {
                    return Err("LD16mr of hl through hl".to_owned());
                }
                let (lo, hi) = lanes(from)?;
                self.push(format!("ld (hl), {}", name(lo)));
                self.push("inc hl");
                self.push(format!("ld (hl), {}", name(hi)));
                self.restore_pointer(rest);
            }
            "LD16mi" => {
                let Some(Operand::Imm(value)) = inst.operands.first() else {
                    return Err("LD16mi without a constant".to_owned());
                };
                self.push(format!("ld (hl), #{}", value & 0xFF));
                self.push("inc hl");
                self.push(format!("ld (hl), #{}", (value >> 8) & 0xFF));
                self.restore_pointer(rest);
            }
            // the pointer comes back stepped past the word (`post_update`): the
            // data pair is BC or DE
            "LD16rm_pi" => {
                let (lo, hi) = lanes(self.register(inst, 0)?)?;
                self.push(format!("ld {}, (hl)", name(lo)));
                self.push("inc hl");
                self.push(format!("ld {}, (hl)", name(hi)));
                self.push("inc hl");
            }
            "LD16mr_pi" => {
                let (lo, hi) = lanes(self.register(inst, 1)?)?;
                self.push(format!("ld (hl), {}", name(lo)));
                self.push("inc hl");
                self.push(format!("ld (hl), {}", name(hi)));
                self.push("inc hl");
            }
            "LD8am" | "LD16rg" => {
                let (to, at) = (name_of(self, 0)?, self.address(inst, 1)?);
                self.push(format!("ld {to}, ({at})"));
            }
            "LD8ma" | "LD16gr" => {
                let (from, at) = (name_of(self, 0)?, self.address(inst, 1)?);
                self.push(format!("ld ({at}), {from}"));
            }
            "BIT7_8" => {
                let source = name_of(self, 1)?;
                self.push(format!("bit 7, {source}"));
            }
            "BIT8" => {
                let (source, bit) = (name_of(self, 1)?, self.immediate(inst, 2, 7)?);
                self.push(format!("bit {}, {source}", &bit[1..]));
            }
            "BIT7_16" => {
                let (_, hi) = lanes(self.register(inst, 1)?)?;
                self.push(format!("bit 7, {}", name(hi)));
            }
            "CP8r" => {
                let source = self.source(inst, 2)?;
                self.push(format!("cp a, {source}"));
            }
            "CP8i" => {
                let value = self.immediate(inst, 2, 0xFF)?;
                // `or a, a` is a byte and three clocks less. It differs from
                // `cp a, 0` in the parity/overflow and
                // half-carry flags, which no branch here reads.
                self.push(if value == "#0" { "or a, a".to_owned() } else { format!("cp a, {value}") });
            }
            "CP16" | "CP16i" | "CP16C" | "CP16Ci" | "CP16S" => self.compare16(inst, rest)?,
            // `ld` leaves the flags alone: the byte is 1, and 0 when the
            // condition fails
            "SETCC8" => {
                let to = name_of(self, 0)?;
                let Some(Operand::Imm(cond)) = inst.operands.get(1) else {
                    return Err("SETCC8 without a condition".to_owned());
                };
                let cond = ["nz", "z", "nc", "c"].get(*cond as usize).ok_or("SETCC8 with an unknown condition")?;
                let skip = format!("{}$", self.out.iter().filter(|line| !matches!(line, Line::Loc(_))).count());
                self.push(format!("ld {to}, #1"));
                self.push(format!("jr {cond}, {skip}"));
                // `dec` would change the zero flag a later reader of the same
                // compare wants
                self.push(if self.flags_dead(rest) { format!("dec {to}") } else { format!("ld {to}, #0") });
                self.out.push(Line::Label(skip));
            }
            // destination hl, source de, count bc: `ex de,hl` makes them
            // `ldir`'s. A count of zero is 65536 here; `LDIRG` skips it.
            "LDIR" => {
                self.push("ex de, hl");
                self.push("ldir");
            }
            // the byte stored at hl, then `ldir` copies it forward over the
            // next bc bytes (de is hl + 1): a fill of a constant count
            "LDFILLi" | "LDFILLr" => {
                let value = if op == "LDFILLi" {
                    self.immediate(inst, 1, 0xFF)?
                } else {
                    name(self.register(inst, 1)?).to_owned()
                };
                self.push(format!("ld (hl), {value}"));
                self.push("ld e, l");
                self.push("ld d, h");
                self.push("inc de");
                self.push("ldir");
            }
            // the same for any count in bc: zero stores nothing, one stores the
            // byte and skips the `ldir` (a count of zero there is 65536). The
            // value is parked in e across the tests, which clobber a
            "LDFILLGi" | "LDFILLGr" => {
                let skip = format!("{}$", self.out.iter().filter(|line| !matches!(line, Line::Loc(_))).count());
                let value = if op == "LDFILLGi" {
                    self.immediate(inst, 1, 0xFF)?
                } else {
                    self.push("ld e, a");
                    "e".to_owned()
                };
                for step in 0..2 {
                    self.push("ld a, b");
                    self.push("or a, c");
                    self.push(format!("jr z, {skip}"));
                    if step == 0 {
                        self.push(format!("ld (hl), {value}"));
                        self.push("dec bc");
                    }
                }
                self.push("ld e, l");
                self.push("ld d, h");
                self.push("inc de");
                self.push("ldir");
                self.out.push(Line::Label(skip));
            }
            // eight bytes at hl shifted in place a bit a trip, count in
            // bc: `inc b` and the jump to the test make a count of zero no trip
            // (the test is `dec b; jp nz`, which the relax pass makes `djnz`);
            // the bytes chain through the carry from the low one (left) or the
            // high one (right), hl kept across the trip
            "WSHIFT" => {
                let Some(Operand::Imm(kind)) = inst.operands.get(2) else {
                    return Err("a wide shift with no kind".to_owned());
                };
                let (first, step, next) = match kind {
                    0 => ("sla (hl)", "inc hl", "rl (hl)"),
                    1 => ("srl (hl)", "dec hl", "rr (hl)"),
                    _ => ("sra (hl)", "dec hl", "rr (hl)"),
                };
                let lines = |out: &[Line]| out.iter().filter(|line| !matches!(line, Line::Loc(_))).count();
                let start = lines(&self.out);
                // the names are the line counts at the labels: the loop's after
                // `inc b; jp`, the test's after the body
                let (again, test) = (format!("{}$", start + 3), format!("{}$", start + 21));
                self.push("ld b, c");
                self.push("inc b");
                self.push(format!("jp {test}"));
                self.out.push(Line::Label(again.clone()));
                self.push("push hl");
                self.push(first);
                for _ in 0..7 {
                    self.push(step);
                    self.push(next);
                }
                self.push("pop hl");
                if lines(&self.out) != start + 21 {
                    return Err("a wide shift body of another length".to_owned());
                }
                self.out.push(Line::Label(test));
                self.push("dec b");
                self.push(format!("jp nz, {again}"));
            }
            "LDIRG" => {
                let skip = format!("{}$", self.out.iter().filter(|line| !matches!(line, Line::Loc(_))).count());
                self.push("ld a, b");
                self.push("or a, c");
                self.push(format!("jr z, {skip}"));
                self.push("ex de, hl");
                self.push("ldir");
                self.out.push(Line::Label(skip));
            }
            "AND16i" | "OR16i" | "XOR16i" => {
                let mnemonic = op[..op.len() - 3].to_lowercase();
                let (to, a) = (self.register(inst, 0)?, self.register(inst, 1)?);
                let Some(Operand::Imm(mask)) = inst.operands.get(2) else {
                    return Err("a word logic op with no mask".to_owned());
                };
                let ((dl, dh), (al, ah)) = (lanes(to)?, lanes(a)?);
                for (d, x, byte) in [(dl, al, mask & 0xFF), (dh, ah, (mask >> 8) & 0xFF)] {
                    // a lane known to be 0: `and` is 0, `or`/`xor` the mask
                    // byte itself
                    if self.lane_is_zero(x) {
                        self.push(format!("ld {}, #{}", name(d), if mnemonic == "and" { 0 } else { byte }));
                        continue;
                    }
                    match (mnemonic.as_str(), byte) {
                        ("and", 0xFF) | ("or", 0) | ("xor", 0) => self.byte_move(d, x),
                        ("and", 0) => self.push(format!("ld {}, #0", name(d))),
                        ("or", 0xFF) => self.push(format!("ld {}, #255", name(d))),
                        _ => {
                            self.push(format!("ld a, {}", name(x)));
                            self.push(format!("{mnemonic} a, #{byte}"));
                            self.push(format!("ld {}, a", name(d)));
                        }
                    }
                }
            }
            "AND16" | "OR16" | "XOR16" => {
                let mnemonic = op[..op.len() - 2].to_lowercase();
                let to = self.register(inst, 0)?;
                let a = self.register(inst, 1)?;
                // the second word read from its frame cell, byte by byte
                let in_place = match inst.operands.get(2) {
                    Some(Operand::Frame(cell)) => {
                        let slots = self.frame_slots(*cell, 0, 2)?;
                        Some([slots[0].clone(), slots[1].clone()])
                    }
                    _ => None,
                };
                let b = if in_place.is_some() { a } else { self.register(inst, 2)? };
                let ((dl, dh), (al, ah), (bl, bh)) = (lanes(to)?, lanes(a)?, lanes(b)?);
                let cells = match (in_place, self.folded_word.take()) {
                    (Some(cells), _) => Some(cells),
                    (None, Some((one, cells))) if one == self.register(inst, 2)? => Some(cells),
                    _ => None,
                };
                for (lane, (d, x, y)) in [(dl, al, bl), (dh, ah, bh)].into_iter().enumerate() {
                    if let Some(cells) = &cells {
                        self.push(format!("ld a, {}", name(x)));
                        self.push(format!("{mnemonic} a, {}", cells[lane]));
                        self.push(format!("ld {}, a", name(d)));
                        continue;
                    }
                    // a lane known to be 0: `and` is 0, `or`/`xor` the other
                    // lane
                    let (zero_x, zero_y) = (self.lane_is_zero(x), self.lane_is_zero(y));
                    if mnemonic == "and" && (zero_x || zero_y) {
                        self.push(format!("ld {}, #0", name(d)));
                        continue;
                    }
                    if mnemonic != "and" && (zero_x || zero_y) {
                        self.byte_move(d, if zero_y { x } else { y });
                        continue;
                    }
                    self.push(format!("ld a, {}", name(x)));
                    self.push(format!("{mnemonic} a, {}", name(y)));
                    self.push(format!("ld {}, a", name(d)));
                }
            }
            // a word less a word between any pairs (`ldir::difference`)
            "SUB16A" => {
                let (dl, dh) = lanes(self.register(inst, 0)?)?;
                let (al, ah) = lanes(self.register(inst, 1)?)?;
                let (bl, bh) = lanes(self.register(inst, 2)?)?;
                for (mnemonic, to, one, other) in [("sub", dl, al, bl), ("sbc", dh, ah, bh)] {
                    self.push(format!("ld a, {}", name(one)));
                    self.push(format!("{mnemonic} a, {}", name(other)));
                    self.push(format!("ld {}, a", name(to)));
                }
            }
            // the block's operands past the table's index are its entries, the
            // successors
            "JPHL" => {
                let Some(&Operand::Imm(index)) = inst.operands.get(1) else {
                    return Err("a jump through a table with no index".to_owned());
                };
                if !self.tables.iter().any(|(one, _)| *one == index) {
                    let entries = inst
                        .operands[2..]
                        .iter()
                        .filter_map(
                            |operand| match operand {
                                Operand::Block(block) => Some(*block),
                                _ => None,
                            },
                        );
                    self.tables.push((index, entries.collect()));
                }
                self.push("jp (hl)");
            }
            "JP" | "JPNZ" | "JPZ" | "JPNC" | "JPC" => {
                let Some(Operand::Block(target)) = inst.operands.first() else {
                    return Err(format!("{op} without a target"));
                };
                // a branch to a bare `ret` is a `ret` (a byte, not three)
                if self.returns_bare.contains(target) && !self.frame.active {
                    if op == "JP" {
                        self.push("ret");
                    } else {
                        self.push(format!("ret {}", op[2..].to_lowercase()));
                    }
                    return Ok(());
                }
                if op == "JP" && Some(*target) == next {
                    return Ok(());
                }
                let target = label(self.number, *target);
                match op {
                    "JP" => self.push(format!("jp {target}")),
                    _ => self.push(format!("jp {}, {target}", op[2..].to_lowercase())),
                }
            }
            // The carry is set for a pair at most zero: `scf` stands for the
            // zero (which `or` left clear), the sign is the carry of doubling
            // the high byte. 7 B where the biased subtract is 13.
            "TSTP16" => {
                let (low, high) = lanes(self.register(inst, 1)?)?;
                let (low, high) = (name(low), name(high));
                let skip = format!("{}$", self.out.iter().filter(|line| !matches!(line, Line::Loc(_))).count());
                self.push(format!("ld a, {high}"));
                self.push(format!("or a, {low}"));
                self.push("scf");
                self.push(format!("jr z, {skip}"));
                self.push(format!("ld a, {high}"));
                self.push("add a, a");
                self.out.push(Line::Label(skip));
            }
            "CALL" => {
                let Some(Operand::Symbol(symbol, _)) = inst.operands.first() else {
                    return Err("a CALL that names no symbol".to_owned());
                };
                self.push(format!("call {symbol}"));
            }
            "CALLiy" => self.push("call __call_iy"),
            "TAILCALL" => {
                let Some(Operand::Symbol(symbol, _)) = inst.operands.first() else {
                    return Err("a tail call that names no symbol".to_owned());
                };
                if self.frame.active {
                    self.push("ld sp, ix");
                    self.push("pop ix");
                }
                self.push(format!("jp {symbol}"));
            }
            // The area is `push bc`s, which change nothing; a store into it is
            // addressed from IX, so the frame is set up. The cleanup pops the
            // words into a register nothing reads afterwards: the allocator
            // may reload a value into bc between the call and the cleanup (a
            // loop counter, lost to the pops), and a result lives in hl or de.
            "ADJCALLSTACKDOWN" | "ADJCALLSTACKUP" => {
                let Some(Operand::Imm(bytes)) = inst.operands.first() else { return Ok(()) };
                if *bytes == 0 {
                    return Ok(());
                }
                let pushes = (*bytes + 1) / 2;
                let down = op == "ADJCALLSTACKDOWN";
                // The return restores SP from IX: the release before it is
                // dead.
                if !down && self.frame.active && rest.first().is_some_and(|next| next.kind == Kind::Op("RET")) {
                    self.call_bytes = 0;
                    return Ok(());
                }
                // A large area moves SP by a sum: `ld hl, #n; add hl, sp; ld
                // sp, hl` (5 B / 27 T) once the pops are longer
                // and slower, or the same through IY (8 B / 39
                // T) where `hl` holds a result. Both change the
                // flags; the pushes and pops change nothing.
                let sum = if !self.flags_dead(rest) {
                    None
                } else if !down && pushes >= 5 && self.pair_unused_after(reg::HL, rest) {
                    Some("hl")
                } else if pushes >= 8 && !self.iy_is_live() {
                    Some("iy")
                } else {
                    None
                };
                if let Some(pair) = sum {
                    let amount = if down { -*bytes } else { *bytes };
                    self.push(format!("ld {pair}, #{amount}"));
                    self.push(format!("add {pair}, sp"));
                    self.push(format!("ld sp, {pair}"));
                    self.call_bytes = if down { 2 * pushes } else { 0 };
                    return Ok(());
                }
                if down {
                    for _ in 0..pushes {
                        self.push("push bc");
                    }
                } else {
                    self.drop_words(pushes, None, rest);
                }
                self.call_bytes = if down { 2 * pushes } else { 0 };
            }
            "PUSHARG" => {
                let pair = self.register(inst, 0)?;
                self.push(format!("push {}", name(pair)));
                self.call_bytes += 2;
            }
            "STSP8" | "STSP16" => {
                let Some(Operand::Imm(offset)) = inst.operands.get(1) else {
                    return Err("a stack store without an offset".to_owned());
                };
                // The area is addressed from IX when its bytes are within the
                // displacement; a frame past that sets IY to the area's
                // first byte (`ld iy, #n; add iy, sp`), when nothing holds IY.
                let width = if op == "STSP8" { 1 } else { 2 };
                let from_ix: Option<Vec<i64>> = self.frame.sp_below_ix().map(|below| {
                    (0..width).map(|extra| offset + extra - below - self.call_bytes - self.spill_bytes).collect()
                });
                let near = from_ix.filter(|places| places.iter().all(|at| (-128..=127).contains(at)));
                let places: Vec<String> = if let Some(near) = near {
                    near.iter().map(|at| format!("{at}(ix)")).collect()
                } else if self.iy_is_live() {
                    return Err(format!("a stack argument {offset} from sp is out of reach of ix and iy is live"));
                } else {
                    self.point_iy(StackBase::Sp, *offset);
                    (0..width).map(|byte| format!("{byte}(iy)")).collect()
                };
                if op == "STSP8" {
                    let value = name_of(self, 0)?;
                    self.push(format!("ld {}, {value}", places[0]));
                } else {
                    let (lo, hi) = lanes(self.register(inst, 0)?)?;
                    self.push(format!("ld {}, {}", places[0], name(lo)));
                    self.push(format!("ld {}, {}", places[1], name(hi)));
                }
            }
            "LEAFI" => {
                let offset = self
                    .frame
                    .offsets
                    .get(&self.frame_index(inst, 1)?)
                    .copied()
                    .ok_or("a frame object with no place")?;
                match self.frame_place(offset) {
                    (StackBase::Sp, offset) => {
                        self.push(format!("ld hl, #{offset}"));
                        self.push("add hl, sp");
                    }
                    (StackBase::Ix, offset) => {
                        self.push("push ix");
                        self.push("pop hl");
                        self.add_to("hl", offset, rest);
                    }
                }
            }
            "SPREAD" => {
                self.push("ld hl, #0");
                self.push("add hl, sp");
            }
            "SPWRITE" => self.push("ld sp, hl"),
            "LD8rf" | "LD16rf" | "LD8fr" | "LD16fr" | "LD8fi" | "LD16fi" => {
                // register first for a load, the stored value first for a
                // store; the frame object and its offset last
                let load = op.ends_with("rf");
                let at = 1;
                let index = self.frame_index(inst, at)?;
                let extra = match inst.operands.get(at + 1) {
                    Some(Operand::Imm(extra)) => *extra,
                    other => return Err(format!("a frame offset that is {other:?}")),
                };
                if op == "LD16fi" {
                    let Some(Operand::Imm(value)) = inst.operands.first() else {
                        return Err("LD16fi without a constant".to_owned());
                    };
                    for (byte, slot) in
                        [value & 0xFF, (value >> 8) & 0xFF].into_iter().zip(self.frame_slots(index, extra, 2)?)
                    {
                        self.push(format!("ld {slot}, #{byte}"));
                    }
                } else if op == "LD8fi" {
                    let value = self.immediate(inst, 0, 0xFF)?;
                    let slot = self.frame_slots(index, extra, 1)?.remove(0);
                    self.push(format!("ld {slot}, {value}"));
                } else if op.starts_with("LD8") {
                    let register = name_of(self, 0)?;
                    let slot = self.frame_slots(index, extra, 1)?.remove(0);
                    self.push(if load { format!("ld {register}, {slot}") } else { format!("ld {slot}, {register}") });
                } else {
                    let (lo, hi) = lanes(self.register(inst, 0)?)?;
                    let slots = self.frame_slots(index, extra, 2)?;
                    for (byte, slot) in [lo, hi].into_iter().zip(slots) {
                        self.push(if load {
                            format!("ld {}, {slot}", name(byte))
                        } else {
                            format!("ld {slot}, {}", name(byte))
                        });
                    }
                }
            }
            "PUSHP" | "POPP" | "PEEKP" => {
                if self.call_bytes != 0 {
                    return Err("a pushed spill inside the stack arguments of a call".to_owned());
                }
                let register = self.register(inst, 0)?;
                let pair = [reg::BC, reg::DE, reg::HL]
                    .into_iter()
                    .find(|pair| REGISTER_INFO.root(register) == *pair)
                    .ok_or("a push of something that is no pair")?;
                if op == "PEEKP" {
                    // the slot on top stays: it is read again
                    self.push(format!("pop {}", name(pair)));
                    self.push(format!("push {}", name(pair)));
                    return Ok(());
                }
                self.push(format!("{} {}", if op == "PUSHP" { "push" } else { "pop" }, name(pair)));
                self.spill_bytes += if op == "PUSHP" { 2 } else { -2 };
            }
            "SPILL8" | "RELOAD8" => {
                let (index, register) =
                    if op == "SPILL8" { (self.frame_index(inst, 0)?, 1) } else { (self.frame_index(inst, 1)?, 0) };
                let register = name_of(self, register)?;
                if op == "RELOAD8" && self.updated_in_place(inst, rest)? {
                    return Ok(());
                }
                // a reload no instruction reads (the successor loads it again)
                if op == "RELOAD8" && self.byte_unused_after(self.register(inst, 0)?, rest) {
                    return Ok(());
                }
                let slot = self.frame_slots(index, 0, 1)?.remove(0);
                if op == "RELOAD8" && self.held_since_stored(&[(slot.clone(), register.to_owned())]) {
                    return Ok(());
                }
                if op == "SPILL8" && just_reloaded(&self.out, &[(slot.clone(), register.to_owned())]) {
                    return Ok(());
                }
                if op == "RELOAD8" && self.reload_is_operand(inst, rest) {
                    self.folded = Some((self.register(inst, 0)?, slot));
                    return Ok(());
                }
                self.push(if op == "SPILL8" {
                    format!("ld {slot}, {register}")
                } else {
                    format!("ld {register}, {slot}")
                });
            }
            "SPILL8L" => {
                let index = self.frame_index(inst, 0)?;
                let register = name_of(self, 1)?;
                let Some(Operand::Imm(offset)) = inst.operands.get(2) else {
                    return Err("a lane spill with no offset".to_owned());
                };
                let slot = self.frame_slots(index, *offset, 1)?.remove(0);
                self.push(format!("ld {slot}, {register}"));
            }
            "RELOAD8L" => {
                let index = self.frame_index(inst, 1)?;
                let register = name_of(self, 0)?;
                let Some(Operand::Imm(offset)) = inst.operands.get(2) else {
                    return Err("a lane reload with no offset".to_owned());
                };
                let slot = self.frame_slots(index, *offset, 1)?.remove(0);
                self.push(format!("ld {register}, {slot}"));
            }
            "SPILL16" | "RELOAD16" => {
                let (index, register) =
                    if op == "SPILL16" { (self.frame_index(inst, 0)?, 1) } else { (self.frame_index(inst, 1)?, 0) };
                let (lo, hi) = lanes(self.register(inst, register)?)?;
                if op == "RELOAD16" && self.stepped_word_in_place(inst, rest)? {
                    return Ok(());
                }
                if op == "RELOAD16" && self.pair_unused_after(self.register(inst, register)?, rest) {
                    return Ok(());
                }
                if op == "RELOAD16" && self.is_at_sp(index) {
                    // the slot at SP: `pop` then `push` is 2 B where two loads
                    // are 6
                    let pair = name(self.register(inst, register)?);
                    self.push(format!("pop {pair}"));
                    self.push(format!("push {pair}"));
                    return Ok(());
                }
                let slots = self.frame_slots(index, 0, 2)?;
                if op == "RELOAD16" {
                    let stores: Vec<(String, String)> =
                        slots.iter().zip([lo, hi]).map(|(slot, byte)| (slot.clone(), name(byte).to_owned())).collect();
                    if self.held_since_stored(&stores) {
                        return Ok(());
                    }
                } else {
                    let loaded: Vec<(String, String)> =
                        slots.iter().zip([lo, hi]).map(|(slot, byte)| (slot.clone(), name(byte).to_owned())).collect();
                    if just_reloaded(&self.out, &loaded) {
                        return Ok(());
                    }
                    if self.is_at_sp(index) {
                        // the new word takes the place of the one there: 1 to
                        // 3 B where two stores are 6
                        let pair = self.register(inst, register)?;
                        if pair == reg::HL && self.pair_unused_after(pair, rest) {
                            self.push("ex (sp), hl");
                        } else {
                            self.drop_words(1, Some(pair), rest);
                            self.push(format!("push {}", name(pair)));
                        }
                        return Ok(());
                    }
                }
                if op == "RELOAD16"
                    && self.reload_is_operand(inst, rest)
                    && slots.iter().all(|slot| slot.ends_with("(ix)"))
                {
                    self.folded_word = Some((self.register(inst, 0)?, [slots[0].clone(), slots[1].clone()]));
                    return Ok(());
                }
                // a pair read in one byte only: that byte alone is loaded
                // (`InlineSpiller::foldMemoryOperand` loads the used
                // sub-register of a reload)
                if op == "RELOAD16" {
                    let pair = self.register(inst, register)?;
                    let unused = |byte| self.lane_unused_after(pair, byte, rest);
                    let lone = match (unused(lo), unused(hi)) {
                        (false, true) => Some(0),
                        (true, false) => Some(1),
                        _ => None,
                    };
                    if let Some(lane) = lone {
                        let (byte, slot) = ([lo, hi][lane], slots[lane].clone());
                        self.push(format!("ld {}, {slot}", name(byte)));
                        return Ok(());
                    }
                }
                for (byte, slot) in [lo, hi].into_iter().zip(slots) {
                    self.push(if op == "SPILL16" {
                        format!("ld {slot}, {}", name(byte))
                    } else {
                        format!("ld {}, {slot}", name(byte))
                    });
                }
            }
            "RETNZ" | "RETZ" | "RETNC" | "RETC" => {
                if self.frame.active {
                    return Err("a conditional return in a function with a frame".to_owned());
                }
                let live = self
                    .liveness
                    .live_before::<Z80Registers>(self.function, self.assignment, &REGISTER_INFO, self.at.0, self.at.1);
                let bits: String =
                    BYTES.map(|byte| if live.is_live(&REGISTER_INFO, byte) { '1' } else { '0' }).iter().collect();
                self.push(format!("{RET_LIVE}{bits}"));
                self.push(format!("ret {}", op[3..].to_lowercase()));
            }
            "UNREACHABLE" => {}
            // an empty inline-asm block: no bytes
            "MEMBARRIER" => {}
            "RET" => {
                let live = self
                    .liveness
                    .live_before::<Z80Registers>(self.function, self.assignment, &REGISTER_INFO, self.at.0, self.at.1);
                let bits: String =
                    BYTES.map(|byte| if live.is_live(&REGISTER_INFO, byte) { '1' } else { '0' }).iter().collect();
                if self.frame.active {
                    self.push("ld sp, ix");
                    self.push("pop ix");
                }
                self.push(format!("{RET_LIVE}{bits}"));
                self.push("ret");
            }
            other => return Err(format!("{other} is not expanded yet")),
        }
        Ok(())
    }

    /// `ld rr, #k` then `add hl, rr` with k in 2..=3 or -3..=-2, `rr` and the
    /// carry dead after: `inc hl` / `dec hl` k times, 2-3 B against 4 B. It is
    /// done here, not in selection, where a pointer that stays live needs a
    /// copy and the allocation gets worse.
    fn add_small_constant(
        &mut self,
        source: RegId,
        rest: &[Inst],
    ) -> bool {
        if PRICING.with(|one| one.get()) {
            return false;
        }
        let Some(Line::Inst(last)) = self.out.last() else { return false };
        let Some(value) = last
            .strip_prefix("ld ")
            .and_then(|text| text.strip_prefix(name(source)))
            .and_then(|text| text.strip_prefix(", #"))
            .and_then(|text| text.parse::<i32>().ok())
        else {
            return false;
        };
        let value = if value >= 0x8000 { value - 0x1_0000 } else { value };
        if !(2..=3).contains(&value.abs()) || !is_pair(source) || source == reg::HL {
            return false;
        }
        if !self.flags_dead(rest) || !self.pair_dead_after(source, rest) {
            return false;
        }
        self.out.pop();
        for _ in 0..value.abs() {
            self.push(if value > 0 { "inc hl" } else { "dec hl" });
        }
        true
    }

    /// `ld hl, #k; add hl, rr; ex de, hl` (the sum copied back into `rr`, `hl`
    /// dead after, the carry too) with k in 1..=3 or -3..=-1: `inc rr` / `dec
    /// rr` k times, 1-3 B against 5. A pointer kept in `de` or `bc` was
    /// stepped through `hl`.
    fn step_pair_through_hl(
        &mut self,
        source: RegId,
        rest: &[Inst],
    ) -> bool {
        if PRICING.with(|one| one.get()) {
            return false;
        }
        let Some(Line::Inst(last)) = self.out.last() else { return false };
        let Some(value) = last.strip_prefix("ld hl, #").and_then(|text| text.parse::<i32>().ok()) else {
            return false;
        };
        let value = if value >= 0x8000 { value - 0x1_0000 } else { value };
        if !(1..=3).contains(&value.abs()) || source == reg::HL || !is_pair(source) {
            return false;
        }
        let Some(copy) = rest.first().filter(|inst| inst.kind == Kind::Copy) else { return false };
        let [Operand::Def(to), Operand::Use(from)] = copy.operands[..] else { return false };
        if self.physical(to) != source || self.physical(from) != reg::HL || !self.flags_dead(rest) {
            return false;
        }
        self.at.1 += 1;
        let hl_dead = self.pair_dead_after(reg::HL, &rest[1..]);
        self.at.1 -= 1;
        if !hl_dead {
            return false;
        }
        self.out.pop();
        for _ in 0..value.abs() {
            self.push(format!("{} {}", if value > 0 { "inc" } else { "dec" }, name(source)));
        }
        self.skip = 1;
        true
    }

    /// Whether the word slot `index` is the one SP points at.
    fn is_at_sp(
        &self,
        index: i32,
    ) -> bool {
        let at = self.frame.sp_below_ix().map(|below| -below);
        self.call_bytes == 0 && self.spill_bytes == 0 && at.is_some() && self.frame.offsets.get(&index) == at.as_ref()
    }

    /// Drops `count` words off the stack, into a pair other than `kept` that
    /// nothing reads after or, without one, by `inc sp`, which needs no
    /// register and leaves the flags.
    fn drop_words(
        &mut self,
        count: i64,
        kept: Option<RegId>,
        rest: &[Inst],
    ) {
        let free = [reg::BC, reg::DE, reg::HL]
            .into_iter()
            .find(|&pair| Some(pair) != kept && self.pair_unused_after(pair, rest))
            .map(name);
        let free = free.or_else(|| (self.dead_after(reg::A, rest) && self.flags_dead(rest)).then_some("af"));
        for _ in 0..count {
            match free {
                Some(pair) => self.push(format!("pop {pair}")),
                None => {
                    self.push("inc sp");
                    self.push("inc sp");
                }
            }
        }
    }

    /// [`held_since_stored`] over what is printed so far.
    fn held_since_stored(
        &self,
        stores: &[(String, String)],
    ) -> bool {
        held_since_stored(&self.out, stores)
    }

    /// The two lines just emitted copy `hl` into `pair`.
    fn copies_hl_into(
        &self,
        pair: RegId,
    ) -> bool {
        let Ok((lo, hi)) = lanes(pair) else { return false };
        let mut tail = self.out.iter().rev().filter(|line| !matches!(line, Line::Loc(_)));
        matches!(
            (tail.next(), tail.next()),
            (Some(Line::Inst(high)), Some(Line::Inst(low)))
                if *high == format!("ld {}, h", name(hi)) && *low == format!("ld {}, l", name(lo))
        )
    }

    /// Takes back the two lines of [`Self::copies_hl_into`].
    fn take_copy_of_hl(
        &mut self,
        pair: RegId,
    ) -> Vec<String> {
        let (lo, hi) = lanes(pair).expect("a pair");
        for _ in 0..2 {
            while matches!(self.out.last(), Some(Line::Loc(_))) {
                self.out.pop();
            }
            self.out.pop();
        }
        vec![format!("ld {}, l", name(lo)), format!("ld {}, h", name(hi))]
    }

    /// `pair` was just copied from `hl` and is shifted left by `bits`: the
    /// doublings are `add hl, hl` (1 B a bit against `sla`/`rl`'s 4) in `hl`
    /// when `hl` is dead after (the copy follows them), or when the shifted
    /// copy is added to `hl` next and dead then (`(hl << n) + hl` is the same
    /// sum either way, the copy stays above). Some(true): the copy stays.
    fn shifted_in_hl_instead(
        &self,
        pair: RegId,
        bits: i64,
        rest: &[Inst],
    ) -> Option<bool> {
        if pair == reg::HL || bits < 1 || !self.copies_hl_into(pair) {
            return None;
        }
        let added_next = rest.first().is_some_and(|next| {
            next.kind == Kind::Op("ADD16")
                && matches!(
                    next.operands.get(2),
                    Some(Operand::Use(r)) if self.physical(*r) == pair
                )
        }) && bits >= 2
            && self.pair_dead_after(pair, &rest[1..]);
        if added_next { Some(true) } else { self.dead_after(reg::HL, rest).then_some(false) }
    }

    /// The `dec hl` that puts a pointer back after a word through it, unless
    /// nothing reads `hl` after.
    fn restore_pointer(
        &mut self,
        rest: &[Inst],
    ) {
        if !self.pair_dead_after(reg::HL, rest) {
            self.push("dec hl");
        }
    }

    /// [`Self::dead_after`] for both bytes of `pair`, and the pair itself.
    fn pair_dead_after(
        &self,
        pair: RegId,
        rest: &[Inst],
    ) -> bool {
        let Ok((lo, hi)) = lanes(pair) else { return false };
        for inst in rest {
            let named = |r: &Reg| {
                let r = self.physical(*r);
                r == pair || r == lo || r == hi
            };
            if self.reads_any_of(inst, pair) {
                return false;
            }
            // a def of the whole pair ends it; one lane alone does not
            if inst.operands.iter().any(|o| matches!(o, Operand::Def(r) if self.physical(*r) == pair)) {
                return true;
            }
            if inst.operands.iter().any(|o| matches!(o, Operand::Def(r) if named(r))) {
                return false;
            }
        }
        if matches!(rest.last().map(|inst| inst.kind), Some(Kind::Op("RET"))) {
            return true;
        }
        // the block ends with the pair unmentioned: what the blocks it goes on
        // to read of it (the loop head of digits defines `de` first thing)
        let after = self
            .liveness
            .live_before::<Z80Registers>(self.function, self.assignment, &REGISTER_INFO, self.at.0, self.at.1 + 1);
        ![pair, lo, hi].into_iter().any(|one| after.is_live(&REGISTER_INFO, one))
    }

    /// [`Self::pair_dead_after`], or no byte of the pair live after this
    /// instruction by the allocator's liveness (the scan stops at a byte
    /// defined alone, e.g. a reload of `b` through `pop bc`).
    fn pair_unused_after(
        &self,
        pair: RegId,
        rest: &[Inst],
    ) -> bool {
        if self.pair_dead_after(pair, rest) {
            return true;
        }
        let Ok((lo, hi)) = lanes(pair) else { return false };
        let after = self
            .liveness
            .live_before::<Z80Registers>(self.function, self.assignment, &REGISTER_INFO, self.at.0, self.at.1 + 1);
        ![pair, lo, hi].into_iter().any(|one| after.is_live(&REGISTER_INFO, one))
    }

    /// Nothing reads `byte` of `pair` after this instruction before it is
    /// written: the first mention of the byte or the pair is a write, or
    /// the block ends with the allocator's liveness showing neither live.
    /// `LO` and `HI` read the one byte of the pair they name.
    fn lane_unused_after(
        &self,
        pair: RegId,
        byte: RegId,
        rest: &[Inst],
    ) -> bool {
        let is_low = lanes(pair).is_ok_and(|(lo, _)| lo == byte);
        for inst in rest {
            let reads = inst
                .operands
                .iter()
                .any(
                    |operand| match operand {
                        Operand::Use(r) => {
                            let r = self.physical(*r);
                            r == byte
                                || (r == pair
                                    && match inst.kind {
                                        Kind::Op("LO") => is_low,
                                        Kind::Op("HI") => !is_low,
                                        _ => true,
                                    })
                        }
                        _ => false,
                    },
                );
            if reads {
                return false;
            }
            let writes = inst
                .operands
                .iter()
                .any(
                    |operand| matches!(
                        operand,
                        Operand::Def(r) if [pair, byte].contains(&self.physical(*r))
                    ),
                );
            if writes {
                return true;
            }
        }
        if matches!(rest.last().map(|inst| inst.kind), Some(Kind::Op("RET"))) {
            return true;
        }
        let after = self
            .liveness
            .live_before::<Z80Registers>(self.function, self.assignment, &REGISTER_INFO, self.at.0, self.at.1 + 1);
        ![pair, byte].into_iter().any(|one| after.is_live(&REGISTER_INFO, one))
    }

    /// [`Self::dead_after`], or the byte not live after this instruction by
    /// the allocator's liveness.
    fn byte_unused_after(
        &self,
        register: RegId,
        rest: &[Inst],
    ) -> bool {
        self.byte_unused_after_taking(register, rest, 0)
    }

    /// [`Self::byte_unused_after`] past the `taken` instructions after this
    /// one, which an expansion consumes with it; `rest` starts after them.
    fn byte_unused_after_taking(
        &self,
        register: RegId,
        rest: &[Inst],
        taken: usize,
    ) -> bool {
        if self.dead_after(register, rest) {
            return true;
        }
        let after = self
            .liveness
            .live_before::<Z80Registers>(
                self.function,
                self.assignment,
                &REGISTER_INFO,
                self.at.0,
                self.at.1 + 1 + taken,
            );
        !after.is_live(&REGISTER_INFO, register)
    }

    /// Whether `inst` reads `register`, a byte of it or a pair holding it.
    fn reads_any_of(
        &self,
        inst: &Inst,
        register: RegId,
    ) -> bool {
        inst.operands
            .iter()
            .any(
                |o| matches!(
                    o,
                    Operand::Use(r) if Z80Registers::overlaps(self.physical(*r), register)
                ),
            )
    }

    /// Whether `register` holds nothing a later instruction of the block
    /// reads, whole or in part: the first mention after this point defines it
    /// without reading it. A block that ends with `ret` before any mention
    /// is dead too (what the function returns is a `ret` operand); any
    /// other end is not known.
    fn dead_after(
        &self,
        register: RegId,
        rest: &[Inst],
    ) -> bool {
        for inst in rest {
            if self.reads_any_of(inst, register) {
                return false;
            }
            if inst.operands.iter().any(|o| matches!(o, Operand::Def(r) if self.physical(*r) == register)) {
                return true;
            }
        }
        matches!(rest.last().map(|inst| inst.kind), Some(Kind::Op("RET")))
    }

    /// `CP16 a, b`: the flags of `a - b` through `a`, which the pseudo
    /// clobbers. What follows says which flag is read: `sub` and `sbc` give
    /// the carry of the word; zero needs both bytes, so the second compare
    /// is skipped when the first differs.
    fn compare16(
        &mut self,
        inst: &Inst,
        rest: &[Inst],
    ) -> Result<(), String> {
        let (al, ah) = lanes(self.register(inst, 1)?)?;
        // the other word: a pair, or two immediate bytes
        let (bl, bh) = match inst.operands.get(2) {
            Some(Operand::Imm(value)) => (format!("#{}", value & 0xFF), format!("#{}", (value >> 8) & 0xFF)),
            Some(Operand::Use(_)) => {
                let (lo, hi) = lanes(self.register(inst, 2)?)?;
                (name(lo).to_owned(), name(hi).to_owned())
            }
            other => return Err(format!("CP16 against {other:?}")),
        };
        // every reader of the compare's flags, up to the next instruction that
        // sets them: a carry chain reads the carry (`ult`) and the zero flag
        // (`eq`) of the one compare
        let (mut carry, mut zero, mut other) = (false, false, None);
        for one in &self.flag_readers(rest) {
            {
                // a conditional step names its condition after the word
                let condition = if matches!(one.kind, Kind::Op("INC16c" | "DEC16c")) { 2 } else { 1 };
                match (one.kind, one.operands.get(condition)) {
                    (Kind::Op("SETCC8" | "INC16c" | "DEC16c"), Some(Operand::Imm(2 | 3)))
                    | (Kind::Op("JPC" | "JPNC" | "RETC" | "RETNC" | "CP16C" | "CP16Ci"), _) => carry = true,
                    (Kind::Op("SETCC8" | "INC16c" | "DEC16c"), Some(Operand::Imm(0 | 1)))
                    | (Kind::Op("JPZ" | "JPNZ" | "RETZ" | "RETNZ"), _) => zero = true,
                    (Kind::Op(name), _) => other = Some(name),
                    (Kind::Copy, _) => {}
                }
            }
        }
        if other.is_some() {
            return Err(format!("CP16 read by {other:?}"));
        }
        // no reader: a wide compare whose later word compare decides on its own
        if !(carry || zero) {
            return Ok(());
        }
        // the next word of a long: the borrow of the one before comes in
        if matches!(inst.kind, Kind::Op("CP16C" | "CP16Ci")) {
            if zero {
                return Err("CP16C read for zero".into());
            }
            self.push(format!("ld a, {}", name(al)));
            self.push(format!("sbc a, {bl}"));
            self.push(format!("ld a, {}", name(ah)));
            self.push(format!("sbc a, {bh}"));
            // signed: the sign, corrected where the subtract overflowed, into
            // the carry
            if matches!(inst.operands.get(4), Some(Operand::Imm(1))) {
                let fixed = format!("{}$", self.out.iter().filter(|line| !matches!(line, Line::Loc(_))).count() + 1);
                self.push(format!("jp po, {fixed}"));
                self.push("xor a, #128");
                self.out.push(Line::Label(fixed));
                self.push("rlca");
            }
            return Ok(());
        }
        // a signed order of two words: the sign of the difference, corrected
        // where the subtract overflowed, into the carry
        if matches!(inst.kind, Kind::Op("CP16S")) {
            if zero {
                return Err("CP16S read for zero".into());
            }
            self.push(format!("ld a, {}", name(al)));
            self.push(format!("sub a, {bl}"));
            self.push(format!("ld a, {}", name(ah)));
            self.push(format!("sbc a, {bh}"));
            let fixed = format!("{}$", self.out.iter().filter(|line| !matches!(line, Line::Loc(_))).count() + 1);
            self.push(format!("jp po, {fixed}"));
            self.push("xor a, #128");
            self.out.push(Line::Label(fixed));
            self.push("rlca");
            return Ok(());
        }
        let skip = format!("{}$", self.out.iter().filter(|line| !matches!(line, Line::Loc(_))).count());
        match (carry, zero) {
            // both flags of the word: the high bytes decide unless they are
            // equal, then the low bytes do (a borrow chain gives only the
            // carry)
            (true, true) => {
                self.push(format!("ld a, {}", name(ah)));
                self.push(format!("cp a, {bh}"));
                self.push(format!("jr nz, {skip}"));
                self.push(format!("ld a, {}", name(al)));
                self.push(format!("cp a, {bl}"));
                self.out.push(Line::Label(skip));
            }
            (true, false) => {
                // a low byte of zero subtracts nothing and clears the carry:
                // the high bytes alone decide
                if bl != "#0" {
                    self.push(format!("ld a, {}", name(al)));
                    self.push(format!("sub a, {bl}"));
                    self.push(format!("ld a, {}", name(ah)));
                    self.push(format!("sbc a, {bh}"));
                } else {
                    self.push(format!("ld a, {}", name(ah)));
                    self.push(format!("sub a, {bh}"));
                }
            }
            // a word against zero: its two bytes or-ed, which is zero only when
            // both are
            (false, true) if bl == "#0" && bh == "#0" => {
                self.push(format!("ld a, {}", name(ah)));
                self.push(format!("or a, {}", name(al)));
            }
            // a constant with a zero byte: the other byte subtracted and the
            // zero byte's partner or-ed in, `(lo ^ c) | hi` is zero only for
            // equality (no scratch register for two nonzero bytes)
            (false, true) if bh == "#0" && bl.starts_with('#') => {
                self.push(format!("ld a, {}", name(al)));
                self.push_zero_test_against(&bl);
                self.push(format!("or a, {}", name(ah)));
            }
            (false, true) if bl == "#0" && bh.starts_with('#') => {
                self.push(format!("ld a, {}", name(ah)));
                self.push_zero_test_against(&bh);
                self.push(format!("or a, {}", name(al)));
            }
            // two pairs, one of them `hl`: `sbc hl, rr` sets zero for the whole
            // word (`add hl, rr` leaves it alone and puts `hl` back)
            (false, true)
                if al == reg::L
                    && matches!(inst.operands.get(2), Some(Operand::Use(_)))
                    && self.register(inst, 2)? != reg::HL =>
            {
                let other = name(self.register(inst, 2)?);
                self.push("or a, a");
                self.push(format!("sbc hl, {other}"));
                if !self.pair_dead_after(reg::HL, rest) {
                    self.push(format!("add hl, {other}"));
                }
            }
            (false, true) => {
                self.push(format!("ld a, {}", name(al)));
                self.push_zero_test_against(&bl);
                self.push(format!("jr nz, {skip}"));
                self.push(format!("ld a, {}", name(ah)));
                self.push_zero_test_against(&bh);
                self.out.push(Line::Label(skip));
            }
            (false, false) => unreachable!("a reader was found"),
        }
        Ok(())
    }

    /// `a` left zero exactly when it equalled `operand`, for a reader of the
    /// zero flag alone: `sub a, #1` and `sub a, #255` are `dec a` and `inc a`,
    /// 1 B and 3 T less (the carry they set is not read).
    ///
    /// DEVIATE Z80-ZTEST-1: no pin pass at this stage. The pin's counterpart
    /// is an isel pattern, `X86sub_flag_nocf x, -1` (a flag-setting subtract
    /// whose carry is not read) selecting `INC`
    /// ([`X86InstrCompiler.td`][td]). Owner z80. Exit: the flag-use
    /// predicate in the generated selector.
    ///
    /// [td]:
    /// https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/Target/X86/X86InstrCompiler.td#L2324
    fn push_zero_test_against(
        &mut self,
        operand: &str,
    ) {
        match operand {
            "#1" => self.push("dec a"),
            "#255" | "#-1" => self.push("inc a"),
            _ => self.push(format!("sub a, {operand}")),
        }
    }

    /// The byte operand `at` of an ALU or compare as printed: the frame cell a
    /// reload was folded into, or the register.
    fn source(
        &mut self,
        inst: &Inst,
        at: usize,
    ) -> Result<String, String> {
        if let Some(Operand::Frame(cell)) = inst.operands.get(at) {
            return Ok(self.frame_slots(*cell, 0, 1)?.remove(0));
        }
        let register = self.register(inst, at)?;
        match self.folded.take() {
            Some((one, slot)) if one == register => Ok(slot),
            _ => Ok(name(register).to_owned()),
        }
    }

    /// A byte reloaded, optionally stepped by one, and spilled back to the same
    /// cell, with nothing else reading it (nor the register it went through),
    /// is `inc d(ix)` / `dec d(ix)` or no instruction at all
    /// (`foldMemoryOperand` of the frame cell). Prints it and reports whether
    /// it did.
    fn updated_in_place(
        &mut self,
        reload: &Inst,
        rest: &[Inst],
    ) -> Result<bool, String> {
        let (Some(Operand::Def(loaded @ Reg::Virt(_))), Some(Operand::Frame(cell))) =
            (reload.operands.first(), reload.operands.get(1))
        else {
            return Ok(false);
        };
        let register = self.physical(*loaded);
        // `inst` spills `register` back to the cell
        let spills = |inst: &Inst| {
            inst.kind == Kind::Op("SPILL8")
                && matches!(
                    &inst.operands[..],
                    [Operand::Frame(one), Operand::Use(r)] if one == cell && self.physical(*r) == register
                )
        };
        let steps = |inst: &Inst| {
            matches!(inst.kind, Kind::Op("INC8" | "DEC8"))
                && matches!(
                    &inst.operands[..],
                    [Operand::Def(d), Operand::Use(u)] if self.physical(*d) == register && self.physical(*u) == register
                )
        };
        let (taken, step) = match rest {
            [back, ..] if spills(back) => (1, None),
            [step, back, ..] if steps(step) && spills(back) => (2, Some(step)),
            _ => return Ok(false),
        };
        // nothing but these reads the registers' virtual values
        let mut inside: llrm_support::hash::HashMap<u32, usize> = llrm_support::hash::HashMap::default();
        for inst in &rest[..taken] {
            for operand in &inst.operands {
                if let Operand::Use(Reg::Virt(v)) = operand {
                    *inside.entry(*v).or_default() += 1;
                }
            }
        }
        // the reload feeds one read (a copy to the stepped register that the
        // allocator dropped, or the step), and the stepped value only the spill
        let loaded_reads = match loaded {
            Reg::Virt(v) => self.reads.get(v).copied().unwrap_or(0),
            Reg::Phys(_) => 2,
        };
        let step_made = step.and_then(|one| match one.operands.first() {
            Some(Operand::Def(Reg::Virt(d))) => Some(*d),
            _ => None,
        });
        let others = inside.keys().chain(step_made.as_ref());
        if loaded_reads > 1
            || others
                .into_iter()
                .any(|v| self.reads.get(v).copied().unwrap_or(0) != inside.get(v).copied().unwrap_or(0))
        {
            return Ok(false);
        }
        // the register is left holding the stale byte: nothing may read it
        if !self.byte_unused_after_taking(register, &rest[taken..], taken) {
            return Ok(false);
        }
        if let Some(step) = step {
            let Kind::Op(op) = step.kind else { return Ok(false) };
            let slot = self.slot(*cell, 0)?;
            self.push(format!("{} {slot}", op[..3].to_lowercase()));
        }
        self.skip = taken;
        Ok(true)
    }

    /// A `RELOAD16` of a frame cell, a step of the pair (`INC16`, or `INC16c`
    /// that steps when its condition holds) and the `SPILL16` back to the
    /// same cell, with nothing else reading the pair, is `inc d(ix)`, a `jr nz`
    /// over `inc d+1(ix)`: the carry runs through the cell and no register
    /// holds the word (`foldMemoryOperand` of the frame
    /// cell, `X86InstrInfo::foldMemoryOperandImpl` for `INC`; 15 B and 88 T
    /// became 10 B and 12 to 59 T in div_constants_short's carry steps).
    /// The memory step sets the flags the register step left alone, so they
    /// must be dead after. Prints it and reports whether it did.
    fn stepped_word_in_place(
        &mut self,
        reload: &Inst,
        rest: &[Inst],
    ) -> Result<bool, String> {
        let (Some(Operand::Def(loaded @ Reg::Virt(_))), Some(Operand::Frame(cell))) =
            (reload.operands.first(), reload.operands.get(1))
        else {
            return Ok(false);
        };
        let register = self.physical(*loaded);
        let [step, back, tail @ ..] = rest else { return Ok(false) };
        let Kind::Op(op @ ("INC16" | "INC16c")) = step.kind else { return Ok(false) };
        let steps_in_place = matches!(
            &step.operands[..],
            [Operand::Def(d), Operand::Use(u), ..] if self.physical(*d) == register && self.physical(*u) == register
        );
        let spills = back.kind == Kind::Op("SPILL16")
            && matches!(
                &back.operands[..],
                [Operand::Frame(one), Operand::Use(r)] if one == cell && self.physical(*r) == register
            );
        if !steps_in_place || !spills || !self.flags_dead(tail) {
            return Ok(false);
        }
        // nothing else reads the loaded value, the stepped value or the pair
        // after the spill
        let stepped = match back.operands.get(1) {
            Some(Operand::Use(Reg::Virt(v))) => Some(*v),
            _ => None,
        };
        let loaded_reads = match loaded {
            Reg::Virt(v) => self.reads.get(v).copied().unwrap_or(0),
            Reg::Phys(_) => return Ok(false),
        };
        let step_reads = match step.operands.first() {
            Some(Operand::Use(Reg::Virt(v)) | Operand::Def(Reg::Virt(v))) => self.reads.get(v).copied().unwrap_or(0),
            _ => 0,
        };
        let stepped_reads = stepped.map_or(0, |v| self.reads.get(&v).copied().unwrap_or(0));
        if loaded_reads > 1 || step_reads > 1 || stepped_reads != 1 || !self.dead_after(register, tail) {
            return Ok(false);
        }
        let opposite = if op == "INC16c" {
            let Some(Operand::Imm(cond)) = step.operands.get(2) else { return Ok(false) };
            Some(*["z", "nz", "c", "nc"].get(*cond as usize).ok_or("a conditional step on an unknown condition")?)
        } else {
            None
        };
        let slots = self.frame_slots(*cell, 0, 2)?;
        let count = || self.out.iter().filter(|line| !matches!(line, Line::Loc(_))).count();
        let skip = format!("{}$", count());
        if let Some(opposite) = opposite {
            self.push(format!("jr {opposite}, {skip}"));
        }
        self.push(format!("inc {}", slots[0]));
        self.push(format!("jr nz, {skip}"));
        self.push(format!("inc {}", slots[1]));
        self.out.push(Line::Label(skip));
        self.skip = 2;
        Ok(true)
    }

    /// Whether the instruction after a `RELOAD8` is an ALU op or compare that
    /// reads the reloaded byte, which nothing else reads: it may take the frame
    /// cell as its operand (`sub a, d(ix)`) and the reload goes. The same for a
    /// `RELOAD16` and the `and`/`or`/`xor` of words that reads the pair, byte
    /// by byte.
    ///
    /// Nothing else reads the register, whatever value the allocator put there:
    /// a reload `remove_redundant_slot_accesses` dropped leaves its readers to
    /// the register this one loads.
    fn reload_is_operand(
        &self,
        reload: &Inst,
        rest: &[Inst],
    ) -> bool {
        let (Some(Operand::Def(loaded)), Some((next, tail))) = (reload.operands.first(), rest.split_first()) else {
            return false;
        };
        let register = self.physical(*loaded);
        let holds = |operand: Option<&Operand>, kept: fn(&Operand) -> Option<Reg>| {
            operand.and_then(kept).is_some_and(|reg| self.physical(reg) == register)
        };
        let read = |operand: &Operand| if let Operand::Use(reg) = operand { Some(*reg) } else { None };
        let made = |operand: &Operand| if let Operand::Def(reg) = operand { Some(*reg) } else { None };
        matches!(
            next.kind,
            Kind::Op("ADD8r" | "SUB8r" | "AND8r" | "OR8r" | "XOR8r" | "CP8r" | "AND16" | "OR16" | "XOR16")
        ) && holds(next.operands.get(2), read)
            && !holds(next.operands.get(1), read)
            && (holds(next.operands.first(), made) || self.byte_unused_after_taking(register, tail, 1))
    }

    /// `d(ix)` for byte `extra` of frame object `index`.
    fn slot(
        &self,
        index: i32,
        extra: i64,
    ) -> Result<String, String> {
        let offset = *self.frame.offsets.get(&index).ok_or_else(|| format!("frame object {index} has no place"))?;
        let at = offset + extra;
        if !(-128..=127).contains(&at) {
            return Err(format!("frame object {index} is {at} from ix, out of the byte displacement"));
        }
        Ok(format!("{at}(ix)"))
    }

    /// The operands of `count` bytes of frame object `index` from `extra`.
    /// Within the byte displacement of IX they are `d(ix)`; beyond it they
    /// are `d(iy)` with IY set to the first byte ([`Self::point_iy`]), when
    /// nothing holds IY at this instruction.
    fn frame_slots(
        &mut self,
        index: i32,
        extra: i64,
        count: i64,
    ) -> Result<Vec<String>, String> {
        let offset = *self.frame.offsets.get(&index).ok_or_else(|| format!("frame object {index} has no place"))?;
        let at = offset + extra;
        if (-128..=127).contains(&at) && (-128..=127).contains(&(at + count - 1)) {
            return Ok((0..count).map(|byte| format!("{}(ix)", at + byte)).collect());
        }
        if self.iy_is_live() {
            return Err(format!("frame object {index} is {at} from ix and iy is live"));
        }
        let (base, offset) = self.frame_place(at);
        self.point_iy(base, offset);
        Ok((0..count).map(|byte| format!("{byte}(iy)")).collect())
    }

    /// Byte `at` from IX as an offset from the register to reach it from: SP,
    /// at the bottom of the frame, the pushed spills and the stack arguments
    /// of a call, or IX where the body moves SP.
    fn frame_place(
        &self,
        at: i64,
    ) -> (StackBase, i64) {
        match self.frame.sp_below_ix() {
            Some(below) => (StackBase::Sp, at + below + self.call_bytes + self.spill_bytes),
            None => (StackBase::Ix, at),
        }
    }

    /// `pair` (`hl` or `iy`) plus `value`, with every other pair as it was:
    /// steps for a small value, else through a pair that nothing reads in
    /// `rest`, or `de` saved round the sum. Sets the flags.
    fn add_to(
        &mut self,
        pair: &str,
        value: i64,
        rest: &[Inst],
    ) {
        if value.abs() <= 3 {
            for _ in 0..value.abs() {
                self.push(format!("{} {pair}", if value > 0 { "inc" } else { "dec" }));
            }
            return;
        }
        let free = [reg::DE, reg::BC].into_iter().find(|&free| self.pair_unused_after(free, rest)).map(name);
        let through = free.unwrap_or("de");
        if free.is_none() {
            self.push("push de");
        }
        self.push(format!("ld {through}, #{value}"));
        self.push(format!("add {pair}, {through}"));
        if free.is_none() {
            self.push("pop de");
        }
    }

    /// IY at `offset` bytes above `base`. The sum sets the carry, so flags that
    /// a later instruction reads are kept across it; `a` is saved with them,
    /// and the `push` moves the stack pointer by two.
    fn point_iy(
        &mut self,
        base: StackBase,
        offset: i64,
    ) {
        let keep = !self.flags_dead(&self.function.blocks[self.at.0].insts[self.at.1 + 1..]);
        if keep {
            self.push("push af");
        }
        match base {
            StackBase::Sp => {
                self.push(format!("ld iy, #{}", offset + if keep { 2 } else { 0 }));
                self.push("add iy, sp");
            }
            // the instruction that needs IY may read any pair: none is free
            StackBase::Ix => {
                for line in ["push de", "push ix", "pop iy"] {
                    self.push(line);
                }
                self.push(format!("ld de, #{offset}"));
                self.push("add iy, de");
                self.push("pop de");
            }
        }
        if keep {
            self.push("pop af");
        }
    }

    /// The instructions that read the flags the instruction before `rest` set:
    /// in `rest` and, when nothing in it sets them again, in the blocks it
    /// goes on to.
    fn flag_readers(
        &self,
        rest: &[Inst],
    ) -> Vec<Inst> {
        let mut readers: Vec<Inst> = Vec::new();
        let mut scan = |insts: &[Inst]| {
            for inst in insts {
                if inst.reads_flags() {
                    readers.push(inst.clone());
                }
                if inst.sets_flags() {
                    return true;
                }
            }
            false
        };
        if scan(rest) {
            return readers;
        }
        let mut seen = vec![false; self.function.blocks.len()];
        let mut todo = self.liveness.successors_of(self.at.0).to_vec();
        while let Some(block) = todo.pop() {
            if std::mem::replace(&mut seen[block], true) {
                continue;
            }
            if !scan(&self.function.blocks[block].insts) {
                todo.extend(self.liveness.successors_of(block));
            }
        }
        readers
    }

    /// Whether nothing reads the flags before something sets them again, in
    /// `rest` and in the blocks it goes on to: a conditional return in the
    /// block after a compare reads the compare's flags, so an `xor a, a` or a
    /// `dec` in between would change what it sees.
    /// `dst = src << count` (or `>>`, logical) through `a` where that is
    /// shorter than `count` `sla`/`srl`/`add a, a` steps, or as short and
    /// quicker. Needs `a` and the flags dead after. False: nothing was pushed.
    fn shift_byte(
        &mut self,
        left: bool,
        src: &str,
        dst: &str,
        count: i64,
        rest: &[Inst],
    ) -> bool {
        let Ok(count) = u32::try_from(count) else { return false };
        if !(2..8).contains(&count) {
            return false;
        }
        let (lines, bytes, clocks) = rotated_byte_shift(left, src, dst, count);
        let (step_bytes, step_clocks) = if left && dst == "a" { (1, 4) } else { (2, 8) };
        let moved = u32::from(src != dst);
        let plain = (moved + count * step_bytes, 4 * moved + count * step_clocks);
        if (bytes, clocks) >= plain || !(src == "a" || self.dead_after(reg::A, rest)) || !self.flags_dead(rest) {
            return false;
        }
        for line in lines {
            self.push(line);
        }
        true
    }

    fn flags_dead(
        &self,
        rest: &[Inst],
    ) -> bool {
        if let Some(dead) = flags_first(rest) {
            return dead;
        }
        let mut seen = vec![false; self.function.blocks.len()];
        let mut todo = self.liveness.successors_of(self.at.0).to_vec();
        while let Some(block) = todo.pop() {
            if std::mem::replace(&mut seen[block], true) {
                continue;
            }
            match flags_first(&self.function.blocks[block].insts) {
                Some(false) => return false,
                Some(true) => {}
                None => todo.extend(self.liveness.successors_of(block)),
            }
        }
        true
    }

    /// Whether something holds IY at this instruction.
    fn iy_is_live(&self) -> bool {
        self.liveness
            .live_before::<Z80Registers>(self.function, self.assignment, &REGISTER_INFO, self.at.0, self.at.1)
            .is_live(&REGISTER_INFO, reg::IY)
    }

    fn frame_index(
        &self,
        inst: &Inst,
        at: usize,
    ) -> Result<i32, String> {
        match inst.operands.get(at) {
            Some(Operand::Frame(index)) => Ok(*index),
            other => Err(format!("operand {at} of {:?} is {other:?}, not a frame object", inst.kind)),
        }
    }

    /// `(nn)`'s address: a symbol and offset, or a number.
    fn address(
        &self,
        inst: &Inst,
        at: usize,
    ) -> Result<String, String> {
        Ok(self.immediate(inst, at, 0xFFFF)?.trim_start_matches('#').to_owned())
    }
}

/// What `insts` do with the flags first: `Some(true)` if they set them before
/// anything reads them, `Some(false)` if they read them first, none if they do
/// neither.
fn flags_first(insts: &[Inst]) -> Option<bool> {
    for inst in insts {
        if inst.reads_flags() {
            return Some(false);
        }
        if inst.sets_flags() {
            return Some(true);
        }
    }
    None
}

/// A word in `de` or `bc` shifted left by `bits`: `sla r; rl r'` is 4 B / 16 T
/// a bit, `add hl, hl` 1 B / 11 T. `de` swaps with `hl` round the doublings
/// (`ex de, hl` x2 keeps `hl`); `bc` goes through `hl` when nothing reads it.
/// None where the bit by bit form is no longer or no slower, priced by the
/// timing table.
fn word_double_through_hl(
    pair: &str,
    bits: i64,
    hl_dead: bool,
) -> Option<Vec<String>> {
    let bits = usize::try_from(bits).ok().filter(|bits| *bits >= 2)?;
    let (head, tail, setup, teardown): (Vec<&str>, Vec<&str>, Vec<&str>, Vec<&str>) = match pair {
        "de" => (vec!["ex de, hl"], vec!["ex de, hl"], vec!["ex de;hl"], vec!["ex de;hl"]),
        "bc" if hl_dead => {
            (vec!["ld h, b", "ld l, c"], vec!["ld b, h", "ld c, l"], vec!["ld b;c", "ld b;c"], vec!["ld b;c", "ld b;c"])
        }
        _ => return None,
    };
    let price = |forms: &[&str]| {
        forms.iter().fold((0u32, 0u32), |(bytes, clocks), form| {
            let one = crate::timing::cost(form).unwrap_or_else(|| panic!("timing/z80.csv has no form `{form}`"));
            (bytes + one.bytes, clocks + one.taken)
        })
    };
    let mut new = [setup, teardown].concat();
    new.extend(std::iter::repeat_n("add hl;bc", bits));
    let old: Vec<&str> = std::iter::repeat_n(["sla b", "rl b"], bits).flatten().collect();
    let (new_price, old_price) = (price(&new), price(&old));
    if !(new_price.0 < old_price.0 && new_price.1 <= old_price.1) {
        return None;
    }
    let mut lines: Vec<String> = head.iter().map(|line| (*line).to_owned()).collect();
    lines.extend(std::iter::repeat_n("add hl, hl".to_owned(), bits));
    lines.extend(tail.iter().map(|line| (*line).to_owned()));
    Some(lines)
}

fn shift_count(inst: &Inst) -> Result<i64, String> {
    match inst.operands.last() {
        Some(Operand::Imm(count)) => Ok(*count),
        other => Err(format!("a shift by {other:?}")),
    }
}

/// Whether `function` with spill `slots` keeps an IX frame.
pub(crate) fn needs_frame(
    function: &MFunction,
    slots: &[(i32, usize)],
) -> bool {
    layout(function, slots).active
}

/// The frame of `function`: its static allocas, then the spill `slots`.
fn layout(
    function: &MFunction,
    slots: &[(i32, usize)],
) -> Frame {
    let mut frame = Frame::default();
    // Slots alone: bytes first, then the words, so the last word lies at SP and
    // each word is one `push`.
    let aligned = function.locals.is_empty() && slots.iter().all(|&(_, size)| size == 1 || size == 2);
    if aligned {
        let mut ordered = slots.to_vec();
        ordered.sort_by_key(|&(_, size)| size);
        for (index, size) in ordered {
            if size == 2 && frame.size % 2 == 1 {
                frame.size += 1;
            }
            frame.size += size as i64;
            frame.offsets.insert(index, -frame.size);
        }
    } else {
        // The densest objects (most uses per byte) lie nearest IX, as the pin's
        // `orderFrameObjects` lays a frame addressed from the frame pointer:
        // `ld -n(ix), r` reaches 128 bytes below it, and past that every access
        // is `ld iy, #n; add iy, sp`. Spill slots and scalars came after a
        // local array and lay beyond its 8 KB (tests/run/c/fill_nest);
        // by size alone a hot array lay beyond a cold smaller one
        // (tests/frame_density.rs).
        let mut objects: Vec<(i32, i64)> = function.locals.iter().map(|&(index, size, _)| (index, size)).collect();
        objects.extend(slots.iter().map(|&(index, size)| (index, size as i64)));
        // A frame within IX's reach keeps its locals first and its slots last,
        // the last slot lying at SP (`pop` then `push` for a reload).
        if objects.iter().map(|&(_, size)| size).sum::<i64>() > 127 {
            let mut uses: llrm_support::hash::HashMap<i32, u64> = llrm_support::hash::HashMap::default();
            for inst in function.blocks.iter().flat_map(|block| &block.insts) {
                for operand in &inst.operands {
                    if let Operand::Frame(index) = operand {
                        *uses.entry(*index).or_default() += 1;
                    }
                }
            }
            let sorting: Vec<_> = objects
                .iter()
                .map(|&(index, size)| Sorting {
                    size: size as u64,
                    align: 1,
                    uses: uses.get(&index).copied().unwrap_or(0),
                })
                .collect();
            objects = order_frame_objects(&sorting, true).into_iter().map(|at| objects[at]).collect();
        }
        for (index, size) in objects {
            frame.size += size;
            frame.offsets.insert(index, -frame.size);
        }
    }
    for (&index, &offset) in &function.fixed {
        frame.offsets.insert(index, FIRST_ARGUMENT + offset);
    }
    let stack_arguments = function
        .blocks
        .iter()
        .flat_map(|block| &block.insts)
        .any(
            |inst| inst.kind == Kind::Op("ADJCALLSTACKDOWN")
                && matches!(
                    inst.operands.first(),
                    Some(Operand::Imm(bytes)) if *bytes != 0
                ),
        );
    // A fixed object nothing reads or writes (an argument home the optimizer
    // left unused) needs no frame: the pin's `X86FrameLowering::hasFP` keys
    // on the accesses and calls, not on what the frame could hold.
    let fixed_used =
        function.blocks.iter().flat_map(|block| &block.insts).flat_map(|inst| &inst.operands).any(|operand| {
            matches!(
                operand,
                Operand::Frame(index) if function.fixed.contains_key(index)
            )
        });
    frame.moves_sp = moves_stack_pointer(function);
    frame.active = frame.size > 0 || fixed_used || stack_arguments || frame.moves_sp;
    frame
}

/// What a word of the frame is pushed from at entry: the pair, and the constant
/// it is loaded with first where the word starts as one (`entry_pushes`).
type Pushed = Option<(&'static str, Option<i64>)>;

/// `push ix; ld ix, 0; add ix, sp`, then room for the frame: a `push` per two
/// bytes (`pushed` names the pair a word of the frame, from the top, is made
/// by, `af` for the rest), or `iy` as the scratch for a large frame. A pair
/// loaded with a constant is one no argument is held in.
fn prologue(
    frame: &Frame,
    pushed: &[Pushed],
) -> Vec<String> {
    let mut lines = vec!["push ix".to_owned(), "ld ix, #0".to_owned(), "add ix, sp".to_owned()];
    let pushes = (frame.size + 1) / 2;
    if pushes <= 3 {
        for word in 0..pushes as usize {
            match pushed.get(word).copied().flatten() {
                Some((pair, Some(value))) => {
                    lines.push(format!("ld {pair}, #{value}"));
                    lines.push(format!("push {pair}"));
                }
                Some((pair, None)) => lines.push(format!("push {pair}")),
                None => lines.push("push af".to_owned()),
            }
        }
    } else {
        lines.extend([
            "ld iy, #".to_owned() + &format!("{}", -frame.size),
            "add iy, sp".to_owned(),
            "ld sp, iy".to_owned(),
        ]);
    }
    lines
}

/// The entry block's leading spills a `push` of the prologue makes, taken out
/// of the block: a pair into the word it fills, `a` or the high half of a pair
/// into the high byte of a word (`push af` stores `a` there, and flags that
/// nothing holds in the low byte). By word from the top of the frame.
///
/// A leading store of a constant to a whole word of the frame (`LD16fi`: two
/// `ld d(ix), #n`, 8 B and 38 T) is `ld rr, #n; push rr` (4 B, 21 T) where a
/// pair is free at entry. DEVIATE: no LLVM pass: the pin's `X86FrameLowering`
/// pushes only the callee-saved registers. Exit: none; exact, the store stays
/// the first instruction of the function.
fn entry_pushes(
    function: &mut MFunction,
    assignment: &Assignment,
    frame: &Frame,
) -> Vec<Pushed> {
    let mut pushed: Vec<Pushed> = vec![None; (frame.size as usize + 1) / 2];
    if !frame.active || frame.size > 6 {
        return pushed;
    }
    let mut free: Option<Vec<RegId>> = None;
    let mut at = 0;
    while at < function.blocks[0].insts.len() {
        let inst = &function.blocks[0].insts[at];
        if inst.kind == Kind::Op("LD16fi") {
            let [Operand::Imm(value), Operand::Frame(slot), Operand::Imm(extra)] = inst.operands[..] else { break };
            let Some(&base) = frame.offsets.get(&slot) else { break };
            let offset = base + extra;
            let word = ((-offset - 1) / 2) as usize;
            if offset >= 0 || offset != -2 * word as i64 - 2 || word >= pushed.len() || pushed[word].is_some() {
                break;
            }
            let free = free.get_or_insert_with(|| {
                let live = PhysLiveness::of::<Z80Registers>(function, assignment, &REGISTER_INFO)
                    .live_before::<Z80Registers>(function, assignment, &REGISTER_INFO, 0, 0);
                [reg::HL, reg::DE, reg::BC].into_iter().filter(|pair| !live.is_live(&REGISTER_INFO, *pair)).collect()
            });
            let Some(&pair) = free.first() else { break };
            pushed[word] = Some((name(pair), Some(value & 0xFFFF)));
            function.blocks[0].insts.remove(at);
            continue;
        }
        if function.locals.is_empty() {
            let (op, [Operand::Frame(slot), Operand::Use(source)]) = (inst.kind, &inst.operands[..]) else { break };
            let register = match source {
                Reg::Virt(v) => assignment.0[*v as usize],
                Reg::Phys(id) => *id,
            };
            let Some(&offset) = frame.offsets.get(slot) else { break };
            let word = ((-offset - 1) / 2) as usize;
            let pair = [reg::BC, reg::DE, reg::HL].into_iter().find(|pair| REGISTER_INFO.root(register) == *pair);
            let by = match (op, pair) {
                (Kind::Op("SPILL16"), Some(pair)) if offset == -2 * word as i64 - 2 && register == pair => {
                    Some(name(pair))
                }
                (Kind::Op("SPILL8"), _) if offset == -2 * word as i64 - 1 && register == reg::A => Some("af"),
                (Kind::Op("SPILL8"), Some(pair))
                    if offset == -2 * word as i64 - 1 && lanes(pair).is_ok_and(|(_, hi)| hi == register) =>
                {
                    Some(name(pair))
                }
                (Kind::Op("SPILL8" | "SPILL16"), _) => None,
                _ => break,
            };
            match by {
                Some(by) if pushed[word].is_none() => {
                    pushed[word] = Some((by, None));
                    function.blocks[0].insts.remove(at);
                }
                _ => at += 1,
            }
        } else {
            break;
        }
    }
    pushed
}

/// The instructions of `function` with the registers `assignment` gave them.
/// `slots` are the spill slots and their sizes in bytes.
/// How many times each virtual register is read, copies included.
pub fn reads(function: &MFunction) -> llrm_support::hash::HashMap<u32, usize> {
    let mut reads = llrm_support::hash::HashMap::default();
    for inst in function.blocks.iter().flat_map(|block| &block.insts) {
        for operand in &inst.operands {
            if let Operand::Use(Reg::Virt(v)) = operand {
                *reads.entry(*v).or_default() += 1;
            }
        }
    }
    reads
}

/// The bytes of stack arguments a call has reserved when each block is
/// entered. Branch folding hoists the reservation of a call that both arms of
/// a branch make into the block ahead of it, so a count kept in the order
/// blocks are printed was the one the arm before had left: the second arm
/// stored its arguments 6 B off (a `u64` shifted one way or the other, -O2).
pub(crate) fn call_bytes_at_entry(function: &MFunction) -> Vec<(i64, i64)> {
    let index: llrm_support::hash::HashMap<u32, usize> =
        function.blocks.iter().enumerate().map(|(at, block)| (block.id, at)).collect();
    let mut entry: Vec<Option<(i64, i64)>> = vec![None; function.blocks.len()];
    let mut work = Vec::new();
    if !entry.is_empty() {
        entry[0] = Some((0, 0));
        work.push(0);
    }
    while let Some(at) = work.pop() {
        let block = &function.blocks[at];
        let (mut bytes, mut spilled) = entry[at].unwrap_or((0, 0));
        for inst in &block.insts {
            match (inst.kind, inst.operands.first()) {
                (Kind::Op("ADJCALLSTACKDOWN"), Some(Operand::Imm(size))) if *size != 0 => bytes = 2 * ((size + 1) / 2),
                (Kind::Op("ADJCALLSTACKUP"), Some(Operand::Imm(size))) if *size != 0 => bytes = 0,
                (Kind::Op("PUSHARG"), _) => bytes += 2,
                (Kind::Op("PUSHP"), _) => spilled += 2,
                (Kind::Op("POPP"), _) => spilled -= 2,
                _ => {}
            }
        }
        let falls = !block.insts.last().is_some_and(|inst| inst.barrier);
        let targets = block
            .insts
            .iter()
            .flat_map(|inst| &inst.operands)
            .filter_map(
                |operand| match operand {
                    Operand::Block(id) => index.get(id).copied(),
                    _ => None,
                },
            );
        for to in targets.chain(falls.then_some(at + 1).filter(|next| *next < function.blocks.len())) {
            if entry[to].is_none() {
                entry[to] = Some((bytes, spilled));
                work.push(to);
            }
        }
    }
    entry.into_iter().map(|bytes| bytes.unwrap_or((0, 0))).collect()
}

/// `reads` is [`reads`] of the function as the allocator left it: the copies
/// it dropped as identities were reads too.
pub fn finish(
    function: &MFunction,
    assignment: &Assignment,
    number: usize,
    slots: &[(i32, usize)],
    reads: llrm_support::hash::HashMap<u32, usize>,
) -> Result<Vec<Line>, String> {
    let mut function = tail_calls(function);
    let below_ix = layout(&function, slots).sp_below_ix();
    push_arguments(&mut function, assignment, below_ix);
    let frame = layout(&function, slots);
    let pushed = entry_pushes(&mut function, assignment, &frame);
    let function = &function;
    let returns_bare = function
        .blocks
        .iter()
        .filter(|block| matches!(&block.insts[..], [one] if one.kind == Kind::Op("RET")))
        .map(|block| block.id)
        .collect();
    let liveness = PhysLiveness::of::<Z80Registers>(function, assignment, &REGISTER_INFO);
    let mut printer = Printer {
        assignment,
        number,
        out: Vec::new(),
        frame,
        returns_bare,
        tables: Vec::new(),
        reads,
        folded: None,
        folded_word: None,
        skip: 0,
        call_bytes: 0,
        spill_bytes: 0,
        liveness,
        function,
        at: (0, 0),
    };
    if printer.frame.active {
        for line in prologue(&printer.frame, &pushed) {
            printer.push(line);
        }
    }
    let call_bytes = call_bytes_at_entry(function);
    for (at, block) in function.blocks.iter().enumerate() {
        (printer.call_bytes, printer.spill_bytes) = call_bytes[at];
        printer.out.push(Line::Label(label(number, block.id)));
        let mut shown = None;
        let next = function.blocks.get(at + 1).map(|block| block.id);
        for (index, inst) in block.insts.iter().enumerate() {
            if printer.skip > 0 {
                printer.skip -= 1;
                continue;
            }
            printer.at = (at, index);
            // Place 0 is line 0, the pin's row for an instruction with no
            // location.
            if shown != Some(inst.origin) {
                shown = Some(inst.origin);
                let line = match inst.origin {
                    0 => Some(0),
                    origin => function.places.get(origin as usize - 1).map(|place| place.line),
                };
                if let Some(line) = line {
                    printer.out.push(Line::Loc(line));
                }
            }
            printer.instruction(inst, next, &block.insts[index + 1..])?;
        }
        let after =
            printer.liveness.live_before::<Z80Registers>(function, assignment, &REGISTER_INFO, at, block.insts.len());
        let bits: String =
            BYTES.map(|byte| if after.is_live(&REGISTER_INFO, byte) { '1' } else { '0' }).iter().collect();
        printer.out.push(Line::Inst(format!("{LIVE_OUT}{bits}")));
    }
    // the tables follow the code: a word a block, each entry the label of its
    // block
    let tables = std::mem::take(&mut printer.tables);
    for (index, entries) in tables {
        printer.out.push(Line::Label(format!("L{number}_JT{index}")));
        for block in entries {
            printer.out.push(Line::Inst(format!(".dw {}", label(number, block))));
        }
    }
    Ok(tidy(printer.out))
}

/// The byte registers the text passes follow, in the order of their flags.
const BYTES: [RegId; 6] = [reg::B, reg::C, reg::D, reg::E, reg::H, reg::L];

/// The line before a `ret`, carrying which of [`BYTES`] are live before it:
/// those the return reads and, for a conditional one, those live after it
/// (`;ret 001100`: `de`): [`drop_dead_byte_loads`] reads and removes it, and
/// keeps every register live at a `ret` that has none.
const RET_LIVE: &str = ";ret ";

/// The line that ends a block in the printer's output, carrying which of
/// [`BYTES`] the allocator's liveness keeps live after the block's last
/// instruction: `;live 001100`. [`drop_dead_byte_loads`] reads and removes it.
const LIVE_OUT: &str = ";live ";

/// Drops `ld r, s` of a byte register that nothing reads before the block ends
/// (the [`LIVE_OUT`] line). The printer leaves one where it copies a whole word
/// and the compare after it reads one byte (`xor a, #128; ld b, a` of a signed
/// compare against a constant whose low byte is 0): the copy is dead unless a
/// later load overwrites it, which `drop_overwritten_byte_stores` sees. It runs
/// after the passes that need such a load to fuse (`ld l, c; ld h, b; ld l,
/// h`). The scan stops at a label; a call, a return or an instruction that
/// reads a register unnamed keeps every register live, a jump keeps those
/// live after the block, and a jump out of the function (a tail call) keeps
/// them all.
///
/// Translation: `DeadMachineInstrElim` (DeadMachineInstructionElim.cpp, a
/// physical register def not live after the instruction is dead), on the
/// printed text. DEVIATE: only a load of a byte register from another byte
/// register, the accumulator or a constant is judged. Exit: the pass on the
/// shared flow.
fn drop_dead_byte_loads(lines: Vec<Line>) -> Vec<Line> {
    let at = |register: &str| ["b", "c", "d", "e", "h", "l"].iter().position(|one| *one == register);
    // marks the registers the words of `operands` name, past `mnemonic`
    let read = |live: &mut [bool; 6], operands: &str, mnemonic: &str| {
        let operands = operands.strip_prefix(mnemonic).unwrap_or(operands);
        for word in operands.split([' ', ',', '(', ')', '+']).filter(|word| !word.is_empty()) {
            match word {
                "bc" => live[..2].fill(true),
                "de" => live[2..4].fill(true),
                "hl" => live[4..].fill(true),
                _ => {
                    if let Some(byte) = at(word) {
                        live[byte] = true;
                    }
                }
            }
        }
    };
    let labels: llrm_support::hash::HashSet<&str> =
        lines.iter().filter_map(|line| if let Line::Label(name) = line { Some(name.as_str()) } else { None }).collect();
    let mut keep = vec![true; lines.len()];
    for end in 0..lines.len() {
        let Line::Inst(marker) = &lines[end] else { continue };
        let Some(bits) = marker.strip_prefix(LIVE_OUT) else { continue };
        keep[end] = false;
        let live_out: Vec<bool> = bits.chars().map(|bit| bit == '1').collect();
        let mut live = [false; 6];
        live.iter_mut().zip(&live_out).for_each(|(now, out)| *now = *out);
        for index in (0..end).rev() {
            let text = match &lines[index] {
                Line::Label(_) => break,
                Line::Inst(text) if text.starts_with(LIVE_OUT) => break,
                Line::Inst(text) => text,
                _ => continue,
            };
            if text.starts_with(RET_LIVE) {
                continue;
            }
            let mnemonic = text.split(' ').next().unwrap_or("");
            // a `ret` reads the registers its marker names, not all of them
            if (text == "ret" || text.starts_with("ret "))
                && let Some(Line::Inst(marker)) = lines[..index].iter().rev().find(|line| !matches!(line, Line::Loc(_)))
                && let Some(bits) = marker.strip_prefix(RET_LIVE)
            {
                bits.chars().zip(live.iter_mut()).for_each(|(bit, now)| *now = bit == '1');
                continue;
            }
            if let Some((to, source)) = text.strip_prefix("ld ").and_then(split_operands)
                && let Some(to) = at(to)
                && (at(source).is_some() || source == "a" || source.starts_with('#'))
            {
                if !live[to] {
                    keep[index] = false;
                    continue;
                }
                live[to] = false;
                if let Some(source) = at(source) {
                    live[source] = true;
                }
                continue;
            }
            if matches!(mnemonic, "jr" | "jp" | "djnz") {
                // a jump out of the function is a tail call: the callee reads
                // its argument registers
                let target = text.rsplit([' ', ',']).next().unwrap_or("");
                if !target.starts_with('(') && !labels.contains(target) {
                    live = [true; 6];
                    continue;
                }
                for (now, out) in live.iter_mut().zip(&live_out) {
                    *now |= *out;
                }
                if mnemonic == "djnz" {
                    live[0] = true;
                }
                // the target is the last operand (a condition code comes before
                // it): `jp (hl)` reads the pair
                read(&mut live, target, mnemonic);
                continue;
            }
            if HIDDEN.contains(&mnemonic) {
                live = [true; 6];
                continue;
            }
            read(&mut live, text, mnemonic);
        }
    }
    lines
        .into_iter()
        .zip(keep)
        .filter_map(|(line, keep)| keep.then_some(line))
        .filter(|line| !matches!(line, Line::Inst(text) if text.starts_with(RET_LIVE)))
        .collect()
}

/// The post-printer passes. `forward_high_bytes` runs before
/// `drop_overwritten_byte_stores`: the latter drops the `ld R1, S1` the former
/// needs to see.
fn tidy(lines: Vec<Line>) -> Vec<Line> {
    branch_over_tail_jump(drop_unreachable(conditional_tail_jumps(drop_reloaded_accumulator(drop_dead_byte_loads(
        drop_overwritten_byte_stores(forward_byte_copies(forward_high_bytes(cancel_steps(lines)))),
    )))))
}

/// `ld r, a` then `ld a, r` (or the reverse) leaves both holding one value: the
/// second load is nothing, and neither touches the flags. `push` drops the pair
/// when it prints it; a dead load between them that
/// `drop_overwritten_byte_stores` removes later brings the two together (`xor
/// a, b; ld b, a; ld a, b; rrca`, 42 sites in div_constants_long -O2).
/// Registers only: a memory cell may be volatile. Not while pricing, as in
/// `push`.
fn drop_reloaded_accumulator(lines: Vec<Line>) -> Vec<Line> {
    if PRICING.with(|one| one.get()) {
        return lines;
    }
    // `ld r, a` as `r`, or `ld a, r` as `r`: the byte register the accumulator
    // is copied to or from
    let with_a = |line: Option<&Line>, into_a: bool| -> Option<String> {
        let Some(Line::Inst(text)) = line else { return None };
        let (to, from) = split_operands(text.strip_prefix("ld ")?)?;
        let (r, a) = if into_a { (from, to) } else { (to, from) };
        (a == "a" && is_byte_register(r)).then(|| r.to_owned())
    };
    let mut out: Vec<Line> = Vec::with_capacity(lines.len());
    for line in lines {
        let again = [false, true]
            .into_iter()
            .any(
                |into_a| {
                    let first = with_a(out.last(), into_a);
                    first.is_some() && first == with_a(Some(&line), !into_a)
                },
            );
        if !again {
            out.push(line);
        }
    }
    out
}

/// `text` parted at its first `", "`. `split_once` sets a substring searcher up
/// for each call, which costs more than reading a line of ten bytes.
fn split_operands(text: &str) -> Option<(&str, &str)> {
    let comma = text.as_bytes().windows(2).position(|pair| pair == b", ")?;
    Some((&text[..comma], &text[comma + 2..]))
}

/// How often the instructions of `lines` name each of its labels (`ld hl,
/// #L0_JT0` names one too).
fn label_uses(lines: &[Line]) -> llrm_support::hash::HashMap<&str, usize> {
    let mut uses: llrm_support::hash::HashMap<&str, usize> = lines
        .iter()
        .filter_map(|line| if let Line::Label(label) = line { Some((label.as_str(), 0)) } else { None })
        .collect();
    // a line with no byte that starts a label names none: most lines
    let mut starts = [false; 256];
    uses.keys().filter_map(|label| label.bytes().next()).for_each(|first| starts[usize::from(first)] = true);
    for line in lines {
        let Line::Inst(text) = line else { continue };
        if !text.bytes().any(|byte| starts[usize::from(byte)]) {
            continue;
        }
        for word in text.split([' ', ',']) {
            if let Some(count) = uses.get_mut(word.trim_start_matches('#')) {
                *count += 1;
            }
        }
    }
    uses
}

/// `b`, `c`, `d`, `e`, `h` or `l`: a one-byte test, not a substring search.
fn is_byte_register(name: &str) -> bool {
    matches!(name, "b" | "c" | "d" | "e" | "h" | "l")
}

/// The symbol of a `jp SYMBOL` that leaves the function: not a condition, an
/// indirect jump or a block of ours.
fn tail_symbol(jump: &str) -> Option<&str> {
    let symbol = jump.strip_prefix("jp ")?;
    (!(symbol.contains(',') || symbol.starts_with('(') || block_of(symbol).is_some() || symbol.ends_with('$')))
        .then_some(symbol)
}

/// `jp cc, L` to a block that is only `jp SYMBOL`, which nothing else reaches,
/// is `jp cc, SYMBOL`: the conditional tail call (`BranchFolder::OptimizeBlock`
/// makes one through `replaceBranchWithTailCall`). Wherever the block lies; the
/// layout cannot lose it.
fn conditional_tail_jumps(mut lines: Vec<Line>) -> Vec<Line> {
    let names = label_uses(&lines);
    // each label whose block is one `jp SYMBOL` that nothing falls into
    let mut jumps: llrm_support::hash::HashMap<String, String> = llrm_support::hash::HashMap::default();
    for (at, line) in lines.iter().enumerate() {
        let Line::Label(label) = line else { continue };
        let after = lines[at + 1..].iter().find(|line| !matches!(line, Line::Loc(_) | Line::Label(_)));
        let before = lines[..at]
            .iter()
            .rev()
            .find_map(
                |line| match line {
                    Line::Inst(text) => Some(text.as_str()),
                    _ => None,
                },
            );
        if let (Some(Line::Inst(jump)), Some(before)) = (after, before)
            && let Some(symbol) = tail_symbol(jump)
            && ends_flow(before)
            && names.get(label.as_str()).copied() == Some(1)
        {
            jumps.insert(label.clone(), symbol.to_owned());
        }
    }
    for line in &mut lines {
        let Line::Inst(text) = line else { continue };
        let Some((cc, label)) = text.strip_prefix("jp ").and_then(split_operands) else { continue };
        if let Some(symbol) = jumps.get(label) {
            *text = format!("jp {cc}, {symbol}");
        }
    }
    lines
}

/// `jp cc, L; M: jp SYMBOL; L:` with nothing else naming `M` is `jp !cc,
/// SYMBOL; L:`: the conditional jump over a tail call is the tail call's own
/// condition (the pin's branch folder reverses a branch over an unconditional
/// one).
fn branch_over_tail_jump(lines: Vec<Line>) -> Vec<Line> {
    let named = |lines: &[Line], label: &str| {
        lines
            .iter()
            .any(
                |line| matches!(
                    line,
                    Line::Inst(text) if text.rsplit([' ', ',']).next() == Some(label)
                ),
            )
    };
    let opposite = |cc: &str| match cc {
        "nz" => Some("z"),
        "z" => Some("nz"),
        "nc" => Some("c"),
        "c" => Some("nc"),
        _ => None,
    };
    let mut at = 0;
    let mut lines = lines;
    while at < lines.len() {
        let folded = (|| {
            let Line::Inst(branch) = &lines[at] else { return None };
            let (cc, target) = split_operands(branch.strip_prefix("jp ")?)?;
            let cc = opposite(cc)?;
            let mut next = at + 1;
            let step = |next: &mut usize| {
                while matches!(lines.get(*next), Some(Line::Loc(_))) {
                    *next += 1;
                }
            };
            step(&mut next);
            let Some(Line::Label(middle)) = lines.get(next) else { return None };
            next += 1;
            step(&mut next);
            let Some(Line::Inst(jump)) = lines.get(next) else { return None };
            let symbol = tail_symbol(jump)?;
            let jump_at = next;
            next += 1;
            step(&mut next);
            let Some(Line::Label(after)) = lines.get(next) else { return None };
            (after == target && !named(&lines, middle)).then(|| (format!("jp {cc}, {symbol}"), jump_at))
        })();
        if let Some((text, jump_at)) = folded {
            lines[at] = Line::Inst(text);
            lines.drain(at + 1..=jump_at);
        }
        at += 1;
    }
    lines
}

/// Whether `text` ends the flow: `ret`, `jp L` or `jr L` with no condition.
fn ends_flow(text: &str) -> bool {
    text == "ret"
        || text.strip_prefix("jp ").or_else(|| text.strip_prefix("jr ")).is_some_and(|rest| !rest.contains(','))
}

/// Whether the last lines printed are the loads `ld register, slot` of `loads`,
/// in order: the slots already hold what the registers do, and a store of them
/// back is 3 B and 19 T a byte for nothing. The allocator splits a range round
/// a reload and spills the value it had not changed (idiv_loop_os).
fn just_reloaded(
    out: &[Line],
    loads: &[(String, String)],
) -> bool {
    // newest first; a label on the way is a join, whose other path has not
    // loaded
    let mut lines: Vec<&str> = Vec::new();
    for line in out.iter().rev() {
        match line {
            Line::Loc(_) => {}
            Line::Label(_) => return false,
            Line::Inst(text) => lines.push(text),
        }
        if lines.len() == loads.len() {
            break;
        }
    }
    lines.len() == loads.len()
        && lines.iter().rev().zip(loads).all(|(text, (slot, register))| **text == format!("ld {register}, {slot}"))
}

/// Whether the registers still hold what was just stored to their slots:
/// the stores `ld slot, reg` are among the last lines printed, and nothing
/// since mentions a register or a slot, or is a label, a jump, a call or an
/// instruction with registers of its own (`ldir`, `djnz`). The allocator
/// splits a range round an `inc hl; inc hl` and reloads what never left.
fn held_since_stored(
    out: &[Line],
    stores: &[(String, String)],
) -> bool {
    let Some((last_slot, last_register)) = stores.last() else { return false };
    if stores.iter().any(|(_, register)| register == "a") {
        return false;
    }
    let want = |(slot, register): &(String, String)| format!("ld {slot}, {register}");
    let mut lines: Vec<&str> = Vec::new();
    let last_store = format!("ld {last_slot}, {last_register}");
    for line in out.iter().rev() {
        match line {
            Line::Loc(_) => {}
            Line::Label(_) => return false,
            Line::Inst(text) => lines.push(text),
        }
        if lines.len() > 24 {
            return false;
        }
        if lines.last().is_some_and(|text| *text == last_store) {
            break;
        }
    }
    // `lines` is newest first, ending at the last store; the stores before
    // it are the lines directly behind
    let Some(at) = lines.len().checked_sub(1) else { return false };
    let stored: Vec<&str> = out
        .iter()
        .filter_map(|line| if let Line::Inst(text) = line { Some(text.as_str()) } else { None })
        .rev()
        .skip(at)
        .take(stores.len())
        .collect();
    let in_order = stored.iter().rev().zip(stores).all(|(text, store)| **text == want(store));
    if !in_order {
        return false;
    }
    let touched = |word: &str| {
        stores.iter().any(|(_, register)| {
            word == register || (word.len() == 2 && word.contains(register.as_str()) && word != "ix" && word != "iy")
        })
    };
    lines[..at].iter().all(|text| {
        let mut words = text.split([' ', ',', '(', ')', '+']).filter(|word| !word.is_empty());
        let first = words.next().unwrap_or("");
        !HIDDEN.contains(&first) && !words.any(touched) && !stores.iter().any(|(slot, _)| text.contains(slot.as_str()))
    })
}

/// Instructions that leave, or use registers of their own.
const HIDDEN: [&str; 14] =
    ["call", "ret", "jp", "jr", "djnz", "ldir", "lddr", "ldi", "ldd", "cpir", "cpdr", "exx", "rst", "halt"];

/// Whether `text` names `pair` or a byte of it.
fn mentions(
    text: &str,
    pair: &str,
) -> bool {
    text.split([' ', ',', '(', ')', '+'])
        .filter(|word| !word.is_empty())
        .skip(1)
        .any(|word| word == pair || (word.len() == 1 && pair.contains(word)))
}

/// A byte copy `ld R, S` whose copy is read again before either register
/// changes (`ld c, l; ld a, h; xor a, #128; ld b, a; ld a, c`) is read from `S`
/// itself: each `ld X, R` in the straight line after it becomes `ld X, S`. The
/// copy is then often dead, which `drop_dead_byte_loads` and
/// `drop_overwritten_byte_stores` find (a byte shifted through `a` right after
/// a copy of its source; the low byte of a signed compare against a constant
/// whose low byte is 0; a sign byte copied into both bytes of a pair).
///
/// Translation: `MachineCopyPropagation::forwardUses`
/// (MachineCopyPropagation.cpp), on the printed text. DEVIATE: only a
/// register-to-register `ld`, within a block, over the instructions whose
/// every operand is named (the scan stops at a label, a jump, a call or an
/// instruction with an unnamed operand such as `ldir`). Exit: the pass on the
/// shared flow.
fn forward_byte_copies(mut lines: Vec<Line>) -> Vec<Line> {
    // whether `text` writes the byte register `register`: as itself or as part
    // of the pair it names first (`ld`, the arithmetic of `a` or `hl`,
    // `inc`, `dec`) or by exchanging it (`ex`)
    let writes = |text: &str, register: &str| {
        let pair = match register {
            "b" | "c" => "bc",
            "d" | "e" => "de",
            "h" | "l" => "hl",
            _ => "",
        };
        let hits = |word: &str| word == register || (!pair.is_empty() && word == pair);
        let (mnemonic, operands) = text.split_once(' ').unwrap_or((text, ""));
        let mut words = operands.split(", ");
        match mnemonic {
            "ex" => operands.split(", ").any(hits),
            "ld" | "inc" | "dec" | "add" | "adc" | "sub" | "sbc" | "xor" | "and" | "or" => {
                words.next().is_some_and(hits)
            }
            // the accumulator forms with no operand name it
            "rla" | "rra" | "rlca" | "rrca" | "cpl" | "neg" | "daa" => register == "a",
            _ => false,
        }
    };
    // an instruction whose every effect `writes` can see
    let plain = |text: &str| {
        let mnemonic = text.split(' ').next().unwrap_or("");
        matches!(
            mnemonic,
            "ld" | "xor"
                | "sub"
                | "sbc"
                | "adc"
                | "add"
                | "and"
                | "or"
                | "cp"
                | "inc"
                | "dec"
                | "ccf"
                | "scf"
                | "ex"
                | "rla"
                | "rra"
                | "rlca"
                | "rrca"
                | "cpl"
                | "neg"
        )
    };
    for at in 0..lines.len() {
        let Line::Inst(copy) = &lines[at] else { continue };
        let Some((to, from)) = copy.strip_prefix("ld ").and_then(split_operands) else { continue };
        let (to, from) = (to.to_owned(), from.to_owned());
        if !is_byte_register(&to) || !(is_byte_register(&from) || from == "a") || to == from {
            continue;
        }
        for next in at + 1..lines.len() {
            let text = match &lines[next] {
                Line::Inst(text) if !text.starts_with(';') => text.clone(),
                Line::Loc(_) => continue,
                _ => break,
            };
            let reads_copy = text
                .strip_prefix("ld ")
                .and_then(split_operands)
                .filter(|(x, y)| *y == to && (is_byte_register(x) || *x == "a") && *x != from);
            if let Some((into, _)) = reads_copy {
                lines[next] = Line::Inst(format!("ld {into}, {from}"));
                // the load wrote `into`: the copy's source or destination may
                // be it
                if into == to || into == from {
                    break;
                }
                continue;
            }
            if writes(&text, &to) || writes(&text, &from) || !plain(&text) {
                break;
            }
        }
    }
    lines
}

/// `ld R1, S1; ld R2, S2; ld R1, R2; ld R2, #0`: a pair copied in order to read
/// the high byte of a copy, widened. The first load is overwritten and the
/// second is read once: `ld R1, S2; ld R2, #0`, 2 B less.
fn forward_high_bytes(lines: Vec<Line>) -> Vec<Line> {
    fn load(line: &Line) -> Option<(&str, &str)> {
        let Line::Inst(text) = line else { return None };
        let (to, from) = split_operands(text.strip_prefix("ld ")?)?;
        let byte = |r: &str| matches!(r, "b" | "c" | "d" | "e" | "h" | "l");
        (byte(to) && (byte(from) || from == "#0")).then_some((to, from))
    }
    let mut out: Vec<Line> = Vec::with_capacity(lines.len());
    for line in lines {
        let fused = (|| {
            let (r2, zero) = load(&line)?;
            if zero != "#0" || out.len() < 3 {
                return None;
            }
            let at = out.len() - 3;
            let (r1, s1) = load(&out[at])?;
            let (r2b, s2) = load(&out[at + 1])?;
            let (r1b, r2c) = load(&out[at + 2])?;
            (r2b == r2 && r2c == r2 && r1b == r1 && r1 != r2 && s1 != "#0" && s2 != "#0" && s2 != r1 && s2 != r2)
                .then(|| (at, r1.to_owned(), s2.to_owned()))
        })();
        match fused {
            Some((at, r1, s2)) => {
                out.truncate(at);
                out.push(Line::Inst(format!("ld {r1}, {s2}")));
                out.push(line);
            }
            None => out.push(line),
        }
    }
    out
}

/// `dec rr` then `inc rr` of the same pair, or the reverse, is nothing: neither
/// touches the flags, and nothing between may name the pair. A word stored
/// through a pointer leaves it where it was (`inc hl; ld (hl), d; dec hl`), and
/// a pointer stepped by one after that undoes the restore.
fn cancel_steps(lines: Vec<Line>) -> Vec<Line> {
    fn step(line: &Line) -> Option<(i32, &str)> {
        let Line::Inst(text) = line else { return None };
        text.strip_prefix("inc ")
            .map(|pair| (1, pair))
            .or_else(|| text.strip_prefix("dec ").map(|pair| (-1, pair)))
            .filter(|(_, pair)| matches!(*pair, "bc" | "de" | "hl"))
    }
    let mut out: Vec<Line> = Vec::with_capacity(lines.len());
    for line in lines {
        // the step it undoes: `dec hl` ... `inc hl` with nothing between that
        // names the pair, a label, or a jump
        let undone = step(&line).and_then(|(sign, pair)| {
            for (at, earlier) in out.iter().enumerate().rev().take(12) {
                match earlier {
                    Line::Loc(_) => continue,
                    Line::Label(_) => return None,
                    Line::Inst(text) => {
                        if step(earlier) == Some((-sign, pair)) {
                            return Some(at);
                        }
                        if mentions(text, pair) || HIDDEN.contains(&text.split(' ').next().unwrap_or("")) {
                            return None;
                        }
                    }
                }
            }
            None
        });
        match undone {
            Some(at) => {
                out.remove(at);
            }
            None => out.push(line),
        }
    }
    out
}

/// `ld r, s` (a register or a constant) and a later `ld r, ...` with nothing
/// between that names `r`, its pair, a label or a jump: the first load is never
/// read. The printer leaves one when the instruction that read it was spared
/// (`and a, #248; ld c, a; or a, #5; ld c, a`, or a signed compare of a word
/// against a constant whose low byte is 0, which keeps only the high byte of
/// the biased copy). The load leaves the flags alone.
fn drop_overwritten_byte_stores(lines: Vec<Line>) -> Vec<Line> {
    let is_byte = |register: &str| is_byte_register(register);
    let byte = |text: &str| {
        let (register, source) = split_operands(text.strip_prefix("ld ")?)?;
        (is_byte(register) && (is_byte(source) || source == "a" || source.starts_with('#')))
            .then_some(register.to_owned())
    };
    let pair_of = |register: &str| match register {
        "b" | "c" => "bc",
        "d" | "e" => "de",
        _ => "hl",
    };
    // the register or its pair named: the other byte of the pair is no reader
    let names = |text: &str, register: &str| {
        text.split([' ', ',', '(', ')', '+'])
            .filter(|word| !word.is_empty())
            .skip(1)
            .any(|word| word == register || word == pair_of(register))
    };
    let mut keep = vec![true; lines.len()];
    for (at, line) in lines.iter().enumerate() {
        let Line::Inst(text) = line else { continue };
        let Some(register) = byte(text) else { continue };
        let reload = format!("ld {register}, ");
        for later in &lines[at + 1..] {
            match later {
                Line::Loc(_) => continue,
                Line::Label(_) => break,
                Line::Inst(next) => {
                    if let Some(source) = next.strip_prefix(&reload)
                        && !names(&format!("ld x, {source}"), &register)
                    {
                        keep[at] = false;
                        break;
                    }
                    if names(next, &register) || HIDDEN.contains(&next.split(' ').next().unwrap_or("")) {
                        break;
                    }
                }
            }
        }
    }
    lines.into_iter().zip(keep).filter_map(|(line, keep)| keep.then_some(line)).collect()
}

/// `ret z` stands in for a branch to a block that is only a `ret`, which
/// leaves the block with no reader: the code after an unconditional `ret` or
/// jump, up to the next label something names, never runs.
fn drop_unreachable(lines: Vec<Line>) -> Vec<Line> {
    let uses = label_uses(&lines);
    let mut dead = false;
    let keep: Vec<bool> = lines
        .iter()
        .map(|line| {
            match line {
                Line::Label(name) if uses[name.as_str()] > 0 => dead = false,
                _ if dead => return false,
                Line::Inst(text) => dead = ends_flow(text),
                _ => {}
            }
            true
        })
        .collect();
    lines.into_iter().zip(keep).filter_map(|(line, keep)| keep.then_some(line)).collect()
}

/// The `timing/z80.csv` key of an instruction as printed here: operands by
/// kind (`b` any byte register, `n` an 8-bit immediate, `nn` a 16-bit one or an
/// address, `(ix+d)` an indexed cell).
fn form(text: &str) -> String {
    let (mnemonic, rest) = text.split_once(' ').unwrap_or((text, ""));
    let mut operands: Vec<String> =
        rest.split(',').map(|one| one.trim().to_owned()).filter(|one| !one.is_empty()).collect();
    // sub, and, or, xor and cp name the accumulator only implicitly in the
    // table
    if matches!(mnemonic, "sub" | "and" | "or" | "xor" | "cp") && operands.first().is_some_and(|one| one == "a") {
        operands.remove(0);
    }
    let wide = operands.first().is_some_and(|one| matches!(one.as_str(), "bc" | "de" | "hl" | "ix" | "iy" | "sp"));
    let kind = |one: &str, first: bool| -> String {
        match one {
            // every condition times alike: the table has `nz`
            "nz" | "z" | "nc" | "c" | "po" | "pe" | "p" | "m"
                if first
                    && matches!(mnemonic, "jp" | "jr" | "call" | "ret")
                    && (operands.len() == 2 || mnemonic == "ret") =>
            {
                "nz".to_owned()
            }
            "de" if mnemonic == "ex" => "de".to_owned(),
            "a" if first && matches!(mnemonic, "add" | "adc" | "sbc") => "a".to_owned(),
            "a" => "a".to_owned(),
            "b" | "c" | "d" | "e" | "h" | "l" => "b".to_owned(),
            "bc" | "de" | "af" => "bc".to_owned(),
            "hl" | "ix" | "iy" | "sp" => one.to_owned(),
            "(hl)" => "(hl)".to_owned(),
            "(bc)" | "(de)" => one.to_owned(),
            _ if one.ends_with("(ix)") || one.ends_with("(iy)") => "(ix+d)".to_owned(),
            _ if one.starts_with('(') => "(nn)".to_owned(),
            _ if one.starts_with('#') => {
                if wide || matches!(mnemonic, "jp" | "call") {
                    "nn".to_owned()
                } else {
                    "n".to_owned()
                }
            }
            _ if matches!(mnemonic, "jr" | "djnz") => "e".to_owned(),
            other => {
                if matches!(mnemonic, "jp" | "call") || other.starts_with('L') {
                    "nn".to_owned()
                } else {
                    other.to_owned()
                }
            }
        }
    };
    let mut kinds: Vec<String> = operands.iter().enumerate().map(|(at, one)| kind(one, at == 0)).collect();
    // the table spells a register copy `ld b;c`
    if mnemonic == "ld" && kinds == ["b", "b"] {
        kinds[1] = "c".to_owned();
    }
    // a conditional jump or call names its condition first
    let mut key = mnemonic.to_owned();
    if !kinds.is_empty() {
        key.push(' ');
        key.push_str(&kinds.join(";"));
    }
    // `jp nz, L` is `jp nz;nn`; a bare condition on ret is `ret nz`
    key
}

/// Whether `users` stores of one constant word are no longer as two `ld (hl),n`
/// each than as one `ld rr,nn` and two register stores each (`inc hl` between
/// the halves either way), by the encoding table's bytes.
pub(crate) fn immediate_store_is_not_longer(users: usize) -> bool {
    let bytes = |text: &str| text_cost(text).map(|cost| cost.bytes);
    let (Some(immediate), Some(register), Some(step), Some(load)) =
        (bytes("ld (hl), #1"), bytes("ld (hl), e"), bytes("inc hl"), bytes("ld de, #1"))
    else {
        return users <= 1;
    };
    let users = users as u32;
    users * (2 * immediate + step) <= load + users * (2 * register + step)
}

thread_local! {
    /// [`text_cost`] of each instruction text seen: a compile prices the same
    /// few hundred texts thousands of times.
    static TEXT_COSTS: std::cell::RefCell<llrm_support::hash::HashMap<String, Option<crate::timing::Cost>>> =
        std::cell::RefCell::default();
}

/// The table's cost of the instruction `text`, as `table_cost(&form(text))`,
/// kept by text.
fn text_cost(text: &str) -> Option<crate::timing::Cost> {
    if let Some(cost) = TEXT_COSTS.with(|costs| costs.borrow().get(text).copied()) {
        return cost;
    }
    let cost = table_cost(&form(text));
    TEXT_COSTS.with(|costs| costs.borrow_mut().insert(text.to_owned(), cost));
    cost
}

/// The table's cost of a form as `form` writes it. The accumulator is `a` where
/// the table has the form for it alone (`ld a;(bc)`, `ld (nn);a`), else every
/// byte register is `b` there, so a copy between two of them is `ld b;b`, which
/// the table spells `ld b;c`.
fn table_cost(key: &str) -> Option<crate::timing::Cost> {
    let generic = key
        .split_once(' ')
        .map_or_else(
            || key.to_owned(),
            |(mnemonic, operands)| {
                // `add a;b`, `adc a;b`, `sbc a;b` name the accumulator in the
                // table
                let named = usize::from(matches!(mnemonic, "add" | "adc" | "sbc"));
                let operands: Vec<&str> = operands
                    .split(';')
                    .enumerate()
                    .map(|(at, one)| if one == "a" && at >= named { "b" } else { one })
                    .collect();
                format!("{mnemonic} {}", operands.join(";"))
            },
        );
    [key, generic.as_str()]
        .into_iter()
        .find_map(
            |key| crate::timing::cost(key)
                .or_else(|| crate::timing::cost(&key.replace("hl", "bc")))
                .or_else(|| crate::timing::cost(&key.replace("ix", "bc")))
                .or_else(|| crate::timing::cost(&key.replace("iy", "ix")))
                .or_else(|| (key == "ld b;b").then(|| crate::timing::cost("ld b;c")).flatten()),
        )
}

/// Bytes and T-states of the lines, summed over every instruction (a loop body
/// counts once): what two variants of one function are compared by. A form the
/// table lacks costs two bytes and eight clocks.
pub fn price(lines: &[Line]) -> (u32, u32) {
    let (mut bytes, mut clocks) = (0, 0);
    for line in lines {
        let Line::Inst(text) = line else { continue };
        match text_cost(text) {
            Some(cost) => {
                bytes += cost.bytes;
                clocks += cost.taken;
            }
            None => {
                bytes += 2;
                clocks += 8;
            }
        }
    }
    (bytes, clocks)
}

thread_local! {
    /// The frequency of each block of the function being compiled, relative to
    /// its entry, by block id: the pin's `BlockFrequencyInfo` of the IR
    /// function (`Selection::frequencies`).
    static FREQUENCIES: std::cell::RefCell<llrm_support::hash::HashMap<u32, f64>> = std::cell::RefCell::default();
}

/// Sets the block frequencies the prices of the function being compiled weigh
/// by.
pub fn set_frequencies(frequencies: &[(u32, f64)]) {
    FREQUENCIES.with(|one| *one.borrow_mut() = frequencies.iter().copied().collect());
}

/// The block frequencies now in force.
pub fn frequencies() -> llrm_support::hash::HashMap<u32, f64> {
    FREQUENCIES.with(|one| one.borrow().clone())
}

/// Puts `with` in force, and returns what was.
pub fn replace_frequencies(with: llrm_support::hash::HashMap<u32, f64>) -> llrm_support::hash::HashMap<u32, f64> {
    FREQUENCIES.with(|one| std::mem::replace(&mut *one.borrow_mut(), with))
}

/// The frequency of block `id` relative to the function's entry, if the
/// selection gave one.
pub fn frequency_of(id: u32) -> Option<f64> {
    FREQUENCIES.with(|one| one.borrow().get(&id).copied())
}

/// The block a label names (`L<function>_<block>`).
fn block_of(label: &str) -> Option<u32> {
    label.strip_prefix('L')?.rsplit_once('_')?.1.parse().ok()
}

/// Each line with its weight: the frequency of the block it is in. A block the
/// passes made after selection (a `select`'s halves, a block split off or
/// merged by branch folding, an edge split) has no frequency of its own: it
/// takes what flows into it from the blocks that jump or fall to it. The pin
/// keeps the machine blocks' frequencies in step with each split
/// (`MachineBlockFrequencyInfo::onEdgeSplit`,
/// <https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/CodeGen/MachineBlockFrequencyInfo.cpp#L284>;
/// `BranchFolder::SplitMBBAt`, `BranchFolding.cpp#L513`; a merged tail,
/// `#L1283`). DEVIATE Z80-BLOCK-FLOW (owner z80, exit 2027-03-28: those
/// per-site updates; measured 2026-12-28, 157 programs: without it
/// computed_goto +20 T, no byte changes): the flow is worked out here from the
/// jumps of the printed lines; a branch with one known side gives the other
/// what is left, otherwise the sides split evenly (the pin's unweighted
/// branch). Without it the block took the weight of the label before it, the
/// arm of a diamond when the block is the join (pattern_fill -O1: the loop's
/// join, 163 T a trip, priced at the arm's 240 for 384).
pub fn weighted(
    lines: &[Line],
    frequencies: &llrm_support::hash::HashMap<u32, f64>,
) -> Vec<(Line, f64)> {
    lines.iter().cloned().zip(block_weights(lines, frequencies)).collect()
}

/// [`weighted`]'s weights alone: the price reads the lines it holds, not a copy
/// of each (a `String` per line, 36k in switch_jump_table -O2).
fn block_weights(
    lines: &[Line],
    frequencies: &llrm_support::hash::HashMap<u32, f64>,
) -> Vec<f64> {
    // blocks: the entry (before the first label) and one per `L<fn>_<id>`
    let mut starts = vec![0usize];
    let mut ids: Vec<Option<u32>> = vec![None];
    for (at, line) in lines.iter().enumerate() {
        if let Line::Label(name) = line {
            if let Some(id) = block_of(name) {
                starts.push(at);
                ids.push(Some(id));
            }
        }
    }
    let count = starts.len();
    let end = |block: usize| starts.get(block + 1).copied().unwrap_or(lines.len());
    let index_of: llrm_support::hash::HashMap<u32, usize> =
        ids.iter().enumerate().filter_map(|(block, id)| id.map(|id| (id, block))).collect();
    // successors of each block: the global labels it jumps to, and the next
    // block when it can fall through
    let mut succs: Vec<Vec<usize>> = vec![Vec::new(); count];
    for block in 0..count {
        let mut falls = true;
        for line in &lines[starts[block]..end(block)] {
            let Line::Inst(text) = line else { continue };
            let (mnemonic, rest) = text.split_once(' ').unwrap_or((text.as_str(), ""));
            let target = rest.rsplit(',').next().unwrap_or("").trim();
            falls = true;
            match mnemonic {
                "jp" | "jr" | "djnz" => {
                    let conditional = rest.contains(',') || mnemonic == "djnz";
                    if let Some(&to) = block_of(target).and_then(|id| index_of.get(&id)) {
                        if !succs[block].contains(&to) {
                            succs[block].push(to);
                        }
                    }
                    if !conditional {
                        falls = false;
                    }
                }
                "ret" if rest.is_empty() => falls = false,
                "halt" => falls = false,
                _ => {}
            }
        }
        if falls && block + 1 < count && !succs[block].contains(&(block + 1)) {
            succs[block].push(block + 1);
        }
    }
    let mut preds: Vec<Vec<usize>> = vec![Vec::new(); count];
    for (block, to) in succs.iter().enumerate() {
        for &s in to {
            preds[s].push(block);
        }
    }
    let known: Vec<Option<f64>> = ids
        .iter()
        .enumerate()
        .map(|(block, id)| if block == 0 { Some(1.0) } else { id.and_then(|id| frequencies.get(&id).copied()) })
        .collect();
    let mut freq: Vec<f64> = known.iter().map(|one| one.unwrap_or(0.0)).collect();
    for _ in 0..4 {
        for u in 0..count {
            if known[u].is_some() {
                continue;
            }
            let mut total = 0.0;
            for &p in &preds[u] {
                let sides = &succs[p];
                total += if sides.len() == 1 {
                    freq[p]
                } else {
                    // a side that is known and entered only from here takes its
                    // own frequency; the rest of the
                    // block's is shared by the others
                    let (mut taken, mut open) = (0.0, 0usize);
                    for &s in sides {
                        if known[s].is_some() && preds[s].len() == 1 {
                            taken += freq[s];
                        } else {
                            open += 1;
                        }
                    }
                    let share = (freq[p] - taken).max(0.0) / open.max(1) as f64;
                    share
                };
            }
            // no way in (unreachable, or only a back edge not yet worked out):
            // the block before it
            freq[u] = if preds[u].is_empty() { freq[u - 1] } else { total };
        }
    }
    let mut out = Vec::with_capacity(lines.len());
    let mut block = 0;
    for at in 0..lines.len() {
        while block + 1 < count && starts[block + 1] <= at {
            block += 1;
        }
        out.push(freq[block]);
    }
    out
}

/// [`price_emitted`]'s measure: bytes, and the clocks of each instruction times
/// the frequency of its block (the entry's is 1), what two variants of one
/// function are compared by. DEVIATE Z80-BLOCK-WEIGHT (owner z80, exit
/// 2027-03-28: `MachineBlockFrequencyInfo` over the machine function; measured
/// 2026-12-28, 157 programs: with every block weighing 1, -14 B and +102824 T
/// at O2, rep_count +14.5%): the frequencies are of the IR, and the machine
/// blocks of this stage take them by block id.
pub fn price_in_loops(lines: &[Line]) -> (u32, u64) {
    let weights = FREQUENCIES.with(|one| block_weights(lines, &one.borrow()));
    let (mut bytes, mut clocks) = (0, 0.0);
    let trips = local_loop_trips(lines);
    let mut before: Vec<&str> = Vec::new();
    for ((line, weight), trips) in lines.iter().zip(&weights).zip(&trips) {
        let Line::Inst(text) = line else {
            before.clear();
            continue;
        };
        let cost = text_cost(text).map_or((2, 8), |cost| (cost.bytes, cost.taken));
        bytes += cost.0;
        // the routine a call reaches runs too (`runtime_size::routine_clocks`:
        // `__mulsi3` is 120 T a multiplier bit)
        clocks += (f64::from(cost.1) + f64::from(crate::runtime_size::routine_clocks(text, &before))) * weight * trips;
        before.push(text);
    }
    (bytes, clocks.round() as u64)
}

/// How often each line runs per pass of the block it is in: the typical shift
/// count for a line inside a loop of an expansion (a numeric local label, `N$`,
/// jumped back to: the 64-bit shift loop, `WSHIFT`), 1 for the rest.
/// The IR loops are weighted by their blocks' frequencies ([`weighted`]); an
/// expansion's own loop has no block.
fn local_loop_trips(lines: &[Line]) -> Vec<f64> {
    let local = |name: &str| name.strip_suffix('$').is_some_and(|digits| digits.bytes().all(|b| b.is_ascii_digit()));
    let mut trips = vec![1.0; lines.len()];
    for (at, line) in lines.iter().enumerate() {
        let Line::Inst(text) = line else { continue };
        let (mnemonic, rest) = text.split_once(' ').unwrap_or((text.as_str(), ""));
        if !matches!(mnemonic, "jp" | "jr" | "djnz") {
            continue;
        }
        let target = rest.rsplit(',').next().unwrap_or("").trim();
        if !local(target) {
            continue;
        }
        let Some(head) = lines[..at].iter().rposition(|line| matches!(line, Line::Label(name) if name == target))
        else {
            continue;
        };
        for one in &mut trips[head..=at] {
            *one = f64::from(crate::runtime_size::TYPICAL_WIDE_SHIFT);
        }
    }
    trips
}

/// [`price_in_loops`] of the lines as emitted: after branch relaxation, which
/// fuses `dec b; jr nz` into `djnz` (2 B, 13 T for 3 B, 16 T) only with the
/// counter in `b`. Priced before it, a counter in `c` cost the same as one in
/// `b`, and the pick took the allocation 3 T a trip slower (byval_struct -O1:
/// +83 T for -1 B).
pub fn price_emitted(lines: &[Line]) -> (u32, u64) {
    price_finished(lines.to_vec())
}

/// [`price_emitted`] of lines nothing else needs.
pub fn price_finished(lines: Vec<Line>) -> (u32, u64) {
    price_in_loops(&relax(lines))
}

/// [`price_emitted`] with the functions its lines call: each by name with how
/// often it runs for one entry of this function (the frequency of the block the
/// call is in, and the trips of a loop of an expansion). A call to a runtime
/// routine (`__mulsi3`) is priced by [`price_in_loops`] already; the callees
/// named here are the module's own, whose clocks the caller does not hold.
pub fn price_emitted_calls(lines: &[Line]) -> ((u32, u64), Vec<(String, f64)>) {
    let lines = relax(lines.to_vec());
    let price = price_in_loops(&lines);
    let weights = FREQUENCIES.with(|one| block_weights(&lines, &one.borrow()));
    let trips = local_loop_trips(&lines);
    let mut calls = Vec::new();
    for ((line, weight), trips) in lines.iter().zip(&weights).zip(&trips) {
        let Line::Inst(text) = line else { continue };
        let call = crate::runtime_size::split_note(text).0;
        let Some(name) = call.strip_prefix("call ").or_else(|| call.strip_prefix("jp ")) else { continue };
        let name = name.trim();
        if name.starts_with('_') && !name.starts_with("__") {
            calls.push((name.to_owned(), weight * trips));
        }
    }
    (price, calls)
}

/// The bytes of one printed line, jumps being the three-byte form.
fn bytes_of(line: &Line) -> u32 {
    let Line::Inst(text) = line else { return 0 };
    text_cost(text)
        // a form the table lacks: longer than any estimate
        .map_or(4, |cost| cost.bytes)
}

/// One logical shift step of byte register `to`.
fn plain_byte_shift(
    left: bool,
    to: &str,
) -> String {
    match (left, to) {
        (true, "a") => "add a, a".to_owned(),
        (true, _) => format!("sla {to}"),
        (false, _) => format!("srl {to}"),
    }
}

/// `src` shifted logically by `count` into `dst` through `a`: rotate round the
/// shorter way, then mask (`rrca` x3, `and #224` for `<< 5`); with the bytes
/// and clocks of the sequence.
fn rotated_byte_shift(
    left: bool,
    src: &str,
    dst: &str,
    count: u32,
) -> (Vec<String>, u32, u32) {
    let (rotate, turns) = match (count <= 4, left) {
        (true, true) | (false, false) => ("rlca", if count <= 4 { count } else { 8 - count }),
        _ => ("rrca", if count <= 4 { count } else { 8 - count }),
    };
    let mask = if left { (0xFFu32 << count) & 0xFF } else { 0xFFu32 >> count };
    let mut lines = Vec::new();
    if src != "a" {
        lines.push(format!("ld a, {src}"));
    }
    lines.extend(std::iter::repeat_n(rotate.to_owned(), turns as usize));
    lines.push(format!("and a, #{mask}"));
    if dst != "a" {
        lines.push(format!("ld {dst}, a"));
    }
    let loads = u32::from(src != "a") + u32::from(dst != "a");
    (lines, loads + turns + 2, 4 * loads + 4 * turns + 7)
}

/// The label a `jp` names, and its condition if it has one.
fn jump_of(text: &str) -> Option<(Option<&str>, &str)> {
    let rest = text.strip_prefix("jp ")?;
    match split_operands(rest) {
        Some((cc, label)) => Some((Some(cc), label)),
        None => Some((None, rest)),
    }
}

/// Branch relaxation: a `jp` whose target `jr` reaches (two bytes) becomes one,
/// and `dec b; jr nz` becomes `djnz`. Every jump starts long; one made short
/// brings others within reach, so the layout is judged again until none is.
/// A size is never under the assembler's, so what is short here is short there,
/// and the lines relaxed again stay as they are: the price of the emitted lines
/// is the price they were chosen by.
///
/// `jr` is slower taken (12 T against 10) and faster not taken (7 against 10):
/// bytes come first at every level.
pub fn relax(lines: Vec<Line>) -> Vec<Line> {
    /// The bytes of a `jr` or `djnz`, and how far from its end it reaches.
    const SHORT: i64 = 2;
    const REACH: std::ops::RangeInclusive<i64> = -128..=127;
    let jumps: Vec<Option<(Option<&str>, &str)>> = lines
        .iter()
        .map(|line| match line {
            Line::Inst(text) => {
                jump_of(text).filter(|(cc, _)| cc.is_none_or(|cc| matches!(cc, "nz" | "z" | "nc" | "c")))
            }
            _ => None,
        })
        .collect();
    let mut short = vec![false; lines.len()];
    let sizes: Vec<i64> = lines.iter().map(|line| i64::from(bytes_of(line))).collect();
    loop {
        let mut at = 0;
        let mut starts = Vec::with_capacity(lines.len());
        let mut labels = llrm_support::hash::HashMap::default();
        for ((line, &size), &short) in lines.iter().zip(&sizes).zip(&short) {
            starts.push(at);
            if let Line::Label(name) = line {
                labels.insert(name.as_str(), at);
            }
            at += if short { SHORT } else { size };
        }
        let mut moved = false;
        for ((jump, short), start) in jumps.iter().zip(&mut short).zip(starts) {
            let Some(&target) = jump.filter(|_| !*short).and_then(|(_, label)| labels.get(label)) else { continue };
            // a target ahead is a byte nearer once the jump is short
            let target = target - i64::from(target > start);
            *short = REACH.contains(&(target - (start + SHORT)));
            moved |= *short;
        }
        if !moved {
            break;
        }
    }
    let relaxed: Vec<Option<(Option<String>, String)>> = jumps
        .into_iter()
        .zip(short)
        .map(|(jump, short)| jump.filter(|_| short).map(|(cc, label)| (cc.map(str::to_owned), label.to_owned())))
        .collect();
    let mut out: Vec<Line> = Vec::with_capacity(lines.len());
    for (line, relaxed) in lines.into_iter().zip(relaxed) {
        match relaxed {
            Some((cc, label)) => {
                // `dec b; jr nz, L` is `djnz L`, also past instructions that
                // neither touch the flags nor use b; a row
                // between does not part them
                let counter = (cc.as_deref() == Some("nz"))
                    .then(|| {
                        out.iter().rposition(|line| match line {
                            Line::Inst(text) => text == "dec b" || !flag_and_b_free(text),
                            Line::Loc(_) => false,
                            _ => true,
                        })
                    })
                    .flatten()
                    .filter(|&at| matches!(&out[at], Line::Inst(last) if last == "dec b"));
                if let Some(at) = counter {
                    out.remove(at);
                    out.push(Line::Inst(format!("djnz {label}")));
                } else {
                    out.push(Line::Inst(match cc {
                        Some(cc) => format!("jr {cc}, {label}"),
                        None => format!("jr {label}"),
                    }));
                }
            }
            None => out.push(line),
        }
    }
    out
}

/// Whether `text` leaves the flags alone and does not read or write `b`: a
/// load (`ld` sets no flag) or a 16-bit `inc`/`dec` (neither does), so a
/// `dec b` before it may move behind it.
fn flag_and_b_free(text: &str) -> bool {
    let (mnemonic, operands) = text.split_once(' ').unwrap_or((text, ""));
    let names_b = |operand: &str| {
        let bare = operand.trim_matches(|c| c == '(' || c == ')');
        bare == "b" || bare == "bc"
    };
    match mnemonic {
        "ld" => !operands.split(", ").any(names_b),
        "inc" | "dec" => matches!(operands, "hl" | "de" | "ix" | "iy"),
        _ => false,
    }
}

// The stack arguments of a call, all words in a register pair, are pushed in
// place of reserving the area with `push bc` and storing into it: `ld hl, #0;
// push hl` is 4 B where `push bc; ld hl, #0; ld -32(ix), l; ld -31(ix), h`
// is 10. This is `X86CallFrameOptimization::collectCallInfo` and
// `adjustCallSequence`: the stores of one call cover the area once, nothing
// else in the sequence stores to the stack or touches it, and the pushes run
// from the top word down. SP moves per call here, so there is no reserved
// call frame: the pin's `isProfitable` answers true (`CannotReserveFrame`)
// and every legal frame converts.
//
// DEVIATE Z80-ARGPUSH (owner z80, exit 2027-03-13): the pin runs on
// virtual registers and puts every push at the call, bailing when an
// instruction defines a register an earlier store
// read (`classifyInstruction`). This runs after allocation, where the
// argument registers are loaded between the stores and the call, so a push
// stands at its store, or behind the push above it when that comes later:
// the same legality (no def of the stored register in between), the least
// motion.
//
// <https://github.com/llvm/llvm-project/blob/29eff20316/llvm/lib/Target/X86/X86CallFrameOptimization.cpp#L358>
thread_local! {
    /// Instructions `push_arguments` went over to rewrite a call frame, since
    /// the last [`take_push_span`].
    static PUSH_SPAN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The instructions `push_arguments` rewrote on this thread since the last
/// call.
pub fn take_push_span() -> usize {
    PUSH_SPAN.with(|one| one.replace(0))
}

fn push_arguments(
    function: &mut MFunction,
    assignment: &Assignment,
    below_ix: Option<i64>,
) {
    let entry = call_bytes_at_entry(function);
    for (index, block) in function.blocks.iter_mut().enumerate() {
        let mut at = 0;
        while at < block.insts.len() {
            let Kind::Op("ADJCALLSTACKDOWN") = block.insts[at].kind else {
                at += 1;
                continue;
            };
            let Some(places) = push_places(&block.insts, at, assignment) else {
                at += 1;
                continue;
            };
            let stores: Vec<usize> = places.iter().map(|&(store, _)| store).collect();
            let bytes_first = BYTES_FIRST.with(std::cell::Cell::get);
            let below = below_ix.map(|below| below + entry[index].1);
            if let Some(stored) = below.and_then(|below| {
                crate::spilled_args::store_spilled(&block.insts, at, &stores, assignment, bytes_first, below)
            }) {
                block.insts = stored;
                at += 1;
                continue;
            }
            // only the span from the frame's opening to the last push's place
            // changes: a block of many calls was rebuilt whole for
            // each (straight-line code of 400 calls: a quarter of the compile)
            let last = places.iter().map(|&(_, after)| after).max().unwrap_or(at);
            let mut pushes: Vec<Vec<Inst>> = vec![Vec::new(); last - at + 1];
            let mut stores = vec![false; last - at + 1];
            for (store, after) in places {
                let mut push = block.insts[store].clone();
                push.kind = Kind::Op("PUSHARG");
                push.operands.truncate(1);
                stores[store - at] = true;
                pushes[after - at].push(push);
            }
            PUSH_SPAN.with(|one| one.set(one.get() + last - at + 1));
            let mut span = Vec::new();
            for (offset, inst) in block.insts[at..=last].iter().enumerate() {
                if offset != 0 && !stores[offset] {
                    span.push(inst.clone());
                }
                span.append(&mut pushes[offset]);
            }
            block.insts.splice(at..=last, span);
        }
    }
}

/// For the call frame opened at `open`, the stores that become pushes, top
/// word first, each with the instruction it goes behind; `None` when the
/// frame cannot be pushed.
fn push_places(
    insts: &[Inst],
    open: usize,
    assignment: &Assignment,
) -> Option<Vec<(usize, usize)>> {
    let Some(Operand::Imm(bytes @ 2..)) = insts[open].operands.first().cloned() else { return None };
    let physical = |register: Reg| match register {
        Reg::Phys(id) => id,
        Reg::Virt(v) => assignment.0[v as usize],
    };
    let source = |inst: &Inst| match inst.operands.first() {
        Some(Operand::Use(register)) => {
            let register = physical(*register);
            [reg::BC, reg::DE, reg::HL].into_iter().find(|pair| register == *pair)
        }
        _ => None,
    };
    // stores by word, `(instruction, pair)`
    let mut words: Vec<Option<(usize, RegId)>> = vec![None; usize::try_from(bytes / 2).ok()?];
    let mut end = open + 1;
    while end < insts.len() && !insts[end].call {
        let inst = &insts[end];
        match inst.kind {
            Kind::Op("STSP16") => {
                let Some(Operand::Imm(offset)) = inst.operands.get(1) else { return None };
                let word = usize::try_from(offset / 2).ok().filter(|_| offset % 2 == 0)?;
                let slot = words.get_mut(word)?;
                if slot.is_some() {
                    return None;
                }
                *slot = Some((end, source(inst)?));
            }
            Kind::Op("STSP8" | "ADJCALLSTACKDOWN" | "ADJCALLSTACKUP" | "PUSHP" | "POPP" | "PEEKP") => return None,
            _ => {}
        }
        end += 1;
    }
    if bytes % 2 != 0 || end >= insts.len() {
        return None;
    }
    let mut places = Vec::with_capacity(words.len());
    let mut behind = 0;
    for word in words.into_iter().rev() {
        let (store, pair) = word?;
        behind = behind.max(store);
        let (lo, hi) = lanes(pair).ok()?;
        let clobbered = insts[store + 1..=behind]
            .iter()
            .any(
                |inst| inst.operands
                    .iter()
                    .any(
                        |operand| matches!(
                            operand,
                            Operand::Def(r) if [pair, lo, hi].contains(&physical(*r))
                        ),
                    ),
            );
        if clobbered {
            return None;
        }
        places.push((store, behind));
    }
    Some(places)
}

/// `call f; ret` is `jp f`: the callee returns to our caller with its result
/// in the registers ours would be returned in. Only a call that put nothing on
/// the stack (the caller cleans up after it).
fn tail_calls(function: &MFunction) -> MFunction {
    let mut function = function.clone();
    // The frame is gone when the callee runs, so a local whose address was
    // taken may be read by it; LLVM marks no such call `tail`. The address of a
    // variable-sized object is the stack pointer's.
    let escapes = moves_stack_pointer(&function)
        || function.blocks.iter().flat_map(|block| &block.insts).any(|inst| {
            inst.kind == Kind::Op("LEAFI")
                && matches!(
                    inst.operands.get(1),
                    Some(Operand::Frame(index)) if function.locals.iter().any(|&(local, ..)| local == *index)
                )
        });
    if escapes {
        return function;
    }
    // a block that ends in a call and falls into a block of only `ret` returns
    // as the call does: the shared return stands where its own `ret` did
    let falls_into_return: Vec<bool> = (0..function.blocks.len())
        .map(|at| {
            function
                .blocks
                .get(at + 1)
                .is_some_and(|next| matches!(&next.insts[..], [one] if one.kind == Kind::Op("RET")))
        })
        .collect();
    for (index, block) in function.blocks.iter_mut().enumerate() {
        let insts = &block.insts;
        let n = insts.len();
        let bare_adjust = |inst: &Inst| {
            matches!(inst.kind, Kind::Op("ADJCALLSTACKUP")) && matches!(inst.operands.first(), Some(Operand::Imm(0)))
        };
        let returns = n >= 1 && insts[n - 1].kind == Kind::Op("RET");
        // the end as it would stand with the `ret` the next block holds
        let falls = !returns && n >= 1 && falls_into_return[index] && (bare_adjust(&insts[n - 1]) || insts[n - 1].call);
        let end = n + usize::from(falls);
        if end >= 2 && (returns || falls) {
            // a block of only the bare adjust, falling into the return, has no
            // call before it
            let at = if bare_adjust(&insts[end - 2]) { end.checked_sub(3) } else { Some(end - 2) };
            if let Some(at) = at
                && at < n
                && insts[at].call
                && insts[at].kind == Kind::Op("CALL")
                && (at == end - 2 || at == end - 3)
            {
                let symbol = insts[at].operands.first().cloned();
                if let Some(symbol @ Operand::Symbol(..)) = symbol {
                    // the call's argument registers stay read: the copies that
                    // fill them are not dead
                    let mut operands = insts[at].operands.clone();
                    operands[0] = symbol;
                    let mut tail = Inst::new(Kind::Op("TAILCALL"), operands);
                    tail.terminator = true;
                    tail.barrier = true;
                    block.insts.truncate(at);
                    block.insts.push(tail);
                }
            }
        }
    }
    function
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Substring search for one register name built a searcher per call (74k in
    /// switch_jump_table -O2): the byte registers are the six one-letter names,
    /// as `len() == 1 && "bcdehl".contains(name)` had it.
    #[test]
    fn a_byte_register_is_one_of_six_letters() {
        let letters: Vec<char> = ('a'..='z').collect();
        let mut names = vec![String::new()];
        for &one in &letters {
            names.push(one.to_string());
            for &two in &letters {
                names.push(format!("{one}{two}"));
            }
        }
        for name in names {
            let old = name.len() == 1 && "bcdehl".contains(name.as_str());
            assert_eq!(is_byte_register(&name), old, "{name:?}");
        }
    }

    fn lines_of(text: &[&str]) -> Vec<Line> {
        text.iter()
            .map(|one| match one.strip_suffix(':') {
                Some(label) => Line::Label(label.to_owned()),
                None => Line::Inst((*one).to_owned()),
            })
            .collect()
    }

    /// The price read a copy of every line to weigh it (a `String` per line,
    /// 36k in switch_jump_table -O2): the weights alone are what `weighted`
    /// pairs with the lines, and a diamond's join takes what flows into it.
    #[test]
    fn the_block_weights_are_the_weights_of_the_weighted_lines() {
        let lines = lines_of(&["ld a, 1", "jp z, L0_1", "inc a", "jp L0_2", "L0_1:", "dec a", "L0_2:", "ret"]);
        let frequencies: llrm_support::hash::HashMap<u32, f64> = [(1, 0.25), (2, 1.0)].into_iter().collect();
        let weights = block_weights(&lines, &frequencies);
        let paired = weighted(&lines, &frequencies);
        assert_eq!(weights, paired.iter().map(|(_, weight)| *weight).collect::<Vec<_>>());
        assert_eq!(weights.len(), lines.len());
        assert!(weights.iter().any(|weight| *weight == 0.25), "the arm {weights:?}");
    }

    /// A byte load that a later load of the same register overwrites with
    /// nothing between that names it is dropped; one that is read first
    /// stays. The reload's text is built once per candidate, not once per
    /// line scanned (21k `format!` in switch_jump_table -O2).
    #[test]
    fn a_byte_load_overwritten_before_any_read_is_dropped() {
        let dropped = drop_overwritten_byte_stores(lines_of(&["and a, #248", "ld c, a", "or a, #5", "ld c, a"]));
        assert_eq!(dropped, lines_of(&["and a, #248", "or a, #5", "ld c, a"]));
        let read = lines_of(&["ld c, a", "ld b, c", "ld c, a"]);
        assert_eq!(drop_overwritten_byte_stores(read.clone()), read, "read before it is overwritten");
        let other = lines_of(&["ld c, a", "ld b, a", "ld e, a"]);
        assert_eq!(drop_overwritten_byte_stores(other.clone()), other, "other registers are not overwrites");
    }

    /// A `jp cc, L` to a block that is only a tail `jp SYMBOL` becomes `jp cc,
    /// SYMBOL` only where nothing else names `L`: the count of names is per
    /// label, counted through a `#` prefix and over operands.
    #[test]
    fn a_conditional_jump_to_a_lone_tail_jump_is_a_tail_jump_only_if_the_label_is_named_once() {
        let text = |named_twice: bool| {
            let mut lines = vec!["ret", "T:", "jp _far", "ld a, 1", "jp z, T"];
            if named_twice {
                lines.push("ld hl, #T");
            }
            lines
        };
        let once = conditional_tail_jumps(lines_of(&text(false)));
        assert!(once.contains(&Line::Inst("jp z, _far".into())), "named once: {once:?}");
        let twice = conditional_tail_jumps(lines_of(&text(true)));
        assert!(twice.contains(&Line::Inst("jp z, T".into())), "named twice: {twice:?}");
    }

    fn op(
        name: &'static str,
        operands: Vec<Operand>,
    ) -> Inst {
        Inst::new(Kind::Op(name), operands)
    }

    fn area(bytes: i64) -> Inst {
        op("ADJCALLSTACKDOWN", vec![Operand::Imm(bytes)])
    }

    fn store(
        pair: RegId,
        offset: i64,
    ) -> Inst {
        op("STSP16", vec![Operand::Use(Reg::Phys(pair)), Operand::Imm(offset)])
    }

    fn load(pair: RegId) -> Inst {
        op("LD16ri", vec![Operand::Def(Reg::Phys(pair)), Operand::Imm(7)])
    }

    fn call() -> Inst {
        let mut call = op("CALL", vec![Operand::Symbol("f".to_owned(), 0)]);
        call.call = true;
        call
    }

    /// A call with more than 16 B of stack arguments kept its reserve and
    /// its `ld (ix)` stores (`os_locals_between_pushes` at -Os: 9 B / 31 T a
    /// word where a push is 1 B / 11 T).
    #[test]
    fn an_area_over_sixteen_bytes_is_pushed() {
        let mut insts = vec![area(20)];
        for word in (0..10).rev() {
            insts.push(load(reg::BC));
            insts.push(store(reg::BC, 2 * word));
        }
        insts.push(call());
        let places = push_places(&insts, 0, &Assignment::default()).expect("pushed");
        assert_eq!(places.len(), 10);
        assert!(places.iter().all(|(store, behind)| store == behind));
    }

    /// Stores that arrive low word first push the high word first, behind the
    /// last of the two stores: the pin's pushes all stand at the call.
    #[test]
    fn stores_out_of_order_are_pushed_top_word_first() {
        let insts = vec![area(4), store(reg::BC, 0), store(reg::DE, 2), call()];
        assert_eq!(push_places(&insts, 0, &Assignment::default()), Some(vec![(2, 2), (1, 2)]));
    }

    /// Moving the low word's push behind the high word's would push the `bc`
    /// the load in between made, not the one stored.
    #[test]
    fn a_register_defined_before_its_push_keeps_the_stores() {
        let insts = vec![area(4), store(reg::BC, 0), load(reg::BC), store(reg::DE, 2), call()];
        assert_eq!(push_places(&insts, 0, &Assignment::default()), None);
        // in order, each push stands at its store and the load after it is
        // harmless
        let insts = vec![area(4), store(reg::DE, 2), store(reg::BC, 0), load(reg::BC), call()];
        assert_eq!(push_places(&insts, 0, &Assignment::default()), Some(vec![(1, 1), (2, 2)]));
    }

    /// A word nothing stores, one stored twice, a byte store and a nested
    /// call frame leave the reserve as it is.
    #[test]
    fn a_frame_that_is_not_filled_once_keeps_the_stores() {
        let a = Assignment::default();
        assert_eq!(push_places(&[area(4), store(reg::BC, 2), call()], 0, &a), None);
        assert_eq!(
            push_places(&[area(4), store(reg::BC, 2), store(reg::DE, 2), store(reg::HL, 0), call()], 0, &a),
            None
        );
        let byte = op("STSP8", vec![Operand::Use(Reg::Phys(reg::A)), Operand::Imm(0)]);
        assert_eq!(push_places(&[area(2), byte, call()], 0, &a), None);
        assert_eq!(push_places(&[area(2), store(reg::BC, 0)], 0, &a), None);
    }

    /// The 64-bit shift loop (`WSHIFT`) is a loop of the expansion, not of the
    /// IR: its lines ran once in the price, so a shift by 30 bits read as
    /// one trip and the inline form beat the routine (shift_int64_variable -O2
    /// +57 B, +2.6M T).
    #[test]
    fn a_local_loop_of_an_expansion_is_priced_by_the_typical_count() {
        let loop_of = |back: &str| {
            vec![Line::Label("5$".to_owned()), Line::Inst("sla (hl)".to_owned()), Line::Inst(back.to_owned())]
        };
        let trips = u64::from(crate::runtime_size::TYPICAL_WIDE_SHIFT);
        assert_eq!(price_in_loops(&loop_of("djnz 5$")), (4, (15 + 13) * trips));
        // a forward jump to a local label is no loop
        let forward =
            vec![Line::Inst("jr z, 5$".to_owned()), Line::Inst("sla (hl)".to_owned()), Line::Label("5$".to_owned())];
        let alone = |text: &str| price_in_loops(&[Line::Inst(text.to_owned())]).1;
        assert_eq!(price_in_loops(&forward).1, alone("jr z, 5$") + alone("sla (hl)"));
    }

    /// `push hl`, `pop hl`, `dec hl` and the `(hl)` rotates had no row, so each
    /// was priced as an unknown form (2 B, 8 T): the 64-bit shift loop
    /// (seven `rl (hl)` at 15 T) read as 56 T a trip less than it runs, and the
    /// inline form won call_cleanup_keeps_pair and shift_int64_variable -O2
    /// (+57 B, +2.6M T) against the routine.
    #[test]
    fn the_hl_stack_and_memory_rotate_forms_are_priced_from_the_table() {
        for (text, bytes, clocks) in [
            ("push hl", 1, 11),
            ("pop hl", 1, 10),
            ("dec hl", 1, 6),
            ("rl (hl)", 2, 15),
            ("rr (hl)", 2, 15),
            ("srl (hl)", 2, 15),
            ("sra (hl)", 2, 15),
        ] {
            assert_eq!(price(&[Line::Inst(text.to_owned())]), (bytes, clocks), "{text}");
        }
    }

    /// `form` spelled a register copy `ld b;b`, a key the table lacks, so
    /// every copy was priced as an unknown form (2 B, 8 T) instead of
    /// 1 B, 4 T, and the choice between allocations over-counted copies.
    #[test]
    fn a_register_copy_is_priced_from_the_table() {
        for text in ["ld a, b", "ld h, l", "ld b, b"] {
            assert_eq!(price(&[Line::Inst(text.to_owned())]), (1, 4), "{text}");
        }
        // a store of a register keeps its own key
        assert_eq!(price(&[Line::Inst("ld (hl), b".to_owned())]), (1, 7));
    }

    /// A `ret` behind `ret z` that nothing names was printed: 1 B dead, and
    /// the price of the variant that had it was 6 T too high.
    #[test]
    fn code_after_a_return_that_nothing_names_is_dropped() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let label = |name: &str| Line::Label(name.to_owned());
        let lines = vec![
            inst("ret z"),
            inst("jr L1"),
            label("L2"),
            inst("ret"),
            label("L3"),
            inst("ret"),
            label("L1"),
            inst("ld a, b"),
            inst("ret"),
        ];
        let kept = drop_unreachable(lines);
        assert_eq!(kept, vec![inst("ret z"), inst("jr L1"), label("L1"), inst("ld a, b"), inst("ret")]);
    }

    /// A price prints the function and throws the lines away. Each line was
    /// copied by `drop_unreachable` and again by `relax`.
    /// `jump`, `bytes` of `nop` and the label it names, or the label first.
    fn jump_over(
        jump: &str,
        bytes: usize,
        ahead: bool,
    ) -> Vec<Line> {
        let nops = std::iter::repeat_n(Line::Inst("nop".to_owned()), bytes);
        let (jump, label) = (Line::Inst(jump.to_owned()), Line::Label("L0_1".to_owned()));
        if ahead {
            std::iter::once(jump).chain(nops).chain([label]).collect()
        } else {
            std::iter::once(label).chain(nops).chain([jump]).collect()
        }
    }

    /// The reach was taken as 100 bytes, and an unconditional `jp` in a loop
    /// stayed at the speed levels: 493 jumps of the corpus at -O2 were a byte
    /// longer than they had to be (div_constants_long 95).
    #[test]
    fn a_jump_is_short_as_far_as_jr_reaches() {
        let short = |jump, bytes, ahead| {
            relax(jump_over(jump, bytes, ahead))
                .iter()
                .any(|line| matches!(line, Line::Inst(text) if text.starts_with("jr ")))
        };
        for jump in ["jp L0_1", "jp nz, L0_1"] {
            assert!(short(jump, 127, true) && !short(jump, 128, true), "{jump} ahead");
            assert!(short(jump, 126, false) && !short(jump, 127, false), "{jump} back");
        }
        assert!(!short("jp po, L0_1", 1, true), "jr has no parity condition");
    }

    /// Reach was judged once with every jump long, and the price relaxed the
    /// lines a second time: sum_nonzero -Oz was priced 159 B and emitted 160.
    #[test]
    fn the_lines_relaxed_again_are_the_same() {
        // the inner jump, made short, brings the outer one's target within
        // reach
        let mut lines = jump_over("jp z, L0_1", 125, true);
        lines.insert(1, Line::Inst("jp nz, L0_2".to_owned()));
        lines.insert(4, Line::Label("L0_2".to_owned()));
        let once = relax(lines);
        assert!(once.iter().all(|line| !matches!(line, Line::Inst(text) if text.starts_with("jp"))), "{once:?}");
        assert_eq!(relax(once.clone()), once);
    }

    #[test]
    fn a_line_no_pass_changes_is_not_copied() {
        let lines = || {
            ["ld a, b", "jp nz, L0_1", "ld c, a", "ret"]
                .map(|text| Line::Inst(text.to_owned()))
                .into_iter()
                .chain([Line::Label("L0_1".to_owned()), Line::Inst("ret".to_owned())])
                .collect::<Vec<_>>()
        };
        let text = |lines: &[Line]| match &lines[2] {
            Line::Inst(text) => (text.clone(), text.as_ptr()),
            other => panic!("{other:?}"),
        };
        for (what, pass) in [("drop_unreachable", drop_unreachable as fn(_) -> _), ("relax", relax), ("tidy", tidy)] {
            let before = lines();
            let first = text(&before);
            assert_eq!(text(&pass(before)), first, "{what}");
        }
    }

    /// The passes over the printed lines set up a substring search for each
    /// line and looked every word of the function up: 13% of a compile.
    #[test]
    fn tidying_a_line_takes_few_instructions() {
        const LINES: usize = 4_000;
        // a debug build counts 16,904 (2026-12-25) and counted 29,607
        const BUDGET: u64 = 22_000;
        let lines: Vec<Line> = (0..LINES)
            .map(|at| match at % 8 {
                0 => Line::Label(format!("L0_{at}")),
                1 => Line::Inst("ld l, -4(ix)".to_owned()),
                2 => Line::Inst("ld h, -3(ix)".to_owned()),
                3 => Line::Inst("add hl, bc".to_owned()),
                4 => Line::Inst("ld -4(ix), l".to_owned()),
                5 => Line::Inst("ld c, a".to_owned()),
                6 => Line::Inst("push de".to_owned()),
                _ => Line::Inst(format!("jp nz, L0_{}", at - 7)),
            })
            .collect();
        let (kept, spent) = llrm_support::debug::work_of(|| tidy(lines));
        let each = spent / LINES as u64;
        assert_eq!(kept.len(), LINES);
        assert!(each <= BUDGET, "{each} instructions a line, budget {BUDGET}");
    }

    /// `dec hl; ...; inc hl` round lines that do not name the pair was kept:
    /// the copy loop of loop_fusion -O3 ran 15 instructions a trip.
    #[test]
    fn a_step_is_undone_across_lines_that_leave_the_pair_alone() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let kept = cancel_steps(vec![inst("dec hl"), inst("ld -2(ix), c"), inst("inc hl")]);
        assert_eq!(kept, vec![inst("ld -2(ix), c")]);
        let kept = cancel_steps(vec![inst("dec hl"), inst("ld (hl), d"), inst("inc hl")]);
        assert_eq!(kept.len(), 3, "a store through the pointer reads it: {kept:?}");
    }

    /// `and a, #248; ld c, a; or a, #5; ld c, a` (a volatile long's bit field
    /// store) wrote `c` twice; the first write is never read.
    #[test]
    fn a_byte_store_overwritten_before_any_read_is_dropped() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let kept =
            drop_overwritten_byte_stores(vec![inst("and a, #248"), inst("ld c, a"), inst("or a, #5"), inst("ld c, a")]);
        assert_eq!(kept, vec![inst("and a, #248"), inst("or a, #5"), inst("ld c, a")]);
        for between in ["add hl, bc", "ld (bc), a", "call _f", "jr nz, 1$", "ld b, c"] {
            let lines = vec![inst("ld c, a"), inst(between), inst("ld c, a")];
            assert_eq!(drop_overwritten_byte_stores(lines.clone()), lines, "{between} reads c");
        }
        let lines = vec![inst("ld c, a"), Line::Label("L".to_owned()), inst("ld c, a")];
        assert_eq!(drop_overwritten_byte_stores(lines.clone()), lines, "a label may be entered from elsewhere");
        let lines = vec![inst("ld c, a"), inst("ld c, d"), inst("ld c, (hl)")];
        assert_eq!(
            drop_overwritten_byte_stores(lines),
            vec![inst("ld c, (hl)")],
            "each load is overwritten by the next"
        );
    }

    /// The copy of a word a signed compare keeps one byte of (`ld c, l; ld a,
    /// h; xor a, #128; ld b, a; sub a, #129`) stayed where no later load
    /// overwrote `bc`: switch_peeled_table -Os, once the loop no longer rebuilt
    /// it.
    #[test]
    fn a_byte_load_nothing_reads_before_the_block_ends_is_dropped() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let block = |live: &str| {
            let lines = vec![
                Line::Label("M".to_owned()),
                Line::Label("L".to_owned()),
                inst("ld c, l"),
                inst("ld a, h"),
                inst("xor a, #128"),
                inst("ld b, a"),
                inst("sub a, #129"),
                inst("jr nc, M"),
                inst(&format!("{LIVE_OUT}{live}")),
            ];
            drop_dead_byte_loads(lines).len()
        };
        assert_eq!(block("000000"), 6, "both loads of bc are dead");
        assert_eq!(block("110000"), 8, "bc is live after the block");
    }

    /// `ld l, c; ld h, b` before `jp _report` was dropped as dead: a jump to a
    /// label outside the function is a tail call, and the callee reads `hl`.
    #[test]
    fn a_load_a_tail_call_reads_is_kept() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let lines = vec![inst("ld l, c"), inst("ld h, b"), inst("jp _report"), inst(&format!("{LIVE_OUT}000000"))];
        assert_eq!(drop_dead_byte_loads(lines).len(), 3);
    }

    /// `ld l, a` before `jp (hl)` was dropped as a dead load: the indirect jump
    /// reads `hl`, and the pass read a jump as reading nothing of its own.
    /// switch_peeled_table -Os printed wrong results (the jump table's target
    /// was the pair's old low byte).
    #[test]
    fn a_load_the_indirect_jump_reads_is_kept() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let lines = vec![
            inst("ld a, (hl)"),
            inst("inc hl"),
            inst("ld h, (hl)"),
            inst("ld l, a"),
            inst("jp (hl)"),
            inst(&format!("{LIVE_OUT}000000")),
        ];
        assert_eq!(drop_dead_byte_loads(lines).len(), 5, "`ld l, a` feeds the jump");
    }

    /// `ld c, l ... ld a, c` of a signed compare (the low byte of the constant
    /// is not flipped, so the copy only passes `l` on): `ld a, l`, and the
    /// copy is dead.
    #[test]
    fn a_byte_copy_read_later_is_read_from_its_source() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let lines = vec![
            Line::Label("M".to_owned()),
            inst("ld c, l"),
            inst("ld a, h"),
            inst("xor a, #128"),
            inst("ld b, a"),
            inst("ld a, c"),
            inst("sub a, #2"),
            inst("ld a, b"),
            inst("sbc a, #128"),
            inst("jr c, M"),
            inst(&format!("{LIVE_OUT}000000")),
        ];
        let want = ["ld a, h", "xor a, #128", "ld b, a", "ld a, l", "sub a, #2", "ld a, b", "sbc a, #128", "jr c, M"];
        let mut expected = vec![Line::Label("M".to_owned())];
        expected.extend(want.map(inst));
        assert_eq!(tidy(lines), expected);
    }

    /// The copy is kept where the source is written before the read.
    #[test]
    fn a_byte_copy_is_not_forwarded_past_a_write_of_its_source() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let lines = vec![inst("ld c, l"), inst("ld l, #1"), inst("ld a, c"), inst(&format!("{LIVE_OUT}000000"))];
        assert_eq!(forward_byte_copies(lines.clone()), lines);
    }

    /// `ld c, a; ld b, a; ex de, hl; ld e, c; ld d, b; ret` returning `de`: the
    /// sign byte is read from `a`, and the copies nothing reads (the `ret`
    /// reads `de` alone) are dropped.
    #[test]
    fn a_sign_byte_copied_into_a_pair_is_read_from_the_accumulator() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let lines = vec![
            inst("ld a, d"),
            inst("add a, a"),
            inst("sbc a, a"),
            inst("ld c, a"),
            inst("ld b, a"),
            inst("ex de, hl"),
            inst("ld e, c"),
            inst("ld d, b"),
            inst(&format!("{RET_LIVE}001100")),
            inst("ret"),
            inst(&format!("{LIVE_OUT}000000")),
        ];
        let want = ["ld a, d", "add a, a", "sbc a, a", "ex de, hl", "ld e, a", "ld d, a", "ret"].map(inst).to_vec();
        assert_eq!(tidy(lines), want);
    }

    /// `ld l, c; ld h, b; ld l, h; ld h, #0` fuses to `ld l, b; ld h, #0`.
    /// Dropping the dead `ld l, c` first left `ld h, b; ld l, h; ld h, #0`
    /// (struct_with_i64 -O3: 1 B and 4 T more, 8 sites).
    #[test]
    fn a_dead_load_is_dropped_after_the_high_byte_forward_has_used_it() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let lines = vec![inst("ld l, c"), inst("ld h, b"), inst("ld l, h"), inst("ld h, #0")];
        assert_eq!(tidy(lines), vec![inst("ld l, b"), inst("ld h, #0")]);
    }

    /// `word >> 15` with `a` live kept the copy ahead of the shifts (`ld b, h;
    /// ld c, b; srl c` x7; `ld b, #0`, which `forward_high_bytes` cannot
    /// fuse): idioms -Oz +1 B and 24 T over `ld c, h; ld b, #0; srl c` x7.
    #[test]
    fn a_word_shifted_by_a_byte_and_more_clears_the_pair_next_to_the_copy() {
        let ir = "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n@g = global i16 0\n\
                  define i8 @f(i8 %a, i16 %x) {\n  %s = lshr i16 %x, 15\n  %t = add i16 %s, %x\n\
                  store volatile i16 %t, ptr @g\n  %r = add i8 %a, 1\n  ret i8 %r\n}\n";
        let out = crate::compile::text(ir, "f", 0, &crate::driver::Request::new(crate::driver::Level::Oz)).unwrap();
        assert!(out.contains("srl c") && !out.contains("ld c, b\n\tsrl"), "{out}");
    }

    /// `xor a, b; ld b, a; ld c, l; ld a, b; rrca; ld c, e` lost its dead
    /// middle load and kept `ld b, a; ld a, b` (div_constants_long -O2: 42
    /// bytes of `ld a, r` after `ld r, a`; the copy through `a` of a byte just
    /// stored from it).
    #[test]
    fn a_byte_loaded_back_into_the_accumulator_it_came_from_is_not_loaded() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let lines = ["xor a, b", "ld b, a", "ld c, l", "ld a, b", "rrca", "ld c, e"].map(inst).to_vec();
        assert_eq!(tidy(lines), ["xor a, b", "ld b, a", "rrca", "ld c, e"].map(inst).to_vec());
        let lines = ["ld a, d", "ld d, a", "ld (hl), a"].map(inst).to_vec();
        assert_eq!(tidy(lines), ["ld a, d", "ld (hl), a"].map(inst).to_vec());
        let lines = ["ld b, a", "ld a, (hl)", "ld a, b"].map(inst).to_vec();
        assert_eq!(tidy(lines.clone()), lines, "a memory cell may be volatile");
    }

    /// `ld l, e; ld h, d; ld a, h; ...; ld l, a; ld h, #0` (a word's high byte
    /// shifted through `a`) read the copy `h` of `d`: the copies were dead
    /// (loop_interchange -O2: +1 B and 9,216 T over `ld l, d; ld h, #0; srl l`
    /// x3).
    #[test]
    fn a_byte_read_through_a_copy_reads_the_source() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let lines = ["ld l, e", "ld h, d", "ld a, h", "rrca", "and a, #31", "ld l, a", "ld h, #0"].map(inst).to_vec();
        assert_eq!(tidy(lines), ["ld a, d", "rrca", "and a, #31", "ld l, a", "ld h, #0"].map(inst).to_vec());
    }

    /// A pair stored to its slot and reloaded after lines that leave it alone
    /// was loaded again (loop_fusion -O3: 4 B and 34 T a trip).
    #[test]
    fn a_reload_of_what_was_just_stored_is_not_printed() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let stores = vec![("-2(ix)".to_owned(), "c".to_owned()), ("-1(ix)".to_owned(), "b".to_owned())];
        let out = vec![inst("ld -2(ix), c"), inst("ld -1(ix), b"), inst("inc hl"), inst("inc de")];
        assert!(held_since_stored(&out, &stores));
        let out = vec![inst("ld -2(ix), c"), inst("ld -1(ix), b"), inst("add hl, bc")];
        assert!(!held_since_stored(&out, &stores), "bc is read, not changed, but stays out of the proof");
        let out = vec![inst("ld -2(ix), c"), inst("ld -1(ix), b"), inst("ld c, 5")];
        assert!(!held_since_stored(&out, &stores));
        let out = vec![inst("ld -2(ix), c"), inst("ld -1(ix), b"), inst("call _f")];
        assert!(!held_since_stored(&out, &stores));
    }

    /// A pair copied, its high byte read from the copy and widened was four
    /// loads (switch_table_holes -Os: 5 B over the allocation before).
    #[test]
    fn the_high_byte_of_a_copied_pair_is_read_from_the_source() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let lines = vec![inst("ld c, l"), inst("ld b, h"), inst("ld c, b"), inst("ld b, #0")];
        assert_eq!(forward_high_bytes(lines), vec![inst("ld c, h"), inst("ld b, #0")]);
        // the copy read again is kept
        let lines = vec![inst("ld c, l"), inst("ld b, h"), inst("ld c, b"), inst("ld b, #0"), inst("add hl, bc")];
        assert_eq!(forward_high_bytes(lines).len(), 3);
    }

    /// A loop with two jumps back to its head was counted as two nested loops,
    /// 8 times too heavy: lz4 -O2 priced a candidate with 40% fewer real
    /// clocks as 40% dearer. Blocks are weighted by the IR frequencies since
    /// then (Z80-BLOCK-WEIGHT): the head's frequency applies once, however many
    /// jumps return to it.
    #[test]
    fn a_loop_with_two_jumps_back_is_weighted_once() {
        let inst = |text: &str| Line::Inst(text.to_owned());
        let lines = vec![Line::Label("L1_1".into()), inst("ld a, b"), inst("jr nz, L1_1"), inst("jr z, L1_1")];
        set_frequencies(&[(1, 8.0)]);
        let priced = price_in_loops(&lines).1;
        set_frequencies(&[]);
        assert_eq!(priced, price(&lines).1 as u64 * 8);
    }
}
