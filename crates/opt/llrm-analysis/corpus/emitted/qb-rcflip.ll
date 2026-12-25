target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [0 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"DT100%" = internal global [361 x i16] zeroinitializer, align 2
@"DT100%$descriptor" = internal constant <{ ptr addrspace(1), [6 x i8], ptr, [6 x i8] }> <{ ptr addrspace(1) addrspacecast (ptr @"DT100%" to ptr addrspace(1)), [6 x i8] c"\00\00\00\00\01@", ptr getelementptr (i8, ptr @"DT100%", i16 360), [6 x i8] c"\02\00i\01L\FF" }>
@$string4 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string4, i16 4), [4 x i8] c"SUM=" }>
@$string5 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string5, i16 4), [4 x i8] c"DONE" }>

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  call cc 1000 addrspace(1) void @RAMP()
  call cc 1000 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

define cc 1000 void @RAMP() addrspace(1) "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca i16
  %2 = alloca i32
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i16
  store i16 -1, ptr %8, !tbaa !2
  store i16 -1, ptr %7, !tbaa !2
  store i16 -156, ptr %6, !tbaa !2
  store i16 -1, ptr %5, !tbaa !2
  br label %b2

b2:
  %9 = load i16, ptr %5, !tbaa !2
  %10 = icmp sge i16 %9, 0
  br i1 %10, label %b3, label %b4

b3:
  %11 = load i16, ptr %7, !tbaa !2
  %12 = load i16, ptr %6, !tbaa !2
  %13 = icmp sle i16 %11, %12
  br i1 %13, label %b5, label %b6

b4:
  %14 = load i16, ptr %7, !tbaa !2
  %15 = load i16, ptr %6, !tbaa !2
  %16 = icmp sge i16 %14, %15
  br i1 %16, label %b5, label %b6

b5:
  %17 = load i16, ptr %7, !tbaa !2
  %18 = load i16, ptr %7, !tbaa !2
  %19 = load i16, ptr %7, !tbaa !2
  %20 = sub i16 %19, 63
  %21 = sdiv i16 %20, 64
  %22 = mul i16 %21, 64
  %23 = sub i16 %18, %22
  %24 = sub i16 63, %23
  %25 = sub i16 %17, -180
  %26 = getelementptr inbounds i16, ptr @"DT100%", i16 %25
  store i16 %24, ptr %26, !tbaa !4
  %27 = load i16, ptr %8, !tbaa !2
  %28 = icmp eq i16 %27, 1
  br i1 %28, label %b7, label %b8

b6:
  store i16 1, ptr %8, !tbaa !2
  store i16 0, ptr %7, !tbaa !2
  store i16 156, ptr %4, !tbaa !2
  store i16 1, ptr %3, !tbaa !2
  br label %b16

b7:
  %29 = load i16, ptr %7, !tbaa !2
  %30 = load i16, ptr %7, !tbaa !2
  %31 = sub i16 %30, -180
  %32 = getelementptr inbounds i16, ptr @"DT100%", i16 %31
  %33 = load i16, ptr %32, !tbaa !4
  %34 = sub i16 63, %33
  %35 = sub i16 %29, -180
  %36 = getelementptr inbounds i16, ptr @"DT100%", i16 %35
  store i16 %34, ptr %36, !tbaa !4
  br label %b9

b8:
  br label %b9

b9:
  %37 = load i16, ptr %7, !tbaa !2
  %38 = sub i16 %37, -180
  %39 = getelementptr inbounds i16, ptr @"DT100%", i16 %38
  %40 = load i16, ptr %39, !tbaa !4
  %41 = icmp eq i16 %40, 0
  %42 = sext i1 %41 to i16
  %43 = load i16, ptr %8, !tbaa !2
  %44 = icmp eq i16 %43, 1
  %45 = sext i1 %44 to i16
  %46 = and i16 %42, %45
  %47 = icmp ne i16 %46, 0
  br i1 %47, label %b10, label %b11

b10:
  store i16 -1, ptr %8, !tbaa !2
  br label %b12

b11:
  br label %b12

b12:
  %48 = load i16, ptr %7, !tbaa !2
  %49 = sub i16 %48, -180
  %50 = getelementptr inbounds i16, ptr @"DT100%", i16 %49
  %51 = load i16, ptr %50, !tbaa !4
  %52 = icmp eq i16 %51, 63
  %53 = sext i1 %52 to i16
  %54 = load i16, ptr %8, !tbaa !2
  %55 = icmp eq i16 %54, -1
  %56 = sext i1 %55 to i16
  %57 = and i16 %53, %56
  %58 = icmp ne i16 %57, 0
  br i1 %58, label %b13, label %b14

b13:
  store i16 1, ptr %8, !tbaa !2
  br label %b15

b14:
  br label %b15

b15:
  %59 = load i16, ptr %7, !tbaa !2
  %60 = load i16, ptr %5, !tbaa !2
  %61 = add nsw i16 %59, %60
  store i16 %61, ptr %7, !tbaa !2
  br label %b2

b16:
  %62 = load i16, ptr %3, !tbaa !2
  %63 = icmp sge i16 %62, 0
  br i1 %63, label %b17, label %b18

b17:
  %64 = load i16, ptr %7, !tbaa !2
  %65 = load i16, ptr %4, !tbaa !2
  %66 = icmp sle i16 %64, %65
  br i1 %66, label %b19, label %b20

