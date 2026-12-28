//! `-ffunction-sections -fdata-sections` was refused by the arm64 backend
//! ("unrecognized argument"): a linker kept every unused function and global.

use llrm_arm64::driver::{self, Emit, Level};
use llrm_arm64::machine::Platform;
use llrm_debug::Described;
use llrm_object::own::OwnSections;

const BOTH: OwnSections = OwnSections { functions: true, data: true };

fn described(
    platform: Platform,
    own: OwnSections,
) -> Described {
    let text = format!(
        "target triple = \"{}\"\ntarget datalayout = \"{}\"\n{}",
        platform.triple(),
        platform.datalayout(),
        include_str!("../../../mc/llrm-object/fixtures/unused.ll")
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
    let shared = kept(&described(Platform::Linux, OwnSections::default()).object, "main");
    assert!(shared.iter().any(|name| name == "unused"), "premise: one section keeps all: {shared:?}");
    let own = kept(&described(Platform::Linux, BOTH).object, "main");
    assert!(["main", "used", "used_words", "used_zeros"].iter().all(|name| own.iter().any(|one| one == name)));
    assert!(own.iter().all(|name| !name.contains("unused")), "{own:?}");
}

/// A function's jump table is in its own section too, as the pin has it
/// (`getSectionForJumpTable`): in `.rodata` it stays with any other's.
#[test]
fn a_jump_table_goes_with_its_function() {
    let object = described(Platform::Linux, OwnSections { functions: true, data: false }).object;
    let owners: Vec<_> =
        object.sections.iter().filter(|one| one.name == ".rodata").map(|one| one.owner.as_deref()).collect();
    assert_eq!(owners, [None, Some("used"), Some("unused")]);
}

/// Mach-O's linker splits a section at its symbols: clang ignores the flags
/// there.
#[test]
fn a_mach_o_object_is_the_same_with_the_flags() {
    let of = |own| described(Platform::Darwin, own).object;
    assert_eq!(of(BOTH), of(OwnSections::default()));
}
