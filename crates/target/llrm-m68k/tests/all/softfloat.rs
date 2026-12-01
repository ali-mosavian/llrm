//! A float operation panicked the compiler (`RetCC_M68k_C names a register`):
//! the shared legalizer left `f32` and `f64` legal. A target without an FPU
//! calls the runtime, as the pin does at every CPU: `fadd double` is
//! `jsr __adddf3` with the two doubles as four words and the result in
//! `d0:d1`.

use llrm_m68k::compile::{Options, text_with};
use llrm_m68k::dagisel::hooks::Cpu;

const DATALAYOUT: &str = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16";

/// One function per class of float operation, and the routine it calls.
const CASES: &[(&str, &str, &str)] = &[
    ("define double @f(double %a, double %b) { %r = fadd double %a, %b ret double %r }", "f", "__adddf3"),
    ("define double @f(double %a, double %b) { %r = fsub double %a, %b ret double %r }", "f", "__subdf3"),
    ("define float @f(float %a, float %b) { %r = fmul float %a, %b ret float %r }", "f", "__mulsf3"),
    ("define double @f(double %a, double %b) { %r = fdiv double %a, %b ret double %r }", "f", "__divdf3"),
    ("define double @f(float %a) { %r = fpext float %a to double ret double %r }", "f", "__extendsfdf2"),
    ("define float @f(double %a) { %r = fptrunc double %a to float ret float %r }", "f", "__truncdfsf2"),
    ("define float @f(i32 %a) { %r = sitofp i32 %a to float ret float %r }", "f", "__floatsisf"),
    ("define double @f(i32 %a) { %r = uitofp i32 %a to double ret double %r }", "f", "__floatunsidf"),
    ("define double @f(i16 %a) { %r = sitofp i16 %a to double ret double %r }", "f", "__floatsidf"),
    ("define i32 @f(double %a) { %r = fptosi double %a to i32 ret i32 %r }", "f", "__fixdfsi"),
    ("define i32 @f(float %a) { %r = fptoui float %a to i32 ret i32 %r }", "f", "__fixunssfsi"),
    ("define i64 @f(double %a) { %r = fptosi double %a to i64 ret i64 %r }", "f", "__fixdfdi"),
    ("define i64 @f(float %a) { %r = fptoui float %a to i64 ret i64 %r }", "f", "__fixunssfdi"),
    ("define double @f(i64 %a) { %r = sitofp i64 %a to double ret double %r }", "f", "__floatdidf"),
    (
        "define i32 @f(double %a, double %b) { %c = fcmp olt double %a, %b %r = zext i1 %c to i32 ret i32 %r }",
        "f",
        "__ledf2",
    ),
    (
        "define i32 @f(float %a, float %b) { %c = fcmp ugt float %a, %b %r = zext i1 %c to i32 ret i32 %r }",
        "f",
        "__lesf2",
    ),
    ("define double @f(double %a) { %r = fadd double %a, 1.5 ret double %r }", "f", "__adddf3"),
];

fn text(
    ir: &str,
    name: &str,
    cpu: Cpu,
) -> Result<String, String> {
    let module = llrm_mir::parse::module(&format!("target datalayout = \"{DATALAYOUT}\"\n{ir}")).expect("parses");
    text_with(&module, name, cpu, Options::default())
}

#[test]
fn every_float_operation_is_a_call_of_the_runtime() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        for (ir, name, routine) in CASES {
            let out = text(ir, name, cpu).unwrap_or_else(|error| panic!("{cpu:?} {ir}: {error}"));
            assert!(out.contains(&format!("jsr\t{routine}")), "{cpu:?} {ir}: no call of {routine}:\n{out}");
        }
    }
}

/// A double argument is two words, the high one first, and a double result is
/// the high word in `d0`.
#[test]
fn a_double_is_its_high_word_first() {
    let out = text("define double @f(double %a) { ret double %a }", "f", Cpu::M68020).expect("compiles");
    assert!(out.contains("move.l\t(4,%sp), %d0") && out.contains("move.l\t(8,%sp), %d1"), "{out}");
}

/// A float live across blocks (a loop's accumulator, a phi) panicked the
/// compiler: `CopyToReg` of an `f64` was not softened. It travels in the
/// registers of the integer of its width and the add is still the call.
#[test]
fn a_float_live_across_blocks_is_carried_as_integer_registers() {
    let ir = "define double @f(ptr %p, i32 %n) {
entry:
  br label %loop
loop:
  %i = phi i32 [0, %entry], [%i1, %loop]
  %acc = phi double [0.0, %entry], [%acc1, %loop]
  %q = getelementptr double, ptr %p, i32 %i
  %v = load double, ptr %q
  %acc1 = fadd double %acc, %v
  %i1 = add i32 %i, 1
  %c = icmp slt i32 %i1, %n
  br i1 %c, label %loop, label %done
done:
  ret double %acc1
}";
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let out = text(ir, "f", cpu).unwrap_or_else(|error| panic!("{cpu:?}: {error}"));
        assert!(out.contains("jsr\t__adddf3"), "{cpu:?}: no call of __adddf3:\n{out}");
    }
}

/// A `float` extended to `x86_fp80` panicked the compiler (`RetCC_M68k_C has a
/// register for every result`, call.rs): the routine's 10-byte result has no
/// register. It is gcc's now: `__extendsfxf2` writes the 12-byte image through
/// the buffer the caller's `%a1` names. The constrained form is refused, not a
/// crash.
#[test]
fn a_long_double_result_goes_through_the_buffer() {
    let ir = "define x86_fp80 @f(float %a) { %r = fpext float %a to x86_fp80 ret x86_fp80 %r }";
    let out = text(ir, "f", Cpu::M68000).unwrap_or_else(|error| panic!("{ir}: {error}"));
    assert!(out.contains("jsr\t__extendsfxf2"), "{ir}:\n{out}");
    let strict = "define x86_fp80 @f(float %a) strictfp { %r = call x86_fp80 @llvm.experimental.constrained.fpext.f80.f32(float %a, metadata !\"fpexcept.strict\") strictfp ret x86_fp80 %r }\ndeclare x86_fp80 @llvm.experimental.constrained.fpext.f80.f32(float, metadata)";
    let outcome = std::panic::catch_unwind(|| text(strict, "f", Cpu::M68000));
    assert!(matches!(outcome, Ok(Err(_))), "{strict}: {outcome:?}");
}
