target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [14 x i8] c"\08\00\07\00\07\00closed \00"
@$str2 = internal constant [35 x i8] c"\08\00\1C\00\1C\0012 15 x 11 30 28 err 27 9 10\00"
@$str3 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str4 = internal constant [15 x i8] c"\08\00\08\00\08\00skipped \00"
@$str5 = internal constant [11 x i8] c"\08\00\04\00\04\00feed\00"
@$str6 = internal constant [12 x i8] c"\08\00\05\00\05\00mean \00"
@$str7 = internal constant [12 x i8] c"\08\00\05\00\05\00alarm\00"
@$str8 = internal constant [16 x i8] c"\08\00\09\00\09\00alarm at \00"
@$str9 = internal constant [11 x i8] c"\08\00\04\00\04\00done\00"

define internal cc 1005 void @Source.drop(ptr addrspace(1) nonnull dereferenceable(2) noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = getelementptr i8, ptr @$str1, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %1)
  %2 = load ptr, ptr addrspace(1) %0
  call cc 1005 addrspace(1) void @N$PS(ptr %2)
  call cc 1005 addrspace(1) void @N$PN()
  ret void
}

define internal cc 1005 i32 @number(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca [8 x i8]
  %6 = alloca [4 x i8]
  store i16 %0, ptr %5, !tbaa !2
  %7 = getelementptr inbounds i8, ptr %5, i16 2
  store i16 %1, ptr %7, !tbaa !2
  %8 = getelementptr inbounds i8, ptr %5, i16 4
  store ptr addrspace(1) %2, ptr %8, !tbaa !2
  %9 = addrspacecast ptr %5 to ptr addrspace(1)
  store i16 0, ptr %4, !tbaa !2
  %10 = load i16, ptr addrspace(1) %9
  store i16 0, ptr %3, !tbaa !2
  br label %b2

b2:
  %11 = load i16, ptr %3, !tbaa !2
  %12 = icmp ult i16 %11, %10
  br i1 %12, label %b3, label %b5

b3:
  %13 = getelementptr i8, ptr addrspace(1) %9, i16 4
  %14 = load ptr addrspace(1), ptr addrspace(1) %13, !tbaa !2
  %15 = getelementptr inbounds i8, ptr addrspace(1) %14, i16 %11
  %16 = load i8, ptr addrspace(1) %15
  %17 = icmp ult i8 %16, 48
  br i1 %17, label %b6, label %b9

b4:
  %18 = load i16, ptr %3, !tbaa !2
  %19 = add i16 %18, 1
  store i16 %19, ptr %3, !tbaa !2
  br label %b2

b5:
  %20 = load i16, ptr %4, !tbaa !2
  store i16 0, ptr %6, !tbaa !2
  %21 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %20, ptr %21, !tbaa !2
  %22 = addrspacecast ptr %6 to ptr addrspace(1)
  %23 = load i32, ptr addrspace(1) %22, !tbaa !2
  ret i32 %23

b6:
  store i32 1, ptr %6, !tbaa !2
  %24 = addrspacecast ptr %6 to ptr addrspace(1)
  %25 = load i32, ptr addrspace(1) %24, !tbaa !2
  ret i32 %25

b7:
  br label %b8

b8:
  %26 = load i16, ptr %4, !tbaa !2
  %27 = mul i16 %26, 10
  %28 = load i8, ptr addrspace(1) %15
  %29 = zext i8 %28 to i16
  %30 = add i16 %27, %29
  %31 = sub i16 %30, 48
  store i16 %31, ptr %4, !tbaa !2
  br label %b4

b9:
  %32 = load i8, ptr addrspace(1) %15
  %33 = icmp ugt i8 %32, 57
  br i1 %33, label %b6, label %b7
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca [4 x i8]
  %2 = alloca i8
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca [54 x i8]
  %6 = alloca i8
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca [8 x i8]
  %10 = alloca [54 x i8]
  %11 = alloca i16
  %12 = alloca [4 x i8]
  %13 = alloca i8
  %14 = alloca i16
  %15 = alloca i16
  %16 = alloca [54 x i8]
  %17 = alloca i8
  %18 = alloca i16
  %19 = alloca i16
  %20 = alloca [8 x i8]
  %21 = alloca [54 x i8]
  %22 = alloca ptr
  %23 = getelementptr i8, ptr @$str2, i16 6
  store ptr %23, ptr %22, !tbaa !2
  %24 = getelementptr i8, ptr @$str5, i16 6
  %25 = load ptr, ptr %22, !tbaa !2
  %26 = getelementptr i8, ptr %25, i16 -4
  %27 = load i16, ptr %26
  %28 = addrspacecast ptr %25 to ptr addrspace(1)
  store i16 %27, ptr %20, !tbaa !2
  %29 = getelementptr inbounds i8, ptr %20, i16 2
  store i16 %27, ptr %29, !tbaa !2
  %30 = getelementptr inbounds i8, ptr %20, i16 4
  store ptr addrspace(1) %28, ptr %30, !tbaa !2
  %31 = addrspacecast ptr %20 to ptr addrspace(1)
  %32 = getelementptr inbounds i8, ptr %21, i16 8
  %33 = addrspacecast ptr %32 to ptr addrspace(1)
  %34 = load i16, ptr addrspace(1) %31, !tbaa !2
  store i16 %34, ptr addrspace(1) %33
  %35 = getelementptr i8, ptr addrspace(1) %31, i16 2
  %36 = load i16, ptr addrspace(1) %35, !tbaa !2
  %37 = getelementptr i8, ptr addrspace(1) %33, i16 2
  store i16 %36, ptr addrspace(1) %37
  %38 = getelementptr i8, ptr addrspace(1) %31, i16 4
  %39 = load ptr addrspace(1), ptr addrspace(1) %38, !tbaa !2
  %40 = getelementptr i8, ptr addrspace(1) %33, i16 4
  store ptr addrspace(1) %39, ptr addrspace(1) %40
  store i16 0, ptr %21, !tbaa !2
  %41 = getelementptr inbounds i8, ptr %21, i16 2
  store i16 0, ptr %41, !tbaa !2
  %42 = getelementptr inbounds i8, ptr %21, i16 4
  store i16 0, ptr %42, !tbaa !2
  %43 = getelementptr inbounds i8, ptr %21, i16 6
  store ptr %24, ptr %43, !tbaa !2
  %44 = getelementptr inbounds i8, ptr %21, i16 16
  store ptr null, ptr %44, !tbaa !2
  %45 = getelementptr inbounds i8, ptr %21, i16 18
  store i16 0, ptr %45, !tbaa !2
  %46 = getelementptr inbounds i8, ptr %21, i16 20
  store i16 0, ptr %46, !tbaa !2
  %47 = getelementptr inbounds i8, ptr %21, i16 22
  store i16 0, ptr %47, !tbaa !2
  %48 = getelementptr inbounds i8, ptr %21, i16 24
  store ptr addrspace(1) null, ptr %48, !tbaa !2
  %49 = getelementptr inbounds i8, ptr %21, i16 28
  store ptr null, ptr %49, !tbaa !2
  %50 = getelementptr inbounds i8, ptr %21, i16 30
  store i16 0, ptr %50, !tbaa !2
  %51 = getelementptr inbounds i8, ptr %21, i16 32
  store ptr null, ptr %51, !tbaa !2
  %52 = getelementptr inbounds i8, ptr %21, i16 34
  store i8 0, ptr %52, !tbaa !2
  %53 = getelementptr inbounds i8, ptr %21, i16 36
  store ptr null, ptr %53, !tbaa !2
  %54 = getelementptr inbounds i8, ptr %21, i16 38
  store i16 0, ptr %54, !tbaa !2
  %55 = getelementptr inbounds i8, ptr %21, i16 40
  store i8 1, ptr %55, !tbaa !2
  %56 = getelementptr inbounds i8, ptr %21, i16 42
  %57 = addrspacecast ptr %56 to ptr addrspace(1)
  store i16 0, ptr %19, !tbaa !2
  store i16 3, ptr %18, !tbaa !2
  br label %b2

b2:
  %58 = load i16, ptr %19, !tbaa !2
  %59 = load i16, ptr %18, !tbaa !2
  %60 = icmp slt i16 %58, %59
  br i1 %60, label %b3, label %b5

b3:
  %61 = load i16, ptr %19, !tbaa !2
  %62 = mul i16 %61, 2
  %63 = getelementptr inbounds i8, ptr addrspace(1) %57, i16 %62
  store i16 0, ptr addrspace(1) %63
  br label %b4

b4:
  %64 = load i16, ptr %19, !tbaa !2
  %65 = add nsw i16 %64, 1
  store i16 %65, ptr %19, !tbaa !2
  br label %b2

b5:
  %66 = getelementptr inbounds i8, ptr %21, i16 48
  store i16 0, ptr %66, !tbaa !2
  %67 = getelementptr inbounds i8, ptr %21, i16 50
  store i16 0, ptr %67, !tbaa !2
  %68 = getelementptr inbounds i8, ptr %21, i16 52
  store i8 1, ptr %68, !tbaa !2
  store i8 1, ptr %17, !tbaa !2
  store i8 0, ptr %17, !tbaa !2
  call void @llvm.memcpy.p0.p0.i16(ptr %16, ptr %21, i16 54, i1 false)
  store i16 0, ptr %21, !tbaa !2
  %69 = getelementptr inbounds i8, ptr %21, i16 2
  store i16 0, ptr %69, !tbaa !2
  %70 = getelementptr inbounds i8, ptr %21, i16 4
  store i16 0, ptr %70, !tbaa !2
  %71 = getelementptr inbounds i8, ptr %21, i16 6
  store ptr null, ptr %71, !tbaa !2
  %72 = getelementptr inbounds i8, ptr %21, i16 8
  store i16 0, ptr %72, !tbaa !2
  %73 = getelementptr inbounds i8, ptr %21, i16 10
  store i16 0, ptr %73, !tbaa !2
  %74 = getelementptr inbounds i8, ptr %21, i16 12
  store ptr addrspace(1) null, ptr %74, !tbaa !2
  %75 = getelementptr inbounds i8, ptr %21, i16 16
  store ptr null, ptr %75, !tbaa !2
  %76 = getelementptr inbounds i8, ptr %21, i16 18
  store i16 0, ptr %76, !tbaa !2
  %77 = getelementptr inbounds i8, ptr %21, i16 20
  store i16 0, ptr %77, !tbaa !2
  %78 = getelementptr inbounds i8, ptr %21, i16 22
  store i16 0, ptr %78, !tbaa !2
  %79 = getelementptr inbounds i8, ptr %21, i16 24
  store ptr addrspace(1) null, ptr %79, !tbaa !2
  %80 = getelementptr inbounds i8, ptr %21, i16 28
  store ptr null, ptr %80, !tbaa !2
  %81 = getelementptr inbounds i8, ptr %21, i16 30
  store i16 0, ptr %81, !tbaa !2
  %82 = getelementptr inbounds i8, ptr %21, i16 32
  store ptr null, ptr %82, !tbaa !2
  %83 = getelementptr inbounds i8, ptr %21, i16 34
  store i8 0, ptr %83, !tbaa !2
  %84 = getelementptr inbounds i8, ptr %21, i16 36
  store ptr null, ptr %84, !tbaa !2
  %85 = getelementptr inbounds i8, ptr %21, i16 38
  store i16 0, ptr %85, !tbaa !2
  %86 = getelementptr inbounds i8, ptr %21, i16 40
  store i8 0, ptr %86, !tbaa !2
  %87 = getelementptr inbounds i8, ptr %21, i16 42
  %88 = addrspacecast ptr %87 to ptr addrspace(1)
  store i16 0, ptr %15, !tbaa !2
  store i16 3, ptr %14, !tbaa !2
  br label %b6

b6:
  %89 = load i16, ptr %15, !tbaa !2
  %90 = load i16, ptr %14, !tbaa !2
  %91 = icmp slt i16 %89, %90
  br i1 %91, label %b7, label %b9

b7:
  %92 = load i16, ptr %15, !tbaa !2
  %93 = mul i16 %92, 2
  %94 = getelementptr inbounds i8, ptr addrspace(1) %88, i16 %93
  store i16 0, ptr addrspace(1) %94
  br label %b8

b8:
  %95 = load i16, ptr %15, !tbaa !2
  %96 = add nsw i16 %95, 1
  store i16 %96, ptr %15, !tbaa !2
  br label %b6

b9:
  %97 = getelementptr inbounds i8, ptr %21, i16 48
  store i16 0, ptr %97, !tbaa !2
  %98 = getelementptr inbounds i8, ptr %21, i16 50
  store i16 0, ptr %98, !tbaa !2
  %99 = getelementptr inbounds i8, ptr %21, i16 52
  store i8 0, ptr %99, !tbaa !2
  store i8 1, ptr %13, !tbaa !2
  br label %b10

b10:
  br label %b11

b11:
  %100 = addrspacecast ptr %16 to ptr addrspace(1)
  %101 = call cc 1005 addrspace(1) i32 @$state3.next(ptr addrspace(1) %100)
  %102 = addrspacecast ptr %12 to ptr addrspace(1)
  store i32 %101, ptr addrspace(1) %102, !tbaa !2
  %103 = load i8, ptr %12, !tbaa !2, !range !34
  %104 = icmp eq i8 %103, 0
  br i1 %104, label %b15, label %b14

b12:
  %105 = load i8, ptr %13, !tbaa !2, !range !9
  %106 = icmp ne i8 %105, 0
  br i1 %106, label %b18, label %b17

b13:
  br label %b10

b14:
  br label %b12

b15:
  %107 = getelementptr inbounds i8, ptr %12, i16 2
  %108 = load i16, ptr %107, !tbaa !2
  %109 = getelementptr inbounds i8, ptr %12, i16 2
  %110 = load i16, ptr %109, !tbaa !2
  store i16 %110, ptr %11, !tbaa !2
  %111 = getelementptr i8, ptr @$str6, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %111)
  %112 = load i16, ptr %11, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %112)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b13

