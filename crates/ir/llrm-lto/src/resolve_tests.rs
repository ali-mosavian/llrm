use std::collections::BTreeSet;

use llrm_mir::{Module, parse};
use llrm_object::Visibility;
use llrm_object::symbols::{State, Symbol};

use super::{Duplicate, Dynamic, File, Resolution, Wanted, resolve};

fn module(text: &str) -> Module {
    parse::module(text).unwrap_or_else(|error| panic!("{error}\n{text}"))
}

/// A function that calls nothing.
fn leaf(name: &str) -> String {
    format!("define void @{name}() {{\n  ret void\n}}\n")
}

/// A function that calls `callee`.
fn caller(
    name: &str,
    callee: &str,
) -> String {
    format!("define void @{name}() {{\n  call void @{callee}()\n  ret void\n}}\n")
}

fn uses(name: &str) -> Symbol {
    Symbol::plain(name.to_owned(), State::Undefined { weak: false })
}

fn defines(name: &str) -> Symbol {
    Symbol::plain(name.to_owned(), State::Defined { weak: false })
}

fn unit(module: &Module) -> File<'_> {
    File::unit(module, false).expect("a unit")
}

fn member(module: &Module) -> File<'_> {
    File::unit(module, true).expect("a unit")
}

/// The link of `files` into a program, with a runtime that has `memcpy` and
/// `malloc`.
fn linked(files: &[File<'_>]) -> Result<Resolution, Duplicate> {
    asked(files, false, Dynamic::PROGRAM, &[])
}

fn asked(
    files: &[File<'_>],
    relocatable: bool,
    dynamic: Dynamic<'_>,
    wrapped: &[String],
) -> Result<Resolution, Duplicate> {
    let (runtime, library) = (BTreeSet::from(["memcpy".to_owned()]), BTreeSet::from(["malloc".to_owned()]));
    let roots = ["start".to_owned()];
    resolve(files, Wanted { roots: &roots, runtime: &runtime, library: &library, relocatable, dynamic, wrapped })
}

fn preserved(files: &[File<'_>]) -> Vec<String> {
    linked(files).expect("links").preserved.into_iter().collect()
}

/// `helper` is called by a unit only; `main` by the startup object, `compare`
/// by an assembly object, `hook` by a shared library and `malloc` by no file
/// the link can see: dropping any of the four breaks the program.
#[test]
fn what_only_units_use_is_not_preserved() {
    let text = [caller("main", "helper"), leaf("helper"), leaf("compare"), leaf("hook"), leaf("malloc"), leaf("start")]
        .concat();
    let module = module(&text);
    let files = [
        File::object(vec![uses("main")], false),
        unit(&module),
        File::object(vec![uses("compare")], false),
        File::shared(vec![uses("hook"), defines("printf")]),
    ];
    assert_eq!(preserved(&files), ["compare", "hook", "main", "malloc", "start"]);
}

/// A program that defines a function a shared library also has: the library's
/// own calls bind to the program's.
#[test]
fn a_definition_a_shared_library_also_has_is_preserved() {
    let module = module(&[leaf("write_log"), leaf("other")].concat());
    let library = || File::shared(vec![defines("write_log")]);
    assert_eq!(preserved(&[unit(&module), library()]), ["write_log"]);
    assert_eq!(preserved(&[library(), unit(&module)]), ["write_log"]);
}

/// `-shared` dropped a library's whole interface: nothing in the link uses
/// `api`. What the library hides stays its own, whichever file says so, and an
/// inline function each user has a copy of needs no place in the table.
#[test]
fn a_shared_library_preserves_what_it_shows() {
    let text = [
        leaf("api"),
        leaf("local"),
        leaf("hidden_by_other"),
        "define hidden void @hidden() {\n  ret void\n}\n".to_owned(),
        "define protected void @protected() {\n  ret void\n}\n".to_owned(),
        "define linkonce_odr void @inline() unnamed_addr {\n  ret void\n}\n".to_owned(),
        "define linkonce_odr void @addressed() {\n  ret void\n}\n".to_owned(),
    ]
    .concat();
    let (library, other) = (module(&text), module("declare hidden void @hidden_by_other()\n"));
    let files = [unit(&library), unit(&other)];
    let preserved = |dynamic: Dynamic<'_>| -> Vec<String> {
        asked(&files, false, dynamic, &[]).expect("links").preserved.into_iter().collect()
    };
    assert_eq!(preserved(Dynamic::PROGRAM), [""; 0]);
    let every = Dynamic { every: true, local: &|name| name == "local", ..Dynamic::PROGRAM };
    assert_eq!(preserved(every), ["addressed", "api", "protected"]);
    let listed = Dynamic { listed: &|name| ["api", "hidden"].contains(&name), ..Dynamic::PROGRAM };
    assert_eq!(preserved(listed), ["api"]);
}

/// A shared library cannot bind to what the program hides; an object can.
#[test]
fn a_hidden_definition_is_preserved_for_an_object_only() {
    let hidden = module("define hidden void @f() {\n  ret void\n}\n");
    assert_eq!(preserved(&[unit(&hidden), File::shared(vec![uses("f")])]), [""; 0]);
    assert_eq!(preserved(&[unit(&hidden), File::object(vec![uses("f")], false)]), ["f"]);
    let object = File::object(vec![Symbol { visibility: Visibility::Hidden, ..uses("g") }], false);
    let every = Dynamic { every: true, ..Dynamic::PROGRAM };
    let found = asked(&[unit(&module(&leaf("g"))), object], false, every, &[]).expect("links");
    assert!(found.preserved.contains("g"));
}

/// `-r` leaves the program to a later link, whose files this one cannot see.
#[test]
fn a_relocatable_output_preserves_every_definition() {
    let module = module(&(leaf("f") + "define hidden void @g() {\n  ret void\n}\n"));
    let found = asked(&[unit(&module)], true, Dynamic::PROGRAM, &[]).expect("links");
    assert_eq!(found.preserved.into_iter().collect::<Vec<_>>(), ["f", "g"]);
}

/// `--wrap f` turns the calls of `f` to `__wrap_f` after the units are
/// compiled: `__wrap_f` was dropped, and `f` inlined into its caller.
#[test]
fn what_wrapping_turns_a_use_to_is_preserved() {
    let main = module(&(caller("start", "f") + &leaf("f") + &leaf("g")));
    let wrapper = module(&(caller("__wrap_f", "__real_f") + "declare void @__real_f()\n"));
    let simple = module(&leaf("__wrap_f"));
    let names = ["f".to_owned(), "absent".to_owned()];
    let found = |files: &[File<'_>]| asked(files, false, Dynamic::PROGRAM, &names).expect("links");
    let texts = |names: &BTreeSet<String>| names.iter().cloned().collect::<Vec<_>>();
    let wrapped = found(&[unit(&main), member(&wrapper)]);
    assert_eq!(wrapped.joined, [true, true]);
    assert_eq!(texts(&wrapped.preserved), ["__wrap_f", "f", "start"]);
    assert_eq!(texts(&wrapped.redefined), ["f"]);
    // Nothing uses the first `f` once the calls go to the wrapper.
    assert_eq!(texts(&found(&[unit(&main), unit(&simple)]).preserved), ["__wrap_f", "start"]);
}

#[test]
fn what_the_source_marks_used_is_preserved() {
    let list = |name: &str, held: &str| {
        format!("@{name} = appending global [1 x ptr] [ptr @{held}], section \"llvm.metadata\"\n")
    };
    let text = [list("llvm.used", "a"), list("llvm.compiler.used", "b"), leaf("a"), leaf("b"), leaf("c")].concat();
    assert_eq!(preserved(&[unit(&module(&text))]), ["a", "b"]);
}

/// A table built by the linker out of the globals of one section, which only
/// `__start_NAME` and `__stop_NAME` reach.
#[test]
fn a_section_reached_by_its_ends_is_preserved() {
    let entry = |name: &str, section: &str| format!("@{name} = global i32 1, section \"{section}\"\n");
    let table = module(&[entry("one", "tests"), entry("two", "others")].concat());
    let reader = module("@__start_tests = external global i32\n");
    assert_eq!(preserved(&[unit(&table), unit(&reader)]), ["one"]);
}

#[test]
fn a_strong_definition_replaces_a_common_and_a_common_a_weak_one() {
    let strong = module("@x = global i32 1\n");
    let weak = module("@x = weak global i32 2\n");
    let common = module("@x = common global i32 0, align 4\n");
    let wide = module("@x = common global [4 x i32] zeroinitializer, align 2\n");
    for (files, taken, size) in [
        ([&weak, &strong], 1, None),
        ([&strong, &weak], 0, None),
        ([&weak, &weak], 0, None),
        ([&common, &strong], 1, None),
        ([&strong, &common], 0, None),
        ([&weak, &common], 1, Some((4, 4))),
        ([&common, &weak], 0, Some((4, 4))),
        ([&common, &wide], 1, Some((16, 4))),
        ([&wide, &common], 0, Some((16, 4))),
    ] {
        let found = linked(&files.map(unit)).expect("links");
        let found = (found.units["x"], found.commons.get("x").copied());
        assert_eq!(found, (taken, size), "{:?}", files.map(llrm_mir::print::module));
    }
}

/// The merge would take one of two strong definitions and say nothing.
#[test]
fn two_strong_definitions_are_refused_where_one_is_a_units() {
    let module = module(&leaf("f"));
    let object = || File::object(vec![defines("f")], false);
    let refusal = Duplicate { name: "f".to_owned(), files: [0, 1] };
    assert_eq!(linked(&[unit(&module), unit(&module)]), Err(refusal.clone()));
    assert_eq!(linked(&[object(), unit(&module)]), Err(refusal));
    assert_eq!(linked(&[object(), object()]).expect("the linker's to refuse").units.len(), 0);
}

/// `deep` is wanted only by `wide`, itself a member, and by a library before
/// both; `idle` by nothing, and `maybe` by a weak use.
#[test]
fn a_member_joins_when_what_it_defines_is_used() {
    let main = module(&(caller("start", "wide") + "declare void @wide()\n@maybe = extern_weak global i32\n"));
    let members = [caller("wide", "deep") + "declare void @deep()\n", leaf("deep"), leaf("idle"), leaf("maybe")]
        .map(|text| module(&text));
    let [wide, deep, idle, maybe] = &members;
    let found = linked(&[member(deep), unit(&main), member(wide), member(idle), member(maybe)]).expect("links");
    assert_eq!(found.joined, [true, true, true, false, false]);
    assert_eq!(
        found.units.into_iter().collect::<Vec<_>>(),
        [("deep".to_owned(), 0), ("start".to_owned(), 1), ("wide".to_owned(), 2)]
    );
}

/// A member that calls a function it also defines takes its own, not one an
/// earlier member offers.
#[test]
fn a_file_that_defines_what_it_uses_brings_in_no_member() {
    let other = module(&leaf("f"));
    let own = File::object(vec![uses("f"), defines("f"), uses("start")], false);
    assert_eq!(linked(&[member(&other), own]).expect("links").joined, [false, true]);
}

/// The code generator makes the call after the units are chosen, so a
/// `memcpy` whose only form is IR must be among them; one that is machine code
/// is the final link's to find.
#[test]
fn a_units_runtime_routine_joins_with_the_first_unit() {
    let (main, copy) = (module(&leaf("start")), module(&leaf("memcpy")));
    let found = linked(&[unit(&main), member(&copy)]).expect("links");
    assert_eq!(found.joined, [true, true]);
    assert!(found.preserved.contains("memcpy"));
    let machine = File::object(vec![defines("memcpy")], true);
    assert_eq!(linked(&[unit(&main), machine]).expect("links").joined, [true, false]);
    let start = File::object(vec![defines("start")], false);
    assert_eq!(linked(&[start, member(&copy)]).expect("links").joined, [true, false]);
}
