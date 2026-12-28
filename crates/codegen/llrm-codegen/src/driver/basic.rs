//! The BASIC runtime's module object, as BC writes one: B$ENRA and B$EXSA
//! frames, the statement table, the 30h MODULE_CODE header before the code,
//! BASIC's segments and classes, and the final spelling of the x87 pseudos
//! isel leaves.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
use std::sync::Arc;

use llrm_lir::registers::RegId;
use llrm_lir::registers::Regs;
use llrm_mir::facts::Fact;
use llrm_mir::program::SegmentLayout;
use llrm_mir::{GlobalId, GlobalKind, Module};
use llrm_object::Role;
use llrm_support::debug::timed;

use super::Options;
use crate::abi::qb::HirAbi;
use crate::backend::assemble::{self, Abi, Target};
use crate::backend::constpool::Pool;
use crate::backend::target::Segments;
use crate::backend::{addressvalues, debuginfo, globals, isel, masm, objbuild};
use crate::hir::model;
use crate::model::ir::{self, Loc, Operation, Semantics};
use crate::model::lir;
use crate::objectfile::module::{Addr, Space};
use crate::objectfile::omf;
use crate::support::hash::{IndexMap, IndexSet};
use crate::support::pyrepr::Repr;

/// `struct.pack_into("<H", buffer, at, value)`.
fn pack_into(
    buffer: &mut [u8],
    at: usize,
    value: i64,
) {
    buffer[at..at + 2].copy_from_slice(&(value as u16).to_le_bytes());
}

pub fn _insn(
    at: i64,
    what: Semantics,
) -> Arc<lir::Insn> {
    Arc::new(lir::Insn::new(at, Some((at, at)), Some(what), vec![], vec![]))
}

pub fn _semantics(
    op: Operation,
    name: &str,
    dests: Vec<Loc>,
    sources: Vec<Loc>,
) -> Semantics {
    Semantics { name: Some(name.into()), dests, sources, ..Semantics::new(op) }
}

pub fn _reg(register: RegId) -> Loc {
    Loc::Reg(ir::Reg { register, width: 2 })
}

/// Whether `procedure` runs without the entry and exit masm builds for it
/// (`masm::_frame_parts`), which its listing strips: the module body, and a
/// frame the runtime's entry builds (B$ENRA, or the checking B$ENRD, which
/// builds the same frame).
pub fn shell_stripped(procedure: &masm::Procedure) -> bool {
    procedure.entry != 0 || procedure.name == MAIN
}

#[allow(non_snake_case)]
pub fn _RUNTIME_FRAME_HEADER(
    runtime: model::RuntimeProfile,
    bitness: u32,
) -> Result<i64, String> {
    match runtime {
        // llrm's flat frame is eight dwords below EBP: the previous BASIC
        // frame, EBX, ECX, EDX, ESI and EDI as the caller had them, the bytes
        // of locals and the GOSUB count.
        model::RuntimeProfile::Llrm if bitness == 32 => Ok(32),
        model::RuntimeProfile::Qb45 | model::RuntimeProfile::Llrm => Ok(10),
        model::RuntimeProfile::Pds71 => Ok(18),
        model::RuntimeProfile::Vbdos => Ok(20),
        model::RuntimeProfile::Freestanding => Err(format!("KeyError: {}", runtime.repr())),
    }
}

/// Enter and leave a BASIC runtime frame.
///
/// B$FCMD and the managed-string runtime consult BASIC's current frame, so a
/// merely zeroed C-style frame is not sufficient. B$ENRA itself pushes BP,
/// installs the BASIC frame chain, saves SI/DI, and allocates the local bytes;
/// B$EXSA reverses that work. The frontend therefore emits these procedures
/// without MASM's native shell and rebases only locals below the runtime
/// header.
///
/// BX is the maximum number of runtime-produced STRING temporaries an HIR
/// instruction consumes and produces together. This count must come from
/// resolved typed expressions, never from allocator spill slots.
/// The main body's frame as the data object `MAIN_FRAME`, `size` bytes: each
/// BP-relative local moved there. BC's module-level code has no frame of
/// its own, and the runtime takes BP there for its own: framed by B$ENRA,
/// QB 4.5 read the frame's missing return address as the error's, and
/// reported a fatal error in "line 49152 of module $ p".
///
/// A cell stays on the stack segment (`through`) where the stack lives in
/// the data group and the body writes the data segment register: allocation
/// held a selector in it, and a cell with no segment of its own reads
/// through it.
pub fn _static_frame(
    body: &lir::LirBody,
    size: i64,
    through: Option<RegId>,
) -> lir::LirBody {
    let regs = body.regs();
    // Only a body that writes the data segment register can have it hold
    // something else; the others reach their cells through it (the prefix
    // costs a byte on every cell).
    let through = through.filter(|_| {
        body.blocks.iter().flat_map(|block| &block.insns).any(|one| {
            let named = |place: &Loc| {
                matches!(
                    place,
                    Loc::Reg(reg) if regs.is_data_segment(ir::root(reg.register))
                )
            };
            one.requires.iter().chain(&one.delivers).any(|(_, register)| regs.is_data_segment(ir::root(*register)))
                || one.what.as_ref().is_some_and(|what| what.dests.iter().any(named))
        })
    });
    let moved = |addr: &Addr| -> Addr {
        let own = RegId::from(addr.segment);
        let segment = if own == RegId::None || regs.is_stack_segment(own) {
            through.unwrap_or(RegId::None)
        } else {
            RegId::from(addr.segment)
        };
        Addr { space: Space::Segment, index: MAIN_FRAME_ID, disp: size + addr.disp, segment: segment.iced(), ..*addr }
    };
    let variables = body
        .variables
        .iter()
        .map(|one| lir::DebugVariable {
            place: match &one.place {
                lir::DebugPlace::At(addr) if addr.space == Space::Frame => lir::DebugPlace::At(moved(addr)),
                other => other.clone(),
            },
            ..one.clone()
        })
        .collect();
    // Through BP no longer: the data object's own address.
    let unframed = |register: RegId| if regs.is_frame(register) { RegId::None } else { register };
    let operand = |r#where: &Loc| -> Loc {
        if !r#where.in_frame() {
            return r#where.clone();
        }
        r#where.map_address(|at| ir::AddressRef {
            addr: at.addr.map(|addr| moved(&addr)),
            through: unframed(at.through),
            ..at
        })
    };
    let blocks = body
        .blocks
        .iter()
        .map(|block| {
            let insns = block
                .insns
                .iter()
                .map(|one| match &one.what {
                    Some(what) => {
                        let mut replaced = (**one).clone();
                        replaced.what = Some(Semantics {
                            dests: what.dests.iter().map(operand).collect(),
                            sources: what.sources.iter().map(operand).collect(),
                            ..what.clone()
                        });
                        Arc::new(replaced)
                    }
                    None => Arc::clone(one),
                })
                .collect();
            block.with_insns(insns)
        })
        .collect();
    lir::LirBody { variables, ..body.with_blocks(blocks) }
}

/// The main body's static frame: its label, and its data object's id,
/// which no global or pooled constant takes.
pub const MAIN_FRAME: &str = "$QB$FRAME";
pub const MAIN_FRAME_ID: i64 = i64::MAX;

/// The flat frame entry: a near call followed by the bytes of locals as a
/// dword, which B$ENRA reads at its way back and returns past.
fn _flat_enter(
    enter_by: &str,
    size: i64,
) -> masm::Callee {
    let parts = vec![
        masm::InlinePart::Near(0xE8, enter_by.to_owned()),
        masm::InlinePart::Bytes((size as u32).to_le_bytes().to_vec()),
    ];
    masm::Callee { code: Some(parts), ..masm::Callee::new(enter_by, false) }
}

