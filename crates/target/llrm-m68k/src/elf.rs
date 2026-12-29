//! m68k as an ELF32 big-endian relocatable object: the container is
//! `llrm-elf`'s, this is the machine number, the relocation types and the
//! assembler backend (`M68kELFObjectWriter`, `M68kAsmBackend`).
//!
//! # Example
//! `jsr g` on an undefined `g` is two bytes of opcode and a 32-bit field the
//! linker fills: `R_68K_32` at offset 2, addend 0. A `bra` to a label of the
//! same function is resolved here and leaves no relocation.
//!
//! # Complexity
//! O(items): each is encoded once per layout, and a layout repeats only for
//! the branches that grow, each at most once.
//!
//! # See also
//! `llvm/lib/Target/M68k/MCTargetDesc/M68kELFObjectWriter.cpp`, pin
//! d1106deb71cc.

use llrm_elf::{Machine, Relocation};
use llrm_mir::image::{Export, Variable};
use llrm_object::assembler::AsmBackend;
use llrm_object::own::{Place, Places};
use llrm_object::{
    Binding, Definition, Fix, FixupKind, FixupKindInfo, Object, Reloc, Role, Section, Symbol, Target, Title,
    Unsupported,
};
use llrm_support::hash::HashMap;

use crate::compile::Item;
use crate::encode::encode_final;
use crate::object::{absolute_twin, far_branch, relax_step, relaxed_long};

const R_68K_32: u32 = 1;
const R_68K_16: u32 = 2;
const R_68K_8: u32 = 3;
const R_68K_PC32: u32 = 4;
const R_68K_PC16: u32 = 5;
const R_68K_PC8: u32 = 6;

struct M68kElf;

impl Machine for M68kElf {
    const BITS: u8 = 32;
    const WIDE: bool = false;
    const NUMBER: u16 = 4;
    const ADDEND: bool = true;
    const BIG_ENDIAN: bool = true;
    const MIN_SECTION_ALIGN: usize = 1;

    fn backend() -> &'static dyn AsmBackend {
        &Backend
    }

    fn relocation(reloc: &Reloc) -> Result<Relocation, Unsupported> {
        let (kind, width) = match (reloc.kind, reloc.pc_rel) {
            (FixupKind::DATA_4, false) => (R_68K_32, 4),
            (FixupKind::DATA_2, false) => (R_68K_16, 2),
            (FixupKind::DATA_1, false) => (R_68K_8, 1),
            (FixupKind::DATA_4, true) => (R_68K_PC32, 4),
            (FixupKind::DATA_2, true) => (R_68K_PC16, 2),
            (FixupKind::DATA_1, true) => (R_68K_PC8, 1),
            other => return Err(Unsupported(format!("ELF m68k has no relocation for {other:?}"))),
        };
        Ok(Relocation { kind, width })
    }
}

/// `M68kAsmBackend`: data fields, big-endian.
struct Backend;

impl AsmBackend for Backend {
    fn kind_info(
        &self,
        kind: FixupKind,
    ) -> FixupKindInfo {
        kind.info()
    }

    /// `writeNopData`: whole words of `nop`.
    fn write_nop_data(
        &self,
        out: &mut Vec<u8>,
        count: usize,
    ) -> bool {
        if count % 2 != 0 {
            return false;
        }
        for _ in 0..count / 2 {
            out.extend([0x4E, 0x71]);
        }
        true
    }

    fn apply_fixup(
        &self,
        image: &mut [u8],
        at: usize,
        kind: FixupKind,
        pc_rel: bool,
        value: i64,
        section: &str,
    ) -> Result<(), Unsupported> {
        llrm_object::apply_fixup_be(image, at, kind.width(), pc_rel, value, section)
    }
}

/// `object` as an ELF32 big-endian relocatable file.
pub fn write(object: &Object) -> Result<Vec<u8>, Unsupported> {
    llrm_elf::write::<M68kElf>(object)
}

fn data_kind(size: u8) -> FixupKind {
    match size {
        1 => FixupKind::DATA_1,
        2 => FixupKind::DATA_2,
        _ => FixupKind::DATA_4,
    }
}

/// `items` as one object: a `.text` section whose labels are symbols (those
/// with a leading `.` are local). A pc-relative fixup to a label of `items` is
/// resolved here; every other fixup is a relocation. A branch whose 8-bit
/// displacement does not fit, or is 0, takes its 16-bit form and the code is
/// laid out again.
pub fn object(
    name: &str,
    items: &[Item],
) -> Result<Object, String> {
    object_with(name, items, &HashMap::default(), &[])
}

