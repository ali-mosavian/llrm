target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [13 x i8] c"\08\00\06\00\06\00Rovers\00"
@$str3 = internal constant [13 x i8] c"\08\00\06\00\06\00United\00"
@$str4 = internal constant [15 x i8] c"\08\00\08\00\08\00Athletic\00"
@$str5 = internal constant [16 x i8] c"\08\00\09\00\09\00 lead on \00"
@$str6 = internal constant [9 x i8] c"\08\00\02\00\02\00: \00"
@$str7 = internal constant [13 x i8] c"\08\00\06\00\06\00 from \00"

define internal cc 1005 i16 @Team.points(ptr addrspace(1) nonnull dereferenceable(8) readonly noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %2 = load i16, ptr addrspace(1) %1
  %3 = mul i16 %2, 3
  %4 = getelementptr i8, ptr addrspace(1) %0, i16 4
  %5 = load i16, ptr addrspace(1) %4
  %6 = add i16 %3, %5
  ret i16 %6
}

define internal cc 1005 i16 @Team.played(ptr addrspace(1) nonnull dereferenceable(8) readonly noalias nocapture %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %2 = load i16, ptr addrspace(1) %1
  %3 = getelementptr i8, ptr addrspace(1) %0, i16 4
  %4 = load i16, ptr addrspace(1) %3
  %5 = add i16 %2, %4
  %6 = getelementptr i8, ptr addrspace(1) %0, i16 6
  %7 = load i16, ptr addrspace(1) %6
  %8 = add i16 %5, %7
  ret i16 %8
}

define internal cc 1005 void @Team.record(ptr addrspace(1) nonnull dereferenceable(8) noalias nocapture %0, i16 %1, i16 %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = icmp sgt i16 %1, %2
  br i1 %3, label %b2, label %b3

b2:
  %4 = getelementptr i8, ptr addrspace(1) %0, i16 2
  %5 = load i16, ptr addrspace(1) %4
  %6 = add i16 %5, 1
  %7 = getelementptr i8, ptr addrspace(1) %0, i16 2
  store i16 %6, ptr addrspace(1) %7
  br label %b4

b3:
  %8 = icmp eq i16 %1, %2
  br i1 %8, label %b5, label %b6

b4:
  ret void

b5:
  %9 = getelementptr i8, ptr addrspace(1) %0, i16 4
  %10 = load i16, ptr addrspace(1) %9
  %11 = add i16 %10, 1
  %12 = getelementptr i8, ptr addrspace(1) %0, i16 4
  store i16 %11, ptr addrspace(1) %12
  br label %b7

b6:
  %13 = getelementptr i8, ptr addrspace(1) %0, i16 6
  %14 = load i16, ptr addrspace(1) %13
  %15 = add i16 %14, 1
  %16 = getelementptr i8, ptr addrspace(1) %0, i16 6
  store i16 %15, ptr addrspace(1) %16
  br label %b7

b7:
  br label %b4
}

define internal cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca i16
  %1 = alloca i16
  %2 = alloca i16
  %3 = alloca [8 x i8]
  %4 = alloca [8 x i8]
  %5 = alloca [8 x i8]
  %6 = alloca i16
  %7 = alloca i16
  %8 = alloca i16
  %9 = alloca [8 x i8]
  %10 = alloca i16
  %11 = alloca i16
  %12 = alloca i16
  %13 = alloca [8 x i8]
  %14 = alloca [4 x i8]
  %15 = alloca ptr
  %16 = alloca i16
  %17 = alloca ptr
  %18 = alloca i16
  %19 = alloca i16
  %20 = alloca ptr
  %21 = alloca ptr
  %22 = getelementptr i8, ptr @$str1, i16 6
  store ptr %22, ptr %21, !tbaa !2
  %23 = getelementptr i8, ptr @$str1, i16 6
  %24 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %23, i16 3, i16 2)
  %25 = getelementptr inbounds i8, ptr %24, i16 0
  %26 = getelementptr i8, ptr @$str2, i16 6
  store ptr %26, ptr %25
  %27 = getelementptr inbounds i8, ptr %24, i16 2
  %28 = getelementptr i8, ptr @$str3, i16 6
  store ptr %28, ptr %27
  %29 = getelementptr inbounds i8, ptr %24, i16 4
  %30 = getelementptr i8, ptr @$str4, i16 6
  store ptr %30, ptr %29
  store ptr %24, ptr %20, !tbaa !2
  %31 = load ptr, ptr %20, !tbaa !2
  %32 = getelementptr i8, ptr %31, i16 -4
  %33 = load i16, ptr %32
  store i16 0, ptr %19, !tbaa !2
  br label %b2