pub fn _runtime_frame(
    body: &lir::LirBody,
    size: i64,
    runtime: model::RuntimeProfile,
    temporary_strings: i64,
    enter_by: &str,
    bitness: u32,
) -> Result<(lir::LirBody, IndexMap<i64, masm::Callee>), String> {
    // A real-mode frame is entered with its bytes of locals in CX and its
    // string slots in BX, and a far call; a flat one with the bytes in the
    // dword after a near call, for no register is free at the entry: a private
    // function's arguments (EAX, EDX, ECX) arrive there and B$ENRA keeps them.
    let flat = bitness == 32;
    let word = if flat { 4 } else { 2 };
    let size = (size + word - 1) / word * word;
    let header = _RUNTIME_FRAME_HEADER(runtime, bitness)?;
    if size > 0x7FFE {
        return Err(format!("{}: {size} byte BASIC frame exceeds a 16-bit BP displacement", body.name).into());
    }
    if !(0..=0xFFFF).contains(&temporary_strings) {
        return Err(format!("{}: too many temporary STRING slots", body.name).into());
    }
    let serial = body.blocks.iter().flat_map(|block| &block.insns).map(|one| one.at).max().unwrap_or(0) + 1;
    let imm = |value: i64| Loc::Imm(ir::Imm { value, width: word as u32, address: None });
    let enter: Vec<_> = if flat {
        vec![_insn(serial + 2, _semantics(Operation::Call, "call", vec![], vec![]))]
    } else {
        vec![
            _insn(serial, _semantics(Operation::Move, "mov", vec![_reg(RegId::CX)], vec![imm(size)])),
            _insn(serial + 1, _semantics(Operation::Move, "mov", vec![_reg(RegId::BX)], vec![imm(temporary_strings)])),
            _insn(serial + 2, _semantics(Operation::Call, "call", vec![], vec![])),
        ]
    };
    let leave_at = serial + 3;
    let leave = _insn(leave_at, _semantics(Operation::Call, "call", vec![], vec![]));
    let framed: Vec<lir::Block> = body
        .blocks
        .iter()
        .map(|block| {
            let insns = if block.at == body.entry {
                enter.iter().cloned().chain(block.insns.iter().cloned()).collect()
            } else {
                block.insns.to_vec()
            };
            block.with_insns(insns)
        })
        .collect();
    let framed: Vec<lir::Block> = framed
        .into_iter()
        .map(|block| {
            let mut insns = Vec::new();
            for one in &block.insns {
                if one.what.as_ref().is_some_and(|what| what.op == Operation::Return) {
                    insns.push(Arc::clone(&leave));
                }
                insns.push(Arc::clone(one));
            }
            lir::LirBlock { insns: insns.into(), ..block.into_inner() }
        })
        .collect();

    // B$ENRA preserves the ordinary far-Pascal parameter offsets and
    // inserts its own header below BP, between BP and source locals.
    let moved = |addr: &Addr| {
        let disp = if addr.disp > 0 { addr.disp } else { addr.disp - header };
        Addr { disp, ..*addr }
    };
    let variables = body
        .variables
        .iter()
        .map(|one| lir::DebugVariable {
            place: match &one.place {
                lir::DebugPlace::At(addr) => lir::DebugPlace::At(moved(addr)),
                other => other.clone(),
            },
            ..one.clone()
        })
        .collect();
    let operand = |r#where: &Loc| -> Loc {
        if !r#where.in_frame() {
            return r#where.clone();
        }
        r#where.map_address(|at| ir::AddressRef { addr: Some(moved(&at.addr.unwrap())), ..at })
    };
    let framed: Vec<lir::Block> = framed
        .into_iter()
        .map(|block| {
            let insns = block
                .insns
                .iter()
                .map(|one| match &one.what {
                    Some(what) => {
                        let mut replaced = (**one).clone();
                        replaced.what = Some(Semantics {
                            dests: what.dests.iter().map(operand).collect(),
                            sources: what.sources.iter().map(operand).collect(),
                            ..what.clone()
                        });
                        Arc::new(replaced)
                    }
                    None => Arc::clone(one),
                })
                .collect();
            lir::LirBlock { insns, ..block.into_inner() }
        })
        .collect();
    Ok((
        lir::LirBody { variables, ..body.with_blocks(framed) },
        IndexMap::from_iter([
            (serial + 2, if flat { _flat_enter(enter_by, size) } else { masm::Callee::new(enter_by, true) }),
            (leave_at, masm::Callee::new("B$EXSA", !flat)),
        ]),
    ))
}

#[allow(non_snake_case)]
fn _SEGMENT_SHAPE(name: &str) -> Option<(u8, &'static str)> {
    Some(match name {
        "BR_DATA" => (0x68, "BLANK"),
        "BR_SKYS" => (0x68, "BLANK"),
        "COMMON" => (0x78, "BLANK"),
        "BC_DATA" => (0x48, "BC_DATA"),
        "NMALLOC" => (0x58, "BC_VARS"),
        "ENMALLOC" => (0x58, "BC_VARS"),
        "BC_FT" => (0x48, "BC_SEGS"),
        "BC_CN" => (0x68, "BC_SEGS"),
        "BC_DS" => (0x68, "BC_SEGS"),
        "BC_SAB" => (0x48, "BC_SEGS"),
        "BC_SA" => (0x48, "BC_SEGS"),
        "FDATA" => (0x60, "FAR_DATA"),
        "FSL_CONST" => (0x60, "FAR_DATA"),
        _ => return None,
    })
}

/// `shape` with the stronger of its SEGDEF alignment and `own`'s.
fn stronger_alignment(
    shape: u8,
    own: u8,
) -> u8 {
    // OMF's alignment field (bits 7-5) in bytes: byte, word, paragraph,
    // page, dword. Absolute (0) has none.
    let bytes = |acbp: u8| [0, 1, 2, 16, 256, 4].get(usize::from(acbp >> 5)).copied().unwrap_or(0);
    if bytes(own) > bytes(shape) { (shape & 0x1F) | (own & 0xE0) } else { shape }
}

