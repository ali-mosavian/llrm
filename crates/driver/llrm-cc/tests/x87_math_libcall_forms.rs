//! `SimplifyLibCalls` forms a library call or an intrinsic in place of a `pow`
//! or `exp2` call (`pow.rs`, `math.rs`): the folded program prints what gcc's
//! build of the same source does, and the listing no longer calls the routine
//! the fold replaced. A fold that stops firing leaves that call, and the
//! listing says so.

#[path = "common/gcc_reference.rs"]
mod gcc_reference;
#[path = "common/libm_calls.rs"]
mod libm_calls;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// One fold: a function and the call of it `main` prints, the flags that let
/// the fold fire, the routine its listing no longer calls and the one it calls
/// instead.
struct Case {
    function: &'static str,
    call: &'static str,
    flags: &'static [&'static str],
    gone: Option<&'static str>,
    called: Option<&'static str>,
}

/// The flags that reach the folds: `-ffast-math` carries `afn`, `nnan` and
/// `ninf`, and with `-fmath-errno` the calls stay library calls.
const FAST_ERRNO: &[&str] = &["-ffast-math", "-fmath-errno"];

/// `errno` on, as a program has it by default (the listing helper turns it
/// off).
const ERRNO: &[&str] = &["-fmath-errno"];

const CASES: &[Case] = &[
    // pow(exp(x), y) is exp(x * y): e^2
    Case {
        function: "double f_pow_exp(double x, double y) { return pow(exp(x), y); }",
        call: "f_pow_exp(1.0, x)",
        flags: FAST_ERRNO,
        gone: Some("pow"),
        called: Some("exp"),
    },
    // pow(2, n) is ldexp(1, n): 2^10
    Case {
        function: "double f_pow2_int(int n) { return pow(2.0, n); }",
        call: "f_pow2_int(n)",
        flags: ERRNO,
        gone: Some("pow"),
        called: Some("ldexp"),
    },
    // pow(8, x) is exp2(3 * x): 8^2
    Case {
        function: "double f_pow8(double x) { return pow(8.0, x); }",
        call: "f_pow8(x)",
        flags: ERRNO,
        gone: Some("pow"),
        called: Some("exp2"),
    },
    // pow(10, x) stays: glibc has no exp10 the pin's libm table lists
    Case {
        function: "double f_pow10(double x) { return pow(10.0, x); }",
        call: "f_pow10(x)",
        flags: ERRNO,
        gone: None,
        called: Some("pow"),
    },
];

/// The prototype of a case's function.
fn prototype(case: &Case) -> String {
    format!("{};", case.function.split('{').next().unwrap().trim())
}

/// Every function.
fn source() -> String {
    let functions: Vec<&str> = CASES.iter().map(|case| case.function).collect();
    format!("#include <math.h>\n{}\n", functions.join("\n"))
}

/// A `main` that prints each case's call to six places.
fn main_source() -> String {
    let prototypes: Vec<String> = CASES.iter().map(prototype).collect();
    let calls: Vec<&str> = CASES.iter().map(|case| case.call).collect();
    let formats = vec!["%.6f"; CASES.len()].join(" ");
    format!(
        "#include <stdio.h>\n{}\nint main(void) {{\n    volatile double x = 2.0;\n    volatile int n = 10;\n    printf(\"{formats}\\n\", {});\n    return 0;\n}}\n",
        prototypes.join("\n"),
        calls.join(", ")
    )
}

#[test]
fn a_folded_pow_returns_gccs_value() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    let (source, main) = (source(), main_source());
    for flags in [&[][..], &["-fno-math-errno"], &["-ffast-math"], FAST_ERRNO] {
        gcc_reference::runs_as_gccs_build("x87-math-forms", &source, &main, flags, &[]);
    }
}

/// Before the folds the listing called `pow`; after, the routine the fold
/// forms, on both x86 rows.
#[test]
fn each_fold_leaves_the_call_it_forms_and_not_the_one_it_replaces() {
    for (target, target_flags, _) in gcc_reference::X86 {
        if !tools::needs(target) {
            continue;
        }
        for case in CASES {
            let alone = format!("#include <math.h>\n{}\n", case.function);
            let text = libm_calls::listing_of(target, target_flags, case.flags, &alone);
            if let Some(gone) = case.gone {
                let calls = libm_calls::called(&text, gone);
                assert!(calls.is_empty(), "{target} {}: still calls {calls:?}\n{text}", case.function);
            }
            if let Some(name) = case.called {
                let calls = libm_calls::called(&text, name);
                assert!(!calls.is_empty(), "{target} {}: no call of {name}\n{text}", case.function);
            }
        }
    }
}

/// The overflow of `pow(8, 1e308)` sets `ERANGE`; the `exp2` call that
/// replaced it must too.
#[test]
fn a_folded_pow_still_sets_errno_on_overflow() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    let main = format!(
        "#include <errno.h>\n#include <stdio.h>\n{}\nint main(void) {{\n    volatile double huge = 1e308;\n    errno = 0;\n    double big = f_pow8(huge);\n    printf(\"%d %d\\n\", big > 1e308, errno == ERANGE);\n    return 0;\n}}\n",
        CASES.iter().map(prototype).collect::<Vec<_>>().join("\n")
    );
    gcc_reference::runs_as_gccs_build("x87-math-forms-errno", &source(), &main, &[], &[]);
}
