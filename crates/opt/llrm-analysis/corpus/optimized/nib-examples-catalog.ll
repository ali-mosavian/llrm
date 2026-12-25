target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [11 x i8] c"\08\00\04\00\04\00bolt\00"
@$str3 = internal constant [11 x i8] c"\08\00\04\00\04\00gear\00"
@$str4 = internal constant [10 x i8] c"\08\00\03\00\03\00cog\00"
@$str5 = internal constant [10 x i8] c"\08\00\03\00\03\00pin\00"
@$str6 = internal constant [9 x i8] c"\08\00\02\00\02\00: \00"
@$str7 = internal constant [11 x i8] c"\08\00\04\00\04\00 at \00"
@$str8 = internal constant [13 x i8] c"\08\00\06\00\06\00no pin\00"
@$str9 = internal constant [21 x i8] c"\08\00\0E\00\0E\00cheapest gear \00"
@$str10 = internal constant [14 x i8] c"\08\00\07\00\07\00no gear\00"
@$str11 = internal constant [24 x i8] c"\08\00\11\00\11\00 under 20, first \00"
@$str12 = internal constant [12 x i8] c"\08\00\05\00\05\00low: \00"
@$str13 = internal constant [9 x i8] c"\08\00\02\00\02\00 (\00"
@$str14 = internal constant [8 x i8] c"\08\00\01\00\01\00)\00"
@$str15 = internal constant [10 x i8] c"\08\00\03\00\03\00nut\00"
@$str16 = internal constant [13 x i8] c"\08\00\06\00\06\00 parts\00"

define internal cc 1006 void @Catalog.add(ptr addrspace(5) nocapture nofree "llrm.reads"="0:2" "llrm.writes"="0:2" %0, i16 range(i16 3, 5) %1, i16 range(i16 3, 5) %2, ptr %3, i16 range(i16 1, 31) %4, i16 range(i16 0, 501) %5) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %6 = addrspacecast ptr %3 to ptr addrspace(1)
  %7 = alloca [8 x i8]
  store i16 %1, ptr %7, !tbaa !2
  %8 = getelementptr inbounds nuw i8, ptr %7, i16 2
  store i16 %2, ptr %8, !tbaa !2
  %9 = getelementptr inbounds nuw i8, ptr %7, i16 4
  store ptr addrspace(1) %6, ptr %9, !tbaa !2
  %10 = addrspacecast ptr %7 to ptr addrspace(1)
  %11 = load ptr, ptr addrspace(5) %0
  %12 = getelementptr i8, ptr %11, i16 -4
  %13 = load i16, ptr %12
  %14 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr %11, i16 1, i16 6)
  store ptr %14, ptr addrspace(5) %0
  %15 = mul i16 %13, 6
  %16 = getelementptr inbounds i8, ptr %14, i16 %15
  %17 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %10)
  store ptr %17, ptr %16
  %18 = getelementptr i8, ptr %16, i16 2
  store i16 %4, ptr %18
  %19 = getelementptr i8, ptr %16, i16 4
  store i16 %5, ptr %19
  ret void
}

define internal cc 1006 void @find(ptr addrspace(5) nocapture nofree writeonly "llrm.reads"="" "llrm.writes"="0:1,2:6" %0, ptr %1, ptr %2, i16 range(i16 3, 5) %3, i16 range(i16 3, 5) %4, ptr %5) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(read, argmem: readwrite) {
b1:
  %6 = addrspacecast ptr %5 to ptr addrspace(1)
  %7 = alloca [8 x i8]
  %8 = alloca [8 x i8]
  %9 = alloca [8 x i8]
  store i16 %3, ptr %9, !tbaa !2
  %10 = getelementptr inbounds nuw i8, ptr %9, i16 2
  store i16 %4, ptr %10, !tbaa !2
  %11 = getelementptr inbounds nuw i8, ptr %9, i16 4
  store ptr addrspace(1) %6, ptr %11, !tbaa !2
  %12 = addrspacecast ptr %9 to ptr addrspace(1)
  %13 = getelementptr i8, ptr %1, i16 -4
  %14 = load i16, ptr %13
  %15 = icmp eq i16 %14, 0
  br i1 %15, label %b5, label %16

16:
  %17 = addrspacecast ptr %8 to ptr addrspace(1)
  br label %b3

b3:
  %18 = phi ptr [ %36, %b8 ], [ %1, %16 ]
  %19 = phi i16 [ %35, %b8 ], [ %14, %16 ]
  %20 = load ptr, ptr %18
  %21 = getelementptr i8, ptr %20, i16 -4
  %22 = load i16, ptr %21
  %23 = addrspacecast ptr %20 to ptr addrspace(1)
  store i16 %22, ptr %8, !tbaa !2
  %24 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 %22, ptr %24, !tbaa !2
  %25 = getelementptr inbounds i8, ptr %8, i16 4
  store ptr addrspace(1) %23, ptr %25, !tbaa !2
  %26 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %17, ptr addrspace(1) %12)
  %27 = icmp eq i8 %26, 0
  br i1 %27, label %b6, label %b8

