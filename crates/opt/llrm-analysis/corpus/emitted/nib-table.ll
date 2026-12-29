target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$constant2 = internal constant [64 x i8] c"j\01\00\00\F6\01\00\00\D9\01\00\00\AA\01\00\00j\01\00\00\1C\01\00\00\C4\00\00\00d\00\00\00j\01\00\00\AA\01\00\00\C4\00\00\00\9C\FF\FF\FF\96\FE\FF\FF\0A\FE\FF\FF'\FE\FF\FF\E4\FE\FF\FF"

define internal cc 1005 i32 @pick(i16 %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca [64 x i8]
  store i16 16, ptr %1, !tbaa !2
  store i16 16, ptr %2, !tbaa !2
  %4 = and i16 %0, 15
  %5 = icmp ult i16 %4, 16
  br i1 %5, label %b3, label %b2, !prof !10

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %6 = sub i16 %4, 0
  %7 = getelementptr inbounds i32, ptr @$constant2, i16 %6
  %8 = load i32, ptr %7, !tbaa !2
  ret i32 %8
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i32
  %1 = call cc 1005 addrspace(1) i32 @pick(i16 3)
  store i32 %1, ptr %0, !tbaa !2
  %2 = load i32, ptr %0, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI4(i32 %2)
  call cc 1005 addrspace(1) void @N$PN()
  ret i16 0
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI4(i32) addrspace(1) memory(inaccessiblemem: readwrite)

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
!9 = !{!"branch_weights", i32 1, i32 1048575}
!10 = !{!"branch_weights", i32 1048575, i32 1}
