//! x86-64 (m64): quadword arithmetic, the SysV call sequence, loops over
//! arrays.

use llrm_target::Target;

use super::dag_function::selected;

/// An m64 sum of two `i64` arguments stopped at emit with
/// `Unmapped("ADD64rr")`: the m64 target had no 64-bit forms.
#[test]
fn an_m64_function_is_selected_through_the_dag() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i64 @f(i64 %a, i64 %b) {
entry:
  %s = add i64 %a, %b
  ret i64 %s
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let add = insns.iter().filter_map(|i| i.what.as_ref()).find(|w| w.name.as_deref() == Some("add")).expect("an add");
    // The sum is a quadword: a 4-byte `add` would drop the high half.
    assert!(add.dests.iter().all(|d| matches!(d, crate::model::ir::Loc::Held(h) if h.width == 8)), "{add:?}");
}

/// `s * 7 + b` on a quadword was `lea [s*8+0]; sub; add` (three, and a lea with
/// a four-byte displacement): `combineAdd`'s hidden LEA was translated for
/// `i32` only, the pin has it for `i32` and `i64`. It is `lea [b+s*8]; sub s`
/// (switch_table_holes m64 -O2, +39 B).
#[test]
fn an_m64_shifted_difference_plus_a_value_is_a_lea_and_a_sub() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
define i64 @f(i64 %s, i64 %b) {
  %m = mul i64 %s, 7
  %t = add i64 %m, %b
  ret i64 %t
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let names: Vec<String> =
        done.body.insns().iter().filter_map(|i| i.what.as_ref()?.name.as_deref().map(str::to_owned)).collect();
    assert!(!names.iter().any(|n| n == "add"), "the add is folded into the lea: {names:?}");
    assert!(names.iter().any(|n| n == "lea") && names.iter().any(|n| n == "sub"), "{names:?}");
}

/// A seven-argument call at m64 came out with 4-byte values and the 32-bit
/// `ESP` (`mov r, ESP`), and was refused. It now passes six arguments in the
/// registers `calling.toml` lists and the seventh on the stack at `RSP`.
#[test]
fn an_m64_call_passes_the_sysv_registers_and_one_stack_slot() {
    use llrm_lir::registers::RegId;
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare i64 @g(i64, i64, i64, i64, i64, i64, i64)
define i64 @f(i64 %a, i64 %b, i64 %c, i64 %d, i64 %e, i64 %f, i64 %h) {
entry:
  %s = call i64 @g(i64 %b, i64 %a, i64 %c, i64 %d, i64 %e, i64 %f, i64 %h)
  ret i64 %s
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let call =
        insns.iter().find(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some("call"))).expect("a call");
    let registers: Vec<_> = call.requires.iter().map(|(held, reg)| (held.width, *reg)).collect();
    let expected = [RegId::RDI, RegId::RSI, RegId::RDX, RegId::RCX, RegId::R8, RegId::R9].map(|r| (8, r));
    assert_eq!(registers, expected);
    // The area is the one stack argument: the padding that aligns the call is
    // the frame's (`call_phase`), checked at the call by
    // `x86_64_sysv_aligned_calls`.
    let setup = insns
        .iter()
        .filter_map(|i| i.what.as_ref())
        .find(|w| w.name.as_deref() == Some("call_frame_setup"))
        .expect("the area reserved");
    assert!(matches!(setup.sources[0], crate::model::ir::Loc::Imm(ref i) if i.value == 8), "{setup:?}");
    let store = insns
        .iter()
        .filter_map(|i| i.what.as_ref())
        .find(|w| {
            matches!(
                w.dests.first(),
                Some(crate::model::ir::Loc::Mem(m)) if m.through == RegId::RSP
            )
        })
        .expect("the seventh argument stored at RSP");
    assert!(matches!(store.sources[0], crate::model::ir::Loc::Held(h) if h.width == 8), "{store:?}");
}

/// A quadword sum over an array at m64 stopped at emit with
/// `Unmapped("SUBREG_TO_REG")` (the zero constant `SUBREG_TO_REG 0, MOV32r0`);
/// it now selects a loop whose body adds a scaled quadword from memory.
#[test]
fn an_m64_loop_over_an_array_is_selected() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i64 @f(ptr %p, i64 %n) {
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %j, %loop ]
  %s = phi i64 [ 0, %entry ], [ %t, %loop ]
  %q = getelementptr i64, ptr %p, i64 %i
  %v = load i64, ptr %q
  %t = add i64 %s, %v
  %j = add i64 %i, 1
  %c = icmp slt i64 %j, %n
  br i1 %c, label %loop, label %done
done:
  ret i64 %t
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let names: Vec<_> = insns.iter().filter_map(|i| i.what.as_ref().and_then(|w| w.name.as_deref())).collect();
    assert!(names.contains(&"jl"), "{names:?}");
    let add = insns.iter().filter_map(|i| i.what.as_ref()).find(|w| w.name.as_deref() == Some("add")).expect("an add");
    assert!(
        add.sources.iter().any(|s| matches!(s, crate::model::ir::Loc::Mem(m) if m.width == 8 && m.scale == 8)),
        "{add:?}"
    );
}

/// An `i64` select at m64 stopped at emit with `Unmapped("CMOV64rr")`; it is
/// now a compare and a `cmovb` of the two registers.
#[test]
fn an_m64_select_is_a_cmov() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i64 @f(i64 %a, i64 %b) {
entry:
  %c = icmp ult i64 %a, %b
  %r = select i1 %c, i64 %a, i64 %b
  ret i64 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    // The compare is a `sub` until the pin's PeepholeOptimizer makes the `cmp`.
    let body = crate::backend::peepholeopt::compared(&done.body);
    let insns = body.insns();
    let names: Vec<_> = insns.iter().filter_map(|i| i.what.as_ref().and_then(|w| w.name.as_deref())).collect();
    assert_eq!(names, ["", "cmp", "cmovb", ""]);
}

fn m64_names(text: &str) -> Vec<String> {
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
    done.body
        .insns()
        .iter()
        .filter_map(|i| i.what.as_ref().and_then(|w| w.name.as_deref().map(str::to_owned)))
        .collect()
}

/// A quadword divide and remainder at m64 stopped at `CannotSelect("UDivRem")`:
/// only `i16` and `i32` had a divide sequence. It is now `div`, and `cqo` then
/// `idiv`.
#[test]
fn an_m64_divide_uses_rax_rdx() {
    let names = m64_names(
        "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i64 @f(i64 %x, i64 %y) {
entry:
  %d = udiv i64 %x, %y
  %e = srem i64 %x, %y
  %f = add i64 %d, %e
  ret i64 %f
}
",
    );
    for want in ["div", "cqo", "idiv"] {
        assert!(names.iter().any(|n| n == want), "{want} in {names:?}");
    }
}

/// Three unsigned divides read one zero for their high half (`v12 := mov v11`
/// shared), so the zero lived across all three `EDX` clobbers and greedy gave
/// it a callee-saved register: recmany m64 -Os, `push rbp` + `xor ebp, ebp` +
/// 3 `mov edx, ebp`, 10 B where the pin's `$rdx = COPY %22` x3, each made again
/// as `xor edx, edx`, is 6 B. Each divide reads a zero of its own.
#[test]
fn each_m64_divide_reads_its_own_zero_high_half() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i64 @f(i64 %a, i64 %b, i64 %c, i64 %x, i64 %y, i64 %z) {
entry:
  %p = udiv i64 %a, %x
  %q = udiv i64 %b, %y
  %r = udiv i64 %c, %z
  %s = add i64 %p, %q
  %t = add i64 %s, %r
  ret i64 %t
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let highs: Vec<_> = done
        .body
        .insns()
        .iter()
        .filter_map(|i| i.what.as_ref().filter(|w| w.name.as_deref() == Some("div")))
        .map(|w| w.sources[0].clone())
        .collect();
    assert_eq!(highs.len(), 3, "the premise: three divides: {highs:?}");
    for (at, high) in highs.iter().enumerate() {
        assert!(!highs[..at].contains(high), "divide {at} reads a zero an earlier one read: {highs:?}");
    }
}

/// A signed divide by a constant at m64 stopped at `CannotSelect("SMulLoHi")`
/// (the multiply by the magic number): `MUL64r`/`IMUL64r` had no case.
#[test]
fn an_m64_divide_by_a_constant_multiplies_by_the_magic_number() {
    let names = m64_names(
        "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i64 @f(i64 %x) {
entry:
  %d = sdiv i64 %x, 7
  ret i64 %d
}
",
    );
    assert!(names.iter().any(|n| n == "imul"), "{names:?}");
    assert!(!names.iter().any(|n| n == "idiv"), "{names:?}");
}

/// A zero-extending load at m64 stopped with "a non-constant address part":
/// `SUBREG_TO_REG` keeps the folded load's chain after its index operand.
#[test]
fn an_m64_zero_extending_load_is_selected() {
    let names = m64_names(
        "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i64 @f(ptr %p) {
  %w = load i32, ptr %p
  %s = zext i32 %w to i64
  ret i64 %s
}
",
    );
    assert_eq!(names, ["", "mov", "mov", ""]);
}

/// `p + i + 12` at m64 stopped at `Unmapped("LEA64r")`; it is one `lea` over
/// quadword registers.
#[test]
fn an_m64_address_sum_is_one_lea() {
    let module = llrm_mir::parse::module(
        "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define ptr @f(ptr %p, i64 %i) {
  %q = getelementptr i8, ptr %p, i64 %i
  %r = getelementptr i32, ptr %q, i64 3
  ret ptr %r
}
",
    )
    .expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let lea = insns.iter().filter_map(|i| i.what.as_ref()).find(|w| w.name.as_deref() == Some("lea")).expect("a lea");
    let Some(crate::model::ir::Loc::Held(result)) = lea.dests.first() else { panic!("{lea:?}") };
    assert_eq!(result.width, 8, "{lea:?}");
}

/// `a[i]` at m64 came out `movsx r, a[rax*4]`, an absolute symbol beside an
/// index: no `%rip`-relative form, and in a PIE the program crashed (array,
/// matrix, sieve of `tests/llc`). The symbol is now loaded by itself and the
/// index added to that register.
#[test]
fn a_global_array_element_is_addressed_through_a_register() {
    let module = llrm_mir::parse::module(
        "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
@a = global [64 x i32] zeroinitializer
define i64 @f(i64 %i) {
  %p = getelementptr i32, ptr @a, i64 %i
  %v = load i32, ptr %p
  %s = sext i32 %v to i64
  ret i64 %s
}
",
    )
    .expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let load =
        insns.iter().filter_map(|i| i.what.as_ref()).find(|w| w.name.as_deref() == Some("movsx")).expect("the load");
    let Some(crate::model::ir::Loc::Mem(cell)) = load.sources.first() else { panic!("{load:?}") };
    assert!(cell.base.is_some() && cell.index.is_some(), "{cell:?}");
    assert!(cell.addr.is_none_or(|addr| addr.disp == 0 && addr.base == llrm_lir::registers::RegId::None.iced()));
}

/// A select between a loaded value and a register is `CMOV64rm` at x86-64;
/// the emitter had only the register form ("a conditional move of a
/// non-register") and refused the function.
#[test]
fn an_m64_select_of_a_loaded_value_is_a_conditional_move_from_memory() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i64 @f(ptr %p, i64 %a, i64 %b) {
entry:
  %v = load i64, ptr %p
  %c = icmp slt i64 %a, %b
  %r = select i1 %c, i64 %v, i64 %a
  ret i64 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|e| panic!("{}", e.0));
    let insns = done.body.insns();
    let select = insns
        .iter()
        .filter_map(|i| i.what.as_ref())
        .find(|w| w.op == crate::model::ir::Operation::Select)
        .expect("a conditional move");
    let [crate::model::ir::Loc::Held(_), crate::model::ir::Loc::Mem(cell)] = select.sources.as_slice() else {
        panic!("{select:?}")
    };
    assert_eq!(cell.width, 8, "a quadword is read: {select:?}");
    assert!(select.name.as_deref().is_some_and(|name| name.starts_with("cmov")), "{select:?}");
}

/// A call through a pointer at m64 selected `CALL64r`, which the emitter did
/// not know: the call was a direct one with no callee and the assembler
/// stopped (`fnptr` of `tests/llc`). It is an indirect call.
#[test]
fn a_call_through_a_pointer_is_an_indirect_call() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i32 @f(ptr %p, i32 %a) {
  %r = call i32 %p(i32 %a)
  ret i32 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
    let calls: Vec<bool> = done
        .body
        .insns()
        .iter()
        .filter_map(|i| i.what.as_ref())
        .filter(|w| w.op == crate::model::ir::Operation::Call)
        .map(|w| w.indirect)
        .collect();
    assert_eq!(calls, [true]);
}

/// The address of a local array at m64 was a `mov r, offset <frame slot>` (the
/// symbol-address form): the object writer stopped with `KeyError: (FRAME,
/// 0)` (strings, qsortc of `tests/llc`). A frame address is an `lea` off the
/// frame register.
#[test]
fn the_address_of_a_local_is_an_lea() {
    let names = m64_names(
        "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare void @sink(ptr)
define void @f() {
  %a = alloca [16 x i8]
  call void @sink(ptr %a)
  ret void
}
",
    );
    assert!(names.iter().any(|n| n == "lea"), "{names:?}");
}

