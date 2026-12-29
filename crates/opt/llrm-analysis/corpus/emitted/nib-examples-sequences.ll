target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [12 x i8] c"\08\00\05\00\05\00empty\00"
@$str2 = internal constant [11 x i8] c"\08\00\04\00\04\00one \00"
@$str3 = internal constant [9 x i8] c"\08\00\02\00\02\00..\00"
@$str4 = internal constant [15 x i8] c"\08\00\08\00\08\00 around \00"
@$str5 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str6 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"
@$str7 = internal constant [16 x i8] c"\08\00\09\00\09\00first at \00"
@$str8 = internal constant [8 x i8] c"\08\00\01\00\01\00,\00"
@$str9 = internal constant [16 x i8] c"\08\00\09\00\09\00no points\00"
@$str10 = internal constant [24 x i8] c"\08\00\11\00\11\00starts 1, 2 then \00"
@$str11 = internal constant [12 x i8] c"\08\00\05\00\05\00other\00"

define internal cc 1005 i16 @describe(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca [8 x i8]
  %4 = alloca [8 x i8]
  store i16 %0, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %1, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %2, ptr %6, !tbaa !2
  %7 = addrspacecast ptr %4 to ptr addrspace(1)
  %8 = getelementptr i8, ptr addrspace(1) %7, i16 4
  %9 = load ptr addrspace(1), ptr addrspace(1) %8, !tbaa !2
  %10 = load i16, ptr addrspace(1) %7, !tbaa !2
  %11 = icmp eq i16 %10, 0
  br i1 %11, label %b4, label %b3

b2:
  ret i16 0

b3:
  %12 = icmp eq i16 %10, 1
  br i1 %12, label %b6, label %b5

b4:
  %13 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %13)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b5:
  %14 = getelementptr inbounds i8, ptr addrspace(1) %9, i16 0
  %15 = load i16, ptr addrspace(1) %14
  %16 = sub i16 %10, 1
  %17 = mul i16 %16, 2
  %18 = getelementptr inbounds i8, ptr addrspace(1) %9, i16 %17
  %19 = load i16, ptr addrspace(1) %18
  %20 = getelementptr inbounds i8, ptr addrspace(1) %9, i16 2
  %21 = sub i16 %10, 2
  store i16 %21, ptr %3, !tbaa !2
  %22 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %21, ptr %22, !tbaa !2
  %23 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %20, ptr %23, !tbaa !2
  %24 = addrspacecast ptr %3 to ptr addrspace(1)
  %25 = load i16, ptr addrspace(1) %14
  call cc 1005 addrspace(1) void @N$PI2(i16 %25)
  %26 = getelementptr i8, ptr @$str3, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %26)
  %27 = load i16, ptr addrspace(1) %18
  call cc 1005 addrspace(1) void @N$PI2(i16 %27)
  %28 = getelementptr i8, ptr @$str4, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %28)
  %29 = load i16, ptr addrspace(1) %24
  call cc 1005 addrspace(1) void @N$PU2(i16 %29)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b6:
  %30 = getelementptr inbounds i8, ptr addrspace(1) %9, i16 0
  %31 = load i16, ptr addrspace(1) %30
  %32 = getelementptr inbounds i8, ptr addrspace(1) %9, i16 0
  %33 = load i16, ptr addrspace(1) %32
  %34 = getelementptr i8, ptr @$str2, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %34)
  %35 = load i16, ptr addrspace(1) %32
  call cc 1005 addrspace(1) void @N$PI2(i16 %35)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2
}

