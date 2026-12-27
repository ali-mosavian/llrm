target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [0 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@$arguments$1 = internal global [2 x i8] zeroinitializer
@$string4 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string4, i16 4), [2 x i8] c"T\00" }>

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  store i16 3, ptr @$arguments$1, !tbaa !2
  call cc 1000 addrspace(1) void @PROBE(ptr @$arguments$1)
  call cc 1000 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

define cc 1000 void @PROBE(ptr dereferenceable(2) nonnull noundef %0) addrspace(1) "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca i32
  %2 = alloca i32
  %3 = alloca i32
  %4 = alloca i32
  %5 = alloca i32
  %6 = alloca i32
  %7 = alloca i32
  %8 = alloca i32
  %9 = alloca i32
  %10 = alloca i32
  %11 = alloca i32
  %12 = alloca i32
  %13 = alloca i32
  %14 = alloca i32
  %15 = alloca i32
  %16 = alloca i32
  %17 = alloca i32
  %18 = alloca i32
  %19 = alloca i32
  %20 = alloca i32
  %21 = alloca i32
  %22 = alloca i32
  %23 = alloca i32
  %24 = alloca i32
  %25 = alloca i32
  %26 = alloca i32
  %27 = alloca i32
  %28 = alloca i32
  %29 = alloca i32
  %30 = alloca i32
  %31 = alloca i32
  %32 = alloca i32
  %33 = alloca i32
  %34 = alloca i32
  %35 = alloca i32
  %36 = alloca i32
  %37 = alloca i32
  %38 = alloca i16
  %39 = alloca i16
  %40 = alloca i16
  store i32 0, ptr %37, !tbaa !2
  store i32 0, ptr %36, !tbaa !2
  store i32 0, ptr %35, !tbaa !2
  store i32 0, ptr %34, !tbaa !2
  store i32 0, ptr %33, !tbaa !2
  store i32 0, ptr %32, !tbaa !2
  store i32 0, ptr %31, !tbaa !2
  store i32 0, ptr %30, !tbaa !2
  store i32 0, ptr %29, !tbaa !2
  store i32 0, ptr %28, !tbaa !2
  store i32 0, ptr %27, !tbaa !2
  store i32 0, ptr %26, !tbaa !2
  store i32 0, ptr %25, !tbaa !2
  store i32 0, ptr %24, !tbaa !2
  store i32 0, ptr %23, !tbaa !2
  store i32 0, ptr %22, !tbaa !2
  store i32 0, ptr %21, !tbaa !2
  store i32 0, ptr %20, !tbaa !2
  store i32 0, ptr %19, !tbaa !2
  store i32 0, ptr %18, !tbaa !2
  store i32 0, ptr %17, !tbaa !2
  store i32 0, ptr %16, !tbaa !2
  store i32 0, ptr %15, !tbaa !2
  store i32 0, ptr %14, !tbaa !2
  store i32 0, ptr %13, !tbaa !2
  store i32 0, ptr %12, !tbaa !2
  store i32 0, ptr %11, !tbaa !2
  store i32 0, ptr %10, !tbaa !2
  store i32 0, ptr %9, !tbaa !2
  store i32 0, ptr %8, !tbaa !2
  store i32 0, ptr %7, !tbaa !2
  store i32 0, ptr %6, !tbaa !2
  store i32 0, ptr %5, !tbaa !2
  store i32 0, ptr %4, !tbaa !2
  store i32 0, ptr %3, !tbaa !2
  store i32 0, ptr %2, !tbaa !2
  store i16 1, ptr %40, !tbaa !2
  %41 = load i16, ptr %0
  store i16 %41, ptr %39, !tbaa !2
  store i16 1, ptr %38, !tbaa !2
  br label %b2

b2:
  %42 = load i16, ptr %38, !tbaa !2
  %43 = icmp sge i16 %42, 0
  br i1 %43, label %b3, label %b4

