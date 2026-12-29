//! The floating-point arms of `SimplifyLibCalls` (`math.rs`, `pow.rs`). Each
//! expected body is what the pin's `opt -S -passes=instcombine` (LLVM
//! d1106deb71cc, `-mtriple=` the target's where a test names one) prints for
//! the same function, `declare`s and attributes as here, with the pin's names
//! (`%square`, `%fabs`) numbered and `inf` as bits as llrm prints them; where
//! instcombine folds further the test says so. The pin always has the library
//! routine it forms: the tests state the routines the compile links.

use llrm_mir::libfunc::{Availability, Darwin, Generic, LibFunc, Library, Routine};

use super::SimplifyLibCalls;
use crate::testing::{parsed, printed};

const DECLARATIONS: &str = "declare double @pow(double, double)
declare double @cos(double)
declare double @cosh(double)
declare double @sin(double)
declare double @sqrt(double)
declare double @exp(double)
declare double @exp2(double)
declare double @ldexp(double, i32)
declare double @llvm.exp2.f64(double)
declare float @powf(float, float)
declare float @exp2f(float)
declare double @__exp10(double)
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

/// A target whose library lacks `unavailable`; `darwin` is Darwin's.
#[derive(Clone, Default)]
struct Runtime {
    unavailable: Vec<LibFunc>,
    darwin: bool,
}

impl Library for Runtime {
    fn int_bits(&self) -> u32 {
        32
    }

    fn size_t_bits(&self) -> u32 {
        64
    }

    fn availability(
        &self,
        func: LibFunc,
    ) -> Availability {
        if self.unavailable.contains(&func) {
            Availability::Unavailable
        } else if self.darwin {
            Darwin { int_bits: 32, size_t_bits: 64 }.availability(func)
        } else {
            Generic::for_pointer(64).availability(func)
        }
    }
}

impl llrm_mir::target::Machine for Runtime {
    fn library(&self) -> Option<std::rc::Rc<dyn Library>> {
        Some(std::rc::Rc::new(self.clone()))
    }

    fn foreign_span(
        &self,
        a: (i64, i64),
        b: (i64, i64),
        c: i64,
    ) -> Option<(i64, i64)> {
        llrm_mir::target::Neutral.foreign_span(a, b, c)
    }

    fn spaces(&self) -> llrm_mir::spaces::Spaces {
        llrm_mir::target::Neutral.spaces()
    }

    fn costs(&self) -> llrm_mir::target::OperationCosts {
        llrm_mir::target::Neutral.costs()
    }

    fn registers(&self) -> i64 {
        0
    }

    fn call_registers(&self) -> i64 {
        0
    }

    fn address_forms(&self) -> Vec<llrm_mir::target::AddressForm> {
        llrm_mir::target::Neutral.address_forms()
    }
}

