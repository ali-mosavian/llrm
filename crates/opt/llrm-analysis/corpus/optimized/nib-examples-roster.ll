target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [9 x i8] c"\08\00\02\00\02\00 (\00"
@$str2 = internal constant [8 x i8] c"\08\00\01\00\01\00)\00"
@$str3 = internal constant [13 x i8] c"\08\00\06\00\06\00master\00"
@$str4 = internal constant [13 x i8] c"\08\00\06\00\06\00expert\00"
@$str5 = internal constant [11 x i8] c"\08\00\04\00\04\00club\00"
@$str6 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str7 = internal constant [10 x i8] c"\08\00\03\00\03\00ada\00"
@$str8 = internal constant [10 x i8] c"\08\00\03\00\03\00bob\00"
@$str9 = internal constant [9 x i8] c"\08\00\02\00\02\00cy\00"
@$str12 = internal constant [22 x i8] c"\08\00\0F\00\0F\00refused rating \00"
@$str13 = internal constant [9 x i8] c"\08\00\02\00\02\00 *\00"
@$str14 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"
@$str15 = internal constant [26 x i8] c"\08\00\13\00\13\00 above 1500, first \00"
@$str16 = internal constant [11 x i8] c"\08\00\04\00\04\00 at \00"

define internal cc 1006 void @sign_up(ptr addrspace(5) nocapture nofree writeonly initializes((0, 1)) "llrm.reads"="" "llrm.writes"="0:1,2:6" %0, ptr addrspace(5) nocapture nofree "llrm.reads"="0:2" "llrm.writes"="0:2" %1, i16 %2, i16 %3, ptr addrspace(1) noalias readonly nocapture %4, i16 %5) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %6 = alloca [8 x i8]
  tail call void @llvm.experimental.noalias.scope.decl(metadata !18)
  call void @llvm.lifetime.start.p0(i64 8, ptr nonnull %6)
  store i16 %2, ptr %6, !tbaa !2, !noalias !19
  %7 = getelementptr inbounds nuw i8, ptr %6, i16 2
  store i16 %3, ptr %7, !tbaa !2, !noalias !19
  %8 = getelementptr inbounds nuw i8, ptr %6, i16 4
  store ptr addrspace(1) %4, ptr %8, !tbaa !2, !noalias !19
  %9 = icmp slt i16 %5, 0
  br i1 %9, label %b2, label %b3

common.ret:
  ret void

b2:
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %6)
  store i8 1, ptr addrspace(5) %0
  %10 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store i16 0, ptr addrspace(5) %10, align 1
  %11 = getelementptr i8, ptr addrspace(5) %0, i16 4
  store i16 %5, ptr addrspace(5) %11, align 1
  br label %common.ret

b3:
  %12 = addrspacecast ptr %6 to ptr addrspace(1)
  %13 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %12)
  call void @llvm.lifetime.end.p0(i64 8, ptr nonnull %6)
  %14 = load ptr, ptr addrspace(5) %1
  %15 = getelementptr i8, ptr %14, i16 -4
  %16 = load i16, ptr %15
  %17 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %14, i16 1, i16 4)
  store ptr %17, ptr addrspace(5) %1
  %18 = shl i16 %16, 2
  %19 = getelementptr inbounds i8, ptr %17, i16 %18
  store ptr %13, ptr %19, align 1
  %sroa_idx1 = getelementptr inbounds nuw i8, ptr %19, i16 2
  store i16 %5, ptr %sroa_idx1, align 1
  store i8 0, ptr addrspace(5) %0
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  br label %common.ret
}

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [6 x i8]
  %1 = alloca ptr
  store ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6), ptr %1, !tbaa !2
  %2 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6), i16 3, i16 4)
  store ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6), ptr %2
  %3 = getelementptr i8, ptr %2, i16 2
  store i16 2150, ptr %3
  %4 = getelementptr inbounds nuw i8, ptr %2, i16 4
  store ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6), ptr %4
  %5 = getelementptr i8, ptr %2, i16 6
  store i16 1480, ptr %5
  %6 = getelementptr inbounds nuw i8, ptr %2, i16 8
  store ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6), ptr %6
  %7 = getelementptr i8, ptr %2, i16 10
  store i16 1620, ptr %7
  %8 = getelementptr i8, ptr %2, i16 -4
  %9 = load i16, ptr %8
  %10 = icmp eq i16 %9, 0
  br i1 %10, label %b11, label %11

11:
  %12 = addrspacecast ptr %0 to ptr addrspace(5)
  %13 = addrspacecast ptr %1 to ptr addrspace(5)
  br label %b3

