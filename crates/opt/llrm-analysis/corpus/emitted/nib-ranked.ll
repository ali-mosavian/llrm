target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"

define internal cc 1005 i16 @trace(i16 %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca [10 x i8]
  store i16 %0, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %1, ptr %8, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %7, i16 4
  store i16 %2, ptr %9, !tbaa !2
  %10 = getelementptr inbounds i8, ptr %7, i16 6
  store ptr addrspace(1) %3, ptr %10, !tbaa !2
  %11 = addrspacecast ptr %7 to ptr addrspace(1)
  store i16 0, ptr %6, !tbaa !2
  %12 = load i16, ptr addrspace(1) %11, !tbaa !2
  store i16 0, ptr %5, !tbaa !2
  store i16 %12, ptr %4, !tbaa !2
  br label %b2

b2:
  %13 = load i16, ptr %5, !tbaa !2
  %14 = load i16, ptr %4, !tbaa !2
  %15 = icmp ult i16 %13, %14
  br i1 %15, label %b3, label %b5

b3:
  %16 = load i16, ptr %6, !tbaa !2
  %17 = load i16, ptr %5, !tbaa !2
  %18 = load i16, ptr %5, !tbaa !2
  %19 = load i16, ptr addrspace(1) %11, !tbaa !2, !range !9
  %20 = icmp ult i16 %17, %19
  br i1 %20, label %b7, label %b6, !prof !14

b4:
  %21 = load i16, ptr %5, !tbaa !2
  %22 = add nuw i16 %21, 1
  store i16 %22, ptr %5, !tbaa !2
  br label %b2

b5:
  %23 = load i16, ptr %6, !tbaa !2
  ret i16 %23

b6:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b7:
  %24 = getelementptr i8, ptr addrspace(1) %11, i16 2
  %25 = load i16, ptr addrspace(1) %24, !tbaa !2, !range !10
  %26 = icmp ult i16 %18, %25
  br i1 %26, label %b8, label %b6, !prof !14

b8:
  %27 = getelementptr i8, ptr addrspace(1) %11, i16 2
  %28 = load i16, ptr addrspace(1) %27, !tbaa !2
  %29 = mul i16 %28, 1
  %30 = mul i16 %17, %29
  %31 = mul i16 %18, 1
  %32 = add i16 %30, %31
  %33 = getelementptr i8, ptr addrspace(1) %11, i16 6
  %34 = load ptr addrspace(1), ptr addrspace(1) %33, !tbaa !2
  %35 = mul i16 %32, 2
  %36 = getelementptr inbounds i8, ptr addrspace(1) %34, i16 %35
  %37 = load i16, ptr addrspace(1) %36
  %38 = add i16 %16, %37
  store i16 %38, ptr %6, !tbaa !2
  br label %b4
}

define internal cc 1005 void @bump(i16 %0, i16 %1, i16 %2, ptr addrspace(1) noalias nocapture %3) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %4 = alloca [10 x i8]
  store i16 %0, ptr %4, !tbaa !2
  %5 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %1, ptr %5, !tbaa !2
  %6 = getelementptr inbounds i8, ptr %4, i16 4
  store i16 %2, ptr %6, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %4, i16 6
  store ptr addrspace(1) %3, ptr %7, !tbaa !2
  %8 = addrspacecast ptr %4 to ptr addrspace(1)
  %9 = load i16, ptr addrspace(1) %8, !tbaa !2, !range !11
  %10 = icmp ult i16 1, %9
  br i1 %10, label %b3, label %b2, !prof !14

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %11 = getelementptr i8, ptr addrspace(1) %8, i16 2
  %12 = load i16, ptr addrspace(1) %11, !tbaa !2, !range !12
  %13 = icmp ult i16 2, %12
  br i1 %13, label %b4, label %b2, !prof !14

