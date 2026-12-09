//! A vector wider than a register is passed as halves, low half first, each in
//! the next `q` register (`getVectorTypeBreakdown`); gcc's homogeneous vector
//! aggregate of two `q` values is the same registers. The parent refused it.

#[path = "support/abi_run.rs"]
mod abi_run;

const IR: &str = r#"
define <8 x i32> @w(<8 x i32> %a, <8 x i32> %b) {
  %r = add <8 x i32> %a, %b
  ret <8 x i32> %r
}
declare <8 x i32> @gw(<8 x i32>, <8 x i32>)
define <8 x i32> @call_w(<8 x i32> %a, <8 x i32> %b) {
  %r = call <8 x i32> @gw(<8 x i32> %b, <8 x i32> %a)
  ret <8 x i32> %r
}
define <4 x i64> @wide64(<4 x i64> %a) {
  %r = add <4 x i64> %a, %a
  ret <4 x i64> %r
}
"#;

const C: &str = r#"
typedef int v4i32 __attribute__((vector_size(16)));
typedef long v2i64 __attribute__((vector_size(16)));
struct P { v4i32 lo, hi; };
struct Q { v2i64 lo, hi; };
struct P w(struct P, struct P);
struct P call_w(struct P, struct P);
struct Q wide64(struct Q);
struct P gw(struct P a, struct P b) { struct P r = { a.lo - b.lo, a.hi - b.hi }; return r; }
int main(void) {
    struct P a = { { 1, 2, 3, 4 }, { 5, 6, 7, 8 } }, b = { { 10, 20, 30, 40 }, { 50, 60, 70, 80 } };
    struct P s = w(a, b), t = call_w(a, b);
    for (int i = 0; i < 4; i++) {
        if (s.lo[i] != a.lo[i] + b.lo[i] || s.hi[i] != a.hi[i] + b.hi[i]) return 1;
        if (t.lo[i] != b.lo[i] - a.lo[i] || t.hi[i] != b.hi[i] - a.hi[i]) return 2;
    }
    struct Q q = { { 3, 4 }, { 5, 6 } };
    struct Q d = wide64(q);
    return d.lo[0] == 6 && d.lo[1] == 8 && d.hi[0] == 10 && d.hi[1] == 12 ? 0 : 3;
}
"#;

#[test]
fn a_wide_vector_is_passed_as_halves_in_consecutive_q_registers() {
    abi_run::run(IR, C);
}
