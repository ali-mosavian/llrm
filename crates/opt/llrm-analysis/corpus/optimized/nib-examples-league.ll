target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [13 x i8] c"\08\00\06\00\06\00Rovers\00"
@$str3 = internal constant [13 x i8] c"\08\00\06\00\06\00United\00"
@$str4 = internal constant [15 x i8] c"\08\00\08\00\08\00Athletic\00"
@$str5 = internal constant [16 x i8] c"\08\00\09\00\09\00 lead on \00"
@$str6 = internal constant [9 x i8] c"\08\00\02\00\02\00: \00"
@$str7 = internal constant [13 x i8] c"\08\00\06\00\06\00 from \00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [8 x i8]
  %1 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 3, i16 2)
  store ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6), ptr %1
  %2 = getelementptr inbounds nuw i8, ptr %1, i16 2
  store ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6), ptr %2
  %3 = getelementptr inbounds nuw i8, ptr %1, i16 4
  store ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6), ptr %3
  %4 = getelementptr i8, ptr %1, i16 -4
  %5 = load i16, ptr %4
  %6 = icmp eq i16 %5, 0
  br i1 %6, label %b6, label %7

7:
  br label %b3

b3:
  %8 = phi ptr [ %1, %7 ], [ %22, %b3 ]
  %9 = phi i16 [ %5, %7 ], [ %21, %b3 ]
  %10 = phi ptr [ %13, %b3 ], [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %7 ]
  %11 = getelementptr i8, ptr %10, i16 -4
  %12 = load i16, ptr %11
  %13 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr nonnull %10, i16 1, i16 8)
  %14 = shl i16 %12, 3
  %15 = getelementptr inbounds i8, ptr %13, i16 %14
  %16 = load ptr, ptr %8
  %17 = tail call cc 1005 addrspace(1) ptr @N$BCLN(ptr %16, i16 1)
  store ptr %17, ptr %15
  %18 = getelementptr i8, ptr %15, i16 2
  store i16 0, ptr %18
  %19 = getelementptr i8, ptr %15, i16 4
  store i16 0, ptr %19
  %20 = getelementptr i8, ptr %15, i16 6
  store i16 0, ptr %20
  %21 = add i16 %9, -1
  %22 = getelementptr i8, ptr %8, i16 2
  %exitcond1 = icmp eq i16 %21, 0
  br i1 %exitcond1, label %b7, label %b3

b6:
  %23 = phi ptr [ %13, %b7 ], [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %b1 ], [ %13, %b10 ]
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %1)
  %24 = getelementptr i8, ptr %23, i16 -4
  %25 = load i16, ptr %24
  %26 = icmp eq i16 %25, 0
  br i1 %26, label %b11, label %b13, !prof !12

b7:
  %27 = getelementptr i8, ptr %1, i16 -4
  %28 = load i16, ptr %27
  %29 = icmp eq i16 %28, 0
  br i1 %29, label %b6, label %30

30:
  br label %b10

b10:
  %31 = phi ptr [ %1, %30 ], [ %35, %b10 ]
  %32 = phi i16 [ %28, %30 ], [ %34, %b10 ]
  %33 = load ptr, ptr %31
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %33)
  %34 = add i16 %32, -1
  %35 = getelementptr i8, ptr %31, i16 2
  %exitcond2 = icmp eq i16 %34, 0
  br i1 %exitcond2, label %b6, label %b10

b11:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b13:
  tail call void @llvm.experimental.noalias.scope.decl(metadata !45)
  %36 = getelementptr inbounds nuw i8, ptr %23, i16 2
  %37 = load i16, ptr %36, !alias.scope !46
  %38 = add i16 %37, 1
  store i16 %38, ptr %36, !alias.scope !46
  tail call void @llvm.experimental.noalias.scope.decl(metadata !41)
  %39 = getelementptr inbounds nuw i8, ptr %23, i16 4
  %40 = load i16, ptr %39, !alias.scope !42
  %41 = add i16 %40, 1
  store i16 %41, ptr %39, !alias.scope !42
  %42 = icmp eq i16 %25, 1
  br i1 %42, label %b11, label %b15, !prof !47

b15:
  tail call void @llvm.experimental.noalias.scope.decl(metadata !37)
  %43 = getelementptr inbounds nuw i8, ptr %23, i16 10
  %44 = load i16, ptr %43, !alias.scope !38
  %45 = add i16 %44, 1
  store i16 %45, ptr %43, !alias.scope !38
  tail call void @llvm.experimental.noalias.scope.decl(metadata !33)
  %46 = getelementptr inbounds nuw i8, ptr %23, i16 14
  %47 = load i16, ptr %46, !alias.scope !34
  %48 = add i16 %47, 1
  store i16 %48, ptr %46, !alias.scope !34
  %49 = icmp ugt i16 %25, 2
  br i1 %49, label %b17, label %b11, !prof !11

