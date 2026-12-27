target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [4 x i8] zeroinitializer
@$qb$statementTable = internal constant [182 x i8] c"\01\00\00\00\01\00\00\00\01\00\00\00\00\00\01\00\00\00\04\00\00\00\02\00\00\00\00\00\01\00\00\00\05\00\00\00\03\00\00\00\00\00\01\00\00\00\09\00\00\00\0E\00\00\00\00\00\01\00\00\00\0B\00\00\00\12\00\00\00\00\00\01\00\00\00\0C\00\00\00\1B\00\00\00\00\00\01\00\00\00\1C\00\00\00[\00\00\00\00\00\01\00\00\00\1D\00\00\00]\00\00\00\00\00\01\00\00\00\1E\00\00\00_\00\00\00\00\00\01\00\00\00\0A\00\00\00c\00\00\00\00\00\01\00\00\00\02\00\00\00d\00\00\00\00\00\01\00\00\00 \00\00\00h\00\00\00\00\00\01\00\00\00\22\00\00\00j\00\00\00\00\00"
@"X#" = internal global [1 x double] zeroinitializer, align 1
@"Y#" = internal global [1 x double] zeroinitializer, align 1
@"Z#" = internal global [1 x double] zeroinitializer, align 1
@"K%" = internal global [1 x i16] zeroinitializer, align 1
@$arguments$7 = internal global [48 x i8] zeroinitializer
@$float4 = internal constant [8 x i8] zeroinitializer
@$float5 = internal constant [8 x i8] c"\00\00\00\00\E0\FF\DF@"
@$float6 = internal constant [8 x i8] c"\00\00\00\00\00\00\F0?"
@$string7 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\02\00", ptr getelementptr (i8, ptr @$string7, i16 4), [2 x i8] c"ok" }>
@$string8 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string8, i16 4), [2 x i8] c".\00" }>
@$string9 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string9, i16 4), [6 x i8] c"error\00" }>
@$qb$readData = internal constant [99 x i8] c" 2,100000, 10,22712, 10,500, 1D+200,2, 10,-400, 0,-1, -8,.3333333333333333, -2,3, 2,32767, 2,32768\00"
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
  br label %b4

b2:
  store i16 7, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string9)
          to label %99 unwind label %landing

b3:
  store i16 8, ptr %site
  invoke cc 1000 addrspace(1) void @"llrm.qb.$QB$DATA:0"()
          to label %103 unwind label %landing

b4:
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @"llrm.qb.$QB$RSTB:0"(i16 0)
          to label %104 unwind label %landing

b5:
  store i16 1, ptr @"K%", !tbaa !2
  store i16 10, ptr @$data, !tbaa !2
  %0 = getelementptr i8, ptr @$data, i16 2
  store i16 1, ptr %0, !tbaa !2
  br label %b6

b6:
  %1 = getelementptr i8, ptr @$data, i16 2
  %2 = load i16, ptr %1, !tbaa !2
  %3 = icmp sge i16 %2, 0
  br i1 %3, label %b7, label %b8

b7:
  %4 = load i16, ptr @"K%", !tbaa !2
  %5 = load i16, ptr @$data, !tbaa !2
  %6 = icmp sle i16 %4, %5
  br i1 %6, label %b9, label %b10, !prof !10

b8:
  %7 = load i16, ptr @"K%", !tbaa !2
  %8 = load i16, ptr @$data, !tbaa !2
  %9 = icmp sge i16 %7, %8
  br i1 %9, label %b9, label %b10, !prof !10

b9:
  %10 = addrspacecast ptr @"X#" to ptr addrspace(1)
  store i16 1, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDR8(ptr addrspace(1) %10)
          to label %106 unwind label %landing

b10:
  store i16 6, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$CEND()
          to label %105 unwind label %landing

b11:
  %11 = load double, ptr @"X#", !tbaa !2
  %12 = fpround double %11 to double
  store double %12, ptr @$arguments$7, !tbaa !2
  %13 = load double, ptr @$arguments$7, !tbaa !2
  store i16 2, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSR8(double %13)
          to label %109 unwind label %landing

b12:
  %14 = load double, ptr @"X#", !tbaa !2
  %15 = load double, ptr @"Y#", !tbaa !2
  %16 = fpround double %14 to double
  %17 = getelementptr i8, ptr @$arguments$7, i16 16
  store double %16, ptr %17, !tbaa !2
  %18 = fpround double %15 to double
  %19 = getelementptr i8, ptr @$arguments$7, i16 24
  store double %18, ptr %19, !tbaa !2
  %20 = getelementptr i8, ptr @$arguments$7, i16 16
  %21 = load double, ptr %20, !tbaa !2
  %22 = load double, ptr @$float4, !tbaa !2
  %23 = fcmp ogt double %21, %22
  br i1 %23, label %b13, label %b14

