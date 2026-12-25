target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [0 x i8] zeroinitializer
@$qb$statementTable = internal constant [1078 x i8] c"\01\00\00\00\01\00\00\00\01\00\00\00\00\00\01\00\00\00\03\00\00\00\02\00\00\00\00\00\01\00\00\00\04\00\00\00\04\00\00\00\00\00\01\00\00\00\05\00\00\00\06\00\00\00\00\00\01\00\00\00\08\00\00\00\0F\00\00\00\00\00\01\00\00\00\09\00\00\00\12\00\00\00\00\00\01\00\00\00\0C\00\00\00\1B\00\00\00\00\00\01\00\00\00\0D\00\00\00\1E\00\00\00\00\00\01\00\00\00\1A\00\00\00U\00\00\00\00\00\01\00\00\00\1B\00\00\00X\00\00\00\00\00\01\00\00\00\1C\00\00\00g\00\00\00\00\00\01\00\00\00\1D\00\00\00j\00\00\00\00\00\01\00\00\00\1E\00\00\00l\00\00\00\00\00\01\00\00\00\1F\00\00\00n\00\00\00\00\00\01\00\00\00,\00\00\00\A5\00\00\00\00\00\01\00\00\00-\00\00\00\A8\00\00\00\00\00\01\00\00\00.\00\00\00\AA\00\00\00\00\00\01\00\00\00/\00\00\00\AC\00\00\00\00\00\01\00\00\00<\00\00\00\E3\00\00\00\00\00\01\00\00\00=\00\00\00\E6\00\00\00\00\00\01\00\00\00>\00\00\00\E9\00\00\00\00\00\01\00\00\00?\00\00\00\EB\00\00\00\00\00\01\00\00\00L\00\00\00\22\01\00\00\00\00\01\00\00\00M\00\00\00%\01\00\00\00\00\01\00\00\00N\00\00\00(\01\00\00\00\00\01\00\00\00O\00\00\00*\01\00\00\00\00\01\00\00\00\\\00\00\00a\01\00\00\00\00\01\00\00\00]\00\00\00d\01\00\00\00\00\01\00\00\00^\00\00\00f\01\00\00\00\00\01\00\00\00_\00\00\00h\01\00\00\00\00\01\00\00\00l\00\00\00\9F\01\00\00\00\00\01\00\00\00m\00\00\00\A2\01\00\00\00\00\01\00\00\00n\00\00\00\A3\01\00\00\00\00\01\00\00\00o\00\00\00\A4\01\00\00\00\00\01\00\00\00r\00\00\00\AD\01\00\00\00\00\01\00\00\00s\00\00\00\B0\01\00\00\00\00\01\00\00\00t\00\00\00\B1\01\00\00\00\00\01\00\00\00u\00\00\00\B2\01\00\00\00\00\01\00\00\00\82\00\00\00\E9\01\00\00\00\00\01\00\00\00\83\00\00\00\EC\01\00\00\00\00\01\00\00\00\84\00\00\00\ED\01\00\00\00\00\01\00\00\00\85\00\00\00\EE\01\00\00\00\00\01\00\00\00\92\00\00\00%\02\00\00\00\00\01\00\00\00\93\00\00\00(\02\00\00\00\00\01\00\00\00\94\00\00\00*\02\00\00\00\00\01\00\00\00\95\00\00\00+\02\00\00\00\00\01\00\00\00\98\00\00\004\02\00\00\00\00\01\00\00\00\99\00\00\007\02\00\00\00\00\01\00\00\00\9A\00\00\008\02\00\00\00\00\01\00\00\00\9B\00\00\009\02\00\00\00\00\01\00\00\00\A8\00\00\00p\02\00\00\00\00\01\00\00\00\A9\00\00\00s\02\00\00\00\00\01\00\00\00\AA\00\00\00t\02\00\00\00\00\01\00\00\00\AB\00\00\00u\02\00\00\00\00\01\00\00\00\B8\00\00\00\AC\02\00\00\00\00\01\00\00\00\B9\00\00\00\AF\02\00\00\00\00\01\00\00\00\BA\00\00\00\B0\02\00\00\00\00\01\00\00\00\BB\00\00\00\B1\02\00\00\00\00\01\00\00\00\BC\00\00\00\C0\02\00\00\00\00\01\00\00\00\BD\00\00\00\C3\02\00\00\00\00\01\00\00\00\DA\00\00\00f\03\00\00\00\00\01\00\00\00\DB\00\00\00\84\03\00\00\00\00\01\00\00\00\DC\00\00\00\86\03\00\00\00\00\01\00\00\00\DD\00\00\00\88\03\00\00\00\00\01\00\00\00\DE\00\00\00\97\03\00\00\00\00\01\00\00\00\DF\00\00\00\98\03\00\00\00\00\01\00\00\00\E0\00\00\00\BD\03\00\00\00\00\01\00\00\00\E3\00\00\00\CC\03\00\00\00\00\01\00\00\00\E6\00\00\00\D7\03\00\00\00\00\01\00\00\00\E7\00\00\00\E4\03\00\00\00\00\01\00\00\00\E8\00\00\00\E7\03\00\00\00\00\01\00\00\00\E9\00\00\00\E9\03\00\00\00\00\01\00\00\00\EA\00\00\00\EC\03\00\00\00\00\01\00\00\00\EB\00\00\00\FD\03\00\00\00\00\01\00\00\00\02\00\00\00\FE\03\00\00\00\00\01\00\00\00\ED\00\00\00\02\04\00\00\00\00\01\00\00\00\EE\00\00\00\03\04\00\00\00\00"
@"A@" = internal global [1 x i64] zeroinitializer, align 1
@"B@" = internal global [1 x i64] zeroinitializer, align 1
@"C@" = internal global [1 x i64] zeroinitializer, align 1
@"I%" = internal global [1 x i16] zeroinitializer, align 1
@"L&" = internal global [1 x i32] zeroinitializer, align 1
@"D#" = internal global [1 x double] zeroinitializer, align 1
@$float3 = internal constant [4 x i8] c"\00\00\C0?"
@$float4 = internal constant [4 x i8] c"\00\00\10@"
@$arguments$9 = internal global [702 x i8] zeroinitializer
@$float6 = internal constant [8 x i8] c"\00\00\00\00\00\88\C3@"
@$float7 = internal constant [8 x i8] c"\00\00\00\00\00\00\F0C"
@$float8 = internal constant [8 x i8] c"\00\00\00\00\00\00\E0?"
@$float9 = internal constant [8 x i8] c"\00\00\00\00\00\00\E0\BF"
@$float10 = internal constant [4 x i8] c"\00@\1CF"
@$float11 = internal constant [4 x i8] c"\17\B7\D18"
@$float12 = internal constant [4 x i8] c"\00\00\00?"
@$float13 = internal constant [4 x i8] c"RI\9D9"
@$float14 = internal constant [8 x i8] c"\9A\99\99\99\99\99\B9?"
@$float15 = internal constant [8 x i8] c"\9A\99\99\99\99\99\F9?"
@$float16 = internal constant [4 x i8] c"33\B3?"
@$float17 = internal constant [4 x i8] c"\00\00 @"
@$float18 = internal constant [4 x i8] c"\00\00`@"
@$string19 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\03\00", ptr getelementptr (i8, ptr @$string19, i16 4), [4 x i8] c"err\00" }>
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
  br label %b3

b2:
  store i16 39, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string19)
          to label %984 unwind label %landing

b3:
  %0 = load float, ptr @$float3, !tbaa !2
  store i64 15000, ptr @"A@", !tbaa !2
  br label %b4

b4:
  %1 = load float, ptr @$float4, !tbaa !2
  store i64 22500, ptr @"B@", !tbaa !2
  br label %b5

b5:
  %2 = load i64, ptr @"A@", !tbaa !2
  %3 = load i64, ptr @"B@", !tbaa !2
  %4 = add i64 %2, %3
  %5 = xor i64 %2, %4
  %6 = xor i64 %3, %4
  %7 = and i64 %5, %6
  %8 = icmp slt i64 %7, 0
  br i1 %8, label %b6, label %b7, !prof !9

b6:
  store i16 0, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %988 unwind label %landing

b7:
  store i64 %4, ptr @"C@", !tbaa !2
  br label %b8

b8:
  %9 = load i64, ptr @"C@", !tbaa !2
  store i64 %9, ptr @$arguments$9, !tbaa !2
  %10 = load i64, ptr @$arguments$9, !tbaa !2
  store i16 1, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %10)
          to label %989 unwind label %landing

b9:
  %11 = load i64, ptr @"A@", !tbaa !2
  %12 = load i64, ptr @"B@", !tbaa !2
  %13 = sub i64 %11, %12
  %14 = xor i64 %11, %12
  %15 = xor i64 %11, %13
  %16 = and i64 %14, %15
  %17 = icmp slt i64 %16, 0
  br i1 %17, label %b10, label %b11, !prof !9

b10:
  store i16 2, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %990 unwind label %landing

b11:
  store i64 %13, ptr @"C@", !tbaa !2
  br label %b12

b12:
  %18 = load i64, ptr @"C@", !tbaa !2
  %19 = getelementptr i8, ptr @$arguments$9, i16 8
  store i64 %18, ptr %19, !tbaa !2
  %20 = getelementptr i8, ptr @$arguments$9, i16 8
  %21 = load i64, ptr %20, !tbaa !2
  store i16 3, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %21)
          to label %991 unwind label %landing

b13:
  %22 = load i64, ptr @"A@", !tbaa !2
  %23 = load i64, ptr @"B@", !tbaa !2
  %24 = sdiv i64 %22, 10000
  %25 = mul i64 %24, 10000
  %26 = sub i64 %22, %25
  %27 = sdiv i64 %23, 10000
  %28 = mul i64 %27, 10000
  %29 = sub i64 %23, %28
  %30 = mul i64 %24, %23
  %31 = mul i64 %26, %27
  %32 = add i64 %30, %31
  %33 = mul i64 %26, %29
  %34 = sdiv i64 %33, 10000
  %35 = mul i64 %34, 10000
  %36 = sub i64 %33, %35
  %37 = icmp slt i64 %36, 0
  %38 = sub i64 %34, 1
  br i1 %37, label %b14, label %b15

b14:
  %39 = getelementptr i8, ptr @$arguments$9, i16 24
  store i64 %38, ptr %39, !tbaa !2
  br label %b16

b15:
  %40 = getelementptr i8, ptr @$arguments$9, i16 24
  store i64 %34, ptr %40, !tbaa !2
  br label %b16

b16:
  %41 = getelementptr i8, ptr @$arguments$9, i16 24
  %42 = load i64, ptr %41, !tbaa !2
  %43 = add i64 %36, 10000
  br i1 %37, label %b17, label %b18

b17:
  %44 = getelementptr i8, ptr @$arguments$9, i16 32
  store i64 %43, ptr %44, !tbaa !2
  br label %b19

b18:
  %45 = getelementptr i8, ptr @$arguments$9, i16 32
  store i64 %36, ptr %45, !tbaa !2
  br label %b19

b19:
  %46 = getelementptr i8, ptr @$arguments$9, i16 32
  %47 = load i64, ptr %46, !tbaa !2
  %48 = add i64 %32, %42
  %49 = and i64 %48, 1
  %50 = icmp ne i64 %49, 0
  %51 = sext i1 %50 to i16
  %52 = icmp sgt i64 %47, 5000
  %53 = sext i1 %52 to i16
  %54 = icmp eq i64 %47, 5000
  %55 = sext i1 %54 to i16
  %56 = and i16 %55, %51
  %57 = or i16 %53, %56
  %58 = add i64 %48, 1
  %59 = icmp ne i16 %57, 0
  br i1 %59, label %b20, label %b21