/// A struct result's address (`sret`) takes RDI; the next argument was placed
/// in RDI too, so two live-in copies of one register overlapped and the greedy
/// allocator "could not place every range". It takes RSI.
#[test]
fn an_argument_after_an_sret_pointer_is_in_rsi() {
    use llrm_lir::registers::RegId;
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define void @f(ptr noalias sret({i64, i64, i64}) %p, i64 %x) {
entry:
  store i64 %x, ptr %p, align 8
  ret void
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let read: Vec<RegId> =
        done.body.insns().iter().flat_map(|i| i.delivers.iter().chain(&i.requires)).map(|(_, reg)| *reg).collect();
    assert!(read.contains(&RegId::RDI) && read.contains(&RegId::RSI), "{read:?}");
}

/// A `{i64, i64}` returned and received at m64 was refused ("aggregate or
/// vector value"): each member travels in its own return register, RAX then
/// RDX.
#[test]
fn a_pair_of_quadwords_is_returned_and_received_in_rax_and_rdx() {
    use llrm_lir::registers::RegId;
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare {i64, i64} @g(i64)
define {i64, i64} @mk(i64 %a, i64 %b) {
entry:
  %x = insertvalue {i64, i64} undef, i64 %a, 0
  %y = insertvalue {i64, i64} %x, i64 %b, 1
  ret {i64, i64} %y
}
define i64 @use(i64 %a) {
entry:
  %r = call {i64, i64} @g(i64 %a)
  %lo = extractvalue {i64, i64} %r, 0
  %hi = extractvalue {i64, i64} %r, 1
  %s = add i64 %lo, %hi
  ret i64 %s
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let registers = |name: &str| -> Vec<RegId> {
        let done = selected(&module, name, &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        done.body.insns().iter().flat_map(|i| i.delivers.iter().chain(&i.requires)).map(|(_, reg)| *reg).collect()
    };
    let returned = registers("mk");
    assert!(returned.contains(&RegId::RAX) && returned.contains(&RegId::RDX), "{returned:?}");
    let received = registers("use");
    assert!(received.contains(&RegId::RAX) && received.contains(&RegId::RDX), "{received:?}");
}

/// `va_start` at m64 was refused ("the SysV register save area is not
/// translated"; `varargs` of `tests/llc`). A variadic function stores the five
/// argument registers its one named parameter left in the register save area,
/// then the `va_list`: eight stores, `gp_offset` and `fp_offset` as one qword
/// (`mergeStoresAfterLegalization`, #7153; the pin's `movabsq`).
#[test]
fn a_variadic_function_saves_the_argument_registers_and_fills_the_list() {
    use crate::model::ir::{Loc, Operation};
    let module = llrm_mir::parse::module(
        "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare void @llvm.va_start.p0(ptr)
declare void @llvm.va_end.p0(ptr)
define i32 @f(i32 %n, ...) {
  %ap = alloca [24 x i8], align 8
  call void @llvm.va_start.p0(ptr %ap)
  call void @llvm.va_end.p0(ptr %ap)
  ret i32 %n
}
",
    )
    .expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
    let stores = done
        .body
        .insns()
        .iter()
        .filter_map(|i| i.what.as_ref())
        .filter(|w| w.op == Operation::Move && matches!(w.dests.first(), Some(Loc::Mem(cell)) if cell.width != 16))
        .count();
    assert_eq!(stores, 8);
}

/// `ret {i32, i64}` returned `eax = x`, `edx = x >> 16`: the one-integer path
/// halved the first field into the two return registers. The fields go to
/// `rax` and `rdx` each at its own width.
#[test]
fn an_m64_mixed_width_aggregate_return_fills_eax_and_rdx() {
    use llrm_lir::registers::RegId;
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define { i32, i64 } @f(i32 %x, i64 %y) {
entry:
  %a = insertvalue { i32, i64 } undef, i32 %x, 0
  %b = insertvalue { i32, i64 } %a, i64 %y, 1
  ret { i32, i64 } %b
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let ret = done
        .body
        .insns()
        .iter()
        .find(|i| i.what.as_ref().is_some_and(|w| w.op == crate::model::ir::Operation::Return))
        .expect("a ret")
        .clone();
    let returned: Vec<_> = ret.requires.iter().map(|(held, reg)| (held.width, *reg)).collect();
    assert_eq!(returned, [(4, RegId::EAX), (8, RegId::RDX)]);
}

/// A variadic function at m64 saves the vector argument registers in the
/// other half of the register save area when `al` says a caller used any
/// (`VASTART_SAVE_XMM_REGS`): `test al, al; je`, then eight `movaps` of
/// xmm0-7 at offsets 48..176. They were left unwritten, so a `double` read
/// back by `va_arg` was whatever the area held. The function reads the list
/// (`builder::vaarg`): an unread list gets no save.
#[test]
fn a_variadic_function_saves_xmm0_to_xmm7_when_al_is_not_zero() {
    use crate::model::ir::{Loc, Operation};
    let module = llrm_mir::parse::module(
        "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare void @llvm.va_start.p0(ptr)
define i32 @f(i32 %n, ...) {
  %ap = alloca [24 x i8], align 8
  call void @llvm.va_start.p0(ptr %ap)
  %fpo = getelementptr i8, ptr %ap, i64 4
  %fpv = load i32, ptr %fpo
  ret i32 %fpv
}
",
    )
    .expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
    let insns = done.body.insns();
    let semantics: Vec<_> = insns.iter().filter_map(|i| i.what.as_ref()).collect();
    let saves: Vec<i64> = semantics
        .iter()
        .filter(|w| w.name.as_deref() == Some("movaps"))
        .filter_map(|w| match (&w.dests[..], &w.sources[..]) {
            ([Loc::Mem(cell)], [Loc::Reg(register)]) if register.register.is_xmm() => cell.addr.map(|a| a.disp),
            _ => None,
        })
        .collect();
    assert_eq!(saves.len(), 8, "{semantics:?}");
    assert!(saves.windows(2).all(|pair| pair[1] - pair[0] == 16), "{saves:?}");
    let test = semantics.iter().position(|w| w.name.as_deref() == Some("test")).expect("a test of al");
    let jump = semantics.iter().position(|w| w.op == Operation::Branch).expect("a branch");
    assert!(test < jump);
}

/// A frame object's address plus a variable index and a displacement past the
/// object was made in a 4-byte register and used as the base of a quadword
/// address: the encoder refused the 32-bit base beside a 64-bit index.
#[test]
fn a_frame_address_past_its_object_is_a_quadword_base() {
    use crate::model::ir::Loc;
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare void @use(ptr)
define void @f(i64 %n) {
entry:
  %buf = alloca [20 x i8], align 16
  %m = sub i64 %n, 1
  %p = getelementptr inbounds [20 x i8], ptr %buf, i64 0, i64 %m
  call void @use(ptr %p)
  ret void
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let leas: Vec<_> =
        insns.iter().filter_map(|i| i.what.as_ref()).filter(|w| w.name.as_deref() == Some("lea")).collect();
    assert!(!leas.is_empty());
    for lea in &leas {
        assert!(matches!(&lea.dests[0], Loc::Held(h) if h.width == 8), "{lea:?}");
        // A displacement of -1 is -1, not 4294967295.
        assert!(!matches!(&lea.sources[..], [Loc::Mem(cell)] if cell.offset > i64::from(i32::MAX)), "{lea:?}");
    }
}

/// A dense switch at m64 is a jump table of offsets, read through a register
/// as the pin's PIC code does (`movslq (table,idx,4)`, `add table`, `jmp *`).
/// It was compares (the target priced no table: `WrapperRIP` of a table
/// address was `CannotSelect Target(954)`), and a 256-case state machine cost
/// the allocator 400 M instructions against the pin's 12 M.
#[test]
fn a_dense_switch_at_m64_is_a_register_jump_through_a_table() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i32 @f(i32 %x) {
entry:
  switch i32 %x, label %d [ i32 0, label %a  i32 1, label %b  i32 2, label %c  i32 3, label %e  i32 4, label %g  i32 5, label %h ]
a: ret i32 10
b: ret i32 21
c: ret i32 33
e: ret i32 47
g: ret i32 52
h: ret i32 61
d: ret i32 0
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let jumps: Vec<_> = insns.iter().filter_map(|i| i.what.as_ref()).filter(|w| w.indirect).collect();
    assert_eq!(jumps.len(), 1);
    assert!(jumps[0].table.len() >= 6 && jumps[0].table_id.is_some() && !jumps[0].computed, "{:?}", jumps[0]);
}

/// A block fill or copy at m64 reached `REP_STOSB_64` / `REP_MOVSB_64` with the
/// count and pointers in `ecx`/`edi`/`esi`, as at m32, and stopped with
/// `Unmapped("REP_STOSB_64")`: 24 of the vsgcc programs (sieve, histo,
/// bintree...) were refused under `--isel=dag`. The pin copies through `RCX`,
/// `RDI`, `RSI`.
#[test]
fn an_m64_block_fill_and_copy_are_rep_string_operations_on_the_wide_registers() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare void @llvm.memset.p0.i64(ptr, i8, i64, i1)
declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)
define void @f(ptr %d, ptr %s, i64 %n) {
entry:
  call void @llvm.memset.p0.i64(ptr %d, i8 0, i64 %n, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr %d, ptr %s, i64 %n, i1 false)
  ret void
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let names: Vec<String> =
        done.body.insns().iter().filter_map(|i| Some(i.what.as_ref()?.name.as_deref()?.to_owned())).collect();
    assert!(names.iter().any(|n| n == "stosb") && names.iter().any(|n| n == "movsb"), "{names:?}");
}

/// A call of a variadic function under SysV x86-64 passes the number of
/// vector registers it uses in `al`; the callee's prologue tests it. No call
/// set it, so a callee that read it saw whatever was there.
#[test]
fn a_variadic_call_at_m64_sets_al() {
    use crate::model::ir::Loc;
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare i32 @printf(ptr, ...)
define i32 @f(ptr %s, i32 %x) {
entry:
  %r = call i32 (ptr, ...) @printf(ptr %s, i32 %x)
  ret i32 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let call = insns.iter().find(|i| i.call.is_some()).expect("a call");
    let al = call
        .requires
        .iter()
        .find(|(_, register)| *register == llrm_lir::registers::RegId::AL)
        .unwrap_or_else(|| panic!("the call does not require al: {:?}", call.requires));
    // no vector argument: zero of them
    let zero = insns
        .iter()
        .filter_map(|i| i.what.as_ref())
        .any(
            |w| matches!(w.dests.first(), Some(Loc::Held(h)) if h.value == al.0.value)
                && matches!(w.sources.first(), Some(Loc::Imm(imm)) if imm.value == 0),
        );
    assert!(zero);
}

/// A `double` argument at m64 went to the stack (`Convention::kind` made every
/// float `Memory`), so `printf("%f", x)` read garbage and `al` was 0. It goes
/// in `xmm0`, with `al` 1.
#[test]
fn a_double_argument_at_m64_is_passed_in_xmm0_and_counted_in_al() {
    use crate::model::ir::Loc;
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare i32 @printf(ptr, ...)
define i32 @f(ptr %s, double %d) {
entry:
  %r = call i32 (ptr, ...) @printf(ptr %s, double %d)
  ret i32 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let call = insns.iter().find(|i| i.call.is_some()).expect("a call");
    assert_eq!(call.requires.len(), 3, "rdi, xmm0 and al: {:?}", call.requires);
    let al = call.requires.iter().find(|(_, register)| *register == llrm_lir::registers::RegId::AL).expect("al").0;
    let one = insns
        .iter()
        .filter_map(|i| i.what.as_ref())
        .any(
            |w| matches!(w.dests.first(), Some(Loc::Held(h)) if h.value == al.value)
                && matches!(w.sources.first(), Some(Loc::Imm(imm)) if imm.value == 1),
        );
    assert!(one, "al is the count of vector registers");
}

/// A `double` copied through memory at m64 stopped at emit with
/// `Unmapped("MOVSDrm_alt")` (the pin's name for the scalar load), and once
/// mapped came out as 10-byte x87 cells. It is a `movsd` load and store of
/// 8-byte cells, `float` 4.
#[test]
fn an_m64_scalar_float_copy_is_movsd_and_movss_of_their_own_width() {
    for (ty, name, bytes) in [("double", "movsd_x", 8), ("float", "movss", 4)] {
        let text = format!(
            "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define void @f(ptr %p, ptr %q) {{
entry:
  %v = load {ty}, ptr %p
  store {ty} %v, ptr %q
  ret void
}}
"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let insns = done.body.insns();
        let moves: Vec<_> = insns
            .iter()
            .filter_map(|i| i.what.as_ref())
            .filter(|w| w.name.as_deref() == Some(name))
            .map(|w| {
                let width = |loc: &crate::model::ir::Loc| match loc {
                    crate::model::ir::Loc::Mem(m) => m.width,
                    crate::model::ir::Loc::Held(h) => h.width,
                    _ => 0,
                };
                (width(&w.dests[0]), width(&w.sources[0]))
            })
            .collect();
        assert_eq!(moves, [(bytes, bytes), (bytes, bytes)], "{ty}");
    }
}

/// A zero `double` at m64 stopped at `Unmapped("FsFLD0SD")`, and a select of
/// two doubles at `Unmapped("CMOV_FR64")`: the first is `xorps r, r`, the
/// second the pin's branch and phi like `CMOV_GR32`.
#[test]
fn an_m64_zero_double_is_xorps_and_a_double_select_is_a_diamond() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define double @z() {
entry:
  ret double 0.0
}
define double @s(i32 %c, double %a, double %b) {
entry:
  %t = icmp ne i32 %c, 0
  %r = select i1 %t, double %a, double %b
  ret double %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let zero = selected(&module, "z", &llrm_x86_m64::M64, cpu, &[]).expect("a zero double is selected");
    let names: Vec<_> =
        zero.body.insns().iter().filter_map(|i| Some(i.what.as_ref()?.name.as_deref()?.to_string())).collect();
    assert!(names.iter().any(|n| &**n == "xorps"), "{names:?}");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let select = selected(&module, "s", &llrm_x86_m64::M64, cpu, &[]).expect("a double select is selected");
    assert!(select.body.blocks.len() >= 3, "a branch and a sink: {} blocks", select.body.blocks.len());
}

/// `fneg` and `fabs` of a `double` or `float` at m64 stopped at
/// `CannotSelect(FXOR)`: the pin selects the sign mask's bitwise instruction
/// with the 16-byte pool constant as its memory operand (`xorps`/`andps`).
#[test]
fn an_m64_fneg_and_fabs_are_a_bitwise_op_on_a_16_byte_mask() {
    for (op, ty, name) in [
        ("fneg double %x", "double", "xorps"),
        ("call double @llvm.fabs.f64(double %x)", "double", "andps"),
        ("fneg float %x", "float", "xorps"),
        ("call float @llvm.fabs.f32(float %x)", "float", "andps"),
    ] {
        let text = format!(
            "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare double @llvm.fabs.f64(double)
declare float @llvm.fabs.f32(float)
define {ty} @f({ty} %x) {{
entry:
  %r = {op}
  ret {ty} %r
}}
"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|e| panic!("{op}: {}", e.0));
        let logic: Vec<_> = done
            .body
            .insns()
            .iter()
            .filter_map(|i| i.what.as_ref())
            .filter(|w| w.name.as_deref() == Some(name))
            .filter_map(|w| match w.sources.last() {
                Some(crate::model::ir::Loc::Mem(m)) => Some(m.width),
                _ => None,
            })
            .collect();
        assert_eq!(logic, [16], "{op}");
    }
}

/// A bitcast between a float and an integer stopped at emit with
/// `Unmapped("MOVSDto64rr")` (`fconst`); the pin moves between the general and
/// the xmm register with `movq`/`movd`.
#[test]
fn an_m64_float_integer_bitcast_is_a_movq_or_movd() {
    for (from, to, name) in
        [("double", "i64", "movq"), ("i64", "double", "movq_x"), ("float", "i32", "movd"), ("i32", "float", "movd_x")]
    {
        let text = format!(
            "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define {to} @f({from} %x) {{
entry:
  %r = bitcast {from} %x to {to}
  ret {to} %r
}}
"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|e| panic!("{from}: {}", e.0));
        let insns = done.body.insns();
        let found = insns.iter().filter_map(|i| i.what.as_ref()).filter(|w| w.name.as_deref() == Some(name)).count();
        assert_eq!(found, 1, "{from} to {to}");
    }
}

/// `llvm.copysign` was a call to the C library at m64; the pin selects the
/// magnitude and sign masks (`andps` x2) and joins them (`orps`).
#[test]
fn an_m64_copysign_is_two_masks_and_an_or() {
    for ty in ["double", "float"] {
        let text = format!(
            "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare {ty} @llvm.copysign.{s}({ty}, {ty})
define {ty} @f({ty} %x, {ty} %y) {{
entry:
  %r = call {ty} @llvm.copysign.{s}({ty} %x, {ty} %y)
  ret {ty} %r
}}
",
            s = if ty == "double" { "f64" } else { "f32" }
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|e| panic!("{ty}: {}", e.0));
        let insns = done.body.insns();
        let names: Vec<_> = insns.iter().filter_map(|i| i.what.as_ref()).filter_map(|w| w.name.as_deref()).collect();
        let count = |n: &str| names.iter().filter(|x| **x == n).count();
        assert_eq!((count("andps"), count("orps")), (2, 1), "{ty}: {names:?}");
    }
}

/// `umul.with.overflow.i64` at m64 stopped at `CannotSelect("Target(776)")`:
/// `X86ISD::UMUL` had the one-operand `mul` at 8, 16 and 32 bits only. It is
/// `mul` with the operand in `rax`.
#[test]
fn an_m64_unsigned_multiply_with_overflow_is_a_quadword_mul() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare { i64, i1 } @llvm.umul.with.overflow.i64(i64, i64)
define i64 @f(i64 %a, i64 %b) {
entry:
  %r = call { i64, i1 } @llvm.umul.with.overflow.i64(i64 %a, i64 %b)
  %v = extractvalue { i64, i1 } %r, 0
  %o = extractvalue { i64, i1 } %r, 1
  %z = select i1 %o, i64 0, i64 %v
  ret i64 %z
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
    let names: Vec<String> =
        done.body.insns().iter().filter_map(|i| i.what.as_ref()?.name.as_deref().map(str::to_string)).collect();
    assert!(names.iter().any(|n| &**n == "mul"), "{names:?}");
}

/// `sitofp i32 to double` at m64 stopped at `CannotSelect("Target(586)")`:
/// the conversion took the x87 `fild` because the lowering was told there is
/// no SSE2. x86-64 has it, and the conversion is `cvtsi2sd`.
#[test]
fn an_m64_integer_to_double_conversion_is_cvtsi2sd() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define double @f(i32 %a) {
entry:
  %r = sitofp i32 %a to double
  ret double %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
    let names: Vec<String> =
        done.body.insns().iter().filter_map(|i| i.what.as_ref()?.name.as_deref().map(str::to_string)).collect();
    assert!(names.iter().any(|n| &**n == "cvtsi2sd"), "{names:?}");
}

/// A call in tail position at m64 stopped at `Unmapped("TCRETURNdi64")`
/// (`gfx_set_background`, `B_SPLY` of the QB runtime): the sibling call of the
/// 64-bit target is the 32-bit target's, a `jmp` to the callee.
#[test]
fn an_m64_sibling_call_is_a_jump_to_the_callee() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare i64 @g(i64)
define i64 @f(i64 %a) {
entry:
  %r = tail call i64 @g(i64 %a)
  ret i64 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
    let insns = done.body.insns();
    let jump = insns
        .iter()
        .filter_map(|i| i.what.as_ref())
        .find(|w| w.op == crate::model::ir::Operation::Return && w.name.as_deref() == Some("jmp"));
    assert!(jump.is_some(), "a jmp that returns");
}

/// A tail call through a pointer that arrives in `rdi` jumped through a copy
/// (`mov rax,rdi; jmp *rax`, one instruction more than the pin's `jmp *rdi`):
/// the call's register was the first free one, not the one the pointer held.
#[test]
fn an_m64_sibling_call_through_an_argument_jumps_through_its_own_register() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define void @f(ptr %p) {
entry:
  tail call void %p()
  ret void
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
    let insns = done.body.insns();
    let jump = insns
        .iter()
        .find(|i| i.what.as_ref().is_some_and(|w| w.indirect && w.name.as_deref() == Some("jmp")))
        .expect("an indirect jmp");
    let regs = llrm_lir::registers::Regs(llrm_x86_m64::M64.registers());
    let (_, through) = jump.requires.last().expect("the callee's register");
    assert_eq!(regs.root(*through), regs.root(llrm_lir::registers::RegId::RDI));
}

/// A function returning a `double` at m64 carried the x87 return pseudo (an
/// unnamed `FloatStore` with no destination) that the stackifier reads at m32;
/// the listing printer indexed its empty destinations and panicked
/// (`masm.rs:2361`), and the ELF writer refused it. The result is in `xmm0`.
#[test]
fn an_m64_double_result_has_no_x87_return_store() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define double @f(i32 %a) {
entry:
  %r = sitofp i32 %a to double
  ret double %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
    let insns = done.body.insns();
    assert!(
        insns.iter().filter_map(|i| i.what.as_ref()).all(|w| w.op != crate::model::ir::Operation::FloatStore),
        "{insns:?}"
    );
}

/// `fptoui float to i64` at m64 was refused (no SSE form for an unsigned
/// quadword) or went through the x87 `fist` in memory. It is the signed
/// `cvttss2si` of the value less 2^63 when it is at least that, with the sign
/// bit put back.
#[test]
fn an_m64_unsigned_quadword_from_a_float_is_cvttss2si() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i64 @f(float %a) {
entry:
  %r = fptoui float %a to i64
  ret i64 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
    let names: Vec<String> =
        done.body.insns().iter().filter_map(|i| i.what.as_ref()?.name.as_deref().map(str::to_string)).collect();
    assert!(names.iter().any(|n| &**n == "cvttss2si"), "{names:?}");
    assert!(names.iter().all(|n| !n.starts_with("fist")), "{names:?}");
}

/// Two `long double` arguments at m64 were required in XMM0 and XMM1 (the
/// float argument registers), so the allocator could not place an x87 value in
/// them: "the greedy allocator could not place every range"
/// (tests/run/c/long_double_variadic.c). SysV passes an extended real in
/// memory.
#[test]
fn an_m64_long_double_argument_is_not_required_in_a_vector_register() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare void @g(x86_fp80, x86_fp80)
define void @f(x86_fp80 %a, x86_fp80 %b) {
entry:
  call void @g(x86_fp80 %b, x86_fp80 %a)
  ret void
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let call = done
        .body
        .insns()
        .into_iter()
        .find(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some("call")))
        .expect("a call");
    let in_vectors: Vec<_> = call.requires.iter().filter(|(_, reg)| reg.is_xmm()).collect();
    assert!(in_vectors.is_empty(), "long doubles required in {in_vectors:?}");
}

/// An address with an index and no base (`4 + 4*x`, a select of 4 and 8) at m64
/// widened `$noreg` like a value: `LEA64_32r`'s base was an `INSERT_SUBREG` of
/// nothing and the function was refused ("value N is read and not defined on
/// every path"; gcc.c-torture 20010422-1). The pin's is `leal 4(,%rax,4)`.
#[test]
fn an_m64_lea_with_no_base_has_no_base() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i32 @f(i32 %x) {
entry:
  %c = icmp ult i32 %x, 5
  %r = select i1 %c, i32 4, i32 8
  ret i32 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
}

/// A `{ i64, i48 }` result (a packed struct returned in `rax:rdx`) stopped at
/// `Legalize(Unsupported CopyToReg i48 "promote operand")` (gcc.c-torture
/// 20131127-1): the member was copied to `rdx` at its own width. The pin
/// any-extends it to the register type (`getCopyToParts`).
#[test]
fn an_m64_aggregate_result_with_an_odd_member_is_selected() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
@c = global { i64, i48 } zeroinitializer
define { i64, i48 } @f() {
entry:
  %v = load { i64, i48 }, ptr @c
  ret { i64, i48 } %v
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
}

/// The caller of a `{ i64, i48 }` function read the `i48` from `rdx` at its own
/// width (`Legalize(Unsupported CopyFromReg i48 "promote result")`, 20131127-1
/// at -O0): the register is read whole and truncated.
#[test]
fn an_m64_call_of_an_aggregate_with_an_odd_member_is_selected() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare { i64, i48 } @g()
define i64 @f() {
entry:
  %v = call { i64, i48 } @g()
  %b = extractvalue { i64, i48 } %v, 1
  %z = zext i48 %b to i64
  ret i64 %z
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
}

/// A call argument of `i40` (a 5-byte struct passed by value, struct_odd_sizes
/// at -O0) stopped at `Legalize(Unsupported CopyToReg i40 "promote operand")`:
/// the register copy kept the argument's width. It is any-extended to `i64`.
#[test]
fn an_m64_call_with_an_odd_wide_argument_is_selected() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare i32 @g(i40)
define i32 @f(i32 %x) {
entry:
  %q = zext i32 %x to i40
  %r = call i32 @g(i40 %q)
  ret i32 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
}

/// A `long double` compare at m64 was `Emit(Unmapped("UCOM_FpIr80"))`: the
/// x86-64 CPUs have `fcomi`, so the table selects its flag-setting form.
#[test]
fn an_m64_long_double_compare_is_selected() {
    let text = "target datalayout = \"e-p:64:64-i64:64-f80:128-n8:16:32:64\"
define i1 @f(x86_fp80 %a, x86_fp80 %b) {
entry:
  %r = fcmp olt x86_fp80 %a, %b
  ret i1 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let names: Vec<_> =
        done.body.insns().iter().filter_map(|i| Some(i.what.as_ref()?.name.as_deref()?.to_string())).collect();
    assert!(names.iter().any(|n| n == "fucomi"), "{names:?}");
    assert!(!names.iter().any(|n| n == "fcom" || n == "sahf" || n.starts_with("fnstsw")), "{names:?}");
}

/// `a < b ? a : b` on `long double` at m64 read the status word (`fcom;
/// fnstsw ax; sahf`) where the pin's `canUseCMOV` path sets the flags with
/// `fucomi`.
#[test]
fn an_m64_long_double_min_compares_with_fucomi_not_the_status_word() {
    let text = "target datalayout = \"e-p:64:64-i64:64-f80:128-n8:16:32:64\"
define x86_fp80 @f(x86_fp80 %a, x86_fp80 %b) {
entry:
  %c = fcmp olt x86_fp80 %a, %b
  %r = select i1 %c, x86_fp80 %a, x86_fp80 %b
  ret x86_fp80 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let names: Vec<_> =
        done.body.insns().iter().filter_map(|i| Some(i.what.as_ref()?.name.as_deref()?.to_string())).collect();
    assert!(names.iter().any(|n| n == "fcmovnbe"), "{names:?}");
    assert!(!names.iter().any(|n| n == "fcom" || n == "sahf" || n.starts_with("fnstsw")), "{names:?}");
}

/// A `long double` converted to `u64` at m64 was
/// `Emit(Unmapped("CMOVBE_Fp80"))` (`double_to_uint64.c`): the x87 conditional
/// moves name their condition in the opcode, and the select's diamond was only
/// made for `CMOV_RFP80`.
#[test]
fn an_m64_long_double_to_unsigned_quadword_is_selected() {
    let text = "target datalayout = \"e-p:64:64-i64:64-f80:128-n8:16:32:64\"
define i64 @f(x86_fp80 %d) {
entry:
  %r = fptoui x86_fp80 %d to i64
  ret i64 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
}

/// A sibling call through a pointer at m64 was `CannotSelect("Target(6)")`: the
/// generated table checked the callee as `i32` (`ByHwMode0` resolved to the
/// 32-bit type), so `TCRETURNri64` never matched. tail_calls*.c were refused.
#[test]
fn an_m64_tail_call_through_a_pointer_is_selected() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i32 @f(ptr %g, i32 %x) {
entry:
  %r = tail call i32 %g(i32 %x)
  ret i32 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    assert!(done.body.insns().iter().any(|i| i.what.as_ref().is_some_and(|w| w.indirect)));
}

/// An `i24` parameter (a three-byte struct coerced, `struct_odd_sizes.c`) was
/// refused with "a i24 value": the convention knew only the legal widths. It is
/// promoted to a dword like the pin's `CCPromoteToType`.
#[test]
fn an_m64_parameter_of_an_odd_width_is_selected() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i32 @f(i32 %n, i24 %x) {
entry:
  %t = lshr i24 %x, 16
  %e = zext i24 %t to i32
  %r = add i32 %n, %e
  ret i32 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
}

/// `llvm.ptrmask` was no known intrinsic: it was called as a global with no
/// name and the assembler panicked ("no entry found for key", clang's
/// `va_arg` of a `long double`, long_double_variadic.c). It is an AND.
#[test]
fn an_m64_ptrmask_is_an_and() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare ptr @llvm.ptrmask.p0.i64(ptr, i64)
define ptr @f(ptr %p) {
entry:
  %r = call ptr @llvm.ptrmask.p0.i64(ptr %p, i64 -16)
  ret ptr %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    assert!(done.body.insns().iter().any(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some("and"))));
}

/// `store i1` stopped at `Legalize(Unsupported {op: Store, ty: I1, what:
/// "promote operand"})`: the promoted value is stored as one byte.
#[test]
fn a_store_of_an_i1_value_is_promoted_to_a_byte_store() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define void @f(ptr %p, i1 %b) {
entry:
  store i1 %b, ptr %p, align 1
  ret void
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let stores = done
        .body
        .insns()
        .iter()
        .filter(|i| {
            i.what.as_ref().is_some_and(|w| {
                w.name.as_deref() == Some("mov") && matches!(w.dests.first(), Some(crate::model::ir::Loc::Mem(_)))
            })
        })
        .count();
    assert_eq!(stores, 1, "one byte store");
    let m32 = "target datalayout = \"e-p:32:32-n8:16:32\"
define void @f(ptr %p, i1 %b) {
entry:
  store i1 %b, ptr %p, align 1
  ret void
}
";
    let module = llrm_mir::parse::module(m32).expect("parses");
    let cpu = crate::backend::cpu::profile("486").expect("a cpu");
    selected(&module, "f", &llrm_x86_m32::M32, cpu, &[]).expect("selected at m32");
}

/// A store of an `i48` (a packed struct's member) stopped at
/// `Legalize(Unsupported Store i48 "promote operand")` (gcc.c-torture
/// 20131127-1 at -O2): the pin stores the promoted value in a dword and a word.
#[test]
fn an_m64_store_of_an_odd_width_integer_is_two_stores() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define void @f(ptr %p, i64 %x) {
entry:
  %t = trunc i64 %x to i48
  store i48 %t, ptr %p, align 1
  ret void
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let stores = done
        .body
        .insns()
        .iter()
        .filter(|i| {
            i.what.as_ref().is_some_and(|w| {
                w.name.as_deref() == Some("mov") && matches!(w.dests.first(), Some(crate::model::ir::Loc::Mem(_)))
            })
        })
        .count();
    assert_eq!(stores, 2, "a dword and a word");
}

/// `va_start` wrote `gp_offset = 8 * (named registers of both kinds)` and a
/// fixed `fp_offset` of 48. gcc.c-torture va-arg-26 (six named floats, then a
/// `double`) read the `double` from the area's slot 0 and aborted; va-arg-12,
/// -16 and -18 (named doubles past xmm7, or mixed with integers) the same.
/// The list starts at the first unnamed register of each kind: `gp_offset`
/// counts the named integers, `fp_offset` is 48 plus 16 per named vector
/// register, at most 176. The function reads `fp_offset`: a list no code
/// reads leaves it unwritten (`builder::vaarg`).
#[test]
fn va_start_counts_named_integer_and_vector_registers_apart() {
    use crate::model::ir::{Loc, Operation};
    let offsets = |params: &str| -> Vec<i64> {
        let text = format!(
            "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare void @llvm.va_start.p0(ptr)
define i32 @f({params}, ...) {{
  %ap = alloca [24 x i8], align 8
  call void @llvm.va_start.p0(ptr %ap)
  %fpo = getelementptr i8, ptr %ap, i64 4
  %fpv = load i32, ptr %fpo
  ret i32 %fpv
}}
"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
        let mut found: Vec<i64> = done
            .body
            .insns()
            .iter()
            .filter_map(|i| i.what.as_ref())
            .filter(|w| w.op == Operation::Move)
            .filter_map(|w| match (&w.dests[..], &w.sources[..]) {
                ([Loc::Held(_)], [Loc::Imm(imm)]) if imm.width == 8 && imm.address.is_none() => Some(imm.value),
                _ => None,
            })
            .flat_map(|pair| [pair & 0xffff_ffff, pair >> 32])
            .collect();
        found.sort_unstable();
        found
    };
    assert_eq!(offsets("float %a, float %b, float %c, float %d, float %e, float %g"), [0, 144]);
    assert_eq!(offsets("i32 %n, double %x, i64 %m"), [16, 64]);
    let nine = "double %a, double %b, double %c, double %d, double %e, double %g, double %h, double %i, double %j";
    assert_eq!(offsets(nine), [0, 176]);
}

/// `stacksave` was read where its value was used: the copy of the stack
/// pointer came after the `alloca` it should have preceded, so the
/// `stackrestore` that followed restored the already lowered pointer and never
/// freed the array. gcc.c-torture vla-dealloc-1, 20040811-1 and pr43220
/// (a `goto` back before a variable-length array) ran out of stack at -O1.
#[test]
fn a_stacksave_is_read_before_the_alloca_it_precedes() {
    use crate::model::ir::{Loc, Operation};
    let module = llrm_mir::parse::module(
        "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare ptr @llvm.stacksave.p0()
declare void @llvm.stackrestore.p0(ptr)
@p = global ptr null
define void @f(i64 %n) {
  %s = call ptr @llvm.stacksave.p0()
  %a = alloca i32, i64 %n, align 16
  store volatile ptr %a, ptr @p
  call void @llvm.stackrestore.p0(ptr %s)
  ret void
}
",
    )
    .expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
    let sp = llrm_lir::registers::RegId::RSP;
    let insns = done.body.insns();
    let moves: Vec<_> = insns.iter().filter_map(|i| i.what.as_ref()).filter(|w| w.op == Operation::Move).collect();
    let reads: Vec<usize> =
        (0..moves.len()).filter(|&at| matches!(&moves[at].sources[..], [Loc::Reg(r)] if r.register == sp)).collect();
    let writes: Vec<usize> =
        (0..moves.len()).filter(|&at| matches!(&moves[at].dests[..], [Loc::Reg(r)] if r.register == sp)).collect();
    assert_eq!((reads.len(), writes.len()), (2, 2), "the save, the alloca's read; the alloca's write, the restore");
    assert!(reads.iter().all(|read| *read < writes[0]), "both reads precede the first write: {reads:?} {writes:?}");
}

/// A load of seven bytes (`i56`, a packed bit-field struct) read only the
/// first four: the memory type split into a power of two and a rest that was
/// no type, so it stayed one load. gcc.c-torture pr57344-2 read `s[1].b` from
/// bits the load never fetched and aborted.
#[test]
fn a_seven_byte_load_reads_all_seven_bytes() {
    use crate::model::ir::Loc;
    let module = llrm_mir::parse::module(
        "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
@s = global [16 x i8] zeroinitializer
define i64 @f() {
  %1 = load i56, ptr getelementptr inbounds nuw (i8, ptr @s, i64 8), align 8
  %2 = zext i56 %1 to i64
  ret i64 %2
}
define void @g(i56 %v) {
  store i56 %v, ptr getelementptr inbounds nuw (i8, ptr @s, i64 8), align 8
  ret void
}
",
    )
    .expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let bytes = |name: &str, load: bool| -> u32 {
        let done = selected(&module, name, &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
        let insns = done.body.insns();
        insns
            .iter()
            .filter_map(|i| i.what.as_ref())
            .filter_map(|w| match (load, &w.dests[..], &w.sources[..]) {
                (true, [_], [Loc::Mem(cell)]) | (false, [Loc::Mem(cell)], [_]) => Some(cell.width),
                _ => None,
            })
            .sum()
    };
    assert_eq!(bytes("f", true), 7, "loaded");
    assert_eq!(bytes("g", false), 7, "stored");
}

/// A `sext` of a value whose sign bit is zero kept a `movsxd` where the pin's
/// `visitSIGN_EXTEND` makes it a `zext nneg`, the free `mov r32, r32`:
/// bench ring and tile +1 B.
#[test]
fn an_m64_sext_of_a_value_with_a_zero_sign_bit_is_a_free_zero_extension() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i64 @f(i32 %a) {
entry:
  %m = and i32 %a, 255
  %s = sext i32 %m to i64
  ret i64 %s
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let names: Vec<String> =
        done.body.insns().iter().filter_map(|i| i.what.as_ref()?.name.as_deref().map(str::to_string)).collect();
    assert!(names.iter().any(|n| n == "and" || n == "movzx" || n == "mov"), "premise: selected, got {names:?}");
    assert!(!names.iter().any(|n| n.starts_with("movsx")), "a free zero extension, not movsxd: {names:?}");
}

/// `store volatile double 1.5` was an xmm load of the constant and an xmm store
/// (m64 float rows, the pool entry stayed); the pin stores the integer image of
/// a volatile one too (`replaceStoreOfFPConstant` L24395, `legalOrCustom(STORE,
/// i64)`).
#[test]
fn an_m64_volatile_double_constant_store_is_an_integer_store_of_its_image() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define void @f(ptr %p) {
entry:
  store volatile double 1.5, ptr %p
  ret void
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let names: Vec<_> =
        done.body.insns().iter().filter_map(|i| i.what.as_ref()).filter_map(|w| w.name.clone()).collect();
    assert!(!names.iter().any(|n| n.starts_with("movs")), "no xmm load of the constant: {names:?}");
}

/// `(x + 2^31) u< 2^32` is the check that an `i64` fits an `i32`. It stayed an
/// `add`, a 10-byte `movabs` of the limit and a compare (m64 -Os
/// widening_multiply +20 B over the pin's `movslq; cmp; jne`): x86's
/// `shouldTransformSignedTruncationCheck` was off.
#[test]
fn an_m64_signed_truncation_check_is_a_sign_extension_compare() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i1 @f(i64 %x) {
entry:
  %a = add i64 %x, 2147483648
  %c = icmp ult i64 %a, 4294967296
  ret i1 %c
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let names: Vec<_> =
        done.body.insns().iter().filter_map(|i| i.what.as_ref()).filter_map(|w| w.name.clone()).collect();
    assert!(!names.iter().any(|n| &**n == "add"), "the add is gone: {names:?}");
    assert!(names.iter().any(|n| n.starts_with("movs")), "a sign extension: {names:?}");
}

/// `x*5 + (x+3)*5` kept a separate `add` (m64 -O2 mul_constants +489 B over the
/// pin): x86's `(x+3)*5` was not rewritten to `x*5 + 15`, so `x*5` was not
/// shared.
#[test]
fn an_m64_multiply_of_a_sum_shares_the_multiply_of_its_addend() {
    let text = "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i32 @f(i32 %x) {
entry:
  %a = add i32 %x, 3
  %m1 = mul i32 %a, 5
  %m2 = mul i32 %x, 5
  %s = add i32 %m1, %m2
  ret i32 %s
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let names: Vec<_> =
        done.body.insns().iter().filter_map(|i| i.what.as_ref()).filter_map(|w| w.name.clone()).collect();
    assert!(!names.iter().any(|n| &**n == "add"), "x*5 is shared, +15 folds into the sum's lea: {names:?}");
}

/// The carry out of a 128-bit unsigned add was the constant false: the
/// combiner's "cannot overflow" test summed the two operands' possible maxima
/// in a `u128`, which wraps at 128 bits and read as "fits".
/// `llvm.uadd.with.overflow.i128` compiled to `add; adc` and `xor eax, eax`
/// (u128 max + 1 reported no overflow).
#[test]
fn an_m64_128_bit_unsigned_add_keeps_its_carry_out() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
declare {i128, i1} @llvm.uadd.with.overflow.i128(i128, i128)
define i1 @f(i128 %a, i128 %b) {
  %r = call {i128, i1} @llvm.uadd.with.overflow.i128(i128 %a, i128 %b)
  %o = extractvalue {i128, i1} %r, 1
  ret i1 %o
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let names: Vec<String> =
        done.body.insns().iter().filter_map(|i| i.what.as_ref()?.name.as_deref().map(str::to_owned)).collect();
    assert!(names.iter().any(|n| n == "adc"), "the high halves are added with the carry of the low: {names:?}");
}

/// `p >= 65535.0f ? 65535.0f : p` converted to an integer stayed a compare
/// and a branch (`ucomiss`, `jb`, `movss`): the DAG had no `pseudo_fmin`, so
/// the clamps of jpeg_fixed and stft_single grew 24-80 B at m64. It is `minss`.
#[test]
fn an_m64_float_clamp_is_minss() {
    let names = m64_names(
        "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i64 @f(float %p) {
entry:
  %c = fcmp oge float %p, 6.553500e+04
  %q = select i1 %c, float 6.553500e+04, float %p
  %r = fptosi float %q to i64
  ret i64 %r
}
",
    );
    assert!(names.iter().any(|n| n == "minss"), "{names:?}");
    assert!(names.iter().all(|n| n != "ucomiss" && !n.starts_with('j')), "{names:?}");
}

/// A signed saturating subtract compared `x - y` through a second `sub` that
/// kept its difference (and a `test` of it), beside the `sub` whose overflow
/// selects: `mov rax, rdi; sub rax, rsi; setns cl; ..; sub rdi, rsi; cmovno`
/// where the pin has `cmp rdi, rsi; setns cl; ..; sub; cmovno` (sat_builtins
/// m64 -O1 +28 B). `EmitTest` takes `SSUBO`'s flags as an `X86ISD::SUB`'s,
/// whose unread difference the peephole makes a `cmp`.
#[test]
fn an_m64_signed_saturating_subtract_compares_with_a_cmp_beside_its_one_sub() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
declare i64 @llvm.ssub.sat.i64(i64, i64)
define i64 @f(i64 %a, i64 %b) {
  %r = call i64 @llvm.ssub.sat.i64(i64 %a, i64 %b)
  ret i64 %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
    let body = crate::backend::peepholeopt::compared(&done.body);
    let names: Vec<String> =
        body.insns().iter().filter_map(|i| i.what.as_ref()?.name.as_deref().map(str::to_owned)).collect();
    let count = |name: &str| names.iter().filter(|n| *n == name).count();
    assert_eq!((count("sub"), count("cmp"), count("test")), (1, 1, 0), "{names:?}");
}

/// The unsigned form: the borrow and the zero difference are read from one
/// `cmp`, not a `sub` that keeps its difference.
#[test]
fn an_m64_unsigned_subtract_with_borrow_and_zero_test_is_one_cmp() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
declare { i64, i1 } @llvm.usub.with.overflow.i64(i64, i64)
define i64 @f(i64 %a, i64 %b) {
  %r = call { i64, i1 } @llvm.usub.with.overflow.i64(i64 %a, i64 %b)
  %v = extractvalue { i64, i1 } %r, 0
  %o = extractvalue { i64, i1 } %r, 1
  %z = icmp eq i64 %v, 0
  %oz = zext i1 %o to i64
  %zz = zext i1 %z to i64
  %s = shl i64 %oz, 1
  %t = or i64 %s, %zz
  ret i64 %t
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{}", why.0));
    let body = crate::backend::peepholeopt::compared(&done.body);
    let names: Vec<String> =
        body.insns().iter().filter_map(|i| i.what.as_ref()?.name.as_deref().map(str::to_owned)).collect();
    let count = |name: &str| names.iter().filter(|n| *n == name).count();
    assert_eq!((count("sub"), count("cmp"), count("test")), (0, 1, 0), "{names:?}");
}

/// `ctlz(x)` with a defined zero took `bsr; cmove; xor` at m64:
/// `hasBitScanPassThrough` (is64Bit) lets the `bsr` keep its destination when
/// `x` is zero, so a constant preloaded there is the answer (bitcount_u32 -O1,
/// +7 B).
#[test]
fn an_m64_ctlz_with_a_defined_zero_is_a_bsr_with_no_cmov() {
    let names = m64_names(
        "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i32 @f(i32 %x) {
entry:
  %r = call i32 @llvm.ctlz.i32(i32 %x, i1 false)
  ret i32 %r
}
declare i32 @llvm.ctlz.i32(i32, i1)
",
    );
    assert!(names.iter().any(|n| n == "bsr"), "{names:?}");
    assert!(names.iter().all(|n| !n.starts_with("cmov")), "{names:?}");
}

/// The same for `cttz(x)`: `bsf` passes its destination through, so no compare
/// and no `cmove` (bitcount_u32 -O1).
#[test]
fn an_m64_cttz_with_a_defined_zero_is_a_bsf_with_no_cmov() {
    let names = m64_names(
        "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define i32 @f(i32 %x) {
entry:
  %r = call i32 @llvm.cttz.i32(i32 %x, i1 false)
  ret i32 %r
}
declare i32 @llvm.cttz.i32(i32, i1)
",
    );
    assert!(names.iter().any(|n| n == "bsf"), "{names:?}");
    assert!(names.iter().all(|n| !n.starts_with("cmov")), "{names:?}");
}

/// `xor (zext i32 a), (zext i32 b)` stayed two zero-extending loads and a
/// 64-bit `xor` of registers: the pin's `hoistLogicOpWithSameOpcodeHands` makes
/// it `zext (xor a, b)`, a 32-bit `xor` with a memory operand
/// (merge_icmps_fields `same` m64 -O1, 22 B against the pin's 19).
#[test]
fn an_xor_of_two_zero_extended_words_is_a_word_xor_at_m64() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
define zeroext i1 @same(ptr %0, ptr %1) {
  %3 = load i64, ptr %0, align 4
  %4 = load i64, ptr %1, align 4
  %5 = xor i64 %3, %4
  %6 = getelementptr i8, ptr %0, i64 8
  %7 = load i32, ptr %6, align 4
  %8 = getelementptr i8, ptr %1, i64 8
  %9 = load i32, ptr %8, align 4
  %10 = zext i32 %7 to i64
  %11 = zext i32 %9 to i64
  %12 = xor i64 %10, %11
  %13 = or i64 %5, %12
  %14 = icmp ne i64 %13, 0
  %15 = zext i1 %14 to i32
  %16 = icmp eq i32 %15, 0
  ret i1 %16
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "same", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let widths: Vec<u32> = done
        .body
        .insns()
        .iter()
        .filter_map(|i| i.what.as_ref())
        .filter(|w| w.name.as_deref() == Some("xor"))
        .filter_map(|w| match w.dests.first() {
            Some(crate::model::ir::Loc::Held(h)) => Some(h.width),
            _ => None,
        })
        .collect();
    assert!(widths.contains(&4), "one xor is a word: {widths:?}");
}

/// QB `core/vm/system.c` at -O2 and -O3 stopped with `Legalize(Unsupported {
/// op: Truncate, ty: V2I8, what: "widen result" })`: a vector conversion whose
/// result type widens had no `WidenVecRes_Convert`, so SLP's `<2 x i16>` to
/// `<2 x i8>` store was refused. One function stands for each way the pin
/// widens a conversion (and a `select` of the same lanes); the lanes one by one
/// (`trunc`, `zext`, `sext`) is the one an SSE2 target reaches, the wider input
/// types being illegal.
#[test]
fn an_m64_vector_conversion_whose_result_widens_is_selected() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
define void @trunc_v2(ptr %p, ptr %q) {
  %a = load <2 x i16>, ptr %q, align 2
  %t = trunc <2 x i16> %a to <2 x i8>
  store <2 x i8> %t, ptr %p, align 1
  ret void
}
define void @zext_v3(ptr %p, ptr %q) {
  %a = load <3 x i16>, ptr %q, align 2
  %t = zext <3 x i16> %a to <3 x i32>
  store <3 x i32> %t, ptr %p, align 4
  ret void
}
define void @select_v2(ptr %p, ptr %q, ptr %r) {
  %x = load <2 x i8>, ptr %q, align 1
  %y = load <2 x i8>, ptr %r, align 1
  %c = icmp eq <2 x i8> %x, %y
  %s = select <2 x i1> %c, <2 x i8> %x, <2 x i8> %y
  store <2 x i8> %s, ptr %p, align 1
  ret void
}
define void @sext_v3(ptr %p, ptr %q) {
  %a = load <3 x i8>, ptr %q, align 1
  %t = sext <3 x i8> %a to <3 x i16>
  store <3 x i16> %t, ptr %p, align 2
  ret void
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    for name in ["trunc_v2", "zext_v3", "sext_v3", "select_v2"] {
        let done = selected(&module, name, &llrm_x86_m64::M64, cpu, &[]);
        assert!(done.is_ok(), "{name}: {:?}", done.err());
    }
}

/// A `<2 x i8>` phi (SLP's, QB `them_set`) had no register type:
/// `getVectorTypeBreakdown` was only the halving, missing the pin's first step
/// (`TypeWidenVector` to the legal `<16 x i8>`), so every narrow vector live
/// across a block was refused "vector with no register class".
#[test]
fn an_m64_narrow_vector_live_across_blocks_is_carried_in_a_register() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
define void @phi_v2(ptr %p, ptr %q, i1 %c) {
entry:
  %a = load <2 x i8>, ptr %q, align 1
  br i1 %c, label %yes, label %join
yes:
  br label %join
join:
  %v = phi <2 x i8> [ %a, %entry ], [ <i8 15, i8 10>, %yes ]
  store <2 x i8> %v, ptr %p, align 1
  ret void
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    for name in ["phi_v2"] {
        let done = selected(&module, name, &llrm_x86_m64::M64, cpu, &[]);
        assert!(done.is_ok(), "{name}: {:?}", done.err());
    }
}

/// `mul <2 x i64>` was refused ("CannotSelect(Mul)": SSE2 has no `pmullq`), so
/// no loop of 64-bit products could be vectorized (bench tile, scroll, dot at
/// O2 and O3). The pin's `LowerMUL` is `pmuludq` of the low halves and of each
/// low half by the other's high half; a splat that fits 32 bits has no high
/// half to multiply.
#[test]
fn an_m64_v2i64_multiply_is_pmuludq() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let pmuludq = |body: &str| -> usize {
        let text = format!(
            "{layout}define void @f(ptr %p, ptr %q) {{\n{body}  store <2 x i64> %r, ptr %p, align 16\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        done.body
            .insns()
            .iter()
            .filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some("pmuludq")))
            .count()
    };
    let load = "  %a = load <2 x i64>, ptr %p, align 16\n  %b = load <2 x i64>, ptr %q, align 16\n";
    assert_eq!(pmuludq(&format!("{load}  %r = mul <2 x i64> %a, %b\n")), 3);
    let by_constant = "  %a = load <2 x i64>, ptr %p, align 16\n  %r = mul <2 x i64> %a, <i64 1000003, i64 1000003>\n";
    assert_eq!(pmuludq(by_constant), 2);
    // A factor of `(y & 15) + 1` has no high half either: `computeKnownBits` of
    // a vector `add` (scroll's weighted sum kept all three, 10 instructions
    // a lane).
    let by_small = format!(
        "{load}  %m = and <2 x i64> %b, <i64 15, i64 15>\n  %s = add <2 x i64> %m, <i64 1, i64 1>\n  \
         %r = mul <2 x i64> %a, %s\n"
    );
    assert_eq!(pmuludq(&by_small), 2);
}

/// A product of two `i16` values widened to `i64` (`(long)a[i] * b[i]`, dot's
/// loop) took eight `pmuludq` ladders for `<8 x i64>`; gcc's
/// `vect_recog_widen_mult_pattern` and the pin's `reduceVMULWidth` (for `i32`)
/// do it with `pmullw` and `pmulhw` and unpack the halves.
#[test]
fn an_m64_vector_multiply_of_shorts_is_pmullw_and_pmulhw() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let count = |wide: &str, store: &str| -> (usize, usize, usize) {
        let text = format!(
            "{layout}define void @f(ptr %p, ptr %q, ptr %r) {{\n  %a = load <8 x i16>, ptr %p, align 16\n  \
             %b = load <8 x i16>, ptr %q, align 16\n  %x = sext <8 x i16> %a to <8 x {wide}>\n  \
             %y = sext <8 x i16> %b to <8 x {wide}>\n  %m = mul <8 x {wide}> %x, %y\n  \
             store <8 x {wide}> %m, ptr %r, align {store}\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let named = |name: &str| {
            let insns = done.body.insns();
            insns.iter().filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some(name))).count()
        };
        (named("pmuludq"), named("pmullw"), named("pmulhw"))
    };
    assert_eq!(count("i64", "16"), (0, 1, 1), "i64");
    assert_eq!(count("i32", "16"), (0, 1, 1), "i32");
}

