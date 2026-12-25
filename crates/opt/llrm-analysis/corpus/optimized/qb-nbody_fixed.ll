target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"POSX&" = internal unnamed_addr global [7 x i32] zeroinitializer, align 4
@"POSY&" = internal unnamed_addr global [7 x i32] zeroinitializer, align 4
@"VELX&" = internal unnamed_addr global [7 x i32] zeroinitializer, align 4
@"VELY&" = internal unnamed_addr global [7 x i32] zeroinitializer, align 4

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn {
b1:
  %0 = tail call cc 1000 addrspace(1) i32 @"BENCHNBODYFIXED&"()
  %1 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI4(i32 %0)
  %2 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %1)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr %2)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

define cc 1000 i32 @"BENCHNBODYFIXED&"() addrspace(1) "llrm-fp-eval"="x87-extended" norecurse llrm-end-biased {
b1:
  br label %b5

b5:
  %0 = phi i32 [ %13, %b5 ], [ -7680, %b1 ]
  %1 = phi i32 [ %12, %b5 ], [ -6144, %b1 ]
  %2 = phi i16 [ %11, %b5 ], [ -24, %b1 ]
  %3 = getelementptr i8, ptr @"POSX&", i16 %2
  %4 = getelementptr i8, ptr %3, i16 24
  store i32 %0, ptr %4, align 4, !tbaa !4
  %5 = getelementptr i8, ptr @"POSY&", i16 %2
  %6 = getelementptr i8, ptr %5, i16 24
  store i32 %1, ptr %6, align 4, !tbaa !4
  %7 = getelementptr i8, ptr @"VELX&", i16 %2
  %8 = getelementptr i8, ptr %7, i16 24
  store i32 0, ptr %8, align 4, !tbaa !4
  %9 = getelementptr i8, ptr @"VELY&", i16 %2
  %10 = getelementptr i8, ptr %9, i16 24
  store i32 0, ptr %10, align 4, !tbaa !4
  %11 = add nsw i16 %2, 4
  %12 = add nsw i32 %1, 2560
  %13 = add nsw i32 %0, 3584
  %exitcond = icmp eq i16 %11, 0
  br i1 %exitcond, label %14, label %b5

14:
  br label %15

15:
  %16 = phi i16 [ %82, %b36 ], [ 1, %14 ]
  br label %17

17:
  %18 = phi i16 [ %40, %b21 ], [ 0, %15 ]
  %19 = phi i16 [ 0, %15 ], [ %39, %b21 ]
  %20 = getelementptr inbounds nuw [4 x i8], ptr @"POSX&", i16 %19
  %21 = load i32, ptr %20, align 4, !tbaa !4
  %22 = getelementptr inbounds nuw [4 x i8], ptr @"POSY&", i16 %19
  %23 = load i32, ptr %22, align 4, !tbaa !4
  br label %b20

b20:
  %24 = phi i16 [ %58, %b24 ], [ -24, %17 ]
  %25 = phi i32 [ 0, %17 ], [ %57, %b24 ]
  %26 = phi i32 [ 0, %17 ], [ %56, %b24 ]
  %27 = add i16 %18, %24
  %28 = icmp eq i16 %27, -24
  br i1 %28, label %b24, label %b22

b21:
  %29 = getelementptr inbounds nuw [4 x i8], ptr @"VELX&", i16 %19
  %30 = load i32, ptr %29, align 4, !tbaa !4
  %31 = add i32 %30, %57
  %32 = getelementptr inbounds nuw [4 x i8], ptr @"VELY&", i16 %19
  %33 = load i32, ptr %32, align 4, !tbaa !4
  %34 = add i32 %33, %56
  %35 = sdiv i32 %31, -16
  %36 = add i32 %35, %31
  store i32 %36, ptr %29, align 4, !tbaa !4
  %37 = sdiv i32 %34, -16
  %38 = add i32 %37, %34
  store i32 %38, ptr %32, align 4, !tbaa !4
  %39 = add nuw nsw i16 %19, 1
  %40 = add nsw i16 %18, -4
  %exitcond2 = icmp eq i16 %39, 6
  br i1 %exitcond2, label %41, label %17

41:
  br label %b35

b22:
  %42 = getelementptr i8, ptr @"POSX&", i16 %24
  %43 = getelementptr i8, ptr %42, i16 24
  %44 = load i32, ptr %43, align 4, !tbaa !4
  %45 = sub i32 %44, %21
  %46 = getelementptr i8, ptr @"POSY&", i16 %24
  %47 = getelementptr i8, ptr %46, i16 24
  %48 = load i32, ptr %47, align 4, !tbaa !4
  %49 = sub i32 %48, %23
  %50 = mul i32 %45, %45
  %51 = mul i32 %49, %49
  %52 = add i32 %50, 262144
  %53 = add i32 %52, %51
  %54 = sdiv i32 %53, 262144
  %55 = call { i32, i1 } @llvm.uadd.with.overflow.i32(i32 %54, i32 1)
  %math = extractvalue { i32, i1 } %55, 0
  %ov = extractvalue { i32, i1 } %55, 1
  br i1 %ov, label %b30, label %b31, !prof !9

b24:
  %56 = phi i32 [ %65, %b31 ], [ %26, %b20 ]
  %57 = phi i32 [ %62, %b31 ], [ %25, %b20 ]
  %58 = add nsw i16 %24, 4
  %exitcond1 = icmp eq i16 %58, 0
  br i1 %exitcond1, label %b21, label %b20

b30:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11) cold
  unreachable

