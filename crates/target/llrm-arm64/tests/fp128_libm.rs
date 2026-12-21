//! The `long double` math nodes of arm64 are the C library's `l` routines, as
//! `llrm-sdag`'s one table names them. Before, `llrm-arm64-llc` refused all
//! but `rint` (`CannotSelect("FSqrt")`), so `sqrtl` under `-fno-math-errno`
//! did not compile.

mod support;

use llrm_arm64::driver;
use llrm_arm64::machine::Platform;

const LAYOUT: &str = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n";

/// The routine `@f` calls, `@f` being one call of `intrinsic`.
fn routine(
    ret: &str,
    intrinsic: &str,
    arguments: &[&str],
) -> String {
    let types = arguments.join(", ");
    let named: Vec<String> = arguments.iter().enumerate().map(|(at, ty)| format!("{ty} %a{at}")).collect();
    let named = named.join(", ");
    let ir = format!(
        "{LAYOUT}declare {ret} @llvm.{intrinsic}({types})\ndefine {ret} @f({named}) {{\n  %r = call {ret} @llvm.{intrinsic}({named})\n  ret {ret} %r\n}}\n"
    );
    let asm = driver::assembly(&ir, Platform::Linux, true).unwrap_or_else(|why| panic!("{intrinsic}: {why}"));
    let called: Vec<&str> = asm
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            line.strip_prefix("bl ").or_else(|| line.strip_prefix("b ")).map(str::trim)
        })
        .collect();
    assert_eq!(called.len(), 1, "{intrinsic}: {asm}");
    called[0].to_owned()
}

/// Expected: what the pin's `llc -O2 -mtriple=aarch64-linux-gnu` calls.
#[test]
fn every_long_double_math_node_calls_the_routine_the_pin_calls() {
    let unary = [
        ("sqrt", "sqrtl"),
        ("sin", "sinl"),
        ("cos", "cosl"),
        ("tan", "tanl"),
        ("asin", "asinl"),
        ("acos", "acosl"),
        ("atan", "atanl"),
        ("sinh", "sinhl"),
        ("cosh", "coshl"),
        ("tanh", "tanhl"),
        ("exp", "expl"),
        ("exp2", "exp2l"),
        ("exp10", "exp10l"),
        ("log", "logl"),
        ("log2", "log2l"),
        ("log10", "log10l"),
        ("floor", "floorl"),
        ("ceil", "ceill"),
        ("trunc", "truncl"),
        ("rint", "rintl"),
        ("nearbyint", "nearbyintl"),
        ("round", "roundl"),
        ("roundeven", "roundevenl"),
    ];
    for (name, expected) in unary {
        assert_eq!(routine("fp128", &format!("{name}.f128"), &["fp128"]), expected);
    }
    for (name, expected) in [("pow", "powl"), ("atan2", "atan2l"), ("minnum", "fminl"), ("maxnum", "fmaxl")] {
        assert_eq!(routine("fp128", &format!("{name}.f128"), &["fp128", "fp128"]), expected);
    }
    assert_eq!(routine("fp128", "fma.f128", &["fp128", "fp128", "fp128"]), "fmal");
    assert_eq!(routine("fp128", "ldexp.f128.i32", &["fp128", "i32"]), "ldexpl");
    assert_eq!(routine("fp128", "powi.f128.i32", &["fp128", "i32"]), "__powitf2");
    assert_eq!(routine("{ fp128, i32 }", "frexp.f128.i32", &["fp128"]), "frexpl");
    assert_eq!(routine("{ fp128, fp128 }", "modf.f128", &["fp128"]), "modfl");
    for (name, expected) in [("lrint", "lrintl"), ("llrint", "llrintl"), ("lround", "lroundl"), ("llround", "llroundl")]
    {
        assert_eq!(routine("i64", &format!("{name}.i64.f128"), &["fp128"]), expected);
    }
}

/// `frem` is an instruction, not an intrinsic.
#[test]
fn a_long_double_remainder_calls_fmodl() {
    let ir = format!("{LAYOUT}define fp128 @f(fp128 %x, fp128 %y) {{\n  %r = frem fp128 %x, %y\n  ret fp128 %r\n}}\n");
    let asm = driver::assembly(&ir, Platform::Linux, true).unwrap_or_else(|why| panic!("{why}"));
    assert!(asm.contains("fmodl"), "{asm}");
}

/// The values are the cross gcc's for the same program.
#[test]
fn the_long_double_math_kernel_prints_what_gcc_prints() {
    for level in ["-O1", "-O2", "-Os"] {
        if let Some(said) = support::output("long_double_libm", level) {
            assert_eq!(said, EXPECTED, "{level}");
        }
    }
}

const EXPECTED: &str = "\
0.836660026534075547978172\n\
0.6442176872376910536726144\n\
0.76484218728448842625586\n\
0.842288380463079448128135\n\
0.7753974966107530637403534\n\
0.7953988301841435554909683\n\
0.6107259643892086165437589\n\
0.7585837018395335034598746\n\
1.255169005630943018164675\n\
0.6043677771171634963086872\n\
2.013752707470476521624549\n\
1.624504792712471045219419\n\
5.011872336272722850015542\n\
-0.3566749439387323789126387\n\
-0.5145731728297582404283501\n\
-0.1549019599857431692877837\n\
2\n\
3\n\
2\n\
2\n\
2\n\
3\n\
2\n\
-4\n\
-3\n\
-3\n\
-4\n\
-4\n\
-4\n\
-4\n\
3.388695291147646315559114\n\
0.6365082157879510590291305\n\
5.61\n\
1.7\n\
2.3\n\
14.19857\n\
";
