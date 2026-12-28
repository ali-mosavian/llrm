//! The machine code of arm64: an instruction as data (`inst`), its encoding
//! (`encode`), its text (`text`) and the immediates the encodings code
//! (`immediate`). Translated from LLVM's `AArch64` MC layer.

pub mod backend;
pub mod elf;
pub mod encode;
pub mod fixup;
pub mod immediate;
pub mod inst;
pub mod macho;
mod text;
pub mod unwind;
pub mod visit;

#[cfg(test)]
pub(crate) mod tests;

use llrm_debug::{DebugObjectTarget, Info};
use llrm_object::{AsmInfo, Object, ObjectTarget, Unsupported, UnwindKind};

/// arm64's object writers.
pub struct Arm64Objects;

impl ObjectTarget for Arm64Objects {
    fn write_object(
        &self,
        format: &str,
        object: &Object,
    ) -> Result<Vec<u8>, Unsupported> {
        self.write_described(format, object, None)
    }

    fn asm_info(
        &self,
        format: &str,
    ) -> Option<AsmInfo> {
        matches!(format, "macho" | "elf").then_some(AsmInfo {
            pref_align: false,
            hosted: true,
            unwind: if format == "macho" { UnwindKind::Compact } else { UnwindKind::EhFrame },
            dwarf_relocs_across_sections: format != "macho",
        })
    }
}

impl DebugObjectTarget for Arm64Objects {
    fn write_described(
        &self,
        format: &str,
        object: &Object,
        debug: Option<&Info>,
    ) -> Result<Vec<u8>, Unsupported> {
        let dwarf = llrm_dwarf::Dwarf {
            relocs_across_sections: self.asm_info(format).is_some_and(|one| one.dwarf_relocs_across_sections),
        };
        let expanded = match format {
            "elf" | "macho" => llrm_debug::expanded(object, debug, &dwarf)?,
            _ => std::borrow::Cow::Borrowed(object),
        };
        let object = &*expanded;
        match format {
            "macho" if !object.frames.is_empty() => llrm_macho::write(&with_unwind(object)?, &macho::Arm64MachO),
            "macho" => llrm_macho::write(object, &macho::Arm64MachO),
            "elf" if !object.frames.is_empty() => {
                // `.eh_frame` goes in whether or not `-g` is on, for the frames
                // the backend declared.
                elf::write(&llrm_dwarf::eh_frame::expanded(object, &unwind::eh_target(false))?)
            }
            "elf" => elf::write(object),
            _ => Err(Unsupported(format!("no {format} writer for arm64 yet"))),
        }
    }

    fn debug_caps(
        &self,
        _: &str,
        _: llrm_debug::Format,
    ) -> llrm_debug::DebugCaps {
        llrm_dwarf::CAPS
    }
}

/// `object` with `__eh_frame` and `__compact_unwind` for the frames the backend
/// declared: ld64 reads an entry of 32 bytes for each function (its address,
/// its length, the encoding, a personality and a language-specific area).
fn with_unwind(object: &Object) -> Result<Object, Unsupported> {
    use llrm_object::{Fix, Reloc, Role, Section, Target};
    let encodings: Vec<u32> = object.frames.iter().map(|frame| unwind::compact_encoding(&frame.cfi)).collect();
    let (mut image, mut relocs) = (Vec::new(), Vec::new());
    for (frame, encoding) in object.frames.iter().zip(&encodings) {
        relocs.push(Reloc::new(image.len(), Fix::abs(8), Target::Section(frame.section), frame.offset as i64));
        image.extend(0u64.to_le_bytes());
        image.extend((frame.length as u32).to_le_bytes());
        image.extend(encoding.to_le_bytes());
        image.extend([0u8; 16]);
    }
    // The pin writes `__compact_unwind` before `__eh_frame`.
    let mut sections = object.sections.clone();
    sections.push(Section {
        title: Default::default(),
        retain: false,
        name: "__compact_unwind".to_owned(),
        role: Role::Unwind,
        near: true,
        align: 8,
        spans: vec![[0, image.len()]],
        image,
        relocs,
    });
    // `__eh_frame` holds the frames the compact words leave to DWARF, and is
    // not there without one.
    // https://github.com/llvm/llvm-project/blob/d1106deb71cc81016406a1917d0508d2df296266/llvm/lib/MC/MCDwarf.cpp#L2170-L2222:
    // `NeedsEHFrameSection` is set only by a DWARF-mode word, and a frame
    // with another word is skipped (`OmitDwarfIfHaveCompactUnwind`, Darwin).
    let frames: Vec<_> = object
        .frames
        .iter()
        .zip(&encodings)
        .filter(|(_, encoding)| unwind::is_dwarf(**encoding))
        .map(|(frame, _)| frame.clone())
        .collect();
    let object = Object { sections, frames, ..object.clone() };
    if object.frames.is_empty() {
        return Ok(object);
    }
    Ok(llrm_dwarf::eh_frame::expanded_as(&object, &unwind::eh_target(true), "__eh_frame")?.0)
}
