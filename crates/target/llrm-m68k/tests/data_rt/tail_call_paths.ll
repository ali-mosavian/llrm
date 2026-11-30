; ModuleID = 'shape2.c'
source_filename = "shape2.c"
target datalayout = "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16"
target triple = "m68k-unknown-linux-gnu"

%struct.Comp = type { ptr, [28 x i8], ptr, [44 x i8], ptr }
%struct.Ast = type { [24 x i8], ptr }
%struct.Node = type { i8, [7 x i8], i8, i8 }

; Function Attrs: nounwind
define dso_local void @toinfo(ptr noundef %0, i8 noundef zeroext %1) #0 {
  %3 = alloca ptr, align 2
  %4 = alloca i8, align 1
  store ptr %0, ptr %3, align 2, !tbaa !8
  store i8 %1, ptr %4, align 1, !tbaa !10
  %5 = load i8, ptr %4, align 1, !tbaa !10
  %6 = zext i8 %5 to i32
  %7 = and i32 %6, 4
  %8 = icmp ne i32 %7, 0
  br i1 %8, label %9, label %11

9:                                                ; preds = %2
  %10 = load ptr, ptr %3, align 2, !tbaa !8
  call void @conv(ptr noundef %10, i8 noundef zeroext 2)
  br label %29

11:                                               ; preds = %2
  %12 = load i8, ptr %4, align 1, !tbaa !10
  %13 = zext i8 %12 to i32
  %14 = and i32 %13, 3
  %15 = icmp eq i32 %14, 1
  br i1 %15, label %16, label %18

16:                                               ; preds = %11
  %17 = load ptr, ptr %3, align 2, !tbaa !8
  call void @conv(ptr noundef %17, i8 noundef zeroext 0)
  br label %28

18:                                               ; preds = %11
  %19 = load i8, ptr %4, align 1, !tbaa !10
  %20 = zext i8 %19 to i32
  %21 = and i32 %20, 3
  %22 = icmp eq i32 %21, 0
  br i1 %22, label %23, label %25

23:                                               ; preds = %18
  %24 = load ptr, ptr %3, align 2, !tbaa !8
  call void @conv(ptr noundef %24, i8 noundef zeroext 1)
  br label %27

25:                                               ; preds = %18
  %26 = load ptr, ptr %3, align 2, !tbaa !8
  call void @conv(ptr noundef %26, i8 noundef zeroext 3)
  br label %27

27:                                               ; preds = %25, %23
  br label %28

28:                                               ; preds = %27, %16
  br label %29

29:                                               ; preds = %28, %9
  ret void
}

; Function Attrs: nounwind
define internal void @conv(ptr noundef %0, i8 noundef zeroext %1) #0 {
  %3 = alloca ptr, align 2
  %4 = alloca i8, align 1
  store ptr %0, ptr %3, align 2, !tbaa !8
  store i8 %1, ptr %4, align 1, !tbaa !10
  %5 = load i8, ptr %4, align 1, !tbaa !10
  %6 = zext i8 %5 to i32
  %7 = icmp eq i32 %6, 3
  br i1 %7, label %8, label %14

8:                                                ; preds = %2
  %9 = load ptr, ptr %3, align 2, !tbaa !8
  %10 = call zeroext i8 @comp_type(ptr noundef %9)
  %11 = zext i8 %10 to i32
  %12 = and i32 %11, 64
  %13 = icmp ne i32 %12, 0
  br i1 %13, label %22, label %20

14:                                               ; preds = %2
  %15 = load ptr, ptr %3, align 2, !tbaa !8
  %16 = call zeroext i8 @comp_type(ptr noundef %15)
  %17 = zext i8 %16 to i32
  %18 = and i32 %17, 64
  %19 = icmp ne i32 %18, 0
  br i1 %19, label %20, label %22

20:                                               ; preds = %14, %8
  %21 = load ptr, ptr %3, align 2, !tbaa !8
  call void @mismatch(ptr noundef %21) #4
  unreachable

22:                                               ; preds = %14, %8
  %23 = load ptr, ptr %3, align 2, !tbaa !8
  %24 = getelementptr inbounds nuw %struct.Comp, ptr %23, i32 0, i32 2
  %25 = load ptr, ptr %24, align 2, !tbaa !11
  %26 = load i8, ptr %4, align 1, !tbaa !10
  %27 = load ptr, ptr %3, align 2, !tbaa !8
  %28 = getelementptr inbounds nuw %struct.Comp, ptr %27, i32 0, i32 4
  %29 = load ptr, ptr %28, align 2, !tbaa !14
  call void @ast_conv(ptr noundef %25, i8 noundef zeroext %26, ptr noundef %29)
  ret void
}

