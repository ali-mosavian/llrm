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
    // pow(x, 0.5) that reads memory is the sqrt call, which fast math then
    // makes the instruction: 2^0.5
    Case {
        function: "double f_sqrt_half(double x) { return pow(x, 0.5); }",
        call: "f_sqrt_half(x)",
        flags: FAST_ERRNO,
        gone: Some("pow"),
        called: None,
    },
    // pow(x, 3) under afn is powi, a multiply tree for a constant exponent
    Case {
        function: "double f_pow3(double x) { return pow(x, 3.0); }",
        call: "f_pow3(x)",
        flags: &["-fmath-errno", "-funsafe-math-optimizations"],
        gone: Some("pow"),
        called: None,
    },
    // exp2(itofp n) is ldexp(1, n): 2^10
    Case {
        function: "double f_exp2_int(int n) { return exp2((double)n); }",
        call: "f_exp2_int(n)",
        flags: ERRNO,
        gone: Some("exp2"),
        called: Some("ldexp"),
    },
    // (float)sqrt(x) of a float is sqrtf
    Case {
        function: "float f_sqrtf(float x) { return (float)sqrt(x); }",
        call: "f_sqrtf(2.0f)",
        flags: ERRNO,
        gone: Some("sqrt"),
        called: Some("sqrtf"),
    },
    // (float)pow(x, y) of floats under fast math is powf
    Case {
        function: "float f_powf(float x, float y) { return (float)pow(x, y); }",
        call: "f_powf(2.0f, 3.0f)",
        flags: FAST_ERRNO,
        gone: Some("pow"),
        called: Some("powf"),
    },
];

/// The prototype of a case's function.
fn prototype(case: &Case) -> String {
    format!("{};", case.function.split('{').next().unwrap().trim())
}

/// A source of the case's function alone.
fn source(case: &Case) -> String {
    format!("#include <math.h>\n{}\n", case.function)
}

/// A `main` that prints the case's call to six places.
fn main_source(case: &Case) -> String {
    format!(
        "#include <stdio.h>\n{}\nint main(void) {{\n    volatile double x = 2.0;\n    volatile int n = 10;\n    printf(\"%.6f\\n\", (double){});\n    return 0;\n}}\n",
        prototype(case),
        case.call
    )
}

/// Each folded function prints what gcc's build does, with no flags, with
/// `-fno-math-errno`, with `-ffast-math` and with the flags that let its fold
/// fire.
#[test]
fn a_folded_pow_returns_gccs_value() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    for (index, case) in CASES.iter().enumerate() {
        for flags in [&[][..], &["-fno-math-errno"], &["-ffast-math"], case.flags] {
            gcc_reference::runs_as_gccs_build(
                &format!("x87-math-forms-{index}"),
                &source(case),
                &main_source(case),
                flags,
                &[],
            );
        }
    }
}

/// The overflow of `pow(8, 400)` sets `ERANGE`; the `exp2` call that replaced
/// it must too. (At 1e308 the product `3 * x` overflows first and `exp2(inf)`
/// sets none: the pin's fold does the same.)
#[test]
fn a_folded_pow_still_sets_errno_on_overflow() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    let case = CASES.iter().find(|case| case.call == "f_pow8(x)").expect("the pow(8, x) case");
    let main = format!(
        "#include <stdio.h>\nextern int *__errno_location(void);\n{}\nint main(void) {{\n    volatile double huge = 400.0;\n    *__errno_location() = 0;\n    double big = f_pow8(huge);\n    printf(\"%d %d\\n\", big > 1e308, *__errno_location() == 34);\n    return 0;\n}}\n",
        prototype(case)
    );
    gcc_reference::runs_as_gccs_build("x87-math-forms-errno", &source(case), &main, &[], &[]);
}

/// The calls of `text` to `name` exactly (`pow`, not `powf`), as the target
/// spells it.
fn exact_calls<'a>(
    text: &'a str,
    name: &str,
) -> Vec<&'a str> {
    let bare = |symbol: &str| -> String {
        let symbol = symbol.split('@').next().unwrap_or(symbol);
        symbol.strip_prefix('_').filter(|rest| !rest.starts_with('_')).unwrap_or(symbol).to_owned()
    };
    libm_calls::called(text, name).into_iter().filter(|symbol| bare(symbol) == name).collect()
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
                let calls = exact_calls(&text, gone);
                assert!(calls.is_empty(), "{target} {}: still calls {calls:?}\n{text}", case.function);
            }
            if let Some(name) = case.called {
                let calls = exact_calls(&text, name);
                assert!(!calls.is_empty(), "{target} {}: no call of {name}\n{text}", case.function);
            }
        }
    }
}