/// Apply the BASIC segment classes/combine modes to a fresh OMF envelope.
fn _basic_segment_classes(
    data: &[u8],
    code: &str,
) -> Result<Vec<u8>, String> {
    let value = |error: omf::ValueError| error.0;
    let records = omf::parse(data).map_err(value)?;
    let old_names = omf::names(&records);
    let mut names = old_names.clone();
    for name in ["BC_CODE", "BLANK", "BC_DATA", "BC_VARS", "BC_SEGS"] {
        if !names.iter().any(|one| one == name) {
            names.push(name.to_owned());
        }
    }
    let mut name_index: IndexMap<String, i64> = IndexMap::default();
    for (index, name) in names.iter().enumerate() {
        if index != 0 {
            name_index.insert(name.clone(), index as i64);
        }
    }
    let latin1 = |text: &str| -> Vec<u8> { text.chars().map(|one| one as u32 as u8).collect() };
    let mut rewritten: Vec<omf::Record> = Vec::new();
    let mut lnames_done = false;
    for record in &records {
        if record.r#type & 0xFE == omf::LNAMES {
            if lnames_done {
                return Err("fresh OMF unexpectedly contains multiple LNAMES records".into());
            }
            let body: Vec<u8> = names[1..]
                .iter()
                .flat_map(|name| {
                    let encoded = latin1(name);
                    std::iter::once(encoded.len() as u8).chain(encoded)
                })
                .collect();
            rewritten.push(omf::Record::new(record.r#type, body));
            lnames_done = true;
            continue;
        }
        if record.r#type & 0xFE != omf::SEGDEF {
            rewritten.push((**record).clone());
            continue;
        }
        let body = &record.body;
        let at = 1 + if body[0] >> 5 == 0 { 3 } else { 0 } + 2;
        let (segment_name_index, after_name) = omf::_index(body, at);
        let (_class_index, after_class) = omf::_index(body, after_name);
        let (overlay_index, after_overlay) = omf::_index(body, after_class);
        let segment_name = &old_names[segment_name_index as usize];
        let (acbp, class_name) = if segment_name == code {
            (0x68, "BC_CODE".to_owned())
        } else {
            match _SEGMENT_SHAPE(segment_name) {
                // The runtime's combine and class, on the stronger of its
                // alignment and the one the segment's data asks.
                Some((acbp, class_name)) => (stronger_alignment(acbp, body[0]), class_name.to_owned()),
                None => (body[0], old_names[_class_index as usize].clone()),
            }
        };
        let made: Vec<u8> = [
            vec![acbp],
            body[1..at].to_vec(),
            omf::as_index(segment_name_index).map_err(value)?,
            omf::as_index(name_index[&class_name]).map_err(value)?,
            omf::as_index(overlay_index).map_err(value)?,
            body[after_overlay..].to_vec(),
        ]
        .concat();
        rewritten.push(omf::Record::new(record.r#type, made));
    }
    Ok(rewritten.iter().flat_map(omf::Record::emit).collect())
}

/// Remove the native shell when the runtime's entry and B$EXSA own the whole
/// frame.
///
/// The shared MASM model supplies a C-shaped BP shell whenever a body
/// addresses BP or calls anything. B$ENRA itself saves BP, SI and DI, and
/// B$EXSA restores them, so this source-ABI exception stays in the frontend.
pub fn _basic_listing(
    procedure: &masm::Procedure,
    number: usize,
) -> Result<Vec<masm::Item<'_>>, String> {
    let listing = masm::listing(procedure, number).map_err(|error| error.0)?;
    let runtime_frame = procedure.entry != 0;
    if !shell_stripped(procedure) {
        return Ok(listing);
    }
    // The shell is compared and stripped as instructions: the unwind
    // directives the listing declares for it describe a frame the runtime
    // builds, and an OMF object has no place for them.
    let listing: Vec<masm::Item> = listing
        .into_iter()
        .filter(|item| {
            !matches!(
                item,
                masm::Item::Cfi(_) | masm::Item::Seh(_) | masm::Item::Mark(masm::Mark::Declared)
            )
        })
        .collect();
    // The procedure's first line stands before its prologue.
    let (mut stripped, listing): (Vec<masm::Item>, &[masm::Item]) = match listing.split_first() {
        Some((line @ masm::Item::Mark(_), rest)) => (vec![line.clone()], rest),
        _ => (Vec::new(), &listing),
    };
    let (enter, leave) = masm::_frame_parts(procedure);
    // The shell's registers and counts as the target spells them: BP and SP are
    // the frame and the stack pointer, and a width is the target's slot,
    // which the listing states and these parts leave to the target.
    let registers = &procedure.registers;
    let shape = |what: &Semantics| -> Semantics {
        let place = |loc: &Loc| match loc {
            Loc::Reg(reg) => Loc::Reg(ir::Reg { register: registers.spelled(reg.register), width: 0 }),
            Loc::Imm(imm) => Loc::Imm(ir::Imm { width: 0, ..imm.clone() }),
            other => other.clone(),
        };
        Semantics {
            dests: what.dests.iter().map(place).collect(),
            sources: what.sources.iter().map(place).collect(),
            ..what.clone()
        }
    };
    let same = |items: &[masm::Item], semantics: &[Semantics]| {
        items.len() == semantics.len()
            && items
                .iter()
                .zip(semantics)
                .all(|(item, one)| matches!(item, masm::Item::Semantics(what) if shape(what) == shape(one)))
    };
    if listing.len() < enter.len() || !same(&listing[..enter.len()], &enter) {
        return Err(format!("{}: native frame prefix changed shape", procedure.name).into());
    }
    let listing = &listing[enter.len()..];
    let mut at = 0;
    while at < listing.len() {
        let after = at + leave.len();
        if runtime_frame
            && !leave.is_empty()
            && after <= listing.len()
            && same(&listing[at..after], &leave)
            && after < listing.len()
            && matches!(
                &listing[after],
                masm::Item::Semantics(what) if what.op == Operation::Return
            )
        {
            at = after;
            continue;
        }
        stripped.push(listing[at].clone());
        at += 1;
    }
    Ok(stripped)
}

/// A BASIC module's text as its object holds it: without the native shell
/// where the runtime owns the frame.
pub fn text(module: &masm::Module) -> Result<String, String> {
    masm::text_by(module, |procedure, number| {
        _basic_listing(procedure, number).map_err(|error| masm::Unprintable(error.to_string()))
    })
    .map_err(|error| error.0)
}

/// A BASIC module's object: `module`'s code after the 30h MODULE_CODE
/// `header`, its data in BASIC's segments, and the statement table last.
pub fn written_basic(
    module: &masm::Module,
    header: Vec<u8>,
    name: &str,
    objects: &dyn llrm_debug::DebugObjectTarget,
) -> Result<Vec<u8>, String> {
    written_basic_in(module, header, name, llrm_target::object::Format::Omf, objects)
}

/// `written_basic` in the object format of a host: the header and data
/// segments are the same, the records are `format`'s.
pub fn written_basic_in(
    module: &masm::Module,
    header: Vec<u8>,
    name: &str,
    format: llrm_target::object::Format,
    objects: &dyn llrm_debug::DebugObjectTarget,
) -> Result<Vec<u8>, String> {
    timed("object write", || written_basic_inner(module, header, name, format, objects))
}

fn written_basic_inner(
    module: &masm::Module,
    header: Vec<u8>,
    name: &str,
    format: llrm_target::object::Format,
    objects: &dyn llrm_debug::DebugObjectTarget,
) -> Result<Vec<u8>, String> {
    // Build the same semantic segments as backend.objbuild.written, then add
    // the BASIC-owned MODULE_CODE envelope before asking its canonical record
    // serializer to write OMF.
    let mut segments = vec![objbuild::Segment::new(&module.code, Role::Text, true)];
    // A BASIC object does not own C's `_DATA` segment.  Even a zero-length
    // declaration is observable: when this is the first link object it makes
    // LINK establish the DATA class before BC_DATA, unlike BC/PDS/VBDOS, and
    // the BASIC runtime then initializes its local heap against the wrong
    // DGROUP boundary.
    let mut named: IndexSet<String> = IndexSet::default();
    for (name, _items) in &module.data {
        if named.insert(name.clone()) {
            let private = module.private.contains(name);
            segments.push(objbuild::Segment::new(name, uninitialised_role(name), !private));
        }
    }
    let mut symbols: IndexMap<String, (usize, usize)> = IndexMap::default();
    for (name, items) in &module.data {
        let index = segments.iter().position(|one| &one.name == name).expect("every data segment was made");
        let role = segments[index].role;
        let held = if role == Role::Bss { holes(items) } else { items.clone() };
        objbuild::_data(&mut segments[index], index, &held, &mut symbols, module.object.code_model());
    }
    if module.stack > 0 {
        let mut stack = objbuild::Segment::new("STACK", Role::Stack, true);
        stack.image = vec![0; module.stack as usize];
        segments.push(stack);
    }
    let every: Vec<usize> = (0..module.procedures.len()).collect();
    objbuild::_code_by(
        &mut segments[0],
        0,
        module,
        &every,
        &mut symbols,
        &mut Default::default(),
        objbuild::asm_info(objects, format).pref_align,
        |procedure, number| _basic_listing(procedure, number),
    )
    .map_err(|error| error.to_string())?;

    let code = &mut segments[0];
    let header_size = header.len();
    code.image = [header, std::mem::take(&mut code.image)].concat();
    let size = header_size;
    code.lines = code.lines.iter().map(|&(line, at)| (line, at + size)).collect();
    code.bodies = code.bodies.iter().map(|&(mark, at)| (mark, at + size)).collect();
    code.spans =
        std::iter::once([0, size]).chain(code.spans.iter().map(|[start, end]| [start + size, end + size])).collect();
    if module.procedures.last().is_none_or(|last| last.name != "$QB$STAT") {
        return Err("the BASIC statement table must be the final code procedure".into());
    }
    let statement_data = masm::label(module.procedures.len() - 1, 1);
    // The table is data carried by an opaque inline item.  The generic
    // assembly model conservatively emits a private BP prologue before such
    // an item, so OF_STA must name its first block label after that
    // prologue, not the procedure symbol.
    let shifted: Vec<objbuild::Fixup> =
        code.fixups.iter().map(|one| objbuild::Fixup { at: one.at + size, ..one.clone() }).collect();
    let words = HeaderWords::of(module.object.bitness);
    let offset_kind = match words.width {
        8 => objbuild::OFFSET64,
        4 => objbuild::OFFSET32,
        _ => objbuild::OFFSET,
    };
    // A module with no row in its table states no line: BC /O leaves OF_STA 0,
    // and B$STOP then reports "at address" where a non-zero word reports a
    // line.
    let has_rows = module
        .procedures
        .last()
        .is_some_and(
            |table| table.callees.values().any(|callee| callee.code.as_ref().is_some_and(|code| code.len() > 1)),
        );
    code.fixups = has_rows
        .then(|| objbuild::Fixup::new(words.statements, offset_kind, statement_data))
        .into_iter()
        .chain(
            NAMED
                .iter()
                .zip(words.segments)
                .map(|(&(_, _, label), word)| objbuild::Fixup::new(word, offset_kind, label)),
        )
        .chain(shifted)
        .collect();
    let mut symbols: IndexMap<String, (usize, usize)> = symbols
        .into_iter()
        .map(|(name, (segment, offset))| (name, (segment, if segment == 0 { offset + size } else { offset })))
        .collect();
    symbols.insert(HEADER.into(), (0, 0));
    // BC_DS stores DATA keys as literal final code offsets, not relocations.
    // Resolve the frontend's symbolic row labels only after the 30h module
    // header has shifted every code symbol, then remove their temporary
    // fixups. Leaving both the 0030h field and an OFFSET fixup made LINK add
    // them and B$RSTB searched for 0060h forever.
    let read_index = segments.iter().position(|one| one.name == "BC_DS").expect("BC_DS is always emitted");
    let read_segment = &mut segments[read_index];
    for fixup in read_segment.fixups.clone() {
        let (segment, offset) = symbols[&fixup.name];
        if fixup.kind != objbuild::OFFSET || segment != 0 {
            return Err("BC_DS DATA key must resolve to a near code offset".into());
        }
        pack_into(&mut read_segment.image, fixup.at, offset as i64);
    }
    read_segment.fixups.clear();
    let externs: IndexMap<String, String> = module.externs.iter().cloned().collect();
    let object = objbuild::object_of(module, name, segments, &symbols, &Default::default(), &externs)
        .map_err(|error| error.to_string())?;
    if objbuild::asm_info(objects, format).hosted {
        // A host's linker and C spell the runtime's `B$PESD` as `B_PESD`.
        let mut object = object;
        for symbol in &mut object.symbols {
            symbol.name = symbol.name.replace('$', "_");
        }
        // The module's header, where the host's start-up finds it (the
        // flat DOS target reads it from BC_SA).
        let code = object.sections.iter().position(|one| one.name == module.code).ok_or("the code section")?;
        object
            .symbols
            .push(
                llrm_object::Symbol {
                    name: HEADER.replace('$', "_"),
                    binding: llrm_object::Binding::Public,
                    definition: llrm_object::Definition::Defined { section: code, offset: 0 },
                    size: header_size,
                    group: None,
                    visibility: Default::default(),
                    retain: false,
                },
            );
        return objbuild::serialized(objects, &object, format).map_err(|error| error.to_string());
    }
    let emitted = llrm_omf::write::write(&object.object, object.debug.as_ref(), &llrm_x86::mc::omf::X86Omf)
        .map_err(|error| error.to_string())?;
    // QB's classes and combine modes shape a real-mode link; a flat object
    // keeps the ones its writer gave.
    if module.object.bitness != 16 {
        return Ok(emitted);
    }
    _basic_segment_classes(&emitted, &module.code)
}

/// 80387 encodings (`llrm_x86::select::X87_SEQUENCES`, which the
/// encoder prices from too).
pub(crate) fn sequence_bytes(name: &str) -> Option<Vec<u8>> {
    llrm_x86::select::x87_sequence(name).map(<[u8]>::to_vec)
}

#[derive(Clone, Debug)]
pub struct Finalized {
    pub body: lir::LirBody,
    pub callees: IndexMap<i64, masm::Callee>,
}

/// Replace allocated QB intrinsic pseudos with inline-byte placeholders.
pub fn finalized(
    body: &lir::LirBody,
    parameter_bytes: i64,
) -> Result<Finalized, String> {
    let body = masm::cleaned_returns(body, parameter_bytes, 2)?;
    let mut sites: IndexMap<i64, masm::Callee> = IndexMap::default();
    // A site is found by its instruction's address, which the DAG route gives
    // every instruction of one statement alike: `fcos` and `fln` of two
    // statements' one address were both the later one's bytes.
    let mut shared: IndexMap<i64, usize> = IndexMap::default();
    for instruction in body.blocks.iter().flat_map(|block| block.insns.iter()) {
        *shared.entry(instruction.at).or_default() += 1;
    }
    let mut next_at = shared.keys().copied().max().unwrap_or(0);
    let mut blocks = Vec::new();
    for block in &body.blocks {
        let mut instructions = Vec::new();
        for instruction in &block.insns {
            let what = instruction.what.as_ref();
            let code = what.and_then(|what| sequence_bytes(what.name.as_deref().unwrap_or("")));
            let Some(code) = code else {
                instructions.push(Arc::clone(instruction));
                continue;
            };
            let what = what.expect("a named operation");
            let st0 = vec![Loc::st(0)];
            let name = what.name.clone().unwrap_or_default();
            if what.op != Operation::FloatUnary || what.dests != st0 || what.sources != st0 {
                return Err(format!("{name} must be allocated as st(0) -> st(0)"));
            }
            let at = if shared[&instruction.at] > 1 {
                next_at += 1;
                next_at
            } else {
                instruction.at
            };
            sites.insert(
                at,
                masm::Callee {
                    name: format!("$inline_{name}"),
                    far: false,
                    pops: 0,
                    code: Some(vec![masm::InlinePart::Bytes(code)]),
                    frame_free: false,
                    tail: false,
                },
            );
            let mut replaced = (**instruction).clone();
            replaced.at = at;
            replaced.what = Some(Semantics { name: Some(name), ..Semantics::new(Operation::Call) });
            instructions.push(Arc::new(replaced));
        }
        blocks.push(block.with_insns(instructions));
    }
    Ok(Finalized { body: body.with_blocks(blocks), callees: sites })
}

/// The routine a module calls where its runtime does not zero `_BSS` (the
/// Microsoft ones): at its entry and after each CLEAR, whose B$SCLR zeroes
/// BC_DATA only.
pub const ZERO_BSS: &str = "$QB$ZBSS";
/// The routine's code around its two `_BSS` offsets: `push di; push es; push
/// ds; pop es; mov di, start`, then `mov cx, end` and `sub cx, di; shr cx, 1;
/// xor ax, ax; cld; rep stosw; pop es; pop di`.
const ZEROING_ENTER: [u8; 5] = [0x57, 0x06, 0x1E, 0x07, 0xBF];
const ZEROING_COUNT: [u8; 1] = [0xB9];
const ZEROING_FINISH: [u8; 11] = [0x2B, 0xCF, 0xD1, 0xE9, 0x33, 0xC0, 0xFC, 0xF3, 0xAB, 0x07, 0x5F];
/// What zeroing costs: the routine (its code, two offset words, a frame of
/// `push bp; mov bp, sp` and `pop bp`, a `retf`) and one call to it (`push cs;
/// call near`). Zero data of at most this many bytes is cheaper stored.
pub const ZEROING_COST: usize =
    ZEROING_ENTER.len() + ZEROING_COUNT.len() + ZEROING_FINISH.len() + 2 * 2 + (1 + 2 + 1) + 1 + (1 + 3);
/// The two ends of `_BSS`, which the routine zeroes between.
const BSS_START: &str = "$QB$BSS";
const BSS_END: &str = "$QB$BSSE";

/// `ZERO_BSS`: `rep stosw` over `_BSS` with the registers it uses kept (x86-16,
/// as every module of a Microsoft runtime is). A far routine, called as the
/// runtime's are.
fn zeroing_routine(
    registers: llrm_target::FrameRegisters,
    regs: Regs,
) -> masm::Procedure {
    use masm::InlinePart::{Bytes, Fixup};
    let parts = vec![
        Bytes(ZEROING_ENTER.to_vec()),
        Fixup("offset".into(), BSS_START.into(), 0),
        Bytes(ZEROING_COUNT.to_vec()),
        Fixup("offset".into(), BSS_END.into(), 0),
        Bytes(ZEROING_FINISH.to_vec()),
    ];
    masm::routine_of_parts(ZERO_BSS, parts, true, registers, regs)
}

/// The main body's symbol.
pub const MAIN: &str = "$QB$MAIN";
/// The code segment's first byte: the module header.
pub const HEADER: &str = "$QB$HEADER";
/// Each segment the module header names, by the word that names it and the
/// label starting the segment that word is fixed up to.
pub const NAMED: [(usize, &str, &str); 5] = [
    (12, "BC_DS", "$QB$DS"),
    (14, "BC_DATA", "$QB$DATA"),
    (16, "BC_FT", "$QB$FT"),
    (24, "COMMON", "$QB$COMMON"),
    (32, "BC_CN", "$QB$CN"),
];

/// Where MODULE_CODE keeps the addresses it holds, which are the words of the
/// target's near pointer: 16-bit offsets in real mode, as QB's header has them;
/// dwords, each at its own place, where the object is 32-bit. The header is 48
/// bytes either way, so the code starts at 30h.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HeaderWords {
    /// Bytes of an address.
    pub width: usize,
    /// The header's bytes: the code starts after them.
    pub size: usize,
    /// The statement table's, OF_STA.
    pub statements: usize,
    /// BC_DS, BC_DATA, BC_FT, COMMON and BC_CN, in `NAMED`'s order.
    pub segments: [usize; 5],
}

