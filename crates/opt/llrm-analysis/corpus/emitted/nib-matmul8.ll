target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [15 x i8] c"\08\00\08\00\08\00matmul: \00"

define internal cc 1005 void @multiply(i16 %0, i16 %1, i16 %2, ptr addrspace(1) noalias readonly nocapture %3, i16 %4, i16 %5, i16 %6, ptr addrspace(1) noalias readonly nocapture %7, i16 %8, i16 %9, i16 %10, ptr addrspace(1) noalias nocapture %11) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %12 = alloca i16
  %13 = alloca i16
  %14 = alloca i32
  %15 = alloca i16
  %16 = alloca i16
  %17 = alloca i16
  %18 = alloca i16
  %19 = alloca [10 x i8]
  %20 = alloca [10 x i8]
  %21 = alloca [10 x i8]
  store i16 %0, ptr %21, !tbaa !2
  %22 = getelementptr inbounds i8, ptr %21, i16 2
  store i16 %1, ptr %22, !tbaa !2
  %23 = getelementptr inbounds i8, ptr %21, i16 4
  store i16 %2, ptr %23, !tbaa !2
  %24 = getelementptr inbounds i8, ptr %21, i16 6
  store ptr addrspace(1) %3, ptr %24, !tbaa !2
  %25 = addrspacecast ptr %21 to ptr addrspace(1)
  store i16 %4, ptr %20, !tbaa !2
  %26 = getelementptr inbounds i8, ptr %20, i16 2
  store i16 %5, ptr %26, !tbaa !2
  %27 = getelementptr inbounds i8, ptr %20, i16 4
  store i16 %6, ptr %27, !tbaa !2
  %28 = getelementptr inbounds i8, ptr %20, i16 6
  store ptr addrspace(1) %7, ptr %28, !tbaa !2
  %29 = addrspacecast ptr %20 to ptr addrspace(1)
  store i16 %8, ptr %19, !tbaa !2
  %30 = getelementptr inbounds i8, ptr %19, i16 2
  store i16 %9, ptr %30, !tbaa !2
  %31 = getelementptr inbounds i8, ptr %19, i16 4
  store i16 %10, ptr %31, !tbaa !2
  %32 = getelementptr inbounds i8, ptr %19, i16 6
  store ptr addrspace(1) %11, ptr %32, !tbaa !2
  %33 = addrspacecast ptr %19 to ptr addrspace(1)
  %34 = load i16, ptr addrspace(1) %25, !tbaa !2
  store i16 0, ptr %18, !tbaa !2
  store i16 %34, ptr %17, !tbaa !2
  br label %b2

b2:
  %35 = load i16, ptr %18, !tbaa !2
  %36 = load i16, ptr %17, !tbaa !2
  %37 = icmp ult i16 %35, %36
  br i1 %37, label %b3, label %b5

b3:
  %38 = getelementptr i8, ptr addrspace(1) %29, i16 2
  %39 = load i16, ptr addrspace(1) %38, !tbaa !2
  store i16 0, ptr %16, !tbaa !2
  store i16 %39, ptr %15, !tbaa !2
  br label %b6

b4:
  %40 = load i16, ptr %18, !tbaa !2
  %41 = add nuw i16 %40, 1
  store i16 %41, ptr %18, !tbaa !2
  br label %b2

b5:
  ret void

b6:
  %42 = load i16, ptr %16, !tbaa !2
  %43 = load i16, ptr %15, !tbaa !2
  %44 = icmp ult i16 %42, %43
  br i1 %44, label %b7, label %b9

b7:
  store i32 0, ptr %14, !tbaa !2
  %45 = getelementptr i8, ptr addrspace(1) %25, i16 2
  %46 = load i16, ptr addrspace(1) %45, !tbaa !2
  store i16 0, ptr %13, !tbaa !2
  store i16 %46, ptr %12, !tbaa !2
  br label %b10

b8:
  %47 = load i16, ptr %16, !tbaa !2
  %48 = add nuw i16 %47, 1
  store i16 %48, ptr %16, !tbaa !2
  br label %b6

b9:
  br label %b4

b10:
  %49 = load i16, ptr %13, !tbaa !2
  %50 = load i16, ptr %12, !tbaa !2
  %51 = icmp ult i16 %49, %50
  br i1 %51, label %b11, label %b13

