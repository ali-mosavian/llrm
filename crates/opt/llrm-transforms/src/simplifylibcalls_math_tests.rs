//! The floating-point arms of `SimplifyLibCalls` (`math.rs`). Each expected
//! body is what the pin's `opt -S -passes=instcombine` (LLVM d1106deb71cc)
//! prints for the same function, `declare`s and attributes as here, with the
//! pin's names (`%square`, `%fabs`) numbered and `inf` as bits as llrm prints
//! them; where instcombine folds further the test says so.

use super::SimplifyLibCalls;
use crate::testing::{parsed, printed};

const DECLARATIONS: &str = "declare double @pow(double, double)
declare double @cos(double)
declare double @cosh(double)
declare double @sin(double)
declare double @sqrt(double)
declare double @use(double)
declare double @llvm.pow.f64(double, double)
declare double @llvm.sqrt.f64(double)
declare double @llvm.fabs.f64(double)
declare double @llvm.copysign.f64(double, double)
attributes #0 = { memory(none) nounwind }
attributes #1 = { strictfp }
attributes #2 = { nobuiltin }
attributes #3 = { \"no-builtins\" }
";

/// The body of `@f` after the pass, one trimmed line per instruction.
fn run(function: &str) -> Vec<String> {
    let mut module = parsed(&format!("{DECLARATIONS}\n{function}"));
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SimplifyLibCalls::with_routines(Vec::new()));
    manager.run_module(&mut module, std::rc::Rc::new(llrm_mir::target::Neutral)).unwrap();
    let text = printed(&module);
    let start = text.find("define").expect("a definition");
    text[start..].lines().skip(2).take_while(|line| *line != "}").map(|line| line.trim().to_owned()).collect()
}

/// A `define double @f(double %x)` with `body` between `b0:` and `}`.
fn f(body: &str) -> Vec<String> {
    run(&format!("define double @f(double %x) {{\nb0:\n{body}\n}}\n"))
}

fn lines(expected: &[&str]) -> Vec<String> {
    expected.iter().map(|line| (*line).to_owned()).collect()
}

/// `cos(-x)` is `cos(x)`, with the call's flags; it stayed a call of `-x`.
#[test]
fn test_cos_of_fneg_is_cos() {
    assert_eq!(
        f("  %n = fneg double %x\n  %r = call nnan afn double @cos(double %n)\n  ret double %r"),
        lines(&["%0 = call nnan afn double @cos(double %x)", "ret double %0"])
    );
}

/// `sin(-x)` is `-sin(x)`; it stayed `sin` of `-x`.
#[test]
fn test_sin_of_fneg_is_fneg_of_sin() {
    assert_eq!(
        f("  %n = fneg double %x\n  %r = call nnan double @sin(double %n)\n  ret double %r"),
        lines(&["%0 = call nnan double @sin(double %x)", "%1 = fneg nnan double %0", "ret double %1"])
    );
}

/// `cosh(fabs(x))` is `cosh(x)`.
#[test]
fn test_cosh_of_fabs_is_cosh() {
    assert_eq!(
        f("  %n = call double @llvm.fabs.f64(double %x)\n  %r = call double @cosh(double %n)\n  ret double %r"),
        lines(&["%0 = call double @cosh(double %x)", "ret double %0"])
    );
}

/// `cos(copysign(x, y))` is `cos(x)`.
#[test]
fn test_cos_of_copysign_is_cos() {
    assert_eq!(
        run(
            "define double @f(double %x, double %y) {\nb0:\n  %n = call double @llvm.copysign.f64(double %x, double %y)\n  %r = call double @cos(double %n)\n  ret double %r\n}\n"
        ),
        lines(&["%0 = call double @cos(double %x)", "ret double %0"])
    );
}

/// `cos(-x)` where `-x` has a second user stays (`m_OneUse`).
#[test]
fn test_cos_of_fneg_with_two_users_stays() {
    let after = f(
        "  %n = fneg double %x\n  %u = call double @use(double %n)\n  %r = call double @cos(double %n)\n  ret double %r",
    );
    assert!(after.contains(&"%r = call double @cos(double %n)".to_owned()), "{after:?}");
    // With one user it is rewritten.
    let twin = f("  %n = fneg double %x\n  %r = call double @cos(double %n)\n  ret double %r");
    assert!(!twin.iter().any(|line| line.contains("fneg")), "{twin:?}");
}

