//! Win64 unwind data for an x86-64 COFF object: `.xdata` (`UNWIND_INFO`) and
//! `.pdata` (`RUNTIME_FUNCTION`) for each function of `.text`.
//!
//! # How it works
//! The compiler declares the prologue with `.seh_*` directives (`from_seh`).
//! DEVIATE COFF-SEH-1 (owner object-refactor, exit 2026-12-31): code that
//! declares nothing, an assembled object, has its prologue read back from the
//! function's final bytes where LLVM would need the directives
//! (`X86WinCOFFStreamer`). In the Win64 corpus (170 objects, 824 functions,
//! 2026-11-07; again 2026-12-04: 200 objects of tests/run/c through the pin clang
//! and `opt -O2`, none read back) every function is declared, none is read back. The read-back is
//! kept for assembled input, and is deleted if the assembler declares
//! `.seh_*`.
//!
//! The read-back takes a straight-line run of `push` of a
//! register, `sub rsp, imm`, `lea`/`mov` of the frame register from `rsp`, and
//! `mov`/`movaps` of a non-volatile register to `[rsp+d]`. The run ends at the
//! first other instruction; a prologue that does not fit what the unwind codes
//! can say is refused, not described wrongly. Each code is stamped with the
//! offset after its instruction.
//!
//! ```text
//!  push rbp            01  PUSH_NONVOL rbp          offset 1
//!  sub  rsp, 32        05  ALLOC_SMALL 32           offset 5
//!  =>  01 05 02 00 | 05 32 | 01 50                  version, prolog, 2 slots, no frame | codes, last first
//! ```
//!
//! `Info::bytes` takes a list of codes, so a declared prologue can feed it as
//! `from_prologue` does. Saves are recorded relative to `rsp` even when the
//! code addresses them from the frame register.
//!
//! A function that needs a stack probe (`__chkstk`) is not described: its
//! `sub rsp` follows the call, which ends the run.
//!
//! # Used by
//! `X86Objects::write_object`, for a 64-bit COFF object only.

use iced_x86::{Decoder, DecoderOptions, Instruction, Mnemonic, OpKind, Register};
use llrm_object::{
    Binding, Comdat, Definition, Fix, Object, Reloc, Role, Section, Seh, Selection, Symbol, Target, Unsupported,
};

const PUSH_NONVOL: u8 = 0;
const ALLOC_LARGE: u8 = 1;
const ALLOC_SMALL: u8 = 2;
const SET_FPREG: u8 = 3;
const SAVE_NONVOL: u8 = 4;
const SAVE_NONVOL_FAR: u8 = 5;
const SAVE_XMM128: u8 = 8;
const SAVE_XMM128_FAR: u8 = 9;

/// The registers a function must keep (`rsp` excluded); `.xdata` names them
/// by their hardware number.
const NONVOLATILE: [u8; 8] = [3, 5, 6, 7, 12, 13, 14, 15];

fn gpr(register: Register) -> Option<u8> {
    (register.is_gpr64() && register != Register::RIP).then(|| register.number() as u8)
}

/// A 64-bit register's hardware number by its name (`rbx` is 3), for a
/// producer that names registers as the register file does.
pub fn hardware(name: &str) -> Option<u8> {
    const NAMES: [&str; 16] =
        ["rax", "rcx", "rdx", "rbx", "rsp", "rbp", "rsi", "rdi", "r8", "r9", "r10", "r11", "r12", "r13", "r14", "r15"];
    NAMES.iter().position(|one| *one == name).map(|number| number as u8)
}

/// A vector register's number by its name (`xmm6` is 6).
pub fn xmm_number(name: &str) -> Option<u8> {
    name.strip_prefix("xmm").and_then(|digits| digits.parse::<u8>().ok()).filter(|number| *number < 16)
}

/// Whether a function must keep the register of hardware number `number`.
pub fn is_nonvolatile(number: u8) -> bool {
    NONVOLATILE.contains(&number)
}

