target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [10 x i8] c"\08\00\03\00\03\00PX=\00"
@$str2 = internal constant [10 x i8] c"\08\00\03\00\03\00PY=\00"
@$str3 = internal constant [10 x i8] c"\08\00\03\00\03\00VX=\00"
@$str4 = internal constant [10 x i8] c"\08\00\03\00\03\00VY=\00"
@$str5 = internal constant [11 x i8] c"\08\00\04\00\04\00DONE\00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [96 x i8]
  call void @llvm.lifetime.start.p0(i64 96, ptr nonnull %0)
  store i32 -7680, ptr %0, !tbaa !2
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store i32 -6144, ptr %1, !tbaa !2
  %2 = getelementptr inbounds nuw i8, ptr %0, i16 8
  store i32 0, ptr %2, !tbaa !2
  %3 = getelementptr inbounds nuw i8, ptr %0, i16 12
  store i32 0, ptr %3, !tbaa !2
  %4 = getelementptr inbounds nuw i8, ptr %0, i16 16
  store i32 -4096, ptr %4, !tbaa !2
  %5 = getelementptr inbounds nuw i8, ptr %0, i16 20
  store i32 -3584, ptr %5, !tbaa !2
  %6 = getelementptr inbounds nuw i8, ptr %0, i16 24
  store i32 0, ptr %6, !tbaa !2
  %7 = getelementptr inbounds nuw i8, ptr %0, i16 28
  store i32 0, ptr %7, !tbaa !2
  %8 = getelementptr inbounds nuw i8, ptr %0, i16 32
  store i32 -512, ptr %8, !tbaa !2
  %9 = getelementptr inbounds nuw i8, ptr %0, i16 36
  store i32 -1024, ptr %9, !tbaa !2
  %10 = getelementptr inbounds nuw i8, ptr %0, i16 40
  store i32 0, ptr %10, !tbaa !2
  %11 = getelementptr inbounds nuw i8, ptr %0, i16 44
  store i32 0, ptr %11, !tbaa !2
  %12 = getelementptr inbounds nuw i8, ptr %0, i16 48
  store i32 3072, ptr %12, !tbaa !2
  %13 = getelementptr inbounds nuw i8, ptr %0, i16 52
  store i32 1536, ptr %13, !tbaa !2
  %14 = getelementptr inbounds nuw i8, ptr %0, i16 56
  store i32 0, ptr %14, !tbaa !2
  %15 = getelementptr inbounds nuw i8, ptr %0, i16 60
  store i32 0, ptr %15, !tbaa !2
  %16 = getelementptr inbounds nuw i8, ptr %0, i16 64
  store i32 6656, ptr %16, !tbaa !2
  %17 = getelementptr inbounds nuw i8, ptr %0, i16 68
  store i32 4096, ptr %17, !tbaa !2
  %18 = getelementptr inbounds nuw i8, ptr %0, i16 72
  store i32 0, ptr %18, !tbaa !2
  %19 = getelementptr inbounds nuw i8, ptr %0, i16 76
  store i32 0, ptr %19, !tbaa !2
  %20 = getelementptr inbounds nuw i8, ptr %0, i16 80
  store i32 10240, ptr %20, !tbaa !2
  %21 = getelementptr inbounds nuw i8, ptr %0, i16 84
  store i32 6656, ptr %21, !tbaa !2
  %22 = getelementptr inbounds nuw i8, ptr %0, i16 88
  store i32 0, ptr %22, !tbaa !2
  %23 = getelementptr inbounds nuw i8, ptr %0, i16 92
  store i32 0, ptr %23, !tbaa !2
  br label %24

24:
  %25 = phi i16 [ %46, %34 ], [ 0, %b1 ]
  %26 = phi i16 [ 0, %b1 ], [ %45, %34 ]
  %27 = getelementptr inbounds nuw [16 x i8], ptr %0, i16 %26
  br label %28

28:
  %29 = phi i16 [ %72, %69 ], [ -96, %24 ]
  %30 = phi i32 [ 0, %24 ], [ %71, %69 ]
  %31 = phi i32 [ 0, %24 ], [ %70, %69 ]
  %32 = add i16 %25, %29
  %33 = icmp eq i16 %32, -96
  br i1 %33, label %69, label %48

34:
  %35 = getelementptr inbounds nuw i8, ptr %27, i16 8
  %36 = load i32, ptr %35, !tbaa !2
  %37 = add i32 %36, %71
  %38 = getelementptr inbounds nuw i8, ptr %27, i16 12
  %39 = load i32, ptr %38, !tbaa !2
  %40 = add i32 %39, %70
  %41 = sdiv i32 %37, -16
  %42 = add i32 %41, %37
  store i32 %42, ptr %35, !tbaa !2
  %43 = sdiv i32 %40, -16
  %44 = add i32 %43, %40
  store i32 %44, ptr %38, !tbaa !2
  %45 = add nuw nsw i16 %26, 1
  %46 = add nsw i16 %25, -16
  %exitcond1 = icmp eq i16 %45, 6
  br i1 %exitcond1, label %47, label %24

