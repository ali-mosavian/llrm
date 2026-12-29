target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [8 x i8] zeroinitializer
@$qb$statementTable = internal constant [378 x i8] c"\01\00\00\00\01\00\00\00\01\00\00\00\00\00\01\00\00\00\05\00\00\00\02\00\00\00\00\00\01\00\00\00\06\00\00\00\03\00\00\00\00\00\01\00\00\00\0A\00\00\00\0E\00\00\00\00\00\01\00\00\00\0C\00\00\00\10\00\00\00\00\00\01\00\00\00\0D\00\00\00\15\00\00\00\00\00\01\00\00\00\10\00\00\00\1C\00\00\00\00\00\01\00\00\00\11\00\00\00\1F\00\00\00\00\00\01\00\00\00\12\00\00\00#\00\00\00\00\00\01\00\00\00\13\00\00\00%\00\00\00\00\00\01\00\00\00\14\00\00\00'\00\00\00\00\00\01\00\00\00\0B\00\00\00+\00\00\00\00\00\01\00\00\00\15\00\00\00,\00\00\00\00\00\01\00\00\00\19\00\00\007\00\00\00\00\00\01\00\00\00\1B\00\00\009\00\00\00\00\00\01\00\00\00\1C\00\00\00>\00\00\00\00\00\01\00\00\00\1F\00\00\00F\00\00\00\00\00\01\00\00\00 \00\00\00I\00\00\00\00\00\01\00\00\00#\00\00\00Q\00\00\00\00\00\01\00\00\00$\00\00\00T\00\00\00\00\00\01\00\00\00'\00\00\00^\00\00\00\00\00\01\00\00\00(\00\00\00`\00\00\00\00\00\01\00\00\00)\00\00\00b\00\00\00\00\00\01\00\00\00\1A\00\00\00f\00\00\00\00\00\01\00\00\00\02\00\00\00g\00\00\00\00\00\01\00\00\00+\00\00\00k\00\00\00\00\00\01\00\00\00-\00\00\00n\00\00\00\00\00"
@"X#" = internal global [1 x double] zeroinitializer, align 1
@"Z#" = internal global [1 x double] zeroinitializer, align 1
@"K%" = internal global [1 x i16] zeroinitializer, align 1
@$arguments$6 = internal global [16 x i8] zeroinitializer
@$float4 = internal constant [8 x i8] zeroinitializer
@$string5 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string5, i16 4), [6 x i8] c"log ok" }>
@$string6 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string6, i16 4), [6 x i8] c"sqr ok" }>
@$string7 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string7, i16 4), [2 x i8] c".\00" }>
@$float8 = internal constant [8 x i8] c"\00\00\00\00\00\00\E0A"
@$string9 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string9, i16 4), [6 x i8] c"sin ok" }>
@$string10 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string10, i16 4), [6 x i8] c"cos ok" }>
@$string11 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\06\00", ptr getelementptr (i8, ptr @$string11, i16 4), [6 x i8] c"tan ok" }>
@$string12 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string12, i16 4), [2 x i8] c".\00" }>
@$string13 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string13, i16 4), [6 x i8] c"error\00" }>
@$qb$readData = internal constant [101 x i8] c" 0,-1,-1D-300,1D-300,1,1D+300\00 100,2147483648,2147483648.5,2147483649,-2147483648,-2147483649,1D+300\00"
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
  store i16 18, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string13)
          to label %74 unwind label %landing

b3:
  store i16 19, ptr %site
  invoke cc 1000 addrspace(1) void @"llrm.qb.$QB$DATA:0"()
          to label %78 unwind label %landing

b4:
  store i16 19, ptr %site
  invoke cc 1000 addrspace(1) void @"llrm.qb.$QB$DATA:1"()
          to label %79 unwind label %landing

b5:
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @"llrm.qb.$QB$RSTB:0"(i16 0)
          to label %80 unwind label %landing

b6:
  store i16 1, ptr @"K%", !tbaa !2
  store i16 6, ptr @$data, !tbaa !2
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
          to label %82 unwind label %landing

b11:
  store i16 7, ptr %site
  invoke cc 1000 addrspace(1) void @"llrm.qb.$QB$RSTB:1"(i16 0)
          to label %81 unwind label %landing

b12:
  %11 = load double, ptr @"X#", !tbaa !2
  %12 = fpround double %11 to double
  store double %12, ptr @$arguments$6, !tbaa !2
  %13 = load double, ptr @$arguments$6, !tbaa !2
  store i16 2, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSR8(double %13)
          to label %83 unwind label %landing

