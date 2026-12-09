//! A result `{ i64, double }` is `x0` and `d0`, as `RetCC_AArch64_AAPCS` counts
//! integer and float registers apart. Ours returned the double in `d1` and read
//! a callee's from `d1`, so gcc's callers and callees saw garbage.

#[path = "support/abi_run.rs"]
mod abi_run;

const IR: &str = r#"
define { i64, double } @ours(i64 %a, double %b) {
  %x = insertvalue { i64, double } undef, i64 %a, 0
  %y = insertvalue { i64, double } %x, double %b, 1
  ret { i64, double } %y
}
declare { i64, double } @theirs(i64, double)
define double @call_theirs() {
  %r = call { i64, double } @theirs(i64 7, double 2.5)
  %d = extractvalue { i64, double } %r, 1
  ret double %d
}
"#;

/// gcc cannot write a `{ i64, double }` result (its C ABI puts such a struct in
/// `x0`, `x1`), so both halves are assembly.
const C: &str = r#"
__asm__(".globl theirs\ntheirs:\n add x0, x0, #1\n fadd d0, d0, d0\n ret\n");
double call_theirs(void);
int main(void) {
    long a;
    double b;
    __asm__ volatile("mov x0, %2\n fmov d0, %d3\n bl ours\n mov %0, x0\n fmov %d1, d0"
                     : "=r"(a), "=w"(b)
                     : "r"(41L), "w"(1.5)
                     : "x0", "x1", "x2", "x3", "x4", "x5", "x6", "x7", "x8", "x9", "x10", "x11", "x12", "x13",
                       "x14", "x15", "x16", "x17", "x30", "d0", "d1", "d2", "d3", "d4", "d5", "d6", "d7",
                       "cc", "memory");
    if (a != 41 || b != 1.5) return 1;
    return call_theirs() == 5.0 ? 0 : 2;
}
"#;

#[test]
fn a_result_of_an_integer_and_a_double_is_x0_and_d0() {
    abi_run::run(IR, C);
}