define internal cc 1005 i16 @head(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca [8 x i8]
  %4 = alloca [8 x i8]
  store i16 %0, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %1, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %2, ptr %6, !tbaa !2
  %7 = addrspacecast ptr %4 to ptr addrspace(1)
  %8 = getelementptr i8, ptr addrspace(1) %7, i16 4
  %9 = load ptr addrspace(1), ptr addrspace(1) %8, !tbaa !2
  %10 = load i16, ptr addrspace(1) %7, !tbaa !2
  %11 = icmp sge i16 %10, 1
  br i1 %11, label %b4, label %b2

b2:
  ret i16 -1

b3:
  %12 = getelementptr inbounds i8, ptr addrspace(1) %9, i16 0
  %13 = load i16, ptr addrspace(1) %12
  %14 = getelementptr inbounds i8, ptr addrspace(1) %9, i16 2
  %15 = sub i16 %10, 1
  store i16 %15, ptr %3, !tbaa !2
  %16 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %15, ptr %16, !tbaa !2
  %17 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %14, ptr %17, !tbaa !2
  %18 = addrspacecast ptr %3 to ptr addrspace(1)
  %19 = load i16, ptr addrspace(1) %12
  %20 = load i16, ptr addrspace(1) %18
  %21 = add i16 %19, %20
  ret i16 %21

b4:
  %22 = getelementptr inbounds i8, ptr addrspace(1) %9, i16 0
  %23 = load i16, ptr addrspace(1) %22
  br label %b3
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i8
  %1 = alloca i8
  %2 = alloca [8 x i8]
  %3 = alloca [8 x i8]
  %4 = alloca [8 x i8]
  %5 = alloca ptr
  %6 = alloca i16
  %7 = alloca [8 x i8]
  %8 = alloca i16
  %9 = alloca [8 x i8]
  %10 = alloca [8 x i8]
  %11 = alloca [8 x i8]
  %12 = alloca [8 x i8]
  %13 = alloca ptr
  %14 = alloca i16
  %15 = alloca i16
  %16 = alloca [2 x i8]
  %17 = alloca ptr
  %18 = getelementptr i8, ptr @$str5, i16 6
  store ptr %18, ptr %17, !tbaa !2
  store i16 1, ptr %14, !tbaa !2
  store i16 1, ptr %15, !tbaa !2
  %19 = getelementptr inbounds i16, ptr %16, i16 0
  store i16 7, ptr %19, !tbaa !2
  %20 = getelementptr i8, ptr @$str5, i16 6
  %21 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %20, i16 4, i16 2)
  %22 = getelementptr inbounds i8, ptr %21, i16 0
  store i16 1, ptr %22
  %23 = getelementptr inbounds i8, ptr %21, i16 2
  store i16 2, ptr %23
  %24 = getelementptr inbounds i8, ptr %21, i16 4
  store i16 3, ptr %24
  %25 = getelementptr inbounds i8, ptr %21, i16 6
  store i16 4, ptr %25
  store ptr %21, ptr %13, !tbaa !2
  %26 = load ptr, ptr %17, !tbaa !2
  %27 = getelementptr i8, ptr %26, i16 -4
  %28 = load i16, ptr %27
  %29 = addrspacecast ptr %26 to ptr addrspace(1)
  store i16 %28, ptr %12, !tbaa !2
  %30 = getelementptr inbounds i8, ptr %12, i16 2
  store i16 %28, ptr %30, !tbaa !2
  %31 = getelementptr inbounds i8, ptr %12, i16 4
  store ptr addrspace(1) %29, ptr %31, !tbaa !2
  %32 = addrspacecast ptr %12 to ptr addrspace(1)
  %33 = load i16, ptr addrspace(1) %32, !tbaa !2
  %34 = getelementptr i8, ptr addrspace(1) %32, i16 2
  %35 = load i16, ptr addrspace(1) %34, !tbaa !2
  %36 = getelementptr i8, ptr addrspace(1) %32, i16 4
  %37 = load ptr addrspace(1), ptr addrspace(1) %36, !tbaa !2
  %38 = call cc 1005 addrspace(1) i16 @describe(i16 %33, i16 %35, ptr addrspace(1) %37)
  %39 = addrspacecast ptr %16 to ptr addrspace(1)
  store i16 1, ptr %11, !tbaa !2
  %40 = getelementptr inbounds i8, ptr %11, i16 2
  store i16 1, ptr %40, !tbaa !2
  %41 = getelementptr inbounds i8, ptr %11, i16 4
  store ptr addrspace(1) %39, ptr %41, !tbaa !2
  %42 = addrspacecast ptr %11 to ptr addrspace(1)
  %43 = load i16, ptr addrspace(1) %42, !tbaa !2
  %44 = getelementptr i8, ptr addrspace(1) %42, i16 2
  %45 = load i16, ptr addrspace(1) %44, !tbaa !2
  %46 = getelementptr i8, ptr addrspace(1) %42, i16 4
  %47 = load ptr addrspace(1), ptr addrspace(1) %46, !tbaa !2
  %48 = call cc 1005 addrspace(1) i16 @describe(i16 %43, i16 %45, ptr addrspace(1) %47)
  %49 = load ptr, ptr %13, !tbaa !2
  %50 = getelementptr i8, ptr %49, i16 -4
  %51 = load i16, ptr %50
  %52 = addrspacecast ptr %49 to ptr addrspace(1)
  store i16 %51, ptr %10, !tbaa !2
  %53 = getelementptr inbounds i8, ptr %10, i16 2
  store i16 %51, ptr %53, !tbaa !2
  %54 = getelementptr inbounds i8, ptr %10, i16 4
  store ptr addrspace(1) %52, ptr %54, !tbaa !2
  %55 = addrspacecast ptr %10 to ptr addrspace(1)
  %56 = load i16, ptr addrspace(1) %55, !tbaa !2
  %57 = getelementptr i8, ptr addrspace(1) %55, i16 2
  %58 = load i16, ptr addrspace(1) %57, !tbaa !2
  %59 = getelementptr i8, ptr addrspace(1) %55, i16 4
  %60 = load ptr addrspace(1), ptr addrspace(1) %59, !tbaa !2
  %61 = call cc 1005 addrspace(1) i16 @describe(i16 %56, i16 %58, ptr addrspace(1) %60)
  %62 = load ptr, ptr %13, !tbaa !2
  %63 = getelementptr i8, ptr %62, i16 -4
  %64 = load i16, ptr %63
  %65 = addrspacecast ptr %62 to ptr addrspace(1)
  store i16 %64, ptr %9, !tbaa !2
  %66 = getelementptr inbounds i8, ptr %9, i16 2
  store i16 %64, ptr %66, !tbaa !2
  %67 = getelementptr inbounds i8, ptr %9, i16 4
  store ptr addrspace(1) %65, ptr %67, !tbaa !2
  %68 = addrspacecast ptr %9 to ptr addrspace(1)
  %69 = load i16, ptr addrspace(1) %68, !tbaa !2
  %70 = getelementptr i8, ptr addrspace(1) %68, i16 2
  %71 = load i16, ptr addrspace(1) %70, !tbaa !2
  %72 = getelementptr i8, ptr addrspace(1) %68, i16 4
  %73 = load ptr addrspace(1), ptr addrspace(1) %72, !tbaa !2
  %74 = call cc 1005 addrspace(1) i16 @head(i16 %69, i16 %71, ptr addrspace(1) %73)
  store i16 %74, ptr %8, !tbaa !2
  %75 = load ptr, ptr %17, !tbaa !2
  %76 = getelementptr i8, ptr %75, i16 -4
  %77 = load i16, ptr %76
  %78 = addrspacecast ptr %75 to ptr addrspace(1)
  store i16 %77, ptr %7, !tbaa !2
  %79 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %77, ptr %79, !tbaa !2
  %80 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %78, ptr %80, !tbaa !2
  %81 = addrspacecast ptr %7 to ptr addrspace(1)
  %82 = load i16, ptr addrspace(1) %81, !tbaa !2
  %83 = getelementptr i8, ptr addrspace(1) %81, i16 2
  %84 = load i16, ptr addrspace(1) %83, !tbaa !2
  %85 = getelementptr i8, ptr addrspace(1) %81, i16 4
  %86 = load ptr addrspace(1), ptr addrspace(1) %85, !tbaa !2
  %87 = call cc 1005 addrspace(1) i16 @head(i16 %82, i16 %84, ptr addrspace(1) %86)
  store i16 %87, ptr %6, !tbaa !2
  %88 = load i16, ptr %8, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %88)
  %89 = getelementptr i8, ptr @$str6, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %89)
  %90 = load i16, ptr %6, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %90)
  call cc 1005 addrspace(1) void @N$PN()
  %91 = getelementptr i8, ptr @$str5, i16 6
  %92 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %91, i16 2, i16 4)
  %93 = getelementptr inbounds i8, ptr %92, i16 0
  store i16 1, ptr %93
  %94 = getelementptr i8, ptr %93, i16 2
  store i16 2, ptr %94
  %95 = getelementptr inbounds i8, ptr %92, i16 4
  store i16 3, ptr %95
  %96 = getelementptr i8, ptr %95, i16 2
  store i16 4, ptr %96
  store ptr %92, ptr %5, !tbaa !2
  %97 = load ptr, ptr %5, !tbaa !2
  %98 = getelementptr i8, ptr %97, i16 -4
  %99 = load i16, ptr %98
  %100 = addrspacecast ptr %97 to ptr addrspace(1)
  store i16 %99, ptr %4, !tbaa !2
  %101 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %99, ptr %101, !tbaa !2
  %102 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %100, ptr %102, !tbaa !2
  %103 = addrspacecast ptr %4 to ptr addrspace(1)
  %104 = getelementptr i8, ptr addrspace(1) %103, i16 4
  %105 = load ptr addrspace(1), ptr addrspace(1) %104, !tbaa !2
  %106 = load i16, ptr addrspace(1) %103, !tbaa !2
  %107 = icmp sge i16 %106, 1
  br i1 %107, label %b4, label %b3

