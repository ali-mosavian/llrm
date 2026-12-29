use llrm_mir::parse;
use llrm_object::Visibility;
use llrm_object::symbols::State;

use super::symbols;

/// `strong` alone is one no other file may define; `folded` is, by its
/// comdat.
#[test]
fn a_symbols_state_is_its_linkages() {
    let text = "target datalayout = \"e-m:e-i64:64-n32:64\"\n\
        $folded = comdat any\n$alone = comdat nodeduplicate\n\
        @strong = global i32 1\n@weak = weak global i32 1\n@tentative = common global [3 x i32] zeroinitializer, align 16\n\
        @own = internal global i32 1\n@used = external global i32\n@maybe = extern_weak global i32\n\
        @folded = constant i32 1, comdat\n@alone = constant i32 1, comdat\n\
        @second = weak alias i32, ptr @strong\n\
        @llvm.used = appending global [1 x ptr] [ptr @own], section \"llvm.metadata\"\n\
        define available_externally i32 @copy() {\n  ret i32 1\n}\n\
        define linkonce_odr i32 @inline() {\n  ret i32 1\n}\n\
        declare void @called()\n\
        declare void @llvm.trap()\n";
    let module = parse::module(text).expect("parses");
    let mut found: Vec<(String, State)> =
        symbols(&module).expect("sized").into_iter().map(|one| (one.name, one.state)).collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    let (defined, undefined) = (|weak| State::Defined { weak }, |weak| State::Undefined { weak });
    let expected = [
        ("alone", defined(false)),
        ("called", undefined(false)),
        ("copy", undefined(false)),
        ("folded", defined(true)),
        ("inline", defined(true)),
        ("maybe", undefined(true)),
        ("second", defined(true)),
        ("strong", defined(false)),
        ("tentative", State::Common { size: 12, align: 16 }),
        ("used", undefined(false)),
        ("weak", defined(true)),
    ];
    assert_eq!(found, expected.map(|(name, state)| (name.to_owned(), state)));
}

/// The link takes the strictest visibility any file states, so a declaration's
/// counts too.
#[test]
fn a_symbol_keeps_the_visibility_its_unit_states() {
    let text = "@a = hidden global i32 1\n@b = protected alias i32, ptr @a\n\
        declare hidden void @c()\ndefine void @d() {\n  ret void\n}\n";
    let module = parse::module(text).expect("parses");
    let mut found: Vec<_> =
        symbols(&module).expect("sized").into_iter().map(|one| (one.name, one.visibility)).collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    let expected = [
        ("a", Visibility::Hidden),
        ("b", Visibility::Protected),
        ("c", Visibility::Hidden),
        ("d", Visibility::Default),
    ];
    assert_eq!(found, expected.map(|(name, visibility)| (name.to_owned(), visibility)));
}