fn nonvolatile(register: Register) -> Option<u8> {
    gpr(register).filter(|number| NONVOLATILE.contains(number))
}

/// What one unwind code does (`UNWIND_CODE`), with the sizes and offsets in
/// bytes: the encoding (small or large, near or far) is the builder's choice.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Op {
    /// `push` of a non-volatile register, by its hardware number.
    PushNonvol(u8),
    /// `sub rsp, size`.
    Alloc(u64),
    /// The frame register is set (`SET_FPREG`; its number and offset are the
    /// info's).
    SetFpreg,
    /// A non-volatile register saved at `rsp + offset`.
    SaveNonvol(u8, u64),
    /// An `xmm` register saved at `rsp + offset`.
    SaveXmm128(u8, u64),
}

/// An unwind code, from the offset after its instruction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Code {
    pub offset: u8,
    pub op: Op,
}

/// One function's `UNWIND_INFO`: the prologue's size, the frame register and
/// its offset in 16-byte units, and the codes in execution order. Any
/// producer of this list uses the builder: reading the prologue from the
/// code's bytes (`from_prologue`) is one; a declared prologue is another.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Info {
    pub prolog: u8,
    pub frame: Option<(u8, u8)>,
    pub codes: Vec<Code>,
}

impl Info {
    /// The bytes: the codes last-executed first, padded to an even slot count
    /// (https://learn.microsoft.com/en-us/cpp/build/exception-handling-x64#struct-unwind_info).
    pub fn bytes(&self) -> Result<Vec<u8>, String> {
        let mut groups: Vec<Vec<u16>> = Vec::new();
        for code in &self.codes {
            let at = |operation, info| slot(code.offset, operation, info);
            groups.push(match code.op {
                Op::PushNonvol(register) => vec![at(PUSH_NONVOL, register)],
                Op::Alloc(size) if size % 8 != 0 || size == 0 => {
                    return Err("a stack allocation that is not a multiple of 8".into());
                }
                Op::Alloc(size @ 8..=128) => vec![at(ALLOC_SMALL, (size / 8 - 1) as u8)],
                Op::Alloc(size) if size / 8 <= 0xFFFF => vec![at(ALLOC_LARGE, 0), (size / 8) as u16],
                Op::Alloc(size) if size <= u64::from(u32::MAX) => {
                    vec![at(ALLOC_LARGE, 1), size as u16, (size >> 16) as u16]
                }
                Op::Alloc(_) => return Err("a stack allocation past 4 GiB".into()),
                Op::SetFpreg => vec![at(SET_FPREG, 0)],
                Op::SaveNonvol(register, offset) | Op::SaveXmm128(register, offset) => {
                    let xmm = matches!(code.op, Op::SaveXmm128(..));
                    let unit = if xmm { 16 } else { 8 };
                    if offset % unit != 0 {
                        return Err(format!("a register saved at an offset that is not a multiple of {unit}"));
                    }
                    if offset / unit <= 0xFFFF {
                        vec![at(if xmm { SAVE_XMM128 } else { SAVE_NONVOL }, register), (offset / unit) as u16]
                    } else if offset <= u64::from(u32::MAX) {
                        vec![
                            at(if xmm { SAVE_XMM128_FAR } else { SAVE_NONVOL_FAR }, register),
                            offset as u16,
                            (offset >> 16) as u16,
                        ]
                    } else {
                        return Err("a save offset past 4 GiB".into());
                    }
                }
            });
        }
        let count: usize = groups.iter().map(Vec::len).sum();
        if count > 255 {
            return Err("more than 255 unwind code slots".into());
        }
        let mut slots: Vec<u16> = groups.iter().rev().flatten().copied().collect();
        if slots.len() % 2 == 1 {
            slots.push(0);
        }
        let (register, offset) = self.frame.unwrap_or((0, 0));
        let mut out = vec![1, self.prolog, count as u8, register | (offset << 4)];
        out.extend(slots.iter().flat_map(|slot| slot.to_le_bytes()));
        Ok(out)
    }
}