#[test]
fn test_pow_of_one_is_one() {
    assert_eq!(
        f("  %r = call double @pow(double 1.0, double %x)\n  ret double %r"),
        lines(&["ret double 1.000000e+00"])
    );
}

/// `pow(x, -1.0)` is `1.0 / x`, the call's flags on the `fdiv`.
#[test]
fn test_pow_of_minus_one_is_a_reciprocal() {
    assert_eq!(
        f("  %r = call fast double @pow(double %x, double -1.0)\n  ret double %r"),
        lines(&["%0 = fdiv fast double 1.000000e+00, %x", "ret double %0"])
    );
}

#[test]
fn test_pow_of_zero_is_one() {
    assert_eq!(
        f("  %r = call double @pow(double %x, double -0.0)\n  ret double %r"),
        lines(&["ret double 1.000000e+00"])
    );
}

#[test]
fn test_pow_of_one_exponent_is_the_base() {
    assert_eq!(f("  %r = call double @pow(double %x, double 1.0)\n  ret double %r"), lines(&["ret double %x"]));
}

/// A `pow(x, 2.0)` that does not access memory is `x * x`.
#[test]
fn test_pow_of_two_without_memory_is_a_square() {
    assert_eq!(
        f("  %r = call nnan double @pow(double %x, double 2.0) #0\n  ret double %r"),
        lines(&["%0 = fmul nnan double %x, %x", "ret double %0"])
    );
}

/// `pow(x, 0.5)`: the `llvm.sqrt` intrinsic, `fabs` for a signed zero, and
/// `0xFFF0000000000000` mapped to `0x7FF0000000000000`.
#[test]
fn test_pow_of_half_is_sqrt_with_the_pins_guards() {
    assert_eq!(
        f("  %r = call double @pow(double %x, double 0.5) #0\n  ret double %r"),
        lines(&[
            "%0 = call double @llvm.sqrt.f64(double %x)",
            "%1 = call double @llvm.fabs.f64(double %0)",
            "%2 = fcmp oeq double %x, 0xFFF0000000000000",
            "%3 = select i1 %2, double 0x7FF0000000000000, double %1",
            "ret double %3"
        ])
    );
}

/// With `nsz` and `ninf` the `fabs` and the `select` go.
#[test]
fn test_pow_of_half_with_nsz_and_ninf_is_the_bare_sqrt() {
    assert_eq!(
        f("  %r = call nsz ninf double @pow(double %x, double 0.5) #0\n  ret double %r"),
        lines(&["%0 = call ninf nsz double @llvm.sqrt.f64(double %x)", "ret double %0"])
    );
}

/// `pow(x, -0.5)` is `1 / sqrt(x)` with `afn` (or `reassoc`).
#[test]
fn test_pow_of_minus_half_with_afn_is_a_reciprocal_sqrt() {
    assert_eq!(
        f("  %r = call afn nsz ninf double @pow(double %x, double -0.5) #0\n  ret double %r"),
        lines(&[
            "%0 = call ninf nsz afn double @llvm.sqrt.f64(double %x)",
            "%1 = fdiv ninf nsz afn double 1.000000e+00, %0",
            "ret double %1"
        ])
    );
}

/// `pow(x, -0.5)` without `afn` or `reassoc` stays.
#[test]
fn test_pow_of_minus_half_without_afn_stays() {
    let after = f("  %r = call double @pow(double %x, double -0.5) #0\n  ret double %r");
    assert!(after[0].contains("@pow("), "{after:?}");
    // With `afn` it is rewritten.
    let twin = f("  %r = call afn double @pow(double %x, double -0.5) #0\n  ret double %r");
    assert!(!twin.iter().any(|line| line.contains("@pow(")), "{twin:?}");
}

#[test]
fn test_llvm_pow_of_one_exponent_is_the_base() {
    assert_eq!(
        f("  %r = call double @llvm.pow.f64(double %x, double 1.0)\n  ret double %r"),
        lines(&["ret double %x"])
    );
}