b17:
  tail call void @llvm.experimental.noalias.scope.decl(metadata !29)
  %50 = getelementptr inbounds nuw i8, ptr %23, i16 20
  %51 = load i16, ptr %50, !alias.scope !30
  %52 = add i16 %51, 1
  store i16 %52, ptr %50, !alias.scope !30
  tail call void @llvm.experimental.noalias.scope.decl(metadata !25)
  %53 = getelementptr inbounds nuw i8, ptr %23, i16 22
  %54 = load i16, ptr %53, !alias.scope !26
  %55 = add i16 %54, 1
  store i16 %55, ptr %53, !alias.scope !26
  br label %b19

b19:
  %56 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %b17 ], [ %62, %b19 ]
  %57 = phi i16 [ 0, %b17 ], [ %71, %b19 ]
  %58 = shl i16 %57, 3
  %59 = getelementptr inbounds i8, ptr %23, i16 %58
  %60 = getelementptr i8, ptr %56, i16 -4
  %61 = load i16, ptr %60
  %62 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr nonnull %56, i16 1, i16 2)
  %63 = shl i16 %61, 1
  %64 = getelementptr inbounds i8, ptr %62, i16 %63
  %65 = getelementptr i8, ptr %59, i16 2
  %66 = load i16, ptr %65
  %67 = getelementptr i8, ptr %59, i16 4
  %68 = load i16, ptr %67
  %69 = mul i16 %66, 3
  %70 = add i16 %69, %68
  store i16 %70, ptr %64
  %71 = add nuw i16 %57, 1
  %exitcond3 = icmp eq i16 %71, %25
  br i1 %exitcond3, label %b21, label %b19

b21:
  %72 = getelementptr i8, ptr %62, i16 -4
  %73 = load i16, ptr %72
  tail call void @llvm.experimental.noalias.scope.decl(metadata !21)
  %74 = icmp eq i16 %73, 0
  br i1 %74, label %75, label %76, !prof !14

75:
  tail call cc 1005 addrspace(1) void @N$EBND(), !noalias !22
  unreachable

76:
  %77 = load i16, ptr %62, !alias.scope !22
  br label %78

78:
  %79 = phi i16 [ 0, %76 ], [ %88, %78 ]
  %80 = phi i16 [ %77, %76 ], [ %87, %78 ]
  %81 = phi i16 [ 0, %76 ], [ %86, %78 ]
  %82 = shl i16 %79, 1
  %83 = getelementptr inbounds i8, ptr %62, i16 %82
  %84 = load i16, ptr %83, !alias.scope !22
  %85 = icmp sgt i16 %84, %80
  %86 = select i1 %85, i16 %79, i16 %81
  %87 = tail call i16 @llvm.smax.i16(i16 %84, i16 %80), !noalias !22
  %88 = add nuw i16 %79, 1
  %exitcond = icmp eq i16 %88, %73
  br i1 %exitcond, label %89, label %78

89:
  %90 = getelementptr i8, ptr %23, i16 -4
  %91 = load i16, ptr %90
  %92 = icmp ugt i16 %91, %86
  br i1 %92, label %b22, label %b11, !prof !11

b22:
  %93 = shl i16 %86, 3
  %94 = getelementptr inbounds i8, ptr %23, i16 %93
  %95 = load ptr, ptr %94
  tail call cc 1005 addrspace(1) void @N$PS(ptr %95)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %87)
  tail call cc 1005 addrspace(1) void @N$PN()
  %96 = getelementptr i8, ptr %62, i16 -4
  %97 = load i16, ptr %96
  %98 = icmp eq i16 %97, 0
  br i1 %98, label %b27, label %99

99:
  %100 = addrspacecast ptr %0 to ptr addrspace(1)
  %101 = getelementptr i8, ptr %23, i16 6
  br label %b25

b25:
  %102 = phi ptr [ %113, %b30 ], [ %101, %99 ]
  %103 = phi i16 [ 0, %99 ], [ %112, %b30 ]
  %104 = shl i16 %103, 1
  %105 = getelementptr i8, ptr %62, i16 %104
  %106 = load i16, ptr %105
  %107 = icmp sgt i16 %106, 1
  br i1 %107, label %b28, label %b30

b27:
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %62)
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  %108 = icmp eq ptr %23, null
  br i1 %108, label %b33, label %b34

b28:
  %109 = getelementptr i8, ptr %23, i16 -4
  %110 = load i16, ptr %109
  %111 = icmp ult i16 %103, %110
  br i1 %111, label %b32, label %b11, !prof !11

b30:
  %112 = add nuw i16 %103, 1
  %113 = getelementptr i8, ptr %102, i16 8
  %exitcond4 = icmp eq i16 %97, %112
  br i1 %exitcond4, label %b27, label %b25