b17:
  %113 = getelementptr i8, ptr @$str7, i16 6
  %114 = load ptr, ptr %22, !tbaa !2
  %115 = getelementptr i8, ptr %114, i16 -4
  %116 = load i16, ptr %115
  %117 = addrspacecast ptr %114 to ptr addrspace(1)
  store i16 %116, ptr %9, !tbaa !2
  %118 = getelementptr inbounds i8, ptr %9, i16 2
  store i16 %116, ptr %118, !tbaa !2
  %119 = getelementptr inbounds i8, ptr %9, i16 4
  store ptr addrspace(1) %117, ptr %119, !tbaa !2
  %120 = addrspacecast ptr %9 to ptr addrspace(1)
  %121 = getelementptr inbounds i8, ptr %10, i16 8
  %122 = addrspacecast ptr %121 to ptr addrspace(1)
  %123 = load i16, ptr addrspace(1) %120, !tbaa !2
  store i16 %123, ptr addrspace(1) %122
  %124 = getelementptr i8, ptr addrspace(1) %120, i16 2
  %125 = load i16, ptr addrspace(1) %124, !tbaa !2
  %126 = getelementptr i8, ptr addrspace(1) %122, i16 2
  store i16 %125, ptr addrspace(1) %126
  %127 = getelementptr i8, ptr addrspace(1) %120, i16 4
  %128 = load ptr addrspace(1), ptr addrspace(1) %127, !tbaa !2
  %129 = getelementptr i8, ptr addrspace(1) %122, i16 4
  store ptr addrspace(1) %128, ptr addrspace(1) %129
  store i16 0, ptr %10, !tbaa !2
  %130 = getelementptr inbounds i8, ptr %10, i16 2
  store i16 0, ptr %130, !tbaa !2
  %131 = getelementptr inbounds i8, ptr %10, i16 4
  store i16 0, ptr %131, !tbaa !2
  %132 = getelementptr inbounds i8, ptr %10, i16 6
  store ptr %113, ptr %132, !tbaa !2
  %133 = getelementptr inbounds i8, ptr %10, i16 16
  store ptr null, ptr %133, !tbaa !2
  %134 = getelementptr inbounds i8, ptr %10, i16 18
  store i16 0, ptr %134, !tbaa !2
  %135 = getelementptr inbounds i8, ptr %10, i16 20
  store i16 0, ptr %135, !tbaa !2
  %136 = getelementptr inbounds i8, ptr %10, i16 22
  store i16 0, ptr %136, !tbaa !2
  %137 = getelementptr inbounds i8, ptr %10, i16 24
  store ptr addrspace(1) null, ptr %137, !tbaa !2
  %138 = getelementptr inbounds i8, ptr %10, i16 28
  store ptr null, ptr %138, !tbaa !2
  %139 = getelementptr inbounds i8, ptr %10, i16 30
  store i16 0, ptr %139, !tbaa !2
  %140 = getelementptr inbounds i8, ptr %10, i16 32
  store ptr null, ptr %140, !tbaa !2
  %141 = getelementptr inbounds i8, ptr %10, i16 34
  store i8 0, ptr %141, !tbaa !2
  %142 = getelementptr inbounds i8, ptr %10, i16 36
  store ptr null, ptr %142, !tbaa !2
  %143 = getelementptr inbounds i8, ptr %10, i16 38
  store i16 0, ptr %143, !tbaa !2
  %144 = getelementptr inbounds i8, ptr %10, i16 40
  store i8 1, ptr %144, !tbaa !2
  %145 = getelementptr inbounds i8, ptr %10, i16 42
  %146 = addrspacecast ptr %145 to ptr addrspace(1)
  store i16 0, ptr %8, !tbaa !2
  store i16 3, ptr %7, !tbaa !2
  br label %b25