b5:
  %28 = getelementptr i8, ptr %2, i16 -4
  %29 = load i16, ptr %28
  %30 = icmp eq i16 %29, 0
  br i1 %30, label %b15, label %31

31:
  %32 = addrspacecast ptr %7 to ptr addrspace(1)
  br label %b13

b6:
  %33 = addrspacecast ptr %18 to ptr addrspace(1)
  store i8 0, ptr addrspace(5) %0
  %34 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store ptr addrspace(1) %33, ptr addrspace(5) %34
  br label %common.ret

b8:
  %35 = add i16 %19, -1
  %36 = getelementptr i8, ptr %18, i16 6
  %exitcond1 = icmp eq i16 %35, 0
  br i1 %exitcond1, label %b5, label %b3

common.ret:
  ret void

b13:
  %37 = phi ptr [ %50, %b18 ], [ %2, %31 ]
  %38 = phi i16 [ %49, %b18 ], [ %29, %31 ]
  %39 = load ptr, ptr %37
  %40 = getelementptr i8, ptr %39, i16 -4
  %41 = load i16, ptr %40
  %42 = addrspacecast ptr %39 to ptr addrspace(1)
  store i16 %41, ptr %7, !tbaa !2
  %43 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %41, ptr %43, !tbaa !2
  %44 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %42, ptr %44, !tbaa !2
  %45 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %32, ptr addrspace(1) %12)
  %46 = icmp eq i8 %45, 0
  br i1 %46, label %b16, label %b18

b15:
  store i8 1, ptr addrspace(5) %0
  br label %common.ret

b16:
  %47 = addrspacecast ptr %37 to ptr addrspace(1)
  store i8 0, ptr addrspace(5) %0
  %48 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store ptr addrspace(1) %47, ptr addrspace(5) %48
  br label %common.ret

b18:
  %49 = add i16 %38, -1
  %50 = getelementptr i8, ptr %37, i16 6
  %exitcond3 = icmp eq i16 %49, 0
  br i1 %exitcond3, label %b15, label %b13
}

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [2 x i8]
  %1 = alloca [2 x i8]
  %2 = alloca [8 x i8]
  %3 = alloca [6 x i8]
  %4 = alloca [6 x i8]
  %5 = alloca [6 x i8]
  %6 = alloca [2 x i8]
  call void @llvm.lifetime.start.p0(i64 2, ptr nonnull %1)
  store ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), ptr %1, !tbaa !2
  %7 = addrspacecast ptr %1 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @Catalog.add(ptr addrspace(5) %7, i16 4, i16 4, ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6), i16 5, i16 40)
  call cc 1006 addrspace(1) void @Catalog.add(ptr addrspace(5) %7, i16 4, i16 4, ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6), i16 30, i16 3)
  call cc 1006 addrspace(1) void @Catalog.add(ptr addrspace(5) %7, i16 3, i16 3, ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6), i16 12, i16 0)
  %8 = load ptr, ptr %1, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  call void @llvm.lifetime.end.p0(i64 2, ptr nonnull %1)
  store ptr %8, ptr %6, !tbaa !2
  call void @llvm.lifetime.start.p0(i64 2, ptr nonnull %0)
  store ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), ptr %0, !tbaa !2
  %9 = addrspacecast ptr %0 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @Catalog.add(ptr addrspace(5) %9, i16 4, i16 4, ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6), i16 28, i16 9)
  call cc 1006 addrspace(1) void @Catalog.add(ptr addrspace(5) %9, i16 3, i16 3, ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6), i16 2, i16 100)
  %10 = load ptr, ptr %0, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  call void @llvm.lifetime.end.p0(i64 2, ptr nonnull %0)
  %11 = addrspacecast ptr %5 to ptr addrspace(5)
  %12 = addrspacecast ptr %6 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @find(ptr addrspace(5) %11, ptr %8, ptr %10, i16 3, i16 3, ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  %13 = load i8, ptr %5, !tbaa !2, !range !12
  %14 = icmp eq i8 %13, 0
  br i1 %14, label %b4, label %b3

b2:
  tail call cc 1005 addrspace(1) void @N$PN()
  %15 = addrspacecast ptr %4 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @find(ptr addrspace(5) %15, ptr %8, ptr %10, i16 4, i16 4, ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  %16 = addrspacecast ptr %3 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @find(ptr addrspace(5) %16, ptr %10, ptr %8, i16 4, i16 4, ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  %copyload = load i8, ptr %4, align 1
  %17 = icmp eq i8 %copyload, 0
  %18 = load i8, ptr %3, align 1
  %19 = icmp eq i8 %18, 0
  %or.cond = select i1 %17, i1 %19, i1 false
  br i1 %or.cond, label %b9, label %b7

b3:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6))
  br label %b2

b4:
  %20 = getelementptr inbounds nuw i8, ptr %5, i16 2
  %21 = load ptr addrspace(1), ptr %20, !tbaa !2
  %22 = load ptr, ptr addrspace(1) %21
  tail call cc 1005 addrspace(1) void @N$PS(ptr %22)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  %23 = getelementptr i8, ptr addrspace(1) %21, i16 4
  %24 = load i16, ptr addrspace(1) %23
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %24)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  %25 = getelementptr i8, ptr addrspace(1) %21, i16 2
  %26 = load i16, ptr addrspace(1) %25
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %26)
  br label %b2