b13:
  %24 = getelementptr i8, ptr @$arguments$7, i16 16
  %25 = load double, ptr %24, !tbaa !2
  %26 = call double @llvm.log2.f64(double %25)
  %27 = getelementptr i8, ptr @$arguments$7, i16 24
  %28 = load double, ptr %27, !tbaa !2
  %29 = fmul double %26, %28
  %30 = load double, ptr @$float5, !tbaa !2
  %31 = fcmp oge double %29, %30
  br i1 %31, label %b22, label %b23, !prof !9

b14:
  %32 = getelementptr i8, ptr @$arguments$7, i16 16
  %33 = load double, ptr %32, !tbaa !2
  %34 = load double, ptr @$float4, !tbaa !2
  %35 = fcmp oeq double %33, %34
  br i1 %35, label %b15, label %b17

b15:
  %36 = getelementptr i8, ptr @$arguments$7, i16 24
  %37 = load double, ptr %36, !tbaa !2
  %38 = load double, ptr @$float4, !tbaa !2
  %39 = fcmp ogt double %37, %38
  br i1 %39, label %b24, label %b16

b16:
  %40 = getelementptr i8, ptr @$arguments$7, i16 24
  %41 = load double, ptr %40, !tbaa !2
  %42 = load double, ptr @$float4, !tbaa !2
  %43 = fcmp oeq double %41, %42
  br i1 %43, label %b25, label %b20, !prof !10

b17:
  %44 = getelementptr i8, ptr @$arguments$7, i16 24
  %45 = load double, ptr %44, !tbaa !2
  %46 = call i32 @llvm.lrint.i32.f64(double %45)
  %47 = getelementptr i8, ptr @$arguments$7, i16 40
  store i32 %46, ptr %47, !tbaa !2
  %48 = getelementptr i8, ptr @$arguments$7, i16 40
  %49 = load i32, ptr %48, !tbaa !2
  %50 = getelementptr i8, ptr @$arguments$7, i16 44
  store i32 %49, ptr %50, !tbaa !2
  %51 = getelementptr i8, ptr @$arguments$7, i16 44
  %52 = load i32, ptr %51, !tbaa !2
  %53 = sitofp i32 %52 to double
  %54 = getelementptr i8, ptr @$arguments$7, i16 24
  %55 = load double, ptr %54, !tbaa !2
  %56 = fcmp oeq double %53, %55
  br i1 %56, label %b18, label %b20, !prof !10

b18:
  %57 = getelementptr i8, ptr @$arguments$7, i16 16
  %58 = load double, ptr %57, !tbaa !2
  %59 = fneg double %58
  %60 = call double @llvm.log2.f64(double %59)
  %61 = getelementptr i8, ptr @$arguments$7, i16 24
  %62 = load double, ptr %61, !tbaa !2
  %63 = fmul double %60, %62
  %64 = load double, ptr @$float5, !tbaa !2
  %65 = fcmp oge double %63, %64
  br i1 %65, label %b26, label %b27, !prof !9

b19:
  %66 = getelementptr i8, ptr @$arguments$7, i16 32
  %67 = load double, ptr %66, !tbaa !2
  %68 = fneg double %67
  %69 = fpround double %68 to double
  %70 = getelementptr i8, ptr @$arguments$7, i16 32
  store double %69, ptr %70, !tbaa !2
  br label %b21

b20:
  store i16 3, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 5)
          to label %118 unwind label %landing

b21:
  %71 = getelementptr i8, ptr @$arguments$7, i16 32
  %72 = load double, ptr %71, !tbaa !2
  %73 = fpround double %72 to double
  store double %73, ptr @"Z#", !tbaa !2
  br label %b28

b22:
  store i16 3, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %121 unwind label %landing

b23:
  %74 = call double @llvm.exp2.f64(double %29)
  %75 = fpround double %74 to double
  %76 = getelementptr i8, ptr @$arguments$7, i16 32
  store double %75, ptr %76, !tbaa !2
  br label %b21

b24:
  %77 = load double, ptr @$float4, !tbaa !2
  %78 = fpround double %77 to double
  %79 = getelementptr i8, ptr @$arguments$7, i16 32
  store double %78, ptr %79, !tbaa !2
  br label %b21

b25:
  %80 = load double, ptr @$float6, !tbaa !2
  %81 = fpround double %80 to double
  %82 = getelementptr i8, ptr @$arguments$7, i16 32
  store double %81, ptr %82, !tbaa !2
  br label %b21