b18:
  %147 = getelementptr inbounds i8, ptr %16, i16 52
  %148 = load i8, ptr %147, !tbaa !2, !range !10
  %149 = icmp ne i8 %148, 0
  br i1 %149, label %b20, label %b19

b19:
  br label %b17

b20:
  %150 = getelementptr inbounds i8, ptr %16, i16 36
  %151 = load ptr, ptr %150, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %151)
  %152 = getelementptr inbounds i8, ptr %16, i16 40
  %153 = load i8, ptr %152, !tbaa !2, !range !11
  %154 = icmp ne i8 %153, 0
  br i1 %154, label %b22, label %b21

b21:
  br label %b19

b22:
  %155 = getelementptr inbounds i8, ptr %16, i16 6
  %156 = load ptr, ptr %155, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %156)
  %157 = getelementptr inbounds i8, ptr %16, i16 34
  %158 = load i8, ptr %157, !tbaa !2, !range !12
  %159 = icmp ne i8 %158, 0
  br i1 %159, label %b24, label %b23

b23:
  %160 = getelementptr inbounds i8, ptr %16, i16 28
  %161 = load ptr, ptr %160, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %161)
  %162 = getelementptr inbounds i8, ptr %16, i16 32
  %163 = load ptr, ptr %162, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %163)
  br label %b21

b24:
  %164 = getelementptr inbounds i8, ptr %16, i16 16
  %165 = addrspacecast ptr %164 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Source.drop(ptr addrspace(1) %165)
  %166 = getelementptr inbounds i8, ptr %16, i16 16
  %167 = load ptr, ptr %166, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %167)
  br label %b23

b25:
  %168 = load i16, ptr %8, !tbaa !2
  %169 = load i16, ptr %7, !tbaa !2
  %170 = icmp slt i16 %168, %169
  br i1 %170, label %b26, label %b28

b26:
  %171 = load i16, ptr %8, !tbaa !2
  %172 = mul i16 %171, 2
  %173 = getelementptr inbounds i8, ptr addrspace(1) %146, i16 %172
  store i16 0, ptr addrspace(1) %173
  br label %b27

b27:
  %174 = load i16, ptr %8, !tbaa !2
  %175 = add nsw i16 %174, 1
  store i16 %175, ptr %8, !tbaa !2
  br label %b25

b28:
  %176 = getelementptr inbounds i8, ptr %10, i16 48
  store i16 0, ptr %176, !tbaa !2
  %177 = getelementptr inbounds i8, ptr %10, i16 50
  store i16 0, ptr %177, !tbaa !2
  %178 = getelementptr inbounds i8, ptr %10, i16 52
  store i8 1, ptr %178, !tbaa !2
  store i8 1, ptr %6, !tbaa !2
  store i8 0, ptr %6, !tbaa !2
  call void @llvm.memcpy.p0.p0.i16(ptr %5, ptr %10, i16 54, i1 false)
  store i16 0, ptr %10, !tbaa !2
  %179 = getelementptr inbounds i8, ptr %10, i16 2
  store i16 0, ptr %179, !tbaa !2
  %180 = getelementptr inbounds i8, ptr %10, i16 4
  store i16 0, ptr %180, !tbaa !2
  %181 = getelementptr inbounds i8, ptr %10, i16 6
  store ptr null, ptr %181, !tbaa !2
  %182 = getelementptr inbounds i8, ptr %10, i16 8
  store i16 0, ptr %182, !tbaa !2
  %183 = getelementptr inbounds i8, ptr %10, i16 10
  store i16 0, ptr %183, !tbaa !2
  %184 = getelementptr inbounds i8, ptr %10, i16 12
  store ptr addrspace(1) null, ptr %184, !tbaa !2
  %185 = getelementptr inbounds i8, ptr %10, i16 16
  store ptr null, ptr %185, !tbaa !2
  %186 = getelementptr inbounds i8, ptr %10, i16 18
  store i16 0, ptr %186, !tbaa !2
  %187 = getelementptr inbounds i8, ptr %10, i16 20
  store i16 0, ptr %187, !tbaa !2
  %188 = getelementptr inbounds i8, ptr %10, i16 22
  store i16 0, ptr %188, !tbaa !2
  %189 = getelementptr inbounds i8, ptr %10, i16 24
  store ptr addrspace(1) null, ptr %189, !tbaa !2
  %190 = getelementptr inbounds i8, ptr %10, i16 28
  store ptr null, ptr %190, !tbaa !2
  %191 = getelementptr inbounds i8, ptr %10, i16 30
  store i16 0, ptr %191, !tbaa !2
  %192 = getelementptr inbounds i8, ptr %10, i16 32
  store ptr null, ptr %192, !tbaa !2
  %193 = getelementptr inbounds i8, ptr %10, i16 34
  store i8 0, ptr %193, !tbaa !2
  %194 = getelementptr inbounds i8, ptr %10, i16 36
  store ptr null, ptr %194, !tbaa !2
  %195 = getelementptr inbounds i8, ptr %10, i16 38
  store i16 0, ptr %195, !tbaa !2
  %196 = getelementptr inbounds i8, ptr %10, i16 40
  store i8 0, ptr %196, !tbaa !2
  %197 = getelementptr inbounds i8, ptr %10, i16 42
  %198 = addrspacecast ptr %197 to ptr addrspace(1)
  store i16 0, ptr %4, !tbaa !2
  store i16 3, ptr %3, !tbaa !2
  br label %b29

b29:
  %199 = load i16, ptr %4, !tbaa !2
  %200 = load i16, ptr %3, !tbaa !2
  %201 = icmp slt i16 %199, %200
  br i1 %201, label %b30, label %b32

b30:
  %202 = load i16, ptr %4, !tbaa !2
  %203 = mul i16 %202, 2
  %204 = getelementptr inbounds i8, ptr addrspace(1) %198, i16 %203
  store i16 0, ptr addrspace(1) %204
  br label %b31

b31:
  %205 = load i16, ptr %4, !tbaa !2
  %206 = add nsw i16 %205, 1
  store i16 %206, ptr %4, !tbaa !2
  br label %b29

b32:
  %207 = getelementptr inbounds i8, ptr %10, i16 48
  store i16 0, ptr %207, !tbaa !2
  %208 = getelementptr inbounds i8, ptr %10, i16 50
  store i16 0, ptr %208, !tbaa !2
  %209 = getelementptr inbounds i8, ptr %10, i16 52
  store i8 0, ptr %209, !tbaa !2
  store i8 1, ptr %2, !tbaa !2
  br label %b33

b33:
  br label %b34

b34:
  %210 = addrspacecast ptr %5 to ptr addrspace(1)
  %211 = call cc 1005 addrspace(1) i32 @$state3.next(ptr addrspace(1) %210)
  %212 = addrspacecast ptr %1 to ptr addrspace(1)
  store i32 %211, ptr addrspace(1) %212, !tbaa !2
  %213 = load i8, ptr %1, !tbaa !2, !range !34
  %214 = icmp eq i8 %213, 0
  br i1 %214, label %b38, label %b37

b35:
  %215 = load i8, ptr %2, !tbaa !2, !range !13
  %216 = icmp ne i8 %215, 0
  br i1 %216, label %b44, label %b43

b36:
  br label %b33

b37:
  br label %b35

b38:
  %217 = getelementptr inbounds i8, ptr %1, i16 2
  %218 = load i16, ptr %217, !tbaa !2
  %219 = getelementptr inbounds i8, ptr %1, i16 2
  %220 = load i16, ptr %219, !tbaa !2
  store i16 %220, ptr %0, !tbaa !2
  %221 = load i16, ptr %0, !tbaa !2
  %222 = icmp sgt i16 %221, 20
  br i1 %222, label %b39, label %b40

b39:
  %223 = getelementptr i8, ptr @$str8, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %223)
  %224 = load i16, ptr %0, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %224)
  call cc 1005 addrspace(1) void @N$PN()
  br label %b35

b40:
  br label %b41

b41:
  br label %b36

b43:
  %225 = getelementptr i8, ptr @$str9, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %225)
  call cc 1005 addrspace(1) void @N$PN()
  %226 = load i8, ptr %6, !tbaa !2, !range !14
  %227 = icmp ne i8 %226, 0
  br i1 %227, label %b52, label %b51