b3:
  %44 = load i16, ptr %40, !tbaa !2
  %45 = load i16, ptr %39, !tbaa !2
  %46 = icmp sle i16 %44, %45
  br i1 %46, label %b5, label %b6

b4:
  %47 = load i16, ptr %40, !tbaa !2
  %48 = load i16, ptr %39, !tbaa !2
  %49 = icmp sge i16 %47, %48
  br i1 %49, label %b5, label %b6

b5:
  %50 = load i32, ptr %37, !tbaa !2
  %51 = load i16, ptr %40, !tbaa !2
  %52 = sext i16 %51 to i32
  %53 = add i32 %50, %52
  store i32 %53, ptr %37, !tbaa !2
  %54 = load i32, ptr %36, !tbaa !2
  %55 = load i32, ptr %37, !tbaa !2
  %56 = add i32 %54, %55
  store i32 %56, ptr %36, !tbaa !2
  %57 = load i32, ptr %35, !tbaa !2
  %58 = load i32, ptr %36, !tbaa !2
  %59 = add i32 %57, %58
  store i32 %59, ptr %35, !tbaa !2
  %60 = load i32, ptr %34, !tbaa !2
  %61 = load i32, ptr %35, !tbaa !2
  %62 = add i32 %60, %61
  store i32 %62, ptr %34, !tbaa !2
  %63 = load i32, ptr %33, !tbaa !2
  %64 = load i32, ptr %34, !tbaa !2
  %65 = add i32 %63, %64
  store i32 %65, ptr %33, !tbaa !2
  %66 = load i32, ptr %32, !tbaa !2
  %67 = load i32, ptr %33, !tbaa !2
  %68 = add i32 %66, %67
  store i32 %68, ptr %32, !tbaa !2
  %69 = load i32, ptr %31, !tbaa !2
  %70 = load i32, ptr %32, !tbaa !2
  %71 = add i32 %69, %70
  store i32 %71, ptr %31, !tbaa !2
  %72 = load i32, ptr %30, !tbaa !2
  %73 = load i32, ptr %31, !tbaa !2
  %74 = add i32 %72, %73
  store i32 %74, ptr %30, !tbaa !2
  %75 = load i32, ptr %29, !tbaa !2
  %76 = load i32, ptr %30, !tbaa !2
  %77 = add i32 %75, %76
  store i32 %77, ptr %29, !tbaa !2
  %78 = load i32, ptr %28, !tbaa !2
  %79 = load i32, ptr %29, !tbaa !2
  %80 = add i32 %78, %79
  store i32 %80, ptr %28, !tbaa !2
  %81 = load i32, ptr %27, !tbaa !2
  %82 = load i32, ptr %28, !tbaa !2
  %83 = add i32 %81, %82
  store i32 %83, ptr %27, !tbaa !2
  %84 = load i32, ptr %26, !tbaa !2
  %85 = load i32, ptr %27, !tbaa !2
  %86 = add i32 %84, %85
  store i32 %86, ptr %26, !tbaa !2
  %87 = load i32, ptr %25, !tbaa !2
  %88 = load i32, ptr %26, !tbaa !2
  %89 = add i32 %87, %88
  store i32 %89, ptr %25, !tbaa !2
  %90 = load i32, ptr %24, !tbaa !2
  %91 = load i32, ptr %25, !tbaa !2
  %92 = add i32 %90, %91
  store i32 %92, ptr %24, !tbaa !2
  %93 = load i32, ptr %23, !tbaa !2
  %94 = load i32, ptr %24, !tbaa !2
  %95 = add i32 %93, %94
  store i32 %95, ptr %23, !tbaa !2
  %96 = load i32, ptr %22, !tbaa !2
  %97 = load i32, ptr %23, !tbaa !2
  %98 = add i32 %96, %97
  store i32 %98, ptr %22, !tbaa !2
  %99 = load i32, ptr %21, !tbaa !2
  %100 = load i32, ptr %22, !tbaa !2
  %101 = add i32 %99, %100
  store i32 %101, ptr %21, !tbaa !2
  %102 = load i32, ptr %20, !tbaa !2
  %103 = load i32, ptr %21, !tbaa !2
  %104 = add i32 %102, %103
  store i32 %104, ptr %20, !tbaa !2
  %105 = load i32, ptr %19, !tbaa !2
  %106 = load i32, ptr %20, !tbaa !2
  %107 = add i32 %105, %106
  store i32 %107, ptr %19, !tbaa !2
  %108 = load i32, ptr %18, !tbaa !2
  %109 = load i32, ptr %19, !tbaa !2
  %110 = add i32 %108, %109
  store i32 %110, ptr %18, !tbaa !2
  %111 = load i32, ptr %17, !tbaa !2
  %112 = load i32, ptr %18, !tbaa !2
  %113 = add i32 %111, %112
  store i32 %113, ptr %17, !tbaa !2
  %114 = load i32, ptr %16, !tbaa !2
  %115 = load i32, ptr %17, !tbaa !2
  %116 = add i32 %114, %115
  store i32 %116, ptr %16, !tbaa !2
  %117 = load i32, ptr %15, !tbaa !2
  %118 = load i32, ptr %16, !tbaa !2
  %119 = add i32 %117, %118
  store i32 %119, ptr %15, !tbaa !2
  %120 = load i32, ptr %14, !tbaa !2
  %121 = load i32, ptr %15, !tbaa !2
  %122 = add i32 %120, %121
  store i32 %122, ptr %14, !tbaa !2
  %123 = load i32, ptr %13, !tbaa !2
  %124 = load i32, ptr %14, !tbaa !2
  %125 = add i32 %123, %124
  store i32 %125, ptr %13, !tbaa !2
  %126 = load i32, ptr %12, !tbaa !2
  %127 = load i32, ptr %13, !tbaa !2
  %128 = add i32 %126, %127
  store i32 %128, ptr %12, !tbaa !2
  %129 = load i32, ptr %11, !tbaa !2
  %130 = load i32, ptr %12, !tbaa !2
  %131 = add i32 %129, %130
  store i32 %131, ptr %11, !tbaa !2
  %132 = load i32, ptr %10, !tbaa !2
  %133 = load i32, ptr %11, !tbaa !2
  %134 = add i32 %132, %133
  store i32 %134, ptr %10, !tbaa !2
  %135 = load i32, ptr %9, !tbaa !2
  %136 = load i32, ptr %10, !tbaa !2
  %137 = add i32 %135, %136
  store i32 %137, ptr %9, !tbaa !2
  %138 = load i32, ptr %8, !tbaa !2
  %139 = load i32, ptr %9, !tbaa !2
  %140 = add i32 %138, %139
  store i32 %140, ptr %8, !tbaa !2
  %141 = load i32, ptr %7, !tbaa !2
  %142 = load i32, ptr %8, !tbaa !2
  %143 = add i32 %141, %142
  store i32 %143, ptr %7, !tbaa !2
  %144 = load i32, ptr %6, !tbaa !2
  %145 = load i32, ptr %7, !tbaa !2
  %146 = add i32 %144, %145
  store i32 %146, ptr %6, !tbaa !2
  %147 = load i32, ptr %5, !tbaa !2
  %148 = load i32, ptr %6, !tbaa !2
  %149 = add i32 %147, %148
  store i32 %149, ptr %5, !tbaa !2
  %150 = load i32, ptr %4, !tbaa !2
  %151 = load i32, ptr %5, !tbaa !2
  %152 = add i32 %150, %151
  store i32 %152, ptr %4, !tbaa !2
  %153 = load i32, ptr %3, !tbaa !2
  %154 = load i32, ptr %4, !tbaa !2
  %155 = add i32 %153, %154
  store i32 %155, ptr %3, !tbaa !2
  %156 = load i32, ptr %2, !tbaa !2
  %157 = load i32, ptr %3, !tbaa !2
  %158 = add i32 %156, %157
  store i32 %158, ptr %2, !tbaa !2
  %159 = load i16, ptr %40, !tbaa !2
  %160 = load i16, ptr %38, !tbaa !2
  %161 = add nsw i16 %159, %160
  store i16 %161, ptr %40, !tbaa !2
  br label %b2

