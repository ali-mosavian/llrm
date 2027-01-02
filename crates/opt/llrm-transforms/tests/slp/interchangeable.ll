target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"

define void @mul_shl(ptr noalias %d, ptr noalias %a, ptr noalias %b) {
  %d0 = getelementptr inbounds i32, ptr %d, i64 0
  %a0 = getelementptr inbounds i32, ptr %a, i64 0
  %b0 = getelementptr inbounds i32, ptr %b, i64 0
  %d1 = getelementptr inbounds i32, ptr %d, i64 1
  %a1 = getelementptr inbounds i32, ptr %a, i64 1
  %b1 = getelementptr inbounds i32, ptr %b, i64 1
  %d2 = getelementptr inbounds i32, ptr %d, i64 2
  %a2 = getelementptr inbounds i32, ptr %a, i64 2
  %b2 = getelementptr inbounds i32, ptr %b, i64 2
  %d3 = getelementptr inbounds i32, ptr %d, i64 3
  %a3 = getelementptr inbounds i32, ptr %a, i64 3
  %b3 = getelementptr inbounds i32, ptr %b, i64 3
  %xa0 = load i32, ptr %a0, align 4
  %xa1 = load i32, ptr %a1, align 4
  %xa2 = load i32, ptr %a2, align 4
  %xa3 = load i32, ptr %a3, align 4
  %r0 = mul nsw i32 %xa0, 3
  %r1 = mul nsw i32 %xa1, 5
  %r2 = shl nsw i32 %xa2, 2
  %r3 = mul nsw i32 %xa3, 7
  store i32 %r0, ptr %d0, align 4
  store i32 %r1, ptr %d1, align 4
  store i32 %r2, ptr %d2, align 4
  store i32 %r3, ptr %d3, align 4
  ret void
}

define void @add_sub(ptr noalias %d, ptr noalias %a, ptr noalias %b) {
  %d0 = getelementptr inbounds i32, ptr %d, i64 0
  %a0 = getelementptr inbounds i32, ptr %a, i64 0
  %b0 = getelementptr inbounds i32, ptr %b, i64 0
  %d1 = getelementptr inbounds i32, ptr %d, i64 1
  %a1 = getelementptr inbounds i32, ptr %a, i64 1
  %b1 = getelementptr inbounds i32, ptr %b, i64 1
  %d2 = getelementptr inbounds i32, ptr %d, i64 2
  %a2 = getelementptr inbounds i32, ptr %a, i64 2
  %b2 = getelementptr inbounds i32, ptr %b, i64 2
  %d3 = getelementptr inbounds i32, ptr %d, i64 3
  %a3 = getelementptr inbounds i32, ptr %a, i64 3
  %b3 = getelementptr inbounds i32, ptr %b, i64 3
  %xa0 = load i32, ptr %a0, align 4
  %xa1 = load i32, ptr %a1, align 4
  %xa2 = load i32, ptr %a2, align 4
  %xa3 = load i32, ptr %a3, align 4
  %r0 = add nuw nsw i32 %xa0, 3
  %r1 = sub nuw nsw i32 %xa1, 5
  %r2 = add nuw nsw i32 %xa2, 9
  %r3 = add nuw nsw i32 %xa3, 7
  store i32 %r0, ptr %d0, align 4
  store i32 %r1, ptr %d1, align 4
  store i32 %r2, ptr %d2, align 4
  store i32 %r3, ptr %d3, align 4
  ret void
}