/// A splat of a scalar `i16` into `<8 x i16>` (`insertelement` and a zero-mask
/// shuffle, matmul's `a[i][k]`) was eight word stores and a reload;
/// `LowerBUILD_VECTOR` makes it `movd`, `pshuflw` and `pshufd`.
#[test]
fn an_m64_v8i16_splat_is_pshuflw_and_pshufd() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let text = format!(
        "{layout}define void @f(ptr %p, i16 %x) {{\n  %i = insertelement <8 x i16> poison, i16 %x, i64 0\n  \
         %s = shufflevector <8 x i16> %i, <8 x i16> poison, <8 x i32> zeroinitializer\n  \
         store <8 x i16> %s, ptr %p, align 16\n  ret void\n}}\n"
    );
    let module = llrm_mir::parse::module(&text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let named = |name: &str| {
        done.body.insns().iter().filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some(name))).count()
    };
    assert_eq!((named("pshuflw"), named("pshufd")), (1, 1));
    assert!(named("mov") <= 1, "word stores of the splat: {}", named("mov"));
}

/// Eight different `i16` into `<8 x i16>` was eight word stores and a vector
/// load (a store-forwarding stall); `LowerBUILD_VECTOR` makes it eight `movd`
/// and `punpck{lwd,ldq,lqdq}` (4, 2, 1).
#[test]
fn an_m64_v8i16_build_vector_of_variables_is_movd_and_punpck_not_the_stack() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let mut body = String::from("  %v = insertelement <8 x i16> poison, i16 %a0, i64 0\n");
    for lane in 1..8 {
        body += &format!(
            "  %v{lane} = insertelement <8 x i16> %{}, i16 %a{lane}, i64 {lane}\n",
            if lane == 1 { "v".into() } else { format!("v{}", lane - 1) }
        );
    }
    let args: Vec<String> = (0..8).map(|lane| format!("i16 %a{lane}")).collect();
    let text = format!(
        "{layout}define void @f(ptr %p, {}) {{\n{body}  store <8 x i16> %v7, ptr %p, align 16\n  ret void\n}}\n",
        args.join(", ")
    );
    let module = llrm_mir::parse::module(&text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let named = |name: &str| {
        done.body.insns().iter().filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some(name))).count()
    };
    assert_eq!((named("punpcklwd"), named("punpckldq"), named("punpcklqdq")), (4, 2, 1));
}

