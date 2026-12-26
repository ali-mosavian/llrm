//! A function taken from an earlier build of the compile gives the bytes of
//! lowering it again: each fact it read of another function is checked.

use crate::abi::qb::HirAbi;
use crate::abi::runtime::Reg;
use crate::backend::assemble;
use crate::backend::cpu::{self, Profile, ProfileOrName};
use crate::backend::framed;
use crate::backend::masm;
use crate::backend::reads::{self, Read};
use crate::greedy::greedy::with_free_csr;

fn module(text: &str) -> llrm_mir::Module {
    crate::testing::module(&format!("target datalayout = \"@m16-datalayout@\"\n{text}")).expect("parses")
}

pub(super) fn text(module: &llrm_mir::Module) -> String {
    let abi = HirAbi {
        runtime: crate::hir::model::RuntimeProfile::Freestanding,
        objects: Default::default(),
        preserved: [Reg::Si, Reg::Di].into(),
        stack_check: None,
        hosted: false,
    };
    // The trials are of a size build, and so are their switches.
    let size = Profile { size: true, ..cpu::profile("486").unwrap().clone() };
    let built =
        assemble::assembled(module, &abi, "T_TEXT", ProfileOrName::Profile(&size), &crate::backend::target::BASIC)
            .expect("assembles");
    masm::text(&built).expect("prints")
}

/// `second` built after `first` in one compile, and built alone.
fn after_and_alone(
    first: &str,
    second: &str,
) -> (String, String) {
    let after = assemble::memoized(|| {
        text(&module(first));
        text(&module(second))
    });
    (after, text(&module(second)))
}

const CALLER: &str = "define i16 @f(i16 %x) {
b0:
  %y = add i16 %x, 7
  %r = call i16 @g(i16 %x)
  %s = add i16 %r, %y
  ret i16 %s
}
";

/// A trial that changes `g` alone leaves `f`'s text and `g`'s header as they
/// were. Taken without its read of what `g` writes, `f` kept `%y` in a
/// register the new `g` writes.
#[test]
fn a_caller_is_lowered_again_where_its_callees_written_registers_changed() {
    let leaf = "define internal i16 @g(i16 %a) {\nb0:\n  ret i16 %a\n}\n";
    let writes = "define internal i16 @g(i16 %a) {\nb0:\n  %m = mul i16 %a, %a\n  %d = udiv i16 %m, 3\n  %o = or i16 %d, %m\n  ret i16 %o\n}\n";
    let (after, alone) = after_and_alone(&format!("{leaf}{CALLER}"), &format!("{writes}{CALLER}"));
    assert_eq!(after, alone);
}

/// The pool's cells are numbered in the order asked for: taken where the
/// earlier functions asked for more cells, `h` named a cell it did not make.
#[test]
fn a_function_is_lowered_again_where_the_pool_it_found_changed() {
    let user = "define double @h(double %v) {\nb0:\n  %r = fmul double %v, 2.5e0\n  ret double %r\n}\n";
    let first = "define double @e(double %v) {\nb0:\n  %r = fadd double %v, 1.25e0\n  ret double %r\n}\n";
    let second = "define double @e(double %v) {\nb0:\n  %r = fadd double %v, 3.75e0\n  %q = fadd double %r, 6.5e0\n  ret double %q\n}\n";
    let (after, alone) = after_and_alone(&format!("{first}{user}"), &format!("{second}{user}"));
    assert_eq!(after, alone);
}

/// Taken where an earlier function now holds the constant `h` added, `h`
/// added it a second time under the next id.
#[test]
fn a_function_is_lowered_again_where_a_cell_it_added_is_there_already() {
    let user = "define double @h(double %v) {\nb0:\n  %r = fmul double %v, 2.5e0\n  ret double %r\n}\n";
    let first = "define double @e(double %v) {\nb0:\n  %r = fadd double %v, 1.25e0\n  ret double %r\n}\n";
    let second = "define double @e(double %v) {\nb0:\n  %r = fadd double %v, 2.5e0\n  ret double %r\n}\n";
    let (after, alone) = after_and_alone(&format!("{first}{user}"), &format!("{second}{user}"));
    assert_eq!(after, alone);
}

/// How many functions the second of `first` and `second` lowers, built one
/// after the other in a compile, `second` under `with`.
fn lowered_again(
    first: &str,
    second: &str,
    with: impl FnOnce(&dyn Fn() -> String) -> String,
) -> usize {
    let (after, count) = assemble::memoized(|| {
        text(&module(first));
        let before = assemble::machinings();
        let after = with(&|| text(&module(second)));
        (after, assemble::machinings() - before)
    });
    assert_eq!(after, text(&module(second)), "built after another, it came out other than alone");
    count
}

const LEAVES: &str = "define i16 @p(i16 %x) {\nb0:\n  %r = add i16 %x, 7\n  ret i16 %r\n}\n\
    define i16 @q(i16 %x) {\nb0:\n  %r = load i16, ptr @cell\n  ret i16 %r\n}\n";

/// A trial that kept a call added its declaration to the module, and one that
/// kept a switch dropped its table: every function was lowered again for the
/// text of globals it does not name (99 of 435 lowerings of a QB module, and
/// 123 for the order of all their names).
#[test]
fn a_global_no_function_names_lowers_none_again() {
    let cell = "@cell = global i16 0\n";
    let more = "@cell = global i16 0\n@more = internal constant [2 x i16] [i16 1, i16 2]\n";
    let declared = "declare void @other(i16) nounwind\n";
    assert_eq!(lowered_again(&format!("{cell}{LEAVES}"), &format!("{more}{declared}{LEAVES}"), |build| build()), 0);
}

