//! `copysign` of two variables on SSE was refused (`-c`) or written as
//! `orps xmm0, xmmword ptr [xmm1]` (`-S`): the bitwise float node took its
//! second register for the address of a pool mask.

#[path = "common/gcc_reference.rs"]
mod gcc_reference;
#[path = "common/libm_calls.rs"]
mod libm_calls;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// The sign of one register on the magnitude of another, both widths and
/// mixed, and the vector compares SSE makes of two `cmpps` (`ueq`, `one`).
const SOURCE: &str = "\
float csf(float a, float b) { return __builtin_copysignf(a, b); }
double csd(double a, double b) { return __builtin_copysign(a, b); }
double csdf(double a, float b) { return __builtin_copysign(a, b); }
float csfd(float a, double b) { return __builtin_copysignf(a, b); }
void ueq(const float *a, const float *b, int *r) {
    for (int i = 0; i < 8; i++) r[i] = !__builtin_islessgreater(a[i], b[i]);
}
void one(const float *a, const float *b, int *r) {
    for (int i = 0; i < 8; i++) r[i] = __builtin_islessgreater(a[i], b[i]);
}
";

const MAIN: &str = "\
#include <stdio.h>
#include <string.h>
float csf(float, float); double csd(double, double);
double csdf(double, float); float csfd(float, double);
void ueq(const float *, const float *, int *); void one(const float *, const float *, int *);
static void f(float x) { unsigned u; memcpy(&u, &x, 4); printf(\"%08x \", u); }
static void d(double x) { unsigned long long u; memcpy(&u, &x, 8); printf(\"%016llx \", u); }
int main(void) {
    static volatile float v[] = {0.0f, -0.0f, 1.5f, -1.5f, __builtin_inff(), -__builtin_inff(),
                                 __builtin_nanf(\"\"), -__builtin_nanf(\"\")};
    float a[8], b[8];
    int r[8];
    for (int i = 0; i < 8; i++) {
        for (int j = 0; j < 8; j++) {
            f(csf(v[i], v[j])); d(csd(v[i], v[j])); d(csdf(v[i], v[j])); f(csfd(v[i], v[j]));
        }
        printf(\"\\n\");
    }
    for (int k = 0; k < 8; k++) {
        for (int i = 0; i < 8; i++) { a[i] = v[i]; b[i] = v[(i + k) & 7]; }
        ueq(a, b, r);
        for (int i = 0; i < 8; i++) printf(\"%d \", r[i]);
        one(a, b, r);
        for (int i = 0; i < 8; i++) printf(\"%d \", r[i]);
    }
    printf(\"\\n\");
    return 0;
}
";

/// The bits every pair gives equal gcc's, at -O1, -O2 and -Os.
#[test]
fn copysign_and_two_part_compares_give_gccs_bits() {
    if !cfg!(target_arch = "x86_64") {
        return;
    }
    gcc_reference::runs_as_gccs_build("fp-logic-regs", SOURCE, MAIN, &[], &[]);
}

/// No `orps` or `andps` reads memory through an xmm register.
#[test]
fn a_bitwise_float_instruction_never_addresses_through_an_xmm_register() {
    let target = "x86_64-linux";
    if !tools::needs(target) {
        return;
    }
    let text = libm_calls::listing_of(target, &[], &[], SOURCE);
    let bad: Vec<&str> = text.lines().filter(|line| line.contains("[xmm")).collect();
    assert!(bad.is_empty(), "{bad:?}\n{text}");
    assert!(text.lines().any(|line| line.trim_start().starts_with("orps") && !line.contains("ptr")), "{text}");
}