impl HeaderWords {
    pub fn of(bitness: u32) -> Self {
        if bitness == 64 {
            Self { width: 8, size: 80, statements: 16, segments: [24, 32, 40, 48, 56] }
        } else if bitness == 32 {
            Self { width: 4, size: 48, statements: 12, segments: [16, 20, 24, 28, 32] }
        } else {
            Self {
                width: 2,
                size: 48,
                statements: 10,
                segments: [NAMED[0].0, NAMED[1].0, NAMED[2].0, NAMED[3].0, NAMED[4].0],
            }
        }
    }
}

/// A BASIC module object as its frontend lays it out around the code.
pub struct Object {
    /// The code segment's name.
    pub code: String,
    /// MODULE_CODE, but for the words `written_basic` writes afresh.
    pub header: Vec<u8>,
    /// The body the runtime enters right after the header, by its MIR name.
    pub main: String,
    /// Each global's symbol, by its MIR name, where it is not that name.
    pub symbols: BTreeMap<String, String>,
    /// Each HIR data object's symbol, by its id, for a module entering as HIR.
    pub data: BTreeMap<i64, String>,
    /// Each data segment, in order.
    pub segments: Vec<Segment>,
    /// The segment the compiler's constants go in.
    pub constants: String,
    /// The segments outside DGROUP.
    pub private: BTreeSet<String>,
    /// The near symbols LINK must resolve though no code calls them: the
    /// graphics drivers a SCREEN mode needs.
    pub requests: BTreeSet<String>,
    /// How each function is framed, by its MIR name, where not by B$ENRA
    /// with no temporary STRING slot.
    pub frames: BTreeMap<String, Frame>,
    /// Each source line's BASIC line number, for the statement table.
    pub line_numbers: BTreeMap<i64, i64>,
    /// The runtime's stack limit and overflow handler, where the program checks
    /// its stack.
    pub stack_check: Option<model::StackCheck>,
    /// The runtime is a host's (`RuntimePromises::hosted`).
    pub hosted: bool,
}