/// [`object`] with the module's globals: `.rodata`, `.data` and `.bss` hold
/// `variables`, defined as symbols the code's fixups and the variables' own
/// pointers relocate against. `exports` is how each function leaves the
/// object (public unless it says otherwise).
pub fn object_with(
    name: &str,
    items: &[Item],
    exports: &HashMap<String, Export>,
    variables: &[Variable],
) -> Result<Object, String> {
    object_with_branches(name, items, exports, variables, false)
}

/// [`object_with`] where `long_branches` (68020 and later) lets a 16-bit branch
/// whose displacement needs more take its 32-bit form
/// (`M68kAsmBackend::getRelaxedOpcodeBranch`, 16 -> 32).
pub fn object_with_branches(
    name: &str,
    items: &[Item],
    exports: &HashMap<String, Export>,
    variables: &[Variable],
    long_branches: bool,
) -> Result<Object, String> {
    object_placed(name, items, exports, variables, &Places::default(), long_branches)
}

/// [`object_with_branches`] with each definition in the section `places` says.
/// A branch to a function of another section is as one out of reach: the linker
/// may put the two apart.
pub fn object_placed(
    name: &str,
    items: &[Item],
    exports: &HashMap<String, Export>,
    variables: &[Variable],
    places: &Places,
    long_branches: bool,
) -> Result<Object, String> {
    let mut items = crate::object::tail_jumps_narrowed(items);
    loop {
        match place(name, &items, exports, variables, places, long_branches)? {
            Placed::Wide(mut wide) => {
                wide.sort_unstable();
                wide.dedup();
                // last first: a far form takes more items than it replaces
                for at in wide.into_iter().rev() {
                    let Item::Inst(inst) = &mut items[at] else { continue };
                    if let Some(next) = relax_step(inst.opcode, long_branches) {
                        inst.opcode = next;
                    } else if let Some(far) = far_branch(inst, format!(".Lfar{at}")) {
                        items.splice(at..=at, far);
                    } else if let Some(twin) = absolute_twin(inst.opcode) {
                        inst.opcode = twin;
                    } else {
                        return Err(format!("{} cannot be relaxed", inst.opcode));
                    }
                }
            }
            Placed::Done(object) => return Ok(object),
        }
    }
}

enum Placed {
    Wide(Vec<usize>),
    Done(Object),
}

/// Whether `label` is a place inside a function, not one's entry.
fn is_local(label: &str) -> bool {
    label.starts_with('.') || label.starts_with(llrm_codegen::backend::blockaddress::PREFIX)
}

/// Where a pc-relative field finds what it names.
enum Reached {
    /// In its own section, this far.
    At(i64),
    /// In another section of the object.
    Apart,
    /// Not a function of the object, or the field is not pc-relative.
    Linked,
}

