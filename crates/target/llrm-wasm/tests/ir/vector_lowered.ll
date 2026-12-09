target datalayout = "e-m:e-p:32:32-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20"
target triple = "wasm32-unknown-unknown"

define void @add16(ptr %p, ptr %q, ptr %r) {
  %a = load <32 x i16>, ptr %p, align 2
  %b = load <32 x i16>, ptr %q, align 2
  %c = add <32 x i16> %a, %b
  store <32 x i16> %c, ptr %r, align 2
  ret void
}

define internal <4 x i32> @mul_there(<4 x i32> %a, <4 x i32> %b) noinline {
  %c = mul <4 x i32> %a, %b
  ret <4 x i32> %c
}

; arguments, an sret result and a phi of a vector (sixteen bytes: a wider
; result slot needs stack realignment, which wasm refuses)
define void @call(ptr %p, ptr %q, ptr %r) {
entry:
  %a = load <4 x i32>, ptr %p, align 4
  %b = load <4 x i32>, ptr %q, align 4
  %first = extractelement <4 x i32> %a, i32 0
  %even = icmp eq i32 %first, 0
  br i1 %even, label %done, label %some
some:
  %m = call <4 x i32> @mul_there(<4 x i32> %a, <4 x i32> %b)
  br label %done
done:
  %v = phi <4 x i32> [ %m, %some ], [ %b, %entry ]
  store <4 x i32> %v, ptr %r, align 4
  ret void
}

define void @pick(ptr %p, ptr %q, ptr %r) {
  %a = load <4 x i32>, ptr %p, align 4
  %b = load <4 x i32>, ptr %q, align 4
  %x = extractelement <4 x i32> %b, i32 1
  %i = insertelement <4 x i32> %a, i32 %x, i32 2
  %s = shufflevector <4 x i32> %i, <4 x i32> %b, <4 x i32> <i32 3, i32 6, i32 0, i32 2>
  %c = icmp slt <4 x i32> %s, %b
  %m = select <4 x i1> %c, <4 x i32> %s, <4 x i32> %a
  store <4 x i32> %m, ptr %r, align 4
  ret void
}

; one condition for the whole vector, and a vector of one lane
define void @either(ptr %p, ptr %q, ptr %r) {
  %a = load <4 x i32>, ptr %p, align 4
  %b = load <4 x i32>, ptr %q, align 4
  %x = extractelement <4 x i32> %a, i32 0
  %y = extractelement <4 x i32> %b, i32 0
  %c = icmp slt i32 %x, %y
  %v = select i1 %c, <4 x i32> %a, <4 x i32> %b
  store <4 x i32> %v, ptr %r, align 4
  %one = load <1 x i32>, ptr %q, align 4
  %two = add <1 x i32> %one, %one
  %at = getelementptr i8, ptr %r, i32 16
  store <1 x i32> %two, ptr %at, align 4
  ret void
}

; an odd lane count, loaded and stored as a quadword and a word
define void @odd(ptr %p, ptr %q, ptr %r) {
  %a = load <3 x i32>, ptr %p
  %b = load <3 x i32>, ptr %q
  %c = sub <3 x i32> %a, %b
  store <3 x i32> %c, ptr %r
  ret void
}

define void @convert(ptr %p, ptr %q, ptr %r) {
  %a = load <4 x i8>, ptr %p, align 1
  %b = load <4 x i8>, ptr %q, align 1
  %s = sext <4 x i8> %a to <4 x i32>
  %z = zext <4 x i8> %b to <4 x i32>
  %c = add <4 x i32> %s, %z
  %f = sitofp <4 x i32> %c to <4 x float>
  %g = fadd <4 x float> %f, %f
  %i = fptosi <4 x float> %g to <4 x i32>
  store <4 x i32> %i, ptr %r, align 4
  ret void
}

declare i32 @llvm.vector.reduce.add.v8i32(<8 x i32>)

define void @reduce(ptr %p, ptr %q, ptr %r) {
  %a = load <8 x i32>, ptr %p, align 4
  %s = call i32 @llvm.vector.reduce.add.v8i32(<8 x i32> %a)
  store i32 %s, ptr %r, align 4
  ret void
}

; a lane written at a run-time position: of four, sixteen and three lanes, and
; of lanes under a byte
define void @put(ptr %p, ptr %r, i32 %at, i32 %x) {
  %a = load <4 x i32>, ptr %p, align 4
  %v = insertelement <4 x i32> %a, i32 %x, i32 %at
  store <4 x i32> %v, ptr %r, align 4
  %b = load <16 x i8>, ptr %p, align 1
  %c = trunc i32 %x to i8
  %far = mul i32 %at, 5
  %w = insertelement <16 x i8> %b, i8 %c, i32 %far
  %q = getelementptr i8, ptr %r, i32 16
  store <16 x i8> %w, ptr %q, align 1
  %d = load <3 x i32>, ptr %p, align 4
  %k = urem i32 %at, 3
  %u = insertelement <3 x i32> %d, i32 %x, i32 %k
  %s = getelementptr i8, ptr %r, i32 32
  store <3 x i32> %u, ptr %s, align 4
  %h = load <8 x i16>, ptr %p, align 2
  %low = icmp slt <8 x i16> %h, zeroinitializer
  %bit = trunc i32 %x to i1
  %set = insertelement <8 x i1> %low, i1 %bit, i32 %at
  %z = zext <8 x i1> %set to <8 x i16>
  %t = getelementptr i8, ptr %r, i32 48
  store <8 x i16> %z, ptr %t, align 2
  ret void
}