/// Two variables in the low lanes of a `<4 x i32>` and none above unpacked the
/// undef pair as well, reading a register no path wrote (`LLRM_VERIFY` refused
/// `vector_float_init.c`'s `fill`).
#[test]
fn an_m64_build_vector_with_undef_lanes_unpacks_no_undef_group() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let text = format!(
        "{layout}define void @f(ptr %p, i32 %a, i32 %b) {{\n  %v = insertelement <4 x i32> poison, i32 %a, i64 0\n  \
         %w = insertelement <4 x i32> %v, i32 %b, i64 1\n  store <4 x i32> %w, ptr %p, align 16\n  ret void\n}}\n"
    );
    let module = llrm_mir::parse::module(&text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let named = |name: &str| {
        done.body.insns().iter().filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some(name))).count()
    };
    assert_eq!((named("punpckldq"), named("punpcklqdq")), (1, 0));
}

/// A `<4 x float>` of four variables was a round trip through the stack; the
/// pin's `LowerBUILD_VECTOR` joins them with `unpcklps` and a 64-bit unpack.
#[test]
fn an_m64_v4f32_build_vector_of_variables_is_unpcklps_not_the_stack() {
    let (unpcklps, unpcklpd, stores) = float_build(["%a", "%b", "%c", "%d"]);
    assert_eq!((unpcklps, unpcklpd, stores), (2, 1, 1));
}