b4:
  %14 = getelementptr i8, ptr addrspace(1) %8, i16 2
  %15 = load i16, ptr addrspace(1) %14, !tbaa !2
  %16 = mul i16 %15, 1
  %17 = mul i16 1, %16
  %18 = add i16 %17, 2
  %19 = getelementptr i8, ptr addrspace(1) %8, i16 6
  %20 = load ptr addrspace(1), ptr addrspace(1) %19, !tbaa !2
  %21 = mul i16 %18, 2
  %22 = getelementptr inbounds i8, ptr addrspace(1) %20, i16 %21
  %23 = load i16, ptr addrspace(1) %22
  %24 = add i16 %23, 100
  store i16 %24, ptr addrspace(1) %22
  ret void
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca [10 x i8]
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca [10 x i8]
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca i16
  %13 = alloca i16
  %14 = alloca i16
  %15 = alloca i16
  %16 = alloca i16
  %17 = alloca i16
  %18 = alloca i16
  %19 = alloca i16
  %20 = alloca i16
  %21 = alloca i16
  %22 = alloca i16
  %23 = alloca [64 x i8]
  %24 = alloca i32
  %25 = alloca i16
  %26 = alloca i16
  %27 = alloca i16
  %28 = alloca i16
  %29 = alloca i16
  %30 = alloca i16
  %31 = alloca i16
  %32 = alloca i16
  %33 = alloca i16
  %34 = alloca i16
  %35 = alloca [24 x i8]
  %36 = alloca i8
  %37 = alloca i16
  %38 = alloca i16
  %39 = alloca i16
  %40 = alloca [18 x i8]
  store i16 3, ptr %37, !tbaa !2
  store i16 3, ptr %38, !tbaa !2
  store i16 9, ptr %39, !tbaa !2
  %41 = getelementptr inbounds i16, ptr %40, i16 0
  store i16 1, ptr %41, !tbaa !2
  %42 = getelementptr inbounds i16, ptr %40, i16 1
  store i16 2, ptr %42, !tbaa !2
  %43 = getelementptr inbounds i16, ptr %40, i16 2
  store i16 3, ptr %43, !tbaa !2
  %44 = getelementptr inbounds i16, ptr %40, i16 3
  store i16 4, ptr %44, !tbaa !2
  %45 = getelementptr inbounds i16, ptr %40, i16 4
  store i16 5, ptr %45, !tbaa !2
  %46 = getelementptr inbounds i16, ptr %40, i16 5
  store i16 6, ptr %46, !tbaa !2
  %47 = getelementptr inbounds i16, ptr %40, i16 6
  store i16 7, ptr %47, !tbaa !2
  %48 = getelementptr inbounds i16, ptr %40, i16 7
  store i16 8, ptr %48, !tbaa !2
  %49 = getelementptr inbounds i16, ptr %40, i16 8
  store i16 9, ptr %49, !tbaa !2
  store i8 7, ptr %36, !tbaa !2
  store i16 2, ptr %31, !tbaa !2
  store i16 3, ptr %32, !tbaa !2
  store i16 4, ptr %33, !tbaa !2
  store i16 24, ptr %34, !tbaa !2
  store i16 0, ptr %30, !tbaa !2
  store i16 2, ptr %29, !tbaa !2
  br label %b2

b2:
  %50 = load i16, ptr %30, !tbaa !2
  %51 = load i16, ptr %29, !tbaa !2
  %52 = icmp slt i16 %50, %51
  br i1 %52, label %b3, label %b5

b3:
  store i16 0, ptr %28, !tbaa !2
  store i16 3, ptr %27, !tbaa !2
  br label %b6

b4:
  %53 = load i16, ptr %30, !tbaa !2
  %54 = add nsw i16 %53, 1
  store i16 %54, ptr %30, !tbaa !2
  br label %b2

