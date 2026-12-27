target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"POSX&" = internal unnamed_addr global [7 x i32] zeroinitializer, align 4
@"POSY&" = internal unnamed_addr global [7 x i32] zeroinitializer, align 4
@"VELX&" = internal unnamed_addr global [7 x i32] zeroinitializer, align 4
@"VELY&" = internal unnamed_addr global [7 x i32] zeroinitializer, align 4
@TAG$ = internal global [4 x i8] zeroinitializer
@$string7 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string7, i16 4), [2 x i8] c"PX" }>
@$string8 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string8, i16 4), [2 x i8] c"=\00" }>
@$string9 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string9, i16 4), [2 x i8] c"PY" }>
@$string10 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string10, i16 4), [2 x i8] c"=\00" }>
@$string11 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string11, i16 4), [2 x i8] c"VX" }>
@$string12 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string12, i16 4), [2 x i8] c"=\00" }>
@$string13 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string13, i16 4), [2 x i8] c"VY" }>
@$string14 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string14, i16 4), [2 x i8] c"=\00" }>
@$string15 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string15, i16 4), [4 x i8] c"DONE" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn llrm-end-biased {
b1:
  %0 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$FCMD()
  %1 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$FVAL(ptr %0)
  %2 = load double, ptr %1
  br label %b8

3:
  %4 = tail call i32 @llvm.lrint.i32.f64(double %2)
  %5 = icmp slt i32 %4, 1
  %spec.store.select = select i1 %5, i32 100, i32 %4
  %6 = tail call i32 @llvm.smax.i32(i32 %spec.store.select, i32 1)
  br label %21

b8:
  %7 = phi i32 [ %20, %b8 ], [ -7680, %b1 ]
  %8 = phi i32 [ %19, %b8 ], [ -6144, %b1 ]
  %9 = phi i16 [ %18, %b8 ], [ -24, %b1 ]
  %10 = getelementptr i8, ptr @"POSX&", i16 %9
  %11 = getelementptr i8, ptr %10, i16 24
  store i32 %7, ptr %11, align 4, !tbaa !4
  %12 = getelementptr i8, ptr @"POSY&", i16 %9
  %13 = getelementptr i8, ptr %12, i16 24
  store i32 %8, ptr %13, align 4, !tbaa !4
  %14 = getelementptr i8, ptr @"VELX&", i16 %9
  %15 = getelementptr i8, ptr %14, i16 24
  store i32 0, ptr %15, align 4, !tbaa !4
  %16 = getelementptr i8, ptr @"VELY&", i16 %9
  %17 = getelementptr i8, ptr %16, i16 24
  store i32 0, ptr %17, align 4, !tbaa !4
  %18 = add nsw i16 %9, 4
  %19 = add nsw i32 %8, 2560
  %20 = add nsw i32 %7, 3584
  %exitcond = icmp eq i16 %18, 0
  br i1 %exitcond, label %3, label %b8

21:
  %22 = phi i32 [ 1, %3 ], [ %88, %b39 ]
  br label %23

23:
  %24 = phi i16 [ %46, %b24 ], [ 0, %21 ]
  %25 = phi i16 [ 0, %21 ], [ %45, %b24 ]
  %26 = getelementptr inbounds nuw [4 x i8], ptr @"POSX&", i16 %25
  %27 = load i32, ptr %26, align 4, !tbaa !4
  %28 = getelementptr inbounds nuw [4 x i8], ptr @"POSY&", i16 %25
  %29 = load i32, ptr %28, align 4, !tbaa !4
  br label %b23

b23:
  %30 = phi i16 [ %64, %b27 ], [ -24, %23 ]
  %31 = phi i32 [ 0, %23 ], [ %63, %b27 ]
  %32 = phi i32 [ 0, %23 ], [ %62, %b27 ]
  %33 = add i16 %24, %30
  %34 = icmp eq i16 %33, -24
  br i1 %34, label %b27, label %b25

b24:
  %35 = getelementptr inbounds nuw [4 x i8], ptr @"VELX&", i16 %25
  %36 = load i32, ptr %35, align 4, !tbaa !4
  %37 = add i32 %36, %62
  %38 = getelementptr inbounds nuw [4 x i8], ptr @"VELY&", i16 %25
  %39 = load i32, ptr %38, align 4, !tbaa !4
  %40 = add i32 %39, %63
  %41 = sdiv i32 %37, -16
  %42 = add i32 %41, %37
  store i32 %42, ptr %35, align 4, !tbaa !4
  %43 = sdiv i32 %40, -16
  %44 = add i32 %43, %40
  store i32 %44, ptr %38, align 4, !tbaa !4
  %45 = add nuw nsw i16 %25, 1
  %46 = add nsw i16 %24, -4
  %exitcond2 = icmp eq i16 %45, 6
  br i1 %exitcond2, label %47, label %23

47:
  br label %b38

b25:
  %48 = getelementptr i8, ptr @"POSX&", i16 %30
  %49 = getelementptr i8, ptr %48, i16 24
  %50 = load i32, ptr %49, align 4, !tbaa !4
  %51 = sub i32 %50, %27
  %52 = getelementptr i8, ptr @"POSY&", i16 %30
  %53 = getelementptr i8, ptr %52, i16 24
  %54 = load i32, ptr %53, align 4, !tbaa !4
  %55 = sub i32 %54, %29
  %56 = mul i32 %51, %51
  %57 = mul i32 %55, %55
  %58 = add i32 %56, 262144
  %59 = add i32 %58, %57
  %60 = sdiv i32 %59, 262144
  %61 = call { i32, i1 } @llvm.uadd.with.overflow.i32(i32 %60, i32 1)
  %math = extractvalue { i32, i1 } %61, 0
  %ov = extractvalue { i32, i1 } %61, 1
  br i1 %ov, label %b33, label %b34, !prof !9

b27:
  %62 = phi i32 [ %68, %b34 ], [ %32, %b23 ]
  %63 = phi i32 [ %71, %b34 ], [ %31, %b23 ]
  %64 = add nsw i16 %30, 4
  %exitcond1 = icmp eq i16 %64, 0
  br i1 %exitcond1, label %b24, label %b23

b33:
  tail call cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11) cold
  unreachable