; Function Attrs: nounwind
define internal zeroext i8 @comp_type(ptr noundef %0) #0 {
  %2 = alloca ptr, align 2
  store ptr %0, ptr %2, align 2, !tbaa !8
  %3 = load ptr, ptr %2, align 2, !tbaa !8
  %4 = getelementptr inbounds nuw %struct.Comp, ptr %3, i32 0, i32 2
  %5 = load ptr, ptr %4, align 2, !tbaa !11
  %6 = getelementptr inbounds nuw %struct.Ast, ptr %5, i32 0, i32 1
  %7 = load ptr, ptr %6, align 2, !tbaa !15
  %8 = call i32 @isvalue(ptr noundef %7)
  %9 = icmp ne i32 %8, 0
  br i1 %9, label %12, label %10

10:                                               ; preds = %1
  %11 = load ptr, ptr %2, align 2, !tbaa !8
  call void @synerr(ptr noundef %11) #4
  unreachable

12:                                               ; preds = %1
  %13 = load ptr, ptr %2, align 2, !tbaa !8
  %14 = getelementptr inbounds nuw %struct.Comp, ptr %13, i32 0, i32 2
  %15 = load ptr, ptr %14, align 2, !tbaa !11
  %16 = getelementptr inbounds nuw %struct.Ast, ptr %15, i32 0, i32 1
  %17 = load ptr, ptr %16, align 2, !tbaa !15
  %18 = call zeroext i8 @ast_type(ptr noundef %17)
  ret i8 %18
}

; Function Attrs: noreturn
declare void @mismatch(ptr noundef) #1

declare void @ast_conv(ptr noundef, i8 noundef zeroext, ptr noundef) #2

; Function Attrs: inlinehint nounwind
define internal i32 @isvalue(ptr noundef %0) #3 {
  %2 = alloca ptr, align 2
  store ptr %0, ptr %2, align 2, !tbaa !18
  %3 = load ptr, ptr %2, align 2, !tbaa !18
  %4 = icmp ne ptr %3, null
  br i1 %4, label %5, label %19

5:                                                ; preds = %1
  %6 = load ptr, ptr %2, align 2, !tbaa !18
  %7 = getelementptr inbounds nuw %struct.Node, ptr %6, i32 0, i32 0
  %8 = load i8, ptr %7, align 1, !tbaa !19
  %9 = zext i8 %8 to i32
  %10 = icmp slt i32 %9, 14
  br i1 %10, label %17, label %11

11:                                               ; preds = %5
  %12 = load ptr, ptr %2, align 2, !tbaa !18
  %13 = getelementptr inbounds nuw %struct.Node, ptr %12, i32 0, i32 2
  %14 = load i8, ptr %13, align 1, !tbaa !21
  %15 = zext i8 %14 to i32
  %16 = icmp ne i32 %15, 0
  br label %17

17:                                               ; preds = %11, %5
  %18 = phi i1 [ true, %5 ], [ %16, %11 ]
  br label %19

19:                                               ; preds = %17, %1
  %20 = phi i1 [ false, %1 ], [ %18, %17 ]
  %21 = zext i1 %20 to i32
  ret i32 %21
}

; Function Attrs: noreturn
declare void @synerr(ptr noundef) #1

declare zeroext i8 @ast_type(ptr noundef) #2

attributes #0 = { nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68020" "target-features"="+isa-68881" }
attributes #1 = { noreturn "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68020" "target-features"="+isa-68881" }
attributes #2 = { "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68020" "target-features"="+isa-68881" }
attributes #3 = { inlinehint nounwind "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="M68020" "target-features"="+isa-68881" }
attributes #4 = { noreturn }

!llvm.module.flags = !{!0, !1}
!llvm.ident = !{!2}
!llvm.errno.tbaa = !{!3}

!0 = !{i32 8, !"PIC Level", i32 2}
!1 = !{i32 7, !"PIE Level", i32 2}
!2 = !{!"clang version 24.0.0git (https://github.com/llvm/llvm-project.git db3e292d64c03d9bafb37921e3b7ee81589ad68a)"}
!3 = !{!4, !5, i64 0}
!4 = !{!"__libc_errno", !5, i64 0}
!5 = !{!"int", !6, i64 0}
!6 = !{!"omnipotent char", !7, i64 0}
!7 = !{!"Simple C/C++ TBAA"}
!8 = !{!9, !9, i64 0}
!9 = !{!"any pointer", !6, i64 0}
!10 = !{!6, !6, i64 0}
!11 = !{!12, !9, i64 32}
!12 = !{!"", !9, i64 0, !6, i64 4, !9, i64 32, !6, i64 36, !13, i64 80}
!13 = !{!"p1 omnipotent char", !9, i64 0}
!14 = !{!12, !13, i64 80}
!15 = !{!16, !17, i64 24}
!16 = !{!"", !6, i64 0, !17, i64 24}
!17 = !{!"p1 _ZTS4Node", !9, i64 0}
!18 = !{!17, !17, i64 0}
!19 = !{!20, !6, i64 0}
!20 = !{!"Node", !6, i64 0, !6, i64 1, !6, i64 8, !6, i64 9}
!21 = !{!20, !6, i64 8}