b5:
  %55 = getelementptr inbounds i8, ptr %35, i16 23
  store i8 1, ptr %55, !tbaa !2
  store i32 0, ptr %24, !tbaa !2
  store i16 2, ptr %18, !tbaa !2
  store i16 2, ptr %19, !tbaa !2
  store i16 2, ptr %20, !tbaa !2
  store i16 2, ptr %21, !tbaa !2
  store i16 16, ptr %22, !tbaa !2
  store i16 0, ptr %17, !tbaa !2
  store i16 2, ptr %16, !tbaa !2
  br label %b14

b6:
  %56 = load i16, ptr %28, !tbaa !2
  %57 = load i16, ptr %27, !tbaa !2
  %58 = icmp slt i16 %56, %57
  br i1 %58, label %b7, label %b9

b7:
  store i16 0, ptr %26, !tbaa !2
  store i16 4, ptr %25, !tbaa !2
  br label %b10

b8:
  %59 = load i16, ptr %28, !tbaa !2
  %60 = add nsw i16 %59, 1
  store i16 %60, ptr %28, !tbaa !2
  br label %b6

b9:
  br label %b4

b10:
  %61 = load i16, ptr %26, !tbaa !2
  %62 = load i16, ptr %25, !tbaa !2
  %63 = icmp slt i16 %61, %62
  br i1 %63, label %b11, label %b13

b11:
  %64 = load i16, ptr %30, !tbaa !2
  %65 = load i16, ptr %28, !tbaa !2
  %66 = load i16, ptr %26, !tbaa !2
  %67 = load i8, ptr %36, !tbaa !2
  %68 = sub i16 %64, 0
  %69 = sub i16 %65, 0
  %70 = mul i16 %68, 3
  %71 = add i16 %70, %69
  %72 = sub i16 %66, 0
  %73 = mul i16 %71, 4
  %74 = add i16 %73, %72
  %75 = getelementptr inbounds i8, ptr %35, i16 %74
  store i8 %67, ptr %75, !tbaa !2
  br label %b12

b12:
  %76 = load i16, ptr %26, !tbaa !2
  %77 = add nsw i16 %76, 1
  store i16 %77, ptr %26, !tbaa !2
  br label %b10

b13:
  br label %b8

b14:
  %78 = load i16, ptr %17, !tbaa !2
  %79 = load i16, ptr %16, !tbaa !2
  %80 = icmp slt i16 %78, %79
  br i1 %80, label %b15, label %b17

b15:
  store i16 0, ptr %15, !tbaa !2
  store i16 2, ptr %14, !tbaa !2
  br label %b18

b16:
  %81 = load i16, ptr %17, !tbaa !2
  %82 = add nsw i16 %81, 1
  store i16 %82, ptr %17, !tbaa !2
  br label %b14

b17:
  %83 = getelementptr inbounds i32, ptr %23, i16 10
  store i32 42, ptr %83, !tbaa !2
  %84 = addrspacecast ptr %40 to ptr addrspace(1)
  store i16 3, ptr %9, !tbaa !2
  %85 = getelementptr inbounds i8, ptr %9, i16 2
  store i16 3, ptr %85, !tbaa !2
  %86 = getelementptr inbounds i8, ptr %9, i16 4
  store i16 9, ptr %86, !tbaa !2
  %87 = getelementptr inbounds i8, ptr %9, i16 6
  store ptr addrspace(1) %84, ptr %87, !tbaa !2
  %88 = addrspacecast ptr %9 to ptr addrspace(1)
  %89 = load i16, ptr addrspace(1) %88, !tbaa !2
  %90 = getelementptr i8, ptr addrspace(1) %88, i16 2
  %91 = load i16, ptr addrspace(1) %90, !tbaa !2
  %92 = getelementptr i8, ptr addrspace(1) %88, i16 4
  %93 = load i16, ptr addrspace(1) %92, !tbaa !2
  %94 = getelementptr i8, ptr addrspace(1) %88, i16 6
  %95 = load ptr addrspace(1), ptr addrspace(1) %94, !tbaa !2
  call cc 1005 addrspace(1) void @bump(i16 %89, i16 %91, i16 %93, ptr addrspace(1) %95)
  store i16 0, ptr %8, !tbaa !2
  store i16 0, ptr %7, !tbaa !2
  store i16 2, ptr %6, !tbaa !2
  br label %b30

