target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [8 x i8] zeroinitializer
@$qb$statementTable = internal constant [308 x i8] c"\01\00\00\00\01\00\00\00\01\00\00\00\00\00\01\00\00\00\05\00\00\00\02\00\00\00\00\00\01\00\00\00\06\00\00\00\03\00\00\00\00\00\01\00\00\00\0A\00\00\00\0E\00\00\00\00\00\01\00\00\00\0C\00\00\00\10\00\00\00\00\00\01\00\00\00\0D\00\00\00\15\00\00\00\00\00\01\00\00\00\0E\00\00\00\1A\00\00\00\00\00\01\00\00\00\11\00\00\00!\00\00\00\00\00\01\00\00\00\12\00\00\00#\00\00\00\00\00\01\00\00\00\13\00\00\00%\00\00\00\00\00\01\00\00\00\0B\00\00\00)\00\00\00\00\00\01\00\00\00\14\00\00\00*\00\00\00\00\00\01\00\00\00\18\00\00\005\00\00\00\00\00\01\00\00\00\1A\00\00\007\00\00\00\00\00\01\00\00\00\1B\00\00\00<\00\00\00\00\00\01\00\00\00\1E\00\00\00D\00\00\00\00\00\01\00\00\00\1F\00\00\00F\00\00\00\00\00\01\00\00\00 \00\00\00H\00\00\00\00\00\01\00\00\00\19\00\00\00L\00\00\00\00\00\01\00\00\00\02\00\00\00M\00\00\00\00\00\01\00\00\00\22\00\00\00Q\00\00\00\00\00\01\00\00\00$\00\00\00T\00\00\00\00\00"
@"X#" = internal global [1 x double] zeroinitializer, align 1
@"S!" = internal global [1 x float] zeroinitializer, align 1
@"Z#" = internal global [1 x double] zeroinitializer, align 1
@"K%" = internal global [1 x i16] zeroinitializer, align 1
@$arguments$7 = internal global [14 x i8] zeroinitializer
@$float4 = internal constant [8 x i8] c"\F5:\B7\D0,.\D6@"
@$string5 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string5, i16 4), [2 x i8] c"ok" }>
@$string6 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string6, i16 4), [2 x i8] c".\00" }>
@$float7 = internal constant [4 x i8] c"gq\B1F"
@$string8 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string8, i16 4), [2 x i8] c"ok" }>
@$string9 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string9, i16 4), [2 x i8] c".\00" }>
@$string10 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string10, i16 4), [6 x i8] c"error\00" }>
@$qb$readData = internal constant [81 x i8] c" 22712.6,22712.8,23000,100000,-23000,-100000,0,1D+300\00 22712,22713,-22713,100000\00"
@$QB$ACTIVE = internal global i16 0
@$QB$ERL = internal global i16 0

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr %site)
  br label %b1

b1:
  store i16 1, ptr @$QB$ACTIVE
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  br label %b5

b2:
  store i16 13, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string10)
          to label %62 unwind label %landing

b3:
  store i16 14, ptr %site
  invoke cc 1000 addrspace(1) void @"llrm.qb.$QB$DATA:0"()
          to label %66 unwind label %landing

b4:
  store i16 14, ptr %site
  invoke cc 1000 addrspace(1) void @"llrm.qb.$QB$DATA:1"()
          to label %67 unwind label %landing

b5:
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @"llrm.qb.$QB$RSTB:0"(i16 0)
          to label %68 unwind label %landing

b6:
  store i16 1, ptr @"K%", !tbaa !2
  store i16 8, ptr @$data, !tbaa !2
  %0 = getelementptr i8, ptr @$data, i16 2
  store i16 1, ptr %0, !tbaa !2
  br label %b7

b7:
  %1 = getelementptr i8, ptr @$data, i16 2
  %2 = load i16, ptr %1, !tbaa !2
  %3 = icmp sge i16 %2, 0
  br i1 %3, label %b8, label %b9

b8:
  %4 = load i16, ptr @"K%", !tbaa !2
  %5 = load i16, ptr @$data, !tbaa !2
  %6 = icmp sle i16 %4, %5
  br i1 %6, label %b10, label %b11

b9:
  %7 = load i16, ptr @"K%", !tbaa !2
  %8 = load i16, ptr @$data, !tbaa !2
  %9 = icmp sge i16 %7, %8
  br i1 %9, label %b10, label %b11

