target triple = "wasm32-unknown-unknown"

define <32 x i16> @a(<32 x i16> %x) {
  ret <32 x i16> %x
}

define <4 x float> @b(<4 x float> %x, i32 %n) {
  ret <4 x float> %x
}

define <3 x i32> @c(<3 x i32> %x) {
  ret <3 x i32> %x
}

define <4 x i8> @d(<4 x i8> %x) {
  ret <4 x i8> %x
}

define <2 x i64> @e(<2 x i64> %x, <2 x double> %y) {
  ret <2 x i64> %x
}

define <1 x i32> @f(<1 x i32> %x) {
  ret <1 x i32> %x
}

define <8 x i1> @g(<8 x i1> %x) {
  ret <8 x i1> %x
}