b2:
  %34 = load i16, ptr %19, !tbaa !2
  %35 = icmp ult i16 %34, %33
  br i1 %35, label %b3, label %b5

b3:
  %36 = mul i16 %34, 2
  %37 = getelementptr inbounds i8, ptr %31, i16 %36
  %38 = load ptr, ptr %21, !tbaa !2
  %39 = getelementptr i8, ptr %38, i16 -4
  %40 = load i16, ptr %39
  %41 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %38, i16 1, i16 8)
  store ptr %41, ptr %21, !tbaa !2
  %42 = mul i16 %40, 8
  %43 = getelementptr inbounds i8, ptr %41, i16 %42
  %44 = load ptr, ptr %37
  %45 = call cc 1005 addrspace(1) ptr @N$BCLN(ptr %44, i16 1)
  store ptr %45, ptr %43
  %46 = getelementptr i8, ptr %43, i16 2
  store i16 0, ptr %46
  %47 = getelementptr i8, ptr %43, i16 4
  store i16 0, ptr %47
  %48 = getelementptr i8, ptr %43, i16 6
  store i16 0, ptr %48
  br label %b4

b4:
  %49 = load i16, ptr %19, !tbaa !2
  %50 = add i16 %49, 1
  store i16 %50, ptr %19, !tbaa !2
  br label %b2

b5:
  %51 = load ptr, ptr %20, !tbaa !2
  %52 = icmp ne ptr %51, null
  br i1 %52, label %b7, label %b6

b6:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %51)
  %53 = load ptr, ptr %21, !tbaa !2
  %54 = getelementptr i8, ptr %53, i16 -4
  %55 = load i16, ptr %54
  %56 = icmp ult i16 0, %55
  br i1 %56, label %b12, label %b11, !prof !11

b7:
  %57 = getelementptr i8, ptr %51, i16 -4
  %58 = load i16, ptr %57
  store i16 0, ptr %18, !tbaa !2
  br label %b8

b8:
  %59 = load i16, ptr %18, !tbaa !2
  %60 = icmp ult i16 %59, %58
  br i1 %60, label %b10, label %b9

b9:
  br label %b6

b10:
  %61 = mul i16 %59, 2
  %62 = getelementptr inbounds i8, ptr %51, i16 %61
  %63 = load ptr, ptr %62
  call cc 1005 addrspace(1) void @N$BDRP(ptr %63)
  %64 = add i16 %59, 1
  store i16 %64, ptr %18, !tbaa !2
  br label %b8

b11:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b12:
  %65 = getelementptr inbounds i8, ptr %53, i16 0
  %66 = addrspacecast ptr %65 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Team.record(ptr addrspace(1) %66, i16 2, i16 1)
  %67 = load ptr, ptr %21, !tbaa !2
  %68 = getelementptr i8, ptr %67, i16 -4
  %69 = load i16, ptr %68
  %70 = icmp ult i16 0, %69
  br i1 %70, label %b13, label %b11, !prof !11

b13:
  %71 = getelementptr inbounds i8, ptr %67, i16 0
  %72 = addrspacecast ptr %71 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Team.record(ptr addrspace(1) %72, i16 0, i16 0)
  %73 = load ptr, ptr %21, !tbaa !2
  %74 = getelementptr i8, ptr %73, i16 -4
  %75 = load i16, ptr %74
  %76 = icmp ult i16 1, %75
  br i1 %76, label %b14, label %b11, !prof !11

b14:
  %77 = getelementptr inbounds i8, ptr %73, i16 8
  %78 = addrspacecast ptr %77 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Team.record(ptr addrspace(1) %78, i16 3, i16 0)
  %79 = load ptr, ptr %21, !tbaa !2
  %80 = getelementptr i8, ptr %79, i16 -4
  %81 = load i16, ptr %80
  %82 = icmp ult i16 1, %81
  br i1 %82, label %b15, label %b11, !prof !11

b15:
  %83 = getelementptr inbounds i8, ptr %79, i16 8
  %84 = addrspacecast ptr %83 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Team.record(ptr addrspace(1) %84, i16 1, i16 2)
  %85 = load ptr, ptr %21, !tbaa !2
  %86 = getelementptr i8, ptr %85, i16 -4
  %87 = load i16, ptr %86
  %88 = icmp ult i16 2, %87
  br i1 %88, label %b16, label %b11, !prof !11