b34:
  %.rhs.trunc = trunc nsw i32 %math to i16
  %65 = sdiv i16 512, %.rhs.trunc
  %.sext = sext i16 %65 to i32
  %66 = mul i32 %51, %.sext
  %67 = sdiv i32 %66, 512
  %68 = add i32 %67, %32
  %69 = mul i32 %55, %.sext
  %70 = sdiv i32 %69, 512
  %71 = add i32 %70, %31
  br label %b27

b38:
  %72 = phi i16 [ -24, %47 ], [ %87, %b38 ]
  %73 = getelementptr i8, ptr @"POSX&", i16 %72
  %74 = getelementptr i8, ptr %73, i16 24
  %75 = load i32, ptr %74, align 4, !tbaa !4
  %76 = getelementptr i8, ptr @"VELX&", i16 %72
  %77 = getelementptr i8, ptr %76, i16 24
  %78 = load i32, ptr %77, align 4, !tbaa !4
  %79 = add i32 %78, %75
  store i32 %79, ptr %74, align 4, !tbaa !4
  %80 = getelementptr i8, ptr @"POSY&", i16 %72
  %81 = getelementptr i8, ptr %80, i16 24
  %82 = load i32, ptr %81, align 4, !tbaa !4
  %83 = getelementptr i8, ptr @"VELY&", i16 %72
  %84 = getelementptr i8, ptr %83, i16 24
  %85 = load i32, ptr %84, align 4, !tbaa !4
  %86 = add i32 %85, %82
  store i32 %86, ptr %81, align 4, !tbaa !4
  %87 = add nsw i16 %72, 4
  %exitcond3 = icmp eq i16 %87, 0
  br i1 %exitcond3, label %b39, label %b38

b39:
  %88 = add nuw i32 %22, 1
  %89 = icmp eq i32 %22, %6
  br i1 %89, label %90, label %21

90:
  br label %b43

b43:
  %91 = phi i16 [ -24, %90 ], [ %116, %b43 ]
  %92 = phi i16 [ %115, %b43 ], [ 0, %90 ]
  %93 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$STI2(i16 %92)
  %94 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$LTRM(ptr %93)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$SASS(ptr %94, ptr @TAG$)
  %95 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string7, ptr @TAG$)
  %96 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %95, ptr @$string8)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr %96)
  %97 = getelementptr i8, ptr @"POSX&", i16 %91
  %98 = getelementptr i8, ptr %97, i16 24
  %99 = load i32, ptr %98, align 4, !tbaa !4
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %99)
  %100 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string9, ptr @TAG$)
  %101 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %100, ptr @$string10)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr %101)
  %102 = getelementptr i8, ptr @"POSY&", i16 %91
  %103 = getelementptr i8, ptr %102, i16 24
  %104 = load i32, ptr %103, align 4, !tbaa !4
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %104)
  %105 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string11, ptr @TAG$)
  %106 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %105, ptr @$string12)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr %106)
  %107 = getelementptr i8, ptr @"VELX&", i16 %91
  %108 = getelementptr i8, ptr %107, i16 24
  %109 = load i32, ptr %108, align 4, !tbaa !4
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %109)
  %110 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr @$string13, ptr @TAG$)
  %111 = tail call cc 1005 addrspace(1) ptr @llrm.qb.B$SCAT(ptr %110, ptr @$string14)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr %111)
  %112 = getelementptr i8, ptr @"VELY&", i16 %91
  %113 = getelementptr i8, ptr %112, i16 24
  %114 = load i32, ptr %113, align 4, !tbaa !4
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %114)
  %115 = add nuw nsw i16 %92, 1
  %116 = add nsw i16 %91, 4
  %exitcond5 = icmp eq i16 %116, 0
  br i1 %exitcond5, label %b44, label %b43, !prof !12

b44:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string15)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

declare cc 1005 ptr @llrm.qb.B$FCMD() addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$FVAL(ptr) addrspace(1) nocallback

declare i32 @llvm.lrint.i32.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) nocallback noreturn

declare cc 1005 ptr @llrm.qb.B$STI2(i16) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$LTRM(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$SASS(ptr, ptr) addrspace(1) nocallback

declare cc 1005 ptr @llrm.qb.B$SCAT(ptr, ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI4(i32) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nocallback nounwind noreturn

declare i32 @llvm.smax.i32(i32, i32) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
!11 = !{!"branch_weights", i32 1048574, i32 1}
!12 = !{!"branch_weights", i32 1, i32 1048574}