b20:
  %60 = getelementptr i8, ptr @$arguments$9, i16 40
  store i64 %58, ptr %60, !tbaa !2
  br label %b22

b21:
  %61 = getelementptr i8, ptr @$arguments$9, i16 40
  store i64 %48, ptr %61, !tbaa !2
  br label %b22

b22:
  %62 = getelementptr i8, ptr @$arguments$9, i16 40
  %63 = load i64, ptr %62, !tbaa !2
  %64 = sitofp i64 %22 to double
  %65 = sitofp i64 %23 to double
  %66 = load double, ptr @$float6, !tbaa !2
  %67 = fmul double %64, %65
  %68 = fdiv double %67, %66
  %69 = sitofp i64 %63 to double
  %70 = fsub double %68, %69
  %71 = load double, ptr @$float7, !tbaa !2
  %72 = fdiv double %70, %71
  %73 = load double, ptr @$float8, !tbaa !2
  %74 = load double, ptr @$float9, !tbaa !2
  %75 = fcmp ogt double %72, %73
  %76 = sext i1 %75 to i16
  %77 = fcmp olt double %72, %74
  %78 = sext i1 %77 to i16
  %79 = or i16 %76, %78
  %80 = icmp ne i16 %79, 0
  br i1 %80, label %b23, label %b24

b23:
  %81 = getelementptr i8, ptr @$arguments$9, i16 48
  store i64 -9223372036854775808, ptr %81, !tbaa !2
  br label %b25

b24:
  %82 = getelementptr i8, ptr @$arguments$9, i16 48
  store i64 %63, ptr %82, !tbaa !2
  br label %b25

b25:
  %83 = getelementptr i8, ptr @$arguments$9, i16 48
  %84 = load i64, ptr %83, !tbaa !2
  %85 = getelementptr i8, ptr @$arguments$9, i16 16
  store i64 %84, ptr %85, !tbaa !2
  %86 = getelementptr i8, ptr @$arguments$9, i16 16
  %87 = load i64, ptr %86, !tbaa !2
  store i64 %87, ptr @"C@", !tbaa !2
  br label %b26

b26:
  %88 = load i64, ptr @"C@", !tbaa !2
  %89 = getelementptr i8, ptr @$arguments$9, i16 56
  store i64 %88, ptr %89, !tbaa !2
  %90 = getelementptr i8, ptr @$arguments$9, i16 56
  %91 = load i64, ptr %90, !tbaa !2
  store i16 5, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %91)
          to label %992 unwind label %landing

b27:
  %92 = load i64, ptr @"A@", !tbaa !2
  %93 = load i64, ptr @"B@", !tbaa !2
  %94 = sitofp i64 %92 to double
  %95 = load double, ptr @$float6, !tbaa !2
  %96 = fdiv double %94, %95
  %97 = sitofp i64 %93 to double
  %98 = load double, ptr @$float6, !tbaa !2
  %99 = fdiv double %97, %98
  %100 = fdiv double %96, %99
  %101 = fpext double %100 to x86_fp80
  %102 = load float, ptr @$float10, !tbaa !2
  %103 = fpext float %102 to x86_fp80
  %104 = fmul x86_fp80 %101, %103
  %105 = call i64 @llvm.lrint.i64.f80(x86_fp80 %104)
  store i64 %105, ptr @"C@", !tbaa !2
  br label %b28

b28:
  %106 = load i64, ptr @"C@", !tbaa !2
  %107 = getelementptr i8, ptr @$arguments$9, i16 64
  store i64 %106, ptr %107, !tbaa !2
  %108 = getelementptr i8, ptr @$arguments$9, i16 64
  %109 = load i64, ptr %108, !tbaa !2
  store i16 6, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %109)
          to label %993 unwind label %landing

b29:
  %110 = load float, ptr @$float11, !tbaa !2
  store i64 1, ptr @"A@", !tbaa !2
  br label %b30

b30:
  %111 = load float, ptr @$float12, !tbaa !2
  store i64 5000, ptr @"B@", !tbaa !2
  br label %b31

b31:
  %112 = load i64, ptr @"A@", !tbaa !2
  %113 = load i64, ptr @"B@", !tbaa !2
  %114 = sdiv i64 %112, 10000
  %115 = mul i64 %114, 10000
  %116 = sub i64 %112, %115
  %117 = sdiv i64 %113, 10000
  %118 = mul i64 %117, 10000
  %119 = sub i64 %113, %118
  %120 = mul i64 %114, %113
  %121 = mul i64 %116, %117
  %122 = add i64 %120, %121
  %123 = mul i64 %116, %119
  %124 = sdiv i64 %123, 10000
  %125 = mul i64 %124, 10000
  %126 = sub i64 %123, %125
  %127 = icmp slt i64 %126, 0
  %128 = sub i64 %124, 1
  br i1 %127, label %b32, label %b33

b32:
  %129 = getelementptr i8, ptr @$arguments$9, i16 80
  store i64 %128, ptr %129, !tbaa !2
  br label %b34

b33:
  %130 = getelementptr i8, ptr @$arguments$9, i16 80
  store i64 %124, ptr %130, !tbaa !2
  br label %b34

b34:
  %131 = getelementptr i8, ptr @$arguments$9, i16 80
  %132 = load i64, ptr %131, !tbaa !2
  %133 = add i64 %126, 10000
  br i1 %127, label %b35, label %b36

b35:
  %134 = getelementptr i8, ptr @$arguments$9, i16 88
  store i64 %133, ptr %134, !tbaa !2
  br label %b37

b36:
  %135 = getelementptr i8, ptr @$arguments$9, i16 88
  store i64 %126, ptr %135, !tbaa !2
  br label %b37

b37:
  %136 = getelementptr i8, ptr @$arguments$9, i16 88
  %137 = load i64, ptr %136, !tbaa !2
  %138 = add i64 %122, %132
  %139 = and i64 %138, 1
  %140 = icmp ne i64 %139, 0
  %141 = sext i1 %140 to i16
  %142 = icmp sgt i64 %137, 5000
  %143 = sext i1 %142 to i16
  %144 = icmp eq i64 %137, 5000
  %145 = sext i1 %144 to i16
  %146 = and i16 %145, %141
  %147 = or i16 %143, %146
  %148 = add i64 %138, 1
  %149 = icmp ne i16 %147, 0
  br i1 %149, label %b38, label %b39

b38:
  %150 = getelementptr i8, ptr @$arguments$9, i16 96
  store i64 %148, ptr %150, !tbaa !2
  br label %b40

b39:
  %151 = getelementptr i8, ptr @$arguments$9, i16 96
  store i64 %138, ptr %151, !tbaa !2
  br label %b40

b40:
  %152 = getelementptr i8, ptr @$arguments$9, i16 96
  %153 = load i64, ptr %152, !tbaa !2
  %154 = sitofp i64 %112 to double
  %155 = sitofp i64 %113 to double
  %156 = load double, ptr @$float6, !tbaa !2
  %157 = fmul double %154, %155
  %158 = fdiv double %157, %156
  %159 = sitofp i64 %153 to double
  %160 = fsub double %158, %159
  %161 = load double, ptr @$float7, !tbaa !2
  %162 = fdiv double %160, %161
  %163 = load double, ptr @$float8, !tbaa !2
  %164 = load double, ptr @$float9, !tbaa !2
  %165 = fcmp ogt double %162, %163
  %166 = sext i1 %165 to i16
  %167 = fcmp olt double %162, %164
  %168 = sext i1 %167 to i16
  %169 = or i16 %166, %168
  %170 = icmp ne i16 %169, 0
  br i1 %170, label %b41, label %b42

b41:
  %171 = getelementptr i8, ptr @$arguments$9, i16 104
  store i64 -9223372036854775808, ptr %171, !tbaa !2
  br label %b43

b42:
  %172 = getelementptr i8, ptr @$arguments$9, i16 104
  store i64 %153, ptr %172, !tbaa !2
  br label %b43

b43:
  %173 = getelementptr i8, ptr @$arguments$9, i16 104
  %174 = load i64, ptr %173, !tbaa !2
  %175 = getelementptr i8, ptr @$arguments$9, i16 72
  store i64 %174, ptr %175, !tbaa !2
  %176 = getelementptr i8, ptr @$arguments$9, i16 72
  %177 = load i64, ptr %176, !tbaa !2
  store i64 %177, ptr @"C@", !tbaa !2
  br label %b44

b44:
  %178 = load i64, ptr @"C@", !tbaa !2
  %179 = getelementptr i8, ptr @$arguments$9, i16 112
  store i64 %178, ptr %179, !tbaa !2
  %180 = getelementptr i8, ptr @$arguments$9, i16 112
  %181 = load i64, ptr %180, !tbaa !2
  store i16 8, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %181)
          to label %994 unwind label %landing

b45:
  %182 = load float, ptr @$float13, !tbaa !2
  store i64 3, ptr @"A@", !tbaa !2
  br label %b46

b46:
  %183 = load float, ptr @$float12, !tbaa !2
  store i64 5000, ptr @"B@", !tbaa !2
  br label %b47

b47:
  %184 = load i64, ptr @"A@", !tbaa !2
  %185 = load i64, ptr @"B@", !tbaa !2
  %186 = sdiv i64 %184, 10000
  %187 = mul i64 %186, 10000
  %188 = sub i64 %184, %187
  %189 = sdiv i64 %185, 10000
  %190 = mul i64 %189, 10000
  %191 = sub i64 %185, %190
  %192 = mul i64 %186, %185
  %193 = mul i64 %188, %189
  %194 = add i64 %192, %193
  %195 = mul i64 %188, %191
  %196 = sdiv i64 %195, 10000
  %197 = mul i64 %196, 10000
  %198 = sub i64 %195, %197
  %199 = icmp slt i64 %198, 0
  %200 = sub i64 %196, 1
  br i1 %199, label %b48, label %b49

b48:
  %201 = getelementptr i8, ptr @$arguments$9, i16 128
  store i64 %200, ptr %201, !tbaa !2
  br label %b50

b49:
  %202 = getelementptr i8, ptr @$arguments$9, i16 128
  store i64 %196, ptr %202, !tbaa !2
  br label %b50

b50:
  %203 = getelementptr i8, ptr @$arguments$9, i16 128
  %204 = load i64, ptr %203, !tbaa !2
  %205 = add i64 %198, 10000
  br i1 %199, label %b51, label %b52

b51:
  %206 = getelementptr i8, ptr @$arguments$9, i16 136
  store i64 %205, ptr %206, !tbaa !2
  br label %b53

b52:
  %207 = getelementptr i8, ptr @$arguments$9, i16 136
  store i64 %198, ptr %207, !tbaa !2
  br label %b53

b53:
  %208 = getelementptr i8, ptr @$arguments$9, i16 136
  %209 = load i64, ptr %208, !tbaa !2
  %210 = add i64 %194, %204
  %211 = and i64 %210, 1
  %212 = icmp ne i64 %211, 0
  %213 = sext i1 %212 to i16
  %214 = icmp sgt i64 %209, 5000
  %215 = sext i1 %214 to i16
  %216 = icmp eq i64 %209, 5000
  %217 = sext i1 %216 to i16
  %218 = and i16 %217, %213
  %219 = or i16 %215, %218
  %220 = add i64 %210, 1
  %221 = icmp ne i16 %219, 0
  br i1 %221, label %b54, label %b55