b11:
  %52 = load i32, ptr %14, !tbaa !2
  %53 = load i16, ptr %18, !tbaa !2
  %54 = load i16, ptr %13, !tbaa !2
  %55 = load i16, ptr addrspace(1) %25, !tbaa !2, !range !9
  %56 = icmp ult i16 %53, %55
  br i1 %56, label %b15, label %b14, !prof !16

b12:
  %57 = load i16, ptr %13, !tbaa !2
  %58 = add nuw i16 %57, 1
  store i16 %58, ptr %13, !tbaa !2
  br label %b10

b13:
  %59 = load i16, ptr %18, !tbaa !2
  %60 = load i16, ptr %16, !tbaa !2
  %61 = load i16, ptr addrspace(1) %33, !tbaa !2, !range !13
  %62 = icmp ult i16 %59, %61
  br i1 %62, label %b19, label %b14, !prof !16

b14:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b15:
  %63 = getelementptr i8, ptr addrspace(1) %25, i16 2
  %64 = load i16, ptr addrspace(1) %63, !tbaa !2, !range !10
  %65 = icmp ult i16 %54, %64
  br i1 %65, label %b16, label %b14, !prof !16

b16:
  %66 = getelementptr i8, ptr addrspace(1) %25, i16 2
  %67 = load i16, ptr addrspace(1) %66, !tbaa !2
  %68 = mul i16 %67, 1
  %69 = mul i16 %53, %68
  %70 = mul i16 %54, 1
  %71 = add i16 %69, %70
  %72 = getelementptr i8, ptr addrspace(1) %25, i16 6
  %73 = load ptr addrspace(1), ptr addrspace(1) %72, !tbaa !2
  %74 = mul i16 %71, 4
  %75 = getelementptr inbounds i8, ptr addrspace(1) %73, i16 %74
  %76 = load i32, ptr addrspace(1) %75
  %77 = load i16, ptr %13, !tbaa !2
  %78 = load i16, ptr %16, !tbaa !2
  %79 = load i16, ptr addrspace(1) %29, !tbaa !2, !range !11
  %80 = icmp ult i16 %77, %79
  br i1 %80, label %b17, label %b14, !prof !16

b17:
  %81 = getelementptr i8, ptr addrspace(1) %29, i16 2
  %82 = load i16, ptr addrspace(1) %81, !tbaa !2, !range !12
  %83 = icmp ult i16 %78, %82
  br i1 %83, label %b18, label %b14, !prof !16

b18:
  %84 = getelementptr i8, ptr addrspace(1) %29, i16 2
  %85 = load i16, ptr addrspace(1) %84, !tbaa !2
  %86 = mul i16 %85, 1
  %87 = mul i16 %77, %86
  %88 = mul i16 %78, 1
  %89 = add i16 %87, %88
  %90 = getelementptr i8, ptr addrspace(1) %29, i16 6
  %91 = load ptr addrspace(1), ptr addrspace(1) %90, !tbaa !2
  %92 = mul i16 %89, 4
  %93 = getelementptr inbounds i8, ptr addrspace(1) %91, i16 %92
  %94 = load i32, ptr addrspace(1) %93
  %95 = call i32 @llvm.smul.fix.i32(i32 %76, i32 %94, i32 8)
  %96 = add i32 %52, %95
  store i32 %96, ptr %14, !tbaa !2
  br label %b12

b19:
  %97 = getelementptr i8, ptr addrspace(1) %33, i16 2
  %98 = load i16, ptr addrspace(1) %97, !tbaa !2, !range !14
  %99 = icmp ult i16 %60, %98
  br i1 %99, label %b20, label %b14, !prof !16