/// How a function is framed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Frame {
    /// By B$ENRA and B$EXSA, with this many temporary STRING slots.
    Runtime { strings: i64 },
    /// By the function itself, its locals zeroed by its own code.
    Own,
}

/// A data segment: what it holds, in order, and its size where stated.
pub struct Segment {
    pub name: String,
    pub items: Vec<Item>,
    pub size: Option<i64>,
}

/// What a segment holds: a datum as it is, or a global's data by its MIR
/// name, at its offset where stated; one without an offset the pipeline
/// may delete.
#[derive(Clone, Debug)]
pub enum Item {
    Datum(masm::Datum),
    Global {
        name: String,
        at: Option<i64>,
    },
    /// A HIR data object, by its id, for a module entering as HIR: its
    /// global once emitted.
    Object(i64),
}

/// `program`, one HIR module, compiled into the BASIC module object `object`
/// lays out: emitted, each data object `object` names resolved to its
/// global, optimized, assembled.
pub fn compiled(
    program: &model::Program,
    object: &Object,
    options: &Options,
) -> Result<masm::Module, String> {
    let (mut mir, data) = super::emitted(program, options)?;
    let [(module, data)] = [(&mir.modules[0], &data[0])];
    let global = |id: &i64| data.get(id).and_then(|&global| module.global(global).name.owned());
    let mut resolved = Object {
        segments: Vec::new(),
        symbols: object.symbols.clone(),
        data: BTreeMap::new(),
        private: object.private.clone(),
        requests: object.requests.clone(),
        frames: object.frames.clone(),
        line_numbers: object.line_numbers.clone(),
        code: object.code.clone(),
        header: object.header.clone(),
        main: object.main.clone(),
        constants: object.constants.clone(),
        stack_check: program.stack_check.clone(),
        hosted: program.promises.hosted,
    };
    resolved.symbols.extend(object.data.iter().filter_map(|(id, symbol)| Some((global(id)?, symbol.clone()))));
    for segment in &object.segments {
        let items = segment
            .items
            .iter()
            .filter_map(
                |item| match item {
                    Item::Object(id) => global(id).map(|name| Item::Global { name, at: None }),
                    other => Some(other.clone()),
                },
            );
        resolved.segments.push(Segment { name: segment.name.clone(), items: items.collect(), size: segment.size });
    }
    super::optimized(&mut mir, options)?;
    let module =
        llrm_support::debug::timed("assemble", || assembled(&mir.modules[0], &resolved, program.runtime, options))?;
    super::stage_files(options, "", &module)?;
    Ok(module)
}

