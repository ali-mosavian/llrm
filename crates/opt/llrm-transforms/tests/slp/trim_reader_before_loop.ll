target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
define void @f(ptr noalias %d, ptr noalias %t, i32 %n, float %y0, float %y1, float %y2, float %y3, float %z0, float %z1, float %z2, float %z3) {
entry:
  %sub = fsub float %y0, %z0
  %0 = load float, ptr %t, align 4
  %add1 = fadd float %sub, %0
  %sub4 = fsub float %y1, %z1
  %1 = getelementptr inbounds nuw i8, ptr %t, i64 4
  %2 = load float, ptr %1, align 4
  %add7 = fadd float %sub4, %2
  %sub10 = fsub float %y2, %z2
  %3 = getelementptr inbounds nuw i8, ptr %t, i64 8
  %4 = load float, ptr %3, align 4
  %add13 = fadd float %sub10, %4
  %sub16 = fsub float %y3, %z3
  %5 = getelementptr inbounds nuw i8, ptr %t, i64 12
  %6 = load float, ptr %5, align 4
  %add19 = fadd float %sub16, %6
  br label %do.body

do.body:
  %p0_3.0 = phi float [ %z3, %entry ], [ %add46, %do.body ]
  %p0_2.0 = phi float [ %y2, %entry ], [ %add42, %do.body ]
  %p0_1.0 = phi float [ %z1, %entry ], [ %add38, %do.body ]
  %p0_0.0 = phi float [ %z0, %entry ], [ %add34, %do.body ]
  %n.addr.0 = phi i32 [ %n, %entry ], [ %dec, %do.body ]
  %add = fadd float %y0, %p0_0.0
  %sub2 = fsub float %sub, %add
  %add3 = fadd float %y1, %p0_1.0
  %sub8 = fsub float %sub4, %add3
  %add9 = fadd float %y2, %p0_2.0
  %sub14 = fsub float %sub10, %add9
  %add15 = fadd float %y3, %p0_3.0
  %sub20 = fsub float %sub16, %add15
  %sub33 = fsub float %sub2, %sub
  %add34 = fadd float %sub33, %add1
  %sub37 = fsub float %sub8, %sub4
  %add38 = fadd float %sub37, %add7
  %sub41 = fsub float %sub14, %sub10
  %add42 = fadd float %sub41, %add13
  %sub45 = fsub float %sub20, %sub16
  %add46 = fadd float %sub45, %add19
  %dec = add nsw i32 %n.addr.0, -1
  %7 = icmp sgt i32 %n.addr.0, 1
  br i1 %7, label %do.body, label %do.end

do.end:
  %8 = getelementptr inbounds nuw i8, ptr %d, i64 12
  %9 = getelementptr inbounds nuw i8, ptr %d, i64 8
  %10 = getelementptr inbounds nuw i8, ptr %d, i64 4
  store float %add34, ptr %d, align 4
  store float %add38, ptr %10, align 4
  store float %add42, ptr %9, align 4
  store float %add46, ptr %8, align 4
  ret void
}