/// A `<4 x float>` of constants is one constant-pool load: the float lanes
/// were taken for variables, so each was loaded and unpacked (nbody_single O3
/// 680,493 to 689,490 instructions).
#[test]
fn an_m64_v4f32_build_vector_of_constants_is_not_unpacked() {
    let (unpcklps, unpcklpd, _) = float_build(["1.0", "2.0", "3.0", "4.0"]);
    assert_eq!((unpcklps, unpcklpd), (0, 0));
}

fn float_build(lanes: [&str; 4]) -> (usize, usize, usize) {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let mut body = String::new();
    for (at, lane) in lanes.iter().enumerate() {
        let from = if at == 0 { "poison".to_owned() } else { format!("%v{}", at - 1) };
        body += &format!("  %v{at} = insertelement <4 x float> {from}, float {lane}, i64 {at}\n");
    }
    let text = format!(
        "{layout}define void @f(ptr %p, float %a, float %b, float %c, float %d) {{\n{body}  \
         store <4 x float> %v3, ptr %p, align 16\n  ret void\n}}\n"
    );
    let module = llrm_mir::parse::module(&text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let named = |name: &str| {
        done.body.insns().iter().filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some(name))).count()
    };
    (named("unpcklps"), named("unpcklpd"), named("movaps"))
}

/// A shuffle of two `<4 x i32>` or `<2 x i64>` that interleaves their low or
/// high lanes was expanded to its lanes through the stack (eight moves and a
/// reload); `lowerShuffleWithUNPCK` makes it one `punpck{l,h}{dq,qdq}`. A mask
/// that pairs its lanes is the wider shuffle first (`<0,1,4,5>` of words is
/// `punpcklqdq`).
#[test]
fn an_m64_unpack_mask_of_two_inputs_is_one_punpck_not_the_stack() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let cases: [(&str, &str, &str); 4] = [
        ("<4 x i32>", "<i32 0, i32 4, i32 1, i32 5>", "punpckldq"),
        ("<4 x i32>", "<i32 2, i32 6, i32 3, i32 7>", "punpckhdq"),
        ("<2 x i64>", "<i32 0, i32 2>", "punpcklqdq"),
        ("<8 x i16>", "<i32 0, i32 1, i32 2, i32 3, i32 8, i32 9, i32 10, i32 11>", "punpcklqdq"),
    ];
    for (ty, mask, opcode) in cases {
        let text = format!(
            "{layout}define void @f(ptr %p, ptr %q) {{\n  %a = load {ty}, ptr %q, align 16\n  \
             %r = getelementptr {ty}, ptr %q, i64 1\n  %b = load {ty}, ptr %r, align 16\n  \
             %s = shufflevector {ty} %a, {ty} %b, <{n} x i32> {mask}\n  store {ty} %s, ptr %p, align 16\n  ret void\n}}\n",
            n = mask.matches("i32").count()
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let named = |name: &str| {
            done.body
                .insns()
                .iter()
                .filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some(name)))
                .count()
        };
        assert_eq!(named(opcode), 1, "{ty} {mask}");
        assert!(done.body.insns().len() <= 6, "{ty} {mask}: {} instructions", done.body.insns().len());
    }
}

/// A shuffle of one `<4 x i32>` or `<2 x i64>` (a reversal, the lanes of a
/// pair swapped) was expanded to its lanes through the stack; `PSHUFD` is one
/// instruction, with the immediate `getV4X86ShuffleImm` makes (`{0,0,1,1}` for
/// a mask that fits it with an undef lane).
#[test]
fn an_m64_one_input_shuffle_of_dwords_is_one_pshufd_not_the_stack() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let cases: [(&str, &str); 3] = [
        ("<4 x i32>", "<i32 3, i32 2, i32 1, i32 0>"),
        ("<2 x i64>", "<i32 1, i32 0>"),
        ("<4 x i32>", "<i32 0, i32 0, i32 undef, i32 1>"),
    ];
    for (ty, mask) in cases {
        let text = format!(
            "{layout}define void @f(ptr %p, ptr %q) {{\n  %a = load {ty}, ptr %q, align 16\n  \
             %s = shufflevector {ty} %a, {ty} poison, <{n} x i32> {mask}\n  store {ty} %s, ptr %p, align 16\n  ret void\n}}\n",
            n = mask.matches("i32").count()
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let named = |name: &str| {
            done.body
                .insns()
                .iter()
                .filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some(name)))
                .count()
        };
        assert_eq!(named("pshufd"), 1, "{ty} {mask}");
        assert!(done.body.insns().len() <= 5, "{ty} {mask}: {} instructions", done.body.insns().len());
    }
}

/// A shuffle taking two lanes of each `<4 x i32>` in no unpack order was
/// expanded to its lanes through the stack; `lowerShuffleWithSHUFPS` is one
/// `shufps`.
#[test]
fn an_m64_two_lanes_of_each_input_is_one_shufps_not_the_stack() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    for mask in ["<i32 1, i32 0, i32 6, i32 7>", "<i32 6, i32 7, i32 1, i32 0>"] {
        let text = format!(
            "{layout}define void @f(ptr %p, ptr %q) {{\n  %a = load <4 x i32>, ptr %q, align 16\n  \
             %r = getelementptr <4 x i32>, ptr %q, i64 1\n  %b = load <4 x i32>, ptr %r, align 16\n  \
             %s = shufflevector <4 x i32> %a, <4 x i32> %b, <4 x i32> {mask}\n  \
             store <4 x i32> %s, ptr %p, align 16\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let named = |name: &str| {
            done.body
                .insns()
                .iter()
                .filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some(name)))
                .count()
        };
        assert_eq!(named("shufps"), 1, "{mask}");
        assert!(done.body.insns().len() <= 6, "{mask}: {} instructions", done.body.insns().len());
    }
}

/// `insertelement` at a variable index was refused ("an insertelement at a
/// variable index"), so a vector filled lane by lane in a loop did not compile.
/// The pin spills the vector, stores the lane at the clamped, scaled index and
/// reloads (`ExpandInsertToVectorThroughStack`): an `and` of the index and a
/// store of the lane, between a store and a load of the vector.
#[test]
fn an_m64_insertelement_at_a_variable_index_goes_through_the_stack() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let text = format!(
        "{layout}define void @f(ptr %p, ptr %q, i32 %x, i64 %i) {{\n  \
         %v = load <4 x i32>, ptr %q, align 16\n  %r = insertelement <4 x i32> %v, i32 %x, i64 %i\n  store <4 x i32> %r, ptr %p, align 16\n  ret void\n}}\n"
    );
    let module = llrm_mir::parse::module(&text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("a variable index is selected");
    let named = |name: &str| {
        done.body.insns().iter().filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some(name))).count()
    };
    assert!(named("and") >= 1, "the index is clamped into the vector");
}

/// `extractelement` at a variable index was refused too. The pin spills the
/// vector and loads the lane at the clamped, scaled index
/// (`ExpandExtractFromVectorThroughStack`).
#[test]
fn an_m64_extractelement_at_a_variable_index_goes_through_the_stack() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let text = format!(
        "{layout}define i32 @f(ptr %q, i64 %i) {{\n  %v = load <4 x i32>, ptr %q, align 16\n  \
         %r = extractelement <4 x i32> %v, i64 %i\n  ret i32 %r\n}}\n"
    );
    let module = llrm_mir::parse::module(&text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("a variable index is selected");
    let named = |name: &str| {
        done.body.insns().iter().filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some(name))).count()
    };
    assert!(named("and") >= 1, "the index is clamped into the vector");
}