/// A lifter's `module` compiled into the BASIC module object `object` lays
/// out, the object file `name`: linked against `runtime`, a module of
/// declarations alone, in a program whose segments `segments` lays out,
/// what the layout places kept, optimized, assembled.
#[allow(clippy::too_many_arguments)]
pub fn lifted(
    module: Module,
    runtime: Module,
    object: &Object,
    family: model::RuntimeProfile,
    segments: &SegmentLayout,
    options: &Options,
    name: &str,
) -> Result<Vec<u8>, String> {
    let target = std::rc::Rc::new(crate::abi::qb::LoweredTarget::of(options.cpu()?, object_abi(object, family)));
    let mut program = super::linked(vec![module], runtime, target)?;
    program.segments = segments.clone();
    let placed = object
        .segments
        .iter()
        .flat_map(|one| &one.items)
        .filter_map(
            |item| match item {
                Item::Global { name, .. } => Some(name.clone()),
                Item::Datum(_) | Item::Object(_) => None,
            },
        );
    program.exports.kept = placed.collect();
    super::optimized(&mut program, options)?;
    self::object(&program.modules[0], object, family, options, name)
}

/// `module` compiled for the machine into the BASIC module object `object`
/// lays out, the object file `name`; its runtime `runtime`'s.
pub fn object(
    module: &Module,
    object: &Object,
    runtime: model::RuntimeProfile,
    options: &Options,
    name: &str,
) -> Result<Vec<u8>, String> {
    written_basic(&assembled(module, object, runtime, options)?, object.header.clone(), name, options.arch.objects())
}

/// The calls of the BASIC module object `object` lays out: its runtime's,
/// and its own by their symbols.
fn object_abi(
    object: &Object,
    runtime: model::RuntimeProfile,
) -> HirAbi {
    HirAbi {
        runtime,
        objects: object.symbols.clone(),
        preserved: BTreeSet::new(),
        stack_check: object.stack_check.clone(),
        hosted: object.hosted,
    }
}

/// `module` selected and assembled as a BASIC module: the main body first,
/// each body framed as the runtime frames it, the statement table last, and
/// the data where `object` lays it out.
pub fn assembled(
    module: &Module,
    object: &Object,
    runtime: model::RuntimeProfile,
    options: &Options,
) -> Result<masm::Module, String> {
    let abi = object_abi(object, runtime);
    let mut names = globals::names(module, &options.arch.layout().spaces.roles, &|name| abi.linked(name))?;
    // A symbol the frontend states stands as it is, BASIC's type suffix and
    // all.
    for (at, global) in module.globals.iter().enumerate() {
        let id = GlobalId(at as u32);
        if let Some(symbol) = global.name.as_ref().and_then(|name| object.symbols.get(name)) {
            names.extend(globals::segment_name(module, id, symbol, &options.arch.layout().spaces.roles));
            names.insert((globals::space(module, id), i64::from(id.0)), symbol.clone());
        }
    }
    names.extend(crate::hir::symbols::symbol_names());
    let main = module.named(&object.main).ok_or("no main body")?;
    names.insert((Space::Segment, i64::from(main.0)), MAIN.to_owned());
    names.insert((Space::Segment, MAIN_FRAME_ID), MAIN_FRAME.to_owned());
    let pool = Rc::new(RefCell::new(Pool::new(module.globals.len() as i64)));
    let segments = Segments::of(
        &options.machine,
        Regs(options.arch.registers()),
        crate::backend::target::offset_bytes(&*options.arch),
    );
    let cpu = options.cpu()?;
    let classes = std::rc::Rc::new(crate::backend::classes::RegisterClasses::of(&*options.arch));
    let facts = crate::backend::calleefacts::CalleeFacts::none();
    let mut procedures = Vec::new();
    let mut referenced: BTreeMap<String, bool> = BTreeMap::new();
    let mut rows = Vec::new();
    let mut handled = false;
    let mut main_frame = 0;
    // The runtime enters the module right after its header.
    let order = std::iter::once(main).chain((0..module.globals.len() as u32).map(GlobalId).filter(|&id| id != main));
    for id in order {
        let GlobalKind::Function(function) = &module.global(id).kind else { continue };
        if function.is_declaration() {
            continue;
        }
        let frame = object
            .frames
            .get(module.global(id).name.as_deref().unwrap_or_default())
            .copied()
            .unwrap_or(if object.hosted { Frame::Own } else { Frame::Runtime { strings: 0 } });
        // B$ENRA zero-fills a runtime frame's locals.
        let target = Target {
            facts: &facts,
            cpu,
            segments: &segments,
            selection: options.selection,
            selector: options.isel,
            arch: &*options.arch,
            classes: &classes,
            runtime: runtime.tables(),
            basic: true,
            zeroed: matches!(frame, Frame::Runtime { .. }),
            libcalls: &options.libcalls,
            // The main body's frame is static and a naked one has none.
            reserves_call_frame: id != main && super::framed(module, id) && matches!(frame, Frame::Own),
            keys: None,
        };
        let (procedure, landing, statics) =
            llrm_support::debug::in_function(module.global(id).name.as_deref().unwrap_or_default(), || {
                timed("procedure", || {
                    procedure(module, id, id == main, frame, &names, &abi, &pool, &target, runtime, segments.through)
                })
            })?;
        main_frame += statics;
        // A call laid down as inline code (the landing pad's `cld`) names no
        // routine to link, unless the code itself calls one (the flat frame's).
        for callee in procedure.callees.values() {
            match &callee.code {
                None => {
                    referenced.insert(callee.name.clone(), callee.far);
                }
                Some(parts) => {
                    for part in parts {
                        if let masm::InlinePart::Near(_, name) = part {
                            referenced.insert(name.clone(), false);
                        }
                    }
                }
            }
        }
        rows.extend(procedure.body.blocks.first().map(|entry| super::entry_row(procedures.len(), entry.at)));
        // RESUME NEXT (B$RESN) continues at the first row past the error:
        // with a landing pad, that must be the pad. Without one, each line
        // is a row, the runtime's for an error's line.
        if landing.is_none() && !object.line_numbers.is_empty() {
            let starts = masm::line_starts(&procedure, procedures.len()).map_err(|error| error.0)?;
            for (order, (label, line)) in starts.into_iter().enumerate() {
                let number = object.line_numbers.get(&i64::from(line)).copied().unwrap_or(0);
                rows.push((procedures.len() as i64, order as i64, label, number));
            }
        }
        rows.extend(landing.map(|at| super::landing_row(procedures.len(), at)));
        handled |= landing.is_some();
        procedures.push(procedure);
    }
    // A row states a line, and BC keeps rows only for a module that handles
    // errors: without one, the runtime reports a fault "No line number".
    if !handled {
        rows.clear();
    }
    let word = if options.arch.layout().mode == 32 { 4 } else { 2 };
    procedures.push(super::statement_table(
        &rows,
        options.arch.frame_registers(),
        word,
        Regs(options.arch.registers()),
        object.stack_check.is_some(),
    ));
    let mut data = Vec::new();
    for segment in &object.segments {
        data.push((segment.name.clone(), timed("data layout", || laid_out(module, segment, &names))?));
    }
    // A module whose `_BSS` holds nothing needs no zeroing: its calls lay down
    // no code.
    let bss = data.iter().any(|(name, datums)| {
        name == "_BSS" && datums.iter().any(|one| !matches!(one, masm::Datum::Label(_) | masm::Datum::Align(_)))
    });
    if referenced.remove(ZERO_BSS).is_some() {
        if bss {
            // The statement table stays the final code procedure.
            let last = procedures.len() - 1;
            procedures.insert(last, zeroing_routine(options.arch.frame_registers(), Regs(options.arch.registers())));
        } else {
            for callee in
                procedures.iter_mut().flat_map(|one| one.callees.values_mut()).filter(|one| one.name == ZERO_BSS)
            {
                callee.code = Some(Vec::new());
            }
        }
    }
    let mut pooled = Vec::new();
    if main_frame > 0 {
        pooled.extend([
            masm::Datum::Object(masm::Label { name: MAIN_FRAME.to_owned() }),
            masm::Datum::Bytes(vec![0; main_frame as usize]),
        ]);
    }
    // The pool as C lays its own (`constpool::entry`): each entry on its
    // size, at -Os only where that is free, from where the segment's data
    // ends.
    let start =
        data.iter().find(|(name, _)| *name == object.constants).map_or(0, |(_, datums)| masm::data_size(datums, 0))
            + masm::data_size(&pooled, 0);
    let entries = pool.borrow();
    let ordered: Vec<_> = if cpu.size {
        entries.entries().collect()
    } else {
        crate::backend::constpool::gap_filled(entries.entries(), start)
    };
    let items = ordered
        .into_iter()
        .map(|(bytes, id)| {
            let label = format!("$QB$D{id}");
            names.insert((Space::Segment, id), label.clone());
            let mut item = crate::backend::constpool::entry(label, bytes.to_vec(), cpu.size);
            // An entry nothing names is dropped (`objbuild::live`).
            for datum in &mut item.datums {
                if let masm::Datum::Label(label) = datum {
                    *datum = masm::Datum::Object(label.clone());
                }
            }
            item
        })
        .collect();
    drop(entries);
    pooled.extend(crate::backend::dataorder::laid_down_from(items, cpu.size, start).0);
    pooled.extend(masm::jump_tables(&procedures, &mut names, module));
    let laid: BTreeSet<&str> = object
        .segments
        .iter()
        .flat_map(|one| &one.items)
        .filter_map(|item| match item {
            Item::Global { name, .. } => Some(name.as_str()),
            Item::Datum(_) | Item::Object(_) => None,
        })
        .collect();
    pooled.extend(super::added_data(
        module,
        &|id| module.global(id).name.as_deref().is_some_and(|name| laid.contains(name)),
        &names,
    )?);
    if !pooled.is_empty() {
        match data.iter_mut().find(|(name, _)| *name == object.constants) {
            Some((_, datums)) => datums.extend(pooled),
            None => data.push((object.constants.clone(), pooled)),
        }
    }
    crate::backend::stackphase::laid_from_start_up(
        &mut procedures,
        module,
        &names,
        &|procedure| !shell_stripped(procedure),
        &*options.arch,
        cpu,
        MAIN,
        options.arch.basic_module_call_phase(runtime.value()),
    );
    timed("stack checks", || {
        crate::backend::stackusage::elide_checks(
            &mut procedures,
            &masm::entered_directly(module, &names),
            &*options.arch,
        )
    });
    let defined: BTreeSet<&str> = procedures.iter().map(|one| one.name.as_str()).collect();
    let mut externs: Vec<(String, String)> = referenced
        .iter()
        .filter(|(name, _)| !defined.contains(name.as_str()))
        .map(|(name, &far)| (name.clone(), if far { "far" } else { "near" }.to_owned()))
        .collect();
    for (at, global) in module.globals.iter().enumerate() {
        if matches!(
            &global.kind,
            GlobalKind::Variable(variable) if variable.initializer.is_none()
        ) {
            externs.extend(
                names
                    .get(&(Space::External, at as i64))
                    .filter(|name| name.as_str() != HEADER)
                    .map(|name| (name.clone(), "byte".to_owned())),
            );
        }
    }
    externs.extend(object.requests.iter().map(|name| (name.clone(), "near".to_owned())));
    externs.extend(masm::stack_externs(&procedures, &mut names));
    externs.sort();
    externs.dedup();
    let producer =
        if runtime == model::RuntimeProfile::Qb45 { llrm_debug::Producer::Qb45 } else { llrm_debug::Producer::Native };
    let mut debug = timed("debug info", || {
        debuginfo::described(module, &names, producer, &debuginfo::Machine::of(&*options.arch))
    })?;
    if let Some(debug) = debug.as_mut() {
        debug.format = options.debug_format;
        debug.cfa = options.cfa_locations();
        debug.ranges = options.location_ranges();
    }
    Ok(masm::Module {
        registers: Regs(options.arch.registers()),
        code: object.code.clone(),
        names,
        externs,
        publics: procedures.iter().filter(|one| one.public).map(|one| one.name.clone()).collect(),
        visibility: Default::default(),
        preemptible: Default::default(),
        aliases: Vec::new(),
        data,
        procedures,
        private: object.private.clone(),
        requests: object.requests.clone(),
        far_bss: BTreeSet::new(),
        weak: BTreeSet::new(),
        named: Default::default(),
        retained: Default::default(),
        code_segments: Default::default(),
        code_data: Default::default(),
        comdats: Default::default(),
        debug,
        stack: 0,
        object: options.arch.object(),
        padding: Default::default(),
    })
}