b20:
  %100 = getelementptr i8, ptr addrspace(1) %33, i16 2
  %101 = load i16, ptr addrspace(1) %100, !tbaa !2
  %102 = mul i16 %101, 1
  %103 = mul i16 %59, %102
  %104 = mul i16 %60, 1
  %105 = add i16 %103, %104
  %106 = getelementptr i8, ptr addrspace(1) %33, i16 6
  %107 = load ptr addrspace(1), ptr addrspace(1) %106, !tbaa !2
  %108 = mul i16 %105, 4
  %109 = getelementptr inbounds i8, ptr addrspace(1) %107, i16 %108
  %110 = load i32, ptr %14, !tbaa !2
  store i32 %110, ptr addrspace(1) %109
  br label %b8
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca i16
  %4 = alloca i32
  %5 = alloca [10 x i8]
  %6 = alloca [10 x i8]
  %7 = alloca [10 x i8]
  %8 = alloca i16
  %9 = alloca i16
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca i16
  %13 = alloca i16
  %14 = alloca i16
  %15 = alloca i16
  %16 = alloca i16
  %17 = alloca i16
  %18 = alloca i16
  %19 = alloca [256 x i8]
  %20 = alloca i32
  %21 = alloca i16
  %22 = alloca i16
  %23 = alloca i16
  %24 = alloca i16
  %25 = alloca i16
  %26 = alloca i16
  %27 = alloca i16
  %28 = alloca [256 x i8]
  %29 = alloca i32
  %30 = alloca i16
  %31 = alloca i16
  %32 = alloca i16
  %33 = alloca i16
  %34 = alloca i16
  %35 = alloca i16
  %36 = alloca i16
  %37 = alloca [256 x i8]
  %38 = alloca i32
  %39 = alloca i16
  store i16 1, ptr %39, !tbaa !2
  store i32 0, ptr %38, !tbaa !2
  store i16 8, ptr %34, !tbaa !2
  store i16 8, ptr %35, !tbaa !2
  store i16 64, ptr %36, !tbaa !2
  store i16 0, ptr %33, !tbaa !2
  store i16 8, ptr %32, !tbaa !2
  br label %b2

b2:
  %40 = load i16, ptr %33, !tbaa !2
  %41 = load i16, ptr %32, !tbaa !2
  %42 = icmp slt i16 %40, %41
  br i1 %42, label %b3, label %b5

b3:
  store i16 0, ptr %31, !tbaa !2
  store i16 8, ptr %30, !tbaa !2
  br label %b6

b4:
  %43 = load i16, ptr %33, !tbaa !2
  %44 = add nsw i16 %43, 1
  store i16 %44, ptr %33, !tbaa !2
  br label %b2

b5:
  store i32 0, ptr %29, !tbaa !2
  store i16 8, ptr %25, !tbaa !2
  store i16 8, ptr %26, !tbaa !2
  store i16 64, ptr %27, !tbaa !2
  store i16 0, ptr %24, !tbaa !2
  store i16 8, ptr %23, !tbaa !2
  br label %b10

b6:
  %45 = load i16, ptr %31, !tbaa !2
  %46 = load i16, ptr %30, !tbaa !2
  %47 = icmp slt i16 %45, %46
  br i1 %47, label %b7, label %b9

b7:
  %48 = load i16, ptr %33, !tbaa !2
  %49 = load i16, ptr %31, !tbaa !2
  %50 = load i32, ptr %38, !tbaa !2
  %51 = sub i16 %48, 0
  %52 = sub i16 %49, 0
  %53 = mul i16 %51, 8
  %54 = add i16 %53, %52
  %55 = getelementptr inbounds i32, ptr %37, i16 %54
  store i32 %50, ptr %55, !tbaa !2
  br label %b8

b8:
  %56 = load i16, ptr %31, !tbaa !2
  %57 = add nsw i16 %56, 1
  store i16 %57, ptr %31, !tbaa !2
  br label %b6

b9:
  br label %b4

b10:
  %58 = load i16, ptr %24, !tbaa !2
  %59 = load i16, ptr %23, !tbaa !2
  %60 = icmp slt i16 %58, %59
  br i1 %60, label %b11, label %b13

b11:
  store i16 0, ptr %22, !tbaa !2
  store i16 8, ptr %21, !tbaa !2
  br label %b14

b12:
  %61 = load i16, ptr %24, !tbaa !2
  %62 = add nsw i16 %61, 1
  store i16 %62, ptr %24, !tbaa !2
  br label %b10

b13:
  store i32 0, ptr %20, !tbaa !2
  store i16 8, ptr %16, !tbaa !2
  store i16 8, ptr %17, !tbaa !2
  store i16 64, ptr %18, !tbaa !2
  store i16 0, ptr %15, !tbaa !2
  store i16 8, ptr %14, !tbaa !2
  br label %b18

b14:
  %63 = load i16, ptr %22, !tbaa !2
  %64 = load i16, ptr %21, !tbaa !2
  %65 = icmp slt i16 %63, %64
  br i1 %65, label %b15, label %b17