/// The routines `names`, as a hosted C library states them.
fn stated(names: &[&'static str]) -> Vec<Routine> {
    Routine::stated(names.iter().copied(), str::to_owned, 0)
}

/// The body of `@f` after the pass over `module`, one trimmed line per
/// instruction, on `target` with the `routines` the compile states.
fn run_module(
    target: std::rc::Rc<dyn llrm_mir::target::Machine>,
    routines: Vec<Routine>,
    module: &str,
) -> Vec<String> {
    let mut module = parsed(module);
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(SimplifyLibCalls::with_routines(routines));
    manager.run_module(&mut module, target).unwrap();
    let text = printed(&module);
    let start = text.find("define").expect("a definition");
    text[start..].lines().skip(2).take_while(|line| *line != "}").map(|line| line.trim().to_owned()).collect()
}

/// `run_module` of `function` after the `DECLARATIONS`.
fn run_on(
    target: std::rc::Rc<dyn llrm_mir::target::Machine>,
    routines: Vec<Routine>,
    function: &str,
) -> Vec<String> {
    run_module(target, routines, &format!("{DECLARATIONS}\n{function}"))
}

/// `run_on` the pin's default target, no routine stated.
fn run(function: &str) -> Vec<String> {
    run_on(std::rc::Rc::new(llrm_mir::target::Neutral), Vec::new(), function)
}

/// `run` with `names` stated.
fn run_stating(
    names: &[&'static str],
    function: &str,
) -> Vec<String> {
    run_on(std::rc::Rc::new(llrm_mir::target::Neutral), stated(names), function)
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

const POW_OF_EXP: &str = "define double @f(double %x, double %y) {
b0:
  %e = call fast double @exp(double %x)
  %r = call fast double @pow(double %e, double %y)
  ret double %r
}
";

/// `pow(exp(x), y)` of fast calls is `exp(x * y)`: the inner call goes and a
/// call of the stated `exp` takes its place.
#[test]
fn test_pow_of_a_fast_exp_is_one_exp_call() {
    assert_eq!(
        run_stating(&["exp"], POW_OF_EXP),
        lines(&["%0 = fmul fast double %x, %y", "%1 = call fast double @exp(double %0)", "ret double %1"])
    );
}

#[test]
fn test_pow_of_a_fast_exp2_is_one_exp2_call() {
    assert_eq!(
        run_stating(
            &["exp2"],
            "define double @f(double %x, double %y) {\nb0:\n  %e = call fast double @exp2(double %x)\n  %r = call fast double @pow(double %e, double %y)\n  ret double %r\n}\n"
        ),
        lines(&["%0 = fmul fast double %x, %y", "%1 = call fast double @exp2(double %0)", "ret double %1"])
    );
}

/// The new call is the intrinsic where the inner call does not access memory
/// (and the pow does: `errno` the pow may set is not the exp's).
#[test]
fn test_pow_of_a_memory_free_exp_is_the_intrinsic() {
    assert_eq!(
        run(
            "define double @f(double %x, double %y) {\nb0:\n  %e = call fast double @exp(double %x) #0\n  %r = call fast double @pow(double %e, double %y)\n  ret double %r\n}\n"
        ),
        lines(&["%0 = fmul fast double %x, %y", "%1 = call fast double @llvm.exp.f64(double %0)", "ret double %1"])
    );
}

/// A call that reads memory and a compile that states no `exp`: no call is
/// formed, and no `fmul` is left behind.
#[test]
fn test_pow_of_exp_without_a_stated_exp_stays() {
    let after = run(POW_OF_EXP);
    assert_eq!(after.len(), 3, "{after:?}");
    assert!(after[1].contains("@pow("), "{after:?}");
}

#[test]
fn test_pow_of_exp_stays_where_the_runtime_lacks_exp() {
    let target = std::rc::Rc::new(Runtime { unavailable: vec![LibFunc::Exp], ..Runtime::default() });
    let after = run_on(target, stated(&["exp"]), POW_OF_EXP);
    assert_eq!(after.len(), 3, "{after:?}");
}

/// The pin's guards: both calls fast, and the inner one used once.
#[test]
fn test_pow_of_exp_stays_unless_both_are_fast_and_the_exp_is_used_once() {
    let stays = |body: &str| {
        let after = run_stating(&["exp"], &format!("define double @f(double %x, double %y) {{\nb0:\n{body}\n}}\n"));
        assert!(after.iter().any(|line| line.contains("@pow(")), "{body}: {after:?}");
    };
    stays("  %e = call double @exp(double %x)\n  %r = call fast double @pow(double %e, double %y)\n  ret double %r");
    stays("  %e = call fast double @exp(double %x)\n  %r = call double @pow(double %e, double %y)\n  ret double %r");
    stays(
        "  %e = call fast double @exp(double %x)\n  %u = call double @use(double %e)\n  %r = call fast double @pow(double %e, double %y)\n  ret double %r",
    );
    // A call in the Watcom convention is no library call.
    stays(
        "  %e = call fast double @exp(double %x)\n  %r = call fast cc 1002 double @pow(double %e, double %y)\n  ret double %r",
    );
}

const POW_OF_TWO_TO_INT: &str = "define double @f(i32 %n) {
b0:
  %x = sitofp i32 %n to double
  %r = call double @pow(double 2.0, double %x)
  ret double %r
}
";

/// `pow(2.0, sitofp(n))` is `ldexp(1.0, n)`.
#[test]
fn test_pow_of_two_to_an_int_is_ldexp() {
    assert_eq!(
        run_stating(&["ldexp"], POW_OF_TWO_TO_INT),
        lines(&["%0 = call double @ldexp(double 1.000000e+00, i32 %n)", "ret double %0"])
    );
}

/// A narrower integer is widened to `int` (`sext` for `sitofp`, `zext` for
/// `uitofp`); the call's flags and tail kind go to the new one.
#[test]
fn test_pow_of_two_to_a_narrow_int_widens_it() {
    let pow = |convert: &str| {
        run_stating(
            &["ldexp"],
            &format!(
                "define double @f(i16 %n) {{\nb0:\n  %x = {convert} i16 %n to double\n  %r = tail call fast double @pow(double 2.0, double %x)\n  ret double %r\n}}\n"
            ),
        )
    };
    assert_eq!(
        pow("sitofp"),
        lines(&[
            "%0 = sext i16 %n to i32",
            "%1 = tail call fast double @ldexp(double 1.000000e+00, i32 %0)",
            "ret double %1"
        ])
    );
    assert_eq!(pow("uitofp")[0], "%0 = zext i16 %n to i32");
}

/// Where `pow` does not access memory the call is `llvm.ldexp`.
#[test]
fn test_pow_of_two_to_an_int_without_memory_is_the_intrinsic() {
    assert_eq!(
        run_stating(
            &["ldexp"],
            "define double @f(i16 %n) {\nb0:\n  %x = uitofp i16 %n to double\n  %r = tail call nnan double @pow(double 2.0, double %x) #0\n  ret double %r\n}\n"
        ),
        lines(&[
            "%0 = zext i16 %n to i32",
            "%1 = tail call nnan double @llvm.ldexp.f64.i32(double 1.000000e+00, i32 %0)",
            "ret double %1"
        ])
    );
}

/// An intrinsic lowers to a call of its routine, so the compile must state that
/// one too: `pow(8, x)` became a call of `exp2` on the 6502 and the z80, whose
/// libraries have none.
#[test]
fn test_no_intrinsic_is_formed_of_a_routine_the_compile_does_not_state() {
    // `afn` on `pow(2, n)` would make it `llvm.powi`.
    for (routine, flags, base, exponent) in
        [("exp2", "", "8.0", "%x"), ("exp2", "nnan afn", "3.0", "%x"), ("ldexp", "", "2.0", "%i")]
    {
        let function = format!(
            "define double @f(double %x, i32 %n) {{\nb0:\n  %i = sitofp i32 %n to double\n  %r = call {flags} double @pow(double {base}, double {exponent}) #0\n  ret double %r\n}}\n"
        );
        let calls_pow = |after: Vec<String>| after.iter().any(|line| line.contains("@pow("));
        assert!(calls_pow(run(&function)), "{function}");
        assert!(!calls_pow(run_stating(&[routine], &function)), "{function}");
    }
}

/// Under `no-builtins` the pin's TLI has no `exp2`, so `llvm.pow(8, x)` stays;
/// `llvm.pow(2, n)` and `llvm.exp2(n)` are `llvm.ldexp` there too.
#[test]
fn test_no_builtins_stops_the_exp2_intrinsic_not_the_ldexp_one() {
    let formed = |body: &str| {
        run_stating(
            &["exp2", "ldexp"],
            &format!("define double @f(double %x, i32 %n) #3 {{\nb0:\n  %i = sitofp i32 %n to double\n{body}\n  ret double %r\n}}\n"),
        )
        .join("\n")
    };
    assert!(formed("  %r = call double @llvm.pow.f64(double 8.0, double %x)").contains("@llvm.pow.f64("));
    let ldexp = "@llvm.ldexp.f64.i32(double 1.000000e+00, i32 %n)";
    assert!(formed("  %r = call double @llvm.pow.f64(double 2.0, double %i)").contains(ldexp));
    assert!(formed("  %r = call double @llvm.exp2.f64(double %i)").contains(ldexp));
}

/// Not the pin's answer (D11): it keeps the double root under `no-builtins`.
#[test]
fn test_no_builtins_keeps_the_float_sqrt_intrinsic() {
    let after = run(
        "define float @f(float %x) #3 {\nb0:\n  %e = fpext float %x to double\n  %s = call double @llvm.sqrt.f64(double %e)\n  %t = fptrunc double %s to float\n  ret float %t\n}\n",
    );
    assert_eq!(after[0], "%0 = call float @llvm.sqrt.f32(float %x)");
}

/// A `pow` that reads memory becomes no `ldexp` where the compile states none,
/// or the runtime has none; and no `sext` is left behind.
#[test]
fn test_pow_of_two_to_an_int_stays_without_a_stated_ldexp() {
    let function = "define double @f(i16 %n) {\nb0:\n  %x = sitofp i16 %n to double\n  %r = call double @pow(double 2.0, double %x)\n  ret double %r\n}\n";
    let after = run(function);
    assert_eq!(after.len(), 3, "{after:?}");
    assert!(after[1].contains("@pow("), "{after:?}");
    let target = std::rc::Rc::new(Runtime { unavailable: vec![LibFunc::Ldexp], ..Runtime::default() });
    let after = run_on(target, stated(&["ldexp"]), function);
    assert_eq!(after.len(), 3, "{after:?}");
}

/// A program's own `_ldexp` that returns nothing is not the library's, where
/// the target writes a symbol with `_`: the fold looked for `ldexp`, found
/// none, and stopped the compile at the call it could not form.
#[test]
fn test_pow_of_two_to_an_int_stays_where_the_module_has_another_ldexp() {
    let after = run_on(
        std::rc::Rc::new(llrm_mir::target::Neutral),
        Routine::stated(["ldexp"], |name| format!("_{name}"), 0),
        &format!("declare void @_ldexp(double, i32)\n{POW_OF_TWO_TO_INT}"),
    );
    assert!(after.iter().any(|line| line.contains("@pow(")), "{after:?}");
}

/// `uitofp` of an `int`-wide integer does not fit `int`, signed: no `ldexp`.
#[test]
fn test_pow_of_two_to_an_unsigned_int_wide_integer_stays() {
    let after = run_stating(
        &["ldexp"],
        "define double @f(i32 %n) {\nb0:\n  %x = uitofp i32 %n to double\n  %r = call double @pow(double 2.0, double %x)\n  ret double %r\n}\n",
    );
    assert!(after.iter().all(|line| !line.contains("ldexp")), "{after:?}");
}

/// The call the pass formed is the module's: a second fold finds it, as the
/// pin's `getNamedValue` does. The second `pow` stayed while the first
/// became the `ldexp` call.
#[test]
fn test_a_second_fold_finds_the_routine_the_first_declared() {
    let after = run_module(
        std::rc::Rc::new(llrm_mir::target::Neutral),
        stated(&["ldexp"]),
        "declare double @pow(double, double)
define double @f(i32 %n, i32 %m) {
b0:
  %a = sitofp i32 %n to double
  %p = call double @pow(double 2.0, double %a)
  %b = sitofp i32 %m to double
  %q = call double @pow(double 2.0, double %b)
  %r = fadd double %p, %q
  ret double %r
}
",
    );
    assert_eq!(
        after,
        lines(&[
            "%0 = call double @ldexp(double 1.000000e+00, i32 %n)",
            "%1 = call double @ldexp(double 1.000000e+00, i32 %m)",
            "%r = fadd double %0, %1",
            "ret double %r"
        ])
    );
}

/// The guards of the call: C convention only, and not under `no-builtins`.
#[test]
fn test_pow_of_two_to_an_int_stays_in_another_convention_or_under_no_builtins() {
    let call = |convention: &str, attrs: &str| {
        run_stating(
            &["ldexp"],
            &format!(
                "define double @f(i32 %n) {attrs} {{\nb0:\n  %x = sitofp i32 %n to double\n  %r = call {convention} double @pow(double 2.0, double %x)\n  ret double %r\n}}\n"
            ),
        )
    };
    assert!(call("cc 1002", "")[1].contains("@pow("));
    assert!(call("", "#3")[1].contains("@pow("));
    assert!(call("", "")[0].contains("@ldexp("));
}

/// `pow(2 ** n, x)` is `exp2(n * x)`; `pow(2 ** -n, x)` is `exp2(-n * x)`; a
/// multiplication by 1 is folded, as the pin's builder does.
#[test]
fn test_pow_of_a_power_of_two_is_exp2_of_the_product() {
    let pow = |base: &str| {
        run_stating(
            &["exp2"],
            &format!(
                "define double @f(double %x) {{\nb0:\n  %r = call double @pow(double {base}, double %x)\n  ret double %r\n}}\n"
            ),
        )
    };
    assert_eq!(
        pow("8.0"),
        lines(&["%0 = fmul double %x, 3.000000e+00", "%1 = call double @exp2(double %0)", "ret double %1"])
    );
    assert_eq!(
        pow("0.25"),
        lines(&["%0 = fmul double %x, -2.000000e+00", "%1 = call double @exp2(double %0)", "ret double %1"])
    );
    assert_eq!(pow("2.0"), lines(&["%0 = call double @exp2(double %x)", "ret double %0"]));
    // 2 ** 62 is the widest `convertToInteger` holds; 6 is none.
    assert_eq!(pow("4611686018427387904.0")[0], "%0 = fmul double %x, 6.200000e+01");
    assert!(pow("9223372036854775808.0")[0].contains("@pow("));
    assert!(pow("6.0")[0].contains("@pow("));
}

#[test]
fn test_pow_of_a_power_of_two_keeps_the_calls_flags_and_tail_kind() {
    assert_eq!(
        run_stating(
            &["exp2f"],
            "define float @f(float %x) {\nb0:\n  %r = tail call afn float @powf(float 16.0, float %x)\n  ret float %r\n}\n"
        ),
        lines(&["%0 = fmul afn float %x, 4.000000e+00", "%1 = tail call afn float @exp2f(float %0)", "ret float %1"])
    );
}

/// Where the call does not access memory the call is `llvm.exp2`.
#[test]
fn test_pow_of_a_power_of_two_without_memory_is_the_intrinsic() {
    assert_eq!(
        run_stating(
            &["exp2"],
            "define double @f(double %x) {\nb0:\n  %r = tail call nnan double @pow(double 8.0, double %x) #0\n  ret double %r\n}\n"
        ),
        lines(&[
            "%0 = fmul nnan double %x, 3.000000e+00",
            "%1 = tail call nnan double @llvm.exp2.f64(double %0)",
            "ret double %1"
        ])
    );
}

/// The runtime must have `exp2` for either form, and the compile state it for
/// the call.
#[test]
fn test_pow_of_a_power_of_two_stays_without_exp2() {
    let function = |attrs: &str| {
        format!(
            "define double @f(double %x) {{\nb0:\n  %r = call double @pow(double 8.0, double %x){attrs}\n  ret double %r\n}}\n"
        )
    };
    let lacking = || std::rc::Rc::new(Runtime { unavailable: vec![LibFunc::Exp2], ..Runtime::default() });
    assert!(run(&function(""))[0].contains("@pow("));
    assert!(run_on(lacking(), stated(&["exp2"]), &function(""))[0].contains("@pow("));
    assert!(run_on(lacking(), stated(&["exp2"]), &function(" #0"))[0].contains("@pow("));
    assert!(run_stating(&["exp2"], &function(" #0"))[0].contains("fmul"));
}

/// `pow(exp(x), 1.0)`: the product is `x`, so the new call is `exp(x)`.
#[test]
fn test_pow_of_exp_to_one_is_exp() {
    assert_eq!(
        run_stating(
            &["exp"],
            "define double @f(double %x) {\nb0:\n  %e = call fast double @exp(double %x)\n  %r = call fast double @pow(double %e, double 1.0)\n  ret double %r\n}\n"
        ),
        lines(&["%0 = call fast double @exp(double %x)", "ret double %0"])
    );
}

/// `pow(10, x)` is `exp10(x)` where the runtime has it: Darwin's, as
/// `__exp10`; the pin's Linux and generic targets have none, so `pow` stays.
#[test]
fn test_pow_of_ten_is_exp10_only_where_the_runtime_has_it() {
    let function = |attrs: &str| {
        format!(
            "define double @f(double %x) {{\nb0:\n  %r = tail call nnan double @pow(double 10.0, double %x){attrs}\n  ret double %r\n}}\n"
        )
    };
    let darwin = || std::rc::Rc::new(Runtime { darwin: true, ..Runtime::default() });
    let routine = vec![Routine { standard: "exp10", symbol: "__exp10".to_owned(), calling_convention: 0 }];
    assert_eq!(
        run_on(darwin(), routine.clone(), &function("")),
        lines(&["%0 = tail call nnan double @__exp10(double %x)", "ret double %0"])
    );
    assert_eq!(
        run_on(darwin(), routine, &function(" #0")),
        lines(&["%0 = call nnan double @llvm.exp10.f64(double %x)", "ret double %0"])
    );
    assert!(run_stating(&["exp10"], &function(""))[0].contains("@pow("));
    assert!(run_stating(&["exp10"], &function(" #0"))[0].contains("@pow("));
    assert!(run_on(darwin(), Vec::new(), &function(""))[0].contains("@pow("));
}

/// `pow(c, x)` under `afn nnan` is `exp2(log2(c) * x)`, the constant the
/// pin's `std::log2` gives (log2(3) is 0x3FF95C01A39FBD68 at double,
/// 0x3FCAE00D at float; the product has the constant first, as `CreateFMul(Log,
/// Expo)` has it; the tail kind is kept).
#[test]
fn test_pow_of_a_constant_is_exp2_of_its_log() {
    let double = |attrs: &str, flags: &str, base: &str| {
        run_stating(
            &["exp2"],
            &format!(
                "define double @f(double %x) {{\nb0:\n  %r = tail call {flags} double @pow(double {base}, double %x){attrs}\n  ret double %r\n}}\n"
            ),
        )
    };
    assert_eq!(
        double("", "nnan afn", "3.0"),
        lines(&[
            "%0 = fmul nnan afn double 0x3FF95C01A39FBD68, %x",
            "%1 = tail call nnan afn double @exp2(double %0)",
            "ret double %1"
        ])
    );
    assert_eq!(
        double(" #0", "nnan afn", "3.0"),
        lines(&[
            "%0 = fmul nnan afn double 0x3FF95C01A39FBD68, %x",
            "%1 = tail call nnan afn double @llvm.exp2.f64(double %0)",
            "ret double %1"
        ])
    );
    assert_eq!(
        run_stating(
            &["exp2f"],
            "define float @f(float %x) {\nb0:\n  %r = call nnan afn float @powf(float 3.0, float %x)\n  ret float %r\n}\n"
        ),
        lines(&[
            "%0 = fmul nnan afn float 0x3FF95C01A0000000, %x",
            "%1 = call nnan afn float @exp2f(float %0)",
            "ret float %1"
        ])
    );
    // 0.1 is 2 ** -3.32 and not a power of two.
    assert_eq!(double("", "nnan afn", "0.1")[0], "%0 = fmul nnan afn double 0xC00A934F0979A371, %x");
}

/// Each guard of the arm: `afn`, `nnan`, a positive finite base, the stated
/// `exp2` (for the call alone).
#[test]
fn test_pow_of_a_constant_stays_unless_every_guard_holds() {
    let pow = |flags: &str, base: &str| {
        run_stating(
            &["exp2"],
            &format!(
                "define double @f(double %x) {{\nb0:\n  %r = call {flags} double @pow(double {base}, double %x)\n  ret double %r\n}}\n"
            ),
        )[0]
        .contains("@pow(")
    };
    assert!(pow("nnan", "3.0") && pow("afn", "3.0"));
    assert!(pow("nnan afn", "-3.0") && pow("nnan afn", "0.0") && pow("nnan afn", "0x7FF0000000000000"));
    assert!(!pow("nnan afn", "3.0"));
    assert!(run("define double @f(double %x) {\nb0:\n  %r = call nnan afn double @pow(double 3.0, double %x)\n  ret double %r\n}\n")[0]
        .contains("@pow("));
}

/// `pow(x, +-0.5)` that reads memory is the `sqrt` call (`getSqrtCall`), never
/// `llvm.sqrt`: the call sets errno as the `pow` did. Before, it stayed a
/// `pow`.
#[test]
fn test_pow_to_a_half_that_reads_memory_is_the_sqrt_call() {
    let pow = |names: &[&'static str], flags: &str, exponent: &str| {
        run_stating(
            names,
            &format!(
                "define double @f(double %x) {{\nb0:\n  %r = tail call {flags} double @pow(double %x, double {exponent})\n  ret double %r\n}}\n"
            ),
        )
    };
    assert_eq!(
        pow(&["sqrt"], "ninf", "0.5"),
        lines(&[
            "%0 = call ninf double @sqrt(double %x)",
            "%1 = tail call ninf double @llvm.fabs.f64(double %0)",
            "ret double %1"
        ])
    );
    // nsz: no fabs, and the tail kind lands on the sqrt call.
    assert_eq!(
        pow(&["sqrt"], "ninf nsz", "0.5"),
        lines(&["%0 = tail call ninf nsz double @sqrt(double %x)", "ret double %0"])
    );
    assert_eq!(
        pow(&["sqrt"], "afn ninf nsz", "-0.5"),
        lines(&[
            "%0 = tail call ninf nsz afn double @sqrt(double %x)",
            "%1 = fdiv ninf nsz afn double 1.000000e+00, %0",
            "ret double %1"
        ])
    );
}

/// Each guard of the sqrt call: the base not an infinity (`ninf`, or known
/// finite), `afn` or `reassoc` for -0.5, the stated routine, a runtime that
/// has `sqrt`. A call that reads memory is never `llvm.sqrt`.
#[test]
fn test_pow_to_a_half_that_reads_memory_stays_unless_every_guard_holds() {
    let function = |flags: &str, exponent: &str| {
        format!(
            "define double @f(double %x) {{\nb0:\n  %r = call {flags} double @pow(double %x, double {exponent})\n  ret double %r\n}}\n"
        )
    };
    let stays = |lines: Vec<String>| lines.iter().any(|line| line.contains("@pow("));
    assert!(stays(run_stating(&["sqrt"], &function("nsz", "0.5"))));
    assert!(stays(run_stating(&["sqrt"], &function("ninf nsz", "-0.5"))));
    assert!(stays(run(&function("ninf", "0.5"))));
    let lacking = std::rc::Rc::new(Runtime { unavailable: vec![LibFunc::Sqrt], ..Runtime::default() });
    assert!(stays(run_on(lacking, stated(&["sqrt"]), &function("ninf", "0.5"))));
    // A base known finite: no `ninf` on the call.
    let finite = run_stating(
        &["sqrt"],
        "define double @f(double %x) {\nb0:\n  %a = fadd nnan ninf double %x, 1.0\n  %r = call double @pow(double %a, double 0.5)\n  ret double %r\n}\n",
    );
    assert!(!stays(finite.clone()) && finite.iter().any(|line| line.contains("@sqrt(")), "{finite:?}");
    assert!(!finite.iter().any(|line| line.contains("llvm.sqrt")));
}

fn pow_of(
    flags: &str,
    attrs: &str,
    exponent: &str,
) -> String {
    format!(
        "define double @f(double %x) {{\nb0:\n  %r = tail call {flags} double @pow(double %x, double {exponent}){attrs}\n  ret double %r\n}}\n"
    )
}

/// Under `afn` a constant integer exponent is `llvm.powi`, for a call that
/// reads memory too (the pin checks only `afn`), and one and a half more is
/// `powi * sqrt`, the exponent rounded toward negative infinity.
#[test]
fn test_pow_to_a_constant_integer_is_powi() {
    assert_eq!(
        run_stating(&["sqrt"], &pow_of("afn", "", "3.0")),
        lines(&["%0 = tail call afn double @llvm.powi.f64.i32(double %x, i32 3)", "ret double %0"])
    );
    assert_eq!(
        run_stating(&["sqrt"], &pow_of("afn", "", "3.5")),
        lines(&[
            "%0 = call afn double @sqrt(double %x)",
            "%1 = tail call afn double @llvm.powi.f64.i32(double %x, i32 3)",
            "%2 = fmul afn double %1, %0",
            "ret double %2"
        ])
    );
    assert_eq!(
        run_stating(&["sqrt"], &pow_of("afn", "", "-2.5"))[1],
        "%1 = tail call afn double @llvm.powi.f64.i32(double %x, i32 -3)"
    );
    // No memory: `llvm.sqrt`, without the tail kind.
    assert_eq!(
        run(&pow_of("afn", " #0", "3.5")),
        lines(&[
            "%0 = call afn double @llvm.sqrt.f64(double %x)",
            "%1 = tail call afn double @llvm.powi.f64.i32(double %x, i32 3)",
            "%2 = fmul afn double %1, %0",
            "ret double %2"
        ])
    );
}

/// The guards of the arm: `afn`, an integer or integer-and-a-half exponent
/// inside `int`, and for the half a `sqrt` to form, with no operand left over.
#[test]
fn test_pow_to_a_constant_stays_where_powi_does_not_apply() {
    let stays = |lines: Vec<String>| lines.iter().any(|line| line.contains("@pow("));
    assert!(stays(run_stating(&["sqrt"], &pow_of("", "", "3.0"))));
    assert!(stays(run_stating(&["sqrt"], &pow_of("afn", "", "3.3"))));
    assert!(stays(run_stating(&["sqrt"], &pow_of("afn", "", "4294967296.0"))));
    // A half with no `sqrt` stated: the pow stays and nothing is left behind.
    let unstated = run(&pow_of("afn", "", "3.5"));
    assert_eq!(unstated.len(), 2, "{unstated:?}");
    assert!(stays(unstated));
}

/// `powf(x, itofp(y))` under `afn` is `powi(x, y)`; a narrow `y` is widened to
/// `int`, an unsigned one of `int`'s width is not.
#[test]
fn test_pow_of_an_int_to_fp_exponent_is_powi() {
    let function = |convert: &str, ty: &str| {
        format!(
            "define double @f(double %x, {ty} %n) {{\nb0:\n  %e = {convert} {ty} %n to double\n  %r = tail call afn double @pow(double %x, double %e)\n  ret double %r\n}}\n"
        )
    };
    assert_eq!(
        run(&function("sitofp", "i32")),
        lines(&["%0 = tail call afn double @llvm.powi.f64.i32(double %x, i32 %n)", "ret double %0"])
    );
    assert_eq!(
        run(&function("sitofp", "i16")),
        lines(&[
            "%0 = sext i16 %n to i32",
            "%1 = tail call afn double @llvm.powi.f64.i32(double %x, i32 %0)",
            "ret double %1"
        ])
    );
    assert!(run(&function("uitofp", "i32")).iter().any(|line| line.contains("@pow(")));
}

/// `exp2(itofp(n))` is `ldexp(1, n)`, `llvm.exp2` of it `llvm.ldexp`; the
/// narrow `n` is widened, an unsigned one of `int`'s
/// width stays.
#[test]
fn test_exp2_of_an_int_to_fp_is_ldexp() {
    let function = |callee: &str, convert: &str, ty: &str| {
        format!(
            "define double @f({ty} %n) {{\nb0:\n  %e = {convert} {ty} %n to double\n  %r = tail call nnan double @{callee}(double %e)\n  ret double %r\n}}\n"
        )
    };
    assert_eq!(
        run_stating(&["ldexp"], &function("exp2", "sitofp", "i32")),
        lines(&["%0 = tail call nnan double @ldexp(double 1.000000e+00, i32 %n)", "ret double %0"])
    );
    assert_eq!(
        run_stating(&["ldexp"], &function("exp2", "uitofp", "i16")),
        lines(&[
            "%0 = zext i16 %n to i32",
            "%1 = tail call nnan double @ldexp(double 1.000000e+00, i32 %0)",
            "ret double %1"
        ])
    );
    assert_eq!(
        run_stating(&["ldexp"], &function("llvm.exp2.f64", "sitofp", "i32")),
        lines(&["%0 = tail call nnan double @llvm.ldexp.f64.i32(double 1.000000e+00, i32 %n)", "ret double %0"])
    );
    for stays in [run_stating(&["ldexp"], &function("exp2", "uitofp", "i32")), run(&function("exp2", "sitofp", "i32"))]
    {
        assert!(stays.iter().any(|line| line.contains("@exp2(")), "{stays:?}");
    }
}

/// Not the pin's answer (D12): a target that computes `llvm.ldexp` in line
/// needs no routine for it. DOS states none, and its `exp2(n)` was the x87's
/// 18-byte `exp2` where x86-32 Linux had `fscale`.
#[test]
fn test_an_in_line_ldexp_is_formed_where_no_routine_is_stated() {
    let after = |ldexp_in_line: bool, call: &str| {
        let target = crate::testing::Tuned { ldexp_in_line, ..Default::default() };
        let function = format!(
            "define double @f(i32 %n) {{\nb0:\n  %e = sitofp i32 %n to double\n  %r = call double @{call}\n  ret double %r\n}}\n"
        );
        run_on(std::rc::Rc::new(target), stated(&["exp2"]), &function).join("\n")
    };
    for intrinsic in ["llvm.exp2.f64(double %e)", "llvm.pow.f64(double 2.0, double %e)"] {
        assert!(after(true, intrinsic).contains("@llvm.ldexp.f64.i32("), "{intrinsic}: {}", after(true, intrinsic));
        assert!(!after(false, intrinsic).contains("ldexp"), "{intrinsic}: {}", after(false, intrinsic));
    }
    // With `errno` it would be a call of the routine nobody states.
    assert!(!after(true, "exp2(double %e)").contains("ldexp"));
}

/// The 1 of an `fp128` `ldexp` is an `fp128`: as a double's bits, `exp2l(10)`
/// on arm64 is 3e-4944.
#[test]
fn test_exp2l_of_an_int_to_fp128_is_ldexpl_of_an_fp128_one() {
    let after = run_module(
        std::rc::Rc::new(llrm_mir::target::Neutral),
        stated(&["ldexpl"]),
        "declare fp128 @exp2l(fp128)\ndefine fp128 @f(i32 %n) {\nb0:\n  %e = sitofp i32 %n to fp128\n  %r = call fp128 @exp2l(fp128 %e)\n  ret fp128 %r\n}\n",
    );
    assert!(has(&after, "call fp128 @ldexpl(fp128 1.000000e+00, i32 %n)"), "{after:?}");
}

/// `@f(float %x, float %y)` of `callee(double, ..)` of the extended
/// arguments, its result truncated `times` times, in the module that declares
/// only `callee`; `routines` are stated.
fn shrink_module(
    callee: &str,
    binary: bool,
    flags: &str,
    routines: &[&'static str],
    truncations: usize,
) -> Vec<String> {
    let (parameters, arguments) =
        if binary { ("double, double", "double %a, double %b") } else { ("double", "double %a") };
    let truncated: String = (0..truncations).map(|n| format!("  %t{n} = fptrunc double %r to float\n")).collect();
    let text = format!(
        "declare double @{callee}({parameters})\ndefine float @f(float %x, float %y) {{\nb0:\n  %a = fpext float %x to double\n  %b = fpext float %y to double\n  %r = call {flags} double @{callee}({arguments})\n{truncated}  ret float %t0\n}}\n"
    );
    run_module(std::rc::Rc::new(llrm_mir::target::Neutral), stated(routines), &text)
}

fn has(
    lines: &[String],
    text: &str,
) -> bool {
    lines.iter().any(|line| line.contains(text))
}

/// A `double` call of extended `float`s whose uses are all `fptrunc` is the
/// `float` call, extended; the flags stay and the tail kind does not. Before,
/// only the `llvm.sqrt` intrinsic shrank, and no call did.
#[test]
fn test_a_double_sqrt_call_of_floats_is_sqrtf() {
    let body = shrink_module("sqrt", false, "nnan", &["sqrtf"], 2);
    assert!(has(&body, "call nnan float @sqrtf(float %x)"), "{body:?}");
    assert!(has(&body, "fpext float"), "{body:?}");
    assert!(!has(&body, "@sqrt("), "{body:?}");
    let tail = {
        let text = "declare double @sqrt(double)\ndefine float @f(float %x) {\nb0:\n  %a = fpext float %x to double\n  %r = tail call double @sqrt(double %a)\n  %t = fptrunc double %r to float\n  ret float %t\n}\n";
        run_module(std::rc::Rc::new(llrm_mir::target::Neutral), stated(&["sqrtf"]), text)
    };
    assert!(has(&tail, "= call float @sqrtf(float %x)"), "{tail:?}");
}

/// Each guard of the shrink: a stated `sqrtf`, only `fptrunc` users, float
/// arguments, and no call from a function that is `sqrtf` itself (it would
/// call itself).
#[test]
fn test_the_sqrt_shrink_stays_unless_every_guard_holds() {
    assert!(has(&shrink_module("sqrt", false, "", &[], 1), "@sqrt("));
    let used = "declare double @sqrt(double)\ndeclare double @use(double)\ndefine float @f(float %x) {\nb0:\n  %a = fpext float %x to double\n  %r = call double @sqrt(double %a)\n  %u = call double @use(double %r)\n  %t = fptrunc double %r to float\n  ret float %t\n}\n";
    let body = run_module(std::rc::Rc::new(llrm_mir::target::Neutral), stated(&["sqrtf"]), used);
    assert!(has(&body, "@sqrt("), "{body:?}");
    let named = "declare double @sqrt(double)\ndefine float @sqrtf(float %x) {\nb0:\n  %a = fpext float %x to double\n  %r = call double @sqrt(double %a)\n  %t = fptrunc double %r to float\n  ret float %t\n}\n";
    let body = run_module(std::rc::Rc::new(llrm_mir::target::Neutral), stated(&["sqrtf"]), named);
    assert!(has(&body, "@sqrt(") && !has(&body, "@sqrtf("), "{body:?}");
}

/// The fast-only shrinks `optimizeCall` has: `pow`, `exp2`, `sin`, `cos`,
/// `acos`..`tanh`, `exp`, `exp10`..; each of a non-fast call stays, and
/// `copysign` shrinks without `fast` and not precisely.
#[test]
fn test_the_fast_math_calls_shrink_to_their_float_versions() {
    let cases: [(&str, bool); 9] = [
        ("pow", true),
        ("exp2", false),
        ("sin", false),
        ("cos", false),
        ("acos", false),
        ("asin", false),
        ("atan", false),
        ("exp", false),
        ("tanh", false),
    ];
    for (name, binary) in cases {
        let float = format!("{name}f");
        let fast = shrink_module(name, binary, "fast", &[Box::leak(float.clone().into_boxed_str())], 1);
        assert!(has(&fast, &format!("call fast float @{float}(float %x")), "{name}: {fast:?}");
        assert!(!has(&fast, &format!("@{name}(")), "{name}: {fast:?}");
        let slow = shrink_module(name, binary, "", &[Box::leak(float.into_boxed_str())], 1);
        assert!(has(&slow, &format!("@{name}(")), "{name}: {slow:?}");
    }
    let copysign = shrink_module("copysign", true, "", &["copysignf"], 2);
    assert!(has(&copysign, "call float @copysignf(float %x, float %y)"), "{copysign:?}");
    assert!(!has(&copysign, "@copysign("), "{copysign:?}");
}

/// The intrinsics `llvm.sin` and `llvm.cos` of a fast call shrink to the
/// `float` intrinsic; `llvm.pow` and `llvm.exp2` do not.
#[test]
fn test_the_fast_sin_intrinsic_shrinks_and_the_pow_intrinsic_does_not() {
    let intrinsic = |name: &str, binary: bool, flags: &str| {
        let (parameters, arguments) =
            if binary { ("double, double", "double %a, double %b") } else { ("double", "double %a") };
        let text = format!(
            "declare double @llvm.{name}.f64({parameters})\ndefine float @f(float %x, float %y) {{\nb0:\n  %a = fpext float %x to double\n  %b = fpext float %y to double\n  %r = call {flags} double @llvm.{name}.f64({arguments})\n  %t = fptrunc double %r to float\n  ret float %t\n}}\n"
        );
        run_module(std::rc::Rc::new(llrm_mir::target::Neutral), Vec::new(), &text)
    };
    assert!(has(&intrinsic("sin", false, "fast"), "call fast float @llvm.sin.f32(float %x)"));
    assert!(has(&intrinsic("cos", false, "fast"), "call fast float @llvm.cos.f32(float %x)"));
    assert!(has(&intrinsic("sin", false, ""), "@llvm.sin.f64("));
    assert!(has(&intrinsic("pow", true, "fast"), "@llvm.pow.f64("));
}