b44:
  %228 = getelementptr inbounds i8, ptr %5, i16 52
  %229 = load i8, ptr %228, !tbaa !2, !range !15
  %230 = icmp ne i8 %229, 0
  br i1 %230, label %b46, label %b45

b45:
  br label %b43

b46:
  %231 = getelementptr inbounds i8, ptr %5, i16 36
  %232 = load ptr, ptr %231, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %232)
  %233 = getelementptr inbounds i8, ptr %5, i16 40
  %234 = load i8, ptr %233, !tbaa !2, !range !16
  %235 = icmp ne i8 %234, 0
  br i1 %235, label %b48, label %b47

b47:
  br label %b45

b48:
  %236 = getelementptr inbounds i8, ptr %5, i16 6
  %237 = load ptr, ptr %236, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %237)
  %238 = getelementptr inbounds i8, ptr %5, i16 34
  %239 = load i8, ptr %238, !tbaa !2, !range !17
  %240 = icmp ne i8 %239, 0
  br i1 %240, label %b50, label %b49

b49:
  %241 = getelementptr inbounds i8, ptr %5, i16 28
  %242 = load ptr, ptr %241, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %242)
  %243 = getelementptr inbounds i8, ptr %5, i16 32
  %244 = load ptr, ptr %243, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %244)
  br label %b47

b50:
  %245 = getelementptr inbounds i8, ptr %5, i16 16
  %246 = addrspacecast ptr %245 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Source.drop(ptr addrspace(1) %246)
  %247 = getelementptr inbounds i8, ptr %5, i16 16
  %248 = load ptr, ptr %247, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %248)
  br label %b49

b51:
  %249 = load i8, ptr %17, !tbaa !2, !range !18
  %250 = icmp ne i8 %249, 0
  br i1 %250, label %b60, label %b59

b52:
  %251 = getelementptr inbounds i8, ptr %10, i16 52
  %252 = load i8, ptr %251, !tbaa !2, !range !19
  %253 = icmp ne i8 %252, 0
  br i1 %253, label %b54, label %b53

b53:
  br label %b51

b54:
  %254 = getelementptr inbounds i8, ptr %10, i16 36
  %255 = load ptr, ptr %254, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %255)
  %256 = getelementptr inbounds i8, ptr %10, i16 40
  %257 = load i8, ptr %256, !tbaa !2, !range !20
  %258 = icmp ne i8 %257, 0
  br i1 %258, label %b56, label %b55

b55:
  br label %b53

b56:
  %259 = getelementptr inbounds i8, ptr %10, i16 6
  %260 = load ptr, ptr %259, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %260)
  %261 = getelementptr inbounds i8, ptr %10, i16 34
  %262 = load i8, ptr %261, !tbaa !2, !range !21
  %263 = icmp ne i8 %262, 0
  br i1 %263, label %b58, label %b57

b57:
  %264 = getelementptr inbounds i8, ptr %10, i16 28
  %265 = load ptr, ptr %264, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %265)
  %266 = getelementptr inbounds i8, ptr %10, i16 32
  %267 = load ptr, ptr %266, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %267)
  br label %b55

b58:
  %268 = getelementptr inbounds i8, ptr %10, i16 16
  %269 = addrspacecast ptr %268 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Source.drop(ptr addrspace(1) %269)
  %270 = getelementptr inbounds i8, ptr %10, i16 16
  %271 = load ptr, ptr %270, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %271)
  br label %b57

b59:
  ret i16 0

b60:
  %272 = getelementptr inbounds i8, ptr %21, i16 52
  %273 = load i8, ptr %272, !tbaa !2, !range !22
  %274 = icmp ne i8 %273, 0
  br i1 %274, label %b62, label %b61

b61:
  br label %b59

b62:
  %275 = getelementptr inbounds i8, ptr %21, i16 36
  %276 = load ptr, ptr %275, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %276)
  %277 = getelementptr inbounds i8, ptr %21, i16 40
  %278 = load i8, ptr %277, !tbaa !2, !range !23
  %279 = icmp ne i8 %278, 0
  br i1 %279, label %b64, label %b63

b63:
  br label %b61

b64:
  %280 = getelementptr inbounds i8, ptr %21, i16 6
  %281 = load ptr, ptr %280, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %281)
  %282 = getelementptr inbounds i8, ptr %21, i16 34
  %283 = load i8, ptr %282, !tbaa !2, !range !24
  %284 = icmp ne i8 %283, 0
  br i1 %284, label %b66, label %b65

b65:
  %285 = getelementptr inbounds i8, ptr %21, i16 28
  %286 = load ptr, ptr %285, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %286)
  %287 = getelementptr inbounds i8, ptr %21, i16 32
  %288 = load ptr, ptr %287, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %288)
  br label %b63

b66:
  %289 = getelementptr inbounds i8, ptr %21, i16 16
  %290 = addrspacecast ptr %289 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Source.drop(ptr addrspace(1) %290)
  %291 = getelementptr inbounds i8, ptr %21, i16 16
  %292 = load ptr, ptr %291, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %292)
  br label %b65
}