b16:
  %89 = getelementptr inbounds i8, ptr %85, i16 16
  %90 = addrspacecast ptr %89 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Team.record(ptr addrspace(1) %90, i16 1, i16 1)
  %91 = load ptr, ptr %21, !tbaa !2
  %92 = getelementptr i8, ptr %91, i16 -4
  %93 = load i16, ptr %92
  %94 = icmp ult i16 2, %93
  br i1 %94, label %b17, label %b11, !prof !11

b17:
  %95 = getelementptr inbounds i8, ptr %91, i16 16
  %96 = addrspacecast ptr %95 to ptr addrspace(1)
  call cc 1005 addrspace(1) void @Team.record(ptr addrspace(1) %96, i16 0, i16 4)
  %97 = getelementptr i8, ptr @$str1, i16 6
  store ptr %97, ptr %17, !tbaa !2
  %98 = load ptr, ptr %21, !tbaa !2
  %99 = getelementptr i8, ptr %98, i16 -4
  %100 = load i16, ptr %99
  store i16 0, ptr %16, !tbaa !2
  br label %b18

b18:
  %101 = load i16, ptr %16, !tbaa !2
  %102 = icmp ult i16 %101, %100
  br i1 %102, label %b19, label %b21

b19:
  %103 = mul i16 %101, 8
  %104 = getelementptr inbounds i8, ptr %98, i16 %103
  %105 = load ptr, ptr %17, !tbaa !2
  %106 = getelementptr i8, ptr %105, i16 -4
  %107 = load i16, ptr %106
  %108 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %105, i16 1, i16 2)
  store ptr %108, ptr %17, !tbaa !2
  %109 = mul i16 %107, 2
  %110 = getelementptr inbounds i8, ptr %108, i16 %109
  %111 = addrspacecast ptr %104 to ptr addrspace(1)
  %112 = call cc 1005 addrspace(1) i16 @Team.points(ptr addrspace(1) %111)
  store i16 %112, ptr %110
  br label %b20

b20:
  %113 = load i16, ptr %16, !tbaa !2
  %114 = add i16 %113, 1
  store i16 %114, ptr %16, !tbaa !2
  br label %b18

b21:
  %115 = load ptr, ptr %17, !tbaa !2
  store ptr null, ptr %17, !tbaa !2
  store ptr %115, ptr %15, !tbaa !2
  %116 = load ptr, ptr %15, !tbaa !2
  %117 = getelementptr i8, ptr %116, i16 -4
  %118 = load i16, ptr %117
  %119 = addrspacecast ptr %116 to ptr addrspace(1)
  store i16 %118, ptr %13, !tbaa !2
  %120 = getelementptr inbounds i8, ptr %13, i16 2
  store i16 %118, ptr %120, !tbaa !2
  %121 = getelementptr inbounds i8, ptr %13, i16 4
  store ptr addrspace(1) %119, ptr %121, !tbaa !2
  %122 = addrspacecast ptr %13 to ptr addrspace(1)
  %123 = load i16, ptr addrspace(1) %122, !tbaa !2
  %124 = getelementptr i8, ptr addrspace(1) %122, i16 2
  %125 = load i16, ptr addrspace(1) %124, !tbaa !2
  %126 = getelementptr i8, ptr addrspace(1) %122, i16 4
  %127 = load ptr addrspace(1), ptr addrspace(1) %126, !tbaa !2
  %128 = call cc 1005 addrspace(1) i32 @"best[i16]"(i16 %123, i16 %125, ptr addrspace(1) %127)
  %129 = addrspacecast ptr %14 to ptr addrspace(1)
  store i32 %128, ptr addrspace(1) %129, !tbaa !2
  %130 = load i16, ptr %14, !tbaa !2
  %131 = getelementptr inbounds i8, ptr %14, i16 2
  %132 = load i16, ptr %131, !tbaa !2
  store i16 %130, ptr %12, !tbaa !2
  store i16 %132, ptr %11, !tbaa !2
  %133 = load ptr, ptr %21, !tbaa !2
  %134 = load i16, ptr %12, !tbaa !2
  %135 = getelementptr i8, ptr %133, i16 -4
  %136 = load i16, ptr %135
  %137 = icmp ult i16 %134, %136
  br i1 %137, label %b22, label %b11, !prof !11