b15:
  %66 = load i16, ptr %24, !tbaa !2
  %67 = load i16, ptr %22, !tbaa !2
  %68 = load i32, ptr %29, !tbaa !2
  %69 = sub i16 %66, 0
  %70 = sub i16 %67, 0
  %71 = mul i16 %69, 8
  %72 = add i16 %71, %70
  %73 = getelementptr inbounds i32, ptr %28, i16 %72
  store i32 %68, ptr %73, !tbaa !2
  br label %b16

b16:
  %74 = load i16, ptr %22, !tbaa !2
  %75 = add nsw i16 %74, 1
  store i16 %75, ptr %22, !tbaa !2
  br label %b14

b17:
  br label %b12

b18:
  %76 = load i16, ptr %15, !tbaa !2
  %77 = load i16, ptr %14, !tbaa !2
  %78 = icmp slt i16 %76, %77
  br i1 %78, label %b19, label %b21

b19:
  store i16 0, ptr %13, !tbaa !2
  store i16 8, ptr %12, !tbaa !2
  br label %b22

b20:
  %79 = load i16, ptr %15, !tbaa !2
  %80 = add nsw i16 %79, 1
  store i16 %80, ptr %15, !tbaa !2
  br label %b18

b21:
  store i16 0, ptr %11, !tbaa !2
  store i16 8, ptr %10, !tbaa !2
  br label %b26

b22:
  %81 = load i16, ptr %13, !tbaa !2
  %82 = load i16, ptr %12, !tbaa !2
  %83 = icmp slt i16 %81, %82
  br i1 %83, label %b23, label %b25

b23:
  %84 = load i16, ptr %15, !tbaa !2
  %85 = load i16, ptr %13, !tbaa !2
  %86 = load i32, ptr %20, !tbaa !2
  %87 = sub i16 %84, 0
  %88 = sub i16 %85, 0
  %89 = mul i16 %87, 8
  %90 = add i16 %89, %88
  %91 = getelementptr inbounds i32, ptr %19, i16 %90
  store i32 %86, ptr %91, !tbaa !2
  br label %b24

b24:
  %92 = load i16, ptr %13, !tbaa !2
  %93 = add nsw i16 %92, 1
  store i16 %93, ptr %13, !tbaa !2
  br label %b22

b25:
  br label %b20

b26:
  %94 = load i16, ptr %11, !tbaa !2
  %95 = load i16, ptr %10, !tbaa !2
  %96 = icmp slt i16 %94, %95
  br i1 %96, label %b27, label %b29

b27:
  store i16 0, ptr %9, !tbaa !2
  store i16 8, ptr %8, !tbaa !2
  br label %b30

b28:
  %97 = load i16, ptr %11, !tbaa !2
  %98 = add nsw i16 %97, 1
  store i16 %98, ptr %11, !tbaa !2
  br label %b26

