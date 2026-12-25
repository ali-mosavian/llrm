target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"POSX!" = internal unnamed_addr global [7 x float] zeroinitializer, align 4
@"POSY!" = internal unnamed_addr global [7 x float] zeroinitializer, align 4
@"VELX!" = internal unnamed_addr global [7 x float] zeroinitializer, align 4
@"VELY!" = internal unnamed_addr global [7 x float] zeroinitializer, align 4

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn {
b1:
  %0 = tail call cc 1000 addrspace(1) i32 @"BENCHNBODYSINGLE&"()
  %1 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %0)
  %2 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %1)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %2)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

define cc 1000 i32 @"BENCHNBODYSINGLE&"() addrspace(1) "llrm-fp-eval"="x87-extended" memory(readwrite, argmem: none, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  br label %b5

b5:
  %0 = phi i16 [ %15, %b5 ], [ -15, %b1 ]
  %1 = phi i16 [ %14, %b5 ], [ -12, %b1 ]
  %2 = phi i16 [ %13, %b5 ], [ -24, %b1 ]
  %3 = sitofp i16 %0 to float
  %4 = getelementptr i8, ptr @"POSX!", i16 %2
  %5 = getelementptr i8, ptr %4, i16 24
  store float %3, ptr %5, align 4, !tbaa !4
  %6 = sitofp i16 %1 to float
  %7 = getelementptr i8, ptr @"POSY!", i16 %2
  %8 = getelementptr i8, ptr %7, i16 24
  store float %6, ptr %8, align 4, !tbaa !4
  %9 = getelementptr i8, ptr @"VELX!", i16 %2
  %10 = getelementptr i8, ptr %9, i16 24
  store float 0.000000e+00, ptr %10, align 4, !tbaa !4
  %11 = getelementptr i8, ptr @"VELY!", i16 %2
  %12 = getelementptr i8, ptr %11, i16 24
  store float 0.000000e+00, ptr %12, align 4, !tbaa !4
  %13 = add nsw i16 %2, 4
  %14 = add nsw i16 %1, 5
  %15 = add nsw i16 %0, 7
  %exitcond = icmp eq i16 %13, 0
  br i1 %exitcond, label %16, label %b5

16:
  br label %17

17:
  %18 = phi i16 [ %93, %b29 ], [ 1, %16 ]
  br label %19

19:
  %20 = phi i16 [ %46, %b21 ], [ 0, %17 ]
  %21 = phi i16 [ 0, %17 ], [ %45, %b21 ]
  %22 = getelementptr inbounds nuw [4 x i8], ptr @"POSX!", i16 %21
  %23 = load float, ptr %22, align 4, !tbaa !4
  %24 = getelementptr inbounds nuw [4 x i8], ptr @"POSY!", i16 %21
  %25 = load float, ptr %24, align 4, !tbaa !4
  br label %b20

b20:
  %26 = phi i16 [ %74, %b24 ], [ -24, %19 ]
  %27 = phi float [ 0.000000e+00, %19 ], [ %73, %b24 ]
  %28 = phi float [ 0.000000e+00, %19 ], [ %72, %b24 ]
  %29 = add i16 %20, %26
  %30 = icmp eq i16 %29, -24
  br i1 %30, label %b24, label %b22

b21:
  %31 = getelementptr inbounds nuw [4 x i8], ptr @"VELX!", i16 %21
  %32 = load float, ptr %31, align 4, !tbaa !4
  %33 = fadd float %73, %32
  %34 = fpround float %33 to float
  %35 = getelementptr inbounds nuw [4 x i8], ptr @"VELY!", i16 %21
  %36 = load float, ptr %35, align 4, !tbaa !4
  %37 = fadd float %72, %36
  %38 = fpround float %37 to float
  %39 = fmul float %34, 1.250000e-01
  %40 = fsub float %34, %39
  %41 = fpround float %40 to float
  store float %41, ptr %31, align 4, !tbaa !4
  %42 = fmul float %38, 1.250000e-01
  %43 = fsub float %38, %42
  %44 = fpround float %43 to float
  store float %44, ptr %35, align 4, !tbaa !4
  %45 = add nuw nsw i16 %21, 1
  %46 = add nsw i16 %20, -4
  %exitcond2 = icmp eq i16 %45, 6
  br i1 %exitcond2, label %47, label %19

47:
  br label %b28

b22:
  %48 = getelementptr i8, ptr @"POSX!", i16 %26
  %49 = getelementptr i8, ptr %48, i16 24
  %50 = load float, ptr %49, align 4, !tbaa !4
  %51 = fsub float %50, %23
  %52 = fpround float %51 to float
  %53 = getelementptr i8, ptr @"POSY!", i16 %26
  %54 = getelementptr i8, ptr %53, i16 24
  %55 = load float, ptr %54, align 4, !tbaa !4
  %56 = fsub float %55, %25
  %57 = fpround float %56 to float
  %58 = fmul float %52, %52
  %59 = fmul float %57, %57
  %60 = fadd float %58, %59
  %61 = fadd float %60, 1.000000e+00
  %62 = fpround float %61 to float
  %63 = fadd float %62, 1.000000e+00
  %64 = fdiv float 1.000000e+00, %63
  %65 = fpround float %64 to float
  %66 = fmul float %52, %65
  %67 = fadd float %27, %66
  %68 = fpround float %67 to float
  %69 = fmul float %57, %65
  %70 = fadd float %28, %69
  %71 = fpround float %70 to float
  br label %b24

b24:
  %72 = phi float [ %71, %b22 ], [ %28, %b20 ]
  %73 = phi float [ %68, %b22 ], [ %27, %b20 ]
  %74 = add nsw i16 %26, 4
  %exitcond1 = icmp eq i16 %74, 0
  br i1 %exitcond1, label %b21, label %b20

b28:
  %75 = phi i16 [ -24, %47 ], [ %92, %b28 ]
  %76 = getelementptr i8, ptr @"POSX!", i16 %75
  %77 = getelementptr i8, ptr %76, i16 24
  %78 = load float, ptr %77, align 4, !tbaa !4
  %79 = getelementptr i8, ptr @"VELX!", i16 %75
  %80 = getelementptr i8, ptr %79, i16 24
  %81 = load float, ptr %80, align 4, !tbaa !4
  %82 = fadd float %78, %81
  %83 = fpround float %82 to float
  store float %83, ptr %77, align 4, !tbaa !4
  %84 = getelementptr i8, ptr @"POSY!", i16 %75
  %85 = getelementptr i8, ptr %84, i16 24
  %86 = load float, ptr %85, align 4, !tbaa !4
  %87 = getelementptr i8, ptr @"VELY!", i16 %75
  %88 = getelementptr i8, ptr %87, i16 24
  %89 = load float, ptr %88, align 4, !tbaa !4
  %90 = fadd float %86, %89
  %91 = fpround float %90 to float
  store float %91, ptr %85, align 4, !tbaa !4
  %92 = add nsw i16 %75, 4
  %exitcond3 = icmp eq i16 %92, 0
  br i1 %exitcond3, label %b29, label %b28

b29:
  %93 = add nuw nsw i16 %18, 1
  %exitcond4 = icmp eq i16 %93, 1001
  br i1 %exitcond4, label %94, label %17

94:
  br label %b33

b33:
  %95 = phi i16 [ 1, %94 ], [ %121, %b33 ]
  %96 = phi i16 [ -24, %94 ], [ %120, %b33 ]
  %97 = phi float [ %119, %b33 ], [ 0.000000e+00, %94 ]
  %98 = getelementptr i8, ptr @"POSX!", i16 %96
  %99 = getelementptr i8, ptr %98, i16 24
  %100 = load float, ptr %99, align 4, !tbaa !4
  %101 = getelementptr i8, ptr @"POSY!", i16 %96
  %102 = getelementptr i8, ptr %101, i16 24
  %103 = load float, ptr %102, align 4, !tbaa !4
  %104 = fmul float %103, 3.000000e+00
  %105 = fadd float %100, %104
  %106 = getelementptr i8, ptr @"VELX!", i16 %96
  %107 = getelementptr i8, ptr %106, i16 24
  %108 = load float, ptr %107, align 4, !tbaa !4
  %109 = fmul float %108, 5.000000e+00
  %110 = fadd float %105, %109
  %111 = getelementptr i8, ptr @"VELY!", i16 %96
  %112 = getelementptr i8, ptr %111, i16 24
  %113 = load float, ptr %112, align 4, !tbaa !4
  %114 = fmul float %113, 7.000000e+00
  %115 = fadd float %110, %114
  %116 = uitofp nneg i16 %95 to float
  %117 = fmul float %115, %116
  %118 = fadd float %97, %117
  %119 = fpround float %118 to float
  %120 = add nsw i16 %96, 4
  %121 = add nuw nsw i16 %95, 1
  %exitcond5 = icmp eq i16 %120, 0
  br i1 %exitcond5, label %b34, label %b33

b34:
  %122 = fmul float %119, 1.024000e+03
  %123 = tail call i32 @llvm.lrint.i32.f32(float %122)
  ret i32 %123
}

declare cc 1005 ptr @llrm.qb.B$STI4(i32) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$LTRM(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nocallback nounwind noreturn

declare i32 @llvm.lrint.i32.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

!0 = !{!"llrm hir"}
!1 = !{!"place", !5, i64 0}
!2 = !{!1, !1, i64 0}
!3 = !{!"allocation", !5, i64 0}
!4 = !{!3, !3, i64 0}
!5 = !{!"referent", !0, i64 0}
!6 = !{!5, !5, i64 0}
!7 = !{!"absolute", !0, i64 0}
!8 = !{!7, !7, i64 0}
!9 = !{!"branch_weights", i32 1, i32 1048575}
!10 = !{!"branch_weights", i32 1048575, i32 1}
