//! A function taken from an earlier build of the compile gives the bytes of
//! lowering it again: each fact it read of another function is checked.

use crate::abi::qb::HirAbi;
use crate::backend::assemble;
use crate::backend::cpu::ProfileOrName;
use crate::backend::masm;

fn module(text: &str) -> llrm_mir::Module {
    crate::testing::module(&format!("target datalayout = \"@m16-datalayout@\"\n{text}")).expect("parses")
}

fn text(module: &llrm_mir::Module) -> String {
    let abi = HirAbi {
        runtime: crate::hir::model::RuntimeProfile::Freestanding,
        objects: Default::default(),
        preserved: Default::default(),
        stack_check: None,
        hosted: false,
    };
    let built = assemble::assembled(module, &abi, "T_TEXT", ProfileOrName::Name("486"), &crate::backend::target::BASIC)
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