b29:
  %99 = addrspacecast ptr %37 to ptr addrspace(1)
  store i16 8, ptr %7, !tbaa !2
  %100 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 8, ptr %100, !tbaa !2
  %101 = getelementptr inbounds i8, ptr %7, i16 4
  store i16 64, ptr %101, !tbaa !2
  %102 = getelementptr inbounds i8, ptr %7, i16 6
  store ptr addrspace(1) %99, ptr %102, !tbaa !2
  %103 = addrspacecast ptr %7 to ptr addrspace(1)
  %104 = load i16, ptr addrspace(1) %103, !tbaa !2
  %105 = getelementptr i8, ptr addrspace(1) %103, i16 2
  %106 = load i16, ptr addrspace(1) %105, !tbaa !2
  %107 = getelementptr i8, ptr addrspace(1) %103, i16 4
  %108 = load i16, ptr addrspace(1) %107, !tbaa !2
  %109 = getelementptr i8, ptr addrspace(1) %103, i16 6
  %110 = load ptr addrspace(1), ptr addrspace(1) %109, !tbaa !2
  %111 = addrspacecast ptr %28 to ptr addrspace(1)
  store i16 8, ptr %6, !tbaa !2
  %112 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 8, ptr %112, !tbaa !2
  %113 = getelementptr inbounds i8, ptr %6, i16 4
  store i16 64, ptr %113, !tbaa !2
  %114 = getelementptr inbounds i8, ptr %6, i16 6
  store ptr addrspace(1) %111, ptr %114, !tbaa !2
  %115 = addrspacecast ptr %6 to ptr addrspace(1)
  %116 = load i16, ptr addrspace(1) %115, !tbaa !2
  %117 = getelementptr i8, ptr addrspace(1) %115, i16 2
  %118 = load i16, ptr addrspace(1) %117, !tbaa !2
  %119 = getelementptr i8, ptr addrspace(1) %115, i16 4
  %120 = load i16, ptr addrspace(1) %119, !tbaa !2
  %121 = getelementptr i8, ptr addrspace(1) %115, i16 6
  %122 = load ptr addrspace(1), ptr addrspace(1) %121, !tbaa !2
  %123 = addrspacecast ptr %19 to ptr addrspace(1)
  store i16 8, ptr %5, !tbaa !2
  %124 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 8, ptr %124, !tbaa !2
  %125 = getelementptr inbounds i8, ptr %5, i16 4
  store i16 64, ptr %125, !tbaa !2
  %126 = getelementptr inbounds i8, ptr %5, i16 6
  store ptr addrspace(1) %123, ptr %126, !tbaa !2
  %127 = addrspacecast ptr %5 to ptr addrspace(1)
  %128 = load i16, ptr addrspace(1) %127, !tbaa !2
  %129 = getelementptr i8, ptr addrspace(1) %127, i16 2
  %130 = load i16, ptr addrspace(1) %129, !tbaa !2
  %131 = getelementptr i8, ptr addrspace(1) %127, i16 4
  %132 = load i16, ptr addrspace(1) %131, !tbaa !2
  %133 = getelementptr i8, ptr addrspace(1) %127, i16 6
  %134 = load ptr addrspace(1), ptr addrspace(1) %133, !tbaa !2
  call cc 1005 addrspace(1) void @multiply(i16 %104, i16 %106, i16 %108, ptr addrspace(1) %110, i16 %116, i16 %118, i16 %120, ptr addrspace(1) %122, i16 %128, i16 %130, i16 %132, ptr addrspace(1) %134)
  store i32 0, ptr %4, !tbaa !2
  store i16 0, ptr %3, !tbaa !2
  store i16 8, ptr %2, !tbaa !2
  br label %b44

b30:
  %135 = load i16, ptr %9, !tbaa !2
  %136 = load i16, ptr %8, !tbaa !2
  %137 = icmp slt i16 %135, %136
  br i1 %137, label %b31, label %b33

b31:
  %138 = load i16, ptr %11, !tbaa !2
  %139 = load i16, ptr %9, !tbaa !2
  %140 = icmp ult i16 %138, 8
  br i1 %140, label %b35, label %b34, !prof !16

b32:
  %141 = load i16, ptr %9, !tbaa !2
  %142 = add nsw i16 %141, 1
  store i16 %142, ptr %9, !tbaa !2
  br label %b30

b33:
  br label %b28

b34:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b35:
  %143 = icmp ult i16 %139, 8
  br i1 %143, label %b36, label %b34, !prof !16

b36:
  %144 = load i16, ptr %11, !tbaa !2
  %145 = mul i16 %144, 3
  %146 = load i16, ptr %9, !tbaa !2
  %147 = add i16 %145, %146
  %148 = add i16 %147, 1
  %149 = load i16, ptr %39, !tbaa !2
  %150 = add i16 %148, %149
  %151 = sext i16 %150 to i32
  %152 = shl i32 %151, 8
  %153 = sext i32 %152 to i64
  %154 = shl i64 %153, 8
  %155 = sdiv i64 %154, 1024
  %156 = trunc i64 %155 to i32
  %157 = sub i16 %138, 0
  %158 = sub i16 %139, 0
  %159 = mul i16 %157, 8
  %160 = add i16 %159, %158
  %161 = getelementptr inbounds i32, ptr %37, i16 %160
  store i32 %156, ptr %161, !tbaa !2
  %162 = load i16, ptr %11, !tbaa !2
  %163 = load i16, ptr %9, !tbaa !2
  %164 = icmp eq i16 %162, %163
  br i1 %164, label %b37, label %b38

b37:
  %165 = load i16, ptr %11, !tbaa !2
  %166 = load i16, ptr %9, !tbaa !2
  %167 = icmp ult i16 %165, 8
  br i1 %167, label %b40, label %b34, !prof !16

b38:
  %168 = load i16, ptr %11, !tbaa !2
  %169 = load i16, ptr %9, !tbaa !2
  %170 = icmp ult i16 %168, 8
  br i1 %170, label %b42, label %b34, !prof !16

b39:
  br label %b32

b40:
  %171 = icmp ult i16 %166, 8
  br i1 %171, label %b41, label %b34, !prof !16

