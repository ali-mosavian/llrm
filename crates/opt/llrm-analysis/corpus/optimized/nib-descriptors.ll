target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [12 x i8] c"\08\00\05\00\05\00metal\00"
@$str2 = internal constant [22 x i8] c"\08\00\0F\00\0F\00descriptors: ok\00"
@$str3 = internal constant [23 x i8] c"\08\00\10\00\10\00descriptors: bad\00"

define cc 1005 range(i16 0, 2) i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [10 x i8]
  store i32 131073, ptr %0
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store i32 524292, ptr %1
  %2 = getelementptr inbounds nuw i8, ptr %0, i16 8
  store i16 16, ptr %2, !tbaa !2
  tail call void @llvm.experimental.noalias.scope.decl(metadata !13)
  br label %3

3:
  %4 = phi i16 [ %11, %3 ], [ -6, %b1 ]
  %5 = phi i16 [ 0, %b1 ], [ %10, %3 ]
  %6 = getelementptr i8, ptr %0, i16 %4
  %7 = getelementptr i8, ptr %6, i16 8
  %8 = addrspacecast ptr %7 to ptr addrspace(5)
  %9 = load i16, ptr addrspace(5) %8, !alias.scope !14
  %10 = add i16 %9, %5
  %11 = add nsw i16 %4, 2
  %exitcond = icmp eq i16 %11, 0
  br i1 %exitcond, label %12, label %3

12:
  %13 = icmp eq i16 %10, 14
  br i1 %13, label %b14, label %common.ret

common.ret:
  %sink = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str2, i16 6), %b14 ], [ getelementptr inbounds nuw (i8, ptr @$str3, i16 6), %12 ]
  %common.op = phi i16 [ 0, %b14 ], [ 1, %12 ]
  tail call cc 1005 addrspace(1) void @N$PS(ptr %sink)
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 %common.op

b14:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  br label %common.ret
}

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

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
!11 = distinct !{!11, !"inlined"}
!12 = distinct !{!12, !11, !"inlined: argument 0"}
!13 = !{!12}
!14 = !{!12}
