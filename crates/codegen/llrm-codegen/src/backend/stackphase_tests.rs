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
    assembled_from(PROGRAM, cpu)
}

fn assembled_from(
    program: &str,
    cpu: &str,
) -> masm::Module {
    let layout = llrm_x86_m16::layout().datalayout;
    assemble::assembled_by(
        &llrm_mir::parse::module(&format!("target datalayout = \"{layout}\"\n{program}")).expect("parses"),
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

/// `rec` recurses with a dword and a word local; `odd` and `even` call each
/// other, `even`'s frame a word more; `flat` recurses with no local, `words`
/// with word locals only.
const CYCLES: &str = r#"
define internal i32 @rec(i16 %n) addrspace(1) noinline {
entry:
  %a = alloca i32, align 2
  %p = alloca i16, align 2
  %wn = sext i16 %n to i32
  store volatile i32 %wn, ptr %a
  store volatile i16 1, ptr %p
  %stop = icmp slt i16 %n, 1
  br i1 %stop, label %done, label %more
more:
  %d = load volatile i16, ptr %p
  %m = sub i16 %n, %d
  %r = call addrspace(1) i32 @rec(i16 %m)
  %x = load volatile i32, ptr %a
  %s = sub i32 %x, %r
  ret i32 %s
done:
  ret i32 0
}
define internal i32 @odd(i16 %n) addrspace(1) noinline {
entry:
  %a = alloca i32, align 2
  %wn = sext i16 %n to i32
  store volatile i32 %wn, ptr %a
  %stop = icmp slt i16 %n, 1
  br i1 %stop, label %done, label %more
more:
  %m = sub i16 %n, 1
  %r = call addrspace(1) i32 @even(i16 %m)
  %x = load volatile i32, ptr %a
  %s = sub i32 %x, %r
  ret i32 %s
done:
  ret i32 0
}
define internal i32 @even(i16 %n) addrspace(1) noinline {
entry:
  %a = alloca i32, align 2
  %p = alloca i16, align 2
  %wn = sext i16 %n to i32
  store volatile i32 %wn, ptr %a
  store volatile i16 1, ptr %p
  %stop = icmp slt i16 %n, 1
  br i1 %stop, label %done, label %more
more:
  %d = load volatile i16, ptr %p
  %m = sub i16 %n, %d
  %r = call addrspace(1) i32 @odd(i16 %m)
  %x = load volatile i32, ptr %a
  %s = sub i32 %x, %r
  ret i32 %s
done:
  ret i32 0
}
define internal i16 @flat(i16 %n) addrspace(1) noinline {
entry:
  %stop = icmp slt i16 %n, 1
  br i1 %stop, label %done, label %more
more:
  %m = sub i16 %n, 1
  %r = call addrspace(1) i16 @flat(i16 %m)
  %s = sub i16 %n, %r
  ret i16 %s
done:
  ret i16 0
}
define internal i16 @words(i16 %n) addrspace(1) noinline {
entry:
  %a = alloca i16, align 2
  %p = alloca i16, align 2
  %q = alloca i16, align 2
  store volatile i16 %n, ptr %a
  store volatile i16 1, ptr %p
  store volatile i16 1, ptr %q
  %stop = icmp slt i16 %n, 1
  br i1 %stop, label %done, label %more
more:
  %d = load volatile i16, ptr %p
  %e = load volatile i16, ptr %q
  %m0 = sub i16 %n, %d
  %m = sub i16 %m0, %e
  %r = call addrspace(1) i16 @words(i16 %m)
  %x = load volatile i16, ptr %a
  %s = sub i16 %x, %r
  ret i16 %s
done:
  ret i16 0
}
define internal i32 @mixed(i16 %n) addrspace(1) noinline {
entry:
  %a = alloca i32, align 2
  %wn = sext i16 %n to i32
  store volatile i32 %wn, ptr %a
  %stop = icmp slt i16 %n, 1
  br i1 %stop, label %done, label %more
more:
  %m = sub i16 %n, 1
  %r = call addrspace(1) i32 @mixed(i16 %m)
  %h = call addrspace(1) i16 @hop(i16 %m)
  %wh = sext i16 %h to i32
  %x = load volatile i32, ptr %a
  %s = sub i32 %x, %r
  %t = sub i32 %s, %wh
  ret i32 %t
done:
  ret i32 0
}
define internal i16 @hop(i16 %n) addrspace(1) noinline {
entry:
  %stop = icmp slt i16 %n, 1
  br i1 %stop, label %done, label %more
more:
  %m = sub i16 %n, 1
  %r = call addrspace(1) i32 @mixed(i16 %m)
  %t = trunc i32 %r to i16
  %s = sub i16 %n, %t
  ret i16 %s
done:
  ret i16 0
}
define i16 @main() addrspace(1) {
entry:
  %r = call addrspace(1) i32 @rec(i16 9)
  %o = call addrspace(1) i32 @odd(i16 9)
  %f = call addrspace(1) i16 @flat(i16 9)
  %w = call addrspace(1) i16 @words(i16 9)
  %z = call addrspace(1) i32 @mixed(i16 9)
  %t = trunc i32 %r to i16
  %u = trunc i32 %o to i16
  %v = add i16 %t, %u
  %x = add i16 %v, %f
  %y = add i16 %x, %w
  ret i16 %y
}
"#;

/// Each of `names`' reserve and phase before the pass and after it, at the 386
/// (which lays nothing itself, so the pass runs here alone).
fn cycles_padded(names: &[&str]) -> Vec<(String, (i64, Option<i64>), (i64, Option<i64>))> {
    cycles_padded_after(names, |_| {})
}

fn cycles_padded_after(
    names: &[&str],
    tamper: impl Fn(&mut masm::Module),
) -> Vec<(String, (i64, Option<i64>), (i64, Option<i64>))> {
    let mut module = assembled_from(CYCLES, "386");
    tamper(&mut module);
    let main = main_of(&module);
    let state = |module: &masm::Module| {
        let known = walked(module);
        names
            .iter()
            .map(|name| {
                let one = named(module, name);
                (one.reserve, known.get(&one.name).copied())
            })
            .collect::<Vec<_>>()
    };
    let before = state(&module);
    laid_on_dwords(&mut module.procedures, &|_| true, &|_| true, &llrm_x86_m16::M16, &main, 0);
    let after = state(&module);
    names.iter().zip(before.into_iter().zip(after)).map(|(name, (b, a))| (name.to_string(), b, a)).collect()
}

/// Each level of `rec` entered 2 bytes off its caller's: no phase, its dword
/// laid off a dword at every other level. A slot more of locals: one phase.
#[test]
fn test_a_recursion_is_padded_by_a_slot_to_one_phase() {
    let [(_, before, after)] = &cycles_padded(&["rec"])[..] else { unreachable!() };
    assert_eq!((*before, *after), ((6, None), (8, Some(2))));
}

/// `odd` and `even` step the phase by 0 and 2: one pad, the fewest, makes
/// them agree.
#[test]
fn test_a_mutual_recursion_pads_its_fewest_members() {
    let found: Vec<_> = cycles_padded(&["odd", "even"]).into_iter().map(|(_, _, after)| after).collect();
    assert_eq!(found, [(4, Some(2)), (8, Some(2))]);
}

/// `mixed` calls itself at one phase and through `hop`, which has no `sub sp`,
/// at the other: no pad of `mixed` makes both agree.
#[test]
fn test_a_cycle_no_pad_makes_agree_keeps_its_layout() {
    for (name, before, after) in cycles_padded(&["mixed", "hop"]) {
        assert_eq!(before, after, "{name}");
        assert_eq!(after.1, None, "{name}");
    }
}

/// `flat` has no `sub sp` to pad; `words` has no slot a dword would serve.
#[test]
fn test_a_recursion_with_nothing_to_pad_or_gain_keeps_its_layout() {
    for (name, before, after) in cycles_padded(&["flat", "words"]) {
        assert_eq!(before, after, "{name}");
    }
}

/// `rec`'s word slot read as a dword, as `les` reads a far pointer over two
/// word slots: its slots may not move, so a pad would buy nothing and is not
/// kept.
#[test]
fn test_a_recursion_whose_slots_may_not_move_is_not_padded() {
    let found = cycles_padded_after(&["rec"], |module| {
        let at = module.procedures.iter().position(|one| one.name.trim_matches('_') == "rec").expect("rec");
        let body = &module.procedures[at].body;
        let blocks = body
            .blocks
            .iter()
            .map(|block| {
                let mut block = block.clone().into_inner();
                let insns: Vec<_> = block
                    .insns
                    .iter()
                    .cloned()
                    .map(|mut one| {
                        if let Some(what) = std::sync::Arc::make_mut(&mut one).what.as_mut() {
                            for place in what.dests.iter_mut().chain(what.sources.iter_mut()) {
                                if let Loc::Mem(cell) = place
                                    && cell.width == 2
                                    && cell.addr.is_some_and(|addr| addr.space == Space::Frame && addr.disp < 0)
                                {
                                    cell.width = 4;
                                }
                            }
                        }
                        one
                    })
                    .collect();
                block.insns = insns.into();
                block
            })
            .collect();
        module.procedures[at].body = body.with_blocks(blocks);
    });
    let [(_, before, after)] = &found[..] else { unreachable!() };
    assert_eq!(before.0, after.0, "{found:?}");
}

/// `v` moves SP by its argument, keeps a dword local and holds two values over
/// a call in registers it saves.
const MOVES_STACK: &str = r#"
declare void @use(ptr, i16, i16) addrspace(1)
define internal i16 @v(i16 %n, i16 %m) addrspace(1) noinline {
entry:
  %pad = alloca i16, align 2
  %a = alloca i32, align 2
  %w = sext i16 %m to i32
  store volatile i16 1, ptr %pad
  store volatile i32 %w, ptr %a
  %array = alloca i8, i16 %n
  call addrspace(1) void @use(ptr %array, i16 %n, i16 %m)
  %x = load volatile i32, ptr %a
  %t = trunc i32 %x to i16
  %s = add i16 %t, %n
  %r = mul i16 %s, %m
  ret i16 %r
}
define i16 @main() addrspace(1) {
entry:
  %r = call addrspace(1) i16 @v(i16 5, i16 2)
  ret i16 %r
}
"#;

/// The exits were instructions when the frame grew, and set SP where the saved
/// registers had been: the pops gave the caller its locals as SI and DI
/// (vla_beside_frame -O2 never left the caller's loop).
#[test]
fn test_a_frame_that_grows_still_pops_its_saved_registers() {
    let (plain, laid) = (assembled_from(MOVES_STACK, "386"), assembled_from(MOVES_STACK, "486"));
    let (plain, laid) = (named(&plain, "v"), named(&laid, "v"));
    assert!(laid.reserve > plain.reserve, "premise: {} is laid on dwords", laid.reserve);
    for one in [plain, laid] {
        let insns = one.body.insns();
        let what: Vec<_> = insns.iter().filter_map(|insn| insn.what.as_ref()).collect();
        let pops = what.iter().filter(|what| what.op == crate::model::ir::Operation::Pop).count() as i64;
        let set = what.iter().rev().find(|what| what.name.as_deref() == Some("lea")).expect("SP set from BP");
        let Loc::Mem(from) = &set.sources[0] else { panic!("{set:?}") };
        assert!(pops > 0, "premise: a register is saved");
        assert_eq!(-from.offset, one.reserve + 2 * pops, "{set:?}");
    }
}