/// A defined function selected, through the machine phases, and framed as
/// BASIC frames it: a naked one not at all, the main body only where it
/// reserves anything, and ending the program where it returns; every other
/// as `frame` says. Its landing pad's block, where it has one, and the
/// bytes of the main body's frame, which is static.
#[allow(clippy::too_many_arguments)]
fn procedure(
    module: &Module,
    id: GlobalId,
    main: bool,
    frame: Frame,
    names: &IndexMap<(Space, i64), String>,
    abi: &HirAbi,
    pool: &Rc<RefCell<Pool>>,
    target: &Target<'_>,
    runtime: model::RuntimeProfile,
    through: Option<RegId>,
) -> Result<(masm::Procedure, Option<i64>, i64), String> {
    let global = module.global(id);
    let machined = assemble::machined(module, global.name.as_deref().unwrap_or_default(), abi, pool, target)?;
    let finalized = timed("masm finalize", || finalized(&machined.body, machined.popped))?;
    let mut callees = finalized.callees;
    let mut reserve = 0;
    let mut entry = 0;
    let mut statics = 0;
    // The runtime's checking entry where it frames a checked procedure; the
    // procedure's own check where it frames itself.
    let check = global
        .function()
        .is_some_and(|one| one.attrs.iter().any(|attr| Fact::of_attribute(attr) == Some(Fact::StackCheck)))
        .then(|| abi.stack_check())
        .flatten()
        .filter(|_| !main);
    let mut stack_check = None;
    let (body, framed) = if !super::framed(module, id) {
        (finalized.body, IndexMap::default())
    } else if main {
        statics = machined.reserve + (machined.reserve & 1);
        (_static_frame(&finalized.body, statics, through), IndexMap::default())
    } else {
        match frame {
            Frame::Runtime { strings } => {
                let bitness = target.arch.layout().mode;
                let word = if bitness == 32 { 4 } else { 2 };
                entry = (machined.reserve + word - 1) / word * word + _RUNTIME_FRAME_HEADER(runtime, bitness)?;
                let by = check.and_then(|one| one.entry.as_deref()).unwrap_or("B$ENRA");
                _runtime_frame(&finalized.body, machined.reserve, runtime, strings, by, bitness)?
            }
            Frame::Own => {
                reserve = machined.reserve;
                stack_check = check.cloned();
                (finalized.body, IndexMap::default())
            }
        }
    };
    callees.extend(framed);
    let mut body = addressvalues::converted(&body);
    if main {
        let exits;
        (body, exits) = ends_program(&body, !target.arch.layout().spaces.far_is_near());
        callees.extend(exits);
    }
    for (at, callee) in &machined.calls {
        if let Some(code) = machined.inline.get(at) {
            callees.insert(
                *at,
                masm::Callee {
                    name: callee.clone(),
                    far: false,
                    pops: 0,
                    code: Some(vec![masm::InlinePart::Bytes(code.clone())]),
                    frame_free: false,
                    tail: false,
                },
            );
            continue;
        }
        let linked = match module.named(callee) {
            Some(one) => names[&(globals::space(module, one), i64::from(one.0))].clone(),
            None => abi.linked(callee),
        };
        callees.insert(
            *at,
            masm::Callee {
                pops: machined.pops.get(at).copied().unwrap_or(0),
                ..masm::Callee::new(linked, machined.far.contains(at))
            },
        );
    }
    let procedure = masm::Procedure {
        name: names[&(Space::Segment, i64::from(id.0))].clone(),
        public: !main && global.linkage == llrm_mir::Linkage::External,
        far: isel::far(global).map_err(|error| error.0)?,
        body,
        // B$ENRA reserves the frame; masm's own shell only one of its own.
        reserve,
        callees,
        interrupt: None,
        size: target.cpu.size,
        entry,
        stack_check,
        probe_stack: None,
        unwind: true,
        // What allocation used: a freed frame register and the registers saved.
        registers: machined.registers.clone(),
    };
    Ok((procedure, machined.landing, statics))
}

