target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = alloca [8 x i8]
  store i32 131073, ptr %0
  %1 = getelementptr inbounds nuw i8, ptr %0, i16 4
  store i32 196609, ptr %1
  br label %b3

b3:
  %2 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %b1 ], [ %4, %b27 ]
  %3 = phi i16 [ 0, %b1 ], [ %55, %b27 ]
  %4 = tail call cc 1005 addrspace(1) ptr @N$DRES(ptr nonnull %2, i16 6)
  %5 = getelementptr inbounds nuw [2 x i8], ptr %0, i16 %3
  %6 = load i16, ptr %5, !tbaa !2
  %7 = or i16 %6, 1
  %8 = getelementptr i8, ptr %4, i16 -4
  %9 = load i16, ptr %8
  %10 = icmp eq i16 %9, 0
  br i1 %10, label %b20, label %b6

b5:
  %11 = getelementptr i8, ptr %4, i16 -4
  %12 = load i16, ptr %11
  %13 = icmp eq i16 %12, 0
  br i1 %13, label %b77, label %b28

b6:
  %14 = add i16 %9, -1
  %15 = and i16 %7, %14
  %16 = mul i16 %15, 6
  %17 = getelementptr inbounds i8, ptr %4, i16 %16
  %18 = load i16, ptr %17
  %19 = icmp eq i16 %18, 0
  br i1 %19, label %b20, label %20

20:
  br label %b18

b12:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b16:
  %21 = add nuw i16 %29, 1
  %22 = and i16 %21, %14
  %23 = mul i16 %22, 6
  %24 = getelementptr inbounds i8, ptr %4, i16 %23
  %25 = load i16, ptr %24
  %26 = icmp eq i16 %25, 0
  br i1 %26, label %b20, label %b18

b18:
  %27 = phi i16 [ %25, %b16 ], [ %18, %20 ]
  %28 = phi i16 [ %23, %b16 ], [ %16, %20 ]
  %29 = phi i16 [ %22, %b16 ], [ %15, %20 ]
  %30 = icmp eq i16 %27, %7
  br i1 %30, label %b19, label %b16

b19:
  %31 = getelementptr inbounds i8, ptr %4, i16 %28
  %32 = getelementptr i8, ptr %31, i16 2
  %33 = load i16, ptr %32
  %34 = icmp eq i16 %33, %6
  br i1 %34, label %b26, label %b16

b20:
  %.ph3 = phi i16 [ 0, %b3 ], [ %15, %b6 ], [ %22, %b16 ]
  %35 = icmp ult i16 %.ph3, %9
  br i1 %35, label %b23, label %b12, !prof !17

b23:
  %36 = mul i16 %.ph3, 6
  %37 = getelementptr inbounds i8, ptr %4, i16 %36
  store i16 %7, ptr %37
  %38 = getelementptr i8, ptr %4, i16 -4
  %39 = load i16, ptr %38
  %40 = icmp ult i16 %.ph3, %39
  br i1 %40, label %b25, label %b12, !prof !17

b25:
  %41 = getelementptr i8, ptr %4, i16 %36
  %42 = getelementptr i8, ptr %41, i16 2
  store i16 %6, ptr %42
  %43 = getelementptr i8, ptr %4, i16 -2
  %44 = load i16, ptr %43
  %45 = add i16 %44, 1
  store i16 %45, ptr %43
  %46 = getelementptr i8, ptr %4, i16 -4
  %47 = load i16, ptr %46
  br label %b26

b26:
  %48 = phi i16 [ %47, %b25 ], [ %9, %b19 ]
  %49 = phi i16 [ %.ph3, %b25 ], [ %29, %b19 ]
  %50 = icmp ult i16 %49, %48
  br i1 %50, label %b27, label %b12, !prof !17

b27:
  %51 = mul i16 %49, 6
  %52 = getelementptr inbounds i8, ptr %4, i16 %51
  %53 = mul i16 %6, 10
  %54 = getelementptr i8, ptr %52, i16 4
  store i16 %53, ptr %54
  %55 = add nuw nsw i16 %3, 1
  %exitcond = icmp eq i16 %55, 4
  br i1 %exitcond, label %b5, label %b3