/// The routines `exp2` of an int calls on a target, for `double` and `long
/// double`: with `errno`, a library call, and without, an intrinsic.
const EXP2_OF_AN_INT: [(&str, &[&str], &[&str]); 7] = [
    // Without `errno` the x87 computes it: no call where it holds the value.
    ("x86_32-linux", &["ldexp", "ldexp"], &[]),
    ("x86_64-linux", &["ldexp", "ldexp"], &["ldexp"]),
    // -ffreestanding: `exp2` is no library call, `llvm.exp2` still folds.
    ("x86_16-dos", &["exp2", "exp2"], &[]),
    ("arm64-linux", &["exp2", "exp2"], &["ldexp", "ldexp"]),
    // Called `exp2` until the driver stated the hosted library's `ldexp`.
    ("m68k-68000", &["ldexp", "ldexp"], &["ldexp", "ldexp"]),
    // The compile states no `ldexp`.
    ("6502-cc65", &["exp2", "exp2"], &["exp2", "exp2"]),
    ("z80-sdcc", &["exp2", "exp2"], &["exp2", "exp2"]),
];

/// `exp2(n)` is `ldexp(1, n)` only where the target states `ldexp`, else the
/// link would not find it, and only in place of a call.
#[test]
fn exp2_of_an_int_is_ldexp_only_where_the_target_states_it() {
    const SOURCE: &str = "double f(int n) { return __builtin_exp2(n); }
long double g(int n) { return __builtin_exp2l(n); }
";
    for (target, target_flags) in libm_calls::TARGETS {
        if !tools::needs(target) {
            continue;
        }
        let (_, call, intrinsic) =
            EXP2_OF_AN_INT.into_iter().find(|(name, ..)| *name == target).expect("a stated target");
        for (flags, expected) in [(ERRNO, call), (&["-fno-math-errno"][..], intrinsic)] {
            let text = libm_calls::listing_of(target, target_flags, flags, SOURCE);
            for routine in ["exp2", "ldexp"] {
                let calls = expected.iter().filter(|&&name| name == routine).count();
                assert_eq!(libm_calls::called(&text, routine).len(), calls, "{target} {flags:?}: {routine}\n{text}");
            }
        }
    }
}

/// `2**n` without `errno` is one x87 sequence at 16 and 32 bits, and names no
/// `ldexp` at 16 bits, where no library has it. It was the 18-byte `exp2`
/// there and `fscale` at 32 bits.
#[test]
fn a_power_of_two_is_the_same_x87_sequence_at_16_and_32_bits() {
    // One at a time: x86-32 merges functions with the same body.
    const SOURCES: [&str; 4] = [
        "double f(int n) { return __builtin_exp2(n); }",
        "double f(int n) { return __builtin_pow(2.0, n); }",
        "long double f(int n) { return __builtin_exp2l(n); }",
        "double f(double x, int n) { return __builtin_ldexp(x, n); }",
    ];
    let x87 = |target: &str, level: &str, source: &str| -> Vec<String> {
        let (_, target_flags) = libm_calls::TARGETS.into_iter().find(|(name, _)| *name == target).expect("a target");
        let text = libm_calls::listing_of(target, target_flags, &["-fno-math-errno", level], source);
        assert!(!text.contains("ldexp"), "{target} {level}:\n{text}");
        let names = text.lines().filter_map(|line| line.split_whitespace().next());
        names.filter(|name| name.starts_with('f') && *name != "f").map(str::to_owned).collect()
    };
    if !tools::needs("x86_16-dos") || !tools::needs("x86_32-linux") {
        return;
    }
    for level in ["-O1", "-O2", "-O3", "-Os"] {
        for source in SOURCES {
            let wide = x87("x86_32-linux", level, source);
            assert_eq!(wide.iter().filter(|name| *name == "fscale").count(), 1, "{level} {source}: {wide:?}");
            assert_eq!(x87("x86_16-dos", level, source), wide, "{level} {source}");
        }
    }
}