define internal cc 1005 i32 @$state3.next(ptr addrspace(1) nonnull dereferenceable(54) noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i16
  %2 = alloca [4 x i8]
  %3 = alloca [4 x i8]
  br label %b2

b2:
  br label %b3

b3:
  %4 = load i16, ptr addrspace(1) %0
  %5 = icmp eq i16 %4, 0
  br i1 %5, label %b7, label %b6

b6:
  %6 = icmp eq i16 %4, 2
  br i1 %6, label %b9, label %b8

b7:
  %7 = getelementptr i8, ptr addrspace(1) %0, i16 42
  store i16 0, ptr addrspace(1) %7
  %8 = getelementptr i8, ptr addrspace(1) %0, i16 44
  store i16 0, ptr addrspace(1) %8
  %9 = getelementptr i8, ptr addrspace(1) %0, i16 46
  store i16 0, ptr addrspace(1) %9
  %10 = getelementptr i8, ptr addrspace(1) %0, i16 48
  store i16 0, ptr addrspace(1) %10
  store i16 2, ptr addrspace(1) %0
  br label %b2

b8:
  %11 = icmp eq i16 %4, 3
  br i1 %11, label %b15, label %b14

b9:
  %12 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %13 = call cc 1005 addrspace(1) i32 @$state2.next(ptr addrspace(1) %12)
  %14 = addrspacecast ptr %2 to ptr addrspace(1)
  store i32 %13, ptr addrspace(1) %14, !tbaa !2
  %15 = load i8, ptr %2, !tbaa !2, !range !35
  %16 = icmp eq i8 %15, 0
  br i1 %16, label %b12, label %b11

b11:
  store i16 4, ptr addrspace(1) %0
  br label %b2

b12:
  %17 = getelementptr inbounds i8, ptr %2, i16 2
  %18 = load i16, ptr %17, !tbaa !2
  %19 = getelementptr inbounds i8, ptr %2, i16 2
  %20 = load i16, ptr %19, !tbaa !2
  store i16 %20, ptr %1, !tbaa !2
  %21 = load i16, ptr %1, !tbaa !2
  %22 = getelementptr i8, ptr addrspace(1) %0, i16 50
  store i16 %21, ptr addrspace(1) %22
  store i16 3, ptr addrspace(1) %0
  br label %b2

b14:
  %23 = icmp eq i16 %4, 4
  br i1 %23, label %b22, label %b21

b15:
  %24 = getelementptr i8, ptr addrspace(1) %0, i16 42
  %25 = getelementptr i8, ptr addrspace(1) %0, i16 48
  %26 = load i16, ptr addrspace(1) %25
  %27 = urem i16 %26, 3
  %28 = icmp ult i16 %27, 3
  br i1 %28, label %b17, label %b16, !prof !33

b16:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b17:
  %29 = mul i16 %27, 2
  %30 = getelementptr inbounds i8, ptr addrspace(1) %24, i16 %29
  %31 = getelementptr i8, ptr addrspace(1) %0, i16 50
  %32 = load i16, ptr addrspace(1) %31
  store i16 %32, ptr addrspace(1) %30
  %33 = getelementptr i8, ptr addrspace(1) %0, i16 48
  %34 = load i16, ptr addrspace(1) %33
  %35 = add i16 %34, 1
  %36 = getelementptr i8, ptr addrspace(1) %0, i16 48
  store i16 %35, ptr addrspace(1) %36
  %37 = getelementptr i8, ptr addrspace(1) %0, i16 48
  %38 = load i16, ptr addrspace(1) %37
  %39 = icmp uge i16 %38, 3
  br i1 %39, label %b18, label %b19

b18:
  store i16 5, ptr addrspace(1) %0
  br label %b2

b19:
  store i16 6, ptr addrspace(1) %0
  br label %b2

b21:
  %40 = icmp eq i16 %4, 5
  br i1 %40, label %b30, label %b29

b22:
  %41 = getelementptr i8, ptr addrspace(1) %0, i16 52
  %42 = load i8, ptr addrspace(1) %41, !range !25
  %43 = icmp ne i8 %42, 0
  br i1 %43, label %b24, label %b23

b23:
  %44 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 0, ptr addrspace(1) %44
  %45 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store i16 0, ptr addrspace(1) %45
  %46 = getelementptr i8, ptr addrspace(1) %0, i16 6
  store ptr null, ptr addrspace(1) %46
  %47 = getelementptr i8, ptr addrspace(1) %0, i16 8
  store i16 0, ptr addrspace(1) %47
  %48 = getelementptr i8, ptr addrspace(1) %0, i16 10
  store i16 0, ptr addrspace(1) %48
  %49 = getelementptr i8, ptr addrspace(1) %0, i16 12
  store ptr addrspace(1) null, ptr addrspace(1) %49
  %50 = getelementptr i8, ptr addrspace(1) %0, i16 16
  store ptr null, ptr addrspace(1) %50
  %51 = getelementptr i8, ptr addrspace(1) %0, i16 18
  store i16 0, ptr addrspace(1) %51
  %52 = getelementptr i8, ptr addrspace(1) %0, i16 20
  store i16 0, ptr addrspace(1) %52
  %53 = getelementptr i8, ptr addrspace(1) %0, i16 22
  store i16 0, ptr addrspace(1) %53
  %54 = getelementptr i8, ptr addrspace(1) %0, i16 24
  store ptr addrspace(1) null, ptr addrspace(1) %54
  %55 = getelementptr i8, ptr addrspace(1) %0, i16 28
  store ptr null, ptr addrspace(1) %55
  %56 = getelementptr i8, ptr addrspace(1) %0, i16 30
  store i16 0, ptr addrspace(1) %56
  %57 = getelementptr i8, ptr addrspace(1) %0, i16 32
  store ptr null, ptr addrspace(1) %57
  %58 = getelementptr i8, ptr addrspace(1) %0, i16 34
  store i8 0, ptr addrspace(1) %58
  %59 = getelementptr i8, ptr addrspace(1) %0, i16 36
  store ptr null, ptr addrspace(1) %59
  %60 = getelementptr i8, ptr addrspace(1) %0, i16 38
  store i16 0, ptr addrspace(1) %60
  %61 = getelementptr i8, ptr addrspace(1) %0, i16 40
  store i8 0, ptr addrspace(1) %61
  %62 = getelementptr i8, ptr addrspace(1) %0, i16 52
  store i8 0, ptr addrspace(1) %62
  store i16 1, ptr addrspace(1) %0
  br label %b2

b24:
  %63 = getelementptr i8, ptr addrspace(1) %0, i16 36
  %64 = load ptr, ptr addrspace(1) %63
  call cc 1005 addrspace(1) void @N$BDRP(ptr %64)
  %65 = getelementptr i8, ptr addrspace(1) %0, i16 40
  %66 = load i8, ptr addrspace(1) %65, !range !26
  %67 = icmp ne i8 %66, 0
  br i1 %67, label %b26, label %b25

b25:
  br label %b23

b26:
  %68 = getelementptr i8, ptr addrspace(1) %0, i16 6
  %69 = load ptr, ptr addrspace(1) %68
  call cc 1005 addrspace(1) void @N$BDRP(ptr %69)
  %70 = getelementptr i8, ptr addrspace(1) %0, i16 34
  %71 = load i8, ptr addrspace(1) %70, !range !27
  %72 = icmp ne i8 %71, 0
  br i1 %72, label %b28, label %b27

b27:
  %73 = getelementptr i8, ptr addrspace(1) %0, i16 28
  %74 = load ptr, ptr addrspace(1) %73
  call cc 1005 addrspace(1) void @N$BDRP(ptr %74)
  %75 = getelementptr i8, ptr addrspace(1) %0, i16 32
  %76 = load ptr, ptr addrspace(1) %75
  call cc 1005 addrspace(1) void @N$BDRP(ptr %76)
  br label %b25

b28:
  %77 = getelementptr i8, ptr addrspace(1) %0, i16 16
  call cc 1005 addrspace(1) void @Source.drop(ptr addrspace(1) %77)
  %78 = getelementptr i8, ptr addrspace(1) %0, i16 16
  %79 = load ptr, ptr addrspace(1) %78
  call cc 1005 addrspace(1) void @N$BDRP(ptr %79)
  br label %b27

b29:
  %80 = icmp eq i16 %4, 6
  br i1 %80, label %b32, label %b31

b30:
  store i16 8, ptr addrspace(1) %0
  %81 = getelementptr i8, ptr addrspace(1) %0, i16 42
  %82 = getelementptr inbounds i8, ptr addrspace(1) %81, i16 0
  %83 = load i16, ptr addrspace(1) %82
  %84 = getelementptr i8, ptr addrspace(1) %0, i16 42
  %85 = getelementptr inbounds i8, ptr addrspace(1) %84, i16 2
  %86 = load i16, ptr addrspace(1) %85
  %87 = add i16 %83, %86
  %88 = getelementptr i8, ptr addrspace(1) %0, i16 42
  %89 = getelementptr inbounds i8, ptr addrspace(1) %88, i16 4
  %90 = load i16, ptr addrspace(1) %89
  %91 = add i16 %87, %90
  %92 = sdiv i16 %91, 3
  %93 = srem i16 %91, 3
  %94 = icmp ne i16 %93, 0
  %95 = zext i1 %94 to i8
  %96 = xor i16 %93, 3
  %97 = icmp slt i16 %96, 0
  %98 = zext i1 %97 to i8
  %99 = and i8 %95, %98
  %100 = zext i8 %99 to i16
  %101 = and i16 %100, 1
  %102 = sub i16 %92, %101
  store i16 0, ptr %3, !tbaa !2
  %103 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %102, ptr %103, !tbaa !2
  %104 = addrspacecast ptr %3 to ptr addrspace(1)
  %105 = load i32, ptr addrspace(1) %104, !tbaa !2
  ret i32 %105

b31:
  %106 = icmp eq i16 %4, 7
  br i1 %106, label %b34, label %b33

b32:
  store i16 7, ptr addrspace(1) %0
  br label %b2

b33:
  %107 = icmp eq i16 %4, 8
  br i1 %107, label %b36, label %b35

b34:
  store i16 2, ptr addrspace(1) %0
  br label %b2

b35:
  store i16 1, ptr addrspace(1) %0
  store i32 1, ptr %3, !tbaa !2
  %108 = addrspacecast ptr %3 to ptr addrspace(1)
  %109 = load i32, ptr addrspace(1) %108, !tbaa !2
  ret i32 %109

b36:
  store i16 7, ptr addrspace(1) %0
  br label %b2
}

define internal cc 1005 i32 @$state2.next(ptr addrspace(1) nonnull dereferenceable(40) noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i16
  %2 = alloca [8 x i8]
  %3 = alloca [4 x i8]
  %4 = alloca ptr
  %5 = alloca [4 x i8]
  %6 = alloca [4 x i8]
  br label %b2

b2:
  br label %b3

b3:
  %7 = load i16, ptr addrspace(1) %0
  %8 = icmp eq i16 %7, 0
  br i1 %8, label %b7, label %b6

b6:
  %9 = icmp eq i16 %7, 2
  br i1 %9, label %b9, label %b8

b7:
  store i16 2, ptr addrspace(1) %0
  br label %b2

b8:
  %10 = icmp eq i16 %7, 3
  br i1 %10, label %b17, label %b16

b9:
  %11 = addrspacecast ptr %5 to ptr addrspace(1)
  %12 = getelementptr i8, ptr addrspace(1) %0, i16 2
  call cc 1005 addrspace(1) void @$state1.next(ptr addrspace(1) %11, ptr addrspace(1) %12)
  %13 = load i8, ptr %5, !tbaa !2, !range !36
  %14 = icmp eq i8 %13, 0
  br i1 %14, label %b12, label %b11

b11:
  store i16 4, ptr addrspace(1) %0
  br label %b2

b12:
  %15 = getelementptr inbounds i8, ptr %5, i16 2
  %16 = load ptr, ptr %15, !tbaa !2
  %17 = getelementptr inbounds i8, ptr %5, i16 2
  %18 = load ptr, ptr %17, !tbaa !2
  store ptr %18, ptr %4, !tbaa !2
  %19 = load ptr, ptr %4, !tbaa !2
  store ptr null, ptr %4, !tbaa !2
  %20 = getelementptr i8, ptr addrspace(1) %0, i16 34
  %21 = load ptr, ptr addrspace(1) %20
  call cc 1005 addrspace(1) void @N$BDRP(ptr %21)
  %22 = getelementptr i8, ptr addrspace(1) %0, i16 34
  store ptr %19, ptr addrspace(1) %22
  store i16 3, ptr addrspace(1) %0
  %23 = load ptr, ptr %4, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %23)
  br label %b2

