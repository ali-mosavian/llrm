//! A section one definition has to itself is spelled for it and aligned as it
//! is, as clang's `-ffunction-sections -fdata-sections` objects are.

use llrm_elf::{Machine, Relocation, write};
use llrm_object::{
    Binding, Definition, FixupKind, FixupKindInfo, Object, Reloc, Role, Section, Symbol, Title, Unsupported,
    assembler::AsmBackend,
};

struct Plain;

struct PlainBackend;

impl AsmBackend for PlainBackend {
    fn kind_info(
        &self,
        kind: FixupKind,
    ) -> FixupKindInfo {
        kind.info()
    }

    fn write_nop_data(
        &self,
        _: &mut Vec<u8>,
        _: usize,
    ) -> bool {
        false
    }
}

impl Machine for Plain {
    const BITS: u8 = 64;
    const WIDE: bool = true;
    const NUMBER: u16 = 62;
    const ADDEND: bool = true;

    fn backend() -> &'static dyn AsmBackend {
        &PlainBackend
    }

    fn relocation(_: &Reloc) -> Result<Relocation, Unsupported> {
        Ok(Relocation { kind: 2, width: 4 })
    }
}

fn section(
    name: &str,
    owner: Option<&str>,
    role: Role,
) -> Section {
    Section {
        name: name.into(),
        title: owner.map_or(Title::Role, |one| Title::Definition(one.to_owned())),
        role,
        near: true,
        align: 1,
        image: vec![0; 3],
        spans: vec![[0, 3]],
        relocs: Vec::new(),
    }
}

fn object(sections: Vec<Section>) -> Object {
    Object {
        name: "t".into(),
        bits: 64,
        sections,
        symbols: Vec::new(),
        omf_groups: Vec::new(),
        omf_comdat: Vec::new(),
        comdats: Vec::new(),
        frames: Vec::new(),
    }
}

/// (name, `sh_flags`, `sh_addralign`) of each section of a little-endian ELF64
/// file.
fn headers(bytes: &[u8]) -> Vec<(String, u64, u64)> {
    let word =
        |at: usize, width: usize| bytes[at..at + width].iter().rev().fold(0u64, |sum, &b| sum << 8 | u64::from(b));
    let (table, size, number, names) = (word(0x28, 8) as usize, word(0x3A, 2) as usize, word(0x3C, 2), word(0x3E, 2));
    let strings = word(table + names as usize * size + 0x18, 8) as usize;
    (1..number as usize)
        .map(|index| {
            let at = table + index * size;
            let name = strings + word(at, 4) as usize;
            let end = bytes[name..].iter().position(|&b| b == 0).unwrap();
            (String::from_utf8_lossy(&bytes[name..name + end]).into_owned(), word(at + 8, 8), word(at + 0x30, 8))
        })
        .collect()
}

/// The floor of 4 a shared section has would pad every function of an -Os
/// program; a constant named `cst4` is no mergeable section.
#[test]
fn a_definitions_section_is_spelled_and_aligned_for_it() {
    let written = write::<Plain>(&object(vec![
        section("TEXT", None, Role::Text),
        section("TEXT", Some("f"), Role::Text),
        section("CONST", Some("cst4"), Role::ROData),
        section("CONST", None, Role::ROData),
        section(".data.rel.ro", Some("names"), Role::Data),
        section("_BSS", Some("zeros"), Role::Bss),
    ]))
    .unwrap();
    let found = headers(&written);
    let found: Vec<_> = found.iter().map(|(name, flags, align)| (name.as_str(), *flags, *align)).collect();
    assert_eq!(
        found[..6],
        [
            (".text", 6, 4),
            (".text.f", 6, 1),
            (".rodata.cst4", 2, 1),
            (".rodata", 2, 4),
            (".data.rel.ro.names", 3, 1),
            (".bss.zeros", 3, 1),
        ]
    );
}

/// A symbol's section index is 16 bits: the 65,536th section's was written as
/// index 0, an undefined symbol.
#[test]
fn more_sections_than_a_symbol_can_name_are_refused() {
    let many = (0..0xFF00).map(|at| section("TEXT", Some(&format!("f{at}")), Role::Text)).collect();
    let why = write::<Plain>(&object(many)).unwrap_err().0;
    assert!(why.contains("65280 sections"), "{why}");
}

/// `--gc-sections` dropped a section marked to be kept: the flag was not
/// written. It is one of GNU's, so the file says it is a GNU one, as the pin's.
#[test]
fn a_kept_section_has_the_retain_flag_in_a_gnu_file() {
    let osabi = |retain| {
        let mut made = object(vec![section("TEXT", Some("f"), Role::Text), section("TEXT", None, Role::Text)]);
        made.symbols.push(Symbol {
            name: "f".into(),
            binding: Binding::Public,
            definition: Definition::Defined { section: 0, offset: 0 },
            size: 3,
            group: None,
            visibility: Default::default(),
            retain,
        });
        let written = write::<Plain>(&made).unwrap();
        let flags = |name: &str| headers(&written).into_iter().find(|one| one.0 == name).expect("the section").1;
        (written[7], flags(".text.f"), flags(".text"))
    };
    assert_eq!((osabi(true), osabi(false)), ((3, 0x20_0006, 6), (0, 6, 6)));
}

/// `section("mysec")` was written `.data.mysec`. The linker defines
/// `__start_mysec` for a section of just that name, and collects the pieces of
/// a table in it, which the floor of 4 parted.
#[test]
fn a_section_the_program_names_has_that_name_and_alignment() {
    let named = |name: &str, role| Section { title: Title::Program, ..section(name, None, role) };
    let written = write::<Plain>(&object(vec![
        named("mysec", Role::Data),
        named(".rodata.cst4", Role::ROData),
        named("mytext", Role::Text),
        section("_DATA", None, Role::Data),
    ]))
    .unwrap();
    let found = headers(&written);
    let found: Vec<_> = found.iter().map(|(name, flags, align)| (name.as_str(), *flags, *align)).collect();
    assert_eq!(found[..4], [("mysec", 3, 1), (".rodata.cst4", 2, 1), ("mytext", 6, 1), (".data", 3, 4)]);
}

/// The type of a section is its name's where the system reads it: a note in a
/// PROGBITS section is none to `readelf -n` or the kernel.
#[test]
fn a_section_the_program_names_has_the_type_its_name_says() {
    let kind = |name: &str| {
        let written =
            write::<Plain>(&object(vec![Section { title: Title::Program, ..section(name, None, Role::Data) }]));
        let written = written.unwrap();
        let table = u64::from_le_bytes(written[0x28..0x30].try_into().unwrap()) as usize;
        written[table + 64 + 4]
    };
    let names = ["mysec", ".note.mine", ".init_array", ".fini_array.5", ".preinit_array", ".init_arrays"];
    assert_eq!(names.map(kind), [1, 7, 14, 15, 16, 1]);
}