define void @double(ptr noalias %d, ptr noalias %a, ptr noalias %b) {
  %d0 = getelementptr inbounds i32, ptr %d, i64 0
  %a0 = getelementptr inbounds i32, ptr %a, i64 0
  %b0 = getelementptr inbounds i32, ptr %b, i64 0
  %d1 = getelementptr inbounds i32, ptr %d, i64 1
  %a1 = getelementptr inbounds i32, ptr %a, i64 1
  %b1 = getelementptr inbounds i32, ptr %b, i64 1
  %d2 = getelementptr inbounds i32, ptr %d, i64 2
  %a2 = getelementptr inbounds i32, ptr %a, i64 2
  %b2 = getelementptr inbounds i32, ptr %b, i64 2
  %d3 = getelementptr inbounds i32, ptr %d, i64 3
  %a3 = getelementptr inbounds i32, ptr %a, i64 3
  %b3 = getelementptr inbounds i32, ptr %b, i64 3
  %xa0 = load i32, ptr %a0, align 4
  %xa1 = load i32, ptr %a1, align 4
  %xa2 = load i32, ptr %a2, align 4
  %xa3 = load i32, ptr %a3, align 4
  %xb0 = load i32, ptr %b0, align 4
  %xb1 = load i32, ptr %b1, align 4
  %xb2 = load i32, ptr %b2, align 4
  %xb3 = load i32, ptr %b3, align 4
  %r0 = add nsw i32 %xa0, %xa0
  %r1 = shl nsw i32 %xa1, 1
  %r2 = add nsw i32 %xa2, %xa2
  %r3 = add nsw i32 %xa3, %xa3
  store i32 %r0, ptr %d0, align 4
  store i32 %r1, ptr %d1, align 4
  store i32 %r2, ptr %d2, align 4
  store i32 %r3, ptr %d3, align 4
  ret void
}

define void @identity(ptr noalias %d, ptr noalias %a, ptr noalias %b) {
  %d0 = getelementptr inbounds i32, ptr %d, i64 0
  %a0 = getelementptr inbounds i32, ptr %a, i64 0
  %b0 = getelementptr inbounds i32, ptr %b, i64 0
  %d1 = getelementptr inbounds i32, ptr %d, i64 1
  %a1 = getelementptr inbounds i32, ptr %a, i64 1
  %b1 = getelementptr inbounds i32, ptr %b, i64 1
  %d2 = getelementptr inbounds i32, ptr %d, i64 2
  %a2 = getelementptr inbounds i32, ptr %a, i64 2
  %b2 = getelementptr inbounds i32, ptr %b, i64 2
  %d3 = getelementptr inbounds i32, ptr %d, i64 3
  %a3 = getelementptr inbounds i32, ptr %a, i64 3
  %b3 = getelementptr inbounds i32, ptr %b, i64 3
  %xa0 = load i32, ptr %a0, align 4
  %xa1 = load i32, ptr %a1, align 4
  %xa2 = load i32, ptr %a2, align 4
  %xa3 = load i32, ptr %a3, align 4
  %r0 = and i32 %xa0, 12
  %r1 = or i32 %xa1, 0
  %r2 = and i32 %xa2, 15
  %r3 = and i32 %xa3, 6
  store i32 %r0, ptr %d0, align 4
  store i32 %r1, ptr %d1, align 4
  store i32 %r2, ptr %d2, align 4
  store i32 %r3, ptr %d3, align 4
  ret void
}

define void @fsub(ptr noalias %d, ptr noalias %a, ptr noalias %b) {
  %d0 = getelementptr inbounds float, ptr %d, i64 0
  %a0 = getelementptr inbounds float, ptr %a, i64 0
  %b0 = getelementptr inbounds float, ptr %b, i64 0
  %d1 = getelementptr inbounds float, ptr %d, i64 1
  %a1 = getelementptr inbounds float, ptr %a, i64 1
  %b1 = getelementptr inbounds float, ptr %b, i64 1
  %d2 = getelementptr inbounds float, ptr %d, i64 2
  %a2 = getelementptr inbounds float, ptr %a, i64 2
  %b2 = getelementptr inbounds float, ptr %b, i64 2
  %d3 = getelementptr inbounds float, ptr %d, i64 3
  %a3 = getelementptr inbounds float, ptr %a, i64 3
  %b3 = getelementptr inbounds float, ptr %b, i64 3
  %xa0 = load float, ptr %a0, align 4
  %xa1 = load float, ptr %a1, align 4
  %xa2 = load float, ptr %a2, align 4
  %xa3 = load float, ptr %a3, align 4
  %r0 = fadd float %xa0, 3.0
  %r1 = fsub float %xa1, 5.0
  %r2 = fadd float %xa2, 9.0
  %r3 = fadd float %xa3, 7.0
  store float %r0, ptr %d0, align 4
  store float %r1, ptr %d1, align 4
  store float %r2, ptr %d2, align 4
  store float %r3, ptr %d3, align 4
  ret void
}

