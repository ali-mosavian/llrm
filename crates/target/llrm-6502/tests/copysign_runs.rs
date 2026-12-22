//! `copysign` was refused on the 6502 ("soften a float result" of `FCopySign`).

mod common;

use llrm_6502::driver::{Level, Request, assembly};

/// `check` counts the pairs of ±0, ±1.5, ±inf and ±NaN whose `copysign` is not
/// the magnitude bits of the first with the sign bit of the second, `float` and
/// `double`, and the mixed `double` with a widened `float` sign and `float`
/// with a narrowed `double` one.
fn program() -> String {
    let singles = [0u32, 0x8000_0000, 0x3fc0_0000, 0xbfc0_0000, 0x7f80_0000, 0xff80_0000, 0x7fc0_0000, 0xffc0_0000];
    let doubles = singles.map(|bits| f64::from(f32::from_bits(bits)).to_bits());
    let table =
        |ty: &str, bits: Vec<String>| bits.iter().map(|bits| format!("{ty} {bits}")).collect::<Vec<_>>().join(", ");
    let singles = table("i32", singles.iter().map(|bits| (*bits as i32).to_string()).collect());
    let doubles = table("i64", doubles.iter().map(|bits| (*bits as i64).to_string()).collect());
    format!(
        "target datalayout = \"{}\"
@f = internal constant [8 x i32] [{singles}]
@d = internal constant [8 x i64] [{doubles}]

declare float @llvm.copysign.f32(float, float)
declare double @llvm.copysign.f64(double, double)

define float @csf(float %a, float %b) noinline {{
  %r = call float @llvm.copysign.f32(float %a, float %b)
  ret float %r
}}

define double @csd(double %a, double %b) noinline {{
  %r = call double @llvm.copysign.f64(double %a, double %b)
  ret double %r
}}

define double @csm(double %a, float %b) noinline {{
  %e = fpext float %b to double
  %r = call double @llvm.copysign.f64(double %a, double %e)
  ret double %r
}}

define float @csn(float %a, double %b) noinline {{
  %t = fptrunc double %b to float
  %r = call float @llvm.copysign.f32(float %a, float %t)
  ret float %r
}}

define i8 @check() {{
entry:
  br label %loop
loop:
  %k = phi i16 [ 0, %entry ], [ %next, %loop ]
  %bad = phi i8 [ 0, %entry ], [ %sum4, %loop ]
  %i = lshr i16 %k, 3
  %j = and i16 %k, 7
  %fi = getelementptr i32, ptr @f, i16 %i
  %fj = getelementptr i32, ptr @f, i16 %j
  %di = getelementptr i64, ptr @d, i16 %i
  %dj = getelementptr i64, ptr @d, i16 %j
  %a32 = load i32, ptr %fi
  %b32 = load i32, ptr %fj
  %a64 = load i64, ptr %di
  %b64 = load i64, ptr %dj
  %af = bitcast i32 %a32 to float
  %bf = bitcast i32 %b32 to float
  %ad = bitcast i64 %a64 to double
  %bd = bitcast i64 %b64 to double
  %m32 = and i32 %a32, 2147483647
  %s32 = and i32 %b32, -2147483648
  %want32 = or i32 %m32, %s32
  %m64 = and i64 %a64, 9223372036854775807
  %s64 = and i64 %b64, -9223372036854775808
  %want64 = or i64 %m64, %s64
  %rf = call float @csf(float %af, float %bf)
  %rd = call double @csd(double %ad, double %bd)
  %gf = bitcast float %rf to i32
  %gd = bitcast double %rd to i64
  %rm = call double @csm(double %ad, float %bf)
  %rn = call float @csn(float %af, double %bd)
  %gm = bitcast double %rm to i64
  %gn = bitcast float %rn to i32
  %sx = zext i32 %s32 to i64
  %sh = shl i64 %sx, 32
  %wantm = or i64 %m64, %sh
  %sy = lshr i64 %s64, 32
  %sz = trunc i64 %sy to i32
  %wantn = or i32 %m32, %sz
  %e3 = icmp ne i64 %gm, %wantm
  %e4 = icmp ne i32 %gn, %wantn
  %z3 = zext i1 %e3 to i8
  %z4 = zext i1 %e4 to i8
  %e1 = icmp ne i32 %gf, %want32
  %e2 = icmp ne i64 %gd, %want64
  %z1 = zext i1 %e1 to i8
  %z2 = zext i1 %e2 to i8
  %sum1 = add i8 %bad, %z1
  %sum2 = add i8 %sum1, %z2
  %sum3 = add i8 %sum2, %z3
  %sum4 = add i8 %sum3, %z4
  %next = add i16 %k, 1
  %more = icmp ult i16 %next, 64
  br i1 %more, label %loop, label %done
done:
  ret i8 %sum4
}}
",
        common::pipeline::datalayout()
    )
}

#[test]
fn copysign_on_sim65_moves_the_sign_bit_of_every_pair() {
    for (name, level) in [("O1", Level::O1), ("O2", Level::O2), ("Os", Level::Os)] {
        let compiled = assembly(&program(), &Request::new(level)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let functions: String =
            compiled.lines().filter(|line| !line.contains(" = $")).map(|line| format!("{line}\n")).collect();
        let main = "  lda #0\n  sta rc0\n  lda #$F0\n  sta rc1\n  jsr check\n";
        assert_eq!(common::run_with(&format!("copysign-{name}"), main, &functions), 0, "{name}: wrong pairs");
    }
}
