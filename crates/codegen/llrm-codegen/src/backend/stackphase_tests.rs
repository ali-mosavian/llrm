use super::{laid_on_dwords, phases};
use crate::abi::llvm::LlvmAbi;
use crate::backend::assemble;
use crate::backend::cpu::ProfileOrName;
use crate::backend::masm;
use crate::backend::shadow::Selector;
use crate::model::ir::{Loc, Space};

/// `k` keeps two dword locals and reads its two arguments above BP; `main`
/// calls it, and `j`, whose frame holds a
/// word more, calls `twice` as `main` does; `lonely` no call reaches.
const PROGRAM: &str = r#"
define internal i32 @k(i16 %m, i16 %n) addrspace(1) noinline {
entry:
  %a = alloca i32, align 2
  %b = alloca i32, align 2
  %wm = sext i16 %m to i32
  %wn = sext i16 %n to i32
  store volatile i32 %wm, ptr %a
  store volatile i32 %wn, ptr %b
  %x = load volatile i32, ptr %a
  %y = load volatile i32, ptr %b
  %s = add i32 %x, %y
  ret i32 %s
}
define internal i32 @twice(i16 %n) addrspace(1) noinline {
entry:
  %a = alloca i32, align 2
  store volatile i32 5, ptr %a
  %x = load volatile i32, ptr %a
  ret i32 %x
}
define internal i32 @j(i16 %n) addrspace(1) noinline {
entry:
  %pad = alloca i16, align 2
  store volatile i16 1, ptr %pad
  %r = call addrspace(1) i32 @twice(i16 %n)
  ret i32 %r
}
define i32 @lonely(i16 %n) addrspace(1) noinline {
entry:
  %a = alloca i32, align 2
  store volatile i32 3, ptr %a
  %x = load volatile i32, ptr %a
  ret i32 %x
}
define i16 @main() addrspace(1) {
entry:
  %r = call addrspace(1) i32 @k(i16 1, i16 2)
  %q = call addrspace(1) i32 @twice(i16 2)
  %p = call addrspace(1) i32 @j(i16 3)
  %t = trunc i32 %r to i16
  ret i16 %t
}
"#;

/// `PROGRAM` at the 386, which prices no misaligned dword: laid as it is today.
fn assembled() -> masm::Module {
    assembled_for("386")
}

fn assembled_for(cpu: &str) -> masm::Module {
    let layout = llrm_x86_m16::layout().datalayout;
    assemble::assembled_by(
        &llrm_mir::parse::module(&format!("target datalayout = \"{layout}\"\n{PROGRAM}")).expect("parses"),
        &LlvmAbi { stack_check: None },
        "T_TEXT",
        ProfileOrName::Name(cpu),
        &crate::backend::target::SHARED_STACK,
        crate::backend::isel::m16(),
        Selector::for_target(&llrm_x86_m16::M16),
        &llrm_x86_m16::M16,
        &[],
        false,
    )
    .expect("assembles")
}

fn named<'a>(
    module: &'a masm::Module,
    name: &str,
) -> &'a masm::Procedure {
    module.procedures.iter().find(|one| one.name.trim_matches('_') == name).unwrap_or_else(|| panic!("no {name}"))
}

fn main_of(module: &masm::Module) -> String {
    named(module, "main").name.clone()
}

/// Every procedure's phase, `main` called at a dword.
fn walked(module: &masm::Module) -> std::collections::BTreeMap<String, i64> {
    phases(&module.procedures, &|_| true, &|_| true, &llrm_x86_m16::M16, &main_of(module), 0)
}

#[test]
fn test_main_and_its_callees_take_the_phases_of_their_calls() {
    let module = assembled();
    let known = walked(&module);
    // `main` is entered by a far call at a dword: 4 bytes of return address,
    // phase 0.
    assert_eq!(known.get(&main_of(&module)), Some(&0), "{known:?}");
    assert!(known.contains_key(&named(&module, "k").name), "{known:?}");
    assert!(known.contains_key(&named(&module, "j").name), "{known:?}");
}

#[test]
fn test_a_procedure_no_call_reaches_has_no_phase() {
    let module = assembled();
    assert!(!walked(&module).contains_key(&named(&module, "lonely").name));
}

#[test]
fn test_a_procedure_its_calls_disagree_on_has_no_phase() {
    let module = assembled();
    let known = walked(&module);
    // `main` and `j` call `twice` from frames of different parity.
    assert!(!known.contains_key(&named(&module, "twice").name), "{known:?}");
}

#[test]
fn test_an_interrupt_handler_has_no_phase_nor_do_its_callees() {
    let mut module = assembled();
    let main = module.procedures.iter().position(|one| one.name.trim_matches('_') == "main").expect("main");
    module.procedures[main].interrupt = Some(masm::Interrupt {
        group: crate::model::ir::Addr::new(crate::model::ir::Space::Group, 0),
        saves: vec![],
        data: vec![],
    });
    assert!(walked(&module).is_empty());
}

/// Dword cells below BP of `procedure` that lie off a dword, BP at `bp`
/// modulo a dword.
fn off_a_dword(
    procedure: &masm::Procedure,
    bp: i64,
) -> usize {
    procedure
        .body
        .iter_insns()
        .filter_map(|one| one.what.as_ref())
        .flat_map(|what| what.dests.iter().chain(&what.sources))
        .filter_map(|place| match place {
            Loc::Mem(cell) if cell.width >= 4 => cell.addr.filter(|addr| addr.space == Space::Frame && addr.disp < 0),
            _ => None,
        })
        .filter(|addr| (bp + addr.disp).rem_euclid(4) != 0)
        .count()
}

/// `k`'s dword cells off a dword before the pass and after it, `k` a
/// procedure with `entry` bytes of runtime header and laid for size or not.
fn k_off(
    entry: i64,
    size: bool,
) -> (usize, usize) {
    let mut module = assembled();
    let at = module.procedures.iter().position(|one| one.name.trim_matches('_') == "k").expect("k");
    module.procedures[at].entry = entry;
    module.procedures[at].size = size;
    let main = main_of(&module);
    // k's entry SP is below its far return address; BP is it less the saved BP.
    let bp = walked(&module)[&module.procedures[at].name] - 2;
    let before = off_a_dword(&module.procedures[at], bp);
    laid_on_dwords(&mut module.procedures, &|_| true, &|_| true, &llrm_x86_m16::M16, &main, 0);
    (before, off_a_dword(&module.procedures[at], bp))
}

/// k reads its arguments above BP, which no slot holds: the move of its
/// slots refused the whole frame, and its 4 dword cells stayed off a dword.
#[test]
fn test_k_is_laid_on_dwords_and_a_runtime_entered_or_size_frame_is_not() {
    assert_eq!(k_off(0, false), (4, 0));
    assert_eq!(k_off(4, false), (4, 4));
    assert_eq!(k_off(0, true), (4, 4));
}

/// The pass runs where the CPU prices a misaligned dword (the 486, the P5)
/// and not where it does not (the 386).
#[test]
fn test_the_cpus_price_decides_whether_frames_are_laid() {
    let off = |cpu: &str| {
        let module = assembled_for(cpu);
        let k = named(&module, "k");
        off_a_dword(k, walked(&module)[&k.name] - 2)
    };
    assert_eq!((off("386"), off("486"), off("P5")), (4, 0, 0));
}