b13:
  %14 = load double, ptr @"X#", !tbaa !2
  %15 = load double, ptr @$float4, !tbaa !2
  %16 = fcmp ole double %14, %15
  br i1 %16, label %b14, label %b15, !prof !9

b14:
  store i16 3, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5)
          to label %89 unwind label %landing

b15:
  %17 = call double @llvm.log.f64(double %14)
  %18 = fpround double %17 to double
  store double %18, ptr @"Z#", !tbaa !2
  br label %b16

b16:
  store i16 4, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string5)
          to label %85 unwind label %landing

b17:
  %19 = load double, ptr @"X#", !tbaa !2
  %20 = call double @llvm.sqrt.f64(double %19)
  %21 = fpround double %20 to double
  store double %21, ptr @"Z#", !tbaa !2
  br label %b18

b18:
  store i16 5, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string6)
          to label %87 unwind label %landing

b19:
  store i16 6, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string7)
          to label %88 unwind label %landing

b20:
  %22 = load i16, ptr @"K%", !tbaa !2
  %23 = getelementptr i8, ptr @$data, i16 2
  %24 = load i16, ptr %23, !tbaa !2
  %25 = add nsw i16 %22, %24
  store i16 %25, ptr @"K%", !tbaa !2
  br label %b7

b21:
  store i16 1, ptr @"K%", !tbaa !2
  %26 = getelementptr i8, ptr @$data, i16 4
  store i16 7, ptr %26, !tbaa !2
  %27 = getelementptr i8, ptr @$data, i16 6
  store i16 1, ptr %27, !tbaa !2
  br label %b22

b22:
  %28 = getelementptr i8, ptr @$data, i16 6
  %29 = load i16, ptr %28, !tbaa !2
  %30 = icmp sge i16 %29, 0
  br i1 %30, label %b23, label %b24

b23:
  %31 = load i16, ptr @"K%", !tbaa !2
  %32 = getelementptr i8, ptr @$data, i16 4
  %33 = load i16, ptr %32, !tbaa !2
  %34 = icmp sle i16 %31, %33
  br i1 %34, label %b25, label %b26, !prof !10

b24:
  %35 = load i16, ptr @"K%", !tbaa !2
  %36 = getelementptr i8, ptr @$data, i16 4
  %37 = load i16, ptr %36, !tbaa !2
  %38 = icmp sge i16 %35, %37
  br i1 %38, label %b25, label %b26, !prof !10

b25:
  %39 = addrspacecast ptr @"X#" to ptr addrspace(1)
  store i16 8, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDR8(ptr addrspace(1) %39)
          to label %91 unwind label %landing

b26:
  store i16 17, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$CEND()
          to label %90 unwind label %landing

b27:
  %40 = load double, ptr @"X#", !tbaa !2
  %41 = fpround double %40 to double
  %42 = getelementptr i8, ptr @$arguments$6, i16 8
  store double %41, ptr %42, !tbaa !2
  %43 = getelementptr i8, ptr @$arguments$6, i16 8
  %44 = load double, ptr %43, !tbaa !2
  store i16 9, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSR8(double %44)
          to label %92 unwind label %landing

b28:
  %45 = load double, ptr @"X#", !tbaa !2
  %46 = call double @llvm.fabs.f64(double %45)
  %47 = load double, ptr @$float8, !tbaa !2
  %48 = fcmp ogt double %46, %47
  br i1 %48, label %b29, label %b30, !prof !9

b29:
  store i16 10, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5)
          to label %102 unwind label %landing

b30:
  %49 = call double @llvm.sin.f64(double %45)
  %50 = fpround double %49 to double
  store double %50, ptr @"Z#", !tbaa !2
  br label %b31

b31:
  store i16 11, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string9)
          to label %94 unwind label %landing

b32:
  %51 = load double, ptr @"X#", !tbaa !2
  %52 = call double @llvm.fabs.f64(double %51)
  %53 = load double, ptr @$float8, !tbaa !2
  %54 = fcmp ogt double %52, %53
  br i1 %54, label %b33, label %b34, !prof !9

b33:
  store i16 12, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5)
          to label %101 unwind label %landing

b34:
  %55 = call double @llvm.cos.f64(double %51)
  %56 = fpround double %55 to double
  store double %56, ptr @"Z#", !tbaa !2
  br label %b35

b35:
  store i16 13, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string10)
          to label %96 unwind label %landing

b36:
  %57 = load double, ptr @"X#", !tbaa !2
  %58 = call double @llvm.fabs.f64(double %57)
  %59 = load double, ptr @$float8, !tbaa !2
  %60 = fcmp ogt double %58, %59
  br i1 %60, label %b37, label %b38, !prof !9

