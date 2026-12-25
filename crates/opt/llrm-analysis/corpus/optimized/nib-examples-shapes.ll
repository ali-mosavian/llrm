target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [12 x i8] c"\08\00\05\00\05\00area \00"
@$str2 = internal constant [12 x i8] c"\08\00\05\00\05\00mode \00"
@$str3 = internal constant [12 x i8] c"\08\00\05\00\05\00 has \00"
@$str4 = internal constant [15 x i8] c"\08\00\08\00\08\00 columns\00"
@$str5 = internal constant [15 x i8] c"\08\00\08\00\08\00text is \00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [30 x i8]
  store i8 0, ptr %0, !tbaa !2
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 2
  store i16 1, ptr %1, !tbaa !2
  %2 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store i16 2, ptr %2, !tbaa !2
  %3 = getelementptr inbounds nuw i8, ptr %0, i16 10
  store i8 1, ptr %3, align 2, !tbaa !2
  %4 = getelementptr inbounds nuw i8, ptr %0, i16 12
  store i32 0, ptr %4
  %5 = getelementptr inbounds nuw i8, ptr %0, i16 16
  store i16 5, ptr %5, !tbaa !2
  %6 = getelementptr inbounds nuw i8, ptr %0, i16 20
  store i8 2, ptr %6, align 2, !tbaa !2
  %7 = getelementptr inbounds nuw i8, ptr %0, i16 22
  store i16 1, ptr %7, !tbaa !2
  %8 = getelementptr inbounds nuw i8, ptr %0, i16 24
  store i32 262145, ptr %8
  %9 = getelementptr inbounds nuw i8, ptr %0, i16 28
  store i16 5, ptr %9, !tbaa !2
  br label %b3

b3:
  %10 = phi i16 [ %39, %37 ], [ 0, %b1 ]
  %11 = phi i32 [ 0, %b1 ], [ %38, %37 ]
  %12 = getelementptr i8, ptr %0, i16 %10
  %13 = addrspacecast ptr %12 to ptr addrspace(5)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !14)
  %14 = load i8, ptr addrspace(5) %13, !range !11, !alias.scope !15
  switch i8 %14, label %15 [
    i8 0, label %37
    i8 1, label %31
  ]

15:
  %16 = getelementptr inbounds nuw i8, ptr addrspace(5) %13, i16 2
  %17 = getelementptr inbounds nuw i8, ptr addrspace(5) %13, i16 4
  %18 = getelementptr inbounds nuw i8, ptr addrspace(5) %13, i16 8
  %19 = getelementptr i8, ptr %0, i16 %10
  %20 = getelementptr i8, ptr %19, i16 6
  %21 = addrspacecast ptr %20 to ptr addrspace(5)
  %22 = load i16, ptr addrspace(5) %21, !alias.scope !15
  %23 = load i16, ptr addrspace(5) %16, !alias.scope !15
  %24 = sub i16 %22, %23
  %25 = sext i16 %24 to i32
  %26 = load i16, ptr addrspace(5) %18, !alias.scope !15
  %27 = load i16, ptr addrspace(5) %17, !alias.scope !15
  %28 = sub i16 %26, %27
  %29 = sext i16 %28 to i32
  %30 = mul nsw i32 %29, %25
  br label %37

31:
  %32 = getelementptr inbounds nuw i8, ptr addrspace(5) %13, i16 6
  %33 = load i16, ptr addrspace(5) %32, !alias.scope !15
  %34 = zext i16 %33 to i32
  %35 = mul nuw nsw i32 %34, 3
  %36 = mul i32 %35, %34
  br label %37

37:
  %common.op = phi i32 [ %30, %15 ], [ %36, %31 ], [ 0, %b3 ]
  %38 = add i32 %common.op, %11
  %39 = add nuw nsw i16 %10, 10
  %exitcond = icmp eq i16 %39, 30
  br i1 %exitcond, label %b5, label %b3

b5:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI4(i32 %38)
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU1(i8 zeroext 19)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU2(i16 320)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU2(i16 80)
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 0
}

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PI4(i32) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU1(i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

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
!9 = !{!"branch_weights", i32 1, i32 1048575}
!10 = !{!"branch_weights", i32 1048575, i32 1}
!11 = !{i8 0, i8 3}
!12 = distinct !{!12, !"inlined"}
!13 = distinct !{!13, !12, !"inlined: argument 0"}
!14 = !{!13}
!15 = !{!13}
