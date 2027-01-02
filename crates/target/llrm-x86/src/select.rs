//! MIR to machine bytes: the instructions this pass writes itself.
//!
//! Every encoding is iced's own `Instruction::with*`, so the same library's
//! answer. An error iced refuses (an immediate outside a `try`, an index out
//! of range) panics here.

use std::sync::LazyLock;

use iced_x86::{Code, Encoder, Instruction, MemoryOperand, Register, RepPrefixKind};
use llrm_lir::registers::RegId;
use llrm_lir::{self as ir, Loc, Operation, Semantics, Space};
use llrm_support::hash::IndexMap;

/// Real mode: what a size asked of an instruction no object holds yet is in.
pub const BITNESS: u32 = 16;

// The register file's own tables, not a copy of them.
pub use crate::registers::{AT_WIDTH, WIDTHS};

/// The bytes, and where a relocated displacement ended up inside them.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Emitted {
    pub code: Vec<u8>,
    pub displacement_at: Option<usize>,
    pub immediate_at: Option<usize>,
    /// Where each relocatable field landed, in the order the instructions
    /// were emitted.
    pub fields: Vec<usize>,
    /// Whether a displacement here can be a symbol at all.
    pub symbolic: bool,
}

impl Emitted {
    /// `Emitted(code)`, every other field at its default.
    pub fn new(code: Vec<u8>) -> Self {
        Self { code, displacement_at: None, immediate_at: None, fields: Vec::new(), symbolic: true }
    }

    /// Where this instruction's own relocatable field landed.
    pub fn relocated_at(&self) -> Option<usize> {
        if !self.fields.is_empty() {
            return Some(self.fields[0]);
        }
        if !self.symbolic {
            return None;
        }
        if self.displacement_at.is_some() { self.displacement_at } else { self.immediate_at }
    }

    /// Every field, however this was built.
    pub fn places(&self) -> Vec<usize> {
        if !self.fields.is_empty() {
            return self.fields.clone();
        }
        match self.relocated_at() {
            None => Vec::new(),
            Some(one) => vec![one],
        }
    }
}

/// A register, or a cell: Python's `Register_ | ir.Mem` parameters.
#[derive(Clone, Copy, Debug)]
pub enum RegisterOrCell<'a> {
    Reg(RegId),
    Mem(&'a ir::Mem),
}

/// Python's `dict[Register_, Register_]`.
pub type RegisterMap = IndexMap<RegId, RegId>;
/// Python's `held` dict: an SSA value to the register it was allocated.
pub type HeldMap = IndexMap<u32, RegId>;

/// `emit`'s `where`: one map for both sides, or `(into, outof)`.
#[derive(Clone, Copy, Debug)]
pub enum Where<'a> {
    One(&'a RegisterMap),
    Pair(&'a RegisterMap, &'a RegisterMap),
}

// Python iced's `Instruction.create_*`, which raise where Rust's `with*`
// returns `Err`. The `Err` text is the Python exception's.

/// The text is spelled here: std's `TryFromIntError` wording changed in 1.99.0
/// ("out of range integral type conversion attempted" to "number too large to
/// fit in target type") and sweep_07 compared it.
fn overflow(_: std::num::TryFromIntError) -> String {
    "out of range integral type conversion attempted".to_owned()
}

fn i32_of(value: i64) -> Result<i32, String> {
    i32::try_from(value).map_err(overflow)
}

fn create_reg(
    code: Code,
    register: RegId,
) -> Result<Instruction, String> {
    Instruction::with1(code, register.iced()).map_err(|error| error.to_string())
}

fn create_i32(
    code: Code,
    value: i64,
) -> Result<Instruction, String> {
    Instruction::with1(code, i32_of(value)?).map_err(|error| error.to_string())
}

fn create_u32(
    code: Code,
    value: i64,
) -> Result<Instruction, String> {
    let value = u32::try_from(value).map_err(overflow)?;
    Instruction::with1(code, value).map_err(|error| error.to_string())
}

fn create_mem(
    code: Code,
    memory: MemoryOperand,
) -> Result<Instruction, String> {
    Instruction::with1(code, memory).map_err(|error| error.to_string())
}

/// The form the pin writes for a register-to-register `op r, r`: the one whose
/// ModRM `r/m` field is the destination (`MOV32rr` is `89 /r`, `ADD32rr` `01
/// /r`, X86InstrMisc.td and X86InstrArithmetic.td), not iced's `op r, r/m`
/// (`8B`, `03`), the pin's `_REV` twin that only a disassembler reads. Same
/// length, same operands, other bytes.
fn pin_form(code: Code) -> Code {
    match code {
        Code::Mov_r8_rm8 => Code::Mov_rm8_r8,
        Code::Mov_r16_rm16 => Code::Mov_rm16_r16,
        Code::Mov_r32_rm32 => Code::Mov_rm32_r32,
        Code::Mov_r64_rm64 => Code::Mov_rm64_r64,
        Code::Add_r8_rm8 => Code::Add_rm8_r8,
        Code::Add_r16_rm16 => Code::Add_rm16_r16,
        Code::Add_r32_rm32 => Code::Add_rm32_r32,
        Code::Add_r64_rm64 => Code::Add_rm64_r64,
        Code::Or_r8_rm8 => Code::Or_rm8_r8,
        Code::Or_r16_rm16 => Code::Or_rm16_r16,
        Code::Or_r32_rm32 => Code::Or_rm32_r32,
        Code::Or_r64_rm64 => Code::Or_rm64_r64,
        Code::Adc_r8_rm8 => Code::Adc_rm8_r8,
        Code::Adc_r16_rm16 => Code::Adc_rm16_r16,
        Code::Adc_r32_rm32 => Code::Adc_rm32_r32,
        Code::Adc_r64_rm64 => Code::Adc_rm64_r64,
        Code::Sbb_r8_rm8 => Code::Sbb_rm8_r8,
        Code::Sbb_r16_rm16 => Code::Sbb_rm16_r16,
        Code::Sbb_r32_rm32 => Code::Sbb_rm32_r32,
        Code::Sbb_r64_rm64 => Code::Sbb_rm64_r64,
        Code::And_r8_rm8 => Code::And_rm8_r8,
        Code::And_r16_rm16 => Code::And_rm16_r16,
        Code::And_r32_rm32 => Code::And_rm32_r32,
        Code::And_r64_rm64 => Code::And_rm64_r64,
        Code::Sub_r8_rm8 => Code::Sub_rm8_r8,
        Code::Sub_r16_rm16 => Code::Sub_rm16_r16,
        Code::Sub_r32_rm32 => Code::Sub_rm32_r32,
        Code::Sub_r64_rm64 => Code::Sub_rm64_r64,
        Code::Xor_r8_rm8 => Code::Xor_rm8_r8,
        Code::Xor_r16_rm16 => Code::Xor_rm16_r16,
        Code::Xor_r32_rm32 => Code::Xor_rm32_r32,
        Code::Xor_r64_rm64 => Code::Xor_rm64_r64,
        Code::Cmp_r8_rm8 => Code::Cmp_rm8_r8,
        Code::Cmp_r16_rm16 => Code::Cmp_rm16_r16,
        Code::Cmp_r32_rm32 => Code::Cmp_rm32_r32,
        Code::Cmp_r64_rm64 => Code::Cmp_rm64_r64,
        other => other,
    }
}

/// Every `op r, r/m` code whose `op r/m, r` twin of the same width exists,
/// found by name: what `pin_form` must say, kept as its oracle.
#[cfg(test)]
fn twins_by_name() -> llrm_support::hash::HashMap<Code, Code> {
    let named: llrm_support::hash::HashMap<String, Code> =
        Code::values().map(|one| (format!("{one:?}"), one)).collect();
    let mut twins = llrm_support::hash::HashMap::default();
    for one in Code::values() {
        let name = format!("{one:?}");
        let Some((mnemonic, forms)) = name.split_once('_') else { continue };
        if !matches!(
            mnemonic,
            "Mov" | "Add" | "Or" | "Adc" | "Sbb" | "And" | "Sub" | "Xor" | "Cmp"
        ) {
            continue;
        }
        let Some((register, memory)) = forms.split_once('_') else { continue };
        let (Some(width), Some(other)) = (register.strip_prefix('r'), memory.strip_prefix("rm")) else { continue };
        if width == other && matches!(width, "8" | "16" | "32" | "64") {
            if let Some(twin) = named.get(&format!("{mnemonic}_rm{width}_r{width}")) {
                twins.insert(one, *twin);
            }
        }
    }
    twins
}

/// `pin_form` built its table at the first call by formatting the name of each
/// of iced's ~5000 codes (6.2 M Ir on memory_expansion). It is a match now: the
/// answer for every code is the by-name derivation's.
#[cfg(test)]
mod pin_form_tests {
    use super::*;

    #[test]
    fn pin_form_says_what_the_by_name_derivation_says_for_every_code() {
        let twins = twins_by_name();
        assert_eq!(twins.len(), 36, "nine mnemonics at four widths");
        for code in Code::values() {
            assert_eq!(pin_form(code), twins.get(&code).copied().unwrap_or(code), "{code:?}");
        }
    }
}

fn create_reg_reg(
    code: Code,
    one: RegId,
    other: RegId,
) -> Result<Instruction, String> {
    Instruction::with2(pin_form(code), one.iced(), other.iced()).map_err(|error| error.to_string())
}

fn create_reg_i32(
    code: Code,
    register: RegId,
    value: i64,
) -> Result<Instruction, String> {
    Instruction::with2(code, register.iced(), i32_of(value)?).map_err(|error| error.to_string())
}

fn create_reg_mem(
    code: Code,
    register: RegId,
    memory: MemoryOperand,
) -> Result<Instruction, String> {
    Instruction::with2(code, register.iced(), memory).map_err(|error| error.to_string())
}

fn create_mem_reg(
    code: Code,
    memory: MemoryOperand,
    register: RegId,
) -> Result<Instruction, String> {
    Instruction::with2(code, memory, register.iced()).map_err(|error| error.to_string())
}

fn create_mem_i32(
    code: Code,
    memory: MemoryOperand,
    value: i64,
) -> Result<Instruction, String> {
    Instruction::with2(code, memory, i32_of(value)?).map_err(|error| error.to_string())
}

fn create_reg_reg_reg(
    code: Code,
    one: RegId,
    two: RegId,
    three: RegId,
) -> Result<Instruction, String> {
    Instruction::with3(code, one.iced(), two.iced(), three.iced()).map_err(|error| error.to_string())
}

fn create_reg_reg_i32(
    code: Code,
    one: RegId,
    two: RegId,
    value: i64,
) -> Result<Instruction, String> {
    Instruction::with3(code, one.iced(), two.iced(), i32_of(value)?).map_err(|error| error.to_string())
}

fn create_mem_reg_i32(
    code: Code,
    memory: MemoryOperand,
    register: RegId,
    value: i64,
) -> Result<Instruction, String> {
    Instruction::with3(code, memory, register.iced(), i32_of(value)?).map_err(|error| error.to_string())
}

fn create_mem_reg_reg(
    code: Code,
    memory: MemoryOperand,
    one: RegId,
    two: RegId,
) -> Result<Instruction, String> {
    Instruction::with3(code, memory, one.iced(), two.iced()).map_err(|error| error.to_string())
}

fn create_reg_mem_i32(
    code: Code,
    one: RegId,
    memory: MemoryOperand,
    value: i64,
) -> Result<Instruction, String> {
    Instruction::with3(code, one.iced(), memory, i32_of(value)?).map_err(|error| error.to_string())
}

fn create_branch(
    code: Code,
    target: i64,
) -> Result<Instruction, String> {
    let target = u64::try_from(target).map_err(overflow)?;
    Instruction::with_branch(code, target).map_err(|error| error.to_string())
}

/// An exception Python does not catch.
fn raised<T>(made: Result<T, String>) -> T {
    made.unwrap_or_else(|error| panic!("{error}"))
}

/// A `bsf` marked `repeat` carries the `rep` prefix (the TZCNT encoding, which
/// older processors run as the same `bsf`); `bsr` has none.
fn scan_prefixed(
    what: &Semantics,
    mut instruction: Instruction,
) -> Instruction {
    instruction.set_has_repe_prefix(what.repeat);
    instruction
}

/// An instruction on a cell the processor runs as one atomic step carries
/// `lock` (X86InstrCompiler.td's `LOCK`).
fn locked(
    mut instruction: Instruction,
    lock: bool,
) -> Instruction {
    instruction.set_has_lock_prefix(lock);
    instruction
}

/// [`_assemble`] of `made` under `lock` where it says. The pin writes the
/// legacy prefixes in the order of `X86MCCodeEmitter::emitPrefixImpl`/
/// `emitOpcodePrefix`: segment, `rep`, `67`, `66`, `lock`; iced puts `lock`
/// first.
fn assembled_locked(
    made: Instruction,
    lock: bool,
    at: At,
    symbolic: bool,
) -> Option<Emitted> {
    let mut emitted = _assemble(&locked(made, lock), at, symbolic)?;
    if lock {
        let prefixes = emitted.code.iter().take_while(|byte| legacy_prefix_rank(**byte).is_some()).count();
        emitted.code[..prefixes].sort_by_key(|byte| legacy_prefix_rank(*byte));
    }
    Some(emitted)
}

fn legacy_prefix_rank(byte: u8) -> Option<u8> {
    match byte {
        0x26 | 0x2e | 0x36 | 0x3e | 0x64 | 0x65 => Some(0),
        0xf2 | 0xf3 => Some(1),
        0x67 => Some(2),
        0x66 => Some(3),
        0xf0 => Some(4),
        _ => None,
    }
}

fn width_of(register: RegId) -> Option<i64> {
    crate::registers::WIDTHS.get(&register).copied()
}

/// Where an instruction goes, and the mode it is encoded in: 16, 32 or 64 bits.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct At {
    pub ip: u64,
    pub bits: u32,
}

impl At {
    /// `ip` in 16-bit mode: where a size is asked of an instruction no object
    /// holds yet.
    pub fn bits16(ip: u64) -> Self {
        At { ip, bits: BITNESS }
    }
}

impl std::ops::Add<u64> for At {
    type Output = At;

    fn add(
        self,
        by: u64,
    ) -> At {
        At { ip: self.ip + by, ..self }
    }
}

/// The widths a one-operand memory form takes in `at`'s mode: words and
/// dwords, and quadwords in 64-bit code.
fn memory_widths(at: At) -> &'static [u32] {
    if at.bits == 64 { &[2, 4, 8] } else { &[2, 4] }
}

/// The bytes, with both constant fields located.
pub fn _assemble(
    made: &Instruction,
    at: At,
    symbolic: bool,
) -> Option<Emitted> {
    let mut encoder = Encoder::new(at.bits);
    if encoder.encode(made, at.ip).is_err() {
        return None;
    }
    // The encoder records the field offsets as it writes them
    // (`X86MCCodeEmitter` fixups); decoding the bytes again found the same
    // ones.
    let offsets = encoder.get_constant_offsets();
    let code = encoder.take_buffer();
    // A displacement is a relocatable field only where the operand names a
    // symbol; a frame slot's displacement is an offset from bp.
    let absolute = offsets.has_displacement() && symbolic;
    let r#where = if absolute {
        Some(offsets.displacement_offset())
    } else if offsets.has_immediate() {
        Some(offsets.immediate_offset())
    } else {
        None
    };
    Some(Emitted {
        displacement_at: if offsets.has_displacement() { Some(offsets.displacement_offset()) } else { None },
        immediate_at: if offsets.has_immediate() { Some(offsets.immediate_offset()) } else { None },
        fields: r#where.into_iter().collect(),
        symbolic,
        code,
    })
}

/// How many bytes the displacement needs. 32-bit addressing has no 16-bit
/// displacement, and without a base it always carries a 32-bit one.
pub fn _displacement_size(
    base: RegId,
    index: RegId,
    value: i64,
    bits: u32,
) -> u32 {
    // A 32-bit address, named by a 32-bit register or by the mode, carries
    // disp32.
    let wide = bits >= 32 || [base, index].into_iter().any(|one| width_of(one) >= Some(4));
    if base == RegId::None {
        return if wide { 4 } else { 2 };
    }
    if value == 0 && ir::root(base) != RegId::EBP {
        return 0;
    }
    if (-128..=127).contains(&value) {
        1
    } else if wide {
        4
    } else {
        2
    }
}

/// A requested displacement width in `bits`-bit mode: a word one is a dword
/// there.
fn displacement_in(
    width: u32,
    bits: u32,
) -> u32 {
    if bits >= 32 && width == 2 { 4 } else { width }
}

/// The override `seg` is through `base`: none where the base already
/// selects it, as `ss:[bp+si]` is `[bp+si]` a byte and a clock dearer.
pub fn overriding(
    base: RegId,
    seg: RegId,
) -> RegId {
    let default = if matches!(base, RegId::BP | RegId::EBP | RegId::SP | RegId::ESP) { RegId::SS } else { RegId::DS };
    if seg == default { RegId::None } else { seg }
}