b26:
  store i16 3, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %117 unwind label %landing

b27:
  %83 = call double @llvm.exp2.f64(double %63)
  %84 = fpround double %83 to double
  %85 = getelementptr i8, ptr @$arguments$7, i16 32
  store double %84, ptr %85, !tbaa !2
  %86 = getelementptr i8, ptr @$arguments$7, i16 40
  %87 = load i32, ptr %86, !tbaa !2
  %88 = and i32 %87, 1
  %89 = icmp ne i32 %88, 0
  br i1 %89, label %b19, label %b21

b28:
  store i16 4, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string7)
          to label %119 unwind label %landing

b29:
  store i16 5, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string8)
          to label %120 unwind label %landing

b30:
  %90 = load i16, ptr @"K%", !tbaa !2
  %91 = getelementptr i8, ptr @$data, i16 2
  %92 = load i16, ptr %91, !tbaa !2
  %93 = add nsw i16 %90, %92
  store i16 %93, ptr @"K%", !tbaa !2
  br label %b6

b32:
  store i16 8, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 20)
          to label %122 unwind label %landing

b34:
  ret void

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %94 = extractvalue { ptr, i32 } %landed, 1
  %95 = trunc i32 %94 to i16
  %resumed = call addrspace(1) i16 @__main$handler(i16 %95, i16 0)
  switch i16 %resumed, label %98 [
    i16 0, label %again
    i16 1, label %next
  ]

again:
  %96 = load i16, ptr %site
  switch i16 %96, label %123 [
    i16 0, label %b4
    i16 1, label %b9
    i16 2, label %b11
    i16 3, label %b12
    i16 4, label %b28
    i16 5, label %b29
    i16 6, label %b10
    i16 7, label %b2
    i16 8, label %b32
  ]

next:
  %97 = load i16, ptr %site
  switch i16 %97, label %124 [
    i16 0, label %b5
    i16 1, label %b11
    i16 2, label %b12
    i16 3, label %b28
    i16 4, label %b29
    i16 5, label %b30
    i16 6, label %b2
    i16 7, label %b32
    i16 8, label %b34
  ]

98:
  unreachable

99:
  store i16 7, ptr %site
  %100 = invoke cc 1000 addrspace(1) i16 @llrm.qb.B$FERR()
          to label %101 unwind label %landing

101:
  store i16 7, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %100)
          to label %102 unwind label %landing

102:
  br label %b32

103:
  br label %b34

104:
  br label %b5

105:
  unreachable

106:
  %107 = addrspacecast ptr @"Y#" to ptr addrspace(1)
  store i16 1, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$RDR8(ptr addrspace(1) %107)
          to label %108 unwind label %landing

108:
  br label %b11

109:
  %110 = load double, ptr @"Y#", !tbaa !2
  %111 = fpround double %110 to double
  %112 = getelementptr i8, ptr @$arguments$7, i16 8
  store double %111, ptr %112, !tbaa !2
  %113 = getelementptr i8, ptr @$arguments$7, i16 8
  %114 = load double, ptr %113, !tbaa !2
  store i16 2, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSR8(double %114)
          to label %115 unwind label %landing

115:
  store i16 2, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEOS()
          to label %116 unwind label %landing

116:
  br label %b12

117:
  unreachable

118:
  unreachable

119:
  br label %b29

120:
  br label %b30

121:
  unreachable

122:
  unreachable

123:
  unreachable

124:
  unreachable
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1)

declare cc 1000 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1000 void @"llrm.qb.$QB$DATA:0"() addrspace(1)

declare cc 1000 void @"llrm.qb.$QB$RSTB:0"(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$RDR8(ptr addrspace(1)) addrspace(1)

declare cc 1000 void @llrm.qb.B$CEND() addrspace(1)

declare cc 1000 void @llrm.qb.B$PSR8(double) addrspace(1)

declare cc 1000 void @llrm.qb.B$PEOS() addrspace(1)

declare double @llvm.log2.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i32 @llvm.lrint.i32.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare double @llvm.exp2.f64(double) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$PESD(ptr) addrspace(1)

define internal i16 @__main$handler(i16 %0, i16 %1) addrspace(1) "llrm-fp-eval"="x87-extended" personality ptr addrspace(1) @llrm.qb.personality {
entry:
  store i16 %1, ptr @$QB$ERL
  %2 = load i16, ptr @$QB$ACTIVE
  switch i16 %2, label %3 [
    i16 1, label %b2
  ]

b2:
  call cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string9)
  call cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %0)
  br label %b32

b32:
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