b3:
  %14 = phi i16 [ 0, %11 ], [ %23, %b3 ]
  %15 = shl i16 %14, 2
  %16 = getelementptr inbounds i8, ptr %2, i16 %15
  %17 = getelementptr i8, ptr %16, i16 2
  %18 = load ptr, ptr %16
  %19 = getelementptr i8, ptr %18, i16 -4
  %20 = load i16, ptr %19
  %21 = addrspacecast ptr %18 to ptr addrspace(1)
  %22 = load i16, ptr %17
  call cc 1006 addrspace(1) void @sign_up(ptr addrspace(5) %12, ptr addrspace(5) %13, i16 %20, i16 %20, ptr addrspace(1) %21, i16 %22)
  %23 = add nuw i16 %14, 1
  %exitcond1 = icmp eq i16 %23, %9
  br i1 %exitcond1, label %b7, label %b3

b7:
  %24 = getelementptr i8, ptr %2, i16 -4
  %25 = load i16, ptr %24
  %26 = icmp eq i16 %25, 0
  br i1 %26, label %b11, label %27

27:
  br label %b10

b10:
  %28 = phi ptr [ %2, %27 ], [ %32, %b10 ]
  %29 = phi i16 [ %25, %27 ], [ %31, %b10 ]
  %30 = load ptr, ptr %28
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %30)
  %31 = add i16 %29, -1
  %32 = getelementptr i8, ptr %28, i16 4
  %exitcond2 = icmp eq i16 %31, 0
  br i1 %exitcond2, label %b11, label %b10

b11:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %2)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !20)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str12, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 -3)
  tail call cc 1005 addrspace(1) void @N$PN()
  %33 = load ptr, ptr %1, !tbaa !2
  %34 = getelementptr i8, ptr %33, i16 -4
  %35 = load i16, ptr %34
  %36 = icmp ugt i16 %35, 1
  br i1 %36, label %37, label %b15, !prof !10

b15:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

37:
  %38 = getelementptr i8, ptr %33, i16 6
  %39 = load i16, ptr %38
  %40 = add i16 %39, 25
  store i16 %40, ptr %38
  br label %41

41:
  %42 = phi i16 [ %58, %48 ], [ 0, %37 ]
  %43 = phi i16 [ %59, %48 ], [ 0, %37 ]
  %44 = icmp ult i16 %42, %35
  br i1 %44, label %48, label %47, !prof !13

45:
  %46 = icmp ult i16 %58, %35
  br i1 %46, label %60, label %47, !prof !10

47:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

48:
  %49 = shl i16 %43, 2
  %50 = getelementptr inbounds i8, ptr %33, i16 %49
  %51 = getelementptr i8, ptr %50, i16 2
  %52 = load i16, ptr %51
  %53 = shl i16 %42, 2
  %54 = getelementptr inbounds i8, ptr %33, i16 %53
  %55 = getelementptr i8, ptr %54, i16 2
  %56 = load i16, ptr %55
  %57 = icmp sgt i16 %52, %56
  %58 = select i1 %57, i16 %43, i16 %42
  %59 = add nuw i16 %43, 1
  %exitcond = icmp eq i16 %59, %35
  br i1 %exitcond, label %45, label %41

60:
  %61 = shl i16 %58, 2
  %62 = getelementptr inbounds i8, ptr %33, i16 %61
  %63 = addrspacecast ptr %62 to ptr addrspace(1)
  br label %b18

b18:
  %64 = phi i16 [ %79, %b18 ], [ 0, %60 ]
  %65 = shl i16 %64, 2
  %66 = getelementptr inbounds i8, ptr %33, i16 %65
  %67 = addrspacecast ptr %66 to ptr addrspace(1)
  %68 = icmp eq ptr addrspace(1) %63, %67
  %69 = select i1 %68, ptr getelementptr inbounds nuw (i8, ptr @$str13, i16 6), ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6)
  %70 = load ptr, ptr %66
  %71 = getelementptr i8, ptr %66, i16 2
  %72 = load i16, ptr %71
  tail call cc 1005 addrspace(1) void @N$PBEG()
  tail call cc 1005 addrspace(1) void @N$PS(ptr %70)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %72)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  %73 = tail call cc 1005 addrspace(1) ptr @N$PEND()
  %74 = load i16, ptr %71
  %75 = icmp sgt i16 %74, 1999
  %76 = icmp sgt i16 %74, 1499
  %77 = select i1 %76, ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6), ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6)
  %78 = select i1 %75, ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6), ptr %77
  tail call cc 1005 addrspace(1) void @N$PS(ptr %73)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str14, i16 6))
  tail call cc 1005 addrspace(1) void @N$PS(ptr nonnull %78)
  tail call cc 1005 addrspace(1) void @N$PS(ptr nonnull %69)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %78)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %73)
  %79 = add nuw i16 %64, 1
  %exitcond3 = icmp eq i16 %79, %35
  br i1 %exitcond3, label %b20, label %b18