fn slot(
    offset: u8,
    operation: u8,
    info: u8,
) -> u16 {
    u16::from(offset) | (u16::from(operation) | u16::from(info) << 4) << 8
}

fn refused(
    function: &str,
    why: &str,
) -> Unsupported {
    Unsupported(format!("{function}: no Win64 unwind data for its prologue: {why}"))
}

/// Where operand `n` of `instruction` is, as an offset from `rsp` once the
/// prologue is done: its displacement from `rsp`, or from the frame register
/// plus the frame's offset (LLVM saves relative to the frame register when
/// there is one, and the codes still say `rsp`-relative).
fn from_rsp(
    instruction: &Instruction,
    n: u32,
    frame: Option<(u8, u8)>,
) -> Option<i64> {
    if instruction.op_kind(n) != OpKind::Memory || instruction.memory_index() != Register::None {
        return None;
    }
    let displacement = instruction.memory_displacement64() as i64;
    match (instruction.memory_base(), frame) {
        (Register::RSP, _) => Some(displacement),
        (base, Some((register, offset))) if gpr(base) == Some(register) => Some(displacement + i64::from(offset) * 16),
        _ => None,
    }
}

/// The unwind data of the function whose bytes are `code`.
pub fn from_prologue(
    function: &str,
    code: &[u8],
) -> Result<Info, Unsupported> {
    let mut out = Info { prolog: 0, frame: None, codes: Vec::new() };
    let mut decoder = Decoder::with_ip(64, code, 0, DecoderOptions::NONE);
    while decoder.can_decode() {
        let instruction = decoder.decode();
        let end = decoder.position();
        if end > 255 {
            return Err(refused(function, "a prologue past 255 bytes"));
        }
        let offset = end as u8;
        let op = match instruction.mnemonic() {
            Mnemonic::Push if instruction.op0_kind() == OpKind::Register => {
                match nonvolatile(instruction.op0_register()) {
                    Some(register) => Op::PushNonvol(register),
                    // `push rax` as an 8-byte allocation.
                    None if gpr(instruction.op0_register()).is_some() => Op::Alloc(8),
                    None => break,
                }
            }
            Mnemonic::Sub
                if instruction.op0_register() == Register::RSP && instruction.op1_kind() != OpKind::Register =>
            {
                Op::Alloc(instruction.immediate(1))
            }
            Mnemonic::Lea | Mnemonic::Mov if out.frame.is_none() && is_frame_set(&instruction) => {
                let displacement = if instruction.mnemonic() == Mnemonic::Lea {
                    from_rsp(&instruction, 1, None).unwrap_or(0)
                } else {
                    0
                };
                if displacement % 16 != 0 || !(0..=240).contains(&displacement) {
                    return Err(refused(function, "a frame register offset past 240 or not a multiple of 16"));
                }
                out.frame = Some((gpr(instruction.op0_register()).expect("checked"), (displacement / 16) as u8));
                Op::SetFpreg
            }
            Mnemonic::Mov if instruction.op1_kind() == OpKind::Register => {
                match (from_rsp(&instruction, 0, out.frame), nonvolatile(instruction.op1_register())) {
                    (Some(at), Some(register)) if at >= 0 => Op::SaveNonvol(register, at as u64),
                    _ => break,
                }
            }
            Mnemonic::Movaps
            | Mnemonic::Movups
            | Mnemonic::Movapd
            | Mnemonic::Movupd
            | Mnemonic::Movdqa
            | Mnemonic::Movdqu
                if instruction.op1_kind() == OpKind::Register =>
            {
                let xmm = instruction.op1_register();
                match (from_rsp(&instruction, 0, out.frame), xmm.is_xmm().then(|| xmm.number() as u8)) {
                    (Some(at), Some(number)) if number >= 6 && at >= 0 => Op::SaveXmm128(number, at as u64),
                    _ => break,
                }
            }
            _ => break,
        };
        out.codes.push(Code { offset, op });
        out.prolog = offset;
    }
    out.bytes().map_err(|why| refused(function, &why))?;
    Ok(out)
}