b41:
  %172 = sub i16 %165, 0
  %173 = sub i16 %166, 0
  %174 = mul i16 %172, 8
  %175 = add i16 %174, %173
  %176 = getelementptr inbounds i32, ptr %28, i16 %175
  store i32 512, ptr %176, !tbaa !2
  br label %b39

b42:
  %177 = icmp ult i16 %169, 8
  br i1 %177, label %b43, label %b34, !prof !16

b43:
  %178 = load i16, ptr %11, !tbaa !2
  %179 = load i16, ptr %9, !tbaa !2
  %180 = add i16 %178, %179
  %181 = srem i16 %180, 3
  %182 = sext i16 %181 to i32
  %183 = shl i32 %182, 8
  %184 = sext i32 %183 to i64
  %185 = shl i64 %184, 8
  %186 = sdiv i64 %185, 512
  %187 = trunc i64 %186 to i32
  %188 = sub i16 %168, 0
  %189 = sub i16 %169, 0
  %190 = mul i16 %188, 8
  %191 = add i16 %190, %189
  %192 = getelementptr inbounds i32, ptr %28, i16 %191
  store i32 %187, ptr %192, !tbaa !2
  br label %b39

b44:
  %193 = load i16, ptr %3, !tbaa !2
  %194 = load i16, ptr %2, !tbaa !2
  %195 = icmp slt i16 %193, %194
  br i1 %195, label %b45, label %b47

b45:
  store i16 0, ptr %1, !tbaa !2
  store i16 8, ptr %0, !tbaa !2
  br label %b48

b46:
  %196 = load i16, ptr %3, !tbaa !2
  %197 = add nsw i16 %196, 1
  store i16 %197, ptr %3, !tbaa !2
  br label %b44

b47:
  %198 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %198)
  %199 = load i32, ptr %4, !tbaa !2
  call cc 1005 addrspace(1) void @N$PQ4(i32 %199, i8 zeroext 8)
  call cc 1005 addrspace(1) void @N$PN()
  ret i16 0

b48:
  %200 = load i16, ptr %1, !tbaa !2
  %201 = load i16, ptr %0, !tbaa !2
  %202 = icmp slt i16 %200, %201
  br i1 %202, label %b49, label %b51

b49:
  %203 = load i32, ptr %4, !tbaa !2
  %204 = load i16, ptr %3, !tbaa !2
  %205 = load i16, ptr %1, !tbaa !2
  %206 = icmp ult i16 %204, 8
  br i1 %206, label %b52, label %b34, !prof !16

b50:
  %207 = load i16, ptr %1, !tbaa !2
  %208 = add nsw i16 %207, 1
  store i16 %208, ptr %1, !tbaa !2
  br label %b48

b51:
  br label %b46

b52:
  %209 = icmp ult i16 %205, 8
  br i1 %209, label %b53, label %b34, !prof !16

b53:
  %210 = sub i16 %204, 0
  %211 = sub i16 %205, 0
  %212 = mul i16 %210, 8
  %213 = add i16 %212, %211
  %214 = getelementptr inbounds i32, ptr %19, i16 %213
  %215 = load i32, ptr %214, !tbaa !2
  %216 = load i16, ptr %3, !tbaa !2
  %217 = mul i16 %216, 8
  %218 = load i16, ptr %1, !tbaa !2
  %219 = add i16 %217, %218
  %220 = add i16 %219, 1
  %221 = sext i16 %220 to i32
  %222 = shl i32 %221, 8
  %223 = call i32 @llvm.smul.fix.i32(i32 %215, i32 %222, i32 8)
  %224 = add i32 %203, %223
  store i32 %224, ptr %4, !tbaa !2
  br label %b50
}

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare i32 @llvm.smul.fix.i32(i32, i32, i32 immarg) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i32 @llvm.sdiv.fix.i32(i32, i32, i32 immarg) nocallback nofree nosync nounwind willreturn memory(none)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PQ4(i32, i8) addrspace(1) memory(inaccessiblemem: readwrite)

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
!9 = !{i16 0, i16 16384}
!10 = !{i16 0, i16 16384}
!11 = !{i16 0, i16 16384}
!12 = !{i16 0, i16 16384}
!13 = !{i16 0, i16 16384}
!14 = !{i16 0, i16 16384}
!15 = !{!"branch_weights", i32 1, i32 1048575}
!16 = !{!"branch_weights", i32 1048575, i32 1}