b16:
  %24 = icmp eq i16 %7, 4
  br i1 %24, label %b23, label %b22

b17:
  %25 = getelementptr i8, ptr addrspace(1) %0, i16 34
  %26 = load ptr, ptr addrspace(1) %25
  %27 = getelementptr i8, ptr %26, i16 -4
  %28 = load i16, ptr %27
  %29 = addrspacecast ptr %26 to ptr addrspace(1)
  store i16 %28, ptr %2, !tbaa !2
  %30 = getelementptr inbounds i8, ptr %2, i16 2
  store i16 %28, ptr %30, !tbaa !2
  %31 = getelementptr inbounds i8, ptr %2, i16 4
  store ptr addrspace(1) %29, ptr %31, !tbaa !2
  %32 = addrspacecast ptr %2 to ptr addrspace(1)
  %33 = load i16, ptr addrspace(1) %32, !tbaa !2
  %34 = getelementptr i8, ptr addrspace(1) %32, i16 2
  %35 = load i16, ptr addrspace(1) %34, !tbaa !2
  %36 = getelementptr i8, ptr addrspace(1) %32, i16 4
  %37 = load ptr addrspace(1), ptr addrspace(1) %36, !tbaa !2
  %38 = call cc 1005 addrspace(1) i32 @number(i16 %33, i16 %35, ptr addrspace(1) %37)
  %39 = addrspacecast ptr %3 to ptr addrspace(1)
  store i32 %38, ptr addrspace(1) %39, !tbaa !2
  %40 = load i8, ptr %3, !tbaa !2, !range !36
  %41 = icmp eq i8 %40, 0
  br i1 %41, label %b20, label %b19

b19:
  store i16 8, ptr addrspace(1) %0
  br label %b2

b20:
  %42 = getelementptr inbounds i8, ptr %3, i16 2
  %43 = load i16, ptr %42, !tbaa !2
  %44 = getelementptr inbounds i8, ptr %3, i16 2
  %45 = load i16, ptr %44, !tbaa !2
  store i16 %45, ptr %1, !tbaa !2
  %46 = load i16, ptr %1, !tbaa !2
  %47 = getelementptr i8, ptr addrspace(1) %0, i16 36
  store i16 %46, ptr addrspace(1) %47
  store i16 6, ptr addrspace(1) %0
  br label %b2

b22:
  %48 = icmp eq i16 %7, 5
  br i1 %48, label %b29, label %b28

b23:
  %49 = getelementptr i8, ptr addrspace(1) %0, i16 38
  %50 = load i8, ptr addrspace(1) %49, !range !28
  %51 = icmp ne i8 %50, 0
  br i1 %51, label %b25, label %b24

b24:
  %52 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 0, ptr addrspace(1) %52
  %53 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store ptr null, ptr addrspace(1) %53
  %54 = getelementptr i8, ptr addrspace(1) %0, i16 6
  store i16 0, ptr addrspace(1) %54
  %55 = getelementptr i8, ptr addrspace(1) %0, i16 8
  store i16 0, ptr addrspace(1) %55
  %56 = getelementptr i8, ptr addrspace(1) %0, i16 10
  store ptr addrspace(1) null, ptr addrspace(1) %56
  %57 = getelementptr i8, ptr addrspace(1) %0, i16 14
  store ptr null, ptr addrspace(1) %57
  %58 = getelementptr i8, ptr addrspace(1) %0, i16 16
  store i16 0, ptr addrspace(1) %58
  %59 = getelementptr i8, ptr addrspace(1) %0, i16 18
  store i16 0, ptr addrspace(1) %59
  %60 = getelementptr i8, ptr addrspace(1) %0, i16 20
  store i16 0, ptr addrspace(1) %60
  %61 = getelementptr i8, ptr addrspace(1) %0, i16 22
  store ptr addrspace(1) null, ptr addrspace(1) %61
  %62 = getelementptr i8, ptr addrspace(1) %0, i16 26
  store ptr null, ptr addrspace(1) %62
  %63 = getelementptr i8, ptr addrspace(1) %0, i16 28
  store i16 0, ptr addrspace(1) %63
  %64 = getelementptr i8, ptr addrspace(1) %0, i16 30
  store ptr null, ptr addrspace(1) %64
  %65 = getelementptr i8, ptr addrspace(1) %0, i16 32
  store i8 0, ptr addrspace(1) %65
  %66 = getelementptr i8, ptr addrspace(1) %0, i16 38
  store i8 0, ptr addrspace(1) %66
  store i16 1, ptr addrspace(1) %0
  br label %b2

b25:
  %67 = getelementptr i8, ptr addrspace(1) %0, i16 4
  %68 = load ptr, ptr addrspace(1) %67
  call cc 1005 addrspace(1) void @N$BDRP(ptr %68)
  %69 = getelementptr i8, ptr addrspace(1) %0, i16 32
  %70 = load i8, ptr addrspace(1) %69, !range !29
  %71 = icmp ne i8 %70, 0
  br i1 %71, label %b27, label %b26

b26:
  %72 = getelementptr i8, ptr addrspace(1) %0, i16 26
  %73 = load ptr, ptr addrspace(1) %72
  call cc 1005 addrspace(1) void @N$BDRP(ptr %73)
  %74 = getelementptr i8, ptr addrspace(1) %0, i16 30
  %75 = load ptr, ptr addrspace(1) %74
  call cc 1005 addrspace(1) void @N$BDRP(ptr %75)
  br label %b24

b27:
  %76 = getelementptr i8, ptr addrspace(1) %0, i16 14
  call cc 1005 addrspace(1) void @Source.drop(ptr addrspace(1) %76)
  %77 = getelementptr i8, ptr addrspace(1) %0, i16 14
  %78 = load ptr, ptr addrspace(1) %77
  call cc 1005 addrspace(1) void @N$BDRP(ptr %78)
  br label %b26

b28:
  %79 = icmp eq i16 %7, 6
  br i1 %79, label %b31, label %b30

b29:
  %80 = getelementptr i8, ptr addrspace(1) %0, i16 34
  %81 = load ptr, ptr addrspace(1) %80
  call cc 1005 addrspace(1) void @N$BDRP(ptr %81)
  %82 = getelementptr i8, ptr addrspace(1) %0, i16 34
  store ptr null, ptr addrspace(1) %82
  store i16 2, ptr addrspace(1) %0
  br label %b2

b30:
  %83 = icmp eq i16 %7, 7
  br i1 %83, label %b33, label %b32

b31:
  store i16 7, ptr addrspace(1) %0
  %84 = getelementptr i8, ptr addrspace(1) %0, i16 36
  %85 = load i16, ptr addrspace(1) %84
  store i16 0, ptr %6, !tbaa !2
  %86 = getelementptr inbounds i8, ptr %6, i16 2
  store i16 %85, ptr %86, !tbaa !2
  %87 = addrspacecast ptr %6 to ptr addrspace(1)
  %88 = load i32, ptr addrspace(1) %87, !tbaa !2
  ret i32 %88

b32:
  %89 = icmp eq i16 %7, 8
  br i1 %89, label %b35, label %b34

b33:
  store i16 5, ptr addrspace(1) %0
  br label %b2

b34:
  store i16 1, ptr addrspace(1) %0
  store i32 1, ptr %6, !tbaa !2
  %90 = addrspacecast ptr %6 to ptr addrspace(1)
  %91 = load i32, ptr addrspace(1) %90, !tbaa !2
  ret i32 %91

b35:
  %92 = getelementptr i8, ptr @$str4, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %92)
  %93 = getelementptr i8, ptr addrspace(1) %0, i16 34
  %94 = load ptr, ptr addrspace(1) %93
  call cc 1005 addrspace(1) void @N$PS(ptr %94)
  call cc 1005 addrspace(1) void @N$PN()
  store i16 5, ptr addrspace(1) %0
  br label %b2
}