b32:
  %114 = getelementptr i8, ptr %102, i16 -6
  %copyload = load ptr, ptr %114, align 1
  %115 = getelementptr i8, ptr %102, i16 -4
  %copyload5 = load i16, ptr %115, align 1
  %116 = getelementptr i8, ptr %102, i16 -2
  %copyload6 = load i16, ptr %116, align 1
  %copyload7 = load i16, ptr %102, align 1
  %117 = call cc 1005 addrspace(1) ptr @N$BCLN(ptr %copyload, i16 1)
  %118 = getelementptr i8, ptr %117, i16 -4
  %119 = load i16, ptr %118
  %120 = addrspacecast ptr %117 to ptr addrspace(1)
  store i16 %119, ptr %0, !tbaa !2
  %121 = getelementptr inbounds i8, ptr %0, i16 2
  store i16 %119, ptr %121, !tbaa !2
  %122 = getelementptr inbounds i8, ptr %0, i16 4
  store ptr addrspace(1) %120, ptr %122, !tbaa !2
  %123 = mul i16 %copyload5, 3
  %124 = add i16 %123, %copyload6
  call void @llvm.experimental.noalias.scope.decl(metadata !17)
  %125 = add i16 %copyload6, %copyload5
  %126 = add i16 %125, %copyload7
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %100)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  call cc 1005 addrspace(1) void @N$PI2(i16 %124)
  call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  call cc 1005 addrspace(1) void @N$PI2(i16 %126)
  call cc 1005 addrspace(1) void @N$PN()
  call cc 1005 addrspace(1) void @N$BDRP(ptr %117)
  br label %b30

b33:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %23)
  ret i16 0

b34:
  %127 = getelementptr i8, ptr %23, i16 -4
  %128 = load i16, ptr %127
  %129 = icmp eq i16 %128, 0
  br i1 %129, label %b33, label %130

130:
  br label %b37

b37:
  %131 = phi ptr [ %23, %130 ], [ %135, %b37 ]
  %132 = phi i16 [ %128, %130 ], [ %134, %b37 ]
  %133 = load ptr, ptr %131
  call cc 1005 addrspace(1) void @N$BDRP(ptr %133)
  %134 = add i16 %132, -1
  %135 = getelementptr i8, ptr %131, i16 8
  %exitcond5 = icmp eq i16 %134, 0
  br i1 %exitcond5, label %b33, label %b37
}

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 ptr @N$BCLN(ptr, i16) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

declare i16 @llvm.smax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

!0 = !{!"llrm hir"}
!1 = !{!"place", !5, i64 0}
!2 = !{!1, !1, i64 0}
!3 = !{!"allocation", !5, i64 0}
!4 = !{!3, !3, i64 0}
!5 = !{!"referent", !0, i64 0}
!6 = !{!5, !5, i64 0}
!7 = !{!"absolute", !0, i64 0}
!8 = !{!7, !7, i64 0}
!9 = !{i16 0, i16 -32768}
!10 = !{!"branch_weights", i32 1, i32 1048575}
!11 = !{!"branch_weights", i32 1048575, i32 1}
!12 = !{!"branch_weights", i32 1, i32 1048575}
!13 = !{!"branch_weights", i32 1, i32 1048575}
!14 = !{!"branch_weights", i32 1, i32 1048575}
!15 = distinct !{!15, !"inlined"}
!16 = distinct !{!16, !15, !"inlined: argument 0"}
!17 = !{!16}
!18 = !{!16}
!19 = distinct !{!19, !"inlined"}
!20 = distinct !{!20, !19, !"inlined: argument 0"}
!21 = !{!20}
!22 = !{!20}
!23 = distinct !{!23, !"inlined"}
!24 = distinct !{!24, !23, !"inlined: argument 0"}
!25 = !{!24}
!26 = !{!24}
!27 = distinct !{!27, !"inlined"}
!28 = distinct !{!28, !27, !"inlined: argument 0"}
!29 = !{!28}
!30 = !{!28}
!31 = distinct !{!31, !"inlined"}
!32 = distinct !{!32, !31, !"inlined: argument 0"}
!33 = !{!32}
!34 = !{!32}
!35 = distinct !{!35, !"inlined"}
!36 = distinct !{!36, !35, !"inlined: argument 0"}
!37 = !{!36}
!38 = !{!36}
!39 = distinct !{!39, !"inlined"}
!40 = distinct !{!40, !39, !"inlined: argument 0"}
!41 = !{!40}
!42 = !{!40}
!43 = distinct !{!43, !"inlined"}
!44 = distinct !{!44, !43, !"inlined: argument 0"}
!45 = !{!44}
!46 = !{!44}
!47 = !{!"branch_weights", i32 1, i32 1048575}