b54:
  %222 = getelementptr i8, ptr @$arguments$9, i16 144
  store i64 %220, ptr %222, !tbaa !2
  br label %b56

b55:
  %223 = getelementptr i8, ptr @$arguments$9, i16 144
  store i64 %210, ptr %223, !tbaa !2
  br label %b56

b56:
  %224 = getelementptr i8, ptr @$arguments$9, i16 144
  %225 = load i64, ptr %224, !tbaa !2
  %226 = sitofp i64 %184 to double
  %227 = sitofp i64 %185 to double
  %228 = load double, ptr @$float6, !tbaa !2
  %229 = fmul double %226, %227
  %230 = fdiv double %229, %228
  %231 = sitofp i64 %225 to double
  %232 = fsub double %230, %231
  %233 = load double, ptr @$float7, !tbaa !2
  %234 = fdiv double %232, %233
  %235 = load double, ptr @$float8, !tbaa !2
  %236 = load double, ptr @$float9, !tbaa !2
  %237 = fcmp ogt double %234, %235
  %238 = sext i1 %237 to i16
  %239 = fcmp olt double %234, %236
  %240 = sext i1 %239 to i16
  %241 = or i16 %238, %240
  %242 = icmp ne i16 %241, 0
  br i1 %242, label %b57, label %b58

b57:
  %243 = getelementptr i8, ptr @$arguments$9, i16 152
  store i64 -9223372036854775808, ptr %243, !tbaa !2
  br label %b59

b58:
  %244 = getelementptr i8, ptr @$arguments$9, i16 152
  store i64 %225, ptr %244, !tbaa !2
  br label %b59

b59:
  %245 = getelementptr i8, ptr @$arguments$9, i16 152
  %246 = load i64, ptr %245, !tbaa !2
  %247 = getelementptr i8, ptr @$arguments$9, i16 120
  store i64 %246, ptr %247, !tbaa !2
  %248 = getelementptr i8, ptr @$arguments$9, i16 120
  %249 = load i64, ptr %248, !tbaa !2
  store i64 %249, ptr @"C@", !tbaa !2
  br label %b60

b60:
  %250 = load i64, ptr @"C@", !tbaa !2
  %251 = getelementptr i8, ptr @$arguments$9, i16 160
  store i64 %250, ptr %251, !tbaa !2
  %252 = getelementptr i8, ptr @$arguments$9, i16 160
  %253 = load i64, ptr %252, !tbaa !2
  store i16 10, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %253)
          to label %995 unwind label %landing

b61:
  %254 = load float, ptr @$float11, !tbaa !2
  %255 = fneg float %254
  store i64 -1, ptr @"A@", !tbaa !2
  br label %b62

b62:
  %256 = load float, ptr @$float12, !tbaa !2
  store i64 5000, ptr @"B@", !tbaa !2
  br label %b63

b63:
  %257 = load i64, ptr @"A@", !tbaa !2
  %258 = load i64, ptr @"B@", !tbaa !2
  %259 = sdiv i64 %257, 10000
  %260 = mul i64 %259, 10000
  %261 = sub i64 %257, %260
  %262 = sdiv i64 %258, 10000
  %263 = mul i64 %262, 10000
  %264 = sub i64 %258, %263
  %265 = mul i64 %259, %258
  %266 = mul i64 %261, %262
  %267 = add i64 %265, %266
  %268 = mul i64 %261, %264
  %269 = sdiv i64 %268, 10000
  %270 = mul i64 %269, 10000
  %271 = sub i64 %268, %270
  %272 = icmp slt i64 %271, 0
  %273 = sub i64 %269, 1
  br i1 %272, label %b64, label %b65

b64:
  %274 = getelementptr i8, ptr @$arguments$9, i16 176
  store i64 %273, ptr %274, !tbaa !2
  br label %b66

b65:
  %275 = getelementptr i8, ptr @$arguments$9, i16 176
  store i64 %269, ptr %275, !tbaa !2
  br label %b66

b66:
  %276 = getelementptr i8, ptr @$arguments$9, i16 176
  %277 = load i64, ptr %276, !tbaa !2
  %278 = add i64 %271, 10000
  br i1 %272, label %b67, label %b68

b67:
  %279 = getelementptr i8, ptr @$arguments$9, i16 184
  store i64 %278, ptr %279, !tbaa !2
  br label %b69

b68:
  %280 = getelementptr i8, ptr @$arguments$9, i16 184
  store i64 %271, ptr %280, !tbaa !2
  br label %b69

b69:
  %281 = getelementptr i8, ptr @$arguments$9, i16 184
  %282 = load i64, ptr %281, !tbaa !2
  %283 = add i64 %267, %277
  %284 = and i64 %283, 1
  %285 = icmp ne i64 %284, 0
  %286 = sext i1 %285 to i16
  %287 = icmp sgt i64 %282, 5000
  %288 = sext i1 %287 to i16
  %289 = icmp eq i64 %282, 5000
  %290 = sext i1 %289 to i16
  %291 = and i16 %290, %286
  %292 = or i16 %288, %291
  %293 = add i64 %283, 1
  %294 = icmp ne i16 %292, 0
  br i1 %294, label %b70, label %b71

b70:
  %295 = getelementptr i8, ptr @$arguments$9, i16 192
  store i64 %293, ptr %295, !tbaa !2
  br label %b72

b71:
  %296 = getelementptr i8, ptr @$arguments$9, i16 192
  store i64 %283, ptr %296, !tbaa !2
  br label %b72

b72:
  %297 = getelementptr i8, ptr @$arguments$9, i16 192
  %298 = load i64, ptr %297, !tbaa !2
  %299 = sitofp i64 %257 to double
  %300 = sitofp i64 %258 to double
  %301 = load double, ptr @$float6, !tbaa !2
  %302 = fmul double %299, %300
  %303 = fdiv double %302, %301
  %304 = sitofp i64 %298 to double
  %305 = fsub double %303, %304
  %306 = load double, ptr @$float7, !tbaa !2
  %307 = fdiv double %305, %306
  %308 = load double, ptr @$float8, !tbaa !2
  %309 = load double, ptr @$float9, !tbaa !2
  %310 = fcmp ogt double %307, %308
  %311 = sext i1 %310 to i16
  %312 = fcmp olt double %307, %309
  %313 = sext i1 %312 to i16
  %314 = or i16 %311, %313
  %315 = icmp ne i16 %314, 0
  br i1 %315, label %b73, label %b74

b73:
  %316 = getelementptr i8, ptr @$arguments$9, i16 200
  store i64 -9223372036854775808, ptr %316, !tbaa !2
  br label %b75

b74:
  %317 = getelementptr i8, ptr @$arguments$9, i16 200
  store i64 %298, ptr %317, !tbaa !2
  br label %b75

b75:
  %318 = getelementptr i8, ptr @$arguments$9, i16 200
  %319 = load i64, ptr %318, !tbaa !2
  %320 = getelementptr i8, ptr @$arguments$9, i16 168
  store i64 %319, ptr %320, !tbaa !2
  %321 = getelementptr i8, ptr @$arguments$9, i16 168
  %322 = load i64, ptr %321, !tbaa !2
  store i64 %322, ptr @"C@", !tbaa !2
  br label %b76

b76:
  %323 = load i64, ptr @"C@", !tbaa !2
  %324 = getelementptr i8, ptr @$arguments$9, i16 208
  store i64 %323, ptr %324, !tbaa !2
  %325 = getelementptr i8, ptr @$arguments$9, i16 208
  %326 = load i64, ptr %325, !tbaa !2
  store i16 12, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %326)
          to label %996 unwind label %landing

b77:
  %327 = load float, ptr @$float13, !tbaa !2
  %328 = fneg float %327
  store i64 -3, ptr @"A@", !tbaa !2
  br label %b78

b78:
  %329 = load float, ptr @$float12, !tbaa !2
  store i64 5000, ptr @"B@", !tbaa !2
  br label %b79

b79:
  %330 = load i64, ptr @"A@", !tbaa !2
  %331 = load i64, ptr @"B@", !tbaa !2
  %332 = sdiv i64 %330, 10000
  %333 = mul i64 %332, 10000
  %334 = sub i64 %330, %333
  %335 = sdiv i64 %331, 10000
  %336 = mul i64 %335, 10000
  %337 = sub i64 %331, %336
  %338 = mul i64 %332, %331
  %339 = mul i64 %334, %335
  %340 = add i64 %338, %339
  %341 = mul i64 %334, %337
  %342 = sdiv i64 %341, 10000
  %343 = mul i64 %342, 10000
  %344 = sub i64 %341, %343
  %345 = icmp slt i64 %344, 0
  %346 = sub i64 %342, 1
  br i1 %345, label %b80, label %b81

b80:
  %347 = getelementptr i8, ptr @$arguments$9, i16 224
  store i64 %346, ptr %347, !tbaa !2
  br label %b82

b81:
  %348 = getelementptr i8, ptr @$arguments$9, i16 224
  store i64 %342, ptr %348, !tbaa !2
  br label %b82

b82:
  %349 = getelementptr i8, ptr @$arguments$9, i16 224
  %350 = load i64, ptr %349, !tbaa !2
  %351 = add i64 %344, 10000
  br i1 %345, label %b83, label %b84

b83:
  %352 = getelementptr i8, ptr @$arguments$9, i16 232
  store i64 %351, ptr %352, !tbaa !2
  br label %b85

b84:
  %353 = getelementptr i8, ptr @$arguments$9, i16 232
  store i64 %344, ptr %353, !tbaa !2
  br label %b85

b85:
  %354 = getelementptr i8, ptr @$arguments$9, i16 232
  %355 = load i64, ptr %354, !tbaa !2
  %356 = add i64 %340, %350
  %357 = and i64 %356, 1
  %358 = icmp ne i64 %357, 0
  %359 = sext i1 %358 to i16
  %360 = icmp sgt i64 %355, 5000
  %361 = sext i1 %360 to i16
  %362 = icmp eq i64 %355, 5000
  %363 = sext i1 %362 to i16
  %364 = and i16 %363, %359
  %365 = or i16 %361, %364
  %366 = add i64 %356, 1
  %367 = icmp ne i16 %365, 0
  br i1 %367, label %b86, label %b87

b86:
  %368 = getelementptr i8, ptr @$arguments$9, i16 240
  store i64 %366, ptr %368, !tbaa !2
  br label %b88

b87:
  %369 = getelementptr i8, ptr @$arguments$9, i16 240
  store i64 %356, ptr %369, !tbaa !2
  br label %b88

b88:
  %370 = getelementptr i8, ptr @$arguments$9, i16 240
  %371 = load i64, ptr %370, !tbaa !2
  %372 = sitofp i64 %330 to double
  %373 = sitofp i64 %331 to double
  %374 = load double, ptr @$float6, !tbaa !2
  %375 = fmul double %372, %373
  %376 = fdiv double %375, %374
  %377 = sitofp i64 %371 to double
  %378 = fsub double %376, %377
  %379 = load double, ptr @$float7, !tbaa !2
  %380 = fdiv double %378, %379
  %381 = load double, ptr @$float8, !tbaa !2
  %382 = load double, ptr @$float9, !tbaa !2
  %383 = fcmp ogt double %380, %381
  %384 = sext i1 %383 to i16
  %385 = fcmp olt double %380, %382
  %386 = sext i1 %385 to i16
  %387 = or i16 %384, %386
  %388 = icmp ne i16 %387, 0
  br i1 %388, label %b89, label %b90

