//! The module's defined variables as sdasz80 data, laid out by the shared
//! `llrm_codegen::backend::globals` (the pin's `emitGlobalConstant` split:
//! bytes, zero runs and relocated addresses).

use llrm_codegen::backend::globals;
use llrm_codegen::backend::masm::Datum;
use llrm_mir::module::GlobalKind;

use crate::driver::{Request, program};

/// The area of the zeros; those of aligned zeros start with it.
const BSS: &str = "_BSS";

/// The assembler symbol of the C name `name`: SDCC's underscore, and `$` and
/// the byte in hex for a character sdasz80 cannot spell (`.str.1`).
pub fn symbol(name: &str) -> String {
    let mut out = String::from("_");
    for c in name.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            out.push(c);
        } else {
            out.push_str(&format!("${:02x}", c as u32));
        }
    }
    out
}

/// Every defined variable with an initializer: constants in `_CONST`, zeros
/// in `_BSS`, the rest in `_DATA`; one asked to be aligned to N in the area of
/// that name and N (`_DATA4`).
pub fn text(
    ir: &str,
    request: &Request,
) -> Result<String, String> {
    text_at(ir, &crate::compile::effective(ir, request)?)
}

/// [`text`] at `request.level` as it stands (no `oz_best_of` choice). Kept for
/// the module's next ask: pricing a compile and emitting it each asked for it,
/// and each ran the whole mid-end for the data alone.
pub(crate) fn text_at(
    ir: &str,
    request: &Request,
) -> Result<String, String> {
    crate::compile::kept_data_text(ir, request, || data_text(ir, request))
}

fn data_text(
    ir: &str,
    request: &Request,
) -> Result<String, String> {
    text_of(&program(ir, request)?)
}

/// The data text of a module the mid-end has made.
pub(crate) fn text_of(program: &llrm_mir::program::Program) -> Result<String, String> {
    let module = &program.modules[0];
    let spaces = crate::driver::machine().spaces();
    let names = globals::names(module, &spaces, &|name| symbol(name))?;
    let mut out = String::new();
    let mut stated = llrm_support::hash::HashSet::default();
    for (at, global) in module.globals.iter().enumerate() {
        let GlobalKind::Variable(variable) = &global.kind else { continue };
        if variable.initializer.is_none() || global.name.as_deref().is_some_and(globals::is_compiler_only) {
            continue;
        }
        let id = llrm_mir::GlobalId(at as u32);
        let datums = globals::datums(module, id, &names)?;
        // a variable of zeros is bss: space the program's start clears, not
        // bytes of the image
        let bss = !variable.constant
            && datums.iter().all(|datum| match datum {
                Datum::Label(_) | Datum::Object(_) => true,
                Datum::Bytes(bytes) => bytes.iter().all(|byte| *byte == 0),
                Datum::Fill(fill) => fill.byte.unwrap_or(0) == 0,
                _ => false,
            });
        let area = match (variable.constant, bss) {
            (true, _) => "_CONST",
            (false, true) => BSS,
            (false, false) => "_DATA",
        };
        // no type is aligned here, so the source asked for this one
        let align = variable.align.unwrap_or(1).max(1);
        if align > crate::MAX_ALIGN {
            let name = global.name.as_deref().unwrap_or("a global");
            return Err(format!("{name} is aligned to {align}: past {}", crate::MAX_ALIGN));
        }
        if align == 1 {
            out.push_str(&format!("\t.area {area}\n"));
        } else {
            let area = format!("{area}{align}");
            if stated.insert(area.clone()) {
                out.push_str(&base_note(&area, align, bss));
            }
            out.push_str(&format!("\t.area {area}\n"));
        }
        for datum in datums {
            match datum {
                Datum::Bytes(bytes) if bss => out.push_str(&format!("\t.ds {}\n", bytes.len())),
                Datum::Fill(fill) if bss => out.push_str(&format!("\t.ds {}\n", fill.size)),
                Datum::Label(label) | Datum::Object(label) => {
                    out.push_str(&format!("\t.globl {0}\n{0}::\n", label.name));
                }
                Datum::Bytes(bytes) => {
                    for chunk in bytes.chunks(16) {
                        let list: Vec<String> = chunk.iter().map(u8::to_string).collect();
                        out.push_str(&format!("\t.db {}\n", list.join(",")));
                    }
                }
                Datum::Fill(fill) => match fill.byte {
                    None => out.push_str(&format!("\t.ds {}\n", fill.size)),
                    Some(byte) => (0..fill.size).for_each(|_| out.push_str(&format!("\t.db {byte}\n"))),
                },
                Datum::Pointer(pointer) if !pointer.far && matches!(pointer.bytes, 2 | 4) => {
                    out.push_str(&format!("\t.dw {}{}\n", pointer.name, offset(pointer.offset)));
                    if pointer.bytes == 4 {
                        out.push_str("\t.dw 0\n");
                    }
                }
                other => return Err(format!("a datum the Z80 cannot lay out: {other:?}")),
            }
        }
        // the next object of the area, in this module or the next one linked,
        // starts at a multiple too
        let past = program.layout.alloc_size(&module.context.types, variable.ty) % align;
        if past != 0 {
            out.push_str(&format!("\t.ds {}\n", align - past));
        }
    }
    Ok(out)
}

/// What the link of a module with the aligned area `area` must do. sdldz80
/// packs areas byte to byte and cannot be told an area's alignment, so only its
/// base address places what is in it.
fn base_note(
    area: &str,
    align: u64,
    bss: bool,
) -> String {
    let cleared = if bss { ", cleared at start as _BSS is" } else { "" };
    format!("; link with -b {area}=ADDRESS, a multiple of {align}{cleared}\n")
}

fn offset(by: i64) -> String {
    if by == 0 { String::new() } else { format!("{by:+}") }
}

/// The bytes `text` puts in the linked image: `.db`, `.dw` and `.ds` outside
/// the zeros' areas (the program's start clears those).
pub(crate) fn image_bytes(text: &str) -> u32 {
    let mut bss = false;
    let mut bytes = 0;
    for line in text.lines().map(str::trim) {
        if let Some(area) = line.strip_prefix(".area ") {
            bss = area.trim().starts_with(BSS);
        } else if let Some(list) = line.strip_prefix(".db ") {
            bytes += list.split(',').count() as u32;
        } else if line.starts_with(".dw ") {
            bytes += 2;
        } else if let Some(size) = line.strip_prefix(".ds ") {
            if !bss {
                bytes += size.trim().parse::<u32>().unwrap_or(0);
            }
        }
    }
    bytes
}