b22:
  %138 = mul i16 %134, 8
  %139 = getelementptr inbounds i8, ptr %133, i16 %138
  %140 = load ptr, ptr %139
  call cc 1005 addrspace(1) void @N$PS(ptr %140)
  %141 = getelementptr i8, ptr @$str5, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %141)
  %142 = load i16, ptr %11, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %142)
  call cc 1005 addrspace(1) void @N$PN()
  store i16 2, ptr %10, !tbaa !2
  %143 = load ptr, ptr %15, !tbaa !2
  %144 = getelementptr i8, ptr %143, i16 -4
  %145 = load i16, ptr %144
  %146 = addrspacecast ptr %143 to ptr addrspace(1)
  store i16 %145, ptr %9, !tbaa !2
  %147 = getelementptr inbounds i8, ptr %9, i16 2
  store i16 %145, ptr %147, !tbaa !2
  %148 = getelementptr inbounds i8, ptr %9, i16 4
  store ptr addrspace(1) %146, ptr %148, !tbaa !2
  %149 = addrspacecast ptr %9 to ptr addrspace(1)
  store i16 0, ptr %8, !tbaa !2
  %150 = load i16, ptr addrspace(1) %149
  store i16 0, ptr %7, !tbaa !2
  br label %b24

b23:
  %151 = load ptr, ptr %15, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %151)
  %152 = load ptr, ptr %17, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %152)
  %153 = load ptr, ptr %21, !tbaa !2
  %154 = icmp ne ptr %153, null
  br i1 %154, label %b34, label %b33

b24:
  %155 = load i16, ptr %7, !tbaa !2
  %156 = icmp ult i16 %155, %150
  br i1 %156, label %b25, label %b27

b25:
  %157 = getelementptr i8, ptr addrspace(1) %149, i16 4
  %158 = load ptr addrspace(1), ptr addrspace(1) %157, !tbaa !2
  %159 = mul i16 %155, 2
  %160 = getelementptr inbounds i8, ptr addrspace(1) %158, i16 %159
  %161 = load i16, ptr addrspace(1) %160
  %162 = load i16, ptr %10, !tbaa !2
  %163 = icmp sge i16 %161, %162
  br i1 %163, label %b28, label %b29

b26:
  %164 = load i16, ptr %7, !tbaa !2
  %165 = add i16 %164, 1
  store i16 %165, ptr %7, !tbaa !2
  br label %b24

b27:
  br label %b23

b28:
  %166 = load i16, ptr %8, !tbaa !2
  store i16 %166, ptr %6, !tbaa !2
  %167 = load ptr, ptr %21, !tbaa !2
  %168 = load i16, ptr %6, !tbaa !2
  %169 = getelementptr i8, ptr %167, i16 -4
  %170 = load i16, ptr %169
  %171 = icmp ult i16 %168, %170
  br i1 %171, label %b32, label %b11, !prof !11

b29:
  br label %b30

b30:
  %172 = load i16, ptr %8, !tbaa !2
  %173 = add i16 %172, 1
  store i16 %173, ptr %8, !tbaa !2
  br label %b26

b31:
  br label %b30

b32:
  %174 = mul i16 %168, 8
  %175 = getelementptr inbounds i8, ptr %167, i16 %174
  call void @llvm.memcpy.p0.p0.i16(ptr %4, ptr %175, i16 8, i1 false)
  %176 = load ptr, ptr %4, !tbaa !2
  %177 = call cc 1005 addrspace(1) ptr @N$BCLN(ptr %176, i16 1)
  store ptr %177, ptr %4, !tbaa !2
  call void @llvm.memcpy.p0.p0.i16(ptr %5, ptr %4, i16 8, i1 false)
  %178 = load ptr, ptr %5, !tbaa !2
  %179 = getelementptr i8, ptr %178, i16 -4
  %180 = load i16, ptr %179
  %181 = addrspacecast ptr %178 to ptr addrspace(1)
  store i16 %180, ptr %3, !tbaa !2
  %182 = getelementptr inbounds i8, ptr %3, i16 2
  store i16 %180, ptr %182, !tbaa !2
  %183 = getelementptr inbounds i8, ptr %3, i16 4
  store ptr addrspace(1) %181, ptr %183, !tbaa !2
  %184 = addrspacecast ptr %3 to ptr addrspace(1)
  %185 = addrspacecast ptr %5 to ptr addrspace(1)
  %186 = call cc 1005 addrspace(1) i16 @Team.points(ptr addrspace(1) %185)
  store i16 %186, ptr %2, !tbaa !2
  %187 = addrspacecast ptr %5 to ptr addrspace(1)
  %188 = call cc 1005 addrspace(1) i16 @Team.played(ptr addrspace(1) %187)
  store i16 %188, ptr %1, !tbaa !2
  call cc 1005 addrspace(1) void @N$PV(ptr addrspace(1) %184)
  %189 = getelementptr i8, ptr @$str6, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %189)
  %190 = load i16, ptr %2, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %190)
  %191 = getelementptr i8, ptr @$str7, i16 6
  call cc 1005 addrspace(1) void @N$PS(ptr %191)
  %192 = load i16, ptr %1, !tbaa !2
  call cc 1005 addrspace(1) void @N$PI2(i16 %192)
  call cc 1005 addrspace(1) void @N$PN()
  %193 = load ptr, ptr %5, !tbaa !2
  call cc 1005 addrspace(1) void @N$BDRP(ptr %193)
  br label %b31