b89:
  %389 = getelementptr i8, ptr @$arguments$9, i16 248
  store i64 -9223372036854775808, ptr %389, !tbaa !2
  br label %b91

b90:
  %390 = getelementptr i8, ptr @$arguments$9, i16 248
  store i64 %371, ptr %390, !tbaa !2
  br label %b91

b91:
  %391 = getelementptr i8, ptr @$arguments$9, i16 248
  %392 = load i64, ptr %391, !tbaa !2
  %393 = getelementptr i8, ptr @$arguments$9, i16 216
  store i64 %392, ptr %393, !tbaa !2
  %394 = getelementptr i8, ptr @$arguments$9, i16 216
  %395 = load i64, ptr %394, !tbaa !2
  store i64 %395, ptr @"C@", !tbaa !2
  br label %b92

b92:
  %396 = load i64, ptr @"C@", !tbaa !2
  %397 = getelementptr i8, ptr @$arguments$9, i16 256
  store i64 %396, ptr %397, !tbaa !2
  %398 = getelementptr i8, ptr @$arguments$9, i16 256
  %399 = load i64, ptr %398, !tbaa !2
  store i16 14, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %399)
          to label %997 unwind label %landing

b93:
  %400 = load float, ptr @$float11, !tbaa !2
  store i64 1, ptr @"A@", !tbaa !2
  br label %b94

b94:
  %401 = load float, ptr @$float11, !tbaa !2
  store i64 1, ptr @"B@", !tbaa !2
  br label %b95

b95:
  %402 = load i64, ptr @"A@", !tbaa !2
  %403 = load i64, ptr @"B@", !tbaa !2
  %404 = sdiv i64 %402, 10000
  %405 = mul i64 %404, 10000
  %406 = sub i64 %402, %405
  %407 = sdiv i64 %403, 10000
  %408 = mul i64 %407, 10000
  %409 = sub i64 %403, %408
  %410 = mul i64 %404, %403
  %411 = mul i64 %406, %407
  %412 = add i64 %410, %411
  %413 = mul i64 %406, %409
  %414 = sdiv i64 %413, 10000
  %415 = mul i64 %414, 10000
  %416 = sub i64 %413, %415
  %417 = icmp slt i64 %416, 0
  %418 = sub i64 %414, 1
  br i1 %417, label %b96, label %b97

b96:
  %419 = getelementptr i8, ptr @$arguments$9, i16 272
  store i64 %418, ptr %419, !tbaa !2
  br label %b98

b97:
  %420 = getelementptr i8, ptr @$arguments$9, i16 272
  store i64 %414, ptr %420, !tbaa !2
  br label %b98

b98:
  %421 = getelementptr i8, ptr @$arguments$9, i16 272
  %422 = load i64, ptr %421, !tbaa !2
  %423 = add i64 %416, 10000
  br i1 %417, label %b99, label %b100

b99:
  %424 = getelementptr i8, ptr @$arguments$9, i16 280
  store i64 %423, ptr %424, !tbaa !2
  br label %b101

b100:
  %425 = getelementptr i8, ptr @$arguments$9, i16 280
  store i64 %416, ptr %425, !tbaa !2
  br label %b101

b101:
  %426 = getelementptr i8, ptr @$arguments$9, i16 280
  %427 = load i64, ptr %426, !tbaa !2
  %428 = add i64 %412, %422
  %429 = and i64 %428, 1
  %430 = icmp ne i64 %429, 0
  %431 = sext i1 %430 to i16
  %432 = icmp sgt i64 %427, 5000
  %433 = sext i1 %432 to i16
  %434 = icmp eq i64 %427, 5000
  %435 = sext i1 %434 to i16
  %436 = and i16 %435, %431
  %437 = or i16 %433, %436
  %438 = add i64 %428, 1
  %439 = icmp ne i16 %437, 0
  br i1 %439, label %b102, label %b103

b102:
  %440 = getelementptr i8, ptr @$arguments$9, i16 288
  store i64 %438, ptr %440, !tbaa !2
  br label %b104

b103:
  %441 = getelementptr i8, ptr @$arguments$9, i16 288
  store i64 %428, ptr %441, !tbaa !2
  br label %b104

b104:
  %442 = getelementptr i8, ptr @$arguments$9, i16 288
  %443 = load i64, ptr %442, !tbaa !2
  %444 = sitofp i64 %402 to double
  %445 = sitofp i64 %403 to double
  %446 = load double, ptr @$float6, !tbaa !2
  %447 = fmul double %444, %445
  %448 = fdiv double %447, %446
  %449 = sitofp i64 %443 to double
  %450 = fsub double %448, %449
  %451 = load double, ptr @$float7, !tbaa !2
  %452 = fdiv double %450, %451
  %453 = load double, ptr @$float8, !tbaa !2
  %454 = load double, ptr @$float9, !tbaa !2
  %455 = fcmp ogt double %452, %453
  %456 = sext i1 %455 to i16
  %457 = fcmp olt double %452, %454
  %458 = sext i1 %457 to i16
  %459 = or i16 %456, %458
  %460 = icmp ne i16 %459, 0
  br i1 %460, label %b105, label %b106

b105:
  %461 = getelementptr i8, ptr @$arguments$9, i16 296
  store i64 -9223372036854775808, ptr %461, !tbaa !2
  br label %b107

b106:
  %462 = getelementptr i8, ptr @$arguments$9, i16 296
  store i64 %443, ptr %462, !tbaa !2
  br label %b107

b107:
  %463 = getelementptr i8, ptr @$arguments$9, i16 296
  %464 = load i64, ptr %463, !tbaa !2
  %465 = getelementptr i8, ptr @$arguments$9, i16 264
  store i64 %464, ptr %465, !tbaa !2
  %466 = getelementptr i8, ptr @$arguments$9, i16 264
  %467 = load i64, ptr %466, !tbaa !2
  store i64 %467, ptr @"C@", !tbaa !2
  br label %b108

b108:
  %468 = load i64, ptr @"C@", !tbaa !2
  %469 = getelementptr i8, ptr @$arguments$9, i16 304
  store i64 %468, ptr %469, !tbaa !2
  %470 = getelementptr i8, ptr @$arguments$9, i16 304
  %471 = load i64, ptr %470, !tbaa !2
  store i16 16, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %471)
          to label %998 unwind label %landing

b109:
  store i64 9223372036854775807, ptr @"A@", !tbaa !2
  br label %b110

b110:
  store i64 10000, ptr @"B@", !tbaa !2
  br label %b111

b111:
  %472 = load i64, ptr @"A@", !tbaa !2
  %473 = load i64, ptr @"B@", !tbaa !2
  %474 = add i64 %472, %473
  %475 = xor i64 %472, %474
  %476 = xor i64 %473, %474
  %477 = and i64 %475, %476
  %478 = icmp slt i64 %477, 0
  br i1 %478, label %b112, label %b113, !prof !9

b112:
  store i16 17, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %999 unwind label %landing

b113:
  store i64 %474, ptr @"C@", !tbaa !2
  br label %b114

b114:
  %479 = load i64, ptr @"C@", !tbaa !2
  %480 = getelementptr i8, ptr @$arguments$9, i16 312
  store i64 %479, ptr %480, !tbaa !2
  %481 = getelementptr i8, ptr @$arguments$9, i16 312
  %482 = load i64, ptr %481, !tbaa !2
  store i16 18, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %482)
          to label %1000 unwind label %landing

b115:
  store i64 9223372036854775807, ptr @"A@", !tbaa !2
  br label %b116

b116:
  store i64 20000, ptr @"B@", !tbaa !2
  br label %b117

b117:
  %483 = load i64, ptr @"A@", !tbaa !2
  %484 = load i64, ptr @"B@", !tbaa !2
  %485 = sdiv i64 %483, 10000
  %486 = mul i64 %485, 10000
  %487 = sub i64 %483, %486
  %488 = sdiv i64 %484, 10000
  %489 = mul i64 %488, 10000
  %490 = sub i64 %484, %489
  %491 = mul i64 %485, %484
  %492 = mul i64 %487, %488
  %493 = add i64 %491, %492
  %494 = mul i64 %487, %490
  %495 = sdiv i64 %494, 10000
  %496 = mul i64 %495, 10000
  %497 = sub i64 %494, %496
  %498 = icmp slt i64 %497, 0
  %499 = sub i64 %495, 1
  br i1 %498, label %b118, label %b119

b118:
  %500 = getelementptr i8, ptr @$arguments$9, i16 328
  store i64 %499, ptr %500, !tbaa !2
  br label %b120

b119:
  %501 = getelementptr i8, ptr @$arguments$9, i16 328
  store i64 %495, ptr %501, !tbaa !2
  br label %b120

b120:
  %502 = getelementptr i8, ptr @$arguments$9, i16 328
  %503 = load i64, ptr %502, !tbaa !2
  %504 = add i64 %497, 10000
  br i1 %498, label %b121, label %b122

b121:
  %505 = getelementptr i8, ptr @$arguments$9, i16 336
  store i64 %504, ptr %505, !tbaa !2
  br label %b123

b122:
  %506 = getelementptr i8, ptr @$arguments$9, i16 336
  store i64 %497, ptr %506, !tbaa !2
  br label %b123

b123:
  %507 = getelementptr i8, ptr @$arguments$9, i16 336
  %508 = load i64, ptr %507, !tbaa !2
  %509 = add i64 %493, %503
  %510 = and i64 %509, 1
  %511 = icmp ne i64 %510, 0
  %512 = sext i1 %511 to i16
  %513 = icmp sgt i64 %508, 5000
  %514 = sext i1 %513 to i16
  %515 = icmp eq i64 %508, 5000
  %516 = sext i1 %515 to i16
  %517 = and i16 %516, %512
  %518 = or i16 %514, %517
  %519 = add i64 %509, 1
  %520 = icmp ne i16 %518, 0
  br i1 %520, label %b124, label %b125

b124:
  %521 = getelementptr i8, ptr @$arguments$9, i16 344
  store i64 %519, ptr %521, !tbaa !2
  br label %b126

b125:
  %522 = getelementptr i8, ptr @$arguments$9, i16 344
  store i64 %509, ptr %522, !tbaa !2
  br label %b126

b126:
  %523 = getelementptr i8, ptr @$arguments$9, i16 344
  %524 = load i64, ptr %523, !tbaa !2
  %525 = sitofp i64 %483 to double
  %526 = sitofp i64 %484 to double
  %527 = load double, ptr @$float6, !tbaa !2
  %528 = fmul double %525, %526
  %529 = fdiv double %528, %527
  %530 = sitofp i64 %524 to double
  %531 = fsub double %529, %530
  %532 = load double, ptr @$float7, !tbaa !2
  %533 = fdiv double %531, %532
  %534 = load double, ptr @$float8, !tbaa !2
  %535 = load double, ptr @$float9, !tbaa !2
  %536 = fcmp ogt double %533, %534
  %537 = sext i1 %536 to i16
  %538 = fcmp olt double %533, %535
  %539 = sext i1 %538 to i16
  %540 = or i16 %537, %539
  %541 = icmp ne i16 %540, 0
  br i1 %541, label %b127, label %b128

b127:
  %542 = getelementptr i8, ptr @$arguments$9, i16 352
  store i64 -9223372036854775808, ptr %542, !tbaa !2
  br label %b129

b128:
  %543 = getelementptr i8, ptr @$arguments$9, i16 352
  store i64 %524, ptr %543, !tbaa !2
  br label %b129