/// The BSS class's segments: the start-up zeroes them and the linker stores
/// none of them.
fn uninitialised_role(name: &str) -> Role {
    if matches!(name, "_BSS" | "BSSB") { Role::Bss } else { Role::Data }
}

/// `items` with each run of zero bytes a hole: a zero byte in the image would
/// make the linker store the segment up to it.
fn holes(items: &[masm::Datum]) -> Vec<masm::Datum> {
    items
        .iter()
        .map(|item| match item {
            masm::Datum::Bytes(bytes) if bytes.iter().all(|byte| *byte == 0) => {
                masm::Datum::Fill(masm::Fill { size: bytes.len() as i64, byte: None })
            }
            other => other.clone(),
        })
        .collect()
}

/// `segment`'s data: a segment the module header names starts with its
/// label, and each global lies where the frontend states. Refuses data
/// naming the code past the header, which the recompile moves.
fn laid_out(
    module: &Module,
    segment: &Segment,
    names: &IndexMap<(Space, i64), String>,
) -> Result<Vec<masm::Datum>, String> {
    let name = &segment.name;
    let mut out = Vec::new();
    if let Some(&(_, _, label)) = NAMED.iter().find(|(_, one, _)| one == name) {
        out.push(masm::Datum::Label(masm::Label { name: label.to_owned() }));
    }
    if name == "_BSS" {
        out.push(masm::Datum::Label(masm::Label { name: BSS_START.to_owned() }));
    }
    let mut offset = 0;
    for item in &segment.items {
        let datums = match item {
            Item::Datum(datum) => vec![datum.clone()],
            Item::Global { name: global, at } => {
                if at.is_some_and(|at| at != offset) {
                    return Err(format!("{name} has a gap at {offset:#x}"));
                }
                match (module.named(global), at) {
                    (Some(id), _) => {
                        // Where it says, as `data::Layout` lays a global down.
                        let align = match &module.global(id).kind {
                            GlobalKind::Variable(variable) => variable.align.unwrap_or(1) as i64,
                            GlobalKind::Function(_) => 1,
                        };
                        let padding = (-offset).rem_euclid(align);
                        if padding != 0 && at.is_some() {
                            return Err(format!("{name} places @{global} at {offset:#x}, off its alignment {align}"));
                        }
                        // The padding, then, past a word, the alignment it
                        // reaches (no byte more): the segment is aligned as its
                        // widest item asks (`objbuild`), so the offset is an
                        // address. A placed one keeps its segment as it was.
                        let padded = (padding != 0).then(|| masm::Datum::Bytes(vec![0; padding as usize]));
                        let stated =
                            (align > 2 && at.is_none()).then_some(masm::Datum::Align(masm::Align { to: align }));
                        padded.into_iter().chain(stated).chain(globals::datums(module, id, names)?).collect()
                    }
                    // One the frontend placed nowhere in particular goes with
                    // its global.
                    (None, None) => continue,
                    (None, Some(_)) => return Err(format!("{name} holds @{global}, which the module lacks")),
                }
            }
            Item::Object(id) => return Err(format!("{name} holds data object {id}, which no HIR entry resolved")),
        };
        for datum in &datums {
            if let masm::Datum::Pointer(masm::Pointer { name: target, offset: at, .. }) = datum {
                if target == HEADER && *at != 0 {
                    return Err(format!("{name} names code at {at:#x}, which the recompile moves"));
                }
            }
        }
        offset += datums.iter().map(size_of).sum::<i64>();
        out.extend(datums);
    }
    if segment.size.is_some_and(|size| size != offset) {
        return Err(format!("{name} holds {offset:#x} of its {:#x} bytes", segment.size.unwrap_or_default()));
    }
    // The routine zeroes words: the end is even.
    if name == "_BSS" {
        out.push(masm::Datum::Align(masm::Align { to: 2 }));
        out.push(masm::Datum::Label(masm::Label { name: BSS_END.to_owned() }));
    }
    Ok(out)
}

/// The bytes a datum occupies.
fn size_of(datum: &masm::Datum) -> i64 {
    match datum {
        masm::Datum::Bytes(bytes) => bytes.len() as i64,
        masm::Datum::Pointer(pointer) => i64::from(pointer.bytes),
        masm::Datum::SegmentWord(_) => 2,
        masm::Datum::Fill(fill) => fill.size,
        _ => 0,
    }
}

/// Spell BASIC module fallthrough as the runtime's implicit B$CENP, a far call
/// where the target has far code.
pub fn ends_program(
    body: &lir::LirBody,
    far: bool,
) -> (lir::LirBody, IndexMap<i64, masm::Callee>) {
    let mut sites: IndexMap<i64, masm::Callee> = IndexMap::default();
    let mut blocks = Vec::new();
    let mut fresh = body.blocks.iter().flat_map(|block| block.insns.iter()).map(|one| one.at).max().unwrap_or(0) + 1;
    for block in &body.blocks {
        let mut instructions = Vec::new();
        let mut exits = false;
        for instruction in &block.insns {
            let mut instruction = Arc::clone(instruction);
            if let Some(what) = instruction.what.as_ref().filter(|what| what.op == Operation::Return) {
                exits = true;
                let mut replaced = (*instruction).clone();
                if what.is_sibling_call() {
                    // A sibling call (the DAG selector's, for a last statement
                    // that calls the runtime) is a call
                    // here: the exit follows it.
                    let mut call = what.clone();
                    call.op = Operation::Call;
                    call.name = Some("call".into());
                    if !call.indirect {
                        call.sources.clear();
                    }
                    replaced.what = Some(call);
                    instructions.push(Arc::new(replaced));
                    let mut exit = (*instruction).clone();
                    exit.at = fresh;
                    fresh += 1;
                    exit.what = Some(_semantics(Operation::Call, "call", vec![], vec![]));
                    sites.insert(exit.at, masm::Callee::new("B$CENP", far));
                    instructions.push(Arc::new(exit));
                    continue;
                }
                sites.insert(instruction.at, masm::Callee::new("B$CENP", far));
                replaced.what = Some(_semantics(Operation::Call, "call", vec![], vec![]));
                instruction = Arc::new(replaced);
            }
            instructions.push(instruction);
        }
        // Only the rewritten return becomes non-returning. Branch and jump
        // blocks retain their CFG edges; MASM listing uses the untaken edge to
        // insert an explicit jump when it is not the next laid-out block.
        let succ = if exits { vec![] } else { block.succ.to_vec() };
        blocks.push(lir::LirBlock { succ: succ.into(), ..block.with_insns(instructions).into_inner() }.into());
    }
    (lir::LirBody { noreturn: true, ..body.with_blocks(blocks) }, sites)
}

#[cfg(test)]
#[path = "basic_tests.rs"]
mod basic_tests;