b33:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %153)
  ret i16 0

b34:
  %194 = getelementptr i8, ptr %153, i16 -4
  %195 = load i16, ptr %194
  store i16 0, ptr %0, !tbaa !2
  br label %b35

b35:
  %196 = load i16, ptr %0, !tbaa !2
  %197 = icmp ult i16 %196, %195
  br i1 %197, label %b37, label %b36

b36:
  br label %b33

b37:
  %198 = mul i16 %196, 8
  %199 = getelementptr inbounds i8, ptr %153, i16 %198
  %200 = load ptr, ptr %199
  call cc 1005 addrspace(1) void @N$BDRP(ptr %200)
  %201 = add i16 %196, 1
  store i16 %201, ptr %0, !tbaa !2
  br label %b35
}

define internal cc 1005 i32 @"best[i16]"(i16 %0, i16 %1, ptr addrspace(1) noalias readonly nocapture %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = alloca i16
  %4 = alloca i16
  %5 = alloca i16
  %6 = alloca i16
  %7 = alloca [8 x i8]
  %8 = alloca [4 x i8]
  store i16 %0, ptr %7, !tbaa !2
  %9 = getelementptr inbounds i8, ptr %7, i16 2
  store i16 %1, ptr %9, !tbaa !2
  %10 = getelementptr inbounds i8, ptr %7, i16 4
  store ptr addrspace(1) %2, ptr %10, !tbaa !2
  %11 = addrspacecast ptr %7 to ptr addrspace(1)
  store i16 0, ptr %6, !tbaa !2
  %12 = load i16, ptr addrspace(1) %11, !tbaa !2, !range !9
  %13 = icmp ult i16 0, %12
  br i1 %13, label %b3, label %b2, !prof !11

b2:
  call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b3:
  %14 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %15 = load ptr addrspace(1), ptr addrspace(1) %14, !tbaa !2
  %16 = getelementptr inbounds i8, ptr addrspace(1) %15, i16 0
  %17 = load i16, ptr addrspace(1) %16
  store i16 %17, ptr %5, !tbaa !2
  store i16 0, ptr %4, !tbaa !2
  %18 = load i16, ptr addrspace(1) %11
  store i16 0, ptr %3, !tbaa !2
  br label %b4

b4:
  %19 = load i16, ptr %3, !tbaa !2
  %20 = icmp ult i16 %19, %18
  br i1 %20, label %b5, label %b7

b5:
  %21 = getelementptr i8, ptr addrspace(1) %11, i16 4
  %22 = load ptr addrspace(1), ptr addrspace(1) %21, !tbaa !2
  %23 = mul i16 %19, 2
  %24 = getelementptr inbounds i8, ptr addrspace(1) %22, i16 %23
  %25 = load i16, ptr addrspace(1) %24
  %26 = load i16, ptr %5, !tbaa !2
  %27 = icmp sgt i16 %25, %26
  br i1 %27, label %b8, label %b9

b6:
  %28 = load i16, ptr %3, !tbaa !2
  %29 = add i16 %28, 1
  store i16 %29, ptr %3, !tbaa !2
  br label %b4

b7:
  %30 = load i16, ptr %6, !tbaa !2
  %31 = load i16, ptr %5, !tbaa !2
  store i16 %30, ptr %8, !tbaa !2
  %32 = getelementptr inbounds i8, ptr %8, i16 2
  store i16 %31, ptr %32, !tbaa !2
  %33 = addrspacecast ptr %8 to ptr addrspace(1)
  %34 = load i32, ptr addrspace(1) %33, !tbaa !2
  ret i32 %34

b8:
  %35 = load i16, ptr addrspace(1) %24
  store i16 %35, ptr %5, !tbaa !2
  %36 = load i16, ptr %4, !tbaa !2
  store i16 %36, ptr %6, !tbaa !2
  br label %b10

b9:
  br label %b10

b10:
  %37 = load i16, ptr %4, !tbaa !2
  %38 = add i16 %37, 1
  store i16 %38, ptr %4, !tbaa !2
  br label %b6
}

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 ptr @N$BCLN(ptr, i16) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PV(ptr addrspace(1)) addrspace(1)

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
!10 = !{!"branch_weights", i32 1, i32 1048575}
!11 = !{!"branch_weights", i32 1048575, i32 1}
