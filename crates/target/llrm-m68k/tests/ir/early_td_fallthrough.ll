target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-f80:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

%struct.SuggName = type { i8, [42 x i8], i32, i32, i16, i32, i16 }

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i32(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i32, i1 immarg) #0

define fastcc void @sugg_events(ptr %0, ptr %1, i32 %2, i1 %3) {
  %5 = alloca %struct.SuggName, align 2
  br label %6

6:                                                ; preds = %18, %6, %4
  %7 = phi ptr [ %0, %4 ], [ %14, %18 ], [ %9, %6 ]
  %8 = load i8, ptr %7, align 1
  %9 = call ptr @decl_step()
  %cond = icmp eq i8 %8, 0
  br i1 %cond, label %10, label %6

10:                                               ; preds = %6
  %11 = load i8, ptr %0, align 1
  %12 = zext i8 %11 to i32
  %13 = getelementptr i8, ptr %1, i32 %12
  %14 = getelementptr i8, ptr %13, i32 6
  %15 = getelementptr i8, ptr %5, i32 1
  %16 = getelementptr i8, ptr %15, i32 %2
  store i8 0, ptr %16, align 1
  br i1 %3, label %17, label %18

17:                                               ; preds = %10
  call void @llvm.memcpy.p0.p0.i32(ptr null, ptr %5, i32 60, i1 false)
  br label %18

18:                                               ; preds = %17, %10
  call void @llvm.lifetime.end.p0(ptr %5)
  br label %6
}

declare ptr @decl_step()

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(ptr captures(none)) #0

attributes #0 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