#[test]
fn test_llvm_pow_of_two_is_a_square() {
    assert_eq!(
        f("  %r = call double @llvm.pow.f64(double %x, double 2.0)\n  ret double %r"),
        lines(&["%0 = fmul double %x, %x", "ret double %0"])
    );
}

#[test]
fn test_llvm_pow_of_half_is_sqrt() {
    assert_eq!(
        f("  %r = call double @llvm.pow.f64(double %x, double 0.5)\n  ret double %r"),
        lines(&[
            "%0 = call double @llvm.sqrt.f64(double %x)",
            "%1 = call double @llvm.fabs.f64(double %0)",
            "%2 = fcmp oeq double %x, 0xFFF0000000000000",
            "%3 = select i1 %2, double 0x7FF0000000000000, double %1",
            "ret double %3"
        ])
    );
}

/// `llvm.sqrt.f64(fpext x)` read only as `float` is `llvm.sqrt.f32(x)`.
/// Instcombine goes on to drop the `fpext` and the `fptrunc`.
#[test]
fn test_llvm_sqrt_of_an_extended_float_is_the_float_sqrt() {
    let after = run(
        "define float @f(float %x) {\nb0:\n  %e = fpext float %x to double\n  %s = call double @llvm.sqrt.f64(double %e)\n  %t = fptrunc double %s to float\n  ret float %t\n}\n",
    );
    assert_eq!(
        after,
        lines(&[
            "%0 = call float @llvm.sqrt.f32(float %x)",
            "%1 = fpext float %0 to double",
            "%t = fptrunc double %1 to float",
            "ret float %t"
        ])
    );
}

/// A use of the root that is not a `fptrunc` to `float` keeps the double root.
#[test]
fn test_llvm_sqrt_of_an_extended_float_with_another_user_stays() {
    let after = run(
        "define float @f(float %x) {\nb0:\n  %e = fpext float %x to double\n  %s = call double @llvm.sqrt.f64(double %e)\n  %u = call double @use(double %s)\n  %t = fptrunc double %s to float\n  ret float %t\n}\n",
    );
    assert!(after.contains(&"%s = call double @llvm.sqrt.f64(double %e)".to_owned()), "{after:?}");
    // Read only as `float`, it is `llvm.sqrt.f32`.
    let twin = run(
        "define float @f(float %x) {\nb0:\n  %e = fpext float %x to double\n  %s = call double @llvm.sqrt.f64(double %e)\n  %t = fptrunc double %s to float\n  ret float %t\n}\n",
    );
    assert!(twin.iter().any(|line| line.contains("@llvm.sqrt.f32")), "{twin:?}");
}

#[test]
fn test_sqrt_of_a_fast_square_is_fabs() {
    assert_eq!(
        f("  %m = fmul fast double %x, %x\n  %s = call fast double @llvm.sqrt.f64(double %m)\n  ret double %s"),
        lines(&["%0 = call fast double @llvm.fabs.f64(double %x)", "ret double %0"])
    );
}

#[test]
fn test_sqrt_call_of_a_fast_square_is_fabs() {
    assert_eq!(
        f("  %m = fmul fast double %x, %x\n  %s = call fast double @sqrt(double %m)\n  ret double %s"),
        lines(&["%0 = call fast double @llvm.fabs.f64(double %x)", "ret double %0"])
    );
}

#[test]
fn test_sqrt_of_a_fast_square_times_y_is_fabs_times_sqrt() {
    assert_eq!(
        run(
            "define double @f(double %x, double %y) {\nb0:\n  %m = fmul fast double %x, %x\n  %n = fmul fast double %m, %y\n  %s = call fast double @llvm.sqrt.f64(double %n)\n  ret double %s\n}\n"
        ),
        lines(&[
            "%0 = call fast double @llvm.fabs.f64(double %x)",
            "%1 = call fast double @llvm.sqrt.f64(double %y)",
            "%2 = fmul fast double %0, %1",
            "ret double %2"
        ])
    );
}

/// Without `fast` on the call the square stays.
#[test]
fn test_sqrt_of_a_square_without_fast_stays() {
    let after = f("  %m = fmul fast double %x, %x\n  %s = call double @llvm.sqrt.f64(double %m)\n  ret double %s");
    assert!(after.iter().any(|line| line.contains("@llvm.sqrt.f64")), "{after:?}");
    // With `fast` it is `fabs`.
    let twin = f("  %m = fmul fast double %x, %x\n  %s = call fast double @llvm.sqrt.f64(double %m)\n  ret double %s");
    assert!(!twin.iter().any(|line| line.contains("@llvm.sqrt.f64")), "{twin:?}");
}