define void @compare(ptr noalias %d, ptr noalias %a, ptr noalias %b) {
  %d0 = getelementptr inbounds i32, ptr %d, i64 0
  %a0 = getelementptr inbounds i32, ptr %a, i64 0
  %b0 = getelementptr inbounds i32, ptr %b, i64 0
  %d1 = getelementptr inbounds i32, ptr %d, i64 1
  %a1 = getelementptr inbounds i32, ptr %a, i64 1
  %b1 = getelementptr inbounds i32, ptr %b, i64 1
  %d2 = getelementptr inbounds i32, ptr %d, i64 2
  %a2 = getelementptr inbounds i32, ptr %a, i64 2
  %b2 = getelementptr inbounds i32, ptr %b, i64 2
  %d3 = getelementptr inbounds i32, ptr %d, i64 3
  %a3 = getelementptr inbounds i32, ptr %a, i64 3
  %b3 = getelementptr inbounds i32, ptr %b, i64 3
  %xa0 = load i32, ptr %a0, align 4
  %xa1 = load i32, ptr %a1, align 4
  %xa2 = load i32, ptr %a2, align 4
  %xa3 = load i32, ptr %a3, align 4
  %xb0 = load i32, ptr %b0, align 4
  %xb1 = load i32, ptr %b1, align 4
  %xb2 = load i32, ptr %b2, align 4
  %xb3 = load i32, ptr %b3, align 4
  %c0 = icmp ult i32 %xa0, 4
  %r0 = select i1 %c0, i32 %xb0, i32 7
  %c1 = icmp eq i32 %xa1, 0
  %r1 = select i1 %c1, i32 %xb1, i32 7
  %c2 = icmp ult i32 %xa2, 9
  %r2 = select i1 %c2, i32 %xb2, i32 7
  %c3 = icmp ult i32 %xa3, 6
  %r3 = select i1 %c3, i32 %xb3, i32 7
  store i32 %r0, ptr %d0, align 4
  store i32 %r1, ptr %d1, align 4
  store i32 %r2, ptr %d2, align 4
  store i32 %r3, ptr %d3, align 4
  ret void
}

define void @swapped(ptr noalias %d, ptr noalias %a, ptr noalias %b) {
  %d0 = getelementptr inbounds i32, ptr %d, i64 0
  %a0 = getelementptr inbounds i32, ptr %a, i64 0
  %b0 = getelementptr inbounds i32, ptr %b, i64 0
  %d1 = getelementptr inbounds i32, ptr %d, i64 1
  %a1 = getelementptr inbounds i32, ptr %a, i64 1
  %b1 = getelementptr inbounds i32, ptr %b, i64 1
  %d2 = getelementptr inbounds i32, ptr %d, i64 2
  %a2 = getelementptr inbounds i32, ptr %a, i64 2
  %b2 = getelementptr inbounds i32, ptr %b, i64 2
  %d3 = getelementptr inbounds i32, ptr %d, i64 3
  %a3 = getelementptr inbounds i32, ptr %a, i64 3
  %b3 = getelementptr inbounds i32, ptr %b, i64 3
  %xa0 = load i32, ptr %a0, align 4
  %xa1 = load i32, ptr %a1, align 4
  %xa2 = load i32, ptr %a2, align 4
  %xa3 = load i32, ptr %a3, align 4
  %xb0 = load i32, ptr %b0, align 4
  %xb1 = load i32, ptr %b1, align 4
  %xb2 = load i32, ptr %b2, align 4
  %xb3 = load i32, ptr %b3, align 4
  %c0 = icmp slt i32 %xa0, %xb0
  %r0 = select i1 %c0, i32 %xb0, i32 7
  %c1 = icmp sgt i32 %xb1, %xa1
  %r1 = select i1 %c1, i32 %xb1, i32 7
  %c2 = icmp slt i32 %xa2, %xb2
  %r2 = select i1 %c2, i32 %xb2, i32 7
  %c3 = icmp slt i32 %xa3, %xb3
  %r3 = select i1 %c3, i32 %xb3, i32 7
  store i32 %r0, ptr %d0, align 4
  store i32 %r1, ptr %d1, align 4
  store i32 %r2, ptr %d2, align 4
  store i32 %r3, ptr %d3, align 4
  ret void
}