b2:
  %108 = load ptr, ptr %13, !tbaa !2
  %109 = getelementptr i8, ptr %108, i16 -4
  %110 = load i16, ptr %109
  %111 = addrspacecast ptr %108 to ptr addrspace(1)
  store i16 %110, ptr %3, !tbaa !2
  %112 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %110, ptr %112, !tbaa !2
  %113 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %111, ptr %113, !tbaa !2
  %114 = addrspacecast ptr %3 to ptr addrspace(1)
  %115 = getelementptr i8, ptr addrspace(1) %114, i16 4
  %116 = load ptr addrspace(1), ptr addrspace(1) %115, !tbaa !2
  %117 = load i16, ptr addrspace(1) %114, !tbaa !2
  %118 = icmp sge i16 %117, 2
  br i1 %118, label %b8, label %b7

b3:
  %119 = getelementptr i8, ptr @$str9, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %119)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b4:
  %120 = getelementptr inbounds i8, ptr addrspace(1) %105, i16 0
  %121 = load i16, ptr addrspace(1) %120
  %122 = getelementptr i8, ptr addrspace(1) %120, i16 2
  %123 = load i16, ptr addrspace(1) %122
  %124 = getelementptr inbounds i8, ptr addrspace(1) %105, i16 0
  %125 = load i16, ptr addrspace(1) %124
  %126 = getelementptr i8, ptr addrspace(1) %124, i16 2
  %127 = load i16, ptr addrspace(1) %126
  %128 = getelementptr i8, ptr addrspace(1) %124, i16 2
  %129 = getelementptr i8, ptr @$str7, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %129)
  %130 = load i16, ptr addrspace(1) %124
  call cc 1005 addrspace(1) void @N$PI2(i16 %130)
  %131 = getelementptr i8, ptr @$str8, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %131)
  %132 = load i16, ptr addrspace(1) %128
  call cc 1005 addrspace(1) void @N$PI2(i16 %132)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b6:
  %133 = load ptr, ptr %17, !tbaa !2
  %134 = getelementptr i8, ptr %133, i16 -4
  %135 = load i16, ptr %134
  %136 = icmp eq i16 %135, 0
  %137 = zext i1 %136 to i8
  store i8 %137, ptr %1, !tbaa !2
  %138 = load ptr, ptr %13, !tbaa !2
  %139 = getelementptr i8, ptr %138, i16 -4
  %140 = load i16, ptr %139
  %141 = icmp eq i16 %140, 0
  %142 = zext i1 %141 to i8
  store i8 %142, ptr %0, !tbaa !2
  %143 = load i8, ptr %1, !tbaa !2, !range !9
  call cc 1005 addrspace(1) void @N$PB(i8 %143)
  %144 = getelementptr i8, ptr @$str6, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %144)
  %145 = load i8, ptr %0, !tbaa !2, !range !10
  call cc 1005 addrspace(1) void @N$PB(i8 %145)
  call cc 1005 addrspace(1) void @N$PN()
  %146 = load ptr, ptr %5, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %146)
  %147 = load ptr, ptr %13, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %147)
  %148 = load ptr, ptr %17, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %148)
  ret i16 0