/// A call in a non-C convention is never rewritten
/// (`isCallingConvCCompatible`).
#[test]
fn test_a_call_in_the_watcom_convention_stays() {
    let after = f("  %n = fneg double %x\n  %r = call cc 1002 double @cos(double %n)\n  ret double %r");
    assert!(after.iter().any(|line| line.contains("cos(double %n)")), "{after:?}");
    let after = f("  %r = call cc 1002 double @pow(double %x, double 1.0)\n  ret double %r");
    assert!(after.iter().any(|line| line.contains("@pow(")), "{after:?}");
    // The same call in the C convention is rewritten.
    let twin = f("  %n = fneg double %x\n  %r = call double @cos(double %n)\n  ret double %r");
    assert!(!twin.iter().any(|line| line.contains("fneg")), "{twin:?}");
}

/// `sysvcc` is the C convention of x86-32 Linux: its calls are rewritten.
#[test]
fn test_a_call_in_sysvcc_is_rewritten() {
    assert_eq!(
        f("  %n = fneg double %x\n  %r = call cc 1003 double @cos(double %n)\n  ret double %r"),
        lines(&["%0 = call cc 1003 double @cos(double %x)", "ret double %0"])
    );
}

/// A `strictfp` call is not optimized (`isStrictFP`).
#[test]
fn test_a_strictfp_call_stays() {
    let after = f("  %n = fneg double %x\n  %r = call double @cos(double %n) #1\n  ret double %r");
    assert!(after.iter().any(|line| line.contains("cos(double %n)")), "{after:?}");
    // The same call in the C convention is rewritten.
    let twin = f("  %n = fneg double %x\n  %r = call double @cos(double %n)\n  ret double %r");
    assert!(!twin.iter().any(|line| line.contains("fneg")), "{twin:?}");
}

/// A `nobuiltin` call is no library call.
#[test]
fn test_a_nobuiltin_call_stays() {
    let after = f("  %n = fneg double %x\n  %r = call double @cos(double %n) #2\n  ret double %r");
    assert!(after.iter().any(|line| line.contains("cos(double %n)")), "{after:?}");
    let after = f("  %r = call double @llvm.pow.f64(double %x, double 1.0) #2\n  ret double %r");
    assert!(after.iter().any(|line| line.contains("@llvm.pow.f64")), "{after:?}");
    // The same call in the C convention is rewritten.
    let twin = f("  %n = fneg double %x\n  %r = call double @cos(double %n)\n  ret double %r");
    assert!(!twin.iter().any(|line| line.contains("fneg")), "{twin:?}");
}

/// `"no-builtins"` turns off the library calls but not the intrinsics.
#[test]
fn test_no_builtins_stops_the_library_call_not_the_intrinsic() {
    let after = run(
        "define double @f(double %x) #3 {\nb0:\n  %r = call double @pow(double %x, double 1.0)\n  ret double %r\n}\n",
    );
    assert!(after.iter().any(|line| line.contains("@pow(")), "{after:?}");
    let after = run(
        "define double @f(double %x) #3 {\nb0:\n  %r = call double @llvm.pow.f64(double %x, double 1.0)\n  ret double %r\n}\n",
    );
    assert_eq!(after, lines(&["ret double %x"]));
}

/// A `pow(x, 2.0)` or `pow(x, 0.5)` that may set `errno` stays: the square and
/// the `llvm.sqrt` do not set it.
#[test]
fn test_pow_that_accesses_memory_stays() {
    let after = f("  %r = call double @pow(double %x, double 2.0)\n  ret double %r");
    assert!(after[0].contains("@pow("), "{after:?}");
    let after = f("  %r = call double @pow(double %x, double 0.5)\n  ret double %r");
    assert!(after[0].contains("@pow("), "{after:?}");
    // Without memory access both are rewritten.
    let twin = f("  %r = call double @pow(double %x, double 2.0) #0\n  ret double %r");
    assert!(!twin.iter().any(|line| line.contains("@pow(")), "{twin:?}");
}