b18:
  %96 = load i16, ptr %15, !tbaa !2
  %97 = load i16, ptr %14, !tbaa !2
  %98 = icmp slt i16 %96, %97
  br i1 %98, label %b19, label %b21

b19:
  store i16 0, ptr %13, !tbaa !2
  store i16 2, ptr %12, !tbaa !2
  br label %b22

b20:
  %99 = load i16, ptr %15, !tbaa !2
  %100 = add nsw i16 %99, 1
  store i16 %100, ptr %15, !tbaa !2
  br label %b18

b21:
  br label %b16

b22:
  %101 = load i16, ptr %13, !tbaa !2
  %102 = load i16, ptr %12, !tbaa !2
  %103 = icmp slt i16 %101, %102
  br i1 %103, label %b23, label %b25

b23:
  store i16 0, ptr %11, !tbaa !2
  store i16 2, ptr %10, !tbaa !2
  br label %b26

b24:
  %104 = load i16, ptr %13, !tbaa !2
  %105 = add nsw i16 %104, 1
  store i16 %105, ptr %13, !tbaa !2
  br label %b22

b25:
  br label %b20

b26:
  %106 = load i16, ptr %11, !tbaa !2
  %107 = load i16, ptr %10, !tbaa !2
  %108 = icmp slt i16 %106, %107
  br i1 %108, label %b27, label %b29

b27:
  %109 = load i16, ptr %17, !tbaa !2
  %110 = load i16, ptr %15, !tbaa !2
  %111 = load i16, ptr %13, !tbaa !2
  %112 = load i16, ptr %11, !tbaa !2
  %113 = load i32, ptr %24, !tbaa !2
  %114 = sub i16 %109, 0
  %115 = sub i16 %110, 0
  %116 = mul i16 %114, 2
  %117 = add i16 %116, %115
  %118 = sub i16 %111, 0
  %119 = mul i16 %117, 2
  %120 = add i16 %119, %118
  %121 = sub i16 %112, 0
  %122 = mul i16 %120, 2
  %123 = add i16 %122, %121
  %124 = getelementptr inbounds i32, ptr %23, i16 %123
  store i32 %113, ptr %124, !tbaa !2
  br label %b28

b28:
  %125 = load i16, ptr %11, !tbaa !2
  %126 = add nsw i16 %125, 1
  store i16 %126, ptr %11, !tbaa !2
  br label %b26

b29:
  br label %b24

b30:
  %127 = load i16, ptr %7, !tbaa !2
  %128 = load i16, ptr %6, !tbaa !2
  %129 = icmp slt i16 %127, %128
  br i1 %129, label %b31, label %b33

b31:
  store i16 0, ptr %5, !tbaa !2
  store i16 3, ptr %4, !tbaa !2
  br label %b34

b32:
  %130 = load i16, ptr %7, !tbaa !2
  %131 = add nsw i16 %130, 1
  store i16 %131, ptr %7, !tbaa !2
  br label %b30

