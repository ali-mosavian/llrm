//! m68k put every definition in its role's section, whatever the program said
//! (`__attribute__((section("NAME")))`, `retain`): `__start_NAME` was undefined
//! at the link, and `--gc-sections` dropped a kept symbol.

use std::collections::BTreeMap;

use llrm_m68k::driver::{Level, assembly, cpu_of, object};

const LAYOUT: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"\n";
const NAMED: &str = include_str!("../../../../mc/llrm-object/fixtures/named.ll");
const RETAINED: &str = include_str!("../../../../mc/llrm-object/fixtures/retained.ll");

const TEXT: u32 = 6;
const DATA: u32 = 3;
const CONSTANT: u32 = 2;
const RETAIN: u32 = 0x20_0000;

/// What an ELF32 big-endian file says of its sections and symbols.
struct Elf {
    /// Each symbol's section: its name and flags, and the symbol's place in it.
    symbols: BTreeMap<String, (String, u32, u32)>,
    /// (the relocated section, the type, the symbol's name) of each relocation.
    relocs: Vec<(String, u32, String)>,
}

fn read(bytes: &[u8]) -> Elf {
    let half = |at: usize| usize::from(u16::from_be_bytes([bytes[at], bytes[at + 1]]));
    let word = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
    let text = |at: usize| {
        let end = bytes[at..].iter().position(|&byte| byte == 0).unwrap();
        String::from_utf8_lossy(&bytes[at..at + end]).into_owned()
    };
    // (name, type, flags, offset, size, link, info) of a header
    let header = |index: usize| {
        let at = word(0x20) as usize + index * 40;
        [0, 4, 8, 16, 20, 24, 28].map(|field| word(at + field) as usize)
    };
    let names = header(half(0x32))[3];
    let all: Vec<_> = (0..half(0x30)).map(header).collect();
    let table = all.iter().find(|one| one[1] == 2).expect("a symbol table");
    let strings = all[table[5]][3];
    let entry = |index: usize| table[3] + index * 16;
    let name_of = |index: usize| text(strings + word(entry(index)) as usize);
    let symbols = (0..table[4] / 16)
        .filter(|&one| (1..0xFF00).contains(&half(entry(one) + 14)))
        .map(
            |one| {
                let section = all[half(entry(one) + 14)];
                (name_of(one), (text(names + section[0]), section[2] as u32, word(entry(one) + 4)))
            },
        );
    let relocs = all
        .iter()
        .filter(|one| one[1] == 4)
        .flat_map(
            |one| {
                let home = text(names + all[one[6]][0]);
                (one[3]..one[3] + one[4])
                    .step_by(12)
                    .map(
                        move |at| {
                            let info = word(at + 4);
                            (home.clone(), info & 0xFF, name_of((info >> 8) as usize))
                        },
                    )
            },
        );
    Elf { symbols: symbols.collect(), relocs: relocs.collect() }
}

fn built(
    ir: &str,
    cpu: &str,
) -> Elf {
    read(&object(&format!("{LAYOUT}{ir}"), cpu_of(cpu).unwrap(), Level::Os, "t.ll").expect("compiles"))
}

#[test]
fn a_definition_is_in_the_section_the_program_names() {
    let elf = built(NAMED, "68020");
    let home = |name: &str| {
        let (section, flags, at) = &elf.symbols[name];
        (section.as_str(), *flags, *at)
    };
    assert_eq!((home("first"), home("second")), (("mysec", DATA, 0), ("mysec", DATA, 3)));
    assert_eq!(home("zeros"), ("mysec", DATA, 6));
    assert_eq!((home("words"), home("cleared")), (("myro", CONSTANT, 0), (".bss.mine", DATA, 0)));
    assert_eq!((home("code"), home("more").0), (("mytext", TEXT, 0), "mytext"));
    assert!(home("more").2 > 0);
}

#[test]
fn the_linker_keeps_what_llvm_used_names_and_nothing_else() {
    let elf = built(RETAINED, "68020");
    let kept = |name: &str| elf.symbols[name].1 & RETAIN != 0;
    assert!(["kept_code", "kept_state", "kept_words", "kept_zeros"].into_iter().all(kept));
    assert!(!["after", "main", "other", "plain"].into_iter().any(kept));
}

/// The jump to the next function was dropped, or 8 bits wide, though the linker
/// puts the two apart: `wrapper` ran into whatever follows `.text`.
#[test]
fn a_jump_to_a_function_of_another_section_is_the_linkers() {
    let ir = "define i32 @wrapper(i32 %x) {
  %r = tail call i32 @target(i32 %x)
  ret i32 %r
}
define i32 @target(i32 %x) noinline section \"mytext\" {
  %r = mul i32 %x, 3
  ret i32 %r
}";
    for cpu in ["68000", "68020"] {
        // R_68K_32 of a `jmp`, R_68K_PC32 of a `bra.l`
        let to_target: Vec<_> = built(ir, cpu).relocs.into_iter().filter(|one| one.2 == "target").collect();
        let kind = if cpu == "68000" { 1 } else { 4 };
        assert_eq!(to_target, [(".text".to_owned(), kind, "target".to_owned())], "{cpu}");
    }
    let text = assembly(&format!("{LAYOUT}{ir}"), cpu_of("68000").unwrap(), Level::Os).unwrap();
    let wrapper = text.split("wrapper:").nth(1).and_then(|rest| rest.split("target:").next()).expect("wrapper");
    assert!(wrapper.contains("bra") || wrapper.contains("jmp"), "{text}");
}

/// The listing says the same as the object.
#[test]
fn the_listing_switches_to_the_sections() {
    let listing = |ir: &str| assembly(&format!("{LAYOUT}{ir}"), cpu_of("68020").unwrap(), Level::Os).unwrap();
    let (named, retained) = (listing(NAMED), listing(RETAINED));
    for line in ["mysec,\"aw\"", "myro,\"a\"", ".bss.mine,\"aw\",@nobits", "mytext,\"ax\""] {
        assert!(named.contains(&format!("\t.section\t{line}\n")), "{line}:\n{named}");
    }
    for line in [".text.kept_code,\"axR\"", ".rodata.kept_words,\"aR\"", ".bss.kept_zeros,\"awR\",@nobits"] {
        assert!(retained.contains(&format!("\t.section\t{line}\n")), "{line}:\n{retained}");
    }
}