fn memory_operand(
    base: RegId,
    index: RegId,
    scale: i64,
    displ: i64,
    displ_size: u32,
    seg: RegId,
) -> MemoryOperand {
    // A 16-bit effective address is the sum modulo 64 KB, so a
    // register-relative displacement past a signed word is the same address
    // as its wrap, which is what the two-byte field holds.
    // Without a register the word is an absolute offset, held unsigned.
    let displ = match (displ_size, base != RegId::None || index != RegId::None) {
        (2, true) => i64::from(displ as i16),
        (2, false) => i64::from(displ as u16),
        _ => displ,
    };
    // iced spells a 32-bit displacement of a 64-bit address as size 8.
    let displ_size = if displ_size == 4 && (base.is_gpr64() || index.is_gpr64()) { 8 } else { displ_size };
    // `[rbp + i]` and `[r13 + i]` carry a zero byte of displacement (a base of
    // those registers has no displacement-free form); at scale 1 the index and
    // the base are the same address summed either way, so the register that has
    // the form is the base.
    let swap = scale == 1
        && displ == 0
        && displ_size == 0
        && matches!(base, RegId::RBP | RegId::R13)
        && index.is_gpr64()
        && !matches!(index, RegId::RBP | RegId::R13 | RegId::RSP);
    let (base, index) = if swap { (index, base) } else { (base, index) };
    MemoryOperand::new(base.iced(), index.iced(), scale as u32, displ, displ_size, false, overriding(base, seg).iced())
}

/// `what` as an encodable memory operand, and whether it is relocated.
pub fn operand_of(
    what: &ir::Mem,
    bits: u32,
) -> Option<(MemoryOperand, bool)> {
    place_operand(&what.address(), what.base.is_some(), what.index.is_some(), bits)
}

/// A frame cell reached through the frame token (a word register) by a wide
/// index: no encoding until the frame layout names the frame register, but
/// the registers it reads are known.
pub fn awaits_frame_layout(what: &ir::Mem) -> bool {
    what.addr.is_some_and(|addr| addr.space == Space::Frame)
        && what.index.is_some()
        && what.index_through != RegId::None
        && width_of(what.index_through) >= Some(4)
        && width_of(if what.through == RegId::None { RegId::BP } else { what.through }) < Some(4)
}

/// An address as an encodable memory operand, and whether it is relocated.
/// `based` and `indexed`: a pass made a value of the cell's base or index, and
/// `through` is where the allocation put it.
pub fn place_operand(
    what: &ir::AddressRef,
    based: bool,
    indexed: bool,
    bits: u32,
) -> Option<(MemoryOperand, bool)> {
    let addr = what.addr;
    if indexed {
        return _scaled_operand(what, bits);
    }
    let Some(addr) = addr else {
        // Encodable where it is reached through a register; at 16 bits also
        // `[esp]` under `67h`, as the pin's `code16` locked stack op reads it.
        // No other 32-bit base: real mode has no such operand to forward into.
        if [RegId::SI, RegId::DI, RegId::BX, RegId::BP].contains(&what.through)
            || (bits >= 32 && width_of(what.through) >= Some(4))
            || (bits == 16 && what.through == RegId::ESP)
        {
            let wide = if what.disp_width != 0 {
                displacement_in(what.disp_width, bits)
            } else {
                _displacement_size(what.through, RegId::None, what.offset, bits)
            };
            return Some((memory_operand(what.through, RegId::None, 1, what.offset, wide, RegId::None), false));
        }
        return None;
    };
    match addr.space {
        // Long mode reaches a symbol through the instruction pointer: `[rip +
        // disp32]`, the displacement a PC32 relocation. A symbol plus a
        // register is the absolute disp32 of static code (`sym(%rax)`).
        Space::Segment | Space::External if bits == 64 && !based => {
            (addr.base == (RegId::None).iced()).then(|| (rip_operand(), true))
        }
        Space::Segment | Space::External => {
            // Once a pass makes a value of the offset, `through` is where the
            // allocation put it. The relocation fills the displacement, which
            // a 32-bit base carries in four bytes.
            let base = if based { what.through } else { RegId::from(addr.base) };
            let wide = if bits >= 32 || width_of(base) >= Some(4) { 4 } else { 2 };
            Some((memory_operand(base, RegId::None, 1, 0, wide, RegId::from(addr.segment)), true))
        }
        Space::Frame if addr.base == (RegId::None).iced() => {
            let index = what.index_through;
            if index != RegId::None && !_WORD_INDEXES.contains(&index) {
                return None;
            }
            // Through the frame register, spelled: BP in real mode, EBP in
            // flat.
            let frame = if what.through == RegId::None { RegId::BP } else { what.through };
            Some((
                memory_operand(
                    frame,
                    index,
                    1,
                    addr.disp,
                    _displacement_size(frame, RegId::None, addr.disp, bits),
                    RegId::None,
                ),
                false,
            ))
        }
        Space::Far => {
            // A $DYNAMIC array element: the override is part of the address.
            if addr.segment == (RegId::None).iced() {
                return None;
            }
            let base = if based { what.through } else { RegId::from(addr.base) };
            Some((
                memory_operand(
                    base,
                    RegId::None,
                    1,
                    addr.disp,
                    _displacement_size(base, RegId::None, addr.disp, bits),
                    RegId::from(addr.segment),
                ),
                false,
            ))
        }
        Space::Literal => {
            // Two bytes without a base: 16-bit mod=00 r/m=110 is the
            // direct-address form, and mod=01 would mean `[bp+disp8]`.
            let base = if based { what.through } else { RegId::from(addr.base) };
            let wide = _displacement_size(base, RegId::None, addr.disp, bits);
            Some((memory_operand(base, RegId::None, 1, addr.disp, wide, RegId::from(addr.segment)), false))
        }
        _ => None,
    }
}

/// `[rip + disp32]` with the displacement left for the relocation: iced's
/// operand is the target address, and the field it writes is replaced by the
/// caller's addend.
fn rip_operand() -> MemoryOperand {
    MemoryOperand::new(Register::RIP, Register::None, 1, 0, 8, false, Register::None)
}

/// `mov into, [rip + symbol@GOT]`: the address of a symbol defined elsewhere,
/// which the linker puts in a table entry; the entry's offset is the field the
/// relocation fills.
pub fn got_symbol(
    into: RegId,
    at: At,
) -> Option<Emitted> {
    (width_of(into)? == 8).then_some(())?;
    _assemble(&raised(create_reg_mem(Code::Mov_r64_rm64, into, rip_operand())), at, true)
}

/// `mov into32, symbol`: the address of a symbol as a value in static code,
/// zero-extended (R_X86_64_32; the pin's `MOV32ri64`).
pub fn load_symbol_zero_extended(
    into: RegId,
    at: At,
) -> Option<Emitted> {
    (width_of(into)? == 8).then_some(())?;
    let made = create_reg_i32(Code::Mov_r32_imm32, into.full_register32(), 0).ok()?;
    _assemble(&made, at, true)
}

/// `lea into, [rip + symbol]`: the address of a symbol as a value in long mode.
pub fn lea_symbol(
    into: RegId,
    at: At,
) -> Option<Emitted> {
    (width_of(into)? == 8).then_some(())?;
    _assemble(&raised(create_reg_mem(Code::Lea_r64_m, into, rip_operand())), at, true)
}

pub const _WORD_BASES: [RegId; 2] = crate::addressing16::BASES;
pub const _WORD_INDEXES: [RegId; 2] = crate::addressing16::INDEXES;

/// `[base+index*scale+disp]`. A relocated cell takes only the word form,
/// `[bx|bp+si|di+disp16]`: its fixup is 16 bits.
pub fn _scaled_operand(
    what: &ir::AddressRef,
    bits: u32,
) -> Option<(MemoryOperand, bool)> {
    if what.index_through == RegId::None {
        return None;
    }
    // Two registers and no cell: `[ebx+ebx*2]`, which a flat target spells with
    // any 32-bit base and index (a multiply by 3, 5 or 9 as `lea`). The
    // price of it was none, so a function with one could not be priced in bytes
    // at all.
    let Some(addr) = what.addr else {
        let wide = |register: RegId| width_of(register) >= Some(4);
        if !(bits >= 32 && wide(what.index_through) && wide(what.through)) {
            return None;
        }
        let size = if what.disp_width != 0 {
            displacement_in(what.disp_width, bits)
        } else {
            _displacement_size(what.through, what.index_through, what.offset, bits)
        };
        return Some((
            memory_operand(what.through, what.index_through, what.scale, what.offset, size, RegId::None),
            false,
        ));
    };
    if matches!(addr.space, Space::Segment | Space::External) {
        let word =
            what.scale == 1 && _WORD_BASES.contains(&what.through) && _WORD_INDEXES.contains(&what.index_through);
        if word {
            return Some((memory_operand(what.through, what.index_through, 1, 0, 2, RegId::from(addr.segment)), true));
        }
        // The 67h form: any 32-bit base, a scaled index, a relocated disp32.
        let wide = width_of(what.index_through) >= Some(4)
            && (what.through == RegId::None || width_of(what.through) >= Some(4));
        return wide.then(|| {
            (memory_operand(what.through, what.index_through, what.scale, 0, 4, RegId::from(addr.segment)), true)
        });
    }
    if !matches!(addr.space, Space::Far | Space::Literal | Space::Frame) {
        return None;
    }
    if addr.space == Space::Far && addr.segment == (RegId::None).iced() {
        return None;
    }
    // A frame cell and an index is reached through the frame register, BP in
    // real mode and EBP in flat.
    let base = if addr.space == Space::Frame && what.through == RegId::None { RegId::BP } else { what.through };
    let disp = addr.disp;
    let segment = if matches!(addr.space, Space::Far | Space::Literal) { addr.segment } else { (RegId::None).iced() };
    if _WORD_INDEXES.contains(&what.index_through) {
        if what.scale != 1 || !_WORD_BASES.contains(&base) {
            return None;
        }
        let size = _displacement_size(base, what.index_through, disp, bits);
        return Some((memory_operand(base, what.index_through, 1, disp, size, RegId::from(segment)), false));
    }
    // The frame token is a word register: with a wide index (`[bp + rdx]`)
    // there is no encoding until the frame layout names it.
    if addr.space == Space::Frame && width_of(base) < Some(4) && width_of(what.index_through) >= Some(4) {
        return None;
    }
    let size = _displacement_size(base, what.index_through, disp, bits);
    Some((memory_operand(base, what.index_through, what.scale, disp, size, RegId::from(segment)), false))
}

/// `mov into, outof`, or None if this cannot name that pair.
pub fn r#move(
    into: RegId,
    outof: RegId,
    at: At,
) -> Option<Emitted> {
    if into == outof {
        // a move to itself is no instruction at all
        return Some(Emitted::new(Vec::new()));
    }
    let code = match (width_of(into)?, width_of(outof)?) {
        (8, 8) => Code::Mov_r64_rm64,
        (4, 4) if crate::registers::DWORDS.contains(&into) || into.is_gpr64() == outof.is_gpr64() => Code::Mov_r32_rm32,
        (2, 2) => Code::Mov_r16_rm16,
        (1, 1) => Code::Mov_r8_rm8,
        _ => return None,
    };
    _assemble(&raised(create_reg_reg(code, into, outof)), at, true)
}

pub const TWO_OPERAND: [&str; 8] = ["add", "adc", "sub", "sbb", "and", "or", "xor", "cmp"];
pub const ONE_OPERAND: [&str; 4] = ["neg", "not", "inc", "dec"];

mod code_names {
    include!(concat!(env!("OUT_DIR"), "/code_names.rs"));
}

/// The two hashes of a name, 128 bits between them: `build.rs`'s, fed a byte at
/// a time so that a name made of pieces is hashed without being built.
#[derive(Clone, Copy)]
pub struct NameHash(u64, u64);

impl NameHash {
    pub const fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325, 0x9e37_79b9_7f4a_7c15)
    }

    fn byte(
        &mut self,
        byte: u8,
    ) {
        self.0 = (self.0 ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        self.1 = (self.1.rotate_left(5) ^ u64::from(byte)).wrapping_mul(0xff51_afd7_ed55_8ccd);
    }

    /// iced's Code for the name hashed so far (`_code`).
    pub fn code(self) -> Option<Code> {
        debug_assert_eq!(Code::values().len(), code_names::CODE_COUNT, "the table of names is of another iced");
        let hash = (self.0, self.1);
        let at = code_names::CODE_NAMES.binary_search_by(|(first, second, _)| (*first, *second).cmp(&hash)).ok()?;
        Code::try_from(usize::from(code_names::CODE_NAMES[at].2)).ok()
    }
}

/// A piece of a Code name: text, upper-cased text, or a number in decimal.
pub trait Piece {
    fn feed(
        &self,
        hash: &mut NameHash,
    );
}

impl Piece for str {
    fn feed(
        &self,
        hash: &mut NameHash,
    ) {
        self.bytes().for_each(|byte| hash.byte(byte));
    }
}

impl Piece for String {
    fn feed(
        &self,
        hash: &mut NameHash,
    ) {
        self.as_str().feed(hash);
    }
}

impl<T: Piece + ?Sized> Piece for &T {
    fn feed(
        &self,
        hash: &mut NameHash,
    ) {
        (**self).feed(hash);
    }
}

/// `name.to_uppercase()` of an ASCII name.
pub struct Upper<'a>(pub &'a str);

impl Piece for Upper<'_> {
    fn feed(
        &self,
        hash: &mut NameHash,
    ) {
        self.0.bytes().for_each(|byte| hash.byte(byte.to_ascii_uppercase()));
    }
}

macro_rules! number_pieces {
    ($($type:ty),*) => {$(
        impl Piece for $type {
            fn feed(&self, hash: &mut NameHash) {
                let mut value = i128::from(*self);
                if value < 0 {
                    hash.byte(b'-');
                    value = -value;
                }
                let mut digits = [0u8; 40];
                let mut at = digits.len();
                loop {
                    at -= 1;
                    digits[at] = b'0' + (value % 10) as u8;
                    value /= 10;
                    if value == 0 {
                        break;
                    }
                }
                digits[at..].iter().for_each(|digit| hash.byte(*digit));
            }
        }
    )*};
}
number_pieces!(u8, u16, u32, u64, i8, i16, i32, i64);

impl Piece for usize {
    fn feed(
        &self,
        hash: &mut NameHash,
    ) {
        (*self as u64).feed(hash);
    }
}

/// iced's Code whose name is the pieces one after another, as `_code` finds it
/// for the same name written out, with no string made.
macro_rules! code_of {
    ($($piece:expr),+ $(,)?) => {{
        let mut hash = NameHash::new();
        $( Piece::feed(&$piece, &mut hash); )+
        hash.code()
    }};
}

/// iced's Code value by its own name, or None where there is no such form.
///
/// Python's `getattr(Code, name)`; iced's Rust names are the same names in
/// another case. The names are hashed by the build (`build.rs`): a map of owned
/// names made at the first call cost five million instructions in every
/// compile.
pub fn _code(name: &str) -> Option<Code> {
    let mut hash = NameHash::new();
    name.feed(&mut hash);
    hash.code()
}

