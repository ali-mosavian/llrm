target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [12 x i8] c"\08\00\05\00\05\00empty\00"
@$str2 = internal constant [18 x i8] c"\08\00\0B\00\0B\00not a digit\00"
@$str3 = internal constant [14 x i8] c"\08\00\07\00\07\00too big\00"
@$str4 = internal constant [11 x i8] c"\08\00\04\00\04\001234\00"
@$str5 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str6 = internal constant [11 x i8] c"\08\00\04\00\04\0012x4\00"
@$str7 = internal constant [12 x i8] c"\08\00\05\00\05\0099999\00"
@$str8 = internal constant [18 x i8] c"\08\00\0B\00\0B\00first even \00"
@$str9 = internal constant [20 x i8] c"\08\00\0D\00\0D\00no even value\00"

define internal cc 1005 void @report(ptr %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = getelementptr i8, ptr %0, i16 -4
  %2 = load i16, ptr %1
  %3 = icmp eq i16 %2, 0
  br i1 %3, label %b7, label %4

4:
  %5 = getelementptr i8, ptr %0, i16 %2
  %6 = sub i16 0, %2
  br label %9

7:
  %8 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %10, i16 1)
  %math = extractvalue { i16, i1 } %8, 0
  %ov = extractvalue { i16, i1 } %8, 1
  br i1 %ov, label %b4, label %9

9:
  %10 = phi i16 [ %6, %4 ], [ %math, %7 ]
  %11 = phi i32 [ %20, %7 ], [ 0, %4 ]
  %12 = getelementptr i8, ptr %5, i16 %10
  %13 = load i8, ptr %12
  %14 = add i8 %13, -58
  %15 = icmp ult i8 %14, -10
  br i1 %15, label %b10, label %16

16:
  %17 = add nsw i8 %13, -48
  %18 = mul i32 %11, 10
  %19 = zext nneg i8 %17 to i32
  %20 = add nuw nsw i32 %18, %19
  %21 = icmp ugt i32 %20, 65535
  br i1 %21, label %b8, label %7

b2:
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  ret void

b4:
  %22 = trunc nuw i32 %20 to i16
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %0)
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %22)
  br label %b2

b7:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %0)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  br label %b2

b8:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %0)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  br label %b2

b10:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %0)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  br label %b2
}

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [8 x i8]
  tail call cc 1005 addrspace(1) void @report(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  tail call cc 1005 addrspace(1) void @report(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  tail call cc 1005 addrspace(1) void @report(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  tail call cc 1005 addrspace(1) void @report(ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  store i32 458755, ptr %0
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store i32 589832, ptr %1
  tail call void @llvm.experimental.noalias.scope.decl(metadata !17)
  br label %4

2:
  %3 = add nsw i16 %5, 2
  %exitcond = icmp eq i16 %3, 0
  br i1 %exitcond, label %b3, label %4

4:
  %5 = phi i16 [ %3, %2 ], [ -8, %b1 ]
  %6 = getelementptr i8, ptr %0, i16 %5
  %7 = getelementptr i8, ptr %6, i16 8
  %8 = addrspacecast ptr %7 to ptr addrspace(5)
  %9 = load i16, ptr addrspace(5) %8, !alias.scope !18
  %10 = and i16 %9, 1
  %11 = icmp eq i16 %10, 0
  br i1 %11, label %b4, label %2

b2:
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 0

b3:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6))
  br label %b2

b4:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %9)
  br label %b2
}

declare void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

declare { i16, i1 } @llvm.uadd.with.overflow.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
!13 = !{i8 0, i8 3}
!14 = !{i8 0, i8 2}
!15 = distinct !{!15, !"inlined"}
!16 = distinct !{!16, !15, !"inlined: argument 0"}
!17 = !{!16}
!18 = !{!16}