b6:
  tail call cc 1005 addrspace(1) void @N$PN()
  %27 = getelementptr i8, ptr %8, i16 -4
  %28 = load i16, ptr %27
  %29 = icmp eq i16 %28, 0
  br i1 %29, label %b11, label %30

30:
  br label %33

31:
  %32 = add nuw i16 %34, 1
  %exitcond = icmp eq i16 %32, %28
  br i1 %exitcond, label %b12, label %33

33:
  %34 = phi i16 [ %32, %31 ], [ 0, %30 ]
  %35 = mul i16 %34, 6
  %36 = getelementptr inbounds i8, ptr %8, i16 %35
  %37 = getelementptr i8, ptr %36, i16 2
  %38 = load i16, ptr %37
  %39 = icmp ult i16 %38, 21
  br i1 %39, label %31, label %40

40:
  %41 = icmp eq i16 %34, 0
  br i1 %41, label %b11, label %b12, !prof !15

b7:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str10, i16 6))
  br label %b6

b9:
  %sroa_idx3 = getelementptr inbounds nuw i8, ptr %3, i16 2
  %copyload5 = load ptr addrspace(1), ptr %sroa_idx3, align 1
  %sroa_idx1 = getelementptr inbounds nuw i8, ptr %4, i16 2
  %copyload2 = load ptr addrspace(1), ptr %sroa_idx1, align 1
  tail call void @llvm.experimental.noalias.scope.decl(metadata !20)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !22)
  %42 = getelementptr inbounds nuw i8, ptr addrspace(1) %copyload2, i16 2
  %43 = load i16, ptr addrspace(1) %42, !noalias !23, !alias.scope !24
  %44 = getelementptr inbounds nuw i8, ptr addrspace(1) %copyload5, i16 2
  %45 = load i16, ptr addrspace(1) %44, !noalias !24, !alias.scope !23
  %46 = icmp ugt i16 %43, %45
  %47 = select i1 %46, ptr addrspace(1) %copyload5, ptr addrspace(1) %copyload2
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6))
  %48 = getelementptr i8, ptr addrspace(1) %47, i16 2
  %49 = load i16, ptr addrspace(1) %48
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %49)
  br label %b6

b11:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b12:
  %50 = phi i16 [ %34, %40 ], [ %28, %31 ]
  %51 = load ptr, ptr %8
  %52 = getelementptr i8, ptr %51, i16 -4
  %53 = load i16, ptr %52
  %54 = icmp eq i16 %53, 0
  br i1 %54, label %55, label %56, !prof !14

55:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

56:
  %57 = addrspacecast ptr %2 to ptr addrspace(5)
  %58 = addrspacecast ptr %2 to ptr addrspace(1)
  %59 = addrspacecast ptr %51 to ptr addrspace(1)
  store i32 65537, ptr addrspace(5) %57
  %60 = getelementptr inbounds nuw i8, ptr addrspace(5) %57, i16 4
  store ptr addrspace(1) %59, ptr addrspace(5) %60
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %50)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6))
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %58)
  call cc 1005 addrspace(1) void @N$PN()
  %61 = getelementptr i8, ptr %8, i16 -4
  %62 = load i16, ptr %61
  %63 = icmp eq i16 %62, 0
  br i1 %63, label %b17, label %64