b10:
  %10 = addrspacecast ptr @"X#" to ptr addrspace(1)
  store i16 1, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDR8(ptr addrspace(1) %10)
          to label %70 unwind label %landing

b11:
  store i16 6, ptr %site
  invoke cc 1000 addrspace(1) void @"llrm.qb.$QB$RSTB:1"(i16 0)
          to label %69 unwind label %landing

b12:
  store i16 -1, ptr @$arguments$7, !tbaa !2
  %11 = load i16, ptr @$arguments$7, !tbaa !2
  %12 = sitofp i16 %11 to double
  %13 = fpround double %12 to double
  store double %13, ptr @"Z#", !tbaa !2
  br label %b13

b13:
  %14 = load double, ptr @"X#", !tbaa !2
  %15 = fpround double %14 to double
  %16 = getelementptr i8, ptr @$arguments$7, i16 2
  store double %15, ptr %16, !tbaa !2
  %17 = getelementptr i8, ptr @$arguments$7, i16 2
  %18 = load double, ptr %17, !tbaa !2
  store i16 2, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSR8(double %18)
          to label %71 unwind label %landing

b14:
  %19 = load double, ptr @"X#", !tbaa !2
  %20 = load double, ptr @$float4, !tbaa !2
  %21 = fcmp oge double %19, %20
  br i1 %21, label %b15, label %b16, !prof !9

b15:
  store i16 3, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %75 unwind label %landing

b16:
  %22 = call double @llvm.exp.f64(double %19)
  %23 = fpround double %22 to double
  store double %23, ptr @"Z#", !tbaa !2
  br label %b17

b17:
  store i16 4, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string5)
          to label %73 unwind label %landing

b18:
  store i16 5, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string6)
          to label %74 unwind label %landing

b19:
  %24 = load i16, ptr @"K%", !tbaa !2
  %25 = getelementptr i8, ptr @$data, i16 2
  %26 = load i16, ptr %25, !tbaa !2
  %27 = add nsw i16 %24, %26
  store i16 %27, ptr @"K%", !tbaa !2
  br label %b7

b20:
  store i16 1, ptr @"K%", !tbaa !2
  %28 = getelementptr i8, ptr @$data, i16 4
  store i16 4, ptr %28, !tbaa !2
  %29 = getelementptr i8, ptr @$data, i16 6
  store i16 1, ptr %29, !tbaa !2
  br label %b21

b21:
  %30 = getelementptr i8, ptr @$data, i16 6
  %31 = load i16, ptr %30, !tbaa !2
  %32 = icmp sge i16 %31, 0
  br i1 %32, label %b22, label %b23

b22:
  %33 = load i16, ptr @"K%", !tbaa !2
  %34 = getelementptr i8, ptr @$data, i16 4
  %35 = load i16, ptr %34, !tbaa !2
  %36 = icmp sle i16 %33, %35
  br i1 %36, label %b24, label %b25, !prof !10

b23:
  %37 = load i16, ptr @"K%", !tbaa !2
  %38 = getelementptr i8, ptr @$data, i16 4
  %39 = load i16, ptr %38, !tbaa !2
  %40 = icmp sge i16 %37, %39
  br i1 %40, label %b24, label %b25, !prof !10

b24:
  %41 = addrspacecast ptr @"S!" to ptr addrspace(1)
  store i16 7, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDR4(ptr addrspace(1) %41)
          to label %77 unwind label %landing

b25:
  store i16 12, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$CEND()
          to label %76 unwind label %landing

b26:
  %42 = load float, ptr @"S!", !tbaa !2
  %43 = fpround float %42 to float
  %44 = getelementptr i8, ptr @$arguments$7, i16 10
  store float %43, ptr %44, !tbaa !2
  %45 = getelementptr i8, ptr @$arguments$7, i16 10
  %46 = load float, ptr %45, !tbaa !2
  store i16 8, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSR4(float %46)
          to label %78 unwind label %landing

b27:
  %47 = load float, ptr @"S!", !tbaa !2
  %48 = load float, ptr @$float7, !tbaa !2
  %49 = fcmp oge float %47, %48
  br i1 %49, label %b28, label %b29, !prof !9

b28:
  store i16 9, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %82 unwind label %landing

b29:
  %50 = call float @llvm.exp.f32(float %47)
  %51 = fpext float %50 to double
  %52 = fpround double %51 to double
  store double %52, ptr @"Z#", !tbaa !2
  br label %b30

b30:
  store i16 10, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string8)
          to label %80 unwind label %landing