define internal cc 1005 void @$state1.next(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(32) noalias nocapture %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = alloca ptr
  %3 = alloca [4 x i8]
  %4 = getelementptr i8, ptr addrspace(1) %1, i16 4
  br label %b2

b2:
  br label %b3

b3:
  %5 = load i16, ptr addrspace(1) %1
  %6 = icmp eq i16 %5, 0
  br i1 %6, label %b7, label %b6

b6:
  %7 = icmp eq i16 %5, 2
  br i1 %7, label %b11, label %b10

b7:
  %8 = getelementptr i8, ptr addrspace(1) %1, i16 2
  %9 = load ptr, ptr addrspace(1) %8
  %10 = getelementptr i8, ptr addrspace(1) %1, i16 2
  store ptr null, ptr addrspace(1) %10
  %11 = getelementptr i8, ptr addrspace(1) %1, i16 30
  %12 = load i8, ptr addrspace(1) %11, !range !30
  %13 = icmp ne i8 %12, 0
  br i1 %13, label %b9, label %b8

b8:
  %14 = getelementptr i8, ptr addrspace(1) %1, i16 12
  store ptr %9, ptr addrspace(1) %14
  %15 = getelementptr i8, ptr addrspace(1) %1, i16 30
  store i8 1, ptr addrspace(1) %15
  %16 = getelementptr i8, ptr addrspace(1) %1, i16 16
  %17 = load i16, ptr addrspace(1) %4
  store i16 %17, ptr addrspace(1) %16
  %18 = getelementptr i8, ptr addrspace(1) %4, i16 2
  %19 = load i16, ptr addrspace(1) %18
  %20 = getelementptr i8, ptr addrspace(1) %16, i16 2
  store i16 %19, ptr addrspace(1) %20
  %21 = getelementptr i8, ptr addrspace(1) %4, i16 4
  %22 = load ptr addrspace(1), ptr addrspace(1) %21
  %23 = getelementptr i8, ptr addrspace(1) %16, i16 4
  store ptr addrspace(1) %22, ptr addrspace(1) %23
  %24 = getelementptr i8, ptr addrspace(1) %1, i16 24
  %25 = load ptr, ptr addrspace(1) %24
  call cc 1005 addrspace(1) void @N$BDRP(ptr %25)
  %26 = getelementptr i8, ptr addrspace(1) %1, i16 14
  store i16 0, ptr addrspace(1) %26
  %27 = getelementptr i8, ptr addrspace(1) %1, i16 24
  store ptr null, ptr addrspace(1) %27
  %28 = getelementptr i8, ptr addrspace(1) %1, i16 26
  store i16 0, ptr addrspace(1) %28
  store i16 2, ptr addrspace(1) %1
  br label %b2

b9:
  %29 = getelementptr i8, ptr addrspace(1) %1, i16 12
  call cc 1005 addrspace(1) void @Source.drop(ptr addrspace(1) %29)
  %30 = getelementptr i8, ptr addrspace(1) %1, i16 12
  %31 = load ptr, ptr addrspace(1) %30
  call cc 1005 addrspace(1) void @N$BDRP(ptr %31)
  br label %b8

b10:
  %32 = icmp eq i16 %5, 3
  br i1 %32, label %b19, label %b18

b11:
  %33 = addrspacecast ptr %3 to ptr addrspace(1)
  %34 = getelementptr i8, ptr addrspace(1) %1, i16 14
  call cc 1005 addrspace(1) void @$state0.next(ptr addrspace(1) %33, ptr addrspace(1) %34)
  %35 = load i8, ptr %3, !tbaa !2, !range !37
  %36 = icmp eq i8 %35, 0
  br i1 %36, label %b14, label %b13

b13:
  store i16 4, ptr addrspace(1) %1
  br label %b2

b14:
  %37 = getelementptr inbounds i8, ptr %3, i16 2
  %38 = load ptr, ptr %37, !tbaa !2
  %39 = getelementptr inbounds i8, ptr %3, i16 2
  %40 = load ptr, ptr %39, !tbaa !2
  store ptr %40, ptr %2, !tbaa !2
  %41 = load ptr, ptr %2, !tbaa !2
  store ptr null, ptr %2, !tbaa !2
  %42 = getelementptr i8, ptr addrspace(1) %1, i16 28
  %43 = load ptr, ptr addrspace(1) %42
  call cc 1005 addrspace(1) void @N$BDRP(ptr %43)
  %44 = getelementptr i8, ptr addrspace(1) %1, i16 28
  store ptr %41, ptr addrspace(1) %44
  store i16 3, ptr addrspace(1) %1
  %45 = load ptr, ptr %2, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %45)
  br label %b2

b18:
  %46 = icmp eq i16 %5, 4
  br i1 %46, label %b21, label %b20

b19:
  store i16 5, ptr addrspace(1) %1
  %47 = getelementptr i8, ptr addrspace(1) %1, i16 28
  %48 = load ptr, ptr addrspace(1) %47
  %49 = getelementptr i8, ptr addrspace(1) %1, i16 28
  store ptr null, ptr addrspace(1) %49
  store i16 0, ptr addrspace(1) %0
  %50 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %48, ptr addrspace(1) %50
  ret void

b20:
  %51 = icmp eq i16 %5, 5
  br i1 %51, label %b25, label %b24

b21:
  %52 = getelementptr i8, ptr addrspace(1) %1, i16 24
  %53 = load ptr, ptr addrspace(1) %52
  call cc 1005 addrspace(1) void @N$BDRP(ptr %53)
  %54 = getelementptr i8, ptr addrspace(1) %1, i16 14
  store i16 0, ptr addrspace(1) %54
  %55 = getelementptr i8, ptr addrspace(1) %1, i16 16
  store i16 0, ptr addrspace(1) %55
  %56 = getelementptr i8, ptr addrspace(1) %1, i16 18
  store i16 0, ptr addrspace(1) %56
  %57 = getelementptr i8, ptr addrspace(1) %1, i16 20
  store ptr addrspace(1) null, ptr addrspace(1) %57
  %58 = getelementptr i8, ptr addrspace(1) %1, i16 24
  store ptr null, ptr addrspace(1) %58
  %59 = getelementptr i8, ptr addrspace(1) %1, i16 26
  store i16 0, ptr addrspace(1) %59
  %60 = getelementptr i8, ptr addrspace(1) %1, i16 30
  %61 = load i8, ptr addrspace(1) %60, !range !31
  %62 = icmp ne i8 %61, 0
  br i1 %62, label %b23, label %b22

b22:
  %63 = getelementptr i8, ptr addrspace(1) %1, i16 12
  store ptr null, ptr addrspace(1) %63
  %64 = getelementptr i8, ptr addrspace(1) %1, i16 30
  store i8 0, ptr addrspace(1) %64
  %65 = getelementptr i8, ptr addrspace(1) %1, i16 2
  %66 = load ptr, ptr addrspace(1) %65
  call cc 1005 addrspace(1) void @N$BDRP(ptr %66)
  %67 = getelementptr i8, ptr addrspace(1) %1, i16 2
  store ptr null, ptr addrspace(1) %67
  store i16 1, ptr addrspace(1) %1
  br label %b2

b23:
  %68 = getelementptr i8, ptr addrspace(1) %1, i16 12
  call cc 1005 addrspace(1) void @Source.drop(ptr addrspace(1) %68)
  %69 = getelementptr i8, ptr addrspace(1) %1, i16 12
  %70 = load ptr, ptr addrspace(1) %69
  call cc 1005 addrspace(1) void @N$BDRP(ptr %70)
  br label %b22

b24:
  store i16 1, ptr addrspace(1) %1
  store i32 1, ptr addrspace(1) %0
  ret void

b25:
  %71 = getelementptr i8, ptr addrspace(1) %1, i16 28
  %72 = load ptr, ptr addrspace(1) %71
  call cc 1005 addrspace(1) void @N$BDRP(ptr %72)
  %73 = getelementptr i8, ptr addrspace(1) %1, i16 28
  store ptr null, ptr addrspace(1) %73
  store i16 2, ptr addrspace(1) %1
  br label %b2
}