/// The unwind data a function's declared directives state (`.seh_*`): each
/// becomes the code the builder encodes, stamped with the offset after its
/// instruction. What the codes cannot say is refused, as `from_prologue` does.
pub fn from_seh(
    function: &str,
    directives: &[(usize, Seh)],
) -> Result<Info, Unsupported> {
    let mut out = Info { prolog: 0, frame: None, codes: Vec::new() };
    for &(at, directive) in directives {
        let offset = u8::try_from(at).map_err(|_| refused(function, "a prologue past 255 bytes"))?;
        let op = match directive {
            Seh::PushReg(register) => Op::PushNonvol(register),
            Seh::StackAlloc(size) => Op::Alloc(size),
            Seh::SetFrame(register, bytes) => {
                if bytes % 16 != 0 || bytes > 240 || out.frame.is_some() {
                    return Err(refused(function, "a frame register offset past 240 or not a multiple of 16"));
                }
                out.frame = Some((register, (bytes / 16) as u8));
                Op::SetFpreg
            }
            Seh::SaveReg(register, at) => Op::SaveNonvol(register, at),
            Seh::SaveXmm(register, at) => Op::SaveXmm128(register, at),
        };
        out.codes.push(Code { offset, op });
        out.prolog = offset;
    }
    out.bytes().map_err(|why| refused(function, &why))?;
    Ok(out)
}

/// `mov reg, rsp` or `lea reg, [rsp+d]`.
fn is_frame_set(instruction: &Instruction) -> bool {
    if instruction.op0_kind() != OpKind::Register || gpr(instruction.op0_register()).is_none() {
        return false;
    }
    match instruction.mnemonic() {
        Mnemonic::Mov => instruction.op1_kind() == OpKind::Register && instruction.op1_register() == Register::RSP,
        _ => from_rsp(instruction, 1, None).is_some(),
    }
}

/// The name and `UNWIND_INFO` bytes of the function at (section, offset,
/// size, symbol index): the compiler's declared prologue, else the code's.
/// None for a frameless leaf: the pin writes neither `.xdata` nor `.pdata`
/// for a function with no `.seh_*` directive (DEVIATE COFF-UNWIND-LEAF-1
/// closed here).
fn unwind_of(
    object: &Object,
    frames: &[llrm_object::Frame],
    (section, offset, size, index): (usize, usize, usize, usize),
) -> Result<Option<(String, Vec<u8>)>, Unsupported> {
    let name = object.symbols[index].name.clone();
    let code = &object.sections[section].image;
    // A producer that declared the prologue is believed. A function it
    // declared a frame for but no directive is believed to have no
    // prologue: bytes that say otherwise are a path that forgot to
    // declare, not something to describe from the bytes. Only code that
    // declared nothing at all (an assembled object) is read.
    let declared = frames.iter().find(|frame| (frame.section, frame.offset) == (section, offset));
    let body = code.get(offset..offset + size).ok_or_else(|| refused(&name, "a body past its section"))?;
    let info = match declared {
        Some(frame) if !frame.seh.is_empty() => from_seh(&name, &frame.seh)?,
        Some(_) => {
            let read = from_prologue(&name, body)?;
            if !read.codes.is_empty() {
                return Err(refused(&name, "its code has a prologue the compiler declared no `.seh_*` directive for"));
            }
            read
        }
        None => from_prologue(&name, body)?,
    };
    if info.codes.is_empty() && info.frame.is_none() {
        return Ok(None);
    }
    let bytes = info.bytes().map_err(|why| refused(&name, &why))?;
    Ok(Some((name, bytes)))
}

