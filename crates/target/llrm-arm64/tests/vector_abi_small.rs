//! A vector whose lanes the register type widens (`<4 x i8>` in a `<4 x i16>`,
//! `getRegisterTypeForCallingConv`) is passed any-extended in `d0` and cut
//! back by the callee; a result is returned the same way. The parent refused
//! "a vector the calling convention widens or promotes". gcc's half passes and
//! reads the `<4 x i16>` the pin's llc uses.

#[path = "support/abi_run.rs"]
mod abi_run;

const IR: &str = r#"
define <4 x i8> @inc(<4 x i8> %a) {
  %r = add <4 x i8> %a, <i8 1, i8 1, i8 1, i8 1>
  ret <4 x i8> %r
}
declare <4 x i8> @gdouble(<4 x i8>)
define <4 x i8> @call_gdouble(<4 x i8> %a) {
  %r = call <4 x i8> @gdouble(<4 x i8> %a)
  ret <4 x i8> %r
}
"#;

const C: &str = r#"
typedef short v4i16 __attribute__((vector_size(8)));
v4i16 inc(v4i16);
v4i16 call_gdouble(v4i16);
v4i16 gdouble(v4i16 a) { return (a + a) & 0xff; }
int main(void) {
    v4i16 a = { 1, 2, 250, 255 };
    v4i16 r = inc(a);
    for (int i = 0; i < 4; i++)
        if ((r[i] & 0xff) != ((a[i] + 1) & 0xff)) return 1;
    v4i16 d = call_gdouble(a);
    for (int i = 0; i < 4; i++)
        if ((d[i] & 0xff) != ((a[i] * 2) & 0xff)) return 2;
    return 0;
}
"#;

#[test]
fn a_vector_of_small_lanes_is_passed_widened_in_d0() {
    abi_run::run(IR, C);
}