47:
  br label %73

48:
  %49 = getelementptr i8, ptr %0, i16 %29
  %50 = getelementptr i8, ptr %49, i16 96
  %51 = load i32, ptr %50, !tbaa !2
  %52 = load i32, ptr %27, !tbaa !2
  %53 = sub i32 %51, %52
  %54 = getelementptr i8, ptr %0, i16 %29
  %55 = getelementptr i8, ptr %54, i16 100
  %56 = load i32, ptr %55, !tbaa !2
  %57 = getelementptr inbounds i8, ptr %27, i16 4
  %58 = load i32, ptr %57, !tbaa !2
  %59 = sub i32 %56, %58
  %60 = tail call i32 @llvm.smul.fix.i32(i32 %53, i32 %53, i32 9)
  %61 = tail call i32 @llvm.smul.fix.i32(i32 %59, i32 %59, i32 9)
  %62 = add i32 %60, 512
  %63 = add i32 %62, %61
  %64 = sdiv i32 262144, %63
  %65 = tail call i32 @llvm.smul.fix.i32(i32 %53, i32 %64, i32 9)
  %66 = add i32 %65, %30
  %67 = tail call i32 @llvm.smul.fix.i32(i32 %59, i32 %64, i32 9)
  %68 = add i32 %67, %31
  br label %69

69:
  %70 = phi i32 [ %68, %48 ], [ %31, %28 ]
  %71 = phi i32 [ %66, %48 ], [ %30, %28 ]
  %72 = add nsw i16 %29, 16
  %exitcond = icmp eq i16 %72, 0
  br i1 %exitcond, label %34, label %28

73:
  %74 = phi i16 [ -96, %47 ], [ %88, %73 ]
  %75 = getelementptr i8, ptr %0, i16 %74
  %76 = getelementptr i8, ptr %75, i16 96
  %77 = load i32, ptr %76, !tbaa !2
  %78 = getelementptr i8, ptr %75, i16 104
  %79 = load i32, ptr %78, !tbaa !2
  %80 = add i32 %79, %77
  store i32 %80, ptr %76, !tbaa !2
  %81 = getelementptr i8, ptr %0, i16 %74
  %82 = getelementptr i8, ptr %81, i16 100
  %83 = load i32, ptr %82, !tbaa !2
  %84 = getelementptr i8, ptr %0, i16 %74
  %85 = getelementptr i8, ptr %84, i16 108
  %86 = load i32, ptr %85, !tbaa !2
  %87 = add i32 %86, %83
  store i32 %87, ptr %82, !tbaa !2
  %88 = add nsw i16 %74, 16
  %exitcond2 = icmp eq i16 %88, 0
  br i1 %exitcond2, label %89, label %73

89:
  br label %90

90:
  %91 = phi i16 [ -96, %89 ], [ %104, %90 ]
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  %92 = getelementptr i8, ptr %0, i16 %91
  %93 = getelementptr i8, ptr %92, i16 96
  %94 = load i32, ptr %93, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$PQ4(i32 %94, i8 zeroext 9)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  %95 = getelementptr i8, ptr %0, i16 %91
  %96 = getelementptr i8, ptr %95, i16 100
  %97 = load i32, ptr %96, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$PQ4(i32 %97, i8 zeroext 9)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  %98 = getelementptr i8, ptr %0, i16 %91
  %99 = getelementptr i8, ptr %98, i16 104
  %100 = load i32, ptr %99, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$PQ4(i32 %100, i8 zeroext 9)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  %101 = getelementptr i8, ptr %0, i16 %91
  %102 = getelementptr i8, ptr %101, i16 108
  %103 = load i32, ptr %102, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$PQ4(i32 %103, i8 zeroext 9)
  tail call cc 1005 addrspace(1) void @N$PN()
  %104 = add nsw i16 %91, 16
  %exitcond3 = icmp eq i16 %104, 0
  br i1 %exitcond3, label %105, label %90

105:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  call void @llvm.lifetime.end.p0(i64 96, ptr nonnull %0)
  ret i16 0
}

declare i32 @llvm.sdiv.fix.i32(i32, i32, i32 immarg) nocallback nofree nosync nounwind willreturn memory(none)

declare i32 @llvm.smul.fix.i32(i32, i32, i32 immarg) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PQ4(i32, i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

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