b31:
  store i16 11, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string9)
          to label %81 unwind label %landing

b32:
  %53 = load i16, ptr @"K%", !tbaa !2
  %54 = getelementptr i8, ptr @$data, i16 6
  %55 = load i16, ptr %54, !tbaa !2
  %56 = add nsw i16 %53, %55
  store i16 %56, ptr @"K%", !tbaa !2
  br label %b21

b34:
  store i16 14, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 20)
          to label %83 unwind label %landing

b36:
  ret void

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %57 = extractvalue { ptr, i32 } %landed, 1
  %58 = trunc i32 %57 to i16
  %resumed = call addrspace(1) i16 @__main$handler(i16 %58, i16 0)
  switch i16 %resumed, label %61 [
    i16 0, label %again
    i16 1, label %next
  ]

again:
  %59 = load i16, ptr %site
  switch i16 %59, label %84 [
    i16 0, label %b5
    i16 1, label %b10
    i16 2, label %b13
    i16 3, label %b14
    i16 4, label %b17
    i16 5, label %b18
    i16 6, label %b11
    i16 7, label %b24
    i16 8, label %b26
    i16 9, label %b27
    i16 10, label %b30
    i16 11, label %b31
    i16 12, label %b25
    i16 13, label %b2
    i16 14, label %b34
  ]

next:
  %60 = load i16, ptr %site
  switch i16 %60, label %85 [
    i16 0, label %b6
    i16 1, label %b12
    i16 2, label %b14
    i16 3, label %b17
    i16 4, label %b18
    i16 5, label %b19
    i16 6, label %b20
    i16 7, label %b26
    i16 8, label %b27
    i16 9, label %b30
    i16 10, label %b31
    i16 11, label %b32
    i16 12, label %b2
    i16 13, label %b34
    i16 14, label %b36
  ]

61:
  unreachable

62:
  store i16 13, ptr %site
  %63 = invoke cc 1000 addrspace(1) i16 @llrm.qb.B$FERR()
          to label %64 unwind label %landing

64:
  store i16 13, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %63)
          to label %65 unwind label %landing

65:
  br label %b34

66:
  br label %b4

67:
  br label %b36

68:
  br label %b6

69:
  br label %b20

70:
  br label %b12

71:
  store i16 2, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEOS()
          to label %72 unwind label %landing

72:
  br label %b14

73:
  br label %b18

74:
  br label %b19

75:
  unreachable

76:
  unreachable

77:
  br label %b26

78:
  store i16 8, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEOS()
          to label %79 unwind label %landing

79:
  br label %b27

80:
  br label %b31

81:
  br label %b32

82:
  unreachable

83:
  unreachable

84:
  unreachable

85:
  unreachable
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1)

declare cc 1000 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1000 void @"llrm.qb.$QB$DATA:0"() addrspace(1)

declare cc 1000 void @"llrm.qb.$QB$DATA:1"() addrspace(1)

declare cc 1000 void @"llrm.qb.$QB$RSTB:0"(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$RDR8(ptr addrspace(1)) addrspace(1)

declare cc 1000 void @"llrm.qb.$QB$RSTB:1"(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$PSR8(double) addrspace(1)

declare cc 1000 void @llrm.qb.B$PEOS() addrspace(1)

declare double @llvm.exp.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$PESD(ptr) addrspace(1)

declare cc 1000 void @llrm.qb.B$RDR4(ptr addrspace(1)) addrspace(1)

declare cc 1000 void @llrm.qb.B$CEND() addrspace(1)

declare cc 1000 void @llrm.qb.B$PSR4(float) addrspace(1)

declare float @llvm.exp.f32(float) nocallback nofree nosync nounwind speculatable willreturn memory(none)

define internal i16 @__main$handler(i16 %0, i16 %1) addrspace(1) "llrm-fp-eval"="x87-extended" personality ptr addrspace(1) @llrm.qb.personality {
entry:
  store i16 %1, ptr @$QB$ERL
  %2 = load i16, ptr @$QB$ACTIVE
  switch i16 %2, label %3 [
    i16 1, label %b2
  ]

b2:
  call cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string10)
  call cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %0)
  br label %b34

b34:
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  ret i16 1

3:
  unreachable

4:
  unreachable
}

declare i32 @llrm.qb.personality(...) addrspace(1)

declare cc 1000 void @llrm.qb.onerror(i1) addrspace(1) nounwind frame_bound

declare cc 1000 void @llrm.qb.frame(ptr) addrspace(1) nounwind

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