b129:
  %544 = getelementptr i8, ptr @$arguments$9, i16 352
  %545 = load i64, ptr %544, !tbaa !2
  %546 = getelementptr i8, ptr @$arguments$9, i16 320
  store i64 %545, ptr %546, !tbaa !2
  %547 = getelementptr i8, ptr @$arguments$9, i16 320
  %548 = load i64, ptr %547, !tbaa !2
  store i64 %548, ptr @"C@", !tbaa !2
  br label %b130

b130:
  %549 = load i64, ptr @"C@", !tbaa !2
  %550 = getelementptr i8, ptr @$arguments$9, i16 360
  store i64 %549, ptr %550, !tbaa !2
  %551 = getelementptr i8, ptr @$arguments$9, i16 360
  %552 = load i64, ptr %551, !tbaa !2
  store i16 20, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %552)
          to label %1001 unwind label %landing

b131:
  store i64 9223372036854775807, ptr @"A@", !tbaa !2
  br label %b132

b132:
  store i64 10001, ptr @"B@", !tbaa !2
  br label %b133

b133:
  %553 = load i64, ptr @"A@", !tbaa !2
  %554 = load i64, ptr @"B@", !tbaa !2
  %555 = sdiv i64 %553, 10000
  %556 = mul i64 %555, 10000
  %557 = sub i64 %553, %556
  %558 = sdiv i64 %554, 10000
  %559 = mul i64 %558, 10000
  %560 = sub i64 %554, %559
  %561 = mul i64 %555, %554
  %562 = mul i64 %557, %558
  %563 = add i64 %561, %562
  %564 = mul i64 %557, %560
  %565 = sdiv i64 %564, 10000
  %566 = mul i64 %565, 10000
  %567 = sub i64 %564, %566
  %568 = icmp slt i64 %567, 0
  %569 = sub i64 %565, 1
  br i1 %568, label %b134, label %b135

b134:
  %570 = getelementptr i8, ptr @$arguments$9, i16 376
  store i64 %569, ptr %570, !tbaa !2
  br label %b136

b135:
  %571 = getelementptr i8, ptr @$arguments$9, i16 376
  store i64 %565, ptr %571, !tbaa !2
  br label %b136

b136:
  %572 = getelementptr i8, ptr @$arguments$9, i16 376
  %573 = load i64, ptr %572, !tbaa !2
  %574 = add i64 %567, 10000
  br i1 %568, label %b137, label %b138

b137:
  %575 = getelementptr i8, ptr @$arguments$9, i16 384
  store i64 %574, ptr %575, !tbaa !2
  br label %b139

b138:
  %576 = getelementptr i8, ptr @$arguments$9, i16 384
  store i64 %567, ptr %576, !tbaa !2
  br label %b139

b139:
  %577 = getelementptr i8, ptr @$arguments$9, i16 384
  %578 = load i64, ptr %577, !tbaa !2
  %579 = add i64 %563, %573
  %580 = and i64 %579, 1
  %581 = icmp ne i64 %580, 0
  %582 = sext i1 %581 to i16
  %583 = icmp sgt i64 %578, 5000
  %584 = sext i1 %583 to i16
  %585 = icmp eq i64 %578, 5000
  %586 = sext i1 %585 to i16
  %587 = and i16 %586, %582
  %588 = or i16 %584, %587
  %589 = add i64 %579, 1
  %590 = icmp ne i16 %588, 0
  br i1 %590, label %b140, label %b141

b140:
  %591 = getelementptr i8, ptr @$arguments$9, i16 392
  store i64 %589, ptr %591, !tbaa !2
  br label %b142

b141:
  %592 = getelementptr i8, ptr @$arguments$9, i16 392
  store i64 %579, ptr %592, !tbaa !2
  br label %b142

b142:
  %593 = getelementptr i8, ptr @$arguments$9, i16 392
  %594 = load i64, ptr %593, !tbaa !2
  %595 = sitofp i64 %553 to double
  %596 = sitofp i64 %554 to double
  %597 = load double, ptr @$float6, !tbaa !2
  %598 = fmul double %595, %596
  %599 = fdiv double %598, %597
  %600 = sitofp i64 %594 to double
  %601 = fsub double %599, %600
  %602 = load double, ptr @$float7, !tbaa !2
  %603 = fdiv double %601, %602
  %604 = load double, ptr @$float8, !tbaa !2
  %605 = load double, ptr @$float9, !tbaa !2
  %606 = fcmp ogt double %603, %604
  %607 = sext i1 %606 to i16
  %608 = fcmp olt double %603, %605
  %609 = sext i1 %608 to i16
  %610 = or i16 %607, %609
  %611 = icmp ne i16 %610, 0
  br i1 %611, label %b143, label %b144

b143:
  %612 = getelementptr i8, ptr @$arguments$9, i16 400
  store i64 -9223372036854775808, ptr %612, !tbaa !2
  br label %b145

b144:
  %613 = getelementptr i8, ptr @$arguments$9, i16 400
  store i64 %594, ptr %613, !tbaa !2
  br label %b145

b145:
  %614 = getelementptr i8, ptr @$arguments$9, i16 400
  %615 = load i64, ptr %614, !tbaa !2
  %616 = getelementptr i8, ptr @$arguments$9, i16 368
  store i64 %615, ptr %616, !tbaa !2
  %617 = getelementptr i8, ptr @$arguments$9, i16 368
  %618 = load i64, ptr %617, !tbaa !2
  store i64 %618, ptr @"C@", !tbaa !2
  br label %b146

b146:
  %619 = load i64, ptr @"C@", !tbaa !2
  %620 = getelementptr i8, ptr @$arguments$9, i16 408
  store i64 %619, ptr %620, !tbaa !2
  %621 = getelementptr i8, ptr @$arguments$9, i16 408
  %622 = load i64, ptr %621, !tbaa !2
  store i16 22, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %622)
          to label %1002 unwind label %landing

b147:
  store i64 -9223372036854775807, ptr @"A@", !tbaa !2
  br label %b148

b148:
  store i64 10000, ptr @"B@", !tbaa !2
  br label %b149

b149:
  %623 = load i64, ptr @"A@", !tbaa !2
  %624 = load i64, ptr @"B@", !tbaa !2
  %625 = sub i64 %623, %624
  %626 = xor i64 %623, %624
  %627 = xor i64 %623, %625
  %628 = and i64 %626, %627
  %629 = icmp slt i64 %628, 0
  br i1 %629, label %b150, label %b151, !prof !9

b150:
  store i16 23, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %1003 unwind label %landing

b151:
  store i64 %625, ptr @"C@", !tbaa !2
  br label %b152

b152:
  %630 = load i64, ptr @"C@", !tbaa !2
  %631 = getelementptr i8, ptr @$arguments$9, i16 416
  store i64 %630, ptr %631, !tbaa !2
  %632 = getelementptr i8, ptr @$arguments$9, i16 416
  %633 = load i64, ptr %632, !tbaa !2
  store i16 24, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %633)
          to label %1004 unwind label %landing

b153:
  store i64 10000000000, ptr @"A@", !tbaa !2
  br label %b154

b154:
  store i64 10000000000, ptr @"B@", !tbaa !2
  br label %b155

b155:
  %634 = load i64, ptr @"A@", !tbaa !2
  %635 = load i64, ptr @"B@", !tbaa !2
  %636 = sdiv i64 %634, 10000
  %637 = mul i64 %636, 10000
  %638 = sub i64 %634, %637
  %639 = sdiv i64 %635, 10000
  %640 = mul i64 %639, 10000
  %641 = sub i64 %635, %640
  %642 = mul i64 %636, %635
  %643 = mul i64 %638, %639
  %644 = add i64 %642, %643
  %645 = mul i64 %638, %641
  %646 = sdiv i64 %645, 10000
  %647 = mul i64 %646, 10000
  %648 = sub i64 %645, %647
  %649 = icmp slt i64 %648, 0
  %650 = sub i64 %646, 1
  br i1 %649, label %b156, label %b157

b156:
  %651 = getelementptr i8, ptr @$arguments$9, i16 432
  store i64 %650, ptr %651, !tbaa !2
  br label %b158

b157:
  %652 = getelementptr i8, ptr @$arguments$9, i16 432
  store i64 %646, ptr %652, !tbaa !2
  br label %b158

b158:
  %653 = getelementptr i8, ptr @$arguments$9, i16 432
  %654 = load i64, ptr %653, !tbaa !2
  %655 = add i64 %648, 10000
  br i1 %649, label %b159, label %b160

b159:
  %656 = getelementptr i8, ptr @$arguments$9, i16 440
  store i64 %655, ptr %656, !tbaa !2
  br label %b161

b160:
  %657 = getelementptr i8, ptr @$arguments$9, i16 440
  store i64 %648, ptr %657, !tbaa !2
  br label %b161

b161:
  %658 = getelementptr i8, ptr @$arguments$9, i16 440
  %659 = load i64, ptr %658, !tbaa !2
  %660 = add i64 %644, %654
  %661 = and i64 %660, 1
  %662 = icmp ne i64 %661, 0
  %663 = sext i1 %662 to i16
  %664 = icmp sgt i64 %659, 5000
  %665 = sext i1 %664 to i16
  %666 = icmp eq i64 %659, 5000
  %667 = sext i1 %666 to i16
  %668 = and i16 %667, %663
  %669 = or i16 %665, %668
  %670 = add i64 %660, 1
  %671 = icmp ne i16 %669, 0
  br i1 %671, label %b162, label %b163

b162:
  %672 = getelementptr i8, ptr @$arguments$9, i16 448
  store i64 %670, ptr %672, !tbaa !2
  br label %b164

b163:
  %673 = getelementptr i8, ptr @$arguments$9, i16 448
  store i64 %660, ptr %673, !tbaa !2
  br label %b164

b164:
  %674 = getelementptr i8, ptr @$arguments$9, i16 448
  %675 = load i64, ptr %674, !tbaa !2
  %676 = sitofp i64 %634 to double
  %677 = sitofp i64 %635 to double
  %678 = load double, ptr @$float6, !tbaa !2
  %679 = fmul double %676, %677
  %680 = fdiv double %679, %678
  %681 = sitofp i64 %675 to double
  %682 = fsub double %680, %681
  %683 = load double, ptr @$float7, !tbaa !2
  %684 = fdiv double %682, %683
  %685 = load double, ptr @$float8, !tbaa !2
  %686 = load double, ptr @$float9, !tbaa !2
  %687 = fcmp ogt double %684, %685
  %688 = sext i1 %687 to i16
  %689 = fcmp olt double %684, %686
  %690 = sext i1 %689 to i16
  %691 = or i16 %688, %690
  %692 = icmp ne i16 %691, 0
  br i1 %692, label %b165, label %b166

b165:
  %693 = getelementptr i8, ptr @$arguments$9, i16 456
  store i64 -9223372036854775808, ptr %693, !tbaa !2
  br label %b167

b166:
  %694 = getelementptr i8, ptr @$arguments$9, i16 456
  store i64 %675, ptr %694, !tbaa !2
  br label %b167

b167:
  %695 = getelementptr i8, ptr @$arguments$9, i16 456
  %696 = load i64, ptr %695, !tbaa !2
  %697 = getelementptr i8, ptr @$arguments$9, i16 424
  store i64 %696, ptr %697, !tbaa !2
  %698 = getelementptr i8, ptr @$arguments$9, i16 424
  %699 = load i64, ptr %698, !tbaa !2
  store i64 %699, ptr @"C@", !tbaa !2
  br label %b168