b6:
  %162 = load i32, ptr %37, !tbaa !2
  %163 = load i32, ptr %36, !tbaa !2
  %164 = add i32 %162, %163
  %165 = load i32, ptr %35, !tbaa !2
  %166 = add i32 %164, %165
  %167 = load i32, ptr %34, !tbaa !2
  %168 = add i32 %166, %167
  %169 = load i32, ptr %33, !tbaa !2
  %170 = add i32 %168, %169
  %171 = load i32, ptr %32, !tbaa !2
  %172 = add i32 %170, %171
  %173 = load i32, ptr %31, !tbaa !2
  %174 = add i32 %172, %173
  %175 = load i32, ptr %30, !tbaa !2
  %176 = add i32 %174, %175
  %177 = load i32, ptr %29, !tbaa !2
  %178 = add i32 %176, %177
  %179 = load i32, ptr %28, !tbaa !2
  %180 = add i32 %178, %179
  %181 = load i32, ptr %27, !tbaa !2
  %182 = add i32 %180, %181
  %183 = load i32, ptr %26, !tbaa !2
  %184 = add i32 %182, %183
  %185 = load i32, ptr %25, !tbaa !2
  %186 = add i32 %184, %185
  %187 = load i32, ptr %24, !tbaa !2
  %188 = add i32 %186, %187
  %189 = load i32, ptr %23, !tbaa !2
  %190 = add i32 %188, %189
  %191 = load i32, ptr %22, !tbaa !2
  %192 = add i32 %190, %191
  %193 = load i32, ptr %21, !tbaa !2
  %194 = add i32 %192, %193
  %195 = load i32, ptr %20, !tbaa !2
  %196 = add i32 %194, %195
  %197 = load i32, ptr %19, !tbaa !2
  %198 = add i32 %196, %197
  %199 = load i32, ptr %18, !tbaa !2
  %200 = add i32 %198, %199
  %201 = load i32, ptr %17, !tbaa !2
  %202 = add i32 %200, %201
  %203 = load i32, ptr %16, !tbaa !2
  %204 = add i32 %202, %203
  %205 = load i32, ptr %15, !tbaa !2
  %206 = add i32 %204, %205
  %207 = load i32, ptr %14, !tbaa !2
  %208 = add i32 %206, %207
  %209 = load i32, ptr %13, !tbaa !2
  %210 = add i32 %208, %209
  %211 = load i32, ptr %12, !tbaa !2
  %212 = add i32 %210, %211
  %213 = load i32, ptr %11, !tbaa !2
  %214 = add i32 %212, %213
  %215 = load i32, ptr %10, !tbaa !2
  %216 = add i32 %214, %215
  %217 = load i32, ptr %9, !tbaa !2
  %218 = add i32 %216, %217
  %219 = load i32, ptr %8, !tbaa !2
  %220 = add i32 %218, %219
  %221 = load i32, ptr %7, !tbaa !2
  %222 = add i32 %220, %221
  %223 = load i32, ptr %6, !tbaa !2
  %224 = add i32 %222, %223
  %225 = load i32, ptr %5, !tbaa !2
  %226 = add i32 %224, %225
  %227 = load i32, ptr %4, !tbaa !2
  %228 = add i32 %226, %227
  %229 = load i32, ptr %3, !tbaa !2
  %230 = add i32 %228, %229
  %231 = load i32, ptr %2, !tbaa !2
  %232 = add i32 %230, %231
  store i32 %232, ptr %1, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string4)
  %233 = load i32, ptr %1, !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PEI4(i32 %233)
  ret void
}

declare cc 1000 void @llrm.qb.B$CEND() addrspace(1)

declare cc 1000 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1000 void @llrm.qb.B$PEI4(i32) addrspace(1)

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