b20:
  %80 = getelementptr i8, ptr %33, i16 -4
  %81 = load i16, ptr %80
  %82 = icmp eq i16 %81, 0
  br i1 %82, label %b27, label %83

83:
  br label %b25

b25:
  %84 = phi i16 [ %100, %b30 ], [ 0, %83 ]
  %85 = phi ptr [ %99, %b30 ], [ getelementptr inbounds nuw (i8, ptr @$str6, i16 6), %83 ]
  %86 = getelementptr i8, ptr %33, i16 -4
  %87 = load i16, ptr %86
  %88 = icmp ult i16 %84, %87
  br i1 %88, label %b31, label %b15, !prof !10

b27:
  %89 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str6, i16 6), %b20 ], [ %99, %b30 ]
  %90 = getelementptr i8, ptr %89, i16 -4
  %91 = load i16, ptr %90
  %92 = icmp eq i16 %91, 0
  br i1 %92, label %b15, label %b33, !prof !15

b28:
  %93 = getelementptr i8, ptr %85, i16 -4
  %94 = load i16, ptr %93
  %95 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr %85, i16 1, i16 4)
  %96 = getelementptr i8, ptr %33, i16 -4
  %97 = load i16, ptr %96
  %98 = icmp ult i16 %84, %97
  br i1 %98, label %b32, label %b15, !prof !10

b30:
  %99 = phi ptr [ %95, %b32 ], [ %85, %b31 ]
  %100 = add nuw i16 %84, 1
  %exitcond4 = icmp eq i16 %100, %81
  br i1 %exitcond4, label %b27, label %b25

b31:
  %101 = shl i16 %84, 2
  %102 = getelementptr inbounds i8, ptr %33, i16 %101
  %103 = getelementptr i8, ptr %102, i16 2
  %104 = load i16, ptr %103
  %105 = icmp sgt i16 %104, 1500
  br i1 %105, label %b28, label %b30

b32:
  %106 = shl i16 %94, 2
  %107 = getelementptr inbounds i8, ptr %95, i16 %106
  %108 = getelementptr i8, ptr %33, i16 %101
  %109 = getelementptr i8, ptr %108, i16 2
  %110 = load i16, ptr %109
  store i16 %110, ptr %107
  %111 = getelementptr i8, ptr %107, i16 2
  store i16 %84, ptr %111
  br label %b30

b33:
  %112 = getelementptr i8, ptr %89, i16 2
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %91)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str15, i16 6))
  %113 = load i16, ptr %112
  %114 = getelementptr i8, ptr %33, i16 -4
  %115 = load i16, ptr %114
  %116 = icmp ult i16 %113, %115
  br i1 %116, label %b36, label %b15, !prof !10

b35:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %33)
  ret i16 0

b36:
  %117 = shl i16 %113, 2
  %118 = getelementptr inbounds i8, ptr %33, i16 %117
  %119 = load ptr, ptr %118
  tail call cc 1005 addrspace(1) void @N$PS(ptr %119)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str16, i16 6))
  %120 = load i16, ptr %89
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %120)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %89)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  %121 = getelementptr i8, ptr %33, i16 -4
  %122 = load i16, ptr %121
  %123 = icmp eq i16 %122, 0
  br i1 %123, label %b35, label %124

124:
  br label %b39

b39:
  %125 = phi ptr [ %33, %124 ], [ %129, %b39 ]
  %126 = phi i16 [ %122, %124 ], [ %128, %b39 ]
  %127 = load ptr, ptr %125
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %127)
  %128 = add i16 %126, -1
  %129 = getelementptr i8, ptr %125, i16 4
  %exitcond5 = icmp eq i16 %128, 0
  br i1 %exitcond5, label %b35, label %b39
}

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PBEG() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$PEND() addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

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
!11 = !{i8 0, i8 2}
!12 = !{i8 0, i8 2}
!13 = !{!"branch_weights", i32 -8192, i32 8191}
!14 = !{!"branch_weights", i32 -8192, i32 8191}
!15 = !{!"branch_weights", i32 1, i32 1048575}
!16 = distinct !{!16, !"inlined"}
!17 = distinct !{!17, !16, !"inlined: argument 0"}
!18 = !{!17}
!19 = !{!17}
!20 = !{!22}
!21 = !{!22}
!22 = distinct !{!22, !23, !"inlined: argument 0"}
!23 = distinct !{!23, !"inlined"}