b168:
  %700 = load i64, ptr @"C@", !tbaa !2
  %701 = getelementptr i8, ptr @$arguments$9, i16 464
  store i64 %700, ptr %701, !tbaa !2
  %702 = getelementptr i8, ptr @$arguments$9, i16 464
  %703 = load i64, ptr %702, !tbaa !2
  store i16 26, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %703)
          to label %1005 unwind label %landing

b169:
  store i64 10000000000, ptr @"A@", !tbaa !2
  br label %b170

b170:
  store i64 100000000000, ptr @"B@", !tbaa !2
  br label %b171

b171:
  %704 = load i64, ptr @"A@", !tbaa !2
  %705 = load i64, ptr @"B@", !tbaa !2
  %706 = sdiv i64 %704, 10000
  %707 = mul i64 %706, 10000
  %708 = sub i64 %704, %707
  %709 = sdiv i64 %705, 10000
  %710 = mul i64 %709, 10000
  %711 = sub i64 %705, %710
  %712 = mul i64 %706, %705
  %713 = mul i64 %708, %709
  %714 = add i64 %712, %713
  %715 = mul i64 %708, %711
  %716 = sdiv i64 %715, 10000
  %717 = mul i64 %716, 10000
  %718 = sub i64 %715, %717
  %719 = icmp slt i64 %718, 0
  %720 = sub i64 %716, 1
  br i1 %719, label %b172, label %b173

b172:
  %721 = getelementptr i8, ptr @$arguments$9, i16 480
  store i64 %720, ptr %721, !tbaa !2
  br label %b174

b173:
  %722 = getelementptr i8, ptr @$arguments$9, i16 480
  store i64 %716, ptr %722, !tbaa !2
  br label %b174

b174:
  %723 = getelementptr i8, ptr @$arguments$9, i16 480
  %724 = load i64, ptr %723, !tbaa !2
  %725 = add i64 %718, 10000
  br i1 %719, label %b175, label %b176

b175:
  %726 = getelementptr i8, ptr @$arguments$9, i16 488
  store i64 %725, ptr %726, !tbaa !2
  br label %b177

b176:
  %727 = getelementptr i8, ptr @$arguments$9, i16 488
  store i64 %718, ptr %727, !tbaa !2
  br label %b177

b177:
  %728 = getelementptr i8, ptr @$arguments$9, i16 488
  %729 = load i64, ptr %728, !tbaa !2
  %730 = add i64 %714, %724
  %731 = and i64 %730, 1
  %732 = icmp ne i64 %731, 0
  %733 = sext i1 %732 to i16
  %734 = icmp sgt i64 %729, 5000
  %735 = sext i1 %734 to i16
  %736 = icmp eq i64 %729, 5000
  %737 = sext i1 %736 to i16
  %738 = and i16 %737, %733
  %739 = or i16 %735, %738
  %740 = add i64 %730, 1
  %741 = icmp ne i16 %739, 0
  br i1 %741, label %b178, label %b179

b178:
  %742 = getelementptr i8, ptr @$arguments$9, i16 496
  store i64 %740, ptr %742, !tbaa !2
  br label %b180

b179:
  %743 = getelementptr i8, ptr @$arguments$9, i16 496
  store i64 %730, ptr %743, !tbaa !2
  br label %b180

b180:
  %744 = getelementptr i8, ptr @$arguments$9, i16 496
  %745 = load i64, ptr %744, !tbaa !2
  %746 = sitofp i64 %704 to double
  %747 = sitofp i64 %705 to double
  %748 = load double, ptr @$float6, !tbaa !2
  %749 = fmul double %746, %747
  %750 = fdiv double %749, %748
  %751 = sitofp i64 %745 to double
  %752 = fsub double %750, %751
  %753 = load double, ptr @$float7, !tbaa !2
  %754 = fdiv double %752, %753
  %755 = load double, ptr @$float8, !tbaa !2
  %756 = load double, ptr @$float9, !tbaa !2
  %757 = fcmp ogt double %754, %755
  %758 = sext i1 %757 to i16
  %759 = fcmp olt double %754, %756
  %760 = sext i1 %759 to i16
  %761 = or i16 %758, %760
  %762 = icmp ne i16 %761, 0
  br i1 %762, label %b181, label %b182

b181:
  %763 = getelementptr i8, ptr @$arguments$9, i16 504
  store i64 -9223372036854775808, ptr %763, !tbaa !2
  br label %b183

b182:
  %764 = getelementptr i8, ptr @$arguments$9, i16 504
  store i64 %745, ptr %764, !tbaa !2
  br label %b183

b183:
  %765 = getelementptr i8, ptr @$arguments$9, i16 504
  %766 = load i64, ptr %765, !tbaa !2
  %767 = getelementptr i8, ptr @$arguments$9, i16 472
  store i64 %766, ptr %767, !tbaa !2
  %768 = getelementptr i8, ptr @$arguments$9, i16 472
  %769 = load i64, ptr %768, !tbaa !2
  store i64 %769, ptr @"C@", !tbaa !2
  br label %b184

b184:
  %770 = load i64, ptr @"C@", !tbaa !2
  %771 = getelementptr i8, ptr @$arguments$9, i16 512
  store i64 %770, ptr %771, !tbaa !2
  %772 = getelementptr i8, ptr @$arguments$9, i16 512
  %773 = load i64, ptr %772, !tbaa !2
  store i16 28, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %773)
          to label %1006 unwind label %landing

b185:
  store i64 50000, ptr @"A@", !tbaa !2
  br label %b186

b186:
  store i64 0, ptr @"B@", !tbaa !2
  br label %b187

b187:
  %774 = load i64, ptr @"A@", !tbaa !2
  %775 = load i64, ptr @"B@", !tbaa !2
  %776 = sitofp i64 %774 to double
  %777 = load double, ptr @$float6, !tbaa !2
  %778 = fdiv double %776, %777
  %779 = sitofp i64 %775 to double
  %780 = load double, ptr @$float6, !tbaa !2
  %781 = fdiv double %779, %780
  %782 = fdiv double %778, %781
  %783 = fpext double %782 to x86_fp80
  %784 = load float, ptr @$float10, !tbaa !2
  %785 = fpext float %784 to x86_fp80
  %786 = fmul x86_fp80 %783, %785
  %787 = call i64 @llvm.lrint.i64.f80(x86_fp80 %786)
  store i64 %787, ptr @"C@", !tbaa !2
  br label %b188

b188:
  %788 = load i64, ptr @"C@", !tbaa !2
  %789 = getelementptr i8, ptr @$arguments$9, i16 520
  store i64 %788, ptr %789, !tbaa !2
  %790 = getelementptr i8, ptr @$arguments$9, i16 520
  %791 = load i64, ptr %790, !tbaa !2
  store i16 29, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %791)
          to label %1007 unwind label %landing

b189:
  %792 = load i64, ptr @"A@", !tbaa !2
  %793 = add i64 %792, 10000
  %794 = xor i64 %792, %793
  %795 = xor i64 10000, %793
  %796 = and i64 %794, %795
  %797 = icmp slt i64 %796, 0
  br i1 %797, label %b190, label %b191, !prof !9

b190:
  store i16 30, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %1091 unwind label %landing

b191:
  %798 = getelementptr i8, ptr @$arguments$9, i16 528
  store i64 %793, ptr %798, !tbaa !2
  %799 = getelementptr i8, ptr @$arguments$9, i16 528
  %800 = load i64, ptr %799, !tbaa !2
  store i16 30, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSCY(i64 %800)
          to label %1008 unwind label %landing

b192:
  %801 = getelementptr i8, ptr @$arguments$9, i16 544
  store i64 %1021, ptr %801, !tbaa !2
  br label %b194

b193:
  %802 = getelementptr i8, ptr @$arguments$9, i16 544
  store i64 %1017, ptr %802, !tbaa !2
  br label %b194

b194:
  %803 = getelementptr i8, ptr @$arguments$9, i16 544
  %804 = load i64, ptr %803, !tbaa !2
  %805 = add i64 %1019, 10000
  br i1 %1020, label %b195, label %b196

b195:
  %806 = getelementptr i8, ptr @$arguments$9, i16 552
  store i64 %805, ptr %806, !tbaa !2
  br label %b197

b196:
  %807 = getelementptr i8, ptr @$arguments$9, i16 552
  store i64 %1019, ptr %807, !tbaa !2
  br label %b197

b197:
  %808 = getelementptr i8, ptr @$arguments$9, i16 552
  %809 = load i64, ptr %808, !tbaa !2
  %810 = add i64 %1015, %804
  %811 = and i64 %810, 1
  %812 = icmp ne i64 %811, 0
  %813 = sext i1 %812 to i16
  %814 = icmp sgt i64 %809, 5000
  %815 = sext i1 %814 to i16
  %816 = icmp eq i64 %809, 5000
  %817 = sext i1 %816 to i16
  %818 = and i16 %817, %813
  %819 = or i16 %815, %818
  %820 = add i64 %810, 1
  %821 = icmp ne i16 %819, 0
  br i1 %821, label %b198, label %b199

b198:
  %822 = getelementptr i8, ptr @$arguments$9, i16 560
  store i64 %820, ptr %822, !tbaa !2
  br label %b200

b199:
  %823 = getelementptr i8, ptr @$arguments$9, i16 560
  store i64 %810, ptr %823, !tbaa !2
  br label %b200

b200:
  %824 = getelementptr i8, ptr @$arguments$9, i16 560
  %825 = load i64, ptr %824, !tbaa !2
  %826 = sitofp i64 %1009 to double
  %827 = load double, ptr @$float6, !tbaa !2
  %828 = fmul double %826, 2.000000e+04
  %829 = fdiv double %828, %827
  %830 = sitofp i64 %825 to double
  %831 = fsub double %829, %830
  %832 = load double, ptr @$float7, !tbaa !2
  %833 = fdiv double %831, %832
  %834 = load double, ptr @$float8, !tbaa !2
  %835 = load double, ptr @$float9, !tbaa !2
  %836 = fcmp ogt double %833, %834
  %837 = sext i1 %836 to i16
  %838 = fcmp olt double %833, %835
  %839 = sext i1 %838 to i16
  %840 = or i16 %837, %839
  %841 = icmp ne i16 %840, 0
  br i1 %841, label %b201, label %b202

b201:
  %842 = getelementptr i8, ptr @$arguments$9, i16 568
  store i64 -9223372036854775808, ptr %842, !tbaa !2
  br label %b203

b202:
  %843 = getelementptr i8, ptr @$arguments$9, i16 568
  store i64 %825, ptr %843, !tbaa !2
  br label %b203

b203:
  %844 = getelementptr i8, ptr @$arguments$9, i16 568
  %845 = load i64, ptr %844, !tbaa !2
  %846 = getelementptr i8, ptr @$arguments$9, i16 536
  store i64 %845, ptr %846, !tbaa !2
  %847 = getelementptr i8, ptr @$arguments$9, i16 536
  %848 = load i64, ptr %847, !tbaa !2
  %849 = getelementptr i8, ptr @$arguments$9, i16 576
  store i64 %848, ptr %849, !tbaa !2
  %850 = getelementptr i8, ptr @$arguments$9, i16 576
  %851 = load i64, ptr %850, !tbaa !2
  store i16 30, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSCY(i64 %851)
          to label %1022 unwind label %landing

b204:
  %852 = getelementptr i8, ptr @$arguments$9, i16 618
  store i64 %1078, ptr %852, !tbaa !2
  br label %b206

b205:
  %853 = getelementptr i8, ptr @$arguments$9, i16 618
  store i64 %1074, ptr %853, !tbaa !2
  br label %b206

