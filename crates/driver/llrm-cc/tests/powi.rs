//! `llvm.powi` was refused on every target ("intrinsic call
//! llvm.powi.f64.i32"). A constant exponent is a multiply tree (`ExpandPowI`);
//! another is a call of libgcc's `__powidf2` where the target links libgcc
//! (Linux), else of `pow`.

#[path = "common/gcc_reference.rs"]
mod gcc_reference;
#[path = "common/libm_calls.rs"]
mod libm_calls;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const VARIABLE: &str = "double pv(double x, int n) { return __builtin_powi(x, n); }
float pvf(float x, int n) { return __builtin_powif(x, n); }
";

/// No C source can name `__powidf2`, so the Linux rows' expected routines are
/// literal; the others' are what a C call of `pow` spells.
fn linux(target: &str) -> bool {
    target.ends_with("-linux")
}

fn routines(text: &str) -> Vec<&str> {
    libm_calls::called(text, "pow").into_iter().map(|name| name.split('@').next().unwrap()).collect()
}

/// A variable exponent calls libgcc's routine on Linux and `pow` of the
/// converted exponent elsewhere.
#[test]
fn a_variable_exponent_calls_the_routine_the_target_links() {
    for (target, flags) in libm_calls::TARGETS {
        if !tools::needs(target) {
            continue;
        }
        let text = libm_calls::listing_of(target, flags, &[], VARIABLE);
        let expected = if linux(target) {
            vec!["__powidf2".to_owned(), "__powisf2".to_owned()]
        } else {
            let source = "double pv(double x, int n) { return pow(x, (double)n); }
                          float pvf(float x, int n) { return powf(x, (float)n); }";
            let reference =
                libm_calls::reference(target, flags, source, "double pow(double, double); float powf(float, float);");
            routines(&reference).into_iter().map(str::to_owned).collect()
        };
        assert_eq!(routines(&text), expected, "{target}:\n{text}");
    }
}

const CONSTANT: &str = "double p3(double x) { return __builtin_powi(x, 3); }
double pm3(double x) { return __builtin_powi(x, -3); }
double p0(double x) { return __builtin_powi(x, 0); }
double pbig(double x) { return __builtin_powi(x, 0x7fff); }
";

/// A constant exponent is multiplies at -O2, whatever the target; at -Os a
/// big one and a negative one (`Val` is `unsigned` in the pin) stay a call,
/// which the same exponents at -O2 are not.
#[test]
fn a_constant_exponent_is_multiplies_unless_size_says_call() {
    for (target, flags) in libm_calls::TARGETS {
        if !tools::needs(target) {
            continue;
        }
        let fast = libm_calls::listing_of(target, flags, &[], CONSTANT);
        assert_eq!(routines(&fast), Vec::<&str>::new(), "{target} -O2:\n{fast}");
        let small = libm_calls::listing_of(target, flags, &["-Os"], CONSTANT);
        assert_eq!(routines(&small).len(), 2, "{target} -Os (pm3 and pbig call, p3 and p0 do not):\n{small}");
    }
}

const MAIN: &str = r#"
#include <limits.h>
#include <stdio.h>
double pv(double, int);
float pvf(float, int);
double p3(double);
double pm3(double);
double pbig(double);
int main(void) {
    volatile double inf = __builtin_inf(), nan = __builtin_nan("");
    double xs[] = {0.0, -0.0, 1.0, -1.0, 2.0, -2.0, 0.5, -1.5, 3.0, inf, -inf, nan};
    int ns[] = {0, 1, 2, 3, -1, -3, 7, 16, 31, -40, 1000, -1000, 0x7fff, INT_MAX, INT_MIN, INT_MIN + 1};
    for (unsigned i = 0; i < sizeof xs / sizeof xs[0]; i++) {
        double x = xs[i];
        for (unsigned j = 0; j < sizeof ns / sizeof ns[0]; j++)
            printf("pv %a %a\n", pv(x, ns[j]), (double)pvf((float)x, ns[j]));
        printf("c %a %a %a\n", p3(x), pm3(x), pbig(x));
    }
    return 0;
}
"#;

/// The values of gcc's build (`__powidf2` run under x87 and SSE) at -O1, -O2
/// and -Os, over zero, negative, huge and `INT_MIN` exponents.
#[test]
fn powi_gives_what_gccs_build_gives() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    let source = format!("{VARIABLE}{CONSTANT}");
    gcc_reference::runs_as_gccs_build("powi-run", &source, MAIN, &["-fno-math-errno"], &[]);
}