define internal cc 1005 void @$state0.next(ptr addrspace(1) %0, ptr addrspace(1) nonnull dereferenceable(14) noalias nocapture %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = getelementptr i8, ptr addrspace(1) %1, i16 2
  br label %b2

b2:
  br label %b3

b3:
  %3 = load i16, ptr addrspace(1) %1
  %4 = icmp eq i16 %3, 0
  br i1 %4, label %b7, label %b6

b6:
  %5 = icmp eq i16 %3, 2
  br i1 %5, label %b9, label %b8

b7:
  %6 = getelementptr i8, ptr @$str3, i16 6
  %7 = getelementptr i8, ptr addrspace(1) %1, i16 10
  %8 = load ptr, ptr addrspace(1) %7
  call cc 1005 addrspace(1) void @N$BDRP(ptr %8)
  %9 = getelementptr i8, ptr addrspace(1) %1, i16 10
  store ptr %6, ptr addrspace(1) %9
  %10 = getelementptr i8, ptr addrspace(1) %1, i16 12
  store i16 0, ptr addrspace(1) %10
  store i16 2, ptr addrspace(1) %1
  br label %b2

b8:
  %11 = icmp eq i16 %3, 3
  br i1 %11, label %b14, label %b13

b9:
  %12 = getelementptr i8, ptr addrspace(1) %1, i16 12
  %13 = load i16, ptr addrspace(1) %12
  %14 = load i16, ptr addrspace(1) %2
  %15 = icmp ult i16 %13, %14
  br i1 %15, label %b10, label %b11

b10:
  store i16 3, ptr addrspace(1) %1
  br label %b2

b11:
  store i16 5, ptr addrspace(1) %1
  br label %b2

b13:
  %16 = icmp eq i16 %3, 4
  br i1 %16, label %b21, label %b20

b14:
  %17 = getelementptr i8, ptr addrspace(1) %1, i16 12
  %18 = load i16, ptr addrspace(1) %17
  %19 = load i16, ptr addrspace(1) %2
  %20 = icmp ult i16 %18, %19
  br i1 %20, label %b19, label %b18, !prof !33

b15:
  store i16 6, ptr addrspace(1) %1
  br label %b2

b16:
  store i16 7, ptr addrspace(1) %1
  br label %b2

b18:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b19:
  %21 = getelementptr i8, ptr addrspace(1) %2, i16 4
  %22 = load ptr addrspace(1), ptr addrspace(1) %21
  %23 = getelementptr inbounds i8, ptr addrspace(1) %22, i16 %18
  %24 = load i8, ptr addrspace(1) %23
  %25 = icmp eq i8 %24, 32
  br i1 %25, label %b15, label %b16

b20:
  %26 = icmp eq i16 %3, 5
  br i1 %26, label %b23, label %b22

b21:
  %27 = getelementptr i8, ptr addrspace(1) %1, i16 12
  %28 = load i16, ptr addrspace(1) %27
  %29 = add i16 %28, 1
  %30 = getelementptr i8, ptr addrspace(1) %1, i16 12
  store i16 %29, ptr addrspace(1) %30
  store i16 2, ptr addrspace(1) %1
  br label %b2

b22:
  %31 = icmp eq i16 %3, 6
  br i1 %31, label %b28, label %b27

b23:
  %32 = getelementptr i8, ptr addrspace(1) %1, i16 10
  %33 = load ptr, ptr addrspace(1) %32
  %34 = getelementptr i8, ptr %33, i16 -4
  %35 = load i16, ptr %34
  %36 = icmp ugt i16 %35, 0
  br i1 %36, label %b24, label %b25

b24:
  store i16 13, ptr addrspace(1) %1
  br label %b2

b25:
  store i16 14, ptr addrspace(1) %1
  br label %b2

b27:
  %37 = icmp eq i16 %3, 7
  br i1 %37, label %b33, label %b32

b28:
  %38 = getelementptr i8, ptr addrspace(1) %1, i16 10
  %39 = load ptr, ptr addrspace(1) %38
  %40 = getelementptr i8, ptr %39, i16 -4
  %41 = load i16, ptr %40
  %42 = icmp ugt i16 %41, 0
  br i1 %42, label %b29, label %b30

b29:
  store i16 9, ptr addrspace(1) %1
  br label %b2

b30:
  store i16 10, ptr addrspace(1) %1
  br label %b2

b32:
  %43 = icmp eq i16 %3, 8
  br i1 %43, label %b36, label %b35

b33:
  %44 = getelementptr i8, ptr addrspace(1) %1, i16 10
  %45 = load ptr, ptr addrspace(1) %44
  %46 = getelementptr i8, ptr %45, i16 -4
  %47 = load i16, ptr %46
  %48 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %45, i16 1, i16 1)
  %49 = getelementptr i8, ptr addrspace(1) %1, i16 10
  store ptr %48, ptr addrspace(1) %49
  %50 = getelementptr inbounds i8, ptr %48, i16 %47
  %51 = getelementptr i8, ptr addrspace(1) %1, i16 12
  %52 = load i16, ptr addrspace(1) %51
  %53 = load i16, ptr addrspace(1) %2
  %54 = icmp ult i16 %52, %53
  br i1 %54, label %b34, label %b18, !prof !33

b34:
  %55 = getelementptr i8, ptr addrspace(1) %2, i16 4
  %56 = load ptr addrspace(1), ptr addrspace(1) %55
  %57 = getelementptr inbounds i8, ptr addrspace(1) %56, i16 %52
  %58 = load i8, ptr addrspace(1) %57
  store i8 %58, ptr %50
  %59 = getelementptr i8, ptr %48, i16 -4
  %60 = load i16, ptr %59
  %61 = getelementptr inbounds i8, ptr %48, i16 %60
  store i8 0, ptr %61
  store i16 8, ptr addrspace(1) %1
  br label %b2

b35:
  %62 = icmp eq i16 %3, 9
  br i1 %62, label %b38, label %b37

b36:
  store i16 4, ptr addrspace(1) %1
  br label %b2

b37:
  %63 = icmp eq i16 %3, 10
  br i1 %63, label %b40, label %b39

b38:
  store i16 12, ptr addrspace(1) %1
  %64 = getelementptr i8, ptr addrspace(1) %1, i16 10
  %65 = load ptr, ptr addrspace(1) %64
  %66 = getelementptr i8, ptr addrspace(1) %1, i16 10
  store ptr null, ptr addrspace(1) %66
  store i16 0, ptr addrspace(1) %0
  %67 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %65, ptr addrspace(1) %67
  ret void

b39:
  %68 = icmp eq i16 %3, 11
  br i1 %68, label %b42, label %b41

b40:
  store i16 11, ptr addrspace(1) %1
  br label %b2

b41:
  %69 = icmp eq i16 %3, 12
  br i1 %69, label %b44, label %b43

b42:
  store i16 8, ptr addrspace(1) %1
  br label %b2

b43:
  %70 = icmp eq i16 %3, 13
  br i1 %70, label %b46, label %b45

b44:
  %71 = getelementptr i8, ptr @$str3, i16 6
  %72 = getelementptr i8, ptr addrspace(1) %1, i16 10
  %73 = load ptr, ptr addrspace(1) %72
  call cc 1005 addrspace(1) void @N$BDRP(ptr %73)
  %74 = getelementptr i8, ptr addrspace(1) %1, i16 10
  store ptr %71, ptr addrspace(1) %74
  store i16 11, ptr addrspace(1) %1
  br label %b2

b45:
  %75 = icmp eq i16 %3, 14
  br i1 %75, label %b48, label %b47

b46:
  store i16 16, ptr addrspace(1) %1
  %76 = getelementptr i8, ptr addrspace(1) %1, i16 10
  %77 = load ptr, ptr addrspace(1) %76
  %78 = getelementptr i8, ptr addrspace(1) %1, i16 10
  store ptr null, ptr addrspace(1) %78
  store i16 0, ptr addrspace(1) %0
  %79 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store ptr %77, ptr addrspace(1) %79
  ret void

b47:
  %80 = icmp eq i16 %3, 15
  br i1 %80, label %b50, label %b49

b48:
  store i16 15, ptr addrspace(1) %1
  br label %b2

b49:
  %81 = icmp eq i16 %3, 16
  br i1 %81, label %b52, label %b51

b50:
  %82 = getelementptr i8, ptr addrspace(1) %1, i16 10
  %83 = load ptr, ptr addrspace(1) %82
  call cc 1005 addrspace(1) void @N$BDRP(ptr %83)
  %84 = getelementptr i8, ptr addrspace(1) %1, i16 10
  store ptr null, ptr addrspace(1) %84
  store i16 1, ptr addrspace(1) %1
  br label %b2

b51:
  store i16 1, ptr addrspace(1) %1
  store i32 1, ptr addrspace(1) %0
  ret void

b52:
  store i16 15, ptr addrspace(1) %1
  br label %b2
}

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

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
!11 = !{i8 0, i8 2}
!12 = !{i8 0, i8 2}
!13 = !{i8 0, i8 2}
!14 = !{i8 0, i8 2}
!15 = !{i8 0, i8 2}
!16 = !{i8 0, i8 2}
!17 = !{i8 0, i8 2}
!18 = !{i8 0, i8 2}
!19 = !{i8 0, i8 2}
!20 = !{i8 0, i8 2}
!21 = !{i8 0, i8 2}
!22 = !{i8 0, i8 2}
!23 = !{i8 0, i8 2}
!24 = !{i8 0, i8 2}
!25 = !{i8 0, i8 2}
!26 = !{i8 0, i8 2}
!27 = !{i8 0, i8 2}
!28 = !{i8 0, i8 2}
!29 = !{i8 0, i8 2}
!30 = !{i8 0, i8 2}
!31 = !{i8 0, i8 2}
!32 = !{!"branch_weights", i32 1, i32 1048575}
!33 = !{!"branch_weights", i32 1048575, i32 1}
!34 = !{i8 0, i8 2}
!35 = !{i8 0, i8 2}
!36 = !{i8 0, i8 2}
!37 = !{i8 0, i8 2}