b206:
  %854 = getelementptr i8, ptr @$arguments$9, i16 618
  %855 = load i64, ptr %854, !tbaa !2
  %856 = add i64 %1076, 10000
  br i1 %1077, label %b207, label %b208

b207:
  %857 = getelementptr i8, ptr @$arguments$9, i16 626
  store i64 %856, ptr %857, !tbaa !2
  br label %b209

b208:
  %858 = getelementptr i8, ptr @$arguments$9, i16 626
  store i64 %1076, ptr %858, !tbaa !2
  br label %b209

b209:
  %859 = getelementptr i8, ptr @$arguments$9, i16 626
  %860 = load i64, ptr %859, !tbaa !2
  %861 = add i64 %1072, %855
  %862 = and i64 %861, 1
  %863 = icmp ne i64 %862, 0
  %864 = sext i1 %863 to i16
  %865 = icmp sgt i64 %860, 5000
  %866 = sext i1 %865 to i16
  %867 = icmp eq i64 %860, 5000
  %868 = sext i1 %867 to i16
  %869 = and i16 %868, %864
  %870 = or i16 %866, %869
  %871 = add i64 %861, 1
  %872 = icmp ne i16 %870, 0
  br i1 %872, label %b210, label %b211

b210:
  %873 = getelementptr i8, ptr @$arguments$9, i16 634
  store i64 %871, ptr %873, !tbaa !2
  br label %b212

b211:
  %874 = getelementptr i8, ptr @$arguments$9, i16 634
  store i64 %861, ptr %874, !tbaa !2
  br label %b212

b212:
  %875 = getelementptr i8, ptr @$arguments$9, i16 634
  %876 = load i64, ptr %875, !tbaa !2
  %877 = sitofp i64 %1060 to double
  %878 = sitofp i64 %1063 to double
  %879 = load double, ptr @$float6, !tbaa !2
  %880 = fmul double %877, %878
  %881 = fdiv double %880, %879
  %882 = sitofp i64 %876 to double
  %883 = fsub double %881, %882
  %884 = load double, ptr @$float7, !tbaa !2
  %885 = fdiv double %883, %884
  %886 = load double, ptr @$float8, !tbaa !2
  %887 = load double, ptr @$float9, !tbaa !2
  %888 = fcmp ogt double %885, %886
  %889 = sext i1 %888 to i16
  %890 = fcmp olt double %885, %887
  %891 = sext i1 %890 to i16
  %892 = or i16 %889, %891
  %893 = icmp ne i16 %892, 0
  br i1 %893, label %b213, label %b214

b213:
  %894 = getelementptr i8, ptr @$arguments$9, i16 642
  store i64 -9223372036854775808, ptr %894, !tbaa !2
  br label %b215

b214:
  %895 = getelementptr i8, ptr @$arguments$9, i16 642
  store i64 %876, ptr %895, !tbaa !2
  br label %b215

b215:
  %896 = getelementptr i8, ptr @$arguments$9, i16 642
  %897 = load i64, ptr %896, !tbaa !2
  %898 = getelementptr i8, ptr @$arguments$9, i16 610
  store i64 %897, ptr %898, !tbaa !2
  %899 = getelementptr i8, ptr @$arguments$9, i16 610
  %900 = load i64, ptr %899, !tbaa !2
  %901 = getelementptr i8, ptr @$arguments$9, i16 650
  store i64 %900, ptr %901, !tbaa !2
  %902 = getelementptr i8, ptr @$arguments$9, i16 650
  %903 = load i64, ptr %902, !tbaa !2
  store i16 30, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSCY(i64 %903)
          to label %1079 unwind label %landing

b216:
  store i16 30, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %1090 unwind label %landing

b217:
  %904 = getelementptr i8, ptr @$arguments$9, i16 658
  store i64 %1084, ptr %904, !tbaa !2
  %905 = getelementptr i8, ptr @$arguments$9, i16 658
  %906 = load i64, ptr %905, !tbaa !2
  store i16 30, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %906)
          to label %1089 unwind label %landing

b218:
  %907 = load i64, ptr @"A@", !tbaa !2
  %908 = load i64, ptr @"B@", !tbaa !2
  %909 = icmp slt i64 %907, %908
  %910 = sext i1 %909 to i16
  store i16 31, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSI2(i16 %910)
          to label %1092 unwind label %landing

b219:
  %911 = load float, ptr @$float3, !tbaa !2
  store i64 15000, ptr @"A@", !tbaa !2
  br label %b220

b220:
  %912 = load float, ptr @$float3, !tbaa !2
  store i64 15000, ptr @"B@", !tbaa !2
  br label %b221

b221:
  %913 = load i64, ptr @"A@", !tbaa !2
  %914 = load i64, ptr @"B@", !tbaa !2
  %915 = icmp slt i64 %913, %914
  %916 = sext i1 %915 to i16
  store i16 32, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSI2(i16 %916)
          to label %1118 unwind label %landing

b222:
  store i16 3, ptr @"I%", !tbaa !2
  br label %b223

b223:
  %917 = load i64, ptr @"A@", !tbaa !2
  %918 = load i16, ptr @"I%", !tbaa !2
  %919 = sext i16 %918 to i64
  %920 = mul i64 %919, 10000
  %921 = icmp slt i64 %917, %920
  %922 = sext i1 %921 to i16
  store i16 33, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSI2(i16 %922)
          to label %1129 unwind label %landing

b224:
  %923 = load i64, ptr @"A@", !tbaa !2
  %924 = sub i64 0, %923
  %925 = getelementptr i8, ptr @$arguments$9, i16 666
  store i64 %924, ptr %925, !tbaa !2
  %926 = getelementptr i8, ptr @$arguments$9, i16 666
  %927 = load i64, ptr %926, !tbaa !2
  store i16 34, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSCY(i64 %927)
          to label %1160 unwind label %landing

b225:
  store i16 34, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %1170 unwind label %landing

b226:
  %928 = getelementptr i8, ptr @$arguments$9, i16 674
  store i64 %1164, ptr %928, !tbaa !2
  %929 = getelementptr i8, ptr @$arguments$9, i16 674
  %930 = load i64, ptr %929, !tbaa !2
  store i16 34, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %930)
          to label %1169 unwind label %landing

b227:
  %931 = load i64, ptr @"A@", !tbaa !2
  %932 = load i16, ptr @"I%", !tbaa !2
  %933 = sext i16 %932 to i64
  %934 = mul i64 %933, 10000
  %935 = add i64 %931, %934
  %936 = xor i64 %931, %935
  %937 = xor i64 %934, %935
  %938 = and i64 %936, %937
  %939 = icmp slt i64 %938, 0
  br i1 %939, label %b228, label %b229, !prof !9

b228:
  store i16 35, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 6)
          to label %1171 unwind label %landing

b229:
  store i64 %935, ptr @"C@", !tbaa !2
  br label %b230

b230:
  %940 = load i64, ptr @"A@", !tbaa !2
  %941 = load float, ptr @$float17, !tbaa !2
  %942 = sitofp i64 %940 to double
  %943 = load double, ptr @$float6, !tbaa !2
  %944 = fdiv double %942, %943
  %945 = fpext float %941 to double
  %946 = fmul double %944, %945
  %947 = fpext double %946 to x86_fp80
  %948 = load float, ptr @$float10, !tbaa !2
  %949 = fpext float %948 to x86_fp80
  %950 = fmul x86_fp80 %947, %949
  %951 = call i64 @llvm.lrint.i64.f80(x86_fp80 %950)
  store i64 %951, ptr @"C@", !tbaa !2
  br label %b231

b231:
  %952 = load i64, ptr @"C@", !tbaa !2
  %953 = getelementptr i8, ptr @$arguments$9, i16 682
  store i64 %952, ptr %953, !tbaa !2
  %954 = getelementptr i8, ptr @$arguments$9, i16 682
  %955 = load i64, ptr %954, !tbaa !2
  store i16 36, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %955)
          to label %1172 unwind label %landing

b232:
  %956 = load float, ptr @$float18, !tbaa !2
  store i64 35000, ptr @"C@", !tbaa !2
  br label %b233

b233:
  %957 = load i64, ptr @"C@", !tbaa !2
  %958 = getelementptr i8, ptr @$arguments$9, i16 690
  store i64 %957, ptr %958, !tbaa !2
  %959 = getelementptr i8, ptr @$arguments$9, i16 690
  %960 = load i64, ptr %959, !tbaa !2
  store i16 37, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PECY(i64 %960)
          to label %1173 unwind label %landing

b234:
  %961 = load i64, ptr @"A@", !tbaa !2
  %962 = sitofp i64 %961 to double
  %963 = load double, ptr @$float6, !tbaa !2
  %964 = fdiv double %962, %963
  %965 = fptrunc double %964 to float
  %966 = fpround float %965 to float
  %967 = getelementptr i8, ptr @$arguments$9, i16 698
  store float %966, ptr %967, !tbaa !2
  %968 = getelementptr i8, ptr @$arguments$9, i16 698
  %969 = load float, ptr %968, !tbaa !2
  %970 = getelementptr i8, ptr @$arguments$9, i16 698
  %971 = load float, ptr %970, !tbaa !2
  %972 = fmul float %969, %971
  %973 = fpext float %972 to double
  %974 = fpext double %973 to x86_fp80
  %975 = load float, ptr @$float10, !tbaa !2
  %976 = fpext float %975 to x86_fp80
  %977 = fmul x86_fp80 %974, %976
  %978 = call i64 @llvm.lrint.i64.f80(x86_fp80 %977)
  store i64 %978, ptr @"C@", !tbaa !2
  br label %b235

b235:
  store i16 38, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$CEND()
          to label %1174 unwind label %landing

b237:
  store i16 40, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 20)
          to label %1175 unwind label %landing

b238:
  ret void

landing:
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %979 = extractvalue { ptr, i32 } %landed, 1
  %980 = trunc i32 %979 to i16
  %resumed = call addrspace(1) i16 @__main$handler(i16 %980, i16 0)
  switch i16 %resumed, label %983 [
    i16 0, label %again
    i16 1, label %next
  ]

again:
  %981 = load i16, ptr %site
  switch i16 %981, label %1176 [
    i16 0, label %b5
    i16 1, label %b8
    i16 2, label %b9
    i16 3, label %b12
    i16 5, label %b26
    i16 6, label %b28
    i16 8, label %b44
    i16 10, label %b60
    i16 12, label %b76
    i16 14, label %b92
    i16 16, label %b108
    i16 17, label %b111
    i16 18, label %b114
    i16 20, label %b130
    i16 22, label %b146
    i16 23, label %b149
    i16 24, label %b152
    i16 26, label %b168
    i16 28, label %b184
    i16 29, label %b188
    i16 30, label %b189
    i16 31, label %b218
    i16 32, label %b221
    i16 33, label %b223
    i16 34, label %b224
    i16 35, label %b227
    i16 36, label %b231
    i16 37, label %b233
    i16 38, label %b235
    i16 39, label %b2
    i16 40, label %b237
  ]

next:
  %982 = load i16, ptr %site
  switch i16 %982, label %1177 [
    i16 0, label %b8
    i16 1, label %b9
    i16 2, label %b12
    i16 3, label %b13
    i16 5, label %b27
    i16 6, label %b29
    i16 8, label %b45
    i16 10, label %b61
    i16 12, label %b77
    i16 14, label %b93
    i16 16, label %b109
    i16 17, label %b114
    i16 18, label %b115
    i16 20, label %b131
    i16 22, label %b147
    i16 23, label %b152
    i16 24, label %b153
    i16 26, label %b169
    i16 28, label %b185
    i16 29, label %b189
    i16 30, label %b218
    i16 31, label %b219
    i16 32, label %b222
    i16 33, label %b224
    i16 34, label %b227
    i16 35, label %b230
    i16 36, label %b232
    i16 37, label %b234
    i16 38, label %b2
    i16 39, label %b237
    i16 40, label %b238
  ]