/// `lock xadd [cell], reg` and `lock cmpxchg [cell], reg`: the cell and the
/// register are the instruction's operands; xadd leaves the old cell in the
/// register, cmpxchg compares with and may load the accumulator.
fn atomic_update(
    what: &Semantics,
    at: At,
) -> Option<Emitted> {
    let name = what.name.as_deref()?;
    let cell = mem_of(what.dests.first()?)?;
    let (register, accumulator) = match name {
        "xadd" if what.dests.len() == 2 && what.sources.len() == 2 => (reg_of(&what.dests[1])?, None),
        "cmpxchg" if what.dests.len() == 2 && what.sources.len() == 3 => {
            (reg_of(&what.sources[1])?, Some(reg_of(&what.dests[1])?))
        }
        _ => return None,
    };
    let width = width_of(register)?;
    if i64::from(cell.width) != width || accumulator.is_some_and(|one| ACCUMULATOR.get(&width) != Some(&one)) {
        return None;
    }
    let (r#where, relocated) = operand_of(cell, at.bits)?;
    let code = code_of!(Upper(name), "_RM", width * 8, "_R", width * 8)?;
    assembled_locked(raised(create_mem_reg(code, r#where, register)), what.lock, at, relocated)
}

pub fn _remapped(
    register: RegId,
    r#where: Option<&RegisterMap>,
) -> RegId {
    r#where.and_then(|map| map.get(&register)).copied().unwrap_or(register)
}

/// One operand with every register in it remapped.
pub fn _operand(
    one: &Loc,
    r#where: Option<&RegisterMap>,
    held: Option<&HeldMap>,
) -> Loc {
    // A Held names a value, not a register, and the allocation says which
    // register that is.
    let mut one = one.clone();
    if let Loc::Held(value) = &one {
        let Some(got) = held.and_then(|map| map.get(&value.value)).copied() else {
            return one; // emit() refuses it
        };
        let wide = crate::registers::AT_WIDTH
            .get(&ir::root(got))
            .and_then(|widths| widths.get(&i64::from(value.width)))
            .copied()
            .unwrap_or(got);
        one = Loc::Reg(ir::Reg { register: wide, width: value.width });
    }
    let Some(map) = r#where.filter(|map| !map.is_empty()) else {
        return one;
    };
    match one {
        Loc::Reg(reg) => Loc::Reg(ir::Reg { register: _remapped(reg.register, Some(map)), ..reg }),
        // The registers a cell or an address is made of; an `index` Held on a
        // cell is no register a map names.
        _ => one.map_address(|mut at| {
            at.through = _remapped(at.through, Some(map));
            at.index_through = _remapped(at.index_through, Some(map));
            if let Some(addr) = at.addr.as_mut() {
                if addr.base != (RegId::None).iced() {
                    addr.base = (_remapped(RegId::from(addr.base), Some(map))).iced();
                }
            }
            at
        }),
    }
}

/// Signed at its width: a word's -1 arrives as 65535 as often as -1.
pub fn _immediate(
    value: i64,
    width: i64,
) -> i64 {
    if width != 2 && width != 4 {
        return value;
    }
    let sign = 1_i64 << (8 * width - 1);
    ((value & (2 * sign - 1)) ^ sign) - sign
}

/// `movzx r16,r8`, `movsx ax,al` and `movsx eax,ax` where the source is the low
/// part of the destination: `mov rh,0`, `cbw` and `cwde`, in 2, 1 and 2 bytes
/// for 3, 3 and 4. None of them touches a flag.
/// What `movzx`/`movsx` of the low part of a register into the register is,
/// instead of the extension.
pub enum InPlace {
    /// `mov rh, 0`: the high byte.
    ZeroHigh(RegId),
    /// `cbw`.
    Cbw,
    /// `cwde`.
    Cwde,
    /// `cdqe`: the pin's `optimizeMOVSX` (X86EncodingOptimization.cpp) writes
    /// `movslq %eax,%rax` as it.
    Cdqe,
}

pub fn in_place(
    name: &str,
    into: RegId,
    outof: RegId,
) -> Option<InPlace> {
    match (name, into, outof) {
        ("movzx", RegId::AX, RegId::AL) => Some(InPlace::ZeroHigh(RegId::AH)),
        ("movzx", RegId::BX, RegId::BL) => Some(InPlace::ZeroHigh(RegId::BH)),
        ("movzx", RegId::CX, RegId::CL) => Some(InPlace::ZeroHigh(RegId::CH)),
        ("movzx", RegId::DX, RegId::DL) => Some(InPlace::ZeroHigh(RegId::DH)),
        ("movsx", RegId::AX, RegId::AL) => Some(InPlace::Cbw),
        ("movsx", RegId::EAX, RegId::AX) => Some(InPlace::Cwde),
        ("movsx", RegId::RAX, RegId::EAX) => Some(InPlace::Cdqe),
        _ => None,
    }
}

/// `movzx r16,r8`, `movsx ax,al` and `movsx eax,ax` where the source is the low
/// part of the destination: `mov rh,0`, `cbw` and `cwde`, in 2, 1 and 2 bytes
/// for 3, 3 and 4. None of them touches a flag.
fn extended_in_place(
    name: &str,
    into: RegId,
    outof: RegId,
    at: At,
) -> Option<Emitted> {
    let bare = |code: &str| _assemble(&Instruction::with(_code(code)?), at, true);
    match in_place(name, into, outof)? {
        InPlace::ZeroHigh(high) => load(high, 0, at),
        InPlace::Cbw => bare("CBW"),
        InPlace::Cwde => bare("CWDE"),
        InPlace::Cdqe => bare("CDQE"),
    }
}

/// `what` as the instructions it is encoded as, where they are not the one it
/// names: the in-place extensions, a segment register loaded through the stack,
/// and a register restored from its wide copy.
pub fn lowered(what: &Semantics) -> Option<Vec<Semantics>> {
    let seg = |place: &Loc| matches!(place, Loc::Reg(one) if SEGMENTS.contains_key(&one.register));
    let step = |op, name: &str, dests: Vec<Loc>, sources: Vec<Loc>| Semantics {
        op,
        name: Some(name.into()),
        dests,
        sources,
        target: None,
        indirect: false,
        table: Vec::new(),
        table_id: None,
        computed: false,
        repeat: false,
        lock: false,
        pops: None,
        tied: None,
    };
    let (push, pop) = (
        |source: &Loc| step(Operation::Push, "push", vec![], vec![source.clone()]),
        |dest: &Loc| step(Operation::Pop, "pop", vec![dest.clone()], vec![]),
    );
    match (what.op, what.dests.as_slice(), what.sources.as_slice()) {
        (Operation::Move, [into], [outof @ (Loc::Imm(_) | Loc::Reg(_))])
            if seg(into) && (seg(outof) || matches!(outof, Loc::Imm(_))) =>
        {
            Some(vec![push(outof), pop(into)])
        }
        (Operation::Restore, [low, high], [wide]) => Some(vec![push(wide), pop(low), pop(high)]),
        // `mov rh, 0`; and `cbw`, which reads AL and writes AH as `mov ah, al`
        // does.
        (Operation::Extend, [Loc::Reg(into)], [Loc::Reg(outof)]) => {
            let name = what.name.as_deref()?;
            let (dests, sources) = match in_place(name, into.register, outof.register)? {
                InPlace::ZeroHigh(high) => (
                    vec![Loc::Reg(ir::Reg { register: high, width: 1 })],
                    vec![Loc::Imm(ir::Imm { value: 0, width: 1, address: None })],
                ),
                InPlace::Cbw => (vec![Loc::Reg(ir::Reg { register: RegId::AH, width: 1 })], what.sources.clone()),
                // `cwde` is `movsx eax, ax` to the registers it reads and
                // writes.
                InPlace::Cwde | InPlace::Cdqe => return None,
            };
            Some(vec![step(Operation::Move, "mov", dests, sources)])
        }
        _ => None,
    }
}

/// `mov into, imm`, at the width `into` names.
pub fn load(
    into: RegId,
    value: i64,
    at: At,
) -> Option<Emitted> {
    let width = width_of(into)?;
    if width == 8 {
        return load_quadword(into, value, at);
    }
    let code = code_of!("MOV_R", width * 8, "_IMM", width * 8)?;
    let made = create_reg_i32(code, into, _immediate(value, width)).ok()?;
    _assemble(&made, at, true)
}

/// `mov r64, imm` in the shortest form that makes `value`: a dword load
/// zero-extends (`mov r32, imm32`, 5 bytes), a sign-extended dword is `mov
/// r/m64, imm32` (7), else the 10-byte `movabs`.
fn load_quadword(
    into: RegId,
    value: i64,
    at: At,
) -> Option<Emitted> {
    if let Ok(low) = u32::try_from(value) {
        let made = create_reg_i32(Code::Mov_r32_imm32, into.full_register32(), i64::from(low as i32)).ok()?;
        return _assemble(&made, at, true);
    }
    if let Ok(signed) = i32::try_from(value) {
        return _assemble(&create_reg_i32(Code::Mov_rm64_imm32, into, i64::from(signed)).ok()?, at, true);
    }
    _assemble(&Instruction::with2(Code::Mov_r64_imm64, into.iced(), value as u64).ok()?, at, true)
}

/// `<name> dest, source`, both registers, at the width they name.
pub fn arith(
    name: &str,
    dest: RegId,
    source: RegId,
    at: At,
) -> Option<Emitted> {
    if !TWO_OPERAND.contains(&name) {
        return None;
    }
    let width = width_of(dest)?;
    if width_of(source) != Some(width) {
        return None; // a mixed-width operation is a different instruction
    }
    let code = code_of!(Upper(name), "_R", width * 8, "_RM", width * 8)?;
    _assemble(&raised(create_reg_reg(code, dest, source)), at, true)
}

/// Whether the sign-extended one-byte form says the same number.
pub fn fits_in_a_byte(value: i64) -> bool {
    (-128..=127).contains(&value)
}

/// The accumulator at each width.
///
/// Python binds `ACCUMULATOR` twice, `{2: AX, 4: EAX}` and later this; every
/// function reads the global at call time, so only this binding is ever seen.
pub static ACCUMULATOR: LazyLock<IndexMap<i64, RegId>> =
    LazyLock::new(|| IndexMap::from_iter([(1, RegId::AL), (2, RegId::AX), (4, RegId::EAX), (8, RegId::RAX)]));

/// `<name> dest, imm`, in the shortest form the value and register allow.
pub fn arith_imm(
    name: &str,
    dest: RegId,
    value: i64,
    at: At,
    relocated: bool,
) -> Option<Emitted> {
    if !TWO_OPERAND.contains(&name) {
        return None;
    }
    let width = width_of(dest)?;
    let mut shapes: Vec<(String, i64)> = Vec::new();
    let value = _immediate(value, width);
    let upper = name.to_uppercase();
    // A quadword operation takes a sign-extended dword.
    let immediate = (width * 8).min(32);
    let accumulator = Some(&dest) == ACCUMULATOR.get(&width);
    // `optimizeToFixedRegisterForm`: a byte immediate has no sign-extended
    // form to beat the accumulator's `op al, imm8`, so it comes first.
    if accumulator && width == 1 {
        shapes.push((format!("{upper}_AL_IMM8"), 8));
    }
    if fits_in_a_byte(value) && !relocated {
        shapes.push((format!("{upper}_RM{}_IMM8", width * 8), 8));
    }
    if accumulator && width > 1 {
        let register = match width {
            2 => "AX",
            4 => "EAX",
            _ => "RAX",
        };
        shapes.push((format!("{upper}_{register}_IMM{immediate}"), immediate));
    }
    shapes.push((format!("{upper}_RM{}_IMM{immediate}", width * 8), immediate));
    for (shape, _bits) in shapes {
        let Some(code) = _code(&shape) else {
            continue;
        };
        match create_reg_i32(code, dest, value) {
            Ok(made) => return _assemble(&made, at, true),
            Err(_) => continue,
        }
    }
    None
}

/// `neg`, `not`, `inc` or `dec` of one register.
pub fn unary(
    name: &str,
    dest: RegId,
    at: At,
) -> Option<Emitted> {
    if !ONE_OPERAND.contains(&name) {
        return None;
    }
    let width = width_of(dest)?;
    let upper = name.to_uppercase();
    for shape in [format!("{upper}_R{}", width * 8), format!("{upper}_RM{}", width * 8)] {
        let Some(code) = _code(&shape) else {
            continue;
        };
        // The one-byte `inc r32` is REX in 64-bit mode: the encoder refuses it
        // there, and the `FF /0` form after it takes the register.
        match create_reg(code, dest) {
            Ok(made) => {
                if let Some(emitted) = _assemble(&made, at, true) {
                    return Some(emitted);
                }
            }
            Err(_) => continue,
        }
    }
    None
}

/// A register onto the stack, at the width it names.
pub fn push(
    one: RegId,
    at: At,
) -> Option<Emitted> {
    let width = width_of(one)?;
    let code = code_of!("PUSH_R", width * 8)?;
    _assemble(&raised(create_reg(code, one)), at, true)
}

/// A literal onto the stack, at the width the operand names.
pub fn push_imm(
    value: i64,
    width: i64,
    at: At,
    relocated: bool,
) -> Option<Emitted> {
    let value = _immediate(value, width);
    // A quadword push takes a sign-extended dword or byte.
    let (full, short) = match width {
        8 => ("PUSHQ_IMM32", "PUSHQ_IMM8"),
        4 => ("PUSHD_IMM32", "PUSHD_IMM8"),
        _ => ("PUSH_IMM16", "PUSHW_IMM8"),
    };
    let mut names = vec![full];
    if fits_in_a_byte(value) && !relocated {
        names.insert(0, short);
    }
    for one in names {
        let Some(code) = _code(one) else {
            continue;
        };
        match create_i32(code, value) {
            Ok(made) => return _assemble(&made, at, true),
            Err(_) => continue,
        }
    }
    None
}

pub static MOFFS_LOAD: LazyLock<IndexMap<i64, &'static str>> =
    LazyLock::new(|| IndexMap::from_iter([(1, "MOV_AL_MOFFS8"), (2, "MOV_AX_MOFFS16"), (4, "MOV_EAX_MOFFS32")]));
pub static MOFFS_STORE: LazyLock<IndexMap<i64, &'static str>> =
    LazyLock::new(|| IndexMap::from_iter([(1, "MOV_MOFFS8_AL"), (2, "MOV_MOFFS16_AX"), (4, "MOV_MOFFS32_EAX")]));

/// The accumulator form, where this is one it applies to.
pub fn _moffs(
    shape: &IndexMap<i64, &'static str>,
    register: RegId,
    cell: &ir::Mem,
    width: i64,
) -> Option<Code> {
    if Some(&register) != ACCUMULATOR.get(&width) || cell.addr.is_none_or(|addr| addr.base != (RegId::None).iced()) {
        return None;
    }
    _code(shape.get(&width).copied().unwrap_or(""))
}

/// `mov into, [cell]`.
pub fn move_from(
    into: RegId,
    cell: &ir::Mem,
    at: At,
) -> Option<Emitted> {
    let width = width_of(into);
    let built = operand_of(cell, at.bits);
    let (Some(width), Some((r#where, relocated))) = (width, built) else {
        return None;
    };
    if i64::from(cell.width) != width {
        return None;
    }
    if let Some(short) = _moffs(&MOFFS_LOAD, into, cell, width) {
        let made = _assemble(&raised(create_reg_mem(short, into, r#where)), at, relocated);
        if made.is_some() {
            return made;
        }
    }
    let code = code_of!("MOV_R", width * 8, "_RM", width * 8)?;
    _assemble(&raised(create_reg_mem(code, into, r#where)), at, relocated)
}

/// `mov [cell], outof`.
pub fn move_into(
    cell: &ir::Mem,
    outof: RegId,
    at: At,
) -> Option<Emitted> {
    let width = width_of(outof);
    let built = operand_of(cell, at.bits);
    let (Some(width), Some((r#where, relocated))) = (width, built) else {
        return None;
    };
    if i64::from(cell.width) != width {
        return None;
    }
    if let Some(short) = _moffs(&MOFFS_STORE, outof, cell, width) {
        let made = _assemble(&raised(create_mem_reg(short, r#where, outof)), at, relocated);
        if made.is_some() {
            return made;
        }
    }
    let code = code_of!("MOV_RM", width * 8, "_R", width * 8)?;
    _assemble(&raised(create_mem_reg(code, r#where, outof)), at, relocated)
}

/// `mov [cell], imm`, at the cell's own width.
pub fn store_imm(
    cell: &ir::Mem,
    value: i64,
    at: At,
) -> Option<Emitted> {
    let built = operand_of(cell, at.bits);
    if built.is_none() || ![1, 2, 4, 8].contains(&cell.width) {
        return None;
    }
    let width = i64::from(cell.width);
    // A quadword store takes a sign-extended dword.
    let code = code_of!("MOV_RM", width * 8, "_IMM", (width * 8).min(32))?;
    if width == 8 && i32::try_from(value).is_err() {
        return None;
    }
    let (r#where, relocated) = built?;
    let made = create_mem_i32(code, r#where, _immediate(value, width)).ok()?;
    _assemble(&made, at, relocated)
}

/// `<name> dest, [cell]`.
pub fn arith_mem(
    name: &str,
    dest: RegId,
    cell: &ir::Mem,
    at: At,
) -> Option<Emitted> {
    let width = width_of(dest);
    let built = operand_of(cell, at.bits);
    let (Some(width), Some((r#where, relocated))) = (width, built) else {
        return None;
    };
    if !TWO_OPERAND.contains(&name) || i64::from(cell.width) != width {
        return None;
    }
    let code = code_of!(Upper(name), "_R", width * 8, "_RM", width * 8)?;
    _assemble(&raised(create_reg_mem(code, dest, r#where)), at, relocated)
}

/// `push [cell]`, at the cell's own width.
pub fn push_mem(
    cell: &ir::Mem,
    at: At,
) -> Option<Emitted> {
    let built = operand_of(cell, at.bits);
    if built.is_none() || !memory_widths(at).contains(&cell.width) {
        return None;
    }
    let code = code_of!("PUSH_RM", cell.width * 8)?;
    let (r#where, relocated) = built?;
    _assemble(&raised(create_mem(code, r#where)), at, relocated)
}

/// `<name> target`, a conditional branch to an absolute address.
/// iced's name of a relative branch's short and near forms in `bits`-bit mode.
fn relative(at: At) -> (&'static str, &'static str) {
    match at.bits {
        64 => ("REL8_64", "REL32_64"),
        32 => ("REL8_32", "REL32_32"),
        _ => ("REL8_16", "REL16"),
    }
}

pub fn branch(
    name: &str,
    target: i64,
    at: At,
    short: bool,
) -> Option<Emitted> {
    let upper = name.to_uppercase();
    let (byte, near) = relative(at);
    let code = _code(&if short { format!("{upper}_{byte}") } else { format!("{upper}_{near}") })?;
    let made = create_branch(code, target).ok()?;
    _assemble(&made, at, true)
}

/// `jmp target`, near unless the short form is asked for.
pub fn jump(
    target: i64,
    at: At,
    short: bool,
) -> Option<Emitted> {
    let (byte, near) = relative(at);
    let code = _code(&if short { format!("JMP_{byte}") } else { format!("JMP_{near}") })?;
    let made = create_branch(code, target).ok()?;
    _assemble(&made, at, true)
}

/// `call target`, within this segment.
pub fn call_near(
    target: i64,
    at: At,
) -> Option<Emitted> {
    let code = code_of!("CALL_", relative(at).1)?;
    let made = create_branch(code, target).ok()?;
    _assemble(&made, at, true)
}

/// `jmp far ptr 0:0`, the far end of a body BC jumps out of.
pub fn jump_far(_at: At) -> Option<Emitted> {
    Some(Emitted { displacement_at: Some(1), ..Emitted::new(vec![0xEA, 0, 0, 0, 0]) })
}

/// `call far ptr 0:0`, the shape BC emits for every runtime call.
pub fn call_far(_at: At) -> Option<Emitted> {
    let made = vec![0x9A, 0, 0, 0, 0];
    Some(Emitted { displacement_at: Some(1), ..Emitted::new(made) })
}

/// The forms that carry no address and no target.
pub static BARE: LazyLock<IndexMap<&'static str, &'static str>> = LazyLock::new(|| {
    IndexMap::from_iter([
        ("wait", "WAIT"),
        ("nop", "NOPW"),
        ("ret", "RETNW"),
        ("retf", "RETFW"),
        ("cwd", "CWD"),
        ("cdq", "CDQ"),
        ("cqo", "CQO"),
        // PDS /Ot closes a procedure with it: `mov sp,bp` then `pop bp`.
        ("leave", "LEAVEW"),
        // an interrupt handler's entry and exit
        ("pushad", "PUSHAD"),
        ("popad", "POPAD"),
        ("cld", "CLD"),
        // Windows 64-bit pads a function that ends in a call with it
        // (X86AvoidTrailingCall)
        ("int3", "INT3"),
        ("ud2", "UD2"),
        ("std", "STD"),
        // a call of one: its flags pushed first, as the interrupt does
        ("pushf", "PUSHFW"),
        ("iret", "IRETW"),
        // the x87 ones that take no operand at all
        ("fsqrt", "FSQRT"),
        ("fchs", "FCHS"),
        ("fabs", "FABS"),
        ("frndint", "FRNDINT"),
        ("fscale", "FSCALE"),
        ("fsin", "FSIN"),
        ("fcos", "FCOS"),
        ("fld1", "FLD1"),
        ("fldz", "FLDZ"),
        ("fcompp", "FCOMPP"),
        ("ftst", "FTST"),
        ("fucompp", "FUCOMPP"),
        ("sahf", "SAHF"),
    ])
});
/// The x87 control and status words, each against a word of memory.
pub static CONTROL_WORD: LazyLock<IndexMap<&'static str, &'static str>> =
    LazyLock::new(|| IndexMap::from_iter([("fldcw", "FLDCW_M2BYTE"), ("fnstcw", "FNSTCW_M2BYTE")]));

/// iced's name of an instruction the tables spell in 16-bit mode as a word form
/// (`RETNW`, `ENTERW_IMM16_IMM8`): in 32-bit mode it is the dword form
/// (`RETND`).
fn in_mode(
    name: &str,
    at: At,
) -> String {
    // The word of a mode: 16 bits, a dword flat, a quadword in long mode; `nop`
    // stays a dword there (`NOPQ` is not what a compiler emits).
    let word = match at.bits {
        32 => 'D',
        64 if name == "NOPW" => 'D',
        64 => 'Q',
        _ => return name.to_owned(),
    };
    match name.split_once("W_") {
        Some((head, tail)) => format!("{head}{word}_{tail}"),
        None if name.ends_with('W') => format!("{}{word}", &name[..name.len() - 1]),
        None => name.to_owned(),
    }
}

/// The x87 operations that are no one instruction, with the bytes each is: a
/// frontend's finalizer spells them (`fatan` is `fld1; fpatan`), and the
/// encoder prices them as the same bytes, so that no operation the backend
/// emits has no price.
pub const X87_SEQUENCES: [(&str, &[u8]); 8] = [
    ("fsin", &[0xd9, 0xfe]),
    ("fcos", &[0xd9, 0xff]),
    ("fatan", &[0xd9, 0xe8, 0xd9, 0xf3]),
    ("flog2", &[0xd9, 0xe8, 0xd9, 0xc9, 0xd9, 0xf1]),
    // 2**x: split x into its nearest integer n and fraction f, then
    // (2**f) * (2**n).
    (
        "fexp2",
        &[0xd9, 0xc0, 0xd9, 0xfc, 0xd9, 0xc9, 0xd8, 0xe1, 0xd9, 0xf0, 0xd9, 0xe8, 0xde, 0xc1, 0xd9, 0xfd, 0xdd, 0xd9],
    ),
    // ln x is FLDLN2 times log2 x in one FYL2X, as BC computes it, and e**x
    // is x times FLDL2E in the unit's extended precision, then 2**: the
    // constants are not rounded to a double.
    ("fln", &[0xd9, 0xed, 0xd9, 0xc9, 0xd9, 0xf1]),
    (
        "fexp",
        &[
            0xd9, 0xea, 0xde, 0xc9, 0xd9, 0xc0, 0xd9, 0xfc, 0xd9, 0xc9, 0xd8, 0xe1, 0xd9, 0xf0, 0xd9, 0xe8, 0xde, 0xc1,
            0xd9, 0xfd, 0xdd, 0xd9,
        ],
    ),
    ("fround", &[0xd9, 0xfc]),
];

/// The x87 slots the sequence `name` pushes above its operand while it runs:
/// `fexp2` copies it and loads 1, `flog2` and `fatan` load 1.
pub fn x87_scratch(name: &str) -> usize {
    match name {
        "fexp2" | "fexp" => 2,
        "flog2" | "fln" | "fatan" => 1,
        _ => 0,
    }
}

/// The bytes of the x87 operation `name` where it is a sequence.
pub fn x87_sequence(name: &str) -> Option<&'static [u8]> {
    X87_SEQUENCES.iter().find(|(one, _)| *one == name).map(|(_, bytes)| *bytes)
}

/// An instruction with no operands at all.
pub fn bare(
    name: &str,
    at: At,
) -> Option<Emitted> {
    if let Some(bytes) = x87_sequence(name) {
        return Some(Emitted::new(bytes.to_vec()));
    }
    let code = _code(&in_mode(BARE.get(name).copied().unwrap_or(""), at))?;
    _assemble(&Instruction::with(code), at, true)
}

/// `pop into`, at the width it names.
pub fn pop(
    into: RegId,
    at: At,
) -> Option<Emitted> {
    let width = width_of(into)?;
    let code = code_of!("POP_R", width * 8)?;
    _assemble(&raised(create_reg(code, into)), at, true)
}

/// `retf n`, which is how every BC procedure ends.
pub fn ret_far(
    popped: i64,
    at: At,
) -> Option<Emitted> {
    let code = _code(if popped != 0 { "RETFW_IMM16" } else { "RETFW" })?;
    let made = if popped != 0 { raised(create_i32(code, popped)) } else { Instruction::with(code) };
    _assemble(&made, at, true)
}

/// `ret n`: a near procedure that pops its own arguments.
pub fn ret_near(
    popped: i64,
    at: At,
) -> Option<Emitted> {
    let code = _code(&in_mode(if popped != 0 { "RETNW_IMM16" } else { "RETNW" }, at))?;
    let made = if popped != 0 { raised(create_i32(code, popped)) } else { Instruction::with(code) };
    _assemble(&made, at, true)
}

pub fn test_immediate(
    dest: &Loc,
    value: i64,
    at: At,
) -> Option<Emitted> {
    let width = match dest {
        Loc::Reg(one) => one.width,
        Loc::Mem(one) => one.width,
        _ => return None,
    };
    if ![1, 2, 4, 8].contains(&width) {
        return None;
    }
    let width = i64::from(width);
    let code = code_of!("TEST_RM", width * 8, "_IMM", (width * 8).min(32))?;
    let value = _immediate(value, width);
    match dest {
        Loc::Reg(one) => {
            // `optimizeToFixedRegisterForm`: `test al, imm8` (`a8`) and
            // `test eax, imm32` (`a9`) are a byte shorter than the `f6`/`f7`
            // form.
            let register = match (width, ACCUMULATOR.get(&width) == Some(&one.register)) {
                (1, true) => Some("AL"),
                (2, true) => Some("AX"),
                (4, true) => Some("EAX"),
                (8, true) => Some("RAX"),
                _ => None,
            };
            let fixed = register.and_then(|register| code_of!("TEST_", register, "_IMM", (width * 8).min(32)));
            _assemble(&raised(create_reg_i32(fixed.unwrap_or(code), one.register, value)), at, true)
        }
        Loc::Mem(cell) => {
            let (r#where, relocated) = operand_of(cell, at.bits)?;
            _assemble(&raised(create_mem_i32(code, r#where, value)), at, relocated)
        }
        _ => None,
    }
}

/// `cmp <dest>, imm`. Flags are the whole result, so there is no dest.
pub fn compare(
    dest: &Loc,
    value: i64,
    at: At,
    relocated: bool,
) -> Option<Emitted> {
    match dest {
        Loc::Reg(one) if value == 0 && !relocated => {
            // `test reg,reg` asks the same question a byte shorter. Not when
            // relocated: `cmp ax,offset X` arrives here as `cmp ax,0`.
            let made = compare_registers("test", one.register, one.register, at);
            if made.is_some() {
                return made;
            }
            arith_imm("cmp", one.register, value, at, relocated)
        }
        Loc::Reg(one) => arith_imm("cmp", one.register, value, at, relocated),
        Loc::Mem(cell) => arith_into_imm("cmp", cell, value, at, relocated),
        _ => None,
    }
}

pub static FLOAT_SIZED: LazyLock<IndexMap<u32, &'static str>> =
    LazyLock::new(|| IndexMap::from_iter([(4, "M32FP"), (8, "M64FP"), (10, "M80FP")]));
pub static INT_SIZED: LazyLock<IndexMap<u32, &'static str>> =
    LazyLock::new(|| IndexMap::from_iter([(2, "M16INT"), (4, "M32INT"), (8, "M64INT")]));
pub const FLOAT_MEMORY: [&str; 11] =
    ["fld", "fstp", "fst", "fadd", "fsub", "fmul", "fdiv", "fsubr", "fdivr", "fcom", "fcomp"];
pub const INT_MEMORY: [&str; 11] =
    ["fild", "fistp", "fist", "fiadd", "fisub", "fimul", "fidiv", "fisubr", "fidivr", "ficom", "ficomp"];

/// An x87 instruction against memory -- `fld [x]`, `fmul [x]`, `fistp [x]`.
pub fn float_memory(
    name: &str,
    cell: &ir::Mem,
    at: At,
) -> Option<Emitted> {
    let sized = if INT_MEMORY.contains(&name) {
        &*INT_SIZED
    } else if FLOAT_MEMORY.contains(&name) {
        &*FLOAT_SIZED
    } else {
        return None;
    };
    let built = operand_of(cell, at.bits);
    let suffix = sized.get(&cell.width);
    let (Some((r#where, relocated)), Some(suffix)) = (built, suffix) else {
        return None;
    };
    let code = code_of!(Upper(name), "_", suffix)?;
    _assemble(&raised(create_mem(code, r#where)), at, relocated)
}

/// `<name> [cell], source` -- the accumulate whose destination is memory.
pub fn arith_into(
    name: &str,
    cell: &ir::Mem,
    source: RegId,
    at: At,
) -> Option<Emitted> {
    arith_into_locked(name, cell, source, at, false)
}

/// [`arith_into`] with the `lock` prefix where `lock` says.
fn arith_into_locked(
    name: &str,
    cell: &ir::Mem,
    source: RegId,
    at: At,
    lock: bool,
) -> Option<Emitted> {
    let width = width_of(source);
    let built = operand_of(cell, at.bits);
    let (Some(width), Some((r#where, relocated))) = (width, built) else {
        return None;
    };
    if !TWO_OPERAND.contains(&name) || i64::from(cell.width) != width {
        return None;
    }
    let code = code_of!(Upper(name), "_RM", width * 8, "_R", width * 8)?;
    assembled_locked(raised(create_mem_reg(code, r#where, source)), lock, at, relocated)
}

/// `push wide / pop low / pop high` -- whichever three registers those are.
pub fn restore_of(
    wide: RegId,
    low: RegId,
    high: RegId,
    at: At,
) -> Option<Emitted> {
    if width_of(wide) != Some(4) || width_of(low) != Some(2) || width_of(high) != Some(2) {
        return None;
    }
    let (push, pop) = (_code("PUSH_R32")?, _code("POP_R16")?);
    let mut out = Vec::new();
    for (code, register) in [(push, wide), (pop, low), (pop, high)] {
        let made = _assemble(&raised(create_reg(code, register)), at + out.len() as u64, true)?;
        out.extend(made.code);
    }
    Some(Emitted::new(out))
}

/// `idiv` or `div` by a register.
pub fn divide(
    name: &str,
    divisor: RegId,
    at: At,
) -> Option<Emitted> {
    if name != "idiv" && name != "div" {
        return None;
    }
    let width = width_of(divisor)?;
    let code = code_of!(Upper(name), "_RM", width * 8)?;
    _assemble(&raised(create_reg(code, divisor)), at, true)
}

/// `lea into,[cell]` -- the address as a value, reading no memory.
pub fn address_of(
    into: RegId,
    cell: &ir::AddressRef,
    at: At,
) -> Option<Emitted> {
    let width = width_of(into)?;
    let code = code_of!("LEA_R", width * 8, "_M")?;
    let (built, relocated) = address_operand(cell, at.bits)?;
    // `lea r,[base]` is `mov r,base`, a byte shorter off rsp and r12
    // (`tryOptimizeLEAtoMOV`, X86RegisterInfo.cpp). Same width only: the pin's
    // `LEA64_32r` case (a 32-bit move of the base) is not translated.
    let bare = !relocated
        && built.index == Register::None
        && built.displacement == 0
        && built.segment_prefix == Register::None
        && built.base != Register::None
        && built.base != Register::RIP
        && built.base.size() == width as usize;
    if bare && at.bits >= 32 && matches!(width, 4 | 8) {
        return _assemble(
            &raised(create_reg_reg(code_of!("MOV_R", width * 8, "_RM", width * 8)?, into, RegId::from(built.base))),
            at,
            true,
        );
    }
    _assemble(&raised(create_reg_mem(code, into, built)), at, relocated)
}

/// `cell` as an encodable memory operand, and whether it is relocated: what
/// `lea` names, and so the registers it reads.
pub fn address_operand(
    cell: &ir::AddressRef,
    bits: u32,
) -> Option<(MemoryOperand, bool)> {
    if cell.addr.is_some() && cell.index_through == RegId::None {
        return place_operand(
            &ir::AddressRef { through: cell.through, ..ir::AddressRef::new(cell.addr) },
            bits == 64 && cell.through != RegId::None,
            false,
            bits,
        );
    }
    // A place and an index: the place's displacement is part of the address
    // (`lea ebx,[esp+edx*4+12]` lost its 12: bintree under --isel=dag).
    if cell.addr.is_some() && cell.through != RegId::None {
        return _scaled_operand(cell, bits);
    }
    if cell.through == RegId::None && cell.index_through == RegId::None {
        return None;
    }
    let size = if cell.disp_width != 0 {
        displacement_in(cell.disp_width, bits)
    } else {
        _displacement_size(cell.through, cell.index_through, cell.offset, bits)
    };
    // No address to name, so the displacement is arithmetic and not a symbol.
    Some((memory_operand(cell.through, cell.index_through, cell.scale, cell.offset, size, RegId::None), false))
}

/// `bt reg, imm8`: the carry is the bit.
pub fn bit_test_immediate(
    register: RegId,
    bit: i64,
    at: At,
) -> Option<Emitted> {
    let width = width_of(register)?;
    if ![2, 4, 8].contains(&width) {
        return None;
    }
    let code = code_of!("BT_RM", width * 8, "_IMM8")?;
    let bit = u32::try_from(bit).ok().filter(|bit| *bit < 256)?;
    _assemble(&raised(Instruction::with2(code, register.iced(), bit).map_err(|error| error.to_string())), at, true)
}

/// `bt [cell], imm8`: the carry is the bit.
pub fn bit_test_memory(
    cell: &ir::Mem,
    bit: i64,
    at: At,
) -> Option<Emitted> {
    if ![2, 4, 8].contains(&cell.width) {
        return None;
    }
    let (r#where, relocated) = operand_of(cell, at.bits)?;
    let code = code_of!("BT_RM", cell.width * 8, "_IMM8")?;
    let bit = u32::try_from(bit).ok().filter(|bit| *bit < 256)?;
    _assemble(&raised(Instruction::with2(code, r#where, bit).map_err(|error| error.to_string())), at, relocated)
}

/// `cmp a,b` or `test a,b` -- both flags-only, and not the same question.
pub fn compare_registers(
    name: &str,
    one: RegId,
    other: RegId,
    at: At,
) -> Option<Emitted> {
    if name == "cmp" {
        return arith("cmp", one, other, at);
    }
    if name != "test" && name != "bt" {
        return None;
    }
    let width = width_of(one)?;
    if width_of(other) != Some(width) {
        return None;
    }
    let code = if name == "bt" {
        code_of!("BT_RM", width * 8, "_R", width * 8)?
    } else {
        code_of!("TEST_RM", width * 8, "_R", width * 8)?
    };
    _assemble(&raised(create_reg_reg(code, one, other)), at, true)
}

/// `test [cell], reg`.
pub fn test_mem_reg(
    cell: &ir::Mem,
    source: RegId,
    at: At,
) -> Option<Emitted> {
    let width = width_of(source)?;
    let (r#where, relocated) = operand_of(cell, at.bits)?;
    if i64::from(cell.width) != width {
        return None;
    }
    let code = code_of!("TEST_RM", width * 8, "_R", width * 8)?;
    _assemble(&raised(create_mem_reg(code, r#where, source)), at, relocated)
}

/// `cmp dest,[cell]`. Flags are the whole result, so there is no dest.
pub fn compare_mem(
    dest: RegId,
    cell: &ir::Mem,
    at: At,
) -> Option<Emitted> {
    arith_mem("cmp", dest, cell, at)
}

/// The segment registers, which are not values and which an instruction
/// still names.
pub static SEGMENTS: LazyLock<IndexMap<RegId, &'static str>> = LazyLock::new(|| {
    IndexMap::from_iter([
        (RegId::CS, "CS"),
        (RegId::DS, "DS"),
        (RegId::ES, "ES"),
        (RegId::SS, "SS"),
        (RegId::FS, "FS"),
        (RegId::GS, "GS"),
    ])
});

/// `push cs` and its kind, at the width the push actually moves.
pub fn push_segment(
    one: RegId,
    width: i64,
    at: At,
) -> Option<Emitted> {
    let named = SEGMENTS.get(&one)?;
    let code = code_of!("PUSH", if width == 4 { "D" } else { "W" }, "_", named)?;
    // Named even though the opcode implies it: iced wants the operand.
    _assemble(&raised(create_reg(code, one)), at, true)
}

/// `pop es` and its kind. BC saves es around a far-pointer access.
pub fn pop_segment(
    one: RegId,
    width: i64,
    at: At,
) -> Option<Emitted> {
    let named = SEGMENTS.get(&one)?;
    if one == RegId::CS {
        // popping cs is not an instruction on anything after the 8086
        return None;
    }
    let code = code_of!("POP", if width == 4 { "D" } else { "W" }, "_", named)?;
    _assemble(&raised(create_reg(code, one)), at, true)
}

/// `rep stosw` and its kind, at this pass's own 16-bit address size.
pub fn fill(
    name: &str,
    at: At,
    repeated: bool,
) -> Option<Emitted> {
    let make = match name {
        "stosb" => Instruction::with_stosb,
        "stosw" => Instruction::with_stosw,
        "stosd" => Instruction::with_stosd,
        "stosq" => Instruction::with_stosq,
        _ => return None,
    };
    let prefix = if repeated { RepPrefixKind::Repe } else { RepPrefixKind::None };
    _assemble(&raised(make(at.bits, prefix).map_err(|error| error.to_string())), at, true)
}

/// `movs{b,w,d}`, with `rep` where it repeats: `over:si`, ds where none, to
/// `es:di`.
pub fn copy(
    name: &str,
    over: RegId,
    at: At,
    repeated: bool,
) -> Option<Emitted> {
    let make = match name {
        "movsb" => Instruction::with_movsb,
        "movsw" => Instruction::with_movsw,
        "movsd" => Instruction::with_movsd,
        "movsq" => Instruction::with_movsq,
        _ => return None,
    };
    let prefix = if repeated { RepPrefixKind::Repe } else { RepPrefixKind::None };
    _assemble(&raised(make(at.bits, over.iced(), prefix).map_err(|error| error.to_string())), at, true)
}

/// The shifts and rotates.
pub const SHIFTS: [&str; 8] = ["shl", "shr", "sar", "rol", "ror", "rcl", "rcr", "sal"];

/// `shld`/`shrd dest,other,count` -- two registers shifted as one number.
pub fn funnel(
    name: &str,
    dest: RegId,
    other: RegId,
    count: Option<i64>,
    at: At,
) -> Option<Emitted> {
    let width = width_of(dest).filter(|bytes| matches!(bytes, 2 | 4 | 8) && width_of(other) == Some(*bytes))?;
    if !["shld", "shrd"].contains(&name) {
        return None;
    }
    let opcode = name.to_uppercase();
    let bits = width * 8;
    let Some(count) = count else {
        let code = code_of!(opcode, "_RM", bits, "_R", bits, "_CL")?;
        return _assemble(&raised(create_reg_reg_reg(code, dest, other, RegId::CL)), at, true);
    };
    let code = code_of!(opcode, "_RM", bits, "_R", bits, "_IMM8")?;
    _assemble(&raised(create_reg_reg_i32(code, dest, other, count)), at, true)
}

/// `shld`/`shrd` of a cell by `other`: the cell is both the destination and
/// the first source.
pub fn funnel_mem(
    name: &str,
    cell: &ir::Mem,
    other: RegId,
    count: Option<i64>,
    at: At,
) -> Option<Emitted> {
    if !["shld", "shrd"].contains(&name) || width_of(other) != Some(i64::from(cell.width)) {
        return None;
    }
    let (r#where, relocated) = operand_of(cell, at.bits)?;
    let bits = i64::from(cell.width) * 8;
    let opcode = name.to_uppercase();
    let instruction = match count {
        None => {
            raised(create_mem_reg_reg(code_of!(opcode, "_RM", bits, "_R", bits, "_CL")?, r#where, other, RegId::CL))
        }
        Some(count) => {
            raised(create_mem_reg_i32(code_of!(opcode, "_RM", bits, "_R", bits, "_IMM8")?, r#where, other, count))
        }
    };
    _assemble(&instruction, at, relocated)
}

/// A count in cx or ecx is one in cl: every shift and rotate reads only `count
/// & 31`.
fn _cl(count: Option<RegId>) -> bool {
    matches!(count, Some(RegId::CL | RegId::CX | RegId::ECX | RegId::RCX))
}

/// Shift a register or spill cell. `count` of None means by cl.
pub fn shift(
    name: &str,
    dest: RegisterOrCell<'_>,
    count: Option<i64>,
    at: At,
) -> Option<Emitted> {
    if !SHIFTS.contains(&name) {
        return None;
    }
    let built = match dest {
        RegisterOrCell::Mem(cell) => Some(operand_of(cell, at.bits)?),
        RegisterOrCell::Reg(_) => None,
    };
    let width = match dest {
        RegisterOrCell::Mem(cell) => i64::from(cell.width),
        RegisterOrCell::Reg(register) => width_of(register)?,
    };
    let relocated = built.is_some_and(|(_, relocated)| relocated);
    let upper = name.to_uppercase();
    let Some(count) = count else {
        let code = code_of!(upper, "_RM", width * 8, "_CL")?;
        let instruction = match (dest, built) {
            (RegisterOrCell::Mem(_), Some((r#where, _))) => raised(create_mem_reg(code, r#where, RegId::CL)),
            (RegisterOrCell::Reg(register), _) => raised(create_reg_reg(code, register, RegId::CL)),
            _ => unreachable!("a cell has its operand"),
        };
        return _assemble(&instruction, at, relocated);
    };
    // `shl reg,1` has its own opcode, and iced models the implicit 1 as a
    // real operand, so it is built with the count.
    for shape in [format!("{upper}_RM{}_1", width * 8), format!("{upper}_RM{}_IMM8", width * 8)] {
        if shape.ends_with("_1") && count != 1 {
            continue;
        }
        let Some(code) = _code(&shape) else {
            continue;
        };
        let instruction = match (dest, built) {
            (RegisterOrCell::Mem(_), Some((r#where, _))) => raised(create_mem_i32(code, r#where, count)),
            (RegisterOrCell::Reg(register), _) => raised(create_reg_i32(code, register, count)),
            _ => unreachable!("a cell has its operand"),
        };
        if let Some(made) = _assemble(&instruction, at, relocated) {
            return Some(made);
        }
    }
    None
}

/// The popping x87 arithmetic: `faddp st(1),st(0)` and its kind.
pub const FLOAT_POP: [&str; 6] = ["faddp", "fsubp", "fmulp", "fdivp", "fsubrp", "fdivrp"];
pub const STACK_REGISTERS: [RegId; 8] =
    [RegId::ST0, RegId::ST1, RegId::ST2, RegId::ST3, RegId::ST4, RegId::ST5, RegId::ST6, RegId::ST7];

/// Python's `STACK_REGISTERS[index]`, which raises past the end.
fn stack_register(index: u32) -> RegId {
    *STACK_REGISTERS.get(index as usize).unwrap_or_else(|| panic!("tuple index out of range"))
}

/// `faddp st(i),st(0)` -- the arithmetic that pops its own operand.
pub fn float_pop(
    name: &str,
    index: u32,
    at: At,
) -> Option<Emitted> {
    if !FLOAT_POP.contains(&name) || (index as usize) >= STACK_REGISTERS.len() {
        return None;
    }
    let code = code_of!(Upper(name), "_STI_ST0")?;
    _assemble(&raised(create_reg_reg(code, stack_register(index), RegId::ST0)), at, true)
}

fn st_index(one: &Loc) -> Option<u32> {
    one.st_index()
}

/// Select explicit stack operands without changing their evaluation order.
pub fn float_stack(
    what: &Semantics,
    at: At,
) -> Option<Emitted> {
    if what.dests.iter().chain(&what.sources).filter_map(st_index).any(|index| index as usize >= STACK_REGISTERS.len())
    {
        return None;
    }
    let (dests, sources) = (&what.dests, &what.sources);
    let name = what.name.as_deref();
    // FLOAT_LOAD, "fld", (St(0),), (St(index),)
    let fld = (what.op == Operation::FloatLoad
        && name == Some("fld")
        && dests.len() == 1
        && st_index(&dests[0]) == Some(0)
        && sources.len() == 1)
        .then(|| st_index(&sources[0]))
        .flatten();
    if let Some(index) = fld {
        return _assemble(&raised(create_reg(Code::Fld_sti, stack_register(index))), at, true);
    }
    // EXCHANGE, "fxch", (St(0), St(index)), sources == dests
    let fxch = (what.op == Operation::Exchange
        && name == Some("fxch")
        && dests.len() == 2
        && st_index(&dests[0]) == Some(0)
        && sources == dests)
        .then(|| st_index(&dests[1]))
        .flatten();
    if let Some(index) = fxch {
        return _assemble(&raised(create_reg_reg(Code::Fxch_st0_sti, RegId::ST0, stack_register(index))), at, true);
    }
    // COMPARE, "fcom", "fcomp", "fucom" or "fucomp", (), (St(0), St(index)):
    // st(0) against any slot, popped or not; the `u` forms do not signal on a
    // quiet NaN
    let compare =
        (what.op == Operation::Compare && dests.is_empty() && sources.len() == 2 && st_index(&sources[0]) == Some(0))
            .then(|| st_index(&sources[1]))
            .flatten();
    if let (
        Some(index),
        Some(name @ ("fcom" | "fcomp" | "fucom" | "fucomp" | "fcomi" | "fcomip" | "fucomi" | "fucomip")),
    ) = (compare, name)
    {
        let code = match name {
            "fcom" => Code::Fcom_st0_sti,
            "fcomp" => Code::Fcomp_st0_sti,
            "fucom" => Code::Fucom_st0_sti,
            "fcomi" => Code::Fcomi_st0_sti,
            "fcomip" => Code::Fcomip_st0_sti,
            "fucomi" => Code::Fucomi_st0_sti,
            "fucomip" => Code::Fucomip_st0_sti,
            _ => Code::Fucomp_st0_sti,
        };
        return _assemble(&raised(create_reg_reg(code, RegId::ST0, stack_register(index))), at, true);
    }
    // SELECT, "fcmovcc", (St(0),), (St(0), St(index))
    let fcmov = (what.op == Operation::Select
        && dests.len() == 1
        && st_index(&dests[0]) == Some(0)
        && sources.len() == 2
        && st_index(&sources[0]) == Some(0))
    .then(|| st_index(&sources[1]))
    .flatten();
    if let (Some(index), Some(name)) = (fcmov, name) {
        let code = match name {
            "fcmovb" => Code::Fcmovb_st0_sti,
            "fcmovnb" => Code::Fcmovnb_st0_sti,
            "fcmove" => Code::Fcmove_st0_sti,
            "fcmovne" => Code::Fcmovne_st0_sti,
            "fcmovbe" => Code::Fcmovbe_st0_sti,
            "fcmovnbe" => Code::Fcmovnbe_st0_sti,
            "fcmovu" => Code::Fcmovu_st0_sti,
            "fcmovnu" => Code::Fcmovnu_st0_sti,
            _ => return None,
        };
        return _assemble(&raised(create_reg_reg(code, RegId::ST0, stack_register(index))), at, true);
    }
    // FLOAT_ARITH, name, (St(dest),), (left, St(source)) if left == dests[0]
    let arith = (what.op == Operation::FloatArith && dests.len() == 1 && sources.len() == 2 && sources[0] == dests[0])
        .then(|| st_index(&dests[0]).zip(st_index(&sources[1])))
        .flatten();
    if let Some((dest, source)) = arith {
        let name = name.unwrap_or("None");
        // Its operands are st(0) and st(1), and no other.
        if name == "fscale" {
            return ((dest, source) == (0, 1)).then(|| bare(name, at)).flatten();
        }
        if !["fadd", "fsub", "fsubr", "fmul", "fdiv", "fdivr"].contains(&name) || (dest != 0 && source != 0) {
            return None;
        }
        let form = if dest == 0 { "ST0_STI" } else { "STI_ST0" };
        let code = code_of!(Upper(name), "_", form)?;
        return _assemble(&raised(create_reg_reg(code, stack_register(dest), stack_register(source))), at, true);
    }
    None
}

/// `idiv [x]` -- the divisor in memory rather than a register.
pub fn divide_mem(
    name: &str,
    cell: &ir::Mem,
    at: At,
) -> Option<Emitted> {
    if name != "idiv" && name != "div" {
        return None;
    }
    let built = operand_of(cell, at.bits);
    // `div m8` takes AX by a byte divisor, which `memory_widths` leaves out.
    if built.is_none() || (cell.width != 1 && !memory_widths(at).contains(&cell.width)) {
        return None;
    }
    let (r#where, relocated) = built?;
    let code = code_of!(Upper(name), "_RM", cell.width * 8)?;
    _assemble(&raised(create_mem(code, r#where)), at, relocated)
}

/// The one-operand `imul`/`mul`, whose result is dx:ax and is not encoded.
pub fn multiply(
    name: &str,
    source: RegisterOrCell<'_>,
    at: At,
) -> Option<Emitted> {
    if name != "imul" && name != "mul" {
        return None;
    }
    let upper = name.to_uppercase();
    match source {
        RegisterOrCell::Mem(cell) => {
            let built = operand_of(cell, at.bits);
            // `mul m8` takes AL by a byte factor, which `memory_widths` leaves
            // out.
            if built.is_none() || (cell.width != 1 && !memory_widths(at).contains(&cell.width)) {
                return None;
            }
            let (r#where, relocated) = built?;
            let code = code_of!(upper, "_RM", cell.width * 8)?;
            _assemble(&raised(create_mem(code, r#where)), at, relocated)
        }
        RegisterOrCell::Reg(register) => {
            let width = width_of(register)?;
            let code = code_of!(upper, "_RM", width * 8)?;
            _assemble(&raised(create_reg(code, register)), at, true)
        }
    }
}

/// `imul eax,ecx` and `imul ax,[x],3` -- the forms that name their result.
pub fn multiply_into(
    dest: RegId,
    source: RegisterOrCell<'_>,
    value: Option<i64>,
    at: At,
) -> Option<Emitted> {
    let width = width_of(dest)?;
    let bits = width * 8;
    let source = match source {
        RegisterOrCell::Mem(cell) => {
            let built = operand_of(cell, at.bits);
            if built.is_none() || i64::from(cell.width) != width {
                return None;
            }
            let (r#where, relocated) = built?;
            let Some(value) = value else {
                let code = code_of!("IMUL_R", bits, "_RM", bits)?;
                return _assemble(&raised(create_reg_mem(code, dest, r#where)), at, relocated);
            };
            // A quadword takes a 32-bit immediate, sign-extended.
            let immediate = if fits_in_a_byte(value) { 8 } else { bits.min(32) };
            let code = code_of!("IMUL_R", bits, "_RM", bits, "_IMM", immediate)?;
            return _assemble(&raised(create_reg_mem_i32(code, dest, r#where, value)), at, relocated);
        }
        RegisterOrCell::Reg(register) => register,
    };
    if width_of(source) != Some(width) {
        return None;
    }
    let Some(value) = value else {
        let code = code_of!("IMUL_R", bits, "_RM", bits)?;
        return _assemble(&raised(create_reg_reg(code, dest, source)), at, true);
    };
    // A quadword takes a 32-bit immediate, sign-extended.
    let immediate = if fits_in_a_byte(value) { 8 } else { bits.min(32) };
    let code = code_of!("IMUL_R", bits, "_RM", bits, "_IMM", immediate)?;
    _assemble(&raised(create_reg_reg_i32(code, dest, source, value)), at, true)
}

/// Each segment register a far pointer can be loaded into with its offset.
pub static FAR_LOADS: LazyLock<IndexMap<RegId, (&'static str, &'static str)>> = LazyLock::new(|| {
    IndexMap::from_iter([
        (RegId::ES, ("les", "LES_R16_M1616")),
        (RegId::FS, ("lfs", "LFS_R16_M1616")),
        (RegId::GS, ("lgs", "LGS_R16_M1616")),
        (RegId::DS, ("lds", "LDS_R16_M1616")),
    ])
});

/// `les bx,[cell]`: a far pointer's offset word into `into` and its segment
/// word into `segment`.
pub fn far_load(
    name: &str,
    into: RegId,
    segment: RegId,
    cell: &ir::Mem,
    at: At,
) -> Option<Emitted> {
    let (spelled, code_name) = FAR_LOADS.get(&segment).copied().unwrap_or(("", ""));
    let built = operand_of(cell, at.bits);
    if name != spelled
        || built.is_none()
        || cell.width != 4
        || width_of(into) != Some(2)
        || SEGMENTS.contains_key(&into)
    {
        return None;
    }
    let code = _code(code_name)?;
    let (r#where, relocated) = built?;
    _assemble(&raised(create_reg_mem(code, into, r#where)), at, relocated)
}

/// `mov es,[si+2]` and `mov [x],es` -- how a far pointer is loaded.
pub fn move_segment(
    into: RegId,
    outof: RegisterOrCell<'_>,
    at: At,
) -> Option<Emitted> {
    let both = match outof {
        RegisterOrCell::Reg(outof) if SEGMENTS.contains_key(&into) && SEGMENTS.contains_key(&outof) => Some(outof),
        _ => None,
    };
    if let Some(outof) = both {
        // No `mov sreg,sreg`: through the stack, which writes no flags.
        let pushed = push_segment(outof, 2, at);
        let popped = match &pushed {
            None => None,
            Some(pushed) => pop_segment(into, 2, at + pushed.code.len() as u64),
        };
        let (pushed, popped) = (pushed?, popped?);
        return Some(Emitted::new([pushed.code, popped.code].concat()));
    }
    if SEGMENTS.contains_key(&into) {
        let code = _code("MOV_SREG_RM16")?;
        return match outof {
            RegisterOrCell::Mem(cell) => {
                let (built, relocated) = operand_of(cell, at.bits)?;
                _assemble(&raised(create_reg_mem(code, into, built)), at, relocated)
            }
            RegisterOrCell::Reg(outof) => _assemble(&raised(create_reg_reg(code, into, outof)), at, true),
        };
    }
    let code = _code("MOV_RM16_SREG")?;
    let RegisterOrCell::Reg(outof) = outof else {
        return None;
    };
    if !SEGMENTS.contains_key(&outof) {
        return None;
    }
    _assemble(&raised(create_reg_reg(code, into, outof)), at, true)
}

/// `pop cs` is 8086-only, so cs is not here.
pub static _POP_SEGMENT: LazyLock<IndexMap<RegId, &'static str>> = LazyLock::new(|| {
    IndexMap::from_iter([
        (RegId::DS, "POPW_DS"),
        (RegId::ES, "POPW_ES"),
        (RegId::SS, "POPW_SS"),
        (RegId::FS, "POPW_FS"),
        (RegId::GS, "POPW_GS"),
    ])
});

/// `push 0A000h / pop es` -- a constant into a segment register.
pub fn load_segment(
    into: RegId,
    value: i64,
    at: At,
) -> Option<Emitted> {
    let named = _POP_SEGMENT.get(&into);
    let push = _code("PUSH_IMM16");
    let (Some(named), Some(push)) = (named, push) else {
        return None;
    };
    let pop = _code(named)?;
    let mut out = Vec::new();
    for made in [raised(create_u32(push, value & 0xFFFF)), raised(create_reg(pop, into))] {
        let got = _assemble(&made, at + out.len() as u64, true)?;
        out.extend(got.code);
    }
    Some(Emitted::new(out))
}

/// `mov [bx+2],ds` -- half a far pointer written out.
pub fn store_segment(
    cell: &ir::Mem,
    outof: RegId,
    at: At,
) -> Option<Emitted> {
    if !SEGMENTS.contains_key(&outof) {
        return None;
    }
    let built = operand_of(cell, at.bits);
    let code = _code("MOV_RM16_SREG");
    let (Some((r#where, relocated)), Some(code)) = (built, code) else {
        return None;
    };
    _assemble(&raised(create_mem_reg(code, r#where, outof)), at, relocated)
}

/// `add word ptr [bp-16h],4` -- accumulate into memory.
pub fn arith_into_imm(
    name: &str,
    cell: &ir::Mem,
    value: i64,
    at: At,
    relocated: bool,
) -> Option<Emitted> {
    arith_into_imm_locked(name, cell, value, at, relocated, false)
}

/// [`arith_into_imm`] with the `lock` prefix where `lock` says.
fn arith_into_imm_locked(
    name: &str,
    cell: &ir::Mem,
    value: i64,
    at: At,
    relocated: bool,
    lock: bool,
) -> Option<Emitted> {
    let built = operand_of(cell, at.bits);
    if !TWO_OPERAND.contains(&name) || built.is_none() || ![1, 2, 4, 8].contains(&cell.width) {
        return None;
    }
    let (r#where, symbolic) = built?;
    let width = i64::from(cell.width);
    let mut value = _immediate(value, width);
    if width == 1 {
        value = ((value & 0xFF) ^ 0x80) - 0x80;
    }
    // A quadword takes a sign-extended dword at most.
    let widest = if width == 8 { 32 } else { width * 8 };
    if width == 8 && i32::try_from(value).is_err() {
        return None;
    }
    let all: Vec<i64> = if fits_in_a_byte(value) && !relocated { vec![8, widest] } else { vec![widest] };
    for bits in all {
        let Some(code) = code_of!(Upper(name), "_RM", width * 8, "_IMM", bits) else {
            continue;
        };
        match create_mem_i32(code, r#where, value) {
            Ok(made) => return assembled_locked(made, lock, at, symbolic),
            Err(_) => continue,
        }
    }
    None
}

/// `xchg cx,ax`, which has a one-byte form against the accumulator.
pub fn exchange(
    one: RegId,
    other: RegId,
    at: At,
) -> Option<Emitted> {
    let width = width_of(one)?;
    if width_of(other) != Some(width) {
        return None;
    }
    let accumulator = if width == 2 { "AX" } else { "EAX" };
    for shape in [format!("XCHG_R{}_{accumulator}", width * 8), format!("XCHG_RM{}_R{}", width * 8, width * 8)] {
        let Some(code) = _code(&shape) else {
            continue;
        };
        if let Some(made) = _assemble(&raised(create_reg_reg(code, one, other)), at, true) {
            return Some(made);
        }
    }
    None
}

/// Exchange a register with a same-width memory cell.
pub fn exchange_mem(
    register: RegId,
    cell: &ir::Mem,
    at: At,
) -> Option<Emitted> {
    let width = width_of(register);
    let built = operand_of(cell, at.bits);
    let Some(width) = width.filter(|width| [1, 2, 4].contains(width) || (*width == 8 && at.bits == 64)) else {
        return None;
    };
    let Some((r#where, relocated)) = built.filter(|_| i64::from(cell.width) == width) else {
        return None;
    };
    let code = code_of!("XCHG_RM", width * 8, "_R", width * 8)?;
    _assemble(&raised(create_mem_reg(code, r#where, register)), at, relocated)
}

/// `neg`, `not`, `inc` or `dec` of a memory cell, with `lock` where it says.
pub fn unary_mem(
    name: &str,
    cell: &ir::Mem,
    at: At,
    lock: bool,
) -> Option<Emitted> {
    if !ONE_OPERAND.contains(&name) {
        return None;
    }
    let built = operand_of(cell, at.bits);
    if built.is_none() || !(cell.width == 1 || memory_widths(at).contains(&cell.width)) {
        return None;
    }
    let (r#where, relocated) = built?;
    let code = code_of!(Upper(name), "_RM", cell.width * 8)?;
    assembled_locked(raised(create_mem(code, r#where)), lock, at, relocated)
}

fn reg_of(one: &Loc) -> Option<RegId> {
    match one {
        Loc::Reg(reg) => Some(reg.register),
        _ => None,
    }
}

fn mem_of(one: &Loc) -> Option<&ir::Mem> {
    match one {
        Loc::Mem(cell) => Some(cell),
        _ => None,
    }
}

fn imm_of(one: &Loc) -> Option<i64> {
    match one {
        Loc::Imm(imm) => Some(imm.value),
        _ => None,
    }
}

/// `emit_in` in real mode, which the tests of this crate are written for.
#[cfg(test)]
pub fn emit(
    what: &Semantics,
    at: u64,
    r#where: Option<Where<'_>>,
    short: bool,
    relocated: bool,
    held: Option<&HeldMap>,
) -> Option<Emitted> {
    emit_in(BITNESS, what, at, r#where, short, relocated, held)
}

/// A scalar SSE instruction: the xmm operand is the one the iced Code names
/// `xmm`, its memory twin `xmmm<bits>`, the bits those of the source
/// (`cvtss2sd` reads 32). Operands are (destination, source), or the two
/// sources of a compare; a binary's first source is its destination.
fn scalar_sse(
    what: &Semantics,
    at: At,
) -> Option<Emitted> {
    let (dests, sources) = (&what.dests, &what.sources);
    // `movss_low`/`movsd_low` are the register moves that merge; same bytes.
    let name = what.name.as_deref()?.trim_end_matches("_x").trim_end_matches("_low").trim_end_matches("_high");
    // A copy between xmm registers is `movaps` (`X86InstrInfo::copyPhysReg`);
    // the allocator names every copy `mov`. One to or from memory is the
    // scalar's own move, as a spill of an `FR32`/`FR64` is (`MOVSSmr`,
    // `MOVSDmr`): `movaps` would touch 16 bytes of a 4 or 8 byte slot.
    let in_memory = dests
        .iter()
        .chain(sources)
        .find_map(
            |one| match one {
                Loc::Mem(cell) => Some(cell.width),
                _ => None,
            },
        );
    let name = match (name, what.op, in_memory) {
        ("mov", Operation::Move, Some(4)) => "movss",
        ("mov", Operation::Move, Some(8)) => "movsd",
        ("mov", Operation::Move, _) => "movaps",
        _ => name,
    };
    // `cmpss xmm0, xmm1, 0`: the predicate rides as an immediate byte.
    if let ([Loc::Reg(into)], [_, source, Loc::Imm(predicate)]) = (dests.as_slice(), sources.as_slice()) {
        let upper = Upper(name);
        // `shufps`/`shufpd` read the whole register.
        let bits = if name.ends_with("sd") {
            64
        } else if name.ends_with("ss") {
            32
        } else {
            128
        };
        let code = code_of!(upper, "_XMM_XMMM", bits, "_IMM8")?;
        return match source {
            Loc::Reg(outof) => {
                _assemble(&raised(create_reg_reg_i32(code, into.register, outof.register, predicate.value)), at, true)
            }
            Loc::Mem(cell) => {
                let (built, relocated) = operand_of(cell, at.bits)?;
                _assemble(&raised(create_reg_mem_i32(code, into.register, built, predicate.value)), at, relocated)
            }
            _ => None,
        };
    }
    let (first, second) = match (dests.len(), sources.len()) {
        (1, 2) => (&dests[0], &sources[1]),
        (1, 1) => (&dests[0], &sources[0]),
        (0, 2) => (&sources[0], &sources[1]),
        _ => return None,
    };
    // The bitwise operations and `movaps` take the whole register whatever the
    // scalar they carry (a `double` negated by `xorps` is an 8-byte value).
    let whole = matches!(name, "xorps" | "andps" | "andnps" | "orps" | "movaps");
    // An xmm register is held 16 bytes wide whatever scalar it carries: the
    // mnemonic says how much is read.
    let scalar = |source: &str| match source {
        "ss" => 32,
        "sd" => 64,
        _ => 128,
    };
    let read =
        match name.strip_prefix("cvtt").or_else(|| name.strip_prefix("cvt")).and_then(|rest| rest.split_once('2')) {
            // The two lanes `cvtdq2pd` and `cvtps2pd` widen are 64 bits.
            _ if matches!(name, "cvtdq2pd" | "cvtps2pd") => 64,
            Some((source, _)) => scalar(source),
            None => scalar(&name[name.len().saturating_sub(2)..]),
        };
    let bits = |one: &Loc| match one {
        _ if whole => 128,
        Loc::Reg(reg) if reg.register.is_xmm() && reg.width == 16 => read,
        Loc::Reg(reg) => reg.width * 8,
        Loc::Mem(cell) => cell.width * 8,
        _ => 0,
    };
    let xmm = |one: &Loc| reg_of(one).is_some_and(RegId::is_xmm);
    let upper = Upper(name);
    match (first, second) {
        (Loc::Reg(into), Loc::Reg(outof)) if xmm(first) && xmm(second) => {
            let code = code_of!(upper, "_XMM_XMMM", bits(second))?;
            _assemble(&raised(create_reg_reg(code, into.register, outof.register)), at, true)
        }
        // `pshufd`/`pshuflw`/`pshufhw xmm, xmm/m128, imm8`: the destination is
        // not the first source.
        (Loc::Reg(into), Loc::Imm(order)) if matches!(name, "pshufd" | "pshuflw" | "pshufhw") && sources.len() == 2 => {
            let code = code_of!(upper, "_XMM_XMMM128_IMM8")?;
            match &sources[0] {
                Loc::Reg(outof) => {
                    _assemble(&raised(create_reg_reg_i32(code, into.register, outof.register, order.value)), at, true)
                }
                Loc::Mem(cell) => {
                    let (built, relocated) = operand_of(cell, at.bits)?;
                    _assemble(&raised(create_reg_mem_i32(code, into.register, built, order.value)), at, relocated)
                }
                _ => None,
            }
        }
        // `pextrw r32, xmm, imm8`: a word lane into a general register.
        (Loc::Reg(into), Loc::Imm(lane)) if name == "pextrw" && sources.len() == 2 => {
            let Loc::Reg(outof) = &sources[0] else { return None };
            let code = Code::Pextrw_r32_xmm_imm8;
            _assemble(&raised(create_reg_reg_i32(code, into.register, outof.register, lane.value)), at, true)
        }
        // `pslld xmm, 3`: a vector shifted by an immediate count.
        (Loc::Reg(into), Loc::Imm(count)) if xmm(first) => {
            let code = code_of!(upper, "_XMM_IMM8")?;
            _assemble(&raised(create_reg_i32(code, into.register, count.value)), at, false)
        }
        // `movd xmm, m32`: the encoding names the source `RM32`.
        (Loc::Reg(into), Loc::Mem(cell)) if xmm(first) && name.trim_end_matches("_x") == "movd" => {
            let (built, relocated) = operand_of(cell, at.bits)?;
            _assemble(&raised(create_reg_mem(Code::Movd_xmm_rm32, into.register, built)), at, relocated)
        }
        // `movlps xmm, m64`: the encoding names the source `M64`.
        (Loc::Reg(into), Loc::Mem(cell)) if xmm(first) && name == "movlps" => {
            let (built, relocated) = operand_of(cell, at.bits)?;
            _assemble(&raised(create_reg_mem(Code::Movlps_xmm_m64, into.register, built)), at, relocated)
        }
        // `movhps xmm, m64`, likewise.
        (Loc::Reg(into), Loc::Mem(cell)) if xmm(first) && name == "movhps" => {
            let (built, relocated) = operand_of(cell, at.bits)?;
            _assemble(&raised(create_reg_mem(Code::Movhps_xmm_m64, into.register, built)), at, relocated)
        }
        (Loc::Reg(into), Loc::Mem(cell)) if xmm(first) && !name.starts_with("cvtsi2") => {
            let code = code_of!(upper, "_XMM_XMMM", bits(second))?;
            let (built, relocated) = operand_of(cell, at.bits)?;
            _assemble(&raised(create_reg_mem(code, into.register, built)), at, relocated)
        }
        // `movd m32, xmm`: the encoding names the destination `RM32`.
        (Loc::Mem(cell), Loc::Reg(outof)) if xmm(second) && name.trim_end_matches("_x") == "movd" => {
            let (built, relocated) = operand_of(cell, at.bits)?;
            _assemble(&raised(create_mem_reg(Code::Movd_rm32_xmm, built, outof.register)), at, relocated)
        }
        // `movlps`/`movhps m64, xmm`: the encoding names the destination `M64`.
        (Loc::Mem(cell), Loc::Reg(outof)) if xmm(second) && matches!(name, "movlps" | "movhps") => {
            let code = if name == "movlps" { Code::Movlps_m64_xmm } else { Code::Movhps_m64_xmm };
            let (built, relocated) = operand_of(cell, at.bits)?;
            _assemble(&raised(create_mem_reg(code, built, outof.register)), at, relocated)
        }
        (Loc::Mem(cell), Loc::Reg(outof)) if xmm(second) => {
            let code = code_of!(upper, "_XMMM", bits(first), "_XMM")?;
            let (built, relocated) = operand_of(cell, at.bits)?;
            _assemble(&raised(create_mem_reg(code, built, outof.register)), at, relocated)
        }
        // movd/movq: between an integer register and an xmm register.
        (Loc::Reg(into), Loc::Reg(outof)) if matches!(name, "movq" | "movd") && !xmm(first) => {
            let code = code_of!(upper, "_RM", into.width * 8, "_XMM")?;
            _assemble(&raised(create_reg_reg(code, into.register, outof.register)), at, true)
        }
        (Loc::Reg(into), Loc::Reg(outof)) if matches!(name, "movq" | "movd") => {
            let code = code_of!(upper, "_XMM_RM", outof.width * 8)?;
            _assemble(&raised(create_reg_reg(code, into.register, outof.register)), at, true)
        }
        // `pmovmskb r32, xmm`: the sign bit of each lane in a general register.
        (Loc::Reg(into), Loc::Reg(outof)) if matches!(name, "pmovmskb" | "movmskps") => {
            let code = code_of!(upper, "_R", into.width * 8, "_XMM")?;
            _assemble(&raised(create_reg_reg(code, into.register, outof.register)), at, true)
        }
        // cvttsd2si: an integer register from an xmm register or memory.
        (Loc::Reg(into), source) if !xmm(first) => {
            let code = code_of!(upper, "_R", into.width * 8, "_XMMM", bits(source))?;
            match source {
                Loc::Reg(outof) => _assemble(&raised(create_reg_reg(code, into.register, outof.register)), at, true),
                Loc::Mem(cell) => {
                    let (built, relocated) = operand_of(cell, at.bits)?;
                    _assemble(&raised(create_reg_mem(code, into.register, built)), at, relocated)
                }
                _ => None,
            }
        }
        // cvtsi2sd: an xmm register from an integer register or memory.
        (Loc::Reg(into), source) => {
            let code = code_of!(upper, "_XMM_RM", bits(source))?;
            match source {
                Loc::Reg(outof) => _assemble(&raised(create_reg_reg(code, into.register, outof.register)), at, true),
                Loc::Mem(cell) => {
                    let (built, relocated) = operand_of(cell, at.bits)?;
                    _assemble(&raised(create_reg_mem(code, into.register, built)), at, relocated)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// `emit` in `bits`-bit mode: 16 or 32, the target's object format says.
pub fn emit_in(
    bits: u32,
    what: &Semantics,
    at: u64,
    r#where: Option<Where<'_>>,
    short: bool,
    relocated: bool,
    held: Option<&HeldMap>,
) -> Option<Emitted> {
    let at = At { ip: at, bits };
    // Once, over every operand, rather than at each register site below.
    let truthy = match r#where {
        None => false,
        Some(Where::One(map)) => !map.is_empty(),
        Some(Where::Pair(..)) => true,
    };
    let remapped;
    let what = if truthy || held.is_some_and(|held| !held.is_empty()) {
        // By side: one map cannot say two things about eax.
        let (into, outof) = match r#where {
            None => (None, None),
            Some(Where::One(map)) => (Some(map), Some(map)),
            Some(Where::Pair(into, outof)) => (Some(into), Some(outof)),
        };
        remapped = Semantics {
            dests: what.dests.iter().map(|one| _operand(one, into, held)).collect(),
            sources: what.sources.iter().map(|one| _operand(one, outof, held)).collect(),
            ..what.clone()
        };
        &remapped
    } else {
        what
    };

    let all = || what.dests.iter().chain(&what.sources);
    // A Held that reached here is one the allocation had no register for.
    if all().any(|one| matches!(one, Loc::Held(_))) {
        return None;
    }
    // A cell whose address value nothing placed.
    if all().any(|one| {
        matches!(
            one,
            Loc::Mem(cell) if cell.base.is_some() && cell.through == RegId::None
        )
    }) {
        return None;
    }

    let (dests, sources) = (&what.dests, &what.sources);
    let name = what.name.as_deref().unwrap_or("");
    if matches!(
        what.op,
        Operation::FloatLoad | Operation::FloatArith | Operation::Exchange | Operation::Select
    )
        && !sources.is_empty()
        && all().all(|operand| operand.st_index().is_some())
    {
        return float_stack(what, at);
    }
    let op = what.op;
    let seg = |register: RegId| SEGMENTS.contains_key(&register);
    // `lock` is valid on a read-modify-write of a cell; a prefix no arm below
    // applies is a refusal, not a dropped byte.
    if what.lock && !(matches!(op, Operation::Binary | Operation::Unary) && matches!(dests.first(), Some(Loc::Mem(_))))
    {
        return None;
    }

    // `cvttss2si rax, [slot]` names no xmm register.
    if name.starts_with("cvtt") || all().any(|operand| reg_of(operand).is_some_and(RegId::is_xmm)) {
        return scalar_sse(what, at);
    }

    if op == Operation::Extend
        && matches!(what.name.as_deref(), Some("movsx" | "movzx"))
        && dests.len() == 1
        && sources.len() == 1
    {
        let upper = name.to_uppercase();
        let wide = |register: RegId| width_of(register).unwrap_or(0);
        match (&dests[0], &sources[0]) {
            // A dword widened to a quadword: `movsxd`; and the zero extension
            // is the dword move, which zeroes the upper half of the register it
            // writes.
            (Loc::Reg(into), Loc::Reg(outof)) if wide(into.register) == 8 && wide(outof.register) == 4 => {
                if let Some(short) = extended_in_place(name, into.register, outof.register, at) {
                    return Some(short);
                }
                let (code, into) = if name == "movzx" {
                    (Code::Mov_r32_rm32, into.register.full_register32())
                } else {
                    (Code::Movsxd_r64_rm32, into.register)
                };
                return _assemble(&raised(create_reg_reg(code, into, outof.register)), at, true);
            }
            (Loc::Reg(into), Loc::Mem(cell)) if wide(into.register) == 8 && cell.width == 4 => {
                let (built, relocated) = operand_of(cell, at.bits)?;
                let (code, into) = if name == "movzx" {
                    (Code::Mov_r32_rm32, into.register.full_register32())
                } else {
                    (Code::Movsxd_r64_rm32, into.register)
                };
                return _assemble(&raised(create_reg_mem(code, into, built)), at, relocated);
            }
            (Loc::Reg(into), Loc::Reg(outof)) => {
                if let Some(short) = extended_in_place(name, into.register, outof.register, at) {
                    return Some(short);
                }
                let code = code_of!(upper, "_R", wide(into.register) * 8, "_RM", wide(outof.register) * 8);
                if let Some(code) = code {
                    if crate::registers::WIDTHS[&into.register] > crate::registers::WIDTHS[&outof.register] {
                        return _assemble(&raised(create_reg_reg(code, into.register, outof.register)), at, true);
                    }
                }
            }
            (Loc::Reg(into), Loc::Mem(cell)) => {
                let code = code_of!(upper, "_R", wide(into.register) * 8, "_RM", cell.width * 8);
                let built = operand_of(cell, at.bits);
                if let (Some(code), Some((r#where, relocated))) = (code, built) {
                    if crate::registers::WIDTHS[&into.register] > i64::from(cell.width) {
                        return _assemble(&raised(create_reg_mem(code, into.register, r#where)), at, relocated);
                    }
                }
            }
            _ => {}
        }
        return None;
    }
    if op == Operation::Move && dests.len() == 2 && sources.len() == 1 {
        if let (Some(into), Some(segment), Some(cell)) = (reg_of(&dests[0]), reg_of(&dests[1]), mem_of(&sources[0])) {
            return far_load(name, into, segment, cell, at);
        }
        return None;
    }
    if op == Operation::Move && dests.len() == 1 && sources.len() == 1 {
        return match (&dests[0], &sources[0]) {
            // Before the plain register move, which cannot say a segment
            // register and would refuse `mov ax,es`.
            (Loc::Reg(into), Loc::Mem(cell)) if seg(into.register) => {
                move_segment(into.register, RegisterOrCell::Mem(cell), at)
            }
            (Loc::Mem(cell), Loc::Reg(outof)) if seg(outof.register) => store_segment(cell, outof.register, at),
            (Loc::Reg(into), Loc::Reg(outof)) if seg(into.register) || seg(outof.register) => {
                move_segment(into.register, RegisterOrCell::Reg(outof.register), at)
            }
            // Before the plain immediate load, which would build the
            // `mov sreg,imm` the machine has no encoding for.
            (Loc::Reg(into), Loc::Imm(imm)) if seg(into.register) => load_segment(into.register, imm.value, at),
            (Loc::Reg(into), Loc::Reg(outof)) => r#move(into.register, outof.register, at),
            (Loc::Reg(into), Loc::Imm(imm)) if at.bits == 64 && imm.width == 4 && imm.address.is_some() => {
                load_symbol_zero_extended(into.register, at)
            }
            (Loc::Reg(into), Loc::Imm(imm))
                if at.bits == 64
                    && imm.address.is_some_and(|addr| addr.space == Space::External && !addr.linked_direct) =>
            {
                got_symbol(into.register, at)
            }
            (Loc::Reg(into), Loc::Imm(imm)) if at.bits == 64 && imm.address.is_some() => lea_symbol(into.register, at),
            (Loc::Reg(into), Loc::Imm(imm)) => load(into.register, imm.value, at),
            (Loc::Reg(into), Loc::Mem(cell)) => move_from(into.register, cell, at),
            (Loc::Mem(cell), Loc::Reg(outof)) => move_into(cell, outof.register, at),
            (Loc::Mem(cell), Loc::Imm(imm)) => store_imm(cell, imm.value, at),
            _ => None,
        };
    }
    if op == Operation::Restore && dests.len() == 2 && sources.len() == 1 {
        if let (Some(wide), Some(low), Some(high)) = (reg_of(&sources[0]), reg_of(&dests[0]), reg_of(&dests[1])) {
            return restore_of(wide, low, high, at);
        }
        return None;
    }
    if op == Operation::Funnel && dests.len() == 1 && sources.len() == 3 {
        if let (Loc::Mem(cell), Loc::Mem(_), Some(other)) = (&dests[0], &sources[0], reg_of(&sources[1])) {
            if let Some(count) = imm_of(&sources[2]) {
                return funnel_mem(name, cell, other, Some(count), at);
            }
            if _cl(reg_of(&sources[2])) {
                return funnel_mem(name, cell, other, None, at);
            }
            return None;
        }
        if let (Some(into), Some(other)) = (reg_of(&dests[0]), reg_of(&sources[1])) {
            if let Some(count) = imm_of(&sources[2]) {
                return funnel(name, into, other, Some(count), at);
            }
            if _cl(reg_of(&sources[2])) {
                return funnel(name, into, other, None, at);
            }
        }
        return None;
    }
    // A conditional move: the first source is the destination, the second
    // replaces it when the condition holds.
    if op == Operation::Select && dests.len() == 1 && sources.len() == 2 {
        let into = reg_of(&dests[0])?;
        let width = width_of(into)?;
        let code = code_of!(Upper(name), "_R", width * 8, "_RM", width * 8)?;
        return match &sources[1] {
            Loc::Reg(from) => _assemble(&raised(create_reg_reg(code, into, from.register)), at, true),
            Loc::Mem(cell) => {
                let (built, relocated) = operand_of(cell, at.bits)?;
                _assemble(&raised(create_reg_mem(code, into, built)), at, relocated)
            }
            _ => None,
        };
    }
    if op == Operation::Binary && SHIFTS.contains(&name) && dests.len() == 1 && sources.len() == 2 {
        let count = imm_of(&sources[1]);
        let by_cl = _cl(reg_of(&sources[1]));
        if let Some(into) = reg_of(&dests[0]) {
            if count.is_some() {
                return shift(name, RegisterOrCell::Reg(into), count, at);
            }
            if by_cl {
                return shift(name, RegisterOrCell::Reg(into), None, at);
            }
        }
        if let Some(cell) = mem_of(&dests[0]) {
            if count.is_some() {
                return shift(name, RegisterOrCell::Mem(cell), count, at);
            }
            if by_cl {
                return shift(name, RegisterOrCell::Mem(cell), None, at);
            }
        }
        return None;
    }
    if op == Operation::Binary && dests.len() == 2 && matches!(name, "xadd" | "cmpxchg") {
        return atomic_update(what, at);
    }
    if op == Operation::Binary && dests.len() == 1 && sources.len() == 2 {
        // BINARY's own rule: sources[0] IS dests[0].
        let (dest, source) = (&dests[0], &sources[1]);
        if let (Some(into), Some(outof)) = (reg_of(dest), reg_of(source)) {
            if matches!(name, "bsf" | "bsr") {
                let width = width_of(into)?;
                if width_of(outof) != Some(width) {
                    return None;
                }
                let scan = if name == "bsf" {
                    code_of!("BSF_R", width * 8, "_RM", width * 8)
                } else {
                    code_of!("BSR_R", width * 8, "_RM", width * 8)
                };
                return _assemble(&scan_prefixed(what, raised(create_reg_reg(scan?, into, outof))), at, true);
            }
            if let Some(code) = ["btc", "bts", "btr"].iter().position(|bit| name == *bit) {
                let width = width_of(into)?;
                if width_of(outof) != Some(width) {
                    return None;
                }
                let code = match code {
                    0 => code_of!("BTC_RM", width * 8, "_R", width * 8)?,
                    1 => code_of!("BTS_RM", width * 8, "_R", width * 8)?,
                    _ => code_of!("BTR_RM", width * 8, "_R", width * 8)?,
                };
                return _assemble(&raised(create_reg_reg(code, into, outof)), at, true);
            }
            return arith(name, into, outof, at);
        }
        if let (Some(into), Some(value)) = (reg_of(dest), imm_of(source)) {
            if let Some(code) = ["btc", "bts", "btr"].iter().position(|bit| name == *bit) {
                let width = width_of(into)?;
                let bit = u32::try_from(value).ok().filter(|bit| *bit < 256)?;
                let code = match code {
                    0 => code_of!("BTC_RM", width * 8, "_IMM8")?,
                    1 => code_of!("BTS_RM", width * 8, "_IMM8")?,
                    _ => code_of!("BTR_RM", width * 8, "_IMM8")?,
                };
                return _assemble(
                    &raised(Instruction::with2(code, into.iced(), bit).map_err(|error| error.to_string())),
                    at,
                    true,
                );
            }
            return arith_imm(name, into, value, at, relocated);
        }
        if let (Some(into), Some(cell)) = (reg_of(dest), mem_of(source)) {
            if matches!(name, "bsf" | "bsr") {
                let width = width_of(into)?;
                if i64::from(cell.width) != width {
                    return None;
                }
                let (built, relocated) = operand_of(cell, at.bits)?;
                let scan = if name == "bsf" {
                    code_of!("BSF_R", width * 8, "_RM", width * 8)
                } else {
                    code_of!("BSR_R", width * 8, "_RM", width * 8)
                };
                return _assemble(&scan_prefixed(what, raised(create_reg_mem(scan?, into, built))), at, relocated);
            }
            return arith_mem(name, into, cell, at);
        }
        if let (Some(cell), Some(outof)) = (mem_of(dest), reg_of(source)) {
            return arith_into_locked(name, cell, outof, at, what.lock);
        }
        if let (Some(cell), Some(value)) = (mem_of(dest), imm_of(source)) {
            return arith_into_imm_locked(name, cell, value, at, relocated, what.lock);
        }
        return None;
    }
    // SETcc reads only the flags a compare left.
    if op == Operation::Unary && dests.len() == 1 && sources.is_empty() && name.starts_with("set") {
        let code = code_of!(Upper(name), "_RM8")?;
        return match &dests[0] {
            Loc::Reg(into) if into.width == 1 => _assemble(&raised(create_reg(code, into.register)), at, true),
            Loc::Mem(cell) if cell.width == 1 => {
                let (built, relocated) = operand_of(cell, at.bits)?;
                _assemble(&raised(create_mem(code, built)), at, relocated)
            }
            _ => None,
        };
    }
    // BSWAP reverses the bytes of the register it names.
    if op == Operation::Unary && dests.len() == 1 && sources.len() == 1 && name == "bswap" {
        let Loc::Reg(into) = &dests[0] else { return None };
        // BSWAP of a word is undefined and the pin never emits it
        let width = width_of(into.register).filter(|width| matches!(width, 4 | 8))?;
        let code = code_of!("BSWAP_R", width * 8)?;
        return _assemble(&raised(create_reg(code, into.register)), at, true);
    }
    if op == Operation::Unary && dests.len() == 1 && sources.len() == 1 {
        return match &dests[0] {
            Loc::Reg(into) => unary(name, into.register, at),
            Loc::Mem(cell) => unary_mem(name, cell, at, what.lock),
            _ => None,
        };
    }
    if op == Operation::Push && sources.len() == 1 {
        return match &sources[0] {
            Loc::Reg(one) if seg(one.register) => push_segment(one.register, i64::from(one.width), at),
            Loc::Reg(one) => push(one.register, at),
            Loc::Imm(imm) => push_imm(imm.value, i64::from(imm.width), at, relocated),
            Loc::Mem(cell) => push_mem(cell, at),
            _ => None,
        };
    }
    if let (Operation::Branch, Some(target)) = (op, what.target) {
        return branch(name, target, at, short);
    }
    if let (Operation::Jump, Some(target)) = (op, what.target) {
        return jump(target, at, short);
    }
    if op == Operation::Jump && what.indirect && sources.len() == 1 {
        // A near jump through a table of code addresses, each as wide as the
        // mode's word.
        let (near, code) = (
            i64::from(at.bits / 8),
            match at.bits {
                64 => Code::Jmp_rm64,
                32 => Code::Jmp_rm32,
                _ => Code::Jmp_rm16,
            },
        );
        if let Loc::Mem(cell) = &sources[0]
            && i64::from(cell.width) == near
            && let Some((built, relocated)) = operand_of(cell, at.bits)
        {
            return _assemble(&raised(create_mem(code, built)), at, relocated);
        }
        // An indirect sibling call: the callee's address in a register.
        if let Loc::Reg(one) = &sources[0]
            && i64::from(one.width) == near
        {
            return _assemble(&raised(create_reg(code, one.register)), at, true);
        }
        return None;
    }
    if op == Operation::Call && what.indirect && sources.len() == 1 {
        // A near code pointer is as wide as the mode's word; a pointer of two
        // words (offset and selector) is a far one, which only a
        // segmented mode has.
        let (near, near_code) = (
            i64::from(at.bits / 8),
            match at.bits {
                64 => Code::Call_rm64,
                32 => Code::Call_rm32,
                _ => Code::Call_rm16,
            },
        );
        match &sources[0] {
            Loc::Reg(one) if i64::from(one.width) == near => {
                return _assemble(&raised(create_reg(near_code, one.register)), at, true);
            }
            Loc::Mem(cell) if i64::from(cell.width) == near => {
                if let Some((built, relocated)) = operand_of(cell, at.bits) {
                    return _assemble(&raised(create_mem(near_code, built)), at, relocated);
                }
            }
            Loc::Mem(cell) if cell.width == 4 && at.bits == 16 => {
                if let Some((built, relocated)) = operand_of(cell, at.bits) {
                    return _assemble(&raised(create_mem(Code::Call_m1616, built)), at, relocated);
                }
            }
            _ => {}
        }
        return None;
    }
    if op == Operation::Call {
        return match what.target {
            None => call_far(at),
            Some(target) => call_near(target, at),
        };
    }
    if op == Operation::Escape && what.target.is_none() {
        return jump_far(at);
    }
    if op == Operation::FloatLoad
        && matches!(what.name.as_deref(), Some("fldz" | "fld1"))
        && sources.is_empty()
        && dests.len() == 1
        && st_index(&dests[0]) == Some(0)
    {
        let code = if name == "fldz" { Code::Fldz } else { Code::Fld1 };
        return _assemble(&Instruction::with(code), at, true);
    }
    if matches!(op, Operation::FloatLoad | Operation::FloatArith) && !sources.is_empty() {
        if let Some(cell) = mem_of(&sources[sources.len() - 1]) {
            return float_memory(name, cell, at);
        }
        return None;
    }
    if op == Operation::FloatStore && dests.len() == 1 {
        match &dests[0] {
            Loc::Mem(cell) => return float_memory(name, cell, at),
            stack
                if stack.st_index().is_some()
                    && what.name.as_deref() == Some("fstp")
                    && sources.len() == 1
                    && st_index(&sources[0]) == Some(0) =>
            {
                let index = stack.st_index().expect("a stack register");
                return _assemble(&raised(create_reg(Code::Fstp_sti, stack_register(index))), at, true);
            }
            _ => {}
        }
        return None;
    }
    if op == Operation::Exchange && dests.len() == 2 {
        if let (Some(one), Some(other)) = (reg_of(&dests[0]), reg_of(&dests[1])) {
            return exchange(one, other, at);
        }
        if let (Some(one), Some(cell)) = (reg_of(&dests[0]), mem_of(&dests[1])) {
            return exchange_mem(one, cell, at);
        }
        if let (Some(cell), Some(one)) = (mem_of(&dests[0]), reg_of(&dests[1])) {
            return exchange_mem(one, cell, at);
        }
        return None;
    }
    if op == Operation::Compare && name.starts_with('f') {
        // st(0) is implicit; what is encoded is the memory operand, if any.
        let memory: Vec<&ir::Mem> = sources.iter().filter_map(mem_of).collect();
        if memory.is_empty()
            && matches!(
                name,
                "fcom" | "fcomp" | "fucom" | "fucomp" | "fcomi" | "fcomip" | "fucomi" | "fucomip"
            )
        {
            return float_stack(what, at);
        }
        return if memory.is_empty() { bare(name, at) } else { float_memory(name, memory[0], at) };
    }
    if op == Operation::Barrier
        && what.name.as_deref() == Some("fnstsw")
        && dests.as_slice() == [Loc::Reg(ir::Reg { register: RegId::AX, width: 2 })]
    {
        return _assemble(&raised(create_reg(Code::Fnstsw_AX, RegId::AX)), at, true);
    }
    if op == Operation::Barrier
        && what.name.as_deref() == Some("in")
        && dests.as_slice() == [Loc::Reg(ir::Reg { register: RegId::AL, width: 1 })]
    {
        return match sources.as_slice() {
            [Loc::Imm(port)] => {
                let port = u32::try_from(port.value).map_err(overflow);
                _assemble(
                    &raised(port.and_then(|port| {
                        Instruction::with2(Code::In_AL_imm8, RegId::AL.iced(), port).map_err(|error| error.to_string())
                    })),
                    at,
                    true,
                )
            }
            [Loc::Reg(ir::Reg { register: RegId::DX, .. })] => {
                _assemble(&raised(create_reg_reg(Code::In_AL_DX, RegId::AL, RegId::DX)), at, true)
            }
            _ => None,
        };
    }
    if op == Operation::Barrier && what.name.as_deref() == Some("out") && dests.is_empty() && sources.len() == 2 {
        return match sources.as_slice() {
            [Loc::Imm(port), Loc::Reg(ir::Reg { register: RegId::AL, .. })] => {
                let port = u32::try_from(port.value).map_err(overflow);
                _assemble(
                    &raised(port.and_then(|port| {
                        Instruction::with2(Code::Out_imm8_AL, port, RegId::AL.iced()).map_err(|error| error.to_string())
                    })),
                    at,
                    true,
                )
            }
            [Loc::Reg(ir::Reg { register: RegId::DX, .. }), Loc::Reg(ir::Reg { register: RegId::AL, .. })] => {
                _assemble(&raised(create_reg_reg(Code::Out_DX_AL, RegId::DX, RegId::AL)), at, true)
            }
            _ => None,
        };
    }
    let control = what.name.as_deref().and_then(|name| CONTROL_WORD.get(name));
    if let (Operation::Barrier, Some(control), 1) = (op, control, dests.len() + sources.len()) {
        if let Some(cell) = all().next().and_then(mem_of).filter(|cell| cell.width == 2) {
            if let (Some((built, relocated)), Some(code)) = (operand_of(cell, at.bits), _code(control)) {
                return _assemble(&raised(create_mem(code, built)), at, relocated);
            }
        }
        return None;
    }
    if op == Operation::Compare && sources.len() == 2 {
        let named = what.name.as_deref().unwrap_or("cmp");
        return match (&sources[0], &sources[1]) {
            (_, Loc::Imm(imm)) if what.name.as_deref() == Some("test") => test_immediate(&sources[0], imm.value, at),
            (Loc::Reg(into), Loc::Imm(bit)) if named == "bt" => bit_test_immediate(into.register, bit.value, at),
            (Loc::Mem(cell), Loc::Imm(bit)) if named == "bt" => bit_test_memory(cell, bit.value, at),
            (_, Loc::Imm(imm)) if named == "cmp" => compare(&sources[0], imm.value, at, relocated),
            (Loc::Reg(into), Loc::Mem(cell)) if named == "cmp" => compare_mem(into.register, cell, at),
            (Loc::Reg(into), Loc::Reg(outof)) => compare_registers(named, into.register, outof.register, at),
            (Loc::Mem(cell), Loc::Reg(outof)) => {
                if named == "test" {
                    return test_mem_reg(cell, outof.register, at);
                }
                if named != "cmp" {
                    return None;
                }
                arith_into("cmp", cell, outof.register, at)
            }
            _ => None,
        };
    }
    if op == Operation::Multiply && dests.len() == 1 && sources.len() >= 2 {
        // One destination is the naming form: `imul eax,ecx`, and with a
        // third source `imul ax,[x],3`.
        let count = if sources.len() > 2 { imm_of(&sources[2]) } else { None };
        if let Some(into) = reg_of(&dests[0]) {
            if let Some(one) = reg_of(&sources[1]) {
                return multiply_into(into, RegisterOrCell::Reg(one), count, at);
            }
            if let Some(cell) = mem_of(&sources[1]) {
                return multiply_into(into, RegisterOrCell::Mem(cell), count, at);
            }
            if let Some(only) = imm_of(&sources[1]) {
                // The product of the first source: `imul cx,[bp-0Eh],2` is
                // not `imul cx,2`.
                if let Some(one) = reg_of(&sources[0]) {
                    return multiply_into(into, RegisterOrCell::Reg(one), Some(only), at);
                }
                if let Some(cell) = mem_of(&sources[0]) {
                    return multiply_into(into, RegisterOrCell::Mem(cell), Some(only), at);
                }
            }
        }
        return None;
    }
    if op == Operation::Multiply && dests.len() == 2 && !sources.is_empty() {
        // Two destinations means the widening form: dx:ax, neither encoded.
        return match &sources[sources.len() - 1] {
            Loc::Reg(one) => multiply(name, RegisterOrCell::Reg(one.register), at),
            Loc::Mem(cell) => multiply(name, RegisterOrCell::Mem(cell), at),
            _ => None,
        };
    }
    if op == Operation::FloatArithPop && !dests.is_empty() {
        return dests[0].st_index().and_then(|index| float_pop(name, index, at));
    }
    if op == Operation::Divide && !sources.is_empty() {
        return match &sources[sources.len() - 1] {
            Loc::Reg(one) => divide(name, one.register, at),
            Loc::Mem(cell) => divide_mem(name, cell, at),
            _ => None,
        };
    }
    if op == Operation::Address && dests.len() == 1 && sources.len() == 1 {
        return match (reg_of(&dests[0]), &sources[0]) {
            (Some(into), Loc::Address(cell)) => address_of(into, cell, at),
            (Some(into), Loc::Mem(cell)) => {
                let code = code_of!("LEA_R", width_of(into)? * 8, "_M")?;
                let (built, relocated) = operand_of(cell, at.bits)?;
                _assemble(&raised(create_reg_mem(code, into, built)), at, relocated)
            }
            _ => None,
        };
    }
    // A string operation repeats when it has a count, an extra result; it names
    // its segments as operands only where the target has selector
    // registers.
    if op == Operation::Fill && matches!(dests.len(), 2 | 3) {
        return fill(name, at, dests.len() == 3);
    }
    if op == Operation::Copy && matches!(dests.len(), 3 | 4) {
        let repeated = dests.len() == 4;
        // The source is read through ds unless its segment says otherwise.
        let over = match sources
            .get(sources.len().wrapping_sub(2))
            .filter(|_| sources.len() == if repeated { 5 } else { 4 })
        {
            Some(Loc::Reg(one)) if one.register != RegId::DS => one.register,
            _ => RegId::None,
        };
        return copy(name, over, at, repeated);
    }
    if op == Operation::Nothing && name.is_empty() {
        return Some(Emitted::new(Vec::new()));
    }
    if op == Operation::Nothing && name == "enter" {
        let [Loc::Imm(size), Loc::Imm(level)] = sources.as_slice() else { return None };
        let code = _code(&in_mode("ENTERW_IMM16_IMM8", at))?;
        return _assemble(&Instruction::with2(code, size.value as u32, level.value as u32).ok()?, at, true);
    }
    if matches!(op, Operation::Extend | Operation::Nothing | Operation::Leave) {
        return bare(name, at);
    }
    if matches!(op, Operation::FloatUnary | Operation::FloatArith) && !all().any(|one| matches!(one, Loc::Mem(_))) {
        // `fsqrt` and its kind name st(0) in both dests and sources, and
        // encode neither.
        return bare(name, at);
    }
    if op == Operation::Pop && dests.len() == 1 {
        return match &dests[0] {
            Loc::Reg(into) if seg(into.register) => pop_segment(into.register, i64::from(into.width), at),
            Loc::Reg(into) => pop(into.register, at),
            Loc::Mem(cell) => {
                let built = operand_of(cell, at.bits);
                let code = if [2, 4].contains(&cell.width) { code_of!("POP_RM", cell.width * 8) } else { None };
                match (built, code) {
                    (Some((built, relocated)), Some(code)) => {
                        _assemble(&raised(create_mem(code, built)), at, relocated)
                    }
                    _ => None,
                }
            }
            _ => None,
        };
    }
    if op == Operation::Return {
        if sources.is_empty() {
            return match what.name.as_deref() {
                Some(name @ ("ret" | "iret")) => bare(name, at),
                _ => ret_far(0, at),
            };
        }
        return match (&sources[0], what.name.as_deref()) {
            (Loc::Imm(imm), Some("ret")) => ret_near(imm.value, at),
            (Loc::Imm(imm), _) => ret_far(imm.value, at),
            _ => None,
        };
    }
    None
}

#[cfg(test)]
mod sweep_support {
    pub use llrm_lir::Operation as Op;
    pub use llrm_lir::registers::RegId as R;
    pub use llrm_lir::{self as ir, Addr, Loc, Space};

    pub use super::*;

    pub fn a(
        space: Space,
        disp: i64,
        index: i64,
        base: R,
        segment: R,
    ) -> Addr {
        Addr { space, disp, index, base: base.iced(), segment: segment.iced(), linked_direct: false }
    }

    pub fn h(
        value: u32,
        width: u32,
    ) -> ir::Held {
        ir::Held { value, width, offset: 0 }
    }

    pub fn hd(
        value: u32,
        width: u32,
    ) -> Loc {
        Loc::Held(h(value, width))
    }

    pub fn rg(
        register: R,
        width: u32,
    ) -> Loc {
        Loc::Reg(ir::Reg { register, width })
    }

    pub fn im(
        value: i64,
        width: u32,
        address: Option<Addr>,
    ) -> Loc {
        Loc::Imm(ir::Imm { value, width, address })
    }

    pub fn st(index: u32) -> Loc {
        Loc::st(index)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn m(
        addr: Option<Addr>,
        width: u32,
        through: R,
        offset: i64,
        disp_width: u32,
        base: Option<ir::Held>,
        index: Option<ir::Held>,
        scale: i64,
        index_through: R,
    ) -> Loc {
        Loc::Mem(ir::Mem {
            through,
            offset,
            disp_width,
            base,
            index,
            scale,
            index_through,
            ..ir::Mem::new(addr, width)
        })
    }

    pub fn ad(
        addr: Option<Addr>,
        through: R,
        index: R,
        scale: i64,
        offset: i64,
        disp_width: u32,
    ) -> Loc {
        Loc::Address(ir::AddressRef { addr, through, index_through: index, scale, offset, disp_width })
    }

    pub fn sem(
        op: Op,
        name: Option<&str>,
        dests: Vec<Loc>,
        sources: Vec<Loc>,
        target: Option<i64>,
        indirect: bool,
    ) -> Semantics {
        Semantics {
            op,
            name: name.map(Into::into),
            dests,
            sources,
            target,
            indirect,
            table: Vec::new(),
            repeat: false,
            lock: false,
            table_id: None,
            computed: false,
            pops: None,
            tied: None,
        }
    }

    type Want = Option<(&'static str, Option<usize>, Option<usize>, Vec<usize>, bool)>;

    fn emitted(
        what: &Semantics,
        at: u64,
        short: bool,
        relocated: bool,
        r#where: Option<Vec<(R, R)>>,
        held: Option<Vec<(u32, R)>>,
    ) -> Option<Emitted> {
        let r#where: Option<RegisterMap> = r#where.map(|pairs| pairs.into_iter().collect());
        let held: Option<HeldMap> = held.map(|pairs| pairs.into_iter().collect());
        emit(what, at, r#where.as_ref().map(Where::One), short, relocated, held.as_ref())
    }

    fn hex(code: &[u8]) -> String {
        code.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    #[allow(clippy::too_many_arguments, clippy::needless_pass_by_value)]
    pub fn check(
        what: Semantics,
        at: u64,
        short: bool,
        relocated: bool,
        r#where: Option<Vec<(R, R)>>,
        held: Option<Vec<(u32, R)>>,
        want: Want,
    ) {
        let got = emitted(&what, at, short, relocated, r#where, held)
            .map(|made| (hex(&made.code), made.displacement_at, made.immediate_at, made.fields, made.symbolic));
        let want = want.map(|(code, displacement, immediate, fields, symbolic)| {
            (code.to_owned(), displacement, immediate, fields, symbolic)
        });
        assert_eq!(got, want, "{what:?} at={at} short={short} relocated={relocated}");
    }

    #[allow(clippy::too_many_arguments, clippy::needless_pass_by_value)]
    pub fn raises(
        what: Semantics,
        at: u64,
        short: bool,
        relocated: bool,
        r#where: Option<Vec<(R, R)>>,
        held: Option<Vec<(u32, R)>>,
        message: &str,
    ) {
        let raised = std::panic::catch_unwind(|| emitted(&what, at, short, relocated, r#where, held));
        let error = raised.expect_err("Python raised here");
        let text = error.downcast_ref::<String>().cloned().unwrap_or_default();
        assert_eq!(text, message, "{what:?}");
    }
}

#[cfg(test)]
#[path = "select_sweep.rs"]
mod sweep;

#[cfg(test)]
#[path = "select_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "select64_tests.rs"]
mod tests64;

#[cfg(test)]
#[path = "select_atomic_tests.rs"]
mod tests_atomic;