b33:
  %132 = addrspacecast ptr %40 to ptr addrspace(1)
  store i16 3, ptr %1, !tbaa !2
  %133 = getelementptr inbounds i8, ptr %1, i16 2
  store i16 3, ptr %133, !tbaa !2
  %134 = getelementptr inbounds i8, ptr %1, i16 4
  store i16 9, ptr %134, !tbaa !2
  %135 = getelementptr inbounds i8, ptr %1, i16 6
  store ptr addrspace(1) %132, ptr %135, !tbaa !2
  %136 = addrspacecast ptr %1 to ptr addrspace(1)
  %137 = load i16, ptr addrspace(1) %136, !tbaa !2
  %138 = getelementptr i8, ptr addrspace(1) %136, i16 2
  %139 = load i16, ptr addrspace(1) %138, !tbaa !2
  %140 = getelementptr i8, ptr addrspace(1) %136, i16 4
  %141 = load i16, ptr addrspace(1) %140, !tbaa !2
  %142 = getelementptr i8, ptr addrspace(1) %136, i16 6
  %143 = load ptr addrspace(1), ptr addrspace(1) %142, !tbaa !2
  %144 = call cc 1005 addrspace(1) i16 @trace(i16 %137, i16 %139, i16 %141, ptr addrspace(1) %143)
  store i16 %144, ptr %0, !tbaa !2
  %145 = load i16, ptr %0, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %145)
  %146 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %146)
  %147 = getelementptr inbounds i16, ptr %40, i16 5
  %148 = load i16, ptr %147, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %148)
  %149 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %149)
  %150 = load i16, ptr %8, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %150)
  %151 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %151)
  %152 = getelementptr inbounds i32, ptr %23, i16 10
  %153 = load i32, ptr %152, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI4(i32 %153)
  %154 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %154)
  call cc 1005 addrspace(1) void @N$PU2(i16 9)
  %155 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %155)
  call cc 1005 addrspace(1) void @N$PU2(i16 3)
  %156 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %156)
  call cc 1005 addrspace(1) void @N$PU2(i16 4)
  call cc 1005 addrspace(1) void @N$PN()
  ret i16 0

b34:
  %157 = load i16, ptr %5, !tbaa !2
  %158 = load i16, ptr %4, !tbaa !2
  %159 = icmp slt i16 %157, %158
  br i1 %159, label %b35, label %b37

b35:
  store i16 0, ptr %3, !tbaa !2
  store i16 4, ptr %2, !tbaa !2
  br label %b38

b36:
  %160 = load i16, ptr %5, !tbaa !2
  %161 = add nsw i16 %160, 1
  store i16 %161, ptr %5, !tbaa !2
  br label %b34

b37:
  br label %b32

b38:
  %162 = load i16, ptr %3, !tbaa !2
  %163 = load i16, ptr %2, !tbaa !2
  %164 = icmp slt i16 %162, %163
  br i1 %164, label %b39, label %b41

b39:
  %165 = load i16, ptr %8, !tbaa !2
  %166 = load i16, ptr %7, !tbaa !2
  %167 = load i16, ptr %5, !tbaa !2
  %168 = load i16, ptr %3, !tbaa !2
  %169 = icmp ult i16 %166, 2
  br i1 %169, label %b43, label %b42, !prof !14

b40:
  %170 = load i16, ptr %3, !tbaa !2
  %171 = add nsw i16 %170, 1
  store i16 %171, ptr %3, !tbaa !2
  br label %b38

b41:
  br label %b36

b42:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b43:
  %172 = icmp ult i16 %167, 3
  br i1 %172, label %b44, label %b42, !prof !14

b44:
  %173 = icmp ult i16 %168, 4
  br i1 %173, label %b45, label %b42, !prof !14

b45:
  %174 = sub i16 %166, 0
  %175 = sub i16 %167, 0
  %176 = mul i16 %174, 3
  %177 = add i16 %176, %175
  %178 = sub i16 %168, 0
  %179 = mul i16 %177, 4
  %180 = add i16 %179, %178
  %181 = getelementptr inbounds i8, ptr %35, i16 %180
  %182 = load i8, ptr %181, !tbaa !2
  %183 = zext i8 %182 to i16
  %184 = add i16 %165, %183
  store i16 %184, ptr %8, !tbaa !2
  br label %b40
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PI4(i32) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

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
!9 = !{i16 0, i16 -32768}
!10 = !{i16 0, i16 -32768}
!11 = !{i16 0, i16 -32768}
!12 = !{i16 0, i16 -32768}
!13 = !{!"branch_weights", i32 1, i32 1048575}
!14 = !{!"branch_weights", i32 1048575, i32 1}