/// A constant 4000-byte `memcpy` at -O2 was a call (gcc's table: 257..8192
/// bytes is `rep movsq`, and `perf` counts it as one instruction against the
/// library's 190: scroll O2 +163 instructions a round).
#[test]
fn an_m64_constant_memcpy_up_to_8192_bytes_is_rep_movsq_at_o2() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let names = |bytes: u32| -> Vec<String> {
        let text = format!(
            "{layout}declare void @llvm.memcpy.p0.p0.i64(ptr, ptr, i64, i1)\n\
             define void @f(ptr align 16 %d, ptr align 16 %s) {{\n  \
             call void @llvm.memcpy.p0.p0.i64(ptr align 16 %d, ptr align 16 %s, i64 {bytes}, i1 false)\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[("memcpy".to_string(), 0, "memcpy".to_string())])
            .expect("selected");
        let insns = done.body.insns();
        insns.iter().filter_map(|i| i.what.as_ref().and_then(|w| w.name.as_deref()).map(str::to_string)).collect()
    };
    let small = names(4000);
    assert!(small.iter().any(|n| n.starts_with("movs")), "{small:?}");
    assert!(!small.iter().any(|n| n == "call"), "{small:?}");
    // Past 8192 bytes gcc calls `memcpy` too.
    let large = names(9000);
    assert!(large.iter().any(|n| n == "call"), "{large:?}");
}

/// A constant vector stored to memory (`store <2 x i8> <35, 0>`, `store <2 x
/// i32> <-1, -1>`) was a constant-pool load and a store, plus the pool bytes in
/// `.rodata` (QB: 110 pool loads against the pin's 36). Type legalization
/// widens the store to a scalar store of a bitcast `BUILD_VECTOR`; the pin's
/// `visitBITCAST` folds that to a wider-lane constant, so the store is one
/// immediate `mov` and the pool stays empty.
#[test]
fn a_constant_vector_store_is_an_immediate_store_not_a_pool_load() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
define void @f(ptr %p, ptr %q) optsize {
  store <2 x i8> <i8 35, i8 0>, ptr %p, align 8
  store <2 x i32> <i32 -1, i32 -1>, ptr %q, align 4
  ret void
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let pool = &mut crate::backend::constpool::Pool::new(module.globals.len() as i64);
    let done = super::dag_function::selected_in_pool(&module, "f", &llrm_x86_m64::M64, cpu, &[], None, pool)
        .expect("selected");
    assert_eq!(pool.entries().count(), 0, "a constant vector went to the pool");
    let names: Vec<String> =
        done.body.insns().iter().filter_map(|i| i.what.as_ref()?.name.as_deref().map(str::to_owned)).collect();
    assert_eq!(names.iter().filter(|n| n.starts_with("mov")).count(), 2, "two immediate stores: {names:?}");
}

/// `llvm.rint` of an SSE value was selected as the x87's `frndint` and refused
/// at every level ("floating instruction has no conversion rule"). It is the C
/// library's `rint`/`rintf` (the pin without SSE4.1); an `x86_fp80` keeps
/// `frndint`.
#[test]
fn an_m64_rint_of_an_sse_value_is_the_library_call() {
    let names = |ty: &str, kind: &str| -> Vec<String> {
        let text = format!(
            "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
define {ty} @f({ty} %x) {{
  %r = call {ty} @llvm.rint.{kind}({ty} %x)
  ret {ty} %r
}}
declare {ty} @llvm.rint.{kind}({ty})
"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{ty}: {}", why.0));
        done.body.insns().iter().filter_map(|i| i.what.as_ref()?.name.as_deref().map(str::to_owned)).collect()
    };
    for (ty, kind) in [("double", "f64"), ("float", "f32")] {
        let made = names(ty, kind);
        assert!(!made.iter().any(|one| one == "frndint"), "{ty}: {made:?}");
        assert!(made.iter().any(|one| one == "call" || one == "jmp"), "{ty}: {made:?}");
    }
    let wide = names("x86_fp80", "f80");
    assert!(wide.iter().any(|one| one == "frndint"), "{wide:?}");
}

/// `sdiv`/`udiv <4 x i32>` by a splat was refused ("CannotSelect(MulHS)": SSE2
/// has no vector high multiply, and the divide-by-constant combine took the
/// node as legal), so no loop dividing by a constant could be vectorized. The
/// pin's `LowerMULH` is `pmuludq` of the even and of the odd lanes, the high
/// halves shuffled back, and for a signed divide the SSE2 fixup `pcmpgtd`,
/// `pand`, `psubd`. Counts are the pin's `llc -O2` for divides by 10.
#[test]
fn an_m64_v4i32_divide_by_a_constant_is_the_pins_pmuludq_ladder() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let counts = |op: &str| -> Vec<(&'static str, usize)> {
        let text = format!(
            "{layout}define void @f(ptr %p) {{\n  %a = load <4 x i32>, ptr %p, align 16\n  \
             %r = {op} <4 x i32> %a, <i32 10, i32 10, i32 10, i32 10>\n  \
             store <4 x i32> %r, ptr %p, align 16\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let insns = done.body.insns();
        let named = |name: &str| {
            insns.iter().filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some(name))).count()
        };
        ["pmuludq", "pshufd", "punpckldq", "pcmpgtd", "pand", "psubd", "psrld", "psrad", "paddd"]
            .into_iter()
            .map(|name| (name, named(name)))
            .collect()
    };
    assert_eq!(
        counts("sdiv"),
        [
            ("pmuludq", 2),
            ("pshufd", 3),
            ("punpckldq", 1),
            ("pcmpgtd", 1),
            ("pand", 1),
            ("psubd", 1),
            ("psrld", 1),
            ("psrad", 1),
            ("paddd", 1)
        ],
        "sdiv"
    );
    assert_eq!(
        counts("udiv"),
        [
            ("pmuludq", 2),
            ("pshufd", 3),
            ("punpckldq", 1),
            ("pcmpgtd", 0),
            ("pand", 0),
            ("psubd", 0),
            ("psrld", 1),
            ("psrad", 0),
            ("paddd", 0)
        ],
        "udiv"
    );
}

/// `x = load p; ...; store x, p` with only a store to another array between
/// kept a `movzwl`/`mov` pair at m64 (particle -O2, +2 instructions a tail
/// element): `visitSTORE` drops a store of a load of the same address.
#[test]
fn an_m64_store_of_the_value_just_loaded_from_the_same_address_is_dropped() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
@p = global i16 0
@q = global i16 0
define void @f() {
  %x = load i16, ptr @p
  %y = load i16, ptr @q
  %z = add i16 %y, 1
  store i16 %z, ptr @q
  store i16 %x, ptr @p
  ret void
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let names: Vec<String> =
        done.body.insns().iter().filter_map(|i| i.what.as_ref()?.name.as_deref().map(str::to_owned)).collect();
    assert!(!names.iter().any(|n| n.starts_with("mov")), "a load and store of @p are left: {names:?}");
}

/// The divide and remainder of a vector are done a lane at a time: of a
/// register-wide vector the action expands, of a narrower one the widening
/// divides only its own lanes (an undefined lane would trap). They were
/// `CannotSelect("SDiv")` and `Unsupported("widen integer division")`.
#[test]
fn an_m64_vector_divide_or_remainder_is_done_lane_by_lane() {
    for ty in ["<4 x i32>", "<8 x i16>", "<16 x i8>", "<2 x i64>", "<2 x i16>", "<4 x i8>", "<2 x i32>"] {
        for op in ["sdiv", "udiv", "srem", "urem"] {
            let text = format!(
                "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
define void @f(ptr %p, ptr %q) {{
  %a = load {ty}, ptr %p, align 16
  %b = load {ty}, ptr %q, align 16
  %c = {op} {ty} %a, %b
  store {ty} %c, ptr %p, align 16
  ret void
}}
"
            );
            let module = llrm_mir::parse::module(&text).expect("parses");
            let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
            selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{op} {ty}: {why:?}"));
        }
    }
}

/// The counts, the byte swap, the bit reversal and the absolute value of a
/// vector have no SSE2 form: each lane is done as a scalar, at a register's
/// width, narrower (widened) and wider (split). They were
/// `CannotSelect("CtPop")` and the like, `Unsupported("widen result")` and
/// `Unsupported("split result")`.
#[test]
fn an_m64_vector_count_swap_reversal_or_abs_is_done_lane_by_lane() {
    for (ty, short) in [
        ("<4 x i32>", "v4i32"),
        ("<8 x i16>", "v8i16"),
        ("<16 x i8>", "v16i8"),
        ("<2 x i64>", "v2i64"),
        ("<2 x i16>", "v2i16"),
        ("<4 x i8>", "v4i8"),
        ("<2 x i32>", "v2i32"),
        ("<8 x i32>", "v8i32"),
    ] {
        for (op, extra) in [
            ("ctpop", ""),
            ("bswap", ""),
            ("bitreverse", ""),
            ("ctlz", ", i1 false"),
            ("ctlz", ", i1 true"),
            ("cttz", ", i1 false"),
            ("cttz", ", i1 true"),
            ("abs", ", i1 false"),
            ("abs", ", i1 true"),
        ] {
            if op == "bswap" && ty.ends_with("i8>") {
                continue;
            }
            let declare = if extra.is_empty() { format!("{ty})") } else { format!("{ty}, i1)") };
            let text = format!(
                "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
declare {ty} @llvm.{op}.{short}({declare}
define void @f(ptr %p, ptr %q) {{
  %a = load {ty}, ptr %p, align 16
  %c = call {ty} @llvm.{op}.{short}({ty} %a{extra})
  store {ty} %c, ptr %q, align 16
  ret void
}}
"
            );
            let module = llrm_mir::parse::module(&text).expect("parses");
            let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
            selected(&module, "f", &llrm_x86_m64::M64, cpu, &[])
                .unwrap_or_else(|why| panic!("{op}{extra} {ty}: {why:?}"));
        }
    }
}

/// SSE2 has the byte minimum and maximum unsigned and the word ones signed;
/// the other types are a compare and a select, and a vector narrower or wider
/// than a register is widened or split first. They were `CannotSelect("SMin")`
/// and the like.
#[test]
fn an_m64_vector_minimum_or_maximum_is_selected_at_every_type() {
    for (ty, short) in [
        ("<16 x i8>", "v16i8"),
        ("<8 x i16>", "v8i16"),
        ("<4 x i32>", "v4i32"),
        ("<2 x i16>", "v2i16"),
        ("<4 x i8>", "v4i8"),
        ("<2 x i32>", "v2i32"),
        ("<8 x i32>", "v8i32"),
        ("<16 x i16>", "v16i16"),
    ] {
        for op in ["smin", "smax", "umin", "umax"] {
            let text = format!(
                "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
declare {ty} @llvm.{op}.{short}({ty}, {ty})
define void @f(ptr %p, ptr %q) {{
  %a = load {ty}, ptr %p, align 16
  %b = load {ty}, ptr %q, align 16
  %c = call {ty} @llvm.{op}.{short}({ty} %a, {ty} %b)
  store {ty} %c, ptr %q, align 16
  ret void
}}
"
            );
            let module = llrm_mir::parse::module(&text).expect("parses");
            let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
            selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{op} {ty}: {why:?}"));
        }
    }
}

/// SSE2 has the saturating byte and word arithmetic (`paddusb`, `psubsw`...),
/// and its load-folded forms; every other type is `expandAddSubSat`, after a
/// narrower or wider vector is widened or split. They were
/// `Emit(Unmapped("PADDUSWrm"))`, `CannotSelect("UAddSat")` and
/// `Unsupported("widen result")`.
#[test]
fn an_m64_vector_saturating_arithmetic_is_selected_at_every_type() {
    for (ty, short) in [
        ("<16 x i8>", "v16i8"),
        ("<8 x i16>", "v8i16"),
        ("<4 x i32>", "v4i32"),
        ("<2 x i16>", "v2i16"),
        ("<4 x i8>", "v4i8"),
        ("<2 x i32>", "v2i32"),
        ("<8 x i32>", "v8i32"),
        ("<16 x i16>", "v16i16"),
    ] {
        for op in ["uadd.sat", "sadd.sat", "usub.sat", "ssub.sat"] {
            let text = format!(
                "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
declare {ty} @llvm.{op}.{short}({ty}, {ty})
define void @f(ptr %p, ptr %q) {{
  %a = load {ty}, ptr %p, align 16
  %b = load {ty}, ptr %q, align 16
  %c = call {ty} @llvm.{op}.{short}({ty} %a, {ty} %b)
  store {ty} %c, ptr %q, align 16
  ret void
}}
"
            );
            let module = llrm_mir::parse::module(&text).expect("parses");
            let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
            selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{op} {ty}: {why:?}"));
        }
    }
}

/// A `<4 x i16>` carried across blocks sits in an xmm register of eight lanes.
/// The copy to it was an any-extend and the copy back a truncate between
/// vectors of different lane counts: `zext (trunc x)` folded to an any-extend
/// of the wide register and the function was `CannotSelect("AnyExtend")`.
#[test]
fn an_m64_widened_vector_carried_across_blocks_can_be_extended() {
    for extend in ["zext", "sext"] {
        let text = format!(
            "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
define void @f(ptr %p, ptr %q, i1 %n) {{
entry:
  %a = load <4 x i16>, ptr %p, align 2
  br i1 %n, label %b, label %m
b:
  %c = load <4 x i16>, ptr %q, align 2
  br label %m
m:
  %v = phi <4 x i16> [ %a, %entry ], [ %c, %b ]
  %z = {extend} <4 x i16> %v to <4 x i32>
  store <4 x i32> %z, ptr %q, align 16
  ret void
}}
"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).unwrap_or_else(|why| panic!("{extend}: {why:?}"));
    }
}

/// A vector of 3, 5, 6, 7 or 10 lanes widens to a power of two: `<6 x i8>`
/// stopped at `Unsupported { op: Load, "widen load" }` and so did every vector
/// that widens past a register (`<5 x i32>`, `<3 x double>`), in the load or
/// the store. The stores write exactly the vector's bytes.
#[test]
fn an_m64_vector_of_odd_lanes_is_loaded_and_stored_in_its_own_bytes() {
    use crate::model::ir::Loc;
    let cases = [
        ("i8", 6, 8),
        ("i8", 10, 1),
        ("i16", 5, 16),
        ("i16", 10, 4),
        ("i16", 12, 1),
        ("i32", 3, 16),
        ("i32", 5, 4),
        ("i32", 6, 16),
        ("i32", 7, 1),
        ("i32", 10, 4),
        ("i64", 3, 8),
        ("i64", 5, 1),
        ("float", 5, 4),
        ("float", 7, 16),
        ("double", 3, 8),
        ("double", 5, 16),
    ];
    for (ty, lanes, align) in cases {
        let bytes = lanes
            * match ty {
                "i8" => 1,
                "i16" => 2,
                "i32" | "float" => 4,
                _ => 8,
            };
        let text = format!(
            "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
define void @f(ptr %p, ptr %q) {{
entry:
  %v = load <{lanes} x {ty}>, ptr %p, align {align}
  store <{lanes} x {ty}> %v, ptr %q, align {align}
  ret void
}}
"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[])
            .unwrap_or_else(|e| panic!("<{lanes} x {ty}> align {align}: {e:?}"));
        let stored: u32 = done
            .body
            .insns()
            .iter()
            .filter_map(|i| i.what.as_ref())
            .filter_map(|w| match w.dests.first() {
                Some(Loc::Mem(cell)) if cell.base.is_some() => Some(u32::from(cell.width)),
                _ => None,
            })
            .sum();
        assert_eq!(stored, bytes, "<{lanes} x {ty}> align {align}");
    }
}

/// A bit-cast vector load with a later store stayed a load and a cast, so the
/// shuffle reading it took a register: the load's chain users counted as
/// uses. Pin llc: `pshufd xmm0, [rsi], 27`.
#[test]
fn an_m64_bit_cast_load_folds_into_its_shuffle() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n\
        define void @f(ptr %p, ptr %q) {\n  %a = load <2 x i64>, ptr %q, align 16\n  \
        %c = bitcast <2 x i64> %a to <4 x i32>\n  \
        %s = shufflevector <4 x i32> %c, <4 x i32> undef, <4 x i32> <i32 3, i32 2, i32 1, i32 0>\n  \
        store <4 x i32> %s, ptr %p, align 16\n  ret void\n}\n";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
    assert_eq!(names.iter().filter(|&&n| n.starts_with("mov")).count(), 1, "{names:?}");
}

/// Word and byte shuffles of two inputs went lane by lane through the stack.
/// Expected opcodes: pin llc (d1106deb71cc, x86_64) of each mask.
#[test]
fn an_m64_unpack_or_in_place_blend_of_words_and_bytes_stays_in_registers() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let cases: [(&str, [i32; 16], usize, &str); 5] = [
        ("<8 x i16>", [0, 9, 2, 11, 4, 5, 14, 7, 0, 0, 0, 0, 0, 0, 0, 0], 8, "pandn"),
        ("<16 x i8>", [16, 17, 18, 3, 4, 5, 6, 7, 8, 9, 10, 27, 28, 29, 30, 31], 16, "pandn"),
        ("<16 x i8>", [0, 16, 1, 17, 2, 18, 3, 19, 4, 20, 5, 21, 6, 22, 7, 23], 16, "punpcklbw"),
        ("<8 x i16>", [0, 8, 1, 9, 2, 10, 3, 11, 0, 0, 0, 0, 0, 0, 0, 0], 8, "punpcklwd"),
        ("<16 x i8>", [0, 1, 16, 17, 2, 3, 18, 19, 4, 5, 20, 21, 6, 7, 22, 23], 16, "punpcklwd"),
    ];
    for (ty, mask, lanes, opcode) in cases {
        let mask = mask[..lanes].iter().map(|at| format!("i32 {at}")).collect::<Vec<_>>().join(", ");
        let text = format!(
            "{layout}define void @f(ptr %p, ptr %q) {{\n  %a = load {ty}, ptr %q, align 16\n  \
             %r = getelementptr {ty}, ptr %q, i64 1\n  %b = load {ty}, ptr %r, align 16\n  \
             %s = shufflevector {ty} %a, {ty} %b, <{lanes} x i32> <{mask}>\n  store {ty} %s, ptr %p, align 16\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let named = |name: &str| {
            done.body
                .insns()
                .iter()
                .filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some(name)))
                .count()
        };
        assert_eq!(named(opcode), 1, "{ty} {mask}");
        assert!(done.body.insns().len() <= 9, "{ty} {mask}: {} instructions", done.body.insns().len());
    }
}

