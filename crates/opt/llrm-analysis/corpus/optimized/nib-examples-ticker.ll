target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$var_ticks = internal global [2 x i8] zeroinitializer, align 2
@$var_previous = internal global [4 x i8] zeroinitializer, align 4
@$str4 = internal constant [12 x i8] c"\08\00\05\00\05\00tick \00"
@$str5 = internal constant [9 x i8] c"\08\00\02\00\02\00: \00"
@$str6 = internal constant [13 x i8] c"\08\00\06\00\06\00 spins\00"
@$str7 = internal constant [13 x i8] c"\08\00\06\00\06\00 ticks\00"

define x86_intrcc void @_tick(ptr nocapture nofree readnone %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = load volatile i16, ptr @$var_ticks, !tbaa !2
  %2 = add i16 %1, 1
  store volatile i16 %2, ptr @$var_ticks, !tbaa !2
  %3 = load volatile ptr addrspace(1), ptr @$var_previous, align 4, !tbaa !2
  tail call addrspace(1) void @LL$CHAIN(ptr addrspace(1) %3)
  ret void
}

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = tail call addrspace(1) ptr addrspace(1) @LL$VECTOR(i8 zeroext 28)
  store volatile ptr addrspace(1) %0, ptr @$var_previous, align 4, !tbaa !2
  tail call addrspace(1) void @LL$SET_VECTOR(i8 zeroext 28, ptr addrspace(1) @_tick)
  br label %b3

b3:
  %1 = phi i32 [ 1, %b1 ], [ %10, %b7 ]
  %2 = phi i16 [ 0, %b1 ], [ %8, %b7 ]
  %3 = load volatile i16, ptr @$var_ticks, !tbaa !2
  %4 = add nuw nsw i16 %2, 9
  %5 = icmp ult i16 %3, %4
  br i1 %5, label %b7, label %b5

b4:
  %6 = load volatile ptr addrspace(1), ptr @$var_previous, align 4, !tbaa !2
  tail call addrspace(1) void @LL$SET_VECTOR(i8 zeroext 28, ptr addrspace(1) %6)
  %7 = load volatile i16, ptr @$var_ticks, !tbaa !2
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %7)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  ret i16 0

b5:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %3)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  tail call cc 1005 addrspace(1) void @N$PU4(i32 %1)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  br label %b7

b7:
  %8 = phi i16 [ %3, %b5 ], [ %2, %b3 ]
  %9 = icmp ult i16 %8, 36
  %10 = add i32 %1, 1
  br i1 %9, label %b3, label %b4
}

declare i32 @LL$WRITE_FILE(i16, ptr addrspace(1), i16) addrspace(1)

declare ptr addrspace(1) @LL$VECTOR(i8) addrspace(1)

declare void @LL$SET_VECTOR(i8, ptr addrspace(1)) addrspace(1)

declare void @LL$CHAIN(ptr addrspace(1)) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU4(i32) addrspace(1) memory(inaccessiblemem: readwrite)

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