/// The code names data by the global's id: `@q` alone reads `@cell`'s.
#[test]
fn a_global_whose_id_moved_lowers_the_functions_that_name_it() {
    let cell = "@cell = global i16 0\n";
    let moved = "@before = global i16 3\n@cell = global i16 0\n";
    let count = lowered_again(&format!("{cell}{LEAVES}"), &format!("{moved}{LEAVES}"), |build| build());
    assert!(count > 0 && count < lowered_again("", &format!("{moved}{LEAVES}"), |build| build()), "{count}");
}

/// How many functions are selected for a build of `second` after `first`.
fn selected_again(
    first: &str,
    second: &str,
) -> usize {
    use llrm_mir::counts::{Event, get};
    let (after, count) = assemble::memoized(|| {
        text(&module(first));
        let before = get(Event::Selections);
        (text(&module(second)), get(Event::Selections) - before)
    });
    assert_eq!(after, text(&module(second)), "built after another, it came out other than alone");
    count as usize
}

/// A trial that added or dropped a function moved the ids of those after it,
/// and each caller of one was selected again: 413 of the 744 lookups that
/// found nothing in an x86-32 -Os compile of one C module.
#[test]
fn a_callee_whose_id_moved_does_not_select_its_caller_again() {
    let source = format!("declare i16 @g(i16)\n{CALLER}");
    assert_eq!(selected_again(&source, &format!("declare void @other(i16)\n{source}")), 0);
}

/// A trial that marked a loop of one function added a node to the module's
/// metadata, and every function was selected again: 84 of the 172 selections
/// of an x86-32 -Os compile of one C module.
#[test]
fn a_node_another_function_names_selects_none_again() {
    let cell = "@cell = global i16 0\n";
    let marked = LEAVES.replace("ptr @cell\n", "ptr @cell, !note !0\n") + "!0 = !{!\"marked\"}\n";
    assert_eq!(selected_again(&format!("{cell}{LEAVES}"), &format!("{cell}{marked}")), 1, "@q alone");
}

/// What `@q` loads is told by the node its load names, not by its text.
#[test]
fn a_function_is_selected_again_where_a_node_it_names_changed() {
    let ranged = |high: u32| {
        let leaves =
            LEAVES.replace("ptr @cell\n  ret i16 %r", "ptr @cell, !range !0\n  %s = and i16 %r, 255\n  ret i16 %s");
        format!("@cell = global i16 0\n{leaves}!0 = !{{i16 0, i16 {high}}}\n")
    };
    assert_eq!(selected_again(&ranged(1000), &ranged(256)), 1, "@q alone");
}

/// The address of a function is named by its id.
#[test]
fn an_address_whose_id_moved_selects_the_function_that_takes_it_again() {
    let source = "declare i16 @g(i16)\ndefine ptr @f() {\nb0:\n  ret ptr @g\n}\n";
    assert_eq!(selected_again(source, &format!("declare void @other(i16)\n{source}")), 1);
}

/// CSR-OS-TRIAL's build lowered every function of the module again: a leaf that
/// uses no callee-saved register is the same with their first use free.
#[test]
fn a_function_with_no_callee_saved_register_is_not_lowered_for_their_price() {
    let source = format!("@cell = global i16 0\n{LEAVES}");
    assert_eq!(lowered_again(&source, &source, |build| with_free_csr(build)), 0);
}

/// CSR-OS-TRIAL's build lowered every function that uses a callee-saved
/// register again, though one that takes it at its price is the same.
#[test]
fn a_function_that_takes_its_callee_saved_register_at_its_price_is_not_lowered_for_a_free_one() {
    let source = "declare i16 @g(i16)\n\
        define i16 @f(i16 %x) {\n\
        b0:\n  \
          %a = call i16 @g(i16 %x)\n  \
          %b = call i16 @g(i16 %a)\n  \
          %c = call i16 @g(i16 %a)\n  \
          %d = call i16 @g(i16 %a)\n  \
          %r = add i16 %d, %a\n  \
          ret i16 %r\n\
        }\n";
    let (_, read) = reads::logged(0, || with_free_csr(|| text(&module(source))));
    assert!(read.contains(&Read::CsrFree(true)), "@f takes no callee-saved register: {read:?}");
    assert_eq!(lowered_again(source, source, |build| with_free_csr(build)), 0);
}

/// A trial that changed a function's IR and not what was selected for it put it
/// through the machine phases again: a third of what they did, by instructions,
/// in an x86-32 -Os compile of 126 C modules.
#[test]
fn a_function_selected_as_before_is_not_put_through_the_machine_phases_again() {
    let wraps = LEAVES.replace("add i16", "add nsw i16");
    let cell = "@cell = global i16 0\n";
    assert_eq!(lowered_again(&format!("{cell}{LEAVES}"), &format!("{cell}{wraps}"), |build| build()), 0);
}

/// Each assembly of a trial laid the frame of every function again, though it
/// took the function itself from an earlier build: 457 frames for the 35
/// functions of a QB module, a twentieth of its -Os compile.
#[test]
fn a_function_taken_from_an_earlier_build_is_not_given_its_frame_again() {
    let cell = "@cell = global i16 0\n";
    let changed = LEAVES.replace("add i16 %x, 7", "add i16 %x, 9");
    let laid = assemble::memoized(|| {
        let laid = |source: &str| {
            let before = framed::laid();
            text(&module(&format!("{cell}{source}")));
            framed::laid() - before
        };
        [laid(LEAVES), laid(LEAVES), laid(&changed)]
    });
    assert_eq!(laid, [2, 0, 1]);
}
