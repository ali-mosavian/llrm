//! `long double` is binary128 on arm64 Linux: operations are `tf` calls with
//! `q` register arguments. Each kernel is built by this compiler from the
//! pinned clang's un-optimized IR, linked statically with the cross gcc (its
//! libgcc has the `tf` routines) and run under `qemu-aarch64`.

mod support;

fn output(kernel: &str) -> Option<String> {
    support::output(kernel, "-O2")
}

/// Register-to-register moves of an `f128` were `fmov d`: 64 of its 128 bits.
/// The kernel printed `0 0` for `28 773`.
#[test]
fn the_long_double_kernel_prints_what_gcc_prints() {
    if let Some(said) = output("long_double") {
        assert_eq!(said, "28 773\n");
    }
}

/// `sitofp i32 7 to fp128` folded to a double's bits: `mix(7, x, 2, y, 100)`
/// printed 6 for 111.
#[test]
fn integers_converted_to_long_double_keep_their_value() {
    if let Some(said) = output("long_double_mix") {
        assert_eq!(said, "111\n");
    }
}

/// A call's `f128` result that the allocator spilled from `v0` was stored with
/// `str d0`, 64 of its 128 bits (the width came from the register, and a
/// physical one is never wide). A QB module computed 2^3 as 4, and
/// `power(2, n)` was 1 for every `n`.
#[test]
fn a_spilled_long_double_call_result_keeps_all_its_bits() {
    if let Some(said) = output("long_double_spill") {
        assert_eq!(said, "1 2 4 8 16 32 64 128 256 \n");
    }
}

/// `x + x + x` is `x * 3.0L`, and the factor held a double's bits: `thrice(7)`
/// printed 0 for 21 at `-O1` and `-O2`, and `-Os` did not compile.
/// Only `fp128` was wrong: the x87's and m68k's `long double` printed 21 before
/// too. m68k has no test, as its libgcc does not follow the 68000 convention.
#[test]
fn the_factor_of_a_repeated_long_double_term_is_a_long_double() {
    for level in ["-O1", "-O2", "-Os"] {
        if let Some(said) = support::output("long_double_fast_factor", level) {
            assert_eq!(said, "21\n", "{level}");
        }
    }
}

/// `exp2l(n)` is `ldexpl(1, n)`, and that 1 is a `long double`.
#[test]
fn exp2l_of_an_int_is_the_power_of_two() {
    for level in ["-O1", "-O2", "-Os"] {
        if let Some(said) = support::output("long_double_exp2_of_int", level) {
            assert_eq!(said, "1024\n0.125\n", "{level}");
        }
    }
}