/// `object` with `.xdata` and `.pdata` for every function of its text, the
/// functions being the defined symbols of a text section that have a size. An
/// object with none is returned as it is.
pub fn expanded(object: &Object) -> Result<Object, Unsupported> {
    let mut functions: Vec<(usize, usize, usize, usize)> = object
        .symbols
        .iter()
        .enumerate()
        .filter_map(|(index, symbol)| match symbol.definition {
            Definition::Defined { section, offset }
                if symbol.size > 0 && object.sections[section].role == Role::Text =>
            {
                Some((section, offset, symbol.size, index))
            }
            _ => None,
        })
        .collect();
    if functions.is_empty() {
        return Ok(object.clone());
    }
    functions.sort_unstable();
    functions.dedup_by_key(|one| (one.0, one.1));

    let frames = object.frames.clone();
    let mut object = object.clone();
    // A function in a COMDAT section has its unwind data in sections of its
    // own, associative with the code: the linker keeps or drops them together.
    let (own, shared): (Vec<_>, Vec<_>) =
        functions.into_iter().partition(|one| object.comdats.iter().any(|comdat| comdat.section == one.0));
    let section = |name: &str, image: Vec<u8>, relocs: Vec<Reloc>| Section {
        name: name.to_owned(),
        role: Role::ROData,
        near: true,
        align: 4,
        spans: vec![[0, image.len()]],
        image,
        relocs,
    };
    for (code_section, offset, size, index) in own {
        let Some((name, bytes)) = unwind_of(&object, &frames, (code_section, offset, size, index))? else { continue };
        let xdata = object.sections.len();
        object
            .symbols
            .push(
                Symbol {
                    name: format!("$unwind${name}"),
                    binding: Binding::Local,
                    definition: Definition::Defined { section: xdata, offset: 0 },
                    size: 0,
                    group: None,
                    visibility: Default::default(),
                },
            );
        let unwind_symbol = object.symbols.len() - 1;
        let rva = Fix::image_relative(4);
        let relocs = vec![
            Reloc::new(0, rva, Target::Symbol(index), 0),
            Reloc::new(4, rva, Target::Symbol(index), size as i64),
            Reloc::new(8, rva, Target::Symbol(unwind_symbol), 0),
        ];
        object.sections.push(section(".xdata", bytes, Vec::new()));
        object.sections.push(section(".pdata", vec![0; 12], relocs));
        for at in [xdata, xdata + 1] {
            object
                .comdats
                .push(
                    Comdat {
                        section: at,
                        selection: Selection::Associative,
                        associated: Some(code_section),
                    },
                );
        }
    }
    let functions = shared;
    if functions.is_empty() {
        return Ok(object);
    }
    let xdata = object.sections.len();
    let mut xdata_image: Vec<u8> = Vec::new();
    let mut pdata_image: Vec<u8> = Vec::new();
    let mut pdata_relocs: Vec<Reloc> = Vec::new();
    for function in functions {
        let (_, _, size, index) = function;
        let Some((name, bytes)) = unwind_of(&object, &frames, function)? else { continue };
        let at = xdata_image.len();
        xdata_image.extend(bytes);
        object
            .symbols
            .push(
                Symbol {
                    name: format!("$unwind${name}"),
                    binding: Binding::Local,
                    definition: Definition::Defined { section: xdata, offset: at },
                    size: 0,
                    group: None,
                    visibility: Default::default(),
                },
            );
        let unwind_symbol = object.symbols.len() - 1;

        let entry = pdata_image.len();
        pdata_image.extend([0; 12]);
        let rva = Fix::image_relative(4);
        pdata_relocs.push(Reloc::new(entry, rva, Target::Symbol(index), 0));
        pdata_relocs.push(Reloc::new(entry + 4, rva, Target::Symbol(index), size as i64));
        pdata_relocs.push(Reloc::new(entry + 8, rva, Target::Symbol(unwind_symbol), 0));
    }
    if xdata_image.is_empty() {
        return Ok(object);
    }
    object.sections.push(section(".xdata", xdata_image, Vec::new()));
    object.sections.push(section(".pdata", pdata_image, pdata_relocs));
    Ok(object)
}

#[cfg(test)]
#[path = "win64unwind_tests.rs"]
mod tests;