b18:
  %67 = load i16, ptr %7, !tbaa !2
  %68 = load i16, ptr %4, !tbaa !2
  %69 = icmp sge i16 %67, %68
  br i1 %69, label %b19, label %b20

b19:
  %70 = load i16, ptr %7, !tbaa !2
  %71 = load i16, ptr %7, !tbaa !2
  %72 = load i16, ptr %7, !tbaa !2
  %73 = sdiv i16 %72, 64
  %74 = mul i16 %73, 64
  %75 = sub i16 %71, %74
  %76 = sub i16 %70, -180
  %77 = getelementptr inbounds i16, ptr @"DT100%", i16 %76
  store i16 %75, ptr %77, !tbaa !4
  %78 = load i16, ptr %8, !tbaa !2
  %79 = icmp eq i16 %78, -1
  br i1 %79, label %b21, label %b22

b20:
  store i32 0, ptr %2, !tbaa !2
  store i16 -156, ptr %7, !tbaa !2
  store i16 156, ptr %1, !tbaa !2
  store i16 1, ptr %0, !tbaa !2
  br label %b30

b21:
  %80 = load i16, ptr %7, !tbaa !2
  %81 = load i16, ptr %7, !tbaa !2
  %82 = sub i16 %81, -180
  %83 = getelementptr inbounds i16, ptr @"DT100%", i16 %82
  %84 = load i16, ptr %83, !tbaa !4
  %85 = sub i16 63, %84
  %86 = sub i16 %80, -180
  %87 = getelementptr inbounds i16, ptr @"DT100%", i16 %86
  store i16 %85, ptr %87, !tbaa !4
  br label %b23

b22:
  br label %b23

b23:
  %88 = load i16, ptr %7, !tbaa !2
  %89 = sub i16 %88, -180
  %90 = getelementptr inbounds i16, ptr @"DT100%", i16 %89
  %91 = load i16, ptr %90, !tbaa !4
  %92 = icmp eq i16 %91, 63
  %93 = sext i1 %92 to i16
  %94 = load i16, ptr %8, !tbaa !2
  %95 = icmp eq i16 %94, 1
  %96 = sext i1 %95 to i16
  %97 = and i16 %93, %96
  %98 = icmp ne i16 %97, 0
  br i1 %98, label %b24, label %b25

b24:
  store i16 -1, ptr %8, !tbaa !2
  br label %b26

b25:
  br label %b26

b26:
  %99 = load i16, ptr %7, !tbaa !2
  %100 = sub i16 %99, -180
  %101 = getelementptr inbounds i16, ptr @"DT100%", i16 %100
  %102 = load i16, ptr %101, !tbaa !4
  %103 = icmp eq i16 %102, 0
  %104 = sext i1 %103 to i16
  %105 = load i16, ptr %8, !tbaa !2
  %106 = icmp eq i16 %105, -1
  %107 = sext i1 %106 to i16
  %108 = and i16 %104, %107
  %109 = icmp ne i16 %108, 0
  br i1 %109, label %b27, label %b28

b27:
  store i16 1, ptr %8, !tbaa !2
  br label %b29

b28:
  br label %b29

b29:
  %110 = load i16, ptr %7, !tbaa !2
  %111 = load i16, ptr %3, !tbaa !2
  %112 = add nsw i16 %110, %111
  store i16 %112, ptr %7, !tbaa !2
  br label %b16

b30:
  %113 = load i16, ptr %0, !tbaa !2
  %114 = icmp sge i16 %113, 0
  br i1 %114, label %b31, label %b32

b31:
  %115 = load i16, ptr %7, !tbaa !2
  %116 = load i16, ptr %1, !tbaa !2
  %117 = icmp sle i16 %115, %116
  br i1 %117, label %b33, label %b34

b32:
  %118 = load i16, ptr %7, !tbaa !2
  %119 = load i16, ptr %1, !tbaa !2
  %120 = icmp sge i16 %118, %119
  br i1 %120, label %b33, label %b34

b33:
  %121 = load i32, ptr %2, !tbaa !2
  %122 = load i16, ptr %7, !tbaa !2
  %123 = sub i16 %122, -180
  %124 = getelementptr inbounds i16, ptr @"DT100%", i16 %123
  %125 = load i16, ptr %124, !tbaa !4
  %126 = load i16, ptr %7, !tbaa !2
  %127 = add i16 %126, 200
  %128 = mul i16 %125, %127
  %129 = sext i16 %128 to i32
  %130 = add i32 %121, %129
  store i32 %130, ptr %2, !tbaa !2
  %131 = load i16, ptr %7, !tbaa !2
  %132 = load i16, ptr %0, !tbaa !2
  %133 = add nsw i16 %131, %132
  store i16 %133, ptr %7, !tbaa !2
  br label %b30

b34:
  call cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string4)
  %134 = load i32, ptr %2, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PEI4(i32 %134)
  call cc 1000 addrspace(1) void @llrm.qb.B$PESD(ptr @$string5)
  ret void
}

declare cc 1000 void @llrm.qb.B$CEND() addrspace(1)

declare cc 1000 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 void @llrm.qb.B$PEI4(i32) addrspace(1)

declare cc 1000 void @llrm.qb.B$PESD(ptr) addrspace(1)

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