fn place(
    name: &str,
    items: &[Item],
    exports: &HashMap<String, Export>,
    variables: &[Variable],
    places: &Places,
    long_branches: bool,
) -> Result<Placed, String> {
    // The text sections, `.text` first, and the one each place holds several
    // functions in.
    let mut texts = vec![section(places.function(""), Role::Text, 2)];
    let mut shared: HashMap<&str, usize> = HashMap::from_iter([(".text", 0)]);
    let mut home = 0;
    let mut labels: Vec<(&str, usize, usize)> = Vec::new();
    let mut defined: HashMap<&str, (usize, usize)> = HashMap::default();
    let mut pending = Vec::new();
    for (index, item) in items.iter().enumerate() {
        if let Item::Label(label) = item
            && !is_local(label)
        {
            let place = places.function(label);
            home = shared.get(place.name).copied().filter(|_| place.shared()).unwrap_or(texts.len());
            if home == texts.len() {
                if place.shared() {
                    shared.insert(place.name, home);
                }
                texts.push(section(place, Role::Text, 2));
            }
        }
        let code = &mut texts[home].image;
        match item {
            Item::Label(label) => {
                if defined.insert(label, (home, code.len())).is_some() {
                    return Err(format!("{label} is defined twice"));
                }
                labels.push((label, home, code.len()));
            }
            Item::Bytes(bytes) => code.extend_from_slice(bytes),
            Item::Table(labels) => {
                let encoded = crate::encode::table(labels);
                pending.push((home, code.len(), index, encoded.fixups));
                code.extend_from_slice(&encoded.bytes);
            }
            Item::WordTable(labels) => {
                let encoded = crate::encode::word_table(labels);
                pending.push((home, code.len(), index, encoded.fixups));
                code.extend_from_slice(&encoded.bytes);
            }
            Item::Loc(_) => {}
            Item::Inst(one) => {
                let encoded = encode_final(one)?;
                pending.push((home, code.len(), index, encoded.fixups.clone()));
                code.extend_from_slice(&encoded.bytes);
            }
        }
    }
    let reached = |home: usize, start: usize, fixup: &crate::encode::Fixup| match defined.get(fixup.symbol.as_str()) {
        Some(&(section, target)) if fixup.pc_rel && section == home => {
            Reached::At(target as i64 + fixup.addend - (start + fixup.offset) as i64)
        }
        Some(_) if fixup.pc_rel => Reached::Apart,
        _ => Reached::Linked,
    };
    let mut wide = Vec::new();
    for (home, start, index, fixups) in &pending {
        let past = |fixup: &crate::encode::Fixup, fits: &dyn Fn(i64) -> bool| match reached(*home, *start, fixup) {
            Reached::At(value) => !fits(value),
            Reached::Apart => true,
            Reached::Linked => false,
        };
        let short = |value: i64| (-128..128).contains(&value) && value != 0;
        wide.extend(fixups.iter().filter(|one| one.size == 1 && past(one, &short)).map(|_| *index));
        // a 16-bit branch past +-32 KiB
        if let Item::Inst(inst) = &items[*index]
            && (absolute_twin(inst.opcode).is_some()
                || if long_branches {
                    relaxed_long(inst.opcode).is_some()
                } else {
                    far_branch(inst, String::new()).is_some()
                })
            && fixups.iter().filter(|one| one.size == 2).any(|fixup| past(fixup, &|value| i16::try_from(value).is_ok()))
        {
            wide.push(*index);
        }
    }
    if !wide.is_empty() {
        return Ok(Placed::Wide(wide));
    }

    // Symbols: the labels, then the undefined names the fixups use.
    let mut symbols: Vec<Symbol> = Vec::new();
    let mut index_of: HashMap<String, usize> = HashMap::default();
    // A function ends where the next one of its section starts.
    let mut ends: Vec<usize> = texts.iter().map(|one| one.image.len()).collect();
    let mut sizes: Vec<usize> = Vec::new();
    for (label, home, offset) in labels.iter().rev() {
        let end = if is_local(label) { *offset } else { std::mem::replace(&mut ends[*home], *offset) };
        sizes.push(end - offset);
    }
    for ((label, home, offset), size) in labels.iter().zip(sizes.into_iter().rev()) {
        let local = is_local(label);
        index_of.insert((*label).to_owned(), symbols.len());
        symbols.push(Symbol {
            name: (*label).to_owned(),
            binding: if local { Binding::Local } else { binding_of(exports.get(*label).copied()) },
            definition: Definition::Defined { section: *home, offset: *offset },
            size,
            group: None,
            visibility: Default::default(),
            retain: places.retained.contains(*label),
        });
    }
    // The globals, each a symbol in its section: by role, the one several share
    // before those of one variable, then those the program named.
    let rank = |role: Role| match role {
        Role::ROData => 0,
        Role::Data => 1,
        Role::Bss => 2,
        _ => 3,
    };
    let mut homes: Vec<((usize, bool), Role, Place, &Variable)> = variables
        .iter()
        .map(|one| {
            let (role, place) = crate::data::home(one, places);
            let row = if place.title == Title::Program { (4, false) } else { (rank(role), !place.shared()) };
            (row, role, place, one)
        })
        .collect();
    homes.sort_by_key(|(row, ..)| *row);
    let mut data_sections: Vec<Section> = Vec::new();
    let mut data_relocs: Vec<(usize, usize, usize, i64, String)> = Vec::new();
    let mut shared: HashMap<(&str, Role, bool), usize> = HashMap::default();
    for (_, role, place, one) in homes {
        let key = (place.name, role, place.title == Title::Program);
        let at = shared.get(&key).copied().filter(|_| place.shared()).unwrap_or(data_sections.len());
        if at == data_sections.len() {
            if place.shared() {
                shared.insert(key, at);
            }
            data_sections.push(section(place, role, 1));
        }
        let Section { image, align, spans, .. } = &mut data_sections[at];
        image.resize(image.len().next_multiple_of(one.align), 0);
        // a table of the loader's calls has no symbol
        if !one.name.is_empty() {
            let name = crate::data::symbol(&one.name);
            index_of.insert(name.clone(), symbols.len());
            symbols.push(Symbol {
                name,
                binding: binding_of(Some(one.export)),
                definition: Definition::Defined { section: texts.len() + at, offset: image.len() },
                size: one.bytes.len(),
                group: None,
                visibility: Default::default(),
                retain: places.retained.contains(&crate::data::symbol(&one.name)),
            });
        }
        for reloc in &one.relocs {
            data_relocs.push((at, image.len() + reloc.at, 0, reloc.addend, reloc.symbol.clone()));
        }
        *align = (*align).max(one.align);
        image.extend(&one.bytes);
        if role != Role::Bss {
            *spans = vec![[0, image.len()]];
        }
    }
    let undefined = |symbols: &mut Vec<Symbol>, index_of: &mut HashMap<String, usize>, name: &str| -> usize {
        *index_of
            .entry(name.to_owned())
            .or_insert_with(
                || {
                    symbols.push(Symbol {
                        name: name.to_owned(),
                        binding: Binding::Public,
                        definition: Definition::Undefined,
                        size: 0,
                        group: None,
                        visibility: Default::default(),
                        retain: false,
                    });
                    symbols.len() - 1
                },
            )
    };
    for (section, at, _, addend, symbol) in &data_relocs {
        let target = undefined(&mut symbols, &mut index_of, symbol);
        data_sections[*section]
            .relocs
            .push(
                Reloc::new(
                    *at,
                    Fix::plain(FixupKind::DATA_4),
                    Target::Symbol(target),
                    *addend,
                ),
            );
    }
    for (home, start, index, fixups) in &pending {
        let Section { name: text, image, relocs, .. } = &mut texts[*home];
        for fixup in fixups {
            let at = start + fixup.offset;
            if let Reached::At(value) = reached(*home, *start, fixup) {
                llrm_object::apply_fixup_be(image, at, usize::from(fixup.size), true, value, text).map_err(
                    |error| match &items[*index] {
                        Item::Inst(inst) => format!("{} (`{}` to {}): {}", name, inst.opcode, fixup.symbol, error.0),
                        _ => error.0,
                    },
                )?;
                continue;
            }
            let target = undefined(&mut symbols, &mut index_of, &fixup.symbol);
            let fix =
                if fixup.pc_rel { Fix::relative(data_kind(fixup.size), 0) } else { Fix::plain(data_kind(fixup.size)) };
            relocs.push(Reloc::new(at, fix, Target::Symbol(target), fixup.addend));
        }
    }
    for one in &mut texts {
        one.spans = vec![[0, one.image.len()]];
    }
    Ok(Placed::Done(Object {
        name: name.to_owned(),
        bits: 32,
        sections: texts.into_iter().chain(data_sections).collect(),
        symbols,
        omf_groups: Vec::new(),
        omf_comdat: Vec::new(),
        comdats: Vec::new(),
        frames: Vec::new(),
    }))
}