983:
  unreachable

984:
  store i16 39, ptr %site
  %985 = invoke cc 1000 addrspace(1) i16 @llrm.qb.B$FERR()
          to label %986 unwind label %landing

986:
  store i16 39, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %985)
          to label %987 unwind label %landing

987:
  br label %b237

988:
  unreachable

989:
  br label %b9

990:
  unreachable

991:
  br label %b13

992:
  br label %b27

993:
  br label %b29

994:
  br label %b45

995:
  br label %b61

996:
  br label %b77

997:
  br label %b93

998:
  br label %b109

999:
  unreachable

1000:
  br label %b115

1001:
  br label %b131

1002:
  br label %b147

1003:
  unreachable

1004:
  br label %b153

1005:
  br label %b169

1006:
  br label %b185

1007:
  br label %b189

1008:
  %1009 = load i64, ptr @"A@", !tbaa !2
  %1010 = sdiv i64 %1009, 10000
  %1011 = mul i64 %1010, 10000
  %1012 = sub i64 %1009, %1011
  %1013 = mul i64 %1010, 20000
  %1014 = mul i64 %1012, 2
  %1015 = add i64 %1013, %1014
  %1016 = mul i64 %1012, 0
  %1017 = sdiv i64 %1016, 10000
  %1018 = mul i64 %1017, 10000
  %1019 = sub i64 %1016, %1018
  %1020 = icmp slt i64 %1019, 0
  %1021 = sub i64 %1017, 1
  br i1 %1020, label %b192, label %b193

1022:
  %1023 = load i64, ptr @"A@", !tbaa !2
  %1024 = load float, ptr @$float12, !tbaa !2
  %1025 = sitofp i64 %1023 to double
  %1026 = load double, ptr @$float6, !tbaa !2
  %1027 = fdiv double %1025, %1026
  %1028 = fpext float %1024 to double
  %1029 = fsub double %1027, %1028
  %1030 = fpround double %1029 to double
  %1031 = getelementptr i8, ptr @$arguments$9, i16 584
  store double %1030, ptr %1031, !tbaa !2
  %1032 = getelementptr i8, ptr @$arguments$9, i16 584
  %1033 = load double, ptr %1032, !tbaa !2
  store i16 30, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSR8(double %1033)
          to label %1034 unwind label %landing

1034:
  %1035 = load i64, ptr @"A@", !tbaa !2
  %1036 = sitofp i64 %1035 to double
  %1037 = load double, ptr @$float6, !tbaa !2
  %1038 = fdiv double %1036, %1037
  %1039 = getelementptr i8, ptr @$arguments$9, i16 592
  store i16 2, ptr %1039, !tbaa !2
  %1040 = getelementptr i8, ptr @$arguments$9, i16 592
  %1041 = load i16, ptr %1040, !tbaa !2
  %1042 = sitofp i16 %1041 to double
  %1043 = fdiv double %1038, %1042
  %1044 = fpround double %1043 to double
  %1045 = getelementptr i8, ptr @$arguments$9, i16 594
  store double %1044, ptr %1045, !tbaa !2
  %1046 = getelementptr i8, ptr @$arguments$9, i16 594
  %1047 = load double, ptr %1046, !tbaa !2
  store i16 30, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSR8(double %1047)
          to label %1048 unwind label %landing

1048:
  %1049 = load i64, ptr @"A@", !tbaa !2
  %1050 = load double, ptr @$float14, !tbaa !2
  %1051 = sitofp i64 %1049 to double
  %1052 = load double, ptr @$float6, !tbaa !2
  %1053 = fdiv double %1051, %1052
  %1054 = fadd double %1053, %1050
  %1055 = fpround double %1054 to double
  %1056 = getelementptr i8, ptr @$arguments$9, i16 602
  store double %1055, ptr %1056, !tbaa !2
  %1057 = getelementptr i8, ptr @$arguments$9, i16 602
  %1058 = load double, ptr %1057, !tbaa !2
  store i16 30, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSR8(double %1058)
          to label %1059 unwind label %landing

1059:
  %1060 = load i64, ptr @"A@", !tbaa !2
  %1061 = load i16, ptr @"I%", !tbaa !2
  %1062 = sext i16 %1061 to i64
  %1063 = mul i64 %1062, 10000
  %1064 = sdiv i64 %1060, 10000
  %1065 = mul i64 %1064, 10000
  %1066 = sub i64 %1060, %1065
  %1067 = sdiv i64 %1063, 10000
  %1068 = mul i64 %1067, 10000
  %1069 = sub i64 %1063, %1068
  %1070 = mul i64 %1064, %1063
  %1071 = mul i64 %1066, %1067
  %1072 = add i64 %1070, %1071
  %1073 = mul i64 %1066, %1069
  %1074 = sdiv i64 %1073, 10000
  %1075 = mul i64 %1074, 10000
  %1076 = sub i64 %1073, %1075
  %1077 = icmp slt i64 %1076, 0
  %1078 = sub i64 %1074, 1
  br i1 %1077, label %b204, label %b205

1079:
  %1080 = load i64, ptr @"A@", !tbaa !2
  %1081 = load i32, ptr @"L&", !tbaa !2
  %1082 = sext i32 %1081 to i64
  %1083 = mul i64 %1082, 10000
  %1084 = add i64 %1080, %1083
  %1085 = xor i64 %1080, %1084
  %1086 = xor i64 %1083, %1084
  %1087 = and i64 %1085, %1086
  %1088 = icmp slt i64 %1087, 0
  br i1 %1088, label %b216, label %b217, !prof !9

1089:
  br label %b218

1090:
  unreachable

1091:
  unreachable

1092:
  %1093 = load i64, ptr @"A@", !tbaa !2
  %1094 = load i64, ptr @"B@", !tbaa !2
  %1095 = icmp sgt i64 %1093, %1094
  %1096 = sext i1 %1095 to i16
  store i16 31, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSI2(i16 %1096)
          to label %1097 unwind label %landing

1097:
  %1098 = load i64, ptr @"A@", !tbaa !2
  %1099 = load i64, ptr @"B@", !tbaa !2
  %1100 = icmp eq i64 %1098, %1099
  %1101 = sext i1 %1100 to i16
  store i16 31, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSI2(i16 %1101)
          to label %1102 unwind label %landing

1102:
  %1103 = load i64, ptr @"A@", !tbaa !2
  %1104 = load i64, ptr @"B@", !tbaa !2
  %1105 = icmp ne i64 %1103, %1104
  %1106 = sext i1 %1105 to i16
  store i16 31, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSI2(i16 %1106)
          to label %1107 unwind label %landing

1107:
  %1108 = load i64, ptr @"A@", !tbaa !2
  %1109 = load i64, ptr @"B@", !tbaa !2
  %1110 = icmp sle i64 %1108, %1109
  %1111 = sext i1 %1110 to i16
  store i16 31, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSI2(i16 %1111)
          to label %1112 unwind label %landing

1112:
  %1113 = load i64, ptr @"A@", !tbaa !2
  %1114 = load i64, ptr @"B@", !tbaa !2
  %1115 = icmp sge i64 %1113, %1114
  %1116 = sext i1 %1115 to i16
  store i16 31, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %1116)
          to label %1117 unwind label %landing

1117:
  br label %b219

1118:
  %1119 = load i64, ptr @"A@", !tbaa !2
  %1120 = load i64, ptr @"B@", !tbaa !2
  %1121 = icmp eq i64 %1119, %1120
  %1122 = sext i1 %1121 to i16
  store i16 32, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSI2(i16 %1122)
          to label %1123 unwind label %landing

1123:
  %1124 = load i64, ptr @"A@", !tbaa !2
  %1125 = load i64, ptr @"B@", !tbaa !2
  %1126 = icmp sge i64 %1124, %1125
  %1127 = sext i1 %1126 to i16
  store i16 32, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %1127)
          to label %1128 unwind label %landing

1128:
  br label %b222

1129:
  %1130 = load i64, ptr @"A@", !tbaa !2
  %1131 = icmp sgt i64 %1130, 10000
  %1132 = sext i1 %1131 to i16
  store i16 33, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSI2(i16 %1132)
          to label %1133 unwind label %landing

1133:
  %1134 = load i64, ptr @"A@", !tbaa !2
  %1135 = load float, ptr @$float3, !tbaa !2
  %1136 = sitofp i64 %1134 to double
  %1137 = load double, ptr @$float6, !tbaa !2
  %1138 = fdiv double %1136, %1137
  %1139 = fpext float %1135 to double
  %1140 = fcmp oeq double %1138, %1139
  %1141 = sext i1 %1140 to i16
  store i16 33, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSI2(i16 %1141)
          to label %1142 unwind label %landing

1142:
  %1143 = load i64, ptr @"A@", !tbaa !2
  %1144 = load double, ptr @$float15, !tbaa !2
  %1145 = sitofp i64 %1143 to double
  %1146 = load double, ptr @$float6, !tbaa !2
  %1147 = fdiv double %1145, %1146
  %1148 = fcmp olt double %1147, %1144
  %1149 = sext i1 %1148 to i16
  store i16 33, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PSI2(i16 %1149)
          to label %1150 unwind label %landing

1150:
  %1151 = load i64, ptr @"A@", !tbaa !2
  %1152 = load float, ptr @$float16, !tbaa !2
  %1153 = sitofp i64 %1151 to double
  %1154 = load double, ptr @$float6, !tbaa !2
  %1155 = fdiv double %1153, %1154
  %1156 = fpext float %1152 to double
  %1157 = fcmp olt double %1155, %1156
  %1158 = sext i1 %1157 to i16
  store i16 33, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %1158)
          to label %1159 unwind label %landing

1159:
  br label %b224

1160:
  %1161 = load i64, ptr @"A@", !tbaa !2
  %1162 = load i64, ptr @"B@", !tbaa !2
  %1163 = sub i64 0, %1162
  %1164 = add i64 %1161, %1163
  %1165 = xor i64 %1161, %1164
  %1166 = xor i64 %1163, %1164
  %1167 = and i64 %1165, %1166
  %1168 = icmp slt i64 %1167, 0
  br i1 %1168, label %b225, label %b226, !prof !9

1169:
  br label %b227

1170:
  unreachable

1171:
  unreachable

1172:
  br label %b232

1173:
  br label %b234

1174:
  unreachable

1175:
  unreachable

1176:
  unreachable

1177:
  unreachable
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1)

declare cc 1000 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$PECY(i64) addrspace(1)

declare i64 @llvm.lrint.i64.f80(x86_fp80) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare cc 1000 void @llrm.qb.B$PSCY(i64) addrspace(1)

declare cc 1000 void @llrm.qb.B$PSR8(double) addrspace(1)

declare cc 1000 void @llrm.qb.B$PSI2(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$CEND() addrspace(1)

define internal i16 @__main$handler(i16 %0, i16 %1) addrspace(1) "llrm-fp-eval"="x87-extended" personality ptr addrspace(1) @llrm.qb.personality {
entry:
  store i16 %1, ptr @$QB$ERL
  %2 = load i16, ptr @$QB$ACTIVE
  switch i16 %2, label %3 [
    i16 1, label %b2
  ]

b2:
  call cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string19)
  call cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %0)
  br label %b237

b237:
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