b37:
  store i16 14, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5)
          to label %100 unwind label %landing

b38:
  %61 = call double @llvm.sin.f64(double %57)
  %62 = call double @llvm.cos.f64(double %57)
  %63 = fdiv double %61, %62
  %64 = fpround double %63 to double
  store double %64, ptr @"Z#", !tbaa !2
  br label %b39

b39:
  store i16 15, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string11)
          to label %98 unwind label %landing

b40:
  store i16 16, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string12)
          to label %99 unwind label %landing

b41:
  %65 = load i16, ptr @"K%", !tbaa !2
  %66 = getelementptr i8, ptr @$data, i16 6
  %67 = load i16, ptr %66, !tbaa !2
  %68 = add nsw i16 %65, %67
  store i16 %68, ptr @"K%", !tbaa !2
  br label %b22

b43:
  store i16 19, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 20)
          to label %103 unwind label %landing

b45:
  ret void

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %69 = extractvalue { ptr, i32 } %landed, 1
  %70 = trunc i32 %69 to i16
  %resumed = call addrspace(1) i16 @__main$handler(i16 %70, i16 0)
  switch i16 %resumed, label %73 [
    i16 0, label %again
    i16 1, label %next
  ]

again:
  %71 = load i16, ptr %site
  switch i16 %71, label %104 [
    i16 0, label %b5
    i16 1, label %b10
    i16 2, label %b12
    i16 3, label %b13
    i16 4, label %b16
    i16 5, label %b18
    i16 6, label %b19
    i16 7, label %b11
    i16 8, label %b25
    i16 9, label %b27
    i16 10, label %b28
    i16 11, label %b31
    i16 12, label %b32
    i16 13, label %b35
    i16 14, label %b36
    i16 15, label %b39
    i16 16, label %b40
    i16 17, label %b26
    i16 18, label %b2
    i16 19, label %b43
  ]

next:
  %72 = load i16, ptr %site
  switch i16 %72, label %105 [
    i16 0, label %b6
    i16 1, label %b12
    i16 2, label %b13
    i16 3, label %b16
    i16 4, label %b17
    i16 5, label %b19
    i16 6, label %b20
    i16 7, label %b21
    i16 8, label %b27
    i16 9, label %b28
    i16 10, label %b31
    i16 11, label %b32
    i16 12, label %b35
    i16 13, label %b36
    i16 14, label %b39
    i16 15, label %b40
    i16 16, label %b41
    i16 17, label %b2
    i16 18, label %b43
    i16 19, label %b45
  ]

73:
  unreachable

74:
  store i16 18, ptr %site
  %75 = invoke cc 1000 addrspace(1) i16 @llrm.qb.B$FERR()
          to label %76 unwind label %landing

76:
  store i16 18, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %75)
          to label %77 unwind label %landing

77:
  br label %b43

78:
  br label %b4

79:
  br label %b45

80:
  br label %b6

81:
  br label %b21

82:
  br label %b12

83:
  store i16 2, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEOS()
          to label %84 unwind label %landing

84:
  br label %b13

85:
  store i16 4, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEOS()
          to label %86 unwind label %landing

86:
  br label %b17

87:
  br label %b19

88:
  br label %b20

89:
  unreachable

90:
  unreachable

91:
  br label %b27

92:
  store i16 9, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEOS()
          to label %93 unwind label %landing

93:
  br label %b28

94:
  store i16 11, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEOS()
          to label %95 unwind label %landing

95:
  br label %b32

96:
  store i16 13, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEOS()
          to label %97 unwind label %landing

97:
  br label %b36

98:
  br label %b40

99:
  br label %b41

100:
  unreachable

101:
  unreachable

102:
  unreachable

103:
  unreachable

104:
  unreachable

105:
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

declare double @llvm.log.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare double @llvm.sqrt.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$PESD(ptr) addrspace(1)

declare cc 1000 void @llrm.qb.B$CEND() addrspace(1)

declare double @llvm.fabs.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare double @llvm.sin.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare double @llvm.cos.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

define internal i16 @__main$handler(i16 %0, i16 %1) addrspace(1) "llrm-fp-eval"="x87-extended" personality ptr addrspace(1) @llrm.qb.personality {
entry:
  store i16 %1, ptr @$QB$ERL
  %2 = load i16, ptr @$QB$ACTIVE
  switch i16 %2, label %3 [
    i16 1, label %b2
  ]

b2:
  call cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string13)
  call cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %0)
  br label %b43

b43:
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