64:
  br label %b15

b15:
  %65 = phi i16 [ %80, %b20 ], [ 0, %64 ]
  %66 = mul i16 %65, 6
  %67 = getelementptr inbounds i8, ptr %8, i16 %66
  %68 = getelementptr i8, ptr %67, i16 4
  %69 = load i16, ptr %68
  %70 = icmp ult i16 %69, 5
  br i1 %70, label %b18, label %b20

b17:
  call cc 1006 addrspace(1) void @Catalog.add(ptr addrspace(5) %12, i16 3, i16 3, ptr getelementptr inbounds nuw (i8, ptr @$str15, i16 6), i16 1, i16 500)
  %71 = load ptr, ptr %6, !tbaa !2
  %72 = getelementptr i8, ptr %71, i16 -4
  %73 = load i16, ptr %72
  call cc 1005 addrspace(1) void @N$PU2(i16 %73)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str16, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  %74 = icmp eq ptr %10, null
  br i1 %74, label %b28, label %b23

b18:
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str12, i16 6))
  %75 = getelementptr inbounds i8, ptr %8, i16 %66
  %76 = load ptr, ptr %75
  call cc 1005 addrspace(1) void @N$PS(ptr %76)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str13, i16 6))
  %77 = getelementptr i8, ptr %8, i16 %66
  %78 = getelementptr i8, ptr %77, i16 4
  %79 = load i16, ptr %78
  call cc 1005 addrspace(1) void @N$PU2(i16 %79)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str14, i16 6))
  call cc 1005 addrspace(1) void @N$PN()
  br label %b20

b20:
  %80 = add nuw i16 %65, 1
  %exitcond1 = icmp eq i16 %80, %62
  br i1 %exitcond1, label %b17, label %b15

b23:
  %81 = getelementptr i8, ptr %10, i16 -4
  %82 = load i16, ptr %81
  %83 = icmp eq i16 %82, 0
  br i1 %83, label %b28, label %84

84:
  br label %b26

b26:
  %85 = phi ptr [ %10, %84 ], [ %89, %b26 ]
  %86 = phi i16 [ %82, %84 ], [ %88, %b26 ]
  %87 = load ptr, ptr %85
  call cc 1005 addrspace(1) void @N$BDRP(ptr %87)
  %88 = add i16 %86, -1
  %89 = getelementptr i8, ptr %85, i16 6
  %exitcond2 = icmp eq i16 %88, 0
  br i1 %exitcond2, label %b28, label %b26

b27:
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %71)
  ret i16 0

b28:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %10)
  %90 = getelementptr i8, ptr %71, i16 -4
  %91 = load i16, ptr %90
  %92 = icmp eq i16 %91, 0
  br i1 %92, label %b27, label %93

93:
  br label %b31

b31:
  %94 = phi ptr [ %71, %93 ], [ %98, %b31 ]
  %95 = phi i16 [ %91, %93 ], [ %97, %b31 ]
  %96 = load ptr, ptr %94
  call cc 1005 addrspace(1) void @N$BDRP(ptr %96)
  %97 = add i16 %95, -1
  %98 = getelementptr i8, ptr %94, i16 6
  %exitcond3 = icmp eq i16 %97, 0
  br i1 %exitcond3, label %b27, label %b31
}

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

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
!9 = !{i16 0, i16 10923}
!10 = !{!"branch_weights", i32 1, i32 1048575}
!11 = !{!"branch_weights", i32 1048575, i32 1}
!12 = !{i8 0, i8 2}
!13 = !{!"branch_weights", i32 1, i32 1048575}
!14 = !{!"branch_weights", i32 1, i32 1048575}
!15 = !{!"branch_weights", i32 1, i32 1048575}
!16 = !{!"branch_weights", i32 1, i32 1048575}
!17 = !{!"branch_weights", i32 1, i32 1048575}
!18 = distinct !{!18, !"inlined"}
!19 = distinct !{!19, !18, !"inlined: argument 0"}
!20 = !{!19}
!21 = distinct !{!21, !18, !"inlined: argument 1"}
!22 = !{!21}
!23 = !{!21}
!24 = !{!19}
