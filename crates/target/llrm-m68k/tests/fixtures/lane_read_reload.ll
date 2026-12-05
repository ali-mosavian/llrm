target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-f80:32-n8:16:32-a:0:16-S16"

%struct.DevVoice.12.40.44.52.2028.2060.2072.2728.2796.2840.5684.5708.5772.5824.5828.5840.5844.5848.6067.6068.6071.6074.6088.6091.6094.6107 = type { i32, i16, i16, i16, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i8, i16, i8, i8, i16, i16, i8, i8, i8, i8, i8 }

@kept = external global [32 x [4 x %struct.DevVoice.12.40.44.52.2028.2060.2072.2728.2796.2840.5684.5708.5772.5824.5828.5840.5844.5848.6067.6068.6071.6074.6088.6091.6094.6107]]

define i32 @main(i64 %xor5216, i64 %xor13117, ptr %kept) {
entry:
  br label %for.body

for.body:                                         ; preds = %for.body58, %entry
  br i1 false, label %for.body.for.body._crit_edge_crit_edge, label %0

for.body.for.body._crit_edge_crit_edge:           ; preds = %for.body
  br label %for.body._crit_edge

for.body58:                                       ; preds = %for.body._crit_edge
  br label %for.body

0:                                                ; preds = %for.body
  ret i32 0

for.body._crit_edge:                              ; preds = %for.body._crit_edge, %for.body.for.body._crit_edge_crit_edge
  %1 = phi i32 [ %39, %for.body._crit_edge ], [ 0, %for.body.for.body._crit_edge_crit_edge ]
  %2 = phi i32 [ %38, %for.body._crit_edge ], [ 0, %for.body.for.body._crit_edge_crit_edge ]
  %3 = getelementptr [176 x i8], ptr @kept, i32 %2
  tail call void @llvm.memset.p0.i32(ptr %3, i8 0, i32 1, i1 false)
  %4 = load i64, ptr null, align 8
  %shl4615 = shl i64 %4, 13
  store i32 0, ptr %3, align 2
  store i16 0, ptr %3, align 2
  %5 = trunc i64 %xor5216 to i32
  %6 = and i32 %5, 1
  %conv1515 = trunc i32 %6 to i16
  %7 = getelementptr i8, ptr %3, i32 6
  store i16 %conv1515, ptr %7, align 2
  store i16 0, ptr %3, align 2
  %conv2115 = trunc i32 %1 to i8
  %8 = getelementptr i8, ptr %3, i32 10
  store i8 %conv2115, ptr %8, align 2
  store i8 0, ptr %3, align 1
  store i8 0, ptr %3, align 2
  store i8 0, ptr %3, align 1
  store i8 0, ptr %3, align 2
  store i8 0, ptr %3, align 1
  %9 = getelementptr i8, ptr %3, i32 16
  store i8 0, ptr %9, align 2
  %10 = getelementptr i8, ptr %3, i32 27
  store i8 0, ptr %10, align 1
  store i8 0, ptr %3, align 1
  store i8 0, ptr %3, align 2
  store i8 0, ptr %3, align 1
  store i8 0, ptr %3, align 2
  tail call void @llvm.memset.p0.i32(ptr %3, i8 0, i32 0, i1 false)
  store i32 0, ptr %3, align 2
  store i16 0, ptr %3, align 2
  %11 = getelementptr i8, ptr %3, i32 50
  store i16 0, ptr %11, align 2
  %shr42714 = lshr i64 %shl4615, 11
  %rem2714 = urem i64 %shr42714, 8000
  %12 = trunc i64 %rem2714 to i16
  %13 = getelementptr i8, ptr %3, i32 52
  store i16 %12, ptr %13, align 2
  %14 = getelementptr i8, ptr %3, i32 54
  store i8 %conv2115, ptr %14, align 2
  %15 = trunc i64 %xor13117 to i8
  %16 = getelementptr i8, ptr %3, i32 55
  store i8 %15, ptr %16, align 1
  store i8 0, ptr %3, align 2
  %shl3814 = shl i64 %xor13117, 1
  store i8 0, ptr %3, align 1
  %17 = getelementptr i8, ptr %3, i32 58
  store i8 0, ptr %17, align 2
  store i8 0, ptr %3, align 1
  %18 = getelementptr i8, ptr %3, i32 60
  store i8 0, ptr %18, align 2
  store i8 0, ptr %3, align 1
  store i8 0, ptr %3, align 1
  store i8 0, ptr %3, align 2
  store i8 0, ptr %3, align 1
  store i8 0, ptr %3, align 2
  tail call void @llvm.memset.p0.i32(ptr %3, i8 0, i32 0, i1 false)
  store i32 0, ptr %3, align 2
  %19 = getelementptr i8, ptr %3, i32 92
  store i16 0, ptr %19, align 2
  store i16 0, ptr %3, align 2
  %xor32813 = xor i64 %xor5216, %shl3814
  %shl4013 = shl i64 %xor32813, 1
  %xor461312 = xor i64 %shl4013, %xor32813
  %rem2713 = urem i64 %xor5216, 8000
  %20 = trunc i64 %rem2713 to i16
  store i16 %20, ptr %3, align 2
  %21 = getelementptr i8, ptr %3, i32 98
  store i8 %conv2115, ptr %21, align 2
  %shl22613 = shl i64 %xor461312, 17
  %shl3913 = shl i64 %xor461312, 1
  %xor32613 = xor i64 %shl22613, %shl3913
  store i8 0, ptr %3, align 1
  store i8 0, ptr %3, align 2
  store i8 0, ptr %3, align 1
  store i8 0, ptr %3, align 2
  store i8 0, ptr %3, align 1
  %rem2413 = urem i64 %xor32613, 15
  %22 = getelementptr i8, ptr %3, i32 104
  %23 = trunc i64 %rem2413 to i8
  store i8 %23, ptr %22, align 2
  store i8 0, ptr %3, align 1
  store i8 0, ptr %3, align 1
  store i8 0, ptr %3, align 2
  store i8 0, ptr %3, align 1
  store i8 0, ptr %3, align 2
  tail call void @llvm.memset.p0.i32(ptr %3, i8 0, i32 0, i1 false)
  store i32 0, ptr %3, align 2
  %24 = getelementptr i8, ptr %3, i32 140
  store i16 0, ptr %24, align 2
  %25 = getelementptr i8, ptr %3, i32 142
  store i8 %conv2115, ptr %25, align 2
  %26 = getelementptr i8, ptr %3, i32 143
  store i8 0, ptr %26, align 1
  store i8 0, ptr %3, align 2
  store i8 0, ptr %3, align 1
  store i8 0, ptr %3, align 2
  %27 = getelementptr i8, ptr %3, i32 147
  store i8 0, ptr %27, align 1
  store i8 0, ptr %3, align 2
  store i8 0, ptr %3, align 1
  %28 = getelementptr i8, ptr %3, i32 149
  store i8 0, ptr %28, align 1
  store i8 0, ptr %3, align 2
  %29 = getelementptr i8, ptr %3, i32 151
  store i8 0, ptr %29, align 1
  %30 = getelementptr i8, ptr %3, i32 158
  store i8 0, ptr %30, align 2
  store i8 0, ptr %3, align 2
  tail call void null(ptr null, i32 %2, ptr %3)
  %31 = getelementptr [176 x i8], ptr %kept, i32 %2
  tail call void @llvm.memset.p0.i32(ptr %31, i8 0, i32 0, i1 false)
  store i32 0, ptr %31, align 2
  store i16 0, ptr %31, align 2
  store i16 0, ptr %31, align 2
  store i16 0, ptr %31, align 2
  store i8 %conv2115, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  tail call void @llvm.memset.p0.i32(ptr %31, i8 0, i32 0, i1 false)
  store i32 0, ptr %31, align 2
  store i16 0, ptr %31, align 2
  store i16 0, ptr %31, align 2
  store i16 0, ptr %31, align 2
  store i8 %conv2115, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  tail call void @llvm.memset.p0.i32(ptr %31, i8 0, i32 0, i1 false)
  store i32 0, ptr %31, align 2
  store i16 0, ptr %31, align 2
  store i16 0, ptr %31, align 2
  store i16 0, ptr %31, align 2
  store i8 %conv2115, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  store i8 0, ptr %31, align 1
  store i8 0, ptr %31, align 2
  tail call void @llvm.memset.p0.i32(ptr %31, i8 0, i32 0, i1 false)
  %32 = or disjoint i32 %2, 1
  %33 = getelementptr [176 x i8], ptr %kept, i32 %32
  tail call void @llvm.memset.p0.i32(ptr %33, i8 0, i32 0, i1 false)
  store i32 0, ptr %33, align 2
  %34 = load i64, ptr null, align 8
  %shl463 = shl i64 %34, 13
  %shr343 = lshr i64 %shl463, 7
  %shr333 = lshr i64 %shr343, 7
  %xor1333 = xor i64 %shr333, %shr343
  %xor3323 = xor i64 %xor1333, %xor1333
  %35 = lshr i64 %xor3323, 1
  %36 = trunc i64 %35 to i16
  %37 = getelementptr i8, ptr %33, i32 4
  store i16 %36, ptr %37, align 2
  store i16 0, ptr %33, align 2
  store i16 0, ptr %33, align 2
  store i8 %conv2115, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  tail call void @llvm.memset.p0.i32(ptr %33, i8 0, i32 0, i1 false)
  store i32 0, ptr %33, align 2
  store i16 0, ptr %33, align 2
  store i16 0, ptr %33, align 2
  store i16 0, ptr %33, align 2
  store i8 %conv2115, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  tail call void @llvm.memset.p0.i32(ptr %33, i8 0, i32 0, i1 false)
  store i32 0, ptr %33, align 2
  store i16 0, ptr %33, align 2
  store i16 0, ptr %33, align 2
  store i16 0, ptr %33, align 2
  store i8 %conv2115, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  tail call void @llvm.memset.p0.i32(ptr %33, i8 0, i32 0, i1 false)
  store i32 0, ptr %33, align 2
  store i16 0, ptr %33, align 2
  store i8 %conv2115, ptr null, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 1
  store i8 0, ptr %33, align 2
  store i8 0, ptr %33, align 2
  %38 = add i32 %2, 4
  tail call void null(ptr null, i32 %32, ptr %33)
  %39 = add i32 %1, 1
  %exitcond8 = icmp eq i32 %1, 0
  br i1 false, label %for.body58, label %for.body._crit_edge
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i32(ptr writeonly captures(none), i8, i32, i1 immarg) #0


attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: write) }