/// A word or byte permute went through the stack or a general register lane by
/// lane: any single input, a two-input mask with no unpack, a half of the byte
/// pack that reads one input but carries two, and a word mask whose wider form
/// nothing claims.
#[test]
fn an_m64_word_or_byte_permute_stays_in_vector_registers() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let cases: [(&str, &[i32], usize); 6] = [
        ("<8 x i16>", &[3, 2, 1, 0, 4, 5, 6, 7], 4),
        ("<8 x i16>", &[7, 6, 5, 4, 3, 2, 1, 0], 7),
        ("<16 x i8>", &[1, 0, 3, 2, 5, 4, 7, 6, 9, 8, 11, 10, 13, 12, 15, 14], 8),
        ("<16 x i8>", &[0, 1, 2, 3, 4, 5, 6, 7, 12, 10, 13, 14, 14, 14, 15, 11], 22),
        ("<8 x i16>", &[10, 1, 2, 2, 14, 7, 6, 7], 14),
        ("<8 x i16>", &[8, 1, 2, 11, 12, 5, 14, 7], 10),
    ];
    for (ty, mask, most) in cases {
        let lanes = mask.len();
        let mask = mask.iter().map(|at| format!("i32 {at}")).collect::<Vec<_>>().join(", ");
        let text = format!(
            "{layout}define void @f(ptr %p, ptr %q) {{\n  %a = load {ty}, ptr %q, align 16\n  \
             %r = getelementptr {ty}, ptr %q, i64 1\n  %b = load {ty}, ptr %r, align 16\n  \
             %s = shufflevector {ty} %a, {ty} %b, <{lanes} x i32> <{mask}>\n  store {ty} %s, ptr %p, align 16\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let named = |name: &str| {
            done.body
                .insns()
                .iter()
                .filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some(name)))
                .count()
        };
        assert_eq!(named("movd"), 0, "{ty} {mask}");
        assert!(done.body.insns().len() <= most, "{ty} {mask}: {} instructions", done.body.insns().len());
    }
}

/// The word permute plan gives `pshufd`, `pshuflw`, `pshufhw` for this mask;
/// the first two are one `pshufd` (pin llc: `pshufd`, `pshufhw`).
#[test]
fn an_m64_chain_of_one_input_shuffles_is_composed() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let text = format!(
        "{layout}define void @f(ptr %p, ptr %q) {{\n  %a = load <8 x i16>, ptr %q, align 16\n  \
         %s = shufflevector <8 x i16> %a, <8 x i16> undef, <8 x i32> <i32 6, i32 7, i32 6, i32 7, i32 7, i32 4, i32 7, i32 6>\n  \
         store <8 x i16> %s, ptr %p, align 16\n  ret void\n}}\n"
    );
    let module = llrm_mir::parse::module(&text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let shuffles = done
        .body
        .insns()
        .iter()
        .filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref().is_some_and(|name| name.starts_with("pshuf"))))
        .count();
    assert_eq!(shuffles, 2);
}

/// Mixed dword masks of two inputs went lane by lane, and word masks that one
/// permute of an unpack or a blend gives paid two permutes and a three
/// instruction blend. Pin llc has no `pand` for these.
#[test]
fn an_m64_two_input_shuffle_takes_the_pins_shorter_forms() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let cases: [(&str, &[i32], usize); 5] = [
        ("<4 x i32>", &[0, 5, 2, 7], 8),
        ("<4 x i32>", &[6, 1, 0, 3], 8),
        ("<2 x i64>", &[0, 3], 8),
        ("<8 x i16>", &[1, 9, 3, 11, 5, 13, 7, 15], 12),
        ("<8 x i16>", &[9, 0, 11, 2, 13, 4, 15, 6], 12),
    ];
    for (ty, mask, most) in cases {
        let lanes = mask.len();
        let mask = mask.iter().map(|at| format!("i32 {at}")).collect::<Vec<_>>().join(", ");
        let text = format!(
            "{layout}define void @f(ptr %p, ptr %q) {{\n  %a = load {ty}, ptr %q, align 16\n  \
             %r = getelementptr {ty}, ptr %q, i64 1\n  %b = load {ty}, ptr %r, align 16\n  \
             %s = shufflevector {ty} %a, {ty} %b, <{lanes} x i32> <{mask}>\n  store {ty} %s, ptr %p, align 16\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let named = |name: &str| {
            done.body
                .insns()
                .iter()
                .filter(|i| i.what.as_ref().is_some_and(|w| w.name.as_deref() == Some(name)))
                .count()
        };
        assert_eq!(named("movd") + named("pand"), 0, "{ty} {mask}");
        assert!(done.body.insns().len() <= most, "{ty} {mask}: {} instructions", done.body.insns().len());
    }
}

/// One lane of the other input into lane 0 cost two `shufps`
/// (`memory_expansion` O3 +115 instructions). Pin llc: one `movss`
/// (`movsd`, folded as `movlps`, for the qword masks).
#[test]
fn an_m64_shuffle_replacing_the_low_lane_is_one_move() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let cases: [(&str, &[i32], &str); 4] = [
        ("<4 x i32>", &[4, 1, 2, 3], "movss_low"),
        ("<4 x i32>", &[0, 5, 6, 7], "movss_low"),
        ("<2 x i64>", &[2, 1], "movlps_low"),
        ("<2 x i64>", &[0, 3], "movlps_low"),
    ];
    for (ty, mask, name) in cases {
        let lanes = mask.len();
        let mask = mask.iter().map(|at| format!("i32 {at}")).collect::<Vec<_>>().join(", ");
        let text = format!(
            "{layout}define void @f(ptr %p, ptr %q) {{\n  %a = load {ty}, ptr %q, align 16\n  \
             %r = getelementptr {ty}, ptr %q, i64 1\n  %b = load {ty}, ptr %r, align 16\n  \
             %s = shufflevector {ty} %a, {ty} %b, <{lanes} x i32> <{mask}>\n  store {ty} %s, ptr %p, align 16\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let insns = done.body.insns();
        let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
        assert_eq!(names.iter().filter(|&&n| n == name).count(), 1, "{ty} {mask}: {names:?}");
        assert!(!names.contains(&"shufps"), "{ty} {mask}: {names:?}");
    }
}

/// Shuffles of two-input shuffles were each lowered: three unpacks to rebuild
/// an input (pin llc: none), and `shufps` plus two unpacks where it has one
/// `pshufd`.
#[test]
fn an_m64_chain_of_two_input_shuffles_is_composed() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let cases: [(&str, [&[i32]; 3], &[&str]); 2] = [
        ("<2 x i64>", [&[0, 2], &[1, 3], &[0, 2]], &[]),
        ("<4 x i32>", [&[1, 3, 5, 7], &[0, 1, 4, 5], &[0, 1, 4, 5]], &["pshufd"]),
    ];
    for (ty, masks, want) in cases {
        let lanes = masks[0].len();
        let [x, y, z] = masks.map(|mask| mask.iter().map(|at| format!("i32 {at}")).collect::<Vec<_>>().join(", "));
        let text = format!(
            "{layout}define void @f(ptr %p, ptr %q) {{\n  %a = load {ty}, ptr %q, align 16\n  \
             %g = getelementptr {ty}, ptr %q, i64 1\n  %b = load {ty}, ptr %g, align 16\n  \
             %x = shufflevector {ty} %a, {ty} %b, <{lanes} x i32> <{x}>\n  \
             %y = shufflevector {ty} %a, {ty} %b, <{lanes} x i32> <{y}>\n  \
             %z = shufflevector {ty} %x, {ty} %y, <{lanes} x i32> <{z}>\n  \
             store {ty} %z, ptr %p, align 16\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let insns = done.body.insns();
        let shuffles: Vec<&str> = insns
            .iter()
            .filter_map(|i| i.what.as_ref()?.name.as_deref())
            .filter(|name| name.starts_with("pshuf") || name.starts_with("punpck") || name.starts_with("shuf"))
            .collect();
        assert_eq!(shuffles, want, "{ty} {x} / {y} / {z}");
    }
}

/// A shuffle of two shuffles of the same vectors was lowered as three: six
/// `shufps` where the lanes are one `pshufd` of an input (pin llc).
#[test]
fn an_m64_shuffle_of_shuffles_is_merged_before_lowering() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n\
        define void @f(ptr %p, ptr %q) {\n  %a = load <4 x i32>, ptr %q, align 16\n  \
        %g = getelementptr <4 x i32>, ptr %q, i64 1\n  %b = load <4 x i32>, ptr %g, align 16\n  \
        %x = shufflevector <4 x i32> %a, <4 x i32> %b, <4 x i32> <i32 1, i32 5, i32 7, i32 4>\n  \
        %y = shufflevector <4 x i32> %a, <4 x i32> %b, <4 x i32> <i32 1, i32 4, i32 2, i32 1>\n  \
        %z = shufflevector <4 x i32> %x, <4 x i32> %y, <4 x i32> <i32 6, i32 6, i32 0, i32 7>\n  \
        store <4 x i32> %z, ptr %p, align 16\n  ret void\n}\n";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let shuffles: Vec<&str> = insns
        .iter()
        .filter_map(|i| i.what.as_ref()?.name.as_deref())
        .filter(|name| name.starts_with("pshuf") || name.starts_with("punpck") || name.starts_with("shuf"))
        .collect();
    assert_eq!(shuffles, ["pshufd"]);
}

/// A merge of two byte permutes whose last blend moves whole dwords was a
/// bit blend through a constant (`pand`, `pandn`, `por`); pin llc shuffles
/// the dwords.
#[test]
fn an_m64_merge_that_widens_blends_with_shuffles() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n\
        define void @f(ptr %p, ptr %q) {\n  %a = load <16 x i8>, ptr %q, align 16\n  \
        %g = getelementptr <16 x i8>, ptr %q, i64 1\n  %b = load <16 x i8>, ptr %g, align 16\n  \
        %s = shufflevector <16 x i8> %a, <16 x i8> %b, <16 x i32> <i32 0, i32 1, i32 2, i32 3, i32 4, i32 5, \
        i32 6, i32 7, i32 0, i32 2, i32 4, i32 6, i32 16, i32 18, i32 20, i32 22>\n  \
        store <16 x i8> %s, ptr %p, align 16\n  ret void\n}\n";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
    assert!(!names.contains(&"pandn") && !names.contains(&"por"), "{names:?}");
}

/// A word unpack whose upper shuffles read half of it kept `punpcklwd` and
/// two word permutes; with the unread lanes undefined it is a dword unpack
/// (pin llc: `punpckldq`).
#[test]
fn an_m64_shuffle_chain_drops_the_lanes_not_read() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n\
        define void @f(ptr %p, ptr %q) {\n  %a = load <8 x i16>, ptr %q, align 16\n  \
        %g = getelementptr <8 x i16>, ptr %q, i64 1\n  %b = load <8 x i16>, ptr %g, align 16\n  \
        %s = shufflevector <8 x i16> %a, <8 x i16> %b, <8 x i32> <i32 0, i32 8, i32 1, i32 9, i32 0, i32 1, i32 2, i32 3>\n  \
        store <8 x i16> %s, ptr %p, align 16\n  ret void\n}\n";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
    assert!(names.contains(&"punpckldq") && !names.contains(&"pshufhw"), "{names:?}");
}

/// A vector select with a zero arm took five instructions where the pin has one
/// `pandn` (`voices`: +2.1M executed instructions once SLP vectorized its comb
/// positions). Pin llc (d1106deb71cc, x86_64) of each function: one `pandn`,
/// no `pxor`, no `por`.
#[test]
fn an_m64_select_with_a_zero_arm_is_one_pandn() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    for body in [
        "%a = load <8 x i16>, ptr %q, align 16\n  %b = load <8 x i16>, ptr %r, align 16\n  %c = icmp eq <8 x i16> %a, %b\n  \
         %s = select <8 x i1> %c, <8 x i16> zeroinitializer, <8 x i16> %a\n  store <8 x i16> %s, ptr %p, align 16",
        "%a = load <4 x i32>, ptr %q, align 16\n  %b = load <4 x i32>, ptr %r, align 16\n  %c = icmp eq <4 x i32> %a, %b\n  \
         %t = trunc <4 x i32> %a to <4 x i16>\n  %s = select <4 x i1> %c, <4 x i16> zeroinitializer, <4 x i16> %t\n  \
         store <4 x i16> %s, ptr %p, align 8",
    ] {
        let text = format!("{layout}define void @f(ptr %p, ptr %q, ptr %r) {{\n  {body}\n  ret void\n}}\n");
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let insns = done.body.insns();
        let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
        let count = |name: &str| names.iter().filter(|&&n| n == name).count();
        assert_eq!((count("pandn"), count("pxor"), count("por")), (1, 0, 0), "{names:?}");
    }
}

/// A word lane's index into memory kept a `movzx` after the `pextrw`, which had
/// already cleared the high half. Pin llc (d1106deb71cc): `pextrw`, then the
/// load.
#[test]
fn an_m64_word_lane_used_as_an_index_is_not_extended_again() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n\
        define i32 @f(ptr %p, ptr %t) {\n  %a = load <8 x i16>, ptr %p, align 16\n  \
        %s = add <8 x i16> %a, %a\n  %e = extractelement <8 x i16> %s, i64 5\n  %i = zext i16 %e to i64\n  \
        %q = getelementptr i32, ptr %t, i64 %i\n  %v = load i32, ptr %q, align 4\n  ret i32 %v\n}\n";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
    assert!(names.contains(&"pextrw") && !names.contains(&"movzx"), "{names:?}");
}

