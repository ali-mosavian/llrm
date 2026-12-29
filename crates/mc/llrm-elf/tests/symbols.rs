use llrm_elf::read::File;
use llrm_elf::{Machine, Relocation, write};
use llrm_object::symbols::State;
use llrm_object::{Binding, Definition, Object, Reloc, Role, Section, Symbol, Unsupported, assembler::AsmBackend};

struct Plain;

struct PlainBackend;

impl AsmBackend for PlainBackend {
    fn kind_info(
        &self,
        kind: llrm_object::FixupKind,
    ) -> llrm_object::FixupKindInfo {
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

    fn relocation(reloc: &Reloc) -> Result<Relocation, Unsupported> {
        Err(Unsupported(format!("{:?}", reloc.kind)))
    }
}

fn symbol(
    name: &str,
    binding: Binding,
    definition: Definition,
) -> Symbol {
    Symbol {
        name: name.into(),
        binding,
        definition,
        size: 0,
        group: None,
        visibility: Default::default(),
        retain: false,
    }
}

fn object() -> Vec<u8> {
    let here = Definition::Defined { section: 0, offset: 0 };
    let object = Object {
        name: "s.s".into(),
        bits: 64,
        sections: vec![Section {
            title: Default::default(),
            name: ".text".into(),
            role: Role::Text,
            image: vec![0; 4],
            relocs: Vec::new(),
            align: 4,
            near: true,
            spans: vec![[0, 4]],
        }],
        symbols: vec![
            symbol("own", Binding::Local, here),
            symbol("strong", Binding::Public, here),
            symbol("weak", Binding::Weak, here),
            symbol("used", Binding::Public, Definition::Undefined),
            symbol("maybe", Binding::Weak, Definition::Undefined),
        ],
        omf_groups: Vec::new(),
        omf_comdat: Vec::new(),
        comdats: Vec::new(),
        frames: Vec::new(),
    };
    write::<Plain>(&object).expect("writes")
}

fn symbols(bytes: &[u8]) -> Vec<(String, State)> {
    let file = File::read(bytes).expect("an ELF file");
    let mut symbols: Vec<_> = file.symbols().expect("symbols").into_iter().map(|one| (one.name, one.state)).collect();
    symbols.sort_by(|a, b| a.0.cmp(&b.0));
    symbols
}

fn word(
    bytes: &[u8],
    at: usize,
    width: usize,
) -> usize {
    bytes[at..at + width].iter().rev().fold(0, |sum, &one| sum << 8 | usize::from(one))
}

/// Where the header of the symbol table begins.
fn table(bytes: &[u8]) -> usize {
    let (headers, count) = (word(bytes, 0x28, 8), word(bytes, 0x3C, 2));
    (0..count).map(|one| headers + one * 64).find(|&at| word(bytes, at + 4, 4) == 2).expect("a symbol table")
}

#[test]
fn an_object_shows_what_it_defines_and_uses() {
    let mut bytes = object();
    let expected = [
        ("maybe", State::Undefined { weak: true }),
        ("strong", State::Defined { weak: false }),
        ("used", State::Undefined { weak: false }),
        ("weak", State::Defined { weak: true }),
    ];
    assert_eq!(symbols(&bytes), expected.map(|(name, state)| (name.to_owned(), state)));

    // `strong` made a common symbol of 12 bytes, aligned to 8.
    let header = table(&bytes);
    let (first, size) = (word(&bytes, header + 0x18, 8), word(&bytes, header + 0x20, 8));
    let names = headers_strings(&bytes, header);
    let entry = (first..first + size)
        .step_by(24)
        .find(|&at| bytes[names + word(&bytes, at, 4)..].starts_with(b"strong\0"))
        .expect("its entry");
    bytes[entry + 6..entry + 8].copy_from_slice(&0xFFF2_u16.to_le_bytes());
    bytes[entry + 8..entry + 16].copy_from_slice(&8_u64.to_le_bytes());
    bytes[entry + 16..entry + 24].copy_from_slice(&12_u64.to_le_bytes());
    assert_eq!(symbols(&bytes)[1], ("strong".to_owned(), State::Common { size: 12, align: 8 }));
}

/// Where the strings of the symbol table at `header` begin.
fn headers_strings(
    bytes: &[u8],
    header: usize,
) -> usize {
    let strings = word(bytes, 0x28, 8) + word(bytes, header + 0x28, 4) * 64;
    word(bytes, strings + 0x18, 8)
}

/// A shared library's symbol table is stripped, or names what its dynamic one
/// does not show: only the dynamic one counts.
#[test]
fn a_shared_library_shows_its_dynamic_symbols() {
    let mut bytes = object();
    bytes[0x10] = 3;
    assert!(File::read(&bytes).expect("an ELF file").is_shared().expect("a type"));
    assert_eq!(symbols(&bytes), []);
    let kind = table(&bytes) + 4;
    bytes[kind] = 11;
    assert_eq!(symbols(&bytes).len(), 4);
}

#[test]
fn a_file_cut_short_is_refused() {
    let bytes = object();
    for end in 0..bytes.len() {
        assert!(File::read(&bytes[..end]).is_err(), "cut at {end:#x} of {:#x}", bytes.len());
    }
}