/// `items` as an ELF32 big-endian relocatable file.
pub fn relocatable(
    name: &str,
    items: &[Item],
) -> Result<Vec<u8>, String> {
    write(&object(name, items)?).map_err(|error| error.0)
}

/// [`object_with_branches`] as ELF bytes.
pub fn relocatable_with_branches(
    name: &str,
    items: &[Item],
    exports: &HashMap<String, Export>,
    variables: &[Variable],
    long_branches: bool,
) -> Result<Vec<u8>, String> {
    write(&object_with_branches(name, items, exports, variables, long_branches)?).map_err(|error| error.0)
}

/// [`relocatable`] with the module's globals; see [`object_with`].
pub fn relocatable_with(
    name: &str,
    items: &[Item],
    exports: &HashMap<String, Export>,
    variables: &[Variable],
) -> Result<Vec<u8>, String> {
    write(&object_with(name, items, exports, variables)?).map_err(|error| error.0)
}

/// An empty section at `place`.
fn section(
    place: Place,
    role: Role,
    align: usize,
) -> Section {
    Section {
        name: place.name.to_owned(),
        title: place.title,
        role,
        near: true,
        align,
        image: Vec::new(),
        spans: Vec::new(),
        relocs: Vec::new(),
    }
}

fn binding_of(export: Option<Export>) -> Binding {
    match export {
        Some(Export::Local) => Binding::Local,
        Some(Export::Weak) => Binding::Weak,
        _ => Binding::Public,
    }
}