/// A word lane was read by `pshufd`, `movd` and a shift, a seventh of what
/// `voices` lost to its vectorized comb positions. Pin llc (d1106deb71cc,
/// x86_64): one `pextrw $5` and no `pshufd` or shift.
#[test]
fn an_m64_word_lane_is_read_by_pextrw() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n\
        define i16 @f(ptr %p) {\n  %a = load <8 x i16>, ptr %p, align 16\n  \
        %s = add <8 x i16> %a, %a\n  %e = extractelement <8 x i16> %s, i64 5\n  ret i16 %e\n}\n";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
    let count = |name: &str| names.iter().filter(|&&n| n == name).count();
    assert_eq!((count("pextrw"), count("pshufd"), count("shr")), (1, 0, 0), "{names:?}");
}

/// All ones of bytes, words or quadwords had no pattern once it was kept out of
/// the constant pool: `CannotSelect("BuildVector")` in four programs.
#[test]
fn an_m64_vector_of_ones_of_any_lane_width_is_pcmpeqd() {
    for (lanes, element) in [(16, "i8"), (8, "i16"), (2, "i64")] {
        let ones = vec![format!("{element} -1"); lanes].join(", ");
        let text = format!(
            "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n\
             define void @f(ptr %p) {{\n  store <{lanes} x {element}> <{ones}>, ptr %p, align 16\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let insns = done.body.insns();
        let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
        assert_eq!(names.iter().filter(|&&n| n == "pcmpeqd").count(), 1, "{element}: {names:?}");
    }
}

/// A two-lane shuffle taking its low half from a load stopped at emit with
/// `Unmapped("MOVLPDrm")`; pin llc folds it into `movlps xmm, m64`.
#[test]
fn an_m64_low_half_taken_from_a_load_is_movlps_of_eight_bytes() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n\
        define <2 x i64> @f(<2 x i64> %x, ptr %p) {\n  %a = load <2 x i64>, ptr %p, align 16\n  \
        %s = shufflevector <2 x i64> %x, <2 x i64> %a, <2 x i32> <i32 2, i32 1>\n  ret <2 x i64> %s\n}\n";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let read: Vec<(&str, u32)> = insns
        .iter()
        .filter_map(|i| i.what.as_ref())
        .flat_map(|w| {
            w.sources
                .iter()
                .filter_map(
                    move |one| match one {
                        crate::model::ir::Loc::Mem(cell) => Some((w.name.as_deref()?, cell.width.into())),
                        _ => None,
                    },
                )
        })
        .collect();
    assert_eq!(read, [("movlps_low", 8)]);
}

/// The high double of a pair was brought down with `pshufd` to be stored with
/// `movlpd`; pin llc stores it from where it is (`movhpd`). Read by more than
/// the store, it is brought down once.
#[test]
fn an_m64_high_double_only_stored_is_movhps() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let made = |more: &str| {
        let text = format!(
            "{layout}define void @f(ptr %p, ptr %q, <2 x double> %x) {{\n  %a = fadd <2 x double> %x, %x\n  \
             %l = extractelement <2 x double> %a, i64 0\n  %h = extractelement <2 x double> %a, i64 1\n  \
             store double %l, ptr %p, align 8\n  store double %h, ptr %q, align 8\n{more}  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let insns = done.body.insns();
        let names = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref().map(str::to_owned));
        names.filter(|name| ["pshufd", "movlps", "movhps"].contains(&name.as_str())).collect::<Vec<String>>()
    };
    assert_eq!(made(""), ["movlps", "movhps"]);
    let again = "  %s = fmul double %h, %h\n  store double %s, ptr %q, align 8\n";
    assert!(!made(again).contains(&"movhps".to_owned()), "{:?}", made(again));
    // No store takes a high float from where it is: `pshufd` still.
    let float = "  %w = bitcast <2 x double> %a to <4 x float>\n  %t = extractelement <4 x float> %w, i64 3\n  \
                 store float %t, ptr %q, align 4\n";
    assert!(made(float).contains(&"pshufd".to_owned()), "{:?}", made(float));
}

/// Sixteen bytes converted to floats were taken apart lane by lane, 97
/// instructions; pin llc extends them to dwords and converts four at a time.
#[test]
fn an_m64_vector_of_bytes_to_floats_goes_through_dwords() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n\
        define void @f(ptr %p, ptr %r) {\n  %a = load <16 x i8>, ptr %p, align 16\n  \
        %c = uitofp <16 x i8> %a to <16 x float>\n  store <16 x float> %c, ptr %r, align 16\n  ret void\n}\n";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
    assert_eq!(names.iter().filter(|name| **name == "cvtdq2ps").count(), 4, "{names:?}");
    assert!(!names.contains(&"cvtsi2ss"), "{names:?}");
}

/// A shuffle of two doubles was taken apart through the stack; pin llc has one
/// instruction for each: `unpcklpd`, `unpckhpd`, `movsd` or `shufpd`.
#[test]
fn an_m64_shuffle_of_doubles_is_one_instruction() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    for (a, b, one) in [(0, 2, "unpcklpd"), (1, 3, "unpckhpd"), (2, 1, "movsd_low"), (1, 2, "shufpd"), (1, 0, "shuf")] {
        let text = format!(
            "{layout}define <2 x double> @f(<2 x double> %x, <2 x double> %y) {{\n  \
             %s = shufflevector <2 x double> %x, <2 x double> %y, <2 x i32> <i32 {a}, i32 {b}>\n  \
             ret <2 x double> %s\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let insns = done.body.insns();
        let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
        assert!(names.iter().any(|name| name.contains(one)), "<{a},{b}>: {names:?}");
        assert!(!names.contains(&"movsd_x"), "<{a},{b}> goes through the stack: {names:?}");
    }
}

/// A vector narrower than a register was extended or truncated lane by lane
/// (an interleaved loop of 44 instructions, pin llc's is 29); pin llc has
/// `punpcklwd` + `psrad` for the extension and `packuswb` for the truncation.
#[test]
fn an_m64_narrow_vector_extend_or_truncate_stays_in_a_register() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    for (from, to, op, lanes, wanted) in [
        ("i16", "i32", "sext", 2, "psrad"),
        ("i16", "i32", "zext", 2, "punpcklwd"),
        ("i16", "i8", "trunc", 4, "packuswb"),
        ("i16", "i8", "trunc", 8, "packuswb"),
        ("i32", "i8", "trunc", 4, "packuswb"),
    ] {
        let text = format!(
            "{layout}define void @f(ptr %p, ptr %r) {{\n  %a = load <{lanes} x {from}>, ptr %p\n  \
             %b = {op} <{lanes} x {from}> %a to <{lanes} x {to}>\n  \
             store <{lanes} x {to}> %b, ptr %r\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let insns = done.body.insns();
        let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
        assert!(names.iter().any(|name| name.contains(wanted)), "{op} <{lanes} x {from}> to {to}: {names:?}");
        assert!(!names.iter().any(|name| name.contains("pextr")), "{op} <{lanes} x {from}> to {to}: {names:?}");
    }
}

/// Four float vectors interleaved were blended with `pshufd` and `movsd` (37
/// instructions a loop turn, 1.13M more over the run): the combiner read a
/// float vector as an integer one. Pin llc has `shufps` alone.
#[test]
fn an_m64_two_input_float_shuffle_stays_in_the_float_domain() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let text = format!(
        "{layout}define void @f(<4 x float> %a, <4 x float> %b, <4 x float> %c, <4 x float> %d, ptr %r) {{\n  \
         %ab = shufflevector <4 x float> %a, <4 x float> %b, <8 x i32> <i32 0, i32 1, i32 2, i32 3, i32 4, i32 5, i32 6, i32 7>\n  \
         %cd = shufflevector <4 x float> %c, <4 x float> %d, <8 x i32> <i32 0, i32 1, i32 2, i32 3, i32 4, i32 5, i32 6, i32 7>\n  \
         %all = shufflevector <8 x float> %ab, <8 x float> %cd, <16 x i32> <i32 0, i32 1, i32 2, i32 3, i32 4, i32 5, i32 6, i32 7, i32 8, i32 9, i32 10, i32 11, i32 12, i32 13, i32 14, i32 15>\n  \
         %i = shufflevector <16 x float> %all, <16 x float> poison, <16 x i32> <i32 0, i32 4, i32 8, i32 12, i32 1, i32 5, i32 9, i32 13, i32 2, i32 6, i32 10, i32 14, i32 3, i32 7, i32 11, i32 15>\n  \
         store <16 x float> %i, ptr %r, align 16\n  ret void\n}}\n"
    );
    let module = llrm_mir::parse::module(&text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
    assert!(!names.iter().any(|name| name.contains("pshufd") || name.contains("movsd")), "{names:?}");
}

/// Bytes joined into a vector narrower than a register had no widening:
/// `jpeg_single` failed to compile ("ConcatVectors V8I8 widen result").
#[test]
fn an_m64_concatenation_narrower_than_a_register_is_selected() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    let text = format!(
        "{layout}define void @f(ptr %p, ptr %q, ptr %r) {{\n  %a = load <4 x i8>, ptr %p\n  %b = load <4 x i8>, ptr %q\n  \
         %c = shufflevector <4 x i8> %a, <4 x i8> %b, <8 x i32> <i32 0, i32 1, i32 2, i32 3, i32 4, i32 5, i32 6, i32 7>\n  \
         store <8 x i8> %c, ptr %r\n  ret void\n}}\n"
    );
    let module = llrm_mir::parse::module(&text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
    let insns = done.body.insns();
    let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
    assert!(names.iter().any(|name| name.contains("punpckldq")), "{names:?}");
    assert!(!names.iter().any(|name| name.contains("pextr")), "{names:?}");
}

/// Every third word of three registers, zero extended, was gathered into one
/// register and unpacked low and high (a `u16` three-way load: 4.85M
/// instructions, pin llc 4.23M). The pin splits the build and shuffles each
/// half alone: both unpack low.
#[test]
fn an_m64_extension_of_a_gathered_vector_builds_each_half_alone() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    for op in ["zext", "sext"] {
        let text = format!(
            "{layout}define void @f(ptr %p, ptr %r) {{\n  %w = load <24 x i16>, ptr %p, align 16\n  \
             %s = shufflevector <24 x i16> %w, <24 x i16> poison, <8 x i32> <i32 0, i32 3, i32 6, i32 9, i32 12, i32 15, i32 18, i32 21>\n  \
             %z = {op} <8 x i16> %s to <8 x i32>\n  store <8 x i32> %z, ptr %r, align 16\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let insns = done.body.insns();
        let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
        assert_eq!(names.iter().filter(|&&name| name == "punpcklwd").count(), 2, "{op}: {names:?}");
        assert!(!names.contains(&"punpckhwd"), "{op}: {names:?}");
    }
}

/// Eight bytes widened past a register were split before they were widened
/// (`punpcklbw` twice, a `pshufd`); pin llc unpacks them once and both halves
/// read it.
#[test]
fn an_m64_byte_extension_past_a_register_unpacks_the_bytes_once() {
    let layout =
        "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"\n";
    for (op, from, once) in [("zext", "i8", "punpcklbw")] {
        let text = format!(
            "{layout}define void @f(ptr %p, ptr %r) {{\n  %a = load <8 x {from}>, ptr %p\n  \
             %z = {op} <8 x {from}> %a to <8 x i32>\n  store <8 x i32> %z, ptr %r, align 16\n  ret void\n}}\n"
        );
        let module = llrm_mir::parse::module(&text).expect("parses");
        let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
        let done = selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
        let insns = done.body.insns();
        let names: Vec<&str> = insns.iter().filter_map(|i| i.what.as_ref()?.name.as_deref()).collect();
        assert_eq!(names.iter().filter(|&&name| name == once).count(), 1, "{op}: {names:?}");
    }
}

/// A loop-carried `<5 x float>` phi was refused ("vector with no register
/// class"): a value of a lane count that is no power of two crossing a block
/// has no register breakdown; the pin carries it as a register per lane.
#[test]
fn an_m64_five_lane_float_phi_is_selected() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
define float @f(i32 %n, float %a) {
entry:
  %x0 = insertelement <5 x float> poison, float %a, i64 0
  %x = shufflevector <5 x float> %x0, <5 x float> poison, <5 x i32> zeroinitializer
  br label %loop
loop:
  %i = phi i32 [ 0, %entry ], [ %j, %loop ]
  %p = phi <5 x float> [ %x, %entry ], [ %q, %loop ]
  %q = fadd <5 x float> %p, %x
  %j = add i32 %i, 1
  %c = icmp ult i32 %j, %n
  br i1 %c, label %loop, label %exit
exit:
  %r = extractelement <5 x float> %q, i64 3
  ret float %r
}
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
}

/// `llvm.log.f64`, `llvm.exp.f64` and `llvm.atan.f64` at m64 were promoted to
/// the x87 (`fln`, `fexp`, `fatan`: a result no libm gives, a sequence of
/// x87 code for one call) where the pin calls libm.
#[test]
fn an_m64_log_exp_and_atan_are_libm_calls() {
    let names = m64_names(
        "target datalayout = \"e-p:64:64-i64:64-n8:16:32:64\"
declare double @llvm.log.f64(double)
declare double @llvm.exp.f64(double)
declare double @llvm.atan.f64(double)
define double @f(double %x) {
entry:
  %a = call double @llvm.log.f64(double %x)
  %b = call double @llvm.exp.f64(double %a)
  %c = call double @llvm.atan.f64(double %b)
  ret double %c
}
",
    );
    assert!(names.iter().any(|n| n == "call"), "a call in {names:?}");
    for x87 in ["fln", "fexp", "fatan"] {
        assert!(!names.iter().any(|n| n.to_lowercase().starts_with(x87)), "no {x87} in {names:?}");
    }
}

/// A search loop over a fixed `i32` or `i16` array failed to compile at -O2
/// and -O3 (`Legalize(Unsupported VSelect v4i8 "widen select with a condition
/// of another width")`, then `ConcatVectors v16i1 "promote result"`): the
/// early-exit plan's `select <4 x i1>` of lane numbers took its mask from a
/// phi, so the mask had no compare to be rebuilt at the select's width.
#[test]
fn an_m64_select_of_lane_numbers_by_a_phi_mask_is_selected() {
    let text = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128\"
define i8 @f(<4 x i32> %a, <4 x i32> %b, <4 x i32> %c, i1 %k) {
entry:
  %m1 = icmp eq <4 x i32> %a, %b
  br i1 %k, label %x, label %y
y:
  %m2 = icmp eq <4 x i32> %a, %c
  br label %x
x:
  %m = phi <4 x i1> [ %m1, %entry ], [ %m2, %y ]
  %s = select <4 x i1> %m, <4 x i8> <i8 0, i8 1, i8 2, i8 3>, <4 x i8> <i8 -1, i8 -1, i8 -1, i8 -1>
  %r = call i8 @llvm.vector.reduce.umin.v4i8(<4 x i8> %s)
  ret i8 %r
}
declare i8 @llvm.vector.reduce.umin.v4i8(<4 x i8>)
";
    let module = llrm_mir::parse::module(text).expect("parses");
    let cpu = crate::backend::cpu::tuned_for(&llrm_x86_m64::M64, llrm_x86_m64::CPUS[0], false).expect("a cpu");
    selected(&module, "f", &llrm_x86_m64::M64, cpu, &[]).expect("selected");
}