b7:
  %149 = getelementptr i8, ptr @$str11, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %149)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b6

b8:
  %150 = getelementptr inbounds i8, ptr addrspace(1) %116, i16 0
  %151 = load i16, ptr addrspace(1) %150
  %152 = getelementptr inbounds i8, ptr addrspace(1) %116, i16 2
  %153 = load i16, ptr addrspace(1) %152
  %154 = icmp eq i16 %151, 1
  br i1 %154, label %b9, label %b7

b9:
  %155 = icmp eq i16 %153, 2
  br i1 %155, label %b10, label %b7

b10:
  %156 = getelementptr inbounds i8, ptr addrspace(1) %116, i16 0
  %157 = load i16, ptr addrspace(1) %156
  %158 = getelementptr inbounds i8, ptr addrspace(1) %116, i16 2
  %159 = load i16, ptr addrspace(1) %158
  %160 = getelementptr inbounds i8, ptr addrspace(1) %116, i16 4
  %161 = sub i16 %117, 2
  store i16 %161, ptr %2, !tbaa !2
  %162 = getelementptr inbounds i8, ptr %2, i16 2
  store i16 %161, ptr %162, !tbaa !2
  %163 = getelementptr inbounds i8, ptr %2, i16 4
  store ptr addrspace(1) %160, ptr %163, !tbaa !2
  %164 = addrspacecast ptr %2 to ptr addrspace(1)
  %165 = getelementptr i8, ptr @$str10, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %165)
  %166 = load i16, ptr addrspace(1) %164
  call cc 1005 addrspace(1) void @N$PU2(i16 %166)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b6
}

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$PB(i8) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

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
!10 = !{i8 0, i8 2}
!11 = !{!"branch_weights", i32 1, i32 1048575}
!12 = !{!"branch_weights", i32 1048575, i32 1}