b31:
  %.rhs.trunc = trunc nsw i32 %math to i16
  %59 = sdiv i16 512, %.rhs.trunc
  %.sext = sext i16 %59 to i32
  %60 = mul i32 %45, %.sext
  %61 = sdiv i32 %60, 512
  %62 = add i32 %61, %25
  %63 = mul i32 %49, %.sext
  %64 = sdiv i32 %63, 512
  %65 = add i32 %64, %26
  br label %b24

b35:
  %66 = phi i16 [ -24, %41 ], [ %81, %b35 ]
  %67 = getelementptr i8, ptr @"POSX&", i16 %66
  %68 = getelementptr i8, ptr %67, i16 24
  %69 = load i32, ptr %68, align 4, !tbaa !4
  %70 = getelementptr i8, ptr @"VELX&", i16 %66
  %71 = getelementptr i8, ptr %70, i16 24
  %72 = load i32, ptr %71, align 4, !tbaa !4
  %73 = add i32 %72, %69
  store i32 %73, ptr %68, align 4, !tbaa !4
  %74 = getelementptr i8, ptr @"POSY&", i16 %66
  %75 = getelementptr i8, ptr %74, i16 24
  %76 = load i32, ptr %75, align 4, !tbaa !4
  %77 = getelementptr i8, ptr @"VELY&", i16 %66
  %78 = getelementptr i8, ptr %77, i16 24
  %79 = load i32, ptr %78, align 4, !tbaa !4
  %80 = add i32 %79, %76
  store i32 %80, ptr %75, align 4, !tbaa !4
  %81 = add nsw i16 %66, 4
  %exitcond3 = icmp eq i16 %81, 0
  br i1 %exitcond3, label %b36, label %b35

b36:
  %82 = add nuw nsw i16 %16, 1
  %exitcond4 = icmp eq i16 %82, 1001
  br i1 %exitcond4, label %83, label %15

83:
  br label %b40

b40:
  %84 = phi i32 [ 1, %83 ], [ %108, %b40 ]
  %85 = phi i16 [ -24, %83 ], [ %107, %b40 ]
  %86 = phi i32 [ %106, %b40 ], [ 0, %83 ]
  %87 = getelementptr i8, ptr @"POSX&", i16 %85
  %88 = getelementptr i8, ptr %87, i16 24
  %89 = load i32, ptr %88, align 4, !tbaa !4
  %90 = getelementptr i8, ptr @"POSY&", i16 %85
  %91 = getelementptr i8, ptr %90, i16 24
  %92 = load i32, ptr %91, align 4, !tbaa !4
  %93 = mul i32 %92, 3
  %94 = add i32 %93, %89
  %95 = getelementptr i8, ptr @"VELX&", i16 %85
  %96 = getelementptr i8, ptr %95, i16 24
  %97 = load i32, ptr %96, align 4, !tbaa !4
  %98 = mul i32 %97, 5
  %99 = add i32 %94, %98
  %100 = getelementptr i8, ptr @"VELY&", i16 %85
  %101 = getelementptr i8, ptr %100, i16 24
  %102 = load i32, ptr %101, align 4, !tbaa !4
  %103 = mul i32 %102, 7
  %104 = add i32 %99, %103
  %105 = mul i32 %104, %84
  %106 = add i32 %105, %86
  %107 = add nsw i16 %85, 4
  %108 = add nuw nsw i32 %84, 1
  %exitcond5 = icmp eq i16 %107, 0
  br i1 %exitcond5, label %b41, label %b40

b41:
  ret i32 %106
}

declare cc 1005 ptr @llrm.qb.B$STI4(i32) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$LTRM(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nocallback nounwind noreturn

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) nocallback noreturn

declare { i32, i1 } @llvm.uadd.with.overflow.i32(i32, i32) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