b28:
  %56 = add i16 %12, -1
  br label %b31

b31:
  %57 = phi i16 [ 1, %b28 ], [ %62, %b37 ]
  %58 = and i16 %57, %56
  %59 = mul i16 %58, 6
  %60 = getelementptr inbounds i8, ptr %4, i16 %59
  %61 = load i16, ptr %60
  switch i16 %61, label %b37 [
    i16 0, label %69
    i16 1, label %b40
  ]

b37:
  %62 = add nuw i16 %58, 1
  br label %b31

b40:
  %63 = getelementptr i8, ptr %4, i16 %59
  %64 = getelementptr i8, ptr %63, i16 2
  %65 = load i16, ptr %64
  %66 = icmp eq i16 %65, 1
  br i1 %66, label %b43, label %b37

b43:
  %67 = getelementptr i8, ptr %60, i16 4
  %68 = load i16, ptr %67
  br label %b45

69:
  br label %b45

b45:
  %70 = phi i16 [ %68, %b43 ], [ %61, %69 ]
  br label %b48

b48:
  %71 = phi i16 [ 3, %b45 ], [ %76, %b54 ]
  %72 = and i16 %71, %56
  %73 = mul i16 %72, 6
  %74 = getelementptr inbounds i8, ptr %4, i16 %73
  %75 = load i16, ptr %74
  switch i16 %75, label %b54 [
    i16 0, label %83
    i16 3, label %b57
  ]

b54:
  %76 = add nuw i16 %72, 1
  br label %b48

b57:
  %77 = getelementptr i8, ptr %4, i16 %73
  %78 = getelementptr i8, ptr %77, i16 2
  %79 = load i16, ptr %78
  %80 = icmp eq i16 %79, 3
  br i1 %80, label %b60, label %b54

b60:
  %81 = getelementptr i8, ptr %74, i16 4
  %82 = load i16, ptr %81
  br label %b62

83:
  br label %b62

b62:
  %84 = phi i16 [ %82, %b60 ], [ %75, %83 ]
  br label %b65

b65:
  %85 = phi i16 [ 9, %b62 ], [ %90, %b71 ]
  %86 = and i16 %85, %56
  %87 = mul i16 %86, 6
  %88 = getelementptr inbounds i8, ptr %4, i16 %87
  %89 = load i16, ptr %88
  switch i16 %89, label %b71 [
    i16 0, label %95
    i16 9, label %b74
  ]

b71:
  %90 = add nuw i16 %86, 1
  br label %b65

b74:
  %91 = getelementptr i8, ptr %4, i16 %87
  %92 = getelementptr i8, ptr %91, i16 2
  %93 = load i16, ptr %92
  %94 = icmp eq i16 %93, 9
  br i1 %94, label %b78, label %b71

95:
  br label %b77

b77:
  %96 = phi i16 [ %84, %b78 ], [ 0, %b5 ], [ %84, %95 ]
  %97 = phi i16 [ %70, %b78 ], [ 0, %b5 ], [ %70, %95 ]
  %98 = phi i16 [ %102, %b78 ], [ 5, %b5 ], [ 5, %95 ]
  %99 = add i16 %97, %96
  %100 = add i16 %99, %98
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %4)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  ret i16 %100

b78:
  %101 = getelementptr i8, ptr %88, i16 4
  %102 = load i16, ptr %101
  br label %b77
}

declare cc 1005 ptr @N$DRES(ptr, i16) addrspace(1)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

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
!11 = !{i8 0, i8 2}
!12 = !{i8 0, i8 2}
!13 = !{i8 0, i8 2}
!14 = !{i8 0, i8 2}
!15 = !{i8 0, i8 2}
!16 = !{!"branch_weights", i32 1, i32 1048575}
!17 = !{!"branch_weights", i32 1048575, i32 1}
