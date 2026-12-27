target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [27 x i8] c"\08\00\14\00\14\00playing; a key stops\00"
@$str2 = internal constant [14 x i8] c"\08\00\07\00\07\00stopped\00"
@$str3 = internal constant [11 x i8] c"\08\00\04\00\04\00done\00"

define internal cc 1005 range(i8 0, 2) i8 @wait(i16 %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(inaccessiblemem: readwrite) nounwind {
b1:
  %1 = tail call { i16, i16 } @llrm.ia16.asm.cd1a.ax.cx_dx.ax_flags.n(i16 0)
  %2 = icmp eq i16 %0, 0
  br i1 %2, label %common.ret, label %3

3:
  %4 = extractvalue { i16, i16 } %1, 0
  %5 = zext i16 %4 to i32
  %6 = shl nuw i32 %5, 16
  %7 = extractvalue { i16, i16 } %1, 1
  %8 = zext i16 %7 to i32
  %9 = or disjoint i32 %6, %8
  br label %b3

b3:
  %10 = phi i32 [ %20, %b7 ], [ %9, %3 ]
  %11 = phi i16 [ %23, %b7 ], [ %0, %3 ]
  %12 = tail call i16 @llrm.ia16.asm.b401cd16b800007405cd16b80100.-.ax.flags.n()
  %13 = icmp eq i16 %12, 0
  br i1 %13, label %b7, label %common.ret

common.ret:
  %common.op = phi i8 [ 1, %b1 ], [ 1, %b7 ], [ 0, %b3 ]
  ret i8 %common.op

b7:
  %14 = tail call { i16, i16 } @llrm.ia16.asm.cd1a.ax.cx_dx.ax_flags.n(i16 0)
  %15 = extractvalue { i16, i16 } %14, 0
  %16 = extractvalue { i16, i16 } %14, 1
  %17 = zext i16 %15 to i32
  %18 = shl nuw i32 %17, 16
  %19 = zext i16 %16 to i32
  %20 = or disjoint i32 %18, %19
  %21 = icmp ne i32 %20, %10
  %22 = sext i1 %21 to i16
  %23 = add i16 %11, %22
  %24 = icmp eq i16 %23, 0
  br i1 %24, label %common.ret, label %b3
}

define cc 1005 range(i16 0, 2) i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [60 x i8]
  store i32 262474, ptr %0
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store i32 262474, ptr %1
  %2 = getelementptr inbounds nuw i8, ptr %0, i16 8
  store i32 262493, ptr %2
  %3 = getelementptr inbounds nuw i8, ptr %0, i16 12
  store i32 262536, ptr %3
  %4 = getelementptr inbounds nuw i8, ptr %0, i16 16
  store i32 262536, ptr %4
  %5 = getelementptr inbounds nuw i8, ptr %0, i16 20
  store i32 262493, ptr %5
  %6 = getelementptr inbounds nuw i8, ptr %0, i16 24
  store i32 262474, ptr %6
  %7 = getelementptr inbounds nuw i8, ptr %0, i16 28
  store i32 262438, ptr %7
  %8 = getelementptr inbounds nuw i8, ptr %0, i16 32
  store i32 262406, ptr %8
  %9 = getelementptr inbounds nuw i8, ptr %0, i16 36
  store i32 262406, ptr %9
  %10 = getelementptr inbounds nuw i8, ptr %0, i16 40
  store i32 262438, ptr %10
  %11 = getelementptr inbounds nuw i8, ptr %0, i16 44
  store i32 262474, ptr %11
  %12 = getelementptr inbounds nuw i8, ptr %0, i16 48
  store i32 393546, ptr %12
  %13 = getelementptr inbounds nuw i8, ptr %0, i16 52
  store i32 131366, ptr %13
  %14 = getelementptr inbounds nuw i8, ptr %0, i16 56
  store i32 524582, ptr %14
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  br label %b3

b3:
  %15 = phi i16 [ %28, %b8 ], [ -60, %b1 ]
  %16 = getelementptr i8, ptr %0, i16 %15
  %17 = getelementptr i8, ptr %16, i16 60
  %18 = load i16, ptr %17, !tbaa !2
  %19 = zext i16 %18 to i32
  %20 = udiv i32 1193182, %19
  %21 = trunc i32 %20 to i16
  tail call void @llrm.ia16.asm.b0b6e64388d8e64288f8e642e4610c03e661.bx.-.ax_flags.n(i16 %21)
  %22 = getelementptr i8, ptr %0, i16 %15
  %23 = getelementptr i8, ptr %22, i16 62
  %24 = load i16, ptr %23, !tbaa !2
  %25 = tail call cc 1005 addrspace(1) i8 @wait(i16 %24)
  tail call void @llrm.ia16.asm.e46124fce661.-.-.ax_flags.n()
  %26 = icmp eq i8 %25, 0
  br i1 %26, label %common.ret, label %b8

common.ret:
  %sink = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str3, i16 6), %b8 ], [ getelementptr inbounds nuw (i8, ptr @$str2, i16 6), %b3 ]
  %common.op = phi i16 [ 0, %b8 ], [ 1, %b3 ]
  tail call cc 1005 addrspace(1) void @N$PS(ptr %sink)
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 %common.op

b8:
  %27 = tail call cc 1005 addrspace(1) i8 @wait(i16 1)
  %28 = add nsw i16 %15, 4
  %exitcond = icmp eq i16 %28, 0
  br i1 %exitcond, label %common.ret, label %b3
}

declare { i16, i16 } @llrm.ia16.asm.cd1a.ax.cx_dx.ax_flags.n(i16) nounwind memory(inaccessiblemem: readwrite)

declare void @llrm.ia16.asm.b0b6e64388d8e64288f8e642e4610c03e661.bx.-.ax_flags.n(i16) nounwind memory(inaccessiblemem: readwrite)

declare void @llrm.ia16.asm.e46124fce661.-.-.ax_flags.n() nounwind memory(inaccessiblemem: readwrite)

declare i16 @llrm.ia16.asm.b401cd16b800007405cd16b80100.-.ax.flags.n() nounwind memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

!0 = !{!"llrm hir"}
!1 = !{!"place", !5, i64 0}
!2 = !{!1, !1, i64 0}
!3 = !{!"allocation", !5, i64 0}
!4 = !{!3, !3, i64 0}
!5 = !{!"referent", !0, i64 0}
!6 = !{!5, !5, i64 0}
!7 = !{!"absolute", !0, i64 0}
!8 = !{!7, !7, i64 0}
!9 = !{i8 0, i8 2}
!10 = !{!"branch_weights", i32 1, i32 1048575}
!11 = !{!"branch_weights", i32 1048575, i32 1}
