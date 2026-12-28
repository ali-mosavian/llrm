//! `-ffunction-sections -fdata-sections` was refused by the arm64 backend
//! ("unrecognized argument"): a linker kept every unused function and global.

use llrm_arm64::driver::{self, Emit, Level};
use llrm_arm64::machine::Platform;
use llrm_debug::Described;
use llrm_object::own::OwnSections;
use llrm_object::{Role, Title};

const BOTH: OwnSections = OwnSections { functions: true, data: true };

const UNUSED: &str = include_str!("../../../mc/llrm-object/fixtures/unused.ll");

fn described(
    text: &str,
    platform: Platform,
    own: OwnSections,
) -> Described {
    let text = format!(
        "target triple = \"{}\"\ntarget datalayout = \"{}\"\n{}",
        platform.triple(),
        platform.datalayout(),
        text
    );
    driver::object_with(&text, platform, "t", Level::Os, Emit { debug: false, own }).expect("lowers")
}

/// The names defined in the sections a linker keeps for `root`: its own and
/// those the relocations of a kept one name.
fn kept(
    object: &llrm_object::Object,
    root: &str,
) -> Vec<String> {
    use llrm_object::{Definition, Target};
    let home = |symbol: usize| match object.symbols[symbol].definition {
        Definition::Defined { section, .. } => Some(section),
        Definition::Undefined => None,
    };
    let named = object.symbols.iter().position(|one| one.name == root).expect("the root");
    let mut work = Vec::from_iter(home(named));
    let mut found = std::collections::BTreeSet::new();
    while let Some(section) = work.pop() {
        if found.insert(section) {
            work.extend(object.sections[section].relocs.iter().filter_map(|one| match one.target {
                Target::Symbol(symbol) => home(symbol),
                Target::Section(section) => Some(section),
                Target::OmfGroup(_) => None,
            }));
        }
    }
    let defined = (0..object.symbols.len()).filter(|&one| home(one).is_some_and(|section| found.contains(&section)));
    defined.map(|one| object.symbols[one].name.clone()).collect()
}

#[test]
fn a_linker_keeps_only_what_main_reaches() {
    let shared = kept(&described(UNUSED, Platform::Linux, OwnSections::default()).object, "main");
    assert!(shared.iter().any(|name| name == "unused"), "premise: one section keeps all: {shared:?}");
    let own = kept(&described(UNUSED, Platform::Linux, BOTH).object, "main");
    assert!(["main", "used", "used_words", "used_zeros"].iter().all(|name| own.iter().any(|one| one == name)));
    assert!(own.iter().all(|name| !name.contains("unused")), "{own:?}");
}

/// A function's jump table is in its own section too, as the pin has it
/// (`getSectionForJumpTable`): in `.rodata` it stays with any other's.
#[test]
fn a_jump_table_goes_with_its_function() {
    let object = described(UNUSED, Platform::Linux, OwnSections { functions: true, data: false }).object;
    let owners: Vec<_> =
        object.sections.iter().filter(|one| one.name == ".rodata").map(|one| one.title.clone()).collect();
    let own = |name: &str| Title::Definition(name.to_owned());
    assert_eq!(owners, [Title::Role, own("used"), own("unused")]);
}

/// Mach-O's linker splits a section at its symbols: clang ignores the flags
/// there.
#[test]
fn a_mach_o_object_is_the_same_with_the_flags() {
    let of = |own| described(UNUSED, Platform::Darwin, own).object;
    assert_eq!(of(BOTH), of(OwnSections::default()));
}

/// The definitions the linker keeps though nothing refers to them (`retain`),
/// or the others, by name.
fn held(
    object: &llrm_object::Object,
    retain: bool,
) -> std::collections::BTreeSet<&str> {
    let defined = object.symbols.iter().filter(|one| one.definition != llrm_object::Definition::Undefined);
    defined.filter(|one| one.retain == retain).map(|one| one.name.as_str()).collect()
}

/// `llvm.used` was read by nobody: `--gc-sections` dropped each
/// `__attribute__((retain))` function and global.
#[test]
fn the_linker_keeps_what_llvm_used_names_and_nothing_else() {
    let text = include_str!("../../../mc/llrm-object/fixtures/retained.ll");
    for own in [OwnSections::default(), BOTH] {
        let object = described(text, Platform::Linux, own).object;
        assert!(held(&object, true).is_superset(&["kept_code", "kept_state", "kept_words", "kept_zeros"].into()));
        assert!(held(&object, false).is_superset(&["after", "main", "other", "plain"].into()));
    }
    let object = described(text, Platform::Darwin, BOTH).object;
    assert_eq!(held(&object, true), ["_kept_code", "_kept_state", "_kept_words", "_kept_zeros"].into());
    assert!(object.sections.iter().all(|one| one.title == Title::Role), "a section is split at its symbols");
}

/// arm64 put every global and function in its role's section whatever the
/// program said: `__start_mysec` was undefined at the link, and a start-up
/// table another object collects was missing its entries.
#[test]
fn a_definition_is_in_the_section_the_program_names() {
    let text = include_str!("../../../mc/llrm-object/fixtures/named.ll");
    for (platform, prefix, own) in
        [(Platform::Linux, "", OwnSections::default()), (Platform::Linux, "", BOTH), (Platform::Darwin, "_", BOTH)]
    {
        let object = described(text, platform, own).object;
        let home = |name: &str| {
            let name = format!("{prefix}{name}");
            let symbol = object.symbols.iter().find(|one| one.name == name).expect(&name);
            let llrm_object::Definition::Defined { section, offset } = symbol.definition else { panic!("{name}") };
            let section = &object.sections[section];
            assert_eq!(section.title, Title::Program, "{name}");
            (section.name.as_str(), section.role, section.align, offset)
        };
        assert_eq!((home("first"), home("second")), (("mysec", Role::Data, 1, 0), ("mysec", Role::Data, 1, 3)));
        assert_eq!(home("zeros"), ("mysec", Role::Data, 1, 6));
        assert_eq!(home("words"), ("myro", Role::ROData, 4, 0));
        assert_eq!(home("cleared"), (".bss.mine", Role::Bss, 4, 0));
        assert_eq!((home("code").0, home("more").0), ("mytext", "mytext"));
        assert!(home("more").3 > 0);
    }
}
