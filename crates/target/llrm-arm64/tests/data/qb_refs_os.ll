; ModuleID = 'refs.c'
source_filename = "refs.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

%struct.Proc = type { i32, i32, i8, i8, i32, i32, i32, i32, i16, i32, i32, ptr, i32, ptr, i8 }
%struct.Comp = type { ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, i32, ptr, i32, i8, i16, i32, i8, i8, ptr, i8, i8, i8, ptr, i8, i8, i32, ptr, ptr, [16 x i32], i32, ptr, ptr, i16, i8, i16, i32, i32, i8, i32, i32, i32, i8, i32, i8, i8, i8, i16, i64, ptr, ptr, i32, i8, i8, [1024 x %struct.anon] }
%struct.anon = type { %struct.MemoKey, i32, i32, i8 }
%struct.MemoKey = type { i32, i32, i8, i8, i8, i8 }
%struct.Var = type { i32, i32, i32, i8, i8, [2 x i8] }
%struct.Symb = type { ptr, %struct.Table, %struct.Table, %struct.Table, i32, i32, i32, %struct.Table, [26 x i8], [1024 x i32], [1024 x i32] }
%struct.Table = type { %struct.AlloOwner, ptr, ptr, i32, i32, i32, i32, i32, [6 x i32], [6 x i32] }
%struct.AlloOwner = type { ptr }
%struct.Node = type <{ i8, i8, i8, i8, i8, i8, i8, i8, i8, [7 x i8], ptr, ptr, ptr, i16, [2 x i8], i32, i32, %struct.RecRef, i32, i8, i8, %struct.Jump, [8 x i8], [6 x i8], ptr }>
%struct.RecRef = type { i32, i32, i32, i8, i8, i32 }
%struct.Jump = type { i32, i32, i32 }
%struct.Name = type { i32, i32, i32, i8, i8, i16 }
%struct.Binding = type { i32, i32, ptr, i16, [2 x i32], [2 x i32], [2 x i16], i32, i32 }
%struct.TypeDef = type { i32, i16, i32, i32, ptr, i32, i32, ptr, i32, i32, ptr }
%struct.Decl = type { %struct.Arena, ptr, i32, i32, i32, i32, i32, i32, i8, i8, i8, i8, i8, ptr, i32, i32, i32, i32, ptr, %struct.BTab, i32, i32, ptr, i32, i32, ptr }
%struct.Arena = type { ptr, ptr, ptr, i64 }
%struct.BTab = type { ptr, i32, i32, i32, i32 }
%struct.Blok = type { %struct.Arena, %struct.BTab, %struct.BTab, i32 }
%struct.Loc = type { i32 }
%struct.Param = type { i32, i32, i8 }
%struct.Failure = type { i8, i8, i32, i32, ptr, i32, i16, ptr }
%struct.Field = type { i32, i32, i32, i32, i16, i8, i8, i16 }
%union.Cell = type { double }
%struct.FieldDim = type { i32, i32 }
%struct.Fault = type { ptr, ptr }

@expr_ktype = external constant [5 x i8], align 1
@comp_etkind = external constant [8 x i8], align 1
@ref_vtype.byte = internal constant [8 x i8] c"\00\02\14\04\08\03\02\01", align 1
@mem_base = external global ptr, align 8
@decl_etsize = external constant [8 x i8], align 1
@blok_noproc = external constant %struct.Proc, align 8

; Function Attrs: nounwind optsize
define dso_local i32 @ref_recarray(ptr noundef %0, i32 noundef %1, i32 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  store ptr %0, ptr %4, align 8, !tbaa !14
  store i32 %1, ptr %5, align 4, !tbaa !17
  store i32 %2, ptr %6, align 4, !tbaa !17
  %7 = load ptr, ptr %4, align 8, !tbaa !14
  %8 = load i32, ptr %5, align 4, !tbaa !17
  %9 = load i32, ptr %6, align 4, !tbaa !17
  %10 = call i32 @recvar(ptr noundef %7, i32 noundef %8, i32 noundef %9, i8 noundef -128) #9
  ret i32 %10
}

; Function Attrs: nounwind optsize
define internal i32 @recvar(ptr noundef %0, i32 noundef %1, i32 noundef %2, i8 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i8, align 1
  %9 = alloca i32, align 4
  store ptr %0, ptr %5, align 8, !tbaa !14
  store i32 %1, ptr %6, align 4, !tbaa !17
  store i32 %2, ptr %7, align 4, !tbaa !17
  store i8 %3, ptr %8, align 1, !tbaa !18
  call void @llvm.lifetime.start.p0(i64 -1, ptr %9) #10
  %10 = load ptr, ptr %5, align 8, !tbaa !14
  %11 = load i32, ptr %6, align 4, !tbaa !17
  %12 = call i32 @comp_scope(ptr noundef %10, i32 noundef %11) #9
  store i32 %12, ptr %9, align 4, !tbaa !17
  %13 = load ptr, ptr %5, align 8, !tbaa !14
  %14 = getelementptr inbounds nuw %struct.Comp, ptr %13, i32 0, i32 3
  %15 = load ptr, ptr %14, align 8, !tbaa !19
  %16 = load i32, ptr %9, align 4, !tbaa !17
  %17 = load i32, ptr %7, align 4, !tbaa !17
  %18 = add i32 64, %17
  %19 = load i8, ptr %8, align 1, !tbaa !18
  %20 = load ptr, ptr %5, align 8, !tbaa !14
  %21 = getelementptr inbounds nuw %struct.Comp, ptr %20, i32 0, i32 52
  %22 = load i32, ptr %21, align 4, !tbaa !40
  %23 = load ptr, ptr %5, align 8, !tbaa !14
  %24 = getelementptr inbounds nuw %struct.Comp, ptr %23, i32 0, i32 53
  %25 = load i8, ptr %24, align 8, !tbaa !41, !range !42, !noundef !43
  %26 = trunc i8 %25 to i1
  %27 = call i32 @symb_find_var(ptr noundef %15, i32 noundef %16, i32 noundef %18, i8 noundef %19, i32 noundef %22, i1 noundef %26) #9
  call void @llvm.lifetime.end.p0(i64 -1, ptr %9) #10
  ret i32 %27
}

; Function Attrs: nounwind optsize
define dso_local i32 @ref_arrayof(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !14
  store i32 %1, ptr %4, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %7 = load ptr, ptr %3, align 8, !tbaa !14
  %8 = getelementptr inbounds nuw %struct.Comp, ptr %7, i32 0, i32 3
  %9 = load ptr, ptr %8, align 8, !tbaa !19
  %10 = load i32, ptr %4, align 4, !tbaa !17
  %11 = call ptr @symb_var(ptr noundef %9, i32 noundef %10) #9
  %12 = getelementptr inbounds nuw %struct.Var, ptr %11, i32 0, i32 2
  %13 = load i32, ptr %12, align 1, !tbaa !44
  store i32 %13, ptr %5, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %14 = load ptr, ptr %3, align 8, !tbaa !14
  %15 = getelementptr inbounds nuw %struct.Comp, ptr %14, i32 0, i32 4
  %16 = load ptr, ptr %15, align 8, !tbaa !46
  %17 = load i32, ptr %5, align 4, !tbaa !17
  %18 = call i32 @scop_rec(ptr noundef %16, i32 noundef %17, i1 noundef true) #9
  store i32 %18, ptr %6, align 4, !tbaa !17
  %19 = load i32, ptr %6, align 4, !tbaa !17
  %20 = icmp ne i32 %19, 0
  br i1 %20, label %21, label %26

21:                                               ; preds = %2
  %22 = load ptr, ptr %3, align 8, !tbaa !14
  %23 = load i32, ptr %5, align 4, !tbaa !17
  %24 = load i32, ptr %6, align 4, !tbaa !17
  %25 = call i32 @ref_recarray(ptr noundef %22, i32 noundef %23, i32 noundef %24) #9
  br label %28

26:                                               ; preds = %2
  %27 = load i32, ptr %4, align 4, !tbaa !17
  br label %28

28:                                               ; preds = %26, %21
  %29 = phi i32 [ %25, %21 ], [ %27, %26 ]
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  ret i32 %29
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr captures(none)) #1

; Function Attrs: inlinehint nounwind optsize
define internal ptr @symb_var(ptr noundef %0, i32 noundef %1) #2 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !47
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !47
  %6 = getelementptr inbounds nuw %struct.Symb, ptr %5, i32 0, i32 1
  %7 = getelementptr inbounds nuw %struct.Table, ptr %6, i32 0, i32 9
  %8 = getelementptr inbounds [6 x i32], ptr %7, i64 0, i64 1
  %9 = load i32, ptr %8, align 4, !tbaa !17
  %10 = call ptr @at(i32 noundef %9) #9
  %11 = load i32, ptr %4, align 4, !tbaa !17
  %12 = zext i32 %11 to i64
  %13 = getelementptr inbounds nuw %struct.Var, ptr %10, i64 %12
  ret ptr %13
}

; Function Attrs: optsize
declare i32 @scop_rec(ptr noundef, i32 noundef, i1 noundef) #3

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr captures(none)) #1

; Function Attrs: nounwind optsize
define dso_local ptr @ref_record(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %3) #10
  %4 = load ptr, ptr %2, align 8, !tbaa !14
  %5 = call ptr @record(ptr noundef %4) #9
  store ptr %5, ptr %3, align 8, !tbaa !48
  %6 = load ptr, ptr %3, align 8, !tbaa !48
  %7 = icmp ne ptr %6, null
  br i1 %7, label %8, label %16

8:                                                ; preds = %1
  %9 = load ptr, ptr %3, align 8, !tbaa !48
  %10 = getelementptr inbounds nuw %struct.Node, ptr %9, i32 0, i32 17
  %11 = getelementptr inbounds nuw %struct.RecRef, ptr %10, i32 0, i32 3
  %12 = load i8, ptr %11, align 4, !tbaa !49, !range !42, !noundef !43
  %13 = trunc i8 %12 to i1
  br i1 %13, label %14, label %16

14:                                               ; preds = %8
  %15 = load ptr, ptr %2, align 8, !tbaa !14
  call void @mismatch(ptr noundef %15) #11
  unreachable

16:                                               ; preds = %8, %1
  %17 = load ptr, ptr %3, align 8, !tbaa !48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %3) #10
  ret ptr %17
}

; Function Attrs: nounwind optsize
define internal ptr @record(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca i8, align 1
  %8 = alloca i32, align 4
  %9 = alloca ptr, align 8
  %10 = alloca i32, align 4
  %11 = alloca ptr, align 8
  %12 = alloca ptr, align 8
  %13 = alloca %struct.RecRef, align 4
  %14 = alloca %struct.RecRef, align 4
  %15 = alloca ptr, align 8
  %16 = alloca %struct.RecRef, align 4
  %17 = alloca ptr, align 8
  %18 = alloca i32, align 4
  %19 = alloca i32, align 4
  %20 = alloca ptr, align 8
  %21 = alloca %struct.RecRef, align 4
  store ptr %0, ptr %3, align 8, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %4) #10
  %22 = load ptr, ptr %3, align 8, !tbaa !14
  %23 = call ptr @reccall(ptr noundef %22) #9
  store ptr %23, ptr %4, align 8, !tbaa !48
  %24 = load ptr, ptr %4, align 8, !tbaa !48
  %25 = icmp ne ptr %24, null
  br i1 %25, label %26, label %28

26:                                               ; preds = %1
  %27 = load ptr, ptr %4, align 8, !tbaa !48
  store ptr %27, ptr %2, align 8
  store i32 1, ptr %5, align 4
  br label %200

28:                                               ; preds = %1
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %29 = load ptr, ptr %3, align 8, !tbaa !14
  %30 = getelementptr inbounds nuw %struct.Comp, ptr %29, i32 0, i32 20
  %31 = load ptr, ptr %30, align 8, !tbaa !53
  store ptr %31, ptr %6, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %32 = load ptr, ptr %6, align 8, !tbaa !54
  %33 = getelementptr inbounds i8, ptr %32, i64 1
  %34 = load i8, ptr %33, align 1, !tbaa !18
  store i8 %34, ptr %7, align 1, !tbaa !18
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  %35 = load ptr, ptr %6, align 8, !tbaa !54
  %36 = call i32 @comp_nameof(ptr noundef %35) #9
  store i32 %36, ptr %8, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %9) #10
  %37 = load ptr, ptr %6, align 8, !tbaa !54
  %38 = call ptr @comp_skipname(ptr noundef %37) #9
  store ptr %38, ptr %9, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %10) #10
  %39 = load ptr, ptr %9, align 8, !tbaa !54
  %40 = load i8, ptr %39, align 1, !tbaa !18
  %41 = zext i8 %40 to i32
  %42 = icmp eq i32 %41, 40
  br i1 %42, label %43, label %102

43:                                               ; preds = %28
  %44 = load ptr, ptr %3, align 8, !tbaa !14
  %45 = load i32, ptr %8, align 4, !tbaa !17
  %46 = call i32 @nrec(ptr noundef %44, i32 noundef %45, i1 noundef true) #9
  store i32 %46, ptr %10, align 4, !tbaa !17
  %47 = icmp ne i32 %46, 0
  br i1 %47, label %48, label %102

48:                                               ; preds = %43
  %49 = load ptr, ptr %9, align 8, !tbaa !54
  %50 = load ptr, ptr %3, align 8, !tbaa !14
  %51 = getelementptr inbounds nuw %struct.Comp, ptr %50, i32 0, i32 20
  store ptr %49, ptr %51, align 8, !tbaa !53
  call void @llvm.lifetime.start.p0(i64 -1, ptr %11) #10
  %52 = load ptr, ptr %3, align 8, !tbaa !14
  %53 = load ptr, ptr %3, align 8, !tbaa !14
  %54 = load i32, ptr %8, align 4, !tbaa !17
  %55 = load i32, ptr %10, align 4, !tbaa !17
  %56 = call i32 @ref_recarray(ptr noundef %53, i32 noundef %54, i32 noundef %55) #9
  %57 = call ptr @place(ptr noundef %52, i8 noundef -101, i32 noundef %56) #9
  store ptr %57, ptr %11, align 8, !tbaa !48
  %58 = load ptr, ptr %3, align 8, !tbaa !14
  %59 = getelementptr inbounds nuw %struct.Comp, ptr %58, i32 0, i32 20
  %60 = load ptr, ptr %59, align 8, !tbaa !53
  %61 = getelementptr inbounds i8, ptr %60, i64 0
  %62 = load i8, ptr %61, align 1, !tbaa !18
  %63 = zext i8 %62 to i32
  %64 = icmp eq i32 %63, 46
  br i1 %64, label %65, label %95

65:                                               ; preds = %48
  %66 = load ptr, ptr %3, align 8, !tbaa !14
  %67 = getelementptr inbounds nuw %struct.Comp, ptr %66, i32 0, i32 20
  %68 = load ptr, ptr %67, align 8, !tbaa !53
  %69 = getelementptr inbounds i8, ptr %68, i64 1
  %70 = load i8, ptr %69, align 1, !tbaa !18
  %71 = zext i8 %70 to i32
  %72 = icmp eq i32 %71, 1
  br i1 %72, label %73, label %95

73:                                               ; preds = %65
  call void @llvm.lifetime.start.p0(i64 -1, ptr %12) #10
  %74 = load ptr, ptr %3, align 8, !tbaa !14
  %75 = getelementptr inbounds nuw %struct.Comp, ptr %74, i32 0, i32 20
  %76 = load ptr, ptr %75, align 8, !tbaa !53
  %77 = getelementptr inbounds nuw i8, ptr %76, i32 1
  store ptr %77, ptr %75, align 8, !tbaa !53
  store ptr %77, ptr %12, align 8, !tbaa !54
  %78 = load ptr, ptr %3, align 8, !tbaa !14
  %79 = getelementptr inbounds nuw %struct.Comp, ptr %78, i32 0, i32 20
  %80 = load ptr, ptr %79, align 8, !tbaa !53
  %81 = call ptr @decl_item(ptr noundef %80) #9
  %82 = load ptr, ptr %3, align 8, !tbaa !14
  %83 = getelementptr inbounds nuw %struct.Comp, ptr %82, i32 0, i32 20
  store ptr %81, ptr %83, align 8, !tbaa !53
  %84 = load ptr, ptr %11, align 8, !tbaa !48
  %85 = getelementptr inbounds nuw %struct.Node, ptr %84, i32 0, i32 17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %13) #10
  %86 = load ptr, ptr %3, align 8, !tbaa !14
  %87 = load ptr, ptr %11, align 8, !tbaa !48
  %88 = load i32, ptr %10, align 4, !tbaa !17
  %89 = load ptr, ptr %12, align 8, !tbaa !54
  %90 = getelementptr inbounds i8, ptr %89, i64 2
  %91 = load ptr, ptr %12, align 8, !tbaa !54
  %92 = getelementptr inbounds i8, ptr %91, i64 1
  %93 = load i8, ptr %92, align 1, !tbaa !18
  %94 = zext i8 %93 to i32
  call void @path(ptr dead_on_unwind writable sret(%struct.RecRef) align 4 %13, ptr noundef %86, ptr noundef %87, i32 noundef %88, ptr noundef %90, i32 noundef %94) #9
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %85, ptr align 4 %13, i64 20, i1 false), !tbaa.struct !55
  call void @llvm.lifetime.end.p0(i64 -1, ptr %13) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %12) #10
  br label %100

95:                                               ; preds = %65, %48
  %96 = load ptr, ptr %11, align 8, !tbaa !48
  %97 = getelementptr inbounds nuw %struct.Node, ptr %96, i32 0, i32 17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %14) #10
  %98 = load ptr, ptr %3, align 8, !tbaa !14
  %99 = load i32, ptr %10, align 4, !tbaa !17
  call void @whole(ptr dead_on_unwind writable sret(%struct.RecRef) align 4 %14, ptr noundef %98, i32 noundef %99, i32 noundef 0) #9
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %97, ptr align 4 %14, i64 20, i1 false), !tbaa.struct !55
  call void @llvm.lifetime.end.p0(i64 -1, ptr %14) #10
  br label %100

100:                                              ; preds = %95, %73
  %101 = load ptr, ptr %11, align 8, !tbaa !48
  store ptr %101, ptr %2, align 8
  store i32 1, ptr %5, align 4
  call void @llvm.lifetime.end.p0(i64 -1, ptr %11) #10
  br label %199

102:                                              ; preds = %43, %28
  %103 = load ptr, ptr %9, align 8, !tbaa !54
  %104 = load i8, ptr %103, align 1, !tbaa !18
  %105 = zext i8 %104 to i32
  %106 = icmp ne i32 %105, 40
  br i1 %106, label %107, label %127

107:                                              ; preds = %102
  %108 = load ptr, ptr %3, align 8, !tbaa !14
  %109 = load i32, ptr %8, align 4, !tbaa !17
  %110 = call i32 @nrec(ptr noundef %108, i32 noundef %109, i1 noundef false) #9
  store i32 %110, ptr %10, align 4, !tbaa !17
  %111 = icmp ne i32 %110, 0
  br i1 %111, label %112, label %127

112:                                              ; preds = %107
  %113 = load ptr, ptr %9, align 8, !tbaa !54
  %114 = load ptr, ptr %3, align 8, !tbaa !14
  %115 = getelementptr inbounds nuw %struct.Comp, ptr %114, i32 0, i32 20
  store ptr %113, ptr %115, align 8, !tbaa !53
  call void @llvm.lifetime.start.p0(i64 -1, ptr %15) #10
  %116 = load ptr, ptr %3, align 8, !tbaa !14
  %117 = load ptr, ptr %3, align 8, !tbaa !14
  %118 = load i32, ptr %8, align 4, !tbaa !17
  %119 = load i32, ptr %10, align 4, !tbaa !17
  %120 = call i32 @recvar(ptr noundef %117, i32 noundef %118, i32 noundef %119, i8 noundef -127) #9
  %121 = call ptr @place(ptr noundef %116, i8 noundef -102, i32 noundef %120) #9
  store ptr %121, ptr %15, align 8, !tbaa !48
  %122 = load ptr, ptr %15, align 8, !tbaa !48
  %123 = getelementptr inbounds nuw %struct.Node, ptr %122, i32 0, i32 17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %16) #10
  %124 = load ptr, ptr %3, align 8, !tbaa !14
  %125 = load i32, ptr %10, align 4, !tbaa !17
  call void @whole(ptr dead_on_unwind writable sret(%struct.RecRef) align 4 %16, ptr noundef %124, i32 noundef %125, i32 noundef 0) #9
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %123, ptr align 4 %16, i64 20, i1 false), !tbaa.struct !55
  call void @llvm.lifetime.end.p0(i64 -1, ptr %16) #10
  %126 = load ptr, ptr %15, align 8, !tbaa !48
  store ptr %126, ptr %2, align 8
  store i32 1, ptr %5, align 4
  call void @llvm.lifetime.end.p0(i64 -1, ptr %15) #10
  br label %199

127:                                              ; preds = %107, %102
  call void @llvm.lifetime.start.p0(i64 -1, ptr %17) #10
  %128 = load ptr, ptr %6, align 8, !tbaa !54
  %129 = getelementptr inbounds i8, ptr %128, i64 2
  store ptr %129, ptr %17, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %18) #10
  %130 = load i8, ptr %7, align 1, !tbaa !18
  %131 = zext i8 %130 to i32
  %132 = sub nsw i32 %131, 1
  store i32 %132, ptr %18, align 4, !tbaa !17
  br label %133

133:                                              ; preds = %192, %127
  %134 = load i32, ptr %18, align 4, !tbaa !17
  %135 = icmp sgt i32 %134, 0
  br i1 %135, label %137, label %136

136:                                              ; preds = %133
  store i32 2, ptr %5, align 4
  br label %195

137:                                              ; preds = %133
  %138 = load ptr, ptr %17, align 8, !tbaa !54
  %139 = load i32, ptr %18, align 4, !tbaa !17
  %140 = zext i32 %139 to i64
  %141 = getelementptr inbounds nuw i8, ptr %138, i64 %140
  %142 = load i8, ptr %141, align 1, !tbaa !18
  %143 = zext i8 %142 to i32
  %144 = icmp ne i32 %143, 46
  br i1 %144, label %145, label %146

145:                                              ; preds = %137
  br label %192

146:                                              ; preds = %137
  call void @llvm.lifetime.start.p0(i64 -1, ptr %19) #10
  %147 = load ptr, ptr %3, align 8, !tbaa !14
  %148 = getelementptr inbounds nuw %struct.Comp, ptr %147, i32 0, i32 3
  %149 = load ptr, ptr %148, align 8, !tbaa !19
  %150 = load ptr, ptr %3, align 8, !tbaa !14
  %151 = getelementptr inbounds nuw %struct.Comp, ptr %150, i32 0, i32 50
  %152 = load i32, ptr %151, align 4, !tbaa !57
  %153 = call i32 @sc_number(i32 noundef %152) #9
  %154 = load ptr, ptr %17, align 8, !tbaa !54
  %155 = load i32, ptr %18, align 4, !tbaa !17
  %156 = trunc i32 %155 to i8
  %157 = call i32 @symb_find_name(ptr noundef %149, i32 noundef %153, ptr noundef %154, i8 noundef %156) #9
  store i32 %157, ptr %19, align 4, !tbaa !17
  %158 = load ptr, ptr %3, align 8, !tbaa !14
  %159 = load i32, ptr %19, align 4, !tbaa !17
  %160 = call i32 @nrec(ptr noundef %158, i32 noundef %159, i1 noundef false) #9
  store i32 %160, ptr %10, align 4, !tbaa !17
  %161 = load i32, ptr %10, align 4, !tbaa !17
  %162 = icmp ne i32 %161, 0
  br i1 %162, label %164, label %163

163:                                              ; preds = %146
  store i32 4, ptr %5, align 4
  br label %190

164:                                              ; preds = %146
  call void @llvm.lifetime.start.p0(i64 -1, ptr %20) #10
  %165 = load ptr, ptr %3, align 8, !tbaa !14
  %166 = load ptr, ptr %3, align 8, !tbaa !14
  %167 = load i32, ptr %19, align 4, !tbaa !17
  %168 = load i32, ptr %10, align 4, !tbaa !17
  %169 = call i32 @recvar(ptr noundef %166, i32 noundef %167, i32 noundef %168, i8 noundef -127) #9
  %170 = call ptr @place(ptr noundef %165, i8 noundef -102, i32 noundef %169) #9
  store ptr %170, ptr %20, align 8, !tbaa !48
  %171 = load ptr, ptr %9, align 8, !tbaa !54
  %172 = load ptr, ptr %3, align 8, !tbaa !14
  %173 = getelementptr inbounds nuw %struct.Comp, ptr %172, i32 0, i32 20
  store ptr %171, ptr %173, align 8, !tbaa !53
  %174 = load ptr, ptr %20, align 8, !tbaa !48
  %175 = getelementptr inbounds nuw %struct.Node, ptr %174, i32 0, i32 17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %21) #10
  %176 = load ptr, ptr %3, align 8, !tbaa !14
  %177 = load ptr, ptr %20, align 8, !tbaa !48
  %178 = load i32, ptr %10, align 4, !tbaa !17
  %179 = load ptr, ptr %17, align 8, !tbaa !54
  %180 = load i32, ptr %18, align 4, !tbaa !17
  %181 = zext i32 %180 to i64
  %182 = getelementptr inbounds nuw i8, ptr %179, i64 %181
  %183 = getelementptr inbounds i8, ptr %182, i64 1
  %184 = load i8, ptr %7, align 1, !tbaa !18
  %185 = zext i8 %184 to i32
  %186 = load i32, ptr %18, align 4, !tbaa !17
  %187 = sub i32 %185, %186
  %188 = sub i32 %187, 1
  call void @path(ptr dead_on_unwind writable sret(%struct.RecRef) align 4 %21, ptr noundef %176, ptr noundef %177, i32 noundef %178, ptr noundef %183, i32 noundef %188) #9
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %175, ptr align 4 %21, i64 20, i1 false), !tbaa.struct !55
  call void @llvm.lifetime.end.p0(i64 -1, ptr %21) #10
  %189 = load ptr, ptr %20, align 8, !tbaa !48
  store ptr %189, ptr %2, align 8
  store i32 1, ptr %5, align 4
  call void @llvm.lifetime.end.p0(i64 -1, ptr %20) #10
  br label %190

190:                                              ; preds = %164, %163
  call void @llvm.lifetime.end.p0(i64 -1, ptr %19) #10
  %191 = load i32, ptr %5, align 4
  switch i32 %191, label %195 [
    i32 4, label %192
  ]

192:                                              ; preds = %190, %145
  %193 = load i32, ptr %18, align 4, !tbaa !17
  %194 = add i32 %193, -1
  store i32 %194, ptr %18, align 4, !tbaa !17
  br label %133, !llvm.loop !58

195:                                              ; preds = %190, %136
  call void @llvm.lifetime.end.p0(i64 -1, ptr %18) #10
  %196 = load i32, ptr %5, align 4
  switch i32 %196, label %198 [
    i32 2, label %197
  ]

197:                                              ; preds = %195
  store ptr null, ptr %2, align 8
  store i32 1, ptr %5, align 4
  br label %198

198:                                              ; preds = %197, %195
  call void @llvm.lifetime.end.p0(i64 -1, ptr %17) #10
  br label %199

199:                                              ; preds = %198, %112, %100
  call void @llvm.lifetime.end.p0(i64 -1, ptr %10) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %9) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  br label %200

200:                                              ; preds = %199, %26
  call void @llvm.lifetime.end.p0(i64 -1, ptr %4) #10
  %201 = load ptr, ptr %2, align 8
  ret ptr %201
}

; Function Attrs: noreturn nounwind optsize
define internal void @mismatch(ptr noundef %0) #4 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !14
  %3 = load ptr, ptr %2, align 8, !tbaa !14
  %4 = getelementptr inbounds nuw %struct.Comp, ptr %3, i32 0, i32 0
  %5 = load ptr, ptr %4, align 8, !tbaa !60
  call void @fault_error(ptr noundef %5, i8 noundef 11) #12
  unreachable
}

; Function Attrs: nounwind optsize
define dso_local ptr @ref_fieldarray(ptr noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca ptr, align 8
  %10 = alloca i32, align 4
  store ptr %0, ptr %5, align 8, !tbaa !14
  store ptr %1, ptr %6, align 8, !tbaa !61
  store ptr %2, ptr %7, align 8, !tbaa !63
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  %11 = load ptr, ptr %5, align 8, !tbaa !14
  %12 = getelementptr inbounds nuw %struct.Comp, ptr %11, i32 0, i32 20
  %13 = load ptr, ptr %12, align 8, !tbaa !53
  store ptr %13, ptr %8, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %9) #10
  %14 = load ptr, ptr %5, align 8, !tbaa !14
  %15 = call i8 @comp_cur(ptr noundef %14) #9
  %16 = zext i8 %15 to i32
  %17 = icmp eq i32 %16, 1
  br i1 %17, label %18, label %27

18:                                               ; preds = %3
  %19 = load ptr, ptr %5, align 8, !tbaa !14
  %20 = call i1 @arrayresult(ptr noundef %19) #9
  br i1 %20, label %27, label %21

21:                                               ; preds = %18
  %22 = load ptr, ptr %8, align 8, !tbaa !54
  %23 = call i1 @nofield(ptr noundef %22) #9
  br i1 %23, label %27, label %24

24:                                               ; preds = %21
  %25 = load ptr, ptr %5, align 8, !tbaa !14
  %26 = call ptr @record(ptr noundef %25) #9
  br label %28

27:                                               ; preds = %21, %18, %3
  br label %28

28:                                               ; preds = %27, %24
  %29 = phi ptr [ %26, %24 ], [ null, %27 ]
  store ptr %29, ptr %9, align 8, !tbaa !48
  %30 = load ptr, ptr %9, align 8, !tbaa !48
  %31 = icmp ne ptr %30, null
  br i1 %31, label %32, label %68

32:                                               ; preds = %28
  %33 = load ptr, ptr %9, align 8, !tbaa !48
  %34 = getelementptr inbounds nuw %struct.Node, ptr %33, i32 0, i32 17
  %35 = getelementptr inbounds nuw %struct.RecRef, ptr %34, i32 0, i32 3
  %36 = load i8, ptr %35, align 4, !tbaa !49, !range !42, !noundef !43
  %37 = trunc i8 %36 to i1
  br i1 %37, label %38, label %68

38:                                               ; preds = %32
  %39 = load ptr, ptr %7, align 8, !tbaa !63
  %40 = icmp ne ptr %39, null
  br i1 %40, label %50, label %41

41:                                               ; preds = %38
  %42 = load ptr, ptr %9, align 8, !tbaa !48
  %43 = getelementptr inbounds nuw %struct.Node, ptr %42, i32 0, i32 17
  %44 = getelementptr inbounds nuw %struct.RecRef, ptr %43, i32 0, i32 4
  %45 = load i8, ptr %44, align 1, !tbaa !64
  %46 = zext i8 %45 to i32
  %47 = icmp eq i32 %46, 2
  br i1 %47, label %48, label %50

48:                                               ; preds = %41
  %49 = load ptr, ptr %5, align 8, !tbaa !14
  call void @synerr(ptr noundef %49) #11
  unreachable

50:                                               ; preds = %41, %38
  %51 = load ptr, ptr %7, align 8, !tbaa !63
  %52 = icmp ne ptr %51, null
  br i1 %52, label %53, label %59

53:                                               ; preds = %50
  %54 = load ptr, ptr %9, align 8, !tbaa !48
  %55 = getelementptr inbounds nuw %struct.Node, ptr %54, i32 0, i32 17
  %56 = getelementptr inbounds nuw %struct.RecRef, ptr %55, i32 0, i32 4
  %57 = load i8, ptr %56, align 1, !tbaa !64
  %58 = load ptr, ptr %7, align 8, !tbaa !63
  store i8 %57, ptr %58, align 1, !tbaa !18
  br label %59

59:                                               ; preds = %53, %50
  %60 = load ptr, ptr %9, align 8, !tbaa !48
  %61 = getelementptr inbounds nuw %struct.Node, ptr %60, i32 0, i32 17
  %62 = getelementptr inbounds nuw %struct.RecRef, ptr %61, i32 0, i32 0
  %63 = load i32, ptr %62, align 4, !tbaa !65
  %64 = load ptr, ptr %6, align 8, !tbaa !61
  store i32 %63, ptr %64, align 4, !tbaa !17
  %65 = load ptr, ptr %5, align 8, !tbaa !14
  %66 = load ptr, ptr %9, align 8, !tbaa !48
  %67 = call ptr @expr_addr(ptr noundef %65, ptr noundef %66, i8 noundef 0) #9
  store ptr %67, ptr %4, align 8
  store i32 1, ptr %10, align 4
  br label %72

68:                                               ; preds = %32, %28
  %69 = load ptr, ptr %8, align 8, !tbaa !54
  %70 = load ptr, ptr %5, align 8, !tbaa !14
  %71 = getelementptr inbounds nuw %struct.Comp, ptr %70, i32 0, i32 20
  store ptr %69, ptr %71, align 8, !tbaa !53
  store ptr null, ptr %4, align 8
  store i32 1, ptr %10, align 4
  br label %72

72:                                               ; preds = %68, %59
  call void @llvm.lifetime.end.p0(i64 -1, ptr %9) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  %73 = load ptr, ptr %4, align 8
  ret ptr %73
}

; Function Attrs: inlinehint nounwind optsize
define internal i8 @comp_cur(ptr noundef %0) #2 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !14
  %3 = load ptr, ptr %2, align 8, !tbaa !14
  %4 = getelementptr inbounds nuw %struct.Comp, ptr %3, i32 0, i32 20
  %5 = call i8 @comp_peek(ptr noundef %4) #9
  ret i8 %5
}

; Function Attrs: nounwind optsize
define internal i1 @arrayresult(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %3) #10
  %5 = load ptr, ptr %2, align 8, !tbaa !14
  %6 = getelementptr inbounds nuw %struct.Comp, ptr %5, i32 0, i32 20
  %7 = load ptr, ptr %6, align 8, !tbaa !53
  %8 = call i32 @comp_nameof(ptr noundef %7) #9
  store i32 %8, ptr %3, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %4) #10
  %9 = load ptr, ptr %2, align 8, !tbaa !14
  %10 = getelementptr inbounds nuw %struct.Comp, ptr %9, i32 0, i32 3
  %11 = load ptr, ptr %10, align 8, !tbaa !19
  %12 = load i32, ptr %3, align 4, !tbaa !17
  %13 = call ptr @symb_name(ptr noundef %11, i32 noundef %12) #9
  %14 = getelementptr inbounds nuw %struct.Name, ptr %13, i32 0, i32 3
  %15 = load i8, ptr %14, align 1, !tbaa !66
  %16 = zext i8 %15 to i32
  %17 = and i32 %16, 8
  %18 = icmp ne i32 %17, 0
  br i1 %18, label %19, label %26

19:                                               ; preds = %1
  %20 = load ptr, ptr %2, align 8, !tbaa !14
  %21 = getelementptr inbounds nuw %struct.Comp, ptr %20, i32 0, i32 4
  %22 = load ptr, ptr %21, align 8, !tbaa !46
  %23 = load i32, ptr %3, align 4, !tbaa !17
  %24 = load i32, ptr %3, align 4, !tbaa !17
  %25 = call ptr @scop_get(ptr noundef %22, i32 noundef %23, i32 noundef %24) #9
  br label %27

26:                                               ; preds = %1
  br label %27

27:                                               ; preds = %26, %19
  %28 = phi ptr [ %25, %19 ], [ null, %26 ]
  store ptr %28, ptr %4, align 8, !tbaa !68
  %29 = load ptr, ptr %4, align 8, !tbaa !68
  %30 = icmp ne ptr %29, null
  br i1 %30, label %31, label %45

31:                                               ; preds = %27
  %32 = load ptr, ptr %4, align 8, !tbaa !68
  %33 = getelementptr inbounds nuw %struct.Binding, ptr %32, i32 0, i32 4
  %34 = getelementptr inbounds [2 x i32], ptr %33, i64 0, i64 1
  %35 = load i32, ptr %34, align 4, !tbaa !17
  %36 = icmp ne i32 %35, 0
  br i1 %36, label %43, label %37

37:                                               ; preds = %31
  %38 = load ptr, ptr %4, align 8, !tbaa !68
  %39 = getelementptr inbounds nuw %struct.Binding, ptr %38, i32 0, i32 5
  %40 = getelementptr inbounds [2 x i32], ptr %39, i64 0, i64 1
  %41 = load i32, ptr %40, align 4, !tbaa !17
  %42 = icmp ne i32 %41, 0
  br label %43

43:                                               ; preds = %37, %31
  %44 = phi i1 [ true, %31 ], [ %42, %37 ]
  br label %45

45:                                               ; preds = %43, %27
  %46 = phi i1 [ false, %27 ], [ %44, %43 ]
  call void @llvm.lifetime.end.p0(i64 -1, ptr %4) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %3) #10
  ret i1 %46
}

; Function Attrs: nounwind optsize
define internal i1 @nofield(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %3) #10
  %4 = load ptr, ptr %2, align 8, !tbaa !54
  %5 = call ptr @comp_skipname(ptr noundef %4) #9
  store ptr %5, ptr %3, align 8, !tbaa !54
  %6 = load ptr, ptr %2, align 8, !tbaa !54
  %7 = getelementptr inbounds i8, ptr %6, i64 2
  %8 = load ptr, ptr %2, align 8, !tbaa !54
  %9 = getelementptr inbounds i8, ptr %8, i64 1
  %10 = load i8, ptr %9, align 1, !tbaa !18
  %11 = zext i8 %10 to i64
  %12 = call ptr @memchr(ptr noundef %7, i32 noundef 46, i64 noundef %11) #13
  %13 = icmp ne ptr %12, null
  br i1 %13, label %27, label %14

14:                                               ; preds = %1
  %15 = load ptr, ptr %3, align 8, !tbaa !54
  %16 = load i8, ptr %15, align 1, !tbaa !18
  %17 = zext i8 %16 to i32
  %18 = icmp ne i32 %17, 40
  br i1 %18, label %25, label %19

19:                                               ; preds = %14
  %20 = load ptr, ptr %3, align 8, !tbaa !54
  %21 = call ptr @decl_paren(ptr noundef %20) #9
  %22 = load i8, ptr %21, align 1, !tbaa !18
  %23 = zext i8 %22 to i32
  %24 = icmp ne i32 %23, 46
  br label %25

25:                                               ; preds = %19, %14
  %26 = phi i1 [ true, %14 ], [ %24, %19 ]
  br label %27

27:                                               ; preds = %25, %1
  %28 = phi i1 [ false, %1 ], [ %26, %25 ]
  call void @llvm.lifetime.end.p0(i64 -1, ptr %3) #10
  ret i1 %28
}

; Function Attrs: noreturn nounwind optsize
define internal void @synerr(ptr noundef %0) #4 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !14
  %3 = load ptr, ptr %2, align 8, !tbaa !14
  %4 = getelementptr inbounds nuw %struct.Comp, ptr %3, i32 0, i32 0
  %5 = load ptr, ptr %4, align 8, !tbaa !60
  call void @fault_error(ptr noundef %5, i8 noundef 2) #12
  unreachable
}

; Function Attrs: optsize
declare ptr @expr_addr(ptr noundef, ptr noundef, i8 noundef) #3

; Function Attrs: nounwind optsize
define dso_local ptr @ref_arrayfield(ptr noundef %0, ptr noundef %1, i8 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i8, align 1
  %7 = alloca i8, align 1
  %8 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8, !tbaa !14
  store ptr %1, ptr %5, align 8, !tbaa !61
  store i8 %2, ptr %6, align 1, !tbaa !18
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %9 = load ptr, ptr %4, align 8, !tbaa !14
  %10 = getelementptr inbounds nuw %struct.Comp, ptr %9, i32 0, i32 45
  %11 = load i8, ptr %10, align 2, !tbaa !70
  store i8 %11, ptr %7, align 1, !tbaa !18
  %12 = load i8, ptr %6, align 1, !tbaa !18
  %13 = load ptr, ptr %4, align 8, !tbaa !14
  %14 = getelementptr inbounds nuw %struct.Comp, ptr %13, i32 0, i32 45
  store i8 %12, ptr %14, align 2, !tbaa !70
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  %15 = load ptr, ptr %4, align 8, !tbaa !14
  %16 = load ptr, ptr %5, align 8, !tbaa !61
  %17 = call ptr @ref_fieldarray(ptr noundef %15, ptr noundef %16, ptr noundef null) #9
  store ptr %17, ptr %8, align 8, !tbaa !48
  %18 = load i8, ptr %7, align 1, !tbaa !18
  %19 = load ptr, ptr %4, align 8, !tbaa !14
  %20 = getelementptr inbounds nuw %struct.Comp, ptr %19, i32 0, i32 45
  store i8 %18, ptr %20, align 2, !tbaa !70
  %21 = load ptr, ptr %8, align 8, !tbaa !48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  ret ptr %21
}

; Function Attrs: nounwind optsize
define dso_local ptr @ref_field(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !14
  store ptr %1, ptr %4, align 8, !tbaa !48
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %7 = load ptr, ptr %4, align 8, !tbaa !48
  %8 = getelementptr inbounds nuw %struct.Node, ptr %7, i32 0, i32 17
  %9 = getelementptr inbounds nuw %struct.RecRef, ptr %8, i32 0, i32 0
  %10 = load i32, ptr %9, align 4, !tbaa !65
  store i32 %10, ptr %5, align 4, !tbaa !17
  %11 = load i32, ptr %5, align 4, !tbaa !17
  %12 = icmp uge i32 %11, 64
  br i1 %12, label %13, label %15

13:                                               ; preds = %2
  %14 = load ptr, ptr %3, align 8, !tbaa !14
  call void @mismatch(ptr noundef %14) #11
  unreachable

15:                                               ; preds = %2
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %16 = load ptr, ptr %3, align 8, !tbaa !14
  %17 = getelementptr inbounds nuw %struct.Comp, ptr %16, i32 0, i32 8
  %18 = load ptr, ptr %17, align 8, !tbaa !71
  %19 = call ptr @ast_new(ptr noundef %18, i8 noundef 8) #9
  store ptr %19, ptr %6, align 8, !tbaa !48
  %20 = load ptr, ptr %4, align 8, !tbaa !48
  %21 = load ptr, ptr %6, align 8, !tbaa !48
  %22 = getelementptr inbounds nuw %struct.Node, ptr %21, i32 0, i32 10
  store ptr %20, ptr %22, align 8, !tbaa !72
  %23 = load i32, ptr %5, align 4, !tbaa !17
  %24 = icmp eq i32 %23, 5
  br i1 %24, label %25, label %26

25:                                               ; preds = %15
  br label %35

26:                                               ; preds = %15
  %27 = load i32, ptr %5, align 4, !tbaa !17
  %28 = zext i32 %27 to i64
  %29 = getelementptr inbounds nuw [8 x i8], ptr @comp_etkind, i64 0, i64 %28
  %30 = load i8, ptr %29, align 1, !tbaa !18
  %31 = zext i8 %30 to i64
  %32 = getelementptr inbounds nuw [5 x i8], ptr @expr_ktype, i64 0, i64 %31
  %33 = load i8, ptr %32, align 1, !tbaa !18
  %34 = zext i8 %33 to i32
  br label %35

35:                                               ; preds = %26, %25
  %36 = phi i32 [ 64, %25 ], [ %34, %26 ]
  %37 = trunc i32 %36 to i8
  %38 = load ptr, ptr %6, align 8, !tbaa !48
  %39 = getelementptr inbounds nuw %struct.Node, ptr %38, i32 0, i32 1
  store i8 %37, ptr %39, align 1, !tbaa !73
  %40 = load i32, ptr %5, align 4, !tbaa !17
  %41 = icmp eq i32 %40, 6
  %42 = zext i1 %41 to i64
  %43 = select i1 %41, i32 1, i32 0
  %44 = trunc i32 %43 to i8
  %45 = load ptr, ptr %6, align 8, !tbaa !48
  %46 = getelementptr inbounds nuw %struct.Node, ptr %45, i32 0, i32 2
  store i8 %44, ptr %46, align 2, !tbaa !74
  %47 = load ptr, ptr %6, align 8, !tbaa !48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  ret ptr %47
}

; Function Attrs: optsize
declare ptr @ast_new(ptr noundef, i8 noundef) #3

; Function Attrs: nounwind optsize
define dso_local ptr @ref_place(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  store ptr %0, ptr %4, align 8, !tbaa !14
  store ptr %1, ptr %5, align 8, !tbaa !61
  %10 = load ptr, ptr %4, align 8, !tbaa !14
  %11 = call i8 @comp_cur(ptr noundef %10) #9
  %12 = zext i8 %11 to i32
  %13 = icmp ne i32 %12, 1
  br i1 %13, label %14, label %16

14:                                               ; preds = %2
  %15 = load ptr, ptr %4, align 8, !tbaa !14
  call void @synerr(ptr noundef %15) #11
  unreachable

16:                                               ; preds = %2
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %17 = load ptr, ptr %4, align 8, !tbaa !14
  %18 = call ptr @ref_record(ptr noundef %17) #9
  store ptr %18, ptr %6, align 8, !tbaa !48
  %19 = load ptr, ptr %6, align 8, !tbaa !48
  %20 = icmp ne ptr %19, null
  br i1 %20, label %21, label %43

21:                                               ; preds = %16
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %22 = load ptr, ptr %6, align 8, !tbaa !48
  %23 = getelementptr inbounds nuw %struct.Node, ptr %22, i32 0, i32 17
  store ptr %23, ptr %7, align 8, !tbaa !63
  %24 = load ptr, ptr %7, align 8, !tbaa !63
  %25 = call i1 @desc_field(ptr noundef %24) #9
  br i1 %25, label %26, label %28

26:                                               ; preds = %21
  %27 = call i32 @va_pack(i8 noundef 1, i32 noundef 0) #9
  br label %39

28:                                               ; preds = %21
  %29 = load ptr, ptr %7, align 8, !tbaa !63
  %30 = getelementptr inbounds nuw %struct.RecRef, ptr %29, i32 0, i32 0
  %31 = load i32, ptr %30, align 4, !tbaa !75
  %32 = icmp eq i32 %31, 1
  %33 = zext i1 %32 to i64
  %34 = select i1 %32, i32 3, i32 2
  %35 = trunc i32 %34 to i8
  %36 = load ptr, ptr %7, align 8, !tbaa !63
  %37 = call i32 @field_size(ptr noundef %36) #9
  %38 = call i32 @va_pack(i8 noundef %35, i32 noundef %37) #9
  br label %39

39:                                               ; preds = %28, %26
  %40 = phi i32 [ %27, %26 ], [ %38, %28 ]
  %41 = load ptr, ptr %5, align 8, !tbaa !61
  store i32 %40, ptr %41, align 4, !tbaa !17
  %42 = load ptr, ptr %6, align 8, !tbaa !48
  store ptr %42, ptr %3, align 8
  store i32 1, ptr %8, align 4
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  br label %77

43:                                               ; preds = %16
  call void @llvm.lifetime.start.p0(i64 -1, ptr %9) #10
  %44 = load ptr, ptr %4, align 8, !tbaa !14
  %45 = call i32 @comp_var(ptr noundef %44, i8 noundef 0, i32 noundef 0) #9
  store i32 %45, ptr %9, align 4, !tbaa !17
  %46 = load ptr, ptr %4, align 8, !tbaa !14
  %47 = load i32, ptr %9, align 4, !tbaa !17
  %48 = call i32 @vakind(ptr noundef %46, i32 noundef %47) #9
  %49 = load ptr, ptr %5, align 8, !tbaa !61
  store i32 %48, ptr %49, align 4, !tbaa !17
  %50 = load ptr, ptr %4, align 8, !tbaa !14
  %51 = getelementptr inbounds nuw %struct.Comp, ptr %50, i32 0, i32 3
  %52 = load ptr, ptr %51, align 8, !tbaa !19
  %53 = load i32, ptr %9, align 4, !tbaa !17
  %54 = call ptr @symb_var(ptr noundef %52, i32 noundef %53) #9
  %55 = getelementptr inbounds nuw %struct.Var, ptr %54, i32 0, i32 3
  %56 = load i8, ptr %55, align 1, !tbaa !76
  %57 = zext i8 %56 to i32
  %58 = and i32 %57, 128
  %59 = icmp ne i32 %58, 0
  br i1 %59, label %60, label %64

60:                                               ; preds = %43
  %61 = load ptr, ptr %4, align 8, !tbaa !14
  %62 = load i32, ptr %9, align 4, !tbaa !17
  %63 = call ptr @place(ptr noundef %61, i8 noundef -101, i32 noundef %62) #9
  store ptr %63, ptr %3, align 8
  store i32 1, ptr %8, align 4
  br label %76

64:                                               ; preds = %43
  %65 = load ptr, ptr %4, align 8, !tbaa !14
  %66 = load i32, ptr %9, align 4, !tbaa !17
  %67 = call i1 @comp_ispar(ptr noundef %65, i32 noundef %66) #9
  br i1 %67, label %68, label %72

68:                                               ; preds = %64
  %69 = load ptr, ptr %4, align 8, !tbaa !14
  %70 = load i32, ptr %9, align 4, !tbaa !17
  %71 = call ptr @place(ptr noundef %69, i8 noundef -64, i32 noundef %70) #9
  store ptr %71, ptr %3, align 8
  store i32 1, ptr %8, align 4
  br label %76

72:                                               ; preds = %64
  %73 = load ptr, ptr %4, align 8, !tbaa !14
  %74 = load i32, ptr %9, align 4, !tbaa !17
  %75 = call ptr @place(ptr noundef %73, i8 noundef -63, i32 noundef %74) #9
  store ptr %75, ptr %3, align 8
  store i32 1, ptr %8, align 4
  br label %76

76:                                               ; preds = %72, %68, %60
  call void @llvm.lifetime.end.p0(i64 -1, ptr %9) #10
  br label %77

77:                                               ; preds = %76, %39
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  %78 = load ptr, ptr %3, align 8
  ret ptr %78
}

; Function Attrs: nounwind optsize
define internal i1 @desc_field(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !63
  %3 = load ptr, ptr %2, align 8, !tbaa !63
  %4 = getelementptr inbounds nuw %struct.RecRef, ptr %3, i32 0, i32 0
  %5 = load i32, ptr %4, align 4, !tbaa !75
  %6 = icmp eq i32 %5, 5
  br i1 %6, label %7, label %13

7:                                                ; preds = %1
  %8 = load ptr, ptr %2, align 8, !tbaa !63
  %9 = getelementptr inbounds nuw %struct.RecRef, ptr %8, i32 0, i32 2
  %10 = load i32, ptr %9, align 4, !tbaa !77
  %11 = icmp ne i32 %10, 0
  %12 = xor i1 %11, true
  br label %13

13:                                               ; preds = %7, %1
  %14 = phi i1 [ false, %1 ], [ %12, %7 ]
  ret i1 %14
}

; Function Attrs: inlinehint nounwind optsize
define internal i32 @va_pack(i8 noundef %0, i32 noundef %1) #2 {
  %3 = alloca i8, align 1
  %4 = alloca i32, align 4
  store i8 %0, ptr %3, align 1, !tbaa !18
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load i8, ptr %3, align 1, !tbaa !18
  %6 = zext i8 %5 to i32
  %7 = shl i32 %6, 24
  %8 = load i32, ptr %4, align 4, !tbaa !17
  %9 = or i32 %7, %8
  ret i32 %9
}

; Function Attrs: nounwind optsize
define internal i32 @field_size(ptr noundef %0) #0 {
  %2 = alloca i32, align 4
  %3 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !63
  %4 = load ptr, ptr %3, align 8, !tbaa !63
  %5 = call i1 @desc_field(ptr noundef %4) #9
  br i1 %5, label %6, label %7

6:                                                ; preds = %1
  store i32 6, ptr %2, align 4
  br label %31

7:                                                ; preds = %1
  %8 = load ptr, ptr %3, align 8, !tbaa !63
  %9 = getelementptr inbounds nuw %struct.RecRef, ptr %8, i32 0, i32 0
  %10 = load i32, ptr %9, align 4, !tbaa !75
  %11 = icmp uge i32 %10, 64
  br i1 %11, label %17, label %12

12:                                               ; preds = %7
  %13 = load ptr, ptr %3, align 8, !tbaa !63
  %14 = getelementptr inbounds nuw %struct.RecRef, ptr %13, i32 0, i32 0
  %15 = load i32, ptr %14, align 4, !tbaa !75
  %16 = icmp eq i32 %15, 5
  br i1 %16, label %17, label %21

17:                                               ; preds = %12, %7
  %18 = load ptr, ptr %3, align 8, !tbaa !63
  %19 = getelementptr inbounds nuw %struct.RecRef, ptr %18, i32 0, i32 2
  %20 = load i32, ptr %19, align 4, !tbaa !77
  br label %29

21:                                               ; preds = %12
  %22 = load ptr, ptr %3, align 8, !tbaa !63
  %23 = getelementptr inbounds nuw %struct.RecRef, ptr %22, i32 0, i32 0
  %24 = load i32, ptr %23, align 4, !tbaa !75
  %25 = zext i32 %24 to i64
  %26 = getelementptr inbounds nuw [8 x i8], ptr @decl_etsize, i64 0, i64 %25
  %27 = load i8, ptr %26, align 1, !tbaa !18
  %28 = zext i8 %27 to i32
  br label %29

29:                                               ; preds = %21, %17
  %30 = phi i32 [ %20, %17 ], [ %28, %21 ]
  store i32 %30, ptr %2, align 4
  br label %31

31:                                               ; preds = %29, %6
  %32 = load i32, ptr %2, align 4
  ret i32 %32
}

; Function Attrs: optsize
declare i32 @comp_var(ptr noundef, i8 noundef, i32 noundef) #3

; Function Attrs: nounwind optsize
define internal i32 @vakind(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  store ptr %0, ptr %4, align 8, !tbaa !14
  store i32 %1, ptr %5, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %8 = load ptr, ptr %4, align 8, !tbaa !14
  %9 = getelementptr inbounds nuw %struct.Comp, ptr %8, i32 0, i32 3
  %10 = load ptr, ptr %9, align 8, !tbaa !19
  %11 = load i32, ptr %5, align 4, !tbaa !17
  %12 = call ptr @symb_var(ptr noundef %10, i32 noundef %11) #9
  store ptr %12, ptr %6, align 8, !tbaa !63
  %13 = load ptr, ptr %6, align 8, !tbaa !63
  %14 = getelementptr inbounds nuw %struct.Var, ptr %13, i32 0, i32 3
  %15 = load i8, ptr %14, align 1, !tbaa !76
  %16 = zext i8 %15 to i32
  %17 = and i32 %16, 4
  %18 = icmp ne i32 %17, 0
  br i1 %18, label %19, label %21

19:                                               ; preds = %2
  %20 = call i32 @va_pack(i8 noundef 2, i32 noundef 8) #9
  store i32 %20, ptr %3, align 4
  store i32 1, ptr %7, align 4
  br label %71

21:                                               ; preds = %2
  %22 = load ptr, ptr %6, align 8, !tbaa !63
  %23 = getelementptr inbounds nuw %struct.Var, ptr %22, i32 0, i32 3
  %24 = load i8, ptr %23, align 1, !tbaa !76
  %25 = zext i8 %24 to i32
  %26 = and i32 %25, 3
  switch i32 %26, label %69 [
    i32 1, label %27
    i32 2, label %57
  ]

27:                                               ; preds = %21
  %28 = load ptr, ptr %6, align 8, !tbaa !63
  %29 = getelementptr inbounds nuw %struct.Var, ptr %28, i32 0, i32 1
  %30 = load i32, ptr %29, align 1, !tbaa !78
  %31 = icmp eq i32 %30, 7
  br i1 %31, label %32, label %34

32:                                               ; preds = %27
  %33 = call i32 @va_pack(i8 noundef 2, i32 noundef 1) #9
  store i32 %33, ptr %3, align 4
  store i32 1, ptr %7, align 4
  br label %71

34:                                               ; preds = %27
  %35 = load ptr, ptr %6, align 8, !tbaa !63
  %36 = getelementptr inbounds nuw %struct.Var, ptr %35, i32 0, i32 1
  %37 = load i32, ptr %36, align 1, !tbaa !78
  %38 = icmp eq i32 %37, 6
  br i1 %38, label %39, label %48

39:                                               ; preds = %34
  %40 = load ptr, ptr %6, align 8, !tbaa !63
  %41 = getelementptr inbounds nuw %struct.Var, ptr %40, i32 0, i32 3
  %42 = load i8, ptr %41, align 1, !tbaa !76
  %43 = zext i8 %42 to i32
  %44 = and i32 %43, 128
  %45 = icmp ne i32 %44, 0
  br i1 %45, label %46, label %48

46:                                               ; preds = %39
  %47 = call i32 @va_pack(i8 noundef 2, i32 noundef 2) #9
  store i32 %47, ptr %3, align 4
  store i32 1, ptr %7, align 4
  br label %71

48:                                               ; preds = %39, %34
  %49 = load ptr, ptr %6, align 8, !tbaa !63
  %50 = getelementptr inbounds nuw %struct.Var, ptr %49, i32 0, i32 1
  %51 = load i32, ptr %50, align 1, !tbaa !78
  %52 = icmp eq i32 %51, 2
  %53 = zext i1 %52 to i64
  %54 = select i1 %52, i32 2, i32 3
  %55 = trunc i32 %54 to i8
  %56 = call i32 @va_pack(i8 noundef %55, i32 noundef 4) #9
  store i32 %56, ptr %3, align 4
  store i32 1, ptr %7, align 4
  br label %71

57:                                               ; preds = %21
  %58 = load ptr, ptr %4, align 8, !tbaa !14
  %59 = load i32, ptr %5, align 4, !tbaa !17
  %60 = load ptr, ptr %6, align 8, !tbaa !63
  %61 = getelementptr inbounds nuw %struct.Var, ptr %60, i32 0, i32 3
  %62 = load i8, ptr %61, align 1, !tbaa !76
  %63 = zext i8 %62 to i32
  %64 = and i32 %63, 128
  %65 = icmp ne i32 %64, 0
  %66 = call i16 @comp_fix(ptr noundef %58, i32 noundef %59, i1 noundef %65) #9
  %67 = zext i16 %66 to i32
  %68 = call i32 @va_pack(i8 noundef 1, i32 noundef %67) #9
  store i32 %68, ptr %3, align 4
  store i32 1, ptr %7, align 4
  br label %71

69:                                               ; preds = %21
  %70 = call i32 @va_pack(i8 noundef 2, i32 noundef 4) #9
  store i32 %70, ptr %3, align 4
  store i32 1, ptr %7, align 4
  br label %71

71:                                               ; preds = %69, %57, %48, %46, %32, %19
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  %72 = load i32, ptr %3, align 4
  ret i32 %72
}

; Function Attrs: nounwind optsize
define internal ptr @place(ptr noundef %0, i8 noundef %1, i32 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca i8, align 1
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8, !tbaa !14
  store i8 %1, ptr %5, align 1, !tbaa !18
  store i32 %2, ptr %6, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %8 = load ptr, ptr %4, align 8, !tbaa !14
  %9 = getelementptr inbounds nuw %struct.Comp, ptr %8, i32 0, i32 8
  %10 = load ptr, ptr %9, align 8, !tbaa !71
  %11 = call ptr @ast_new(ptr noundef %10, i8 noundef 7) #9
  store ptr %11, ptr %7, align 8, !tbaa !48
  %12 = load i8, ptr %5, align 1, !tbaa !18
  %13 = load ptr, ptr %7, align 8, !tbaa !48
  %14 = getelementptr inbounds nuw %struct.Node, ptr %13, i32 0, i32 3
  store i8 %12, ptr %14, align 1, !tbaa !79
  %15 = load i32, ptr %6, align 4, !tbaa !17
  %16 = load ptr, ptr %7, align 8, !tbaa !48
  %17 = getelementptr inbounds nuw %struct.Node, ptr %16, i32 0, i32 16
  store i32 %15, ptr %17, align 8, !tbaa !80
  %18 = load ptr, ptr %7, align 8, !tbaa !48
  %19 = getelementptr inbounds nuw %struct.Node, ptr %18, i32 0, i32 11
  store ptr null, ptr %19, align 8, !tbaa !81
  %20 = load ptr, ptr %7, align 8, !tbaa !48
  %21 = getelementptr inbounds nuw %struct.Node, ptr %20, i32 0, i32 1
  store i8 0, ptr %21, align 1, !tbaa !73
  %22 = load i8, ptr %5, align 1, !tbaa !18
  %23 = zext i8 %22 to i32
  %24 = icmp eq i32 %23, 155
  br i1 %24, label %25, label %28

25:                                               ; preds = %3
  %26 = load ptr, ptr %4, align 8, !tbaa !14
  %27 = load ptr, ptr %7, align 8, !tbaa !48
  call void @subs_args(ptr noundef %26, ptr noundef %27) #9
  br label %28

28:                                               ; preds = %25, %3
  %29 = load ptr, ptr %7, align 8, !tbaa !48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  ret ptr %29
}

; Function Attrs: inlinehint nounwind optsize
define internal i1 @comp_ispar(ptr noundef %0, i32 noundef %1) #2 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !14
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !14
  %6 = getelementptr inbounds nuw %struct.Comp, ptr %5, i32 0, i32 3
  %7 = load ptr, ptr %6, align 8, !tbaa !19
  %8 = load i32, ptr %4, align 4, !tbaa !17
  %9 = call ptr @symb_var(ptr noundef %7, i32 noundef %8) #9
  %10 = getelementptr inbounds nuw %struct.Var, ptr %9, i32 0, i32 3
  %11 = load i8, ptr %10, align 1, !tbaa !76
  %12 = zext i8 %11 to i32
  %13 = and i32 %12, 128
  %14 = icmp ne i32 %13, 0
  br i1 %14, label %21, label %15

15:                                               ; preds = %2
  %16 = load ptr, ptr %3, align 8, !tbaa !14
  %17 = getelementptr inbounds nuw %struct.Comp, ptr %16, i32 0, i32 3
  %18 = load ptr, ptr %17, align 8, !tbaa !19
  %19 = load i32, ptr %4, align 4, !tbaa !17
  %20 = call i1 @symb_is_ref(ptr noundef %18, i32 noundef %19) #9
  br label %21

21:                                               ; preds = %15, %2
  %22 = phi i1 [ false, %2 ], [ %20, %15 ]
  ret i1 %22
}

; Function Attrs: nounwind optsize
define dso_local ptr @ref_bytes(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !14
  store ptr %1, ptr %4, align 8, !tbaa !61
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %8 = load ptr, ptr %3, align 8, !tbaa !14
  %9 = getelementptr inbounds nuw %struct.Comp, ptr %8, i32 0, i32 20
  %10 = load ptr, ptr %9, align 8, !tbaa !53
  store ptr %10, ptr %5, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %11 = load ptr, ptr %3, align 8, !tbaa !14
  %12 = load ptr, ptr %4, align 8, !tbaa !61
  %13 = call ptr @ref_place(ptr noundef %11, ptr noundef %12) #9
  store ptr %13, ptr %6, align 8, !tbaa !48
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %14 = load ptr, ptr %6, align 8, !tbaa !48
  %15 = getelementptr inbounds nuw %struct.Node, ptr %14, i32 0, i32 17
  %16 = getelementptr inbounds nuw %struct.RecRef, ptr %15, i32 0, i32 0
  %17 = load i32, ptr %16, align 4, !tbaa !65
  store i32 %17, ptr %7, align 4, !tbaa !17
  %18 = load i32, ptr %7, align 4, !tbaa !17
  %19 = icmp uge i32 %18, 64
  br i1 %19, label %20, label %35

20:                                               ; preds = %2
  %21 = load ptr, ptr %3, align 8, !tbaa !14
  %22 = getelementptr inbounds nuw %struct.Comp, ptr %21, i32 0, i32 5
  %23 = load ptr, ptr %22, align 8, !tbaa !82
  %24 = load i32, ptr %7, align 4, !tbaa !17
  %25 = sub i32 %24, 64
  %26 = call ptr @decl_type(ptr noundef %23, i32 noundef %25) #9
  %27 = call i1 @decl_dynamic(ptr noundef %26) #9
  br i1 %27, label %28, label %35

28:                                               ; preds = %20
  %29 = load ptr, ptr %5, align 8, !tbaa !54
  %30 = load ptr, ptr %3, align 8, !tbaa !14
  %31 = getelementptr inbounds nuw %struct.Comp, ptr %30, i32 0, i32 20
  store ptr %29, ptr %31, align 8, !tbaa !53
  %32 = load ptr, ptr %3, align 8, !tbaa !14
  %33 = getelementptr inbounds nuw %struct.Comp, ptr %32, i32 0, i32 57
  store i8 30, ptr %33, align 2, !tbaa !83
  %34 = load ptr, ptr %3, align 8, !tbaa !14
  call void @mismatch(ptr noundef %34) #11
  unreachable

35:                                               ; preds = %20, %2
  %36 = load ptr, ptr %6, align 8, !tbaa !48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  ret ptr %36
}

; Function Attrs: inlinehint nounwind optsize
define internal i1 @decl_dynamic(ptr noundef %0) #2 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !63
  %3 = load ptr, ptr %2, align 8, !tbaa !63
  %4 = getelementptr inbounds nuw %struct.TypeDef, ptr %3, i32 0, i32 5
  %5 = load i32, ptr %4, align 8, !tbaa !84
  %6 = icmp ne i32 %5, 0
  br i1 %6, label %12, label %7

7:                                                ; preds = %1
  %8 = load ptr, ptr %2, align 8, !tbaa !63
  %9 = getelementptr inbounds nuw %struct.TypeDef, ptr %8, i32 0, i32 8
  %10 = load i32, ptr %9, align 8, !tbaa !86
  %11 = icmp ne i32 %10, 0
  br label %12

12:                                               ; preds = %7, %1
  %13 = phi i1 [ true, %1 ], [ %11, %7 ]
  ret i1 %13
}

; Function Attrs: inlinehint nounwind optsize
define internal ptr @decl_type(ptr noundef %0, i32 noundef %1) #2 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !63
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !63
  %6 = getelementptr inbounds nuw %struct.Decl, ptr %5, i32 0, i32 19
  %7 = load i32, ptr %4, align 4, !tbaa !17
  %8 = call ptr @btab_at(ptr noundef %6, i32 noundef %7) #9
  ret ptr %8
}

; Function Attrs: nounwind optsize
define dso_local i8 @ref_vtype(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca i8, align 1
  store ptr %0, ptr %3, align 8, !tbaa !14
  store ptr %1, ptr %4, align 8, !tbaa !48
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %8 = load ptr, ptr %4, align 8, !tbaa !48
  %9 = getelementptr inbounds nuw %struct.Node, ptr %8, i32 0, i32 17
  %10 = getelementptr inbounds nuw %struct.RecRef, ptr %9, i32 0, i32 0
  %11 = load i32, ptr %10, align 4, !tbaa !65
  store i32 %11, ptr %5, align 4, !tbaa !17
  %12 = load i32, ptr %5, align 4, !tbaa !17
  %13 = icmp ne i32 %12, 0
  br i1 %13, label %56, label %14

14:                                               ; preds = %2
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %15 = load ptr, ptr %3, align 8, !tbaa !14
  %16 = getelementptr inbounds nuw %struct.Comp, ptr %15, i32 0, i32 3
  %17 = load ptr, ptr %16, align 8, !tbaa !19
  %18 = load ptr, ptr %4, align 8, !tbaa !48
  %19 = getelementptr inbounds nuw %struct.Node, ptr %18, i32 0, i32 16
  %20 = load i32, ptr %19, align 8, !tbaa !80
  %21 = call ptr @symb_var(ptr noundef %17, i32 noundef %20) #9
  store ptr %21, ptr %6, align 8, !tbaa !63
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %22 = load ptr, ptr %6, align 8, !tbaa !63
  %23 = getelementptr inbounds nuw %struct.Var, ptr %22, i32 0, i32 3
  %24 = load i8, ptr %23, align 1, !tbaa !76
  %25 = zext i8 %24 to i32
  %26 = and i32 %25, 3
  %27 = trunc i32 %26 to i8
  store i8 %27, ptr %7, align 1, !tbaa !18
  %28 = load ptr, ptr %6, align 8, !tbaa !63
  %29 = getelementptr inbounds nuw %struct.Var, ptr %28, i32 0, i32 3
  %30 = load i8, ptr %29, align 1, !tbaa !76
  %31 = zext i8 %30 to i32
  %32 = and i32 %31, 4
  %33 = icmp ne i32 %32, 0
  br i1 %33, label %34, label %35

34:                                               ; preds = %14
  br label %54

35:                                               ; preds = %14
  %36 = load i8, ptr %7, align 1, !tbaa !18
  %37 = zext i8 %36 to i32
  %38 = icmp eq i32 %37, 1
  br i1 %38, label %39, label %46

39:                                               ; preds = %35
  %40 = load ptr, ptr %6, align 8, !tbaa !63
  %41 = getelementptr inbounds nuw %struct.Var, ptr %40, i32 0, i32 1
  %42 = load i32, ptr %41, align 1, !tbaa !78
  %43 = icmp eq i32 %42, 2
  %44 = zext i1 %43 to i64
  %45 = select i1 %43, i32 2, i32 1
  br label %52

46:                                               ; preds = %35
  %47 = load i8, ptr %7, align 1, !tbaa !18
  %48 = zext i8 %47 to i32
  %49 = icmp eq i32 %48, 2
  %50 = zext i1 %49 to i64
  %51 = select i1 %49, i32 5, i32 3
  br label %52

52:                                               ; preds = %46, %39
  %53 = phi i32 [ %45, %39 ], [ %51, %46 ]
  br label %54

54:                                               ; preds = %52, %34
  %55 = phi i32 [ 4, %34 ], [ %53, %52 ]
  store i32 %55, ptr %5, align 4, !tbaa !17
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  br label %56

56:                                               ; preds = %54, %2
  %57 = load i32, ptr %5, align 4, !tbaa !17
  %58 = icmp ugt i32 %57, 7
  br i1 %58, label %59, label %61

59:                                               ; preds = %56
  %60 = load ptr, ptr %3, align 8, !tbaa !14
  call void @mismatch(ptr noundef %60) #11
  unreachable

61:                                               ; preds = %56
  %62 = load i32, ptr %5, align 4, !tbaa !17
  %63 = zext i32 %62 to i64
  %64 = getelementptr inbounds nuw [8 x i8], ptr @ref_vtype.byte, i64 0, i64 %63
  %65 = load i8, ptr %64, align 1, !tbaa !18
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  ret i8 %65
}

; Function Attrs: nounwind optsize
define dso_local i1 @ref_len(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i8, align 1
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !14
  store ptr %1, ptr %4, align 8, !tbaa !61
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %10 = load ptr, ptr %3, align 8, !tbaa !14
  %11 = getelementptr inbounds nuw %struct.Comp, ptr %10, i32 0, i32 20
  %12 = load ptr, ptr %11, align 8, !tbaa !53
  store ptr %12, ptr %5, align 8, !tbaa !54
  %13 = load ptr, ptr %3, align 8, !tbaa !14
  %14 = getelementptr inbounds nuw %struct.Comp, ptr %13, i32 0, i32 20
  %15 = load ptr, ptr %14, align 8, !tbaa !53
  %16 = getelementptr inbounds nuw i8, ptr %15, i32 1
  store ptr %16, ptr %14, align 8, !tbaa !53
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  store i8 0, ptr %6, align 1, !tbaa !56
  %17 = load ptr, ptr %3, align 8, !tbaa !14
  %18 = call i8 @comp_cur(ptr noundef %17) #9
  %19 = zext i8 %18 to i32
  %20 = icmp eq i32 %19, 40
  br i1 %20, label %21, label %91

21:                                               ; preds = %2
  %22 = load ptr, ptr %3, align 8, !tbaa !14
  %23 = call i8 @comp_curn(ptr noundef %22) #9
  %24 = zext i8 %23 to i32
  %25 = icmp eq i32 %24, 1
  br i1 %25, label %26, label %91

26:                                               ; preds = %21
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %27 = load ptr, ptr %3, align 8, !tbaa !14
  %28 = call ptr @ref_record(ptr noundef %27) #9
  store ptr %28, ptr %7, align 8, !tbaa !48
  %29 = load ptr, ptr %7, align 8, !tbaa !48
  %30 = icmp ne ptr %29, null
  br i1 %30, label %31, label %48

31:                                               ; preds = %26
  %32 = load ptr, ptr %7, align 8, !tbaa !48
  %33 = getelementptr inbounds nuw %struct.Node, ptr %32, i32 0, i32 17
  %34 = call i32 @field_size(ptr noundef %33) #9
  %35 = load ptr, ptr %4, align 8, !tbaa !61
  store i32 %34, ptr %35, align 4, !tbaa !17
  %36 = load ptr, ptr %3, align 8, !tbaa !14
  %37 = call i8 @comp_cur(ptr noundef %36) #9
  %38 = zext i8 %37 to i32
  %39 = icmp eq i32 %38, 41
  br i1 %39, label %40, label %45

40:                                               ; preds = %31
  %41 = load ptr, ptr %7, align 8, !tbaa !48
  %42 = getelementptr inbounds nuw %struct.Node, ptr %41, i32 0, i32 17
  %43 = call i1 @desc_field(ptr noundef %42) #9
  %44 = xor i1 %43, true
  br label %45

45:                                               ; preds = %40, %31
  %46 = phi i1 [ false, %31 ], [ %44, %40 ]
  %47 = zext i1 %46 to i8
  store i8 %47, ptr %6, align 1, !tbaa !56
  br label %90

48:                                               ; preds = %26
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  %49 = load ptr, ptr %3, align 8, !tbaa !14
  %50 = call i32 @comp_var(ptr noundef %49, i8 noundef 0, i32 noundef 0) #9
  store i32 %50, ptr %8, align 4, !tbaa !17
  %51 = load ptr, ptr %3, align 8, !tbaa !14
  %52 = getelementptr inbounds nuw %struct.Comp, ptr %51, i32 0, i32 3
  %53 = load ptr, ptr %52, align 8, !tbaa !19
  %54 = load i32, ptr %8, align 4, !tbaa !17
  %55 = call ptr @symb_var(ptr noundef %53, i32 noundef %54) #9
  %56 = getelementptr inbounds nuw %struct.Var, ptr %55, i32 0, i32 3
  %57 = load i8, ptr %56, align 1, !tbaa !76
  %58 = zext i8 %57 to i32
  %59 = and i32 %58, 128
  %60 = icmp ne i32 %59, 0
  br i1 %60, label %89, label %61

61:                                               ; preds = %48
  call void @llvm.lifetime.start.p0(i64 -1, ptr %9) #10
  %62 = load ptr, ptr %3, align 8, !tbaa !14
  %63 = load i32, ptr %8, align 4, !tbaa !17
  %64 = call i32 @vakind(ptr noundef %62, i32 noundef %63) #9
  store i32 %64, ptr %9, align 4, !tbaa !17
  %65 = load i32, ptr %9, align 4, !tbaa !17
  %66 = call i8 @va_kind(i32 noundef %65) #9
  %67 = zext i8 %66 to i32
  %68 = icmp eq i32 %67, 3
  br i1 %68, label %69, label %70

69:                                               ; preds = %61
  br label %74

70:                                               ; preds = %61
  %71 = load i32, ptr %9, align 4, !tbaa !17
  %72 = trunc i32 %71 to i8
  %73 = zext i8 %72 to i32
  br label %74

74:                                               ; preds = %70, %69
  %75 = phi i32 [ 2, %69 ], [ %73, %70 ]
  %76 = load ptr, ptr %4, align 8, !tbaa !61
  store i32 %75, ptr %76, align 4, !tbaa !17
  %77 = load ptr, ptr %3, align 8, !tbaa !14
  %78 = call i8 @comp_cur(ptr noundef %77) #9
  %79 = zext i8 %78 to i32
  %80 = icmp eq i32 %79, 41
  br i1 %80, label %81, label %86

81:                                               ; preds = %74
  %82 = load i32, ptr %9, align 4, !tbaa !17
  %83 = call i8 @va_kind(i32 noundef %82) #9
  %84 = zext i8 %83 to i32
  %85 = icmp ne i32 %84, 1
  br label %86

86:                                               ; preds = %81, %74
  %87 = phi i1 [ false, %74 ], [ %85, %81 ]
  %88 = zext i1 %87 to i8
  store i8 %88, ptr %6, align 1, !tbaa !56
  call void @llvm.lifetime.end.p0(i64 -1, ptr %9) #10
  br label %89

89:                                               ; preds = %86, %48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  br label %90

90:                                               ; preds = %89, %45
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  br label %91

91:                                               ; preds = %90, %21, %2
  %92 = load i8, ptr %6, align 1, !tbaa !56, !range !42, !noundef !43
  %93 = trunc i8 %92 to i1
  br i1 %93, label %94, label %99

94:                                               ; preds = %91
  %95 = load ptr, ptr %3, align 8, !tbaa !14
  %96 = getelementptr inbounds nuw %struct.Comp, ptr %95, i32 0, i32 20
  %97 = load ptr, ptr %96, align 8, !tbaa !53
  %98 = getelementptr inbounds nuw i8, ptr %97, i32 1
  store ptr %98, ptr %96, align 8, !tbaa !53
  br label %103

99:                                               ; preds = %91
  %100 = load ptr, ptr %5, align 8, !tbaa !54
  %101 = load ptr, ptr %3, align 8, !tbaa !14
  %102 = getelementptr inbounds nuw %struct.Comp, ptr %101, i32 0, i32 20
  store ptr %100, ptr %102, align 8, !tbaa !53
  br label %103

103:                                              ; preds = %99, %94
  %104 = load i8, ptr %6, align 1, !tbaa !56, !range !42, !noundef !43
  %105 = trunc i8 %104 to i1
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  ret i1 %105
}

; Function Attrs: inlinehint nounwind optsize
define internal i8 @comp_curn(ptr noundef %0) #2 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !14
  %3 = load ptr, ptr %2, align 8, !tbaa !14
  %4 = getelementptr inbounds nuw %struct.Comp, ptr %3, i32 0, i32 20
  %5 = call i8 @comp_next(ptr noundef %4) #9
  ret i8 %5
}

; Function Attrs: inlinehint nounwind optsize
define internal i8 @va_kind(i32 noundef %0) #2 {
  %2 = alloca i32, align 4
  store i32 %0, ptr %2, align 4, !tbaa !17
  %3 = load i32, ptr %2, align 4, !tbaa !17
  %4 = lshr i32 %3, 24
  %5 = trunc i32 %4 to i8
  ret i8 %5
}

; Function Attrs: nounwind optsize
define dso_local ptr @ref_proc(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8, !tbaa !14
  store ptr %1, ptr %5, align 8, !tbaa !61
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %9 = load ptr, ptr %4, align 8, !tbaa !14
  %10 = getelementptr inbounds nuw %struct.Comp, ptr %9, i32 0, i32 20
  %11 = load ptr, ptr %10, align 8, !tbaa !53
  store ptr %11, ptr %6, align 8, !tbaa !54
  %12 = load ptr, ptr %6, align 8, !tbaa !54
  %13 = load i8, ptr %12, align 1, !tbaa !18
  %14 = zext i8 %13 to i32
  %15 = icmp ne i32 %14, 1
  br i1 %15, label %16, label %17

16:                                               ; preds = %2
  store ptr null, ptr %3, align 8
  store i32 1, ptr %7, align 4
  br label %53

17:                                               ; preds = %2
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  %18 = load ptr, ptr %4, align 8, !tbaa !14
  %19 = getelementptr inbounds nuw %struct.Comp, ptr %18, i32 0, i32 3
  %20 = load ptr, ptr %19, align 8, !tbaa !19
  %21 = load ptr, ptr %6, align 8, !tbaa !54
  %22 = call i32 @comp_nameof(ptr noundef %21) #9
  %23 = call ptr @symb_name(ptr noundef %20, i32 noundef %22) #9
  store ptr %23, ptr %8, align 8, !tbaa !63
  %24 = load ptr, ptr %8, align 8, !tbaa !63
  %25 = getelementptr inbounds nuw %struct.Name, ptr %24, i32 0, i32 3
  %26 = load i8, ptr %25, align 1, !tbaa !66
  %27 = zext i8 %26 to i32
  %28 = and i32 %27, 14
  %29 = icmp ne i32 %28, 0
  br i1 %29, label %30, label %35

30:                                               ; preds = %17
  %31 = load ptr, ptr %8, align 8, !tbaa !63
  %32 = getelementptr inbounds nuw %struct.Name, ptr %31, i32 0, i32 1
  %33 = load i32, ptr %32, align 1, !tbaa !87
  %34 = icmp ne i32 %33, 0
  br i1 %34, label %36, label %35

35:                                               ; preds = %30, %17
  store ptr null, ptr %3, align 8
  store i32 1, ptr %7, align 4
  br label %52

36:                                               ; preds = %30
  %37 = load ptr, ptr %6, align 8, !tbaa !54
  %38 = call ptr @comp_skipname(ptr noundef %37) #9
  %39 = load ptr, ptr %4, align 8, !tbaa !14
  %40 = getelementptr inbounds nuw %struct.Comp, ptr %39, i32 0, i32 20
  store ptr %38, ptr %40, align 8, !tbaa !53
  %41 = load ptr, ptr %8, align 8, !tbaa !63
  %42 = getelementptr inbounds nuw %struct.Name, ptr %41, i32 0, i32 1
  %43 = load i32, ptr %42, align 1, !tbaa !87
  %44 = load ptr, ptr %5, align 8, !tbaa !61
  store i32 %43, ptr %44, align 4, !tbaa !17
  %45 = load ptr, ptr %4, align 8, !tbaa !14
  %46 = getelementptr inbounds nuw %struct.Comp, ptr %45, i32 0, i32 6
  %47 = load ptr, ptr %46, align 8, !tbaa !88
  %48 = load ptr, ptr %8, align 8, !tbaa !63
  %49 = getelementptr inbounds nuw %struct.Name, ptr %48, i32 0, i32 1
  %50 = load i32, ptr %49, align 1, !tbaa !87
  %51 = call ptr @blok_proc(ptr noundef %47, i32 noundef %50) #9
  store ptr %51, ptr %3, align 8
  store i32 1, ptr %7, align 4
  br label %52

52:                                               ; preds = %36, %35
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  br label %53

53:                                               ; preds = %52, %16
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  %54 = load ptr, ptr %3, align 8
  ret ptr %54
}

; Function Attrs: inlinehint nounwind optsize
define internal ptr @symb_name(ptr noundef %0, i32 noundef %1) #2 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !47
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !47
  %6 = getelementptr inbounds nuw %struct.Symb, ptr %5, i32 0, i32 2
  %7 = getelementptr inbounds nuw %struct.Table, ptr %6, i32 0, i32 9
  %8 = getelementptr inbounds [6 x i32], ptr %7, i64 0, i64 0
  %9 = load i32, ptr %8, align 4, !tbaa !17
  %10 = call ptr @at(i32 noundef %9) #9
  %11 = load i32, ptr %4, align 4, !tbaa !17
  %12 = zext i32 %11 to i64
  %13 = getelementptr inbounds nuw %struct.Name, ptr %10, i64 %12
  ret ptr %13
}

; Function Attrs: optsize
declare i32 @comp_nameof(ptr noundef) #3

; Function Attrs: inlinehint nounwind optsize
define internal ptr @comp_skipname(ptr noundef %0) #2 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !54
  %3 = load ptr, ptr %2, align 8, !tbaa !54
  %4 = getelementptr inbounds i8, ptr %3, i64 2
  %5 = load ptr, ptr %2, align 8, !tbaa !54
  %6 = getelementptr inbounds i8, ptr %5, i64 1
  %7 = load i8, ptr %6, align 1, !tbaa !18
  %8 = zext i8 %7 to i32
  %9 = sext i32 %8 to i64
  %10 = getelementptr inbounds i8, ptr %4, i64 %9
  %11 = getelementptr inbounds i8, ptr %10, i64 4
  ret ptr %11
}

; Function Attrs: inlinehint nounwind optsize
define internal ptr @blok_proc(ptr noundef %0, i32 noundef %1) #2 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !63
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load i32, ptr %4, align 4, !tbaa !17
  %6 = icmp ne i32 %5, 0
  br i1 %6, label %7, label %19

7:                                                ; preds = %2
  %8 = load i32, ptr %4, align 4, !tbaa !17
  %9 = load ptr, ptr %3, align 8, !tbaa !63
  %10 = getelementptr inbounds nuw %struct.Blok, ptr %9, i32 0, i32 2
  %11 = getelementptr inbounds nuw %struct.BTab, ptr %10, i32 0, i32 1
  %12 = load i32, ptr %11, align 8, !tbaa !89
  %13 = icmp ult i32 %8, %12
  br i1 %13, label %14, label %19

14:                                               ; preds = %7
  %15 = load ptr, ptr %3, align 8, !tbaa !63
  %16 = getelementptr inbounds nuw %struct.Blok, ptr %15, i32 0, i32 2
  %17 = load i32, ptr %4, align 4, !tbaa !17
  %18 = call ptr @btab_at(ptr noundef %16, i32 noundef %17) #9
  br label %20

19:                                               ; preds = %7, %2
  br label %20

20:                                               ; preds = %19, %14
  %21 = phi ptr [ %18, %14 ], [ @blok_noproc, %19 ]
  ret ptr %21
}

; Function Attrs: nounwind optsize
define dso_local void @ref_dropargs(ptr noundef %0, i1 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i8, align 1
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !14
  %8 = zext i1 %1 to i8
  store i8 %8, ptr %4, align 1, !tbaa !56
  br label %9

9:                                                ; preds = %109, %2
  %10 = load i8, ptr %4, align 1, !tbaa !56, !range !42, !noundef !43
  %11 = trunc i8 %10 to i1
  br i1 %11, label %12, label %19

12:                                               ; preds = %9
  %13 = load ptr, ptr %3, align 8, !tbaa !14
  %14 = getelementptr inbounds nuw %struct.Comp, ptr %13, i32 0, i32 20
  %15 = load ptr, ptr %14, align 8, !tbaa !53
  %16 = load i8, ptr %15, align 1, !tbaa !18
  %17 = zext i8 %16 to i32
  %18 = icmp eq i32 %17, 41
  br i1 %18, label %22, label %23

19:                                               ; preds = %9
  %20 = load ptr, ptr %3, align 8, !tbaa !14
  %21 = call i1 @comp_end(ptr noundef %20) #9
  br i1 %21, label %22, label %23

22:                                               ; preds = %19, %12
  br label %110

23:                                               ; preds = %19, %12
  %24 = load ptr, ptr %3, align 8, !tbaa !14
  %25 = getelementptr inbounds nuw %struct.Comp, ptr %24, i32 0, i32 20
  %26 = load ptr, ptr %25, align 8, !tbaa !53
  %27 = load i8, ptr %26, align 1, !tbaa !18
  %28 = zext i8 %27 to i32
  %29 = icmp eq i32 %28, 249
  br i1 %29, label %30, label %35

30:                                               ; preds = %23
  %31 = load ptr, ptr %3, align 8, !tbaa !14
  %32 = getelementptr inbounds nuw %struct.Comp, ptr %31, i32 0, i32 20
  %33 = load ptr, ptr %32, align 8, !tbaa !53
  %34 = getelementptr inbounds nuw i8, ptr %33, i32 1
  store ptr %34, ptr %32, align 8, !tbaa !53
  br label %35

35:                                               ; preds = %30, %23
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %36 = load ptr, ptr %3, align 8, !tbaa !14
  %37 = getelementptr inbounds nuw %struct.Comp, ptr %36, i32 0, i32 20
  %38 = load ptr, ptr %37, align 8, !tbaa !53
  store ptr %38, ptr %5, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %39 = load ptr, ptr %5, align 8, !tbaa !54
  %40 = load i8, ptr %39, align 1, !tbaa !18
  %41 = zext i8 %40 to i32
  %42 = icmp eq i32 %41, 1
  br i1 %42, label %43, label %46

43:                                               ; preds = %35
  %44 = load ptr, ptr %5, align 8, !tbaa !54
  %45 = call ptr @comp_skipname(ptr noundef %44) #9
  br label %48

46:                                               ; preds = %35
  %47 = load ptr, ptr %5, align 8, !tbaa !54
  br label %48

48:                                               ; preds = %46, %43
  %49 = phi ptr [ %45, %43 ], [ %47, %46 ]
  store ptr %49, ptr %6, align 8, !tbaa !54
  %50 = load ptr, ptr %5, align 8, !tbaa !54
  %51 = load i8, ptr %50, align 1, !tbaa !18
  %52 = zext i8 %51 to i32
  %53 = icmp eq i32 %52, 1
  br i1 %53, label %54, label %71

54:                                               ; preds = %48
  %55 = load ptr, ptr %6, align 8, !tbaa !54
  %56 = getelementptr inbounds i8, ptr %55, i64 0
  %57 = load i8, ptr %56, align 1, !tbaa !18
  %58 = zext i8 %57 to i32
  %59 = icmp eq i32 %58, 40
  br i1 %59, label %60, label %71

60:                                               ; preds = %54
  %61 = load ptr, ptr %6, align 8, !tbaa !54
  %62 = getelementptr inbounds i8, ptr %61, i64 1
  %63 = load i8, ptr %62, align 1, !tbaa !18
  %64 = zext i8 %63 to i32
  %65 = icmp eq i32 %64, 41
  br i1 %65, label %66, label %71

66:                                               ; preds = %60
  %67 = load ptr, ptr %6, align 8, !tbaa !54
  %68 = getelementptr inbounds i8, ptr %67, i64 2
  %69 = load ptr, ptr %3, align 8, !tbaa !14
  %70 = getelementptr inbounds nuw %struct.Comp, ptr %69, i32 0, i32 20
  store ptr %68, ptr %70, align 8, !tbaa !53
  br label %94

71:                                               ; preds = %60, %54, %48
  %72 = load ptr, ptr %5, align 8, !tbaa !54
  %73 = load i8, ptr %72, align 1, !tbaa !18
  %74 = zext i8 %73 to i32
  %75 = icmp eq i32 %74, 1
  br i1 %75, label %76, label %90

76:                                               ; preds = %71
  %77 = load ptr, ptr %6, align 8, !tbaa !54
  %78 = load i8, ptr %77, align 1, !tbaa !18
  %79 = call i1 @aend(i8 noundef %78) #9
  br i1 %79, label %80, label %90

80:                                               ; preds = %76
  %81 = load ptr, ptr %3, align 8, !tbaa !14
  %82 = load ptr, ptr %5, align 8, !tbaa !54
  %83 = call i32 @comp_nameof(ptr noundef %82) #9
  %84 = call i32 @nrec(ptr noundef %81, i32 noundef %83, i1 noundef false) #9
  %85 = icmp ne i32 %84, 0
  br i1 %85, label %86, label %90

86:                                               ; preds = %80
  %87 = load ptr, ptr %6, align 8, !tbaa !54
  %88 = load ptr, ptr %3, align 8, !tbaa !14
  %89 = getelementptr inbounds nuw %struct.Comp, ptr %88, i32 0, i32 20
  store ptr %87, ptr %89, align 8, !tbaa !53
  br label %93

90:                                               ; preds = %80, %76, %71
  %91 = load ptr, ptr %3, align 8, !tbaa !14
  %92 = call ptr @expr_arg(ptr noundef %91) #9
  br label %93

93:                                               ; preds = %90, %86
  br label %94

94:                                               ; preds = %93, %66
  %95 = load ptr, ptr %3, align 8, !tbaa !14
  %96 = getelementptr inbounds nuw %struct.Comp, ptr %95, i32 0, i32 20
  %97 = load ptr, ptr %96, align 8, !tbaa !53
  %98 = load i8, ptr %97, align 1, !tbaa !18
  %99 = zext i8 %98 to i32
  %100 = icmp ne i32 %99, 44
  br i1 %100, label %101, label %102

101:                                              ; preds = %94
  store i32 2, ptr %7, align 4
  br label %107

102:                                              ; preds = %94
  %103 = load ptr, ptr %3, align 8, !tbaa !14
  %104 = getelementptr inbounds nuw %struct.Comp, ptr %103, i32 0, i32 20
  %105 = load ptr, ptr %104, align 8, !tbaa !53
  %106 = getelementptr inbounds nuw i8, ptr %105, i32 1
  store ptr %106, ptr %104, align 8, !tbaa !53
  store i32 0, ptr %7, align 4
  br label %107

107:                                              ; preds = %102, %101
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  %108 = load i32, ptr %7, align 4
  switch i32 %108, label %111 [
    i32 0, label %109
    i32 2, label %110
  ]

109:                                              ; preds = %107
  br label %9

110:                                              ; preds = %107, %22
  ret void

111:                                              ; preds = %107
  unreachable
}

; Function Attrs: optsize
declare i1 @comp_end(ptr noundef) #3

; Function Attrs: nounwind optsize
define internal i1 @aend(i8 noundef %0) #0 {
  %2 = alloca i8, align 1
  store i8 %0, ptr %2, align 1, !tbaa !18
  %3 = load i8, ptr %2, align 1, !tbaa !18
  %4 = icmp ne i8 %3, 0
  br i1 %4, label %5, label %21

5:                                                ; preds = %1
  %6 = load i8, ptr %2, align 1, !tbaa !18
  %7 = zext i8 %6 to i32
  %8 = icmp eq i32 %7, 44
  br i1 %8, label %21, label %9

9:                                                ; preds = %5
  %10 = load i8, ptr %2, align 1, !tbaa !18
  %11 = zext i8 %10 to i32
  %12 = icmp eq i32 %11, 41
  br i1 %12, label %21, label %13

13:                                               ; preds = %9
  %14 = load i8, ptr %2, align 1, !tbaa !18
  %15 = zext i8 %14 to i32
  %16 = icmp eq i32 %15, 58
  br i1 %16, label %21, label %17

17:                                               ; preds = %13
  %18 = load i8, ptr %2, align 1, !tbaa !18
  %19 = zext i8 %18 to i32
  %20 = icmp eq i32 %19, 143
  br label %21

21:                                               ; preds = %17, %13, %9, %5, %1
  %22 = phi i1 [ true, %13 ], [ true, %9 ], [ true, %5 ], [ true, %1 ], [ %20, %17 ]
  ret i1 %22
}

; Function Attrs: nounwind optsize
define internal i32 @nrec(ptr noundef %0, i32 noundef %1, i1 noundef %2) #0 {
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i8, align 1
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  store ptr %0, ptr %5, align 8, !tbaa !14
  store i32 %1, ptr %6, align 4, !tbaa !17
  %11 = zext i1 %2 to i8
  store i8 %11, ptr %7, align 1, !tbaa !56
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  %12 = load ptr, ptr %5, align 8, !tbaa !14
  %13 = getelementptr inbounds nuw %struct.Comp, ptr %12, i32 0, i32 3
  %14 = load ptr, ptr %13, align 8, !tbaa !19
  %15 = load i32, ptr %6, align 4, !tbaa !17
  %16 = call ptr @symb_name(ptr noundef %14, i32 noundef %15) #9
  %17 = getelementptr inbounds nuw %struct.Name, ptr %16, i32 0, i32 3
  %18 = load i8, ptr %17, align 1, !tbaa !66
  %19 = zext i8 %18 to i32
  %20 = and i32 %19, 16
  %21 = icmp ne i32 %20, 0
  br i1 %21, label %23, label %22

22:                                               ; preds = %3
  store i32 0, ptr %4, align 4
  store i32 1, ptr %9, align 4
  br label %59

23:                                               ; preds = %3
  %24 = load ptr, ptr %5, align 8, !tbaa !14
  %25 = load i32, ptr %6, align 4, !tbaa !17
  %26 = call i1 @comp_param(ptr noundef %24, i32 noundef %25, i8 noundef -128, ptr noundef %8) #9
  br i1 %26, label %27, label %43

27:                                               ; preds = %23
  call void @llvm.lifetime.start.p0(i64 -1, ptr %10) #10
  %28 = load ptr, ptr %5, align 8, !tbaa !14
  %29 = getelementptr inbounds nuw %struct.Comp, ptr %28, i32 0, i32 3
  %30 = load ptr, ptr %29, align 8, !tbaa !19
  %31 = load i32, ptr %8, align 4, !tbaa !17
  %32 = call ptr @symb_var(ptr noundef %30, i32 noundef %31) #9
  %33 = getelementptr inbounds nuw %struct.Var, ptr %32, i32 0, i32 1
  %34 = load i32, ptr %33, align 1, !tbaa !78
  store i32 %34, ptr %10, align 4, !tbaa !17
  %35 = load i32, ptr %10, align 4, !tbaa !17
  %36 = icmp uge i32 %35, 64
  br i1 %36, label %37, label %40

37:                                               ; preds = %27
  %38 = load i32, ptr %10, align 4, !tbaa !17
  %39 = sub i32 %38, 64
  br label %41

40:                                               ; preds = %27
  br label %41

41:                                               ; preds = %40, %37
  %42 = phi i32 [ %39, %37 ], [ 0, %40 ]
  store i32 %42, ptr %4, align 4
  store i32 1, ptr %9, align 4
  call void @llvm.lifetime.end.p0(i64 -1, ptr %10) #10
  br label %59

43:                                               ; preds = %23
  %44 = load i8, ptr %7, align 1, !tbaa !56, !range !42, !noundef !43
  %45 = trunc i8 %44 to i1
  br i1 %45, label %51, label %46

46:                                               ; preds = %43
  %47 = load ptr, ptr %5, align 8, !tbaa !14
  %48 = load i32, ptr %6, align 4, !tbaa !17
  %49 = call i1 @comp_param(ptr noundef %47, i32 noundef %48, i8 noundef 0, ptr noundef %8) #9
  br i1 %49, label %50, label %51

50:                                               ; preds = %46
  store i32 0, ptr %4, align 4
  store i32 1, ptr %9, align 4
  br label %59

51:                                               ; preds = %46, %43
  %52 = load ptr, ptr %5, align 8, !tbaa !14
  %53 = getelementptr inbounds nuw %struct.Comp, ptr %52, i32 0, i32 4
  %54 = load ptr, ptr %53, align 8, !tbaa !46
  %55 = load i32, ptr %6, align 4, !tbaa !17
  %56 = load i8, ptr %7, align 1, !tbaa !56, !range !42, !noundef !43
  %57 = trunc i8 %56 to i1
  %58 = call i32 @scop_rec(ptr noundef %54, i32 noundef %55, i1 noundef %57) #9
  store i32 %58, ptr %4, align 4
  store i32 1, ptr %9, align 4
  br label %59

59:                                               ; preds = %51, %50, %41, %22
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  %60 = load i32, ptr %4, align 4
  ret i32 %60
}

; Function Attrs: optsize
declare ptr @expr_arg(ptr noundef) #3

; Function Attrs: nounwind optsize
define dso_local ptr @ref_cell(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !14
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !14
  %6 = load ptr, ptr %3, align 8, !tbaa !14
  %7 = getelementptr inbounds nuw %struct.Comp, ptr %6, i32 0, i32 3
  %8 = load ptr, ptr %7, align 8, !tbaa !19
  %9 = load i32, ptr %4, align 4, !tbaa !17
  %10 = call i1 @symb_is_ref(ptr noundef %8, i32 noundef %9) #9
  %11 = zext i1 %10 to i64
  %12 = select i1 %10, i32 250, i32 193
  %13 = trunc i32 %12 to i8
  %14 = load i32, ptr %4, align 4, !tbaa !17
  %15 = call ptr @place(ptr noundef %5, i8 noundef %13, i32 noundef %14) #9
  ret ptr %15
}

; Function Attrs: inlinehint nounwind optsize
define internal i1 @symb_is_ref(ptr noundef %0, i32 noundef %1) #2 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !47
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !47
  %6 = load i32, ptr %4, align 4, !tbaa !17
  %7 = call ptr @symb_loc(ptr noundef %5, i32 noundef %6) #9
  %8 = getelementptr inbounds nuw %struct.Loc, ptr %7, i32 0, i32 0
  %9 = load i32, ptr %8, align 4
  %10 = zext i32 %9 to i64
  %11 = call i1 @loc_is_ref(i64 %10) #9
  ret i1 %11
}

; Function Attrs: nounwind optsize
define dso_local i32 @ref_wholearray(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i8, align 1
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  store ptr %0, ptr %4, align 8, !tbaa !14
  store ptr %1, ptr %5, align 8, !tbaa !63
  %10 = load ptr, ptr %4, align 8, !tbaa !14
  %11 = call i8 @comp_cur(ptr noundef %10) #9
  %12 = zext i8 %11 to i32
  %13 = icmp ne i32 %12, 1
  br i1 %13, label %14, label %16

14:                                               ; preds = %2
  %15 = load ptr, ptr %4, align 8, !tbaa !14
  call void @synerr(ptr noundef %15) #11
  unreachable

16:                                               ; preds = %2
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %17 = load ptr, ptr %4, align 8, !tbaa !14
  %18 = getelementptr inbounds nuw %struct.Comp, ptr %17, i32 0, i32 20
  %19 = load ptr, ptr %18, align 8, !tbaa !53
  %20 = call ptr @comp_skipname(ptr noundef %19) #9
  store ptr %20, ptr %6, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %21 = load ptr, ptr %6, align 8, !tbaa !54
  %22 = getelementptr inbounds i8, ptr %21, i64 0
  %23 = load i8, ptr %22, align 1, !tbaa !18
  %24 = zext i8 %23 to i32
  %25 = icmp eq i32 %24, 255
  br i1 %25, label %26, label %32

26:                                               ; preds = %16
  %27 = load ptr, ptr %6, align 8, !tbaa !54
  %28 = getelementptr inbounds i8, ptr %27, i64 1
  %29 = load i8, ptr %28, align 1, !tbaa !18
  %30 = zext i8 %29 to i32
  %31 = icmp eq i32 %30, 127
  br label %32

32:                                               ; preds = %26, %16
  %33 = phi i1 [ false, %16 ], [ %31, %26 ]
  %34 = zext i1 %33 to i8
  store i8 %34, ptr %7, align 1, !tbaa !56
  %35 = load ptr, ptr %6, align 8, !tbaa !54
  %36 = load i8, ptr %35, align 1, !tbaa !18
  %37 = zext i8 %36 to i32
  %38 = icmp ne i32 %37, 40
  br i1 %38, label %39, label %47

39:                                               ; preds = %32
  %40 = load i8, ptr %7, align 1, !tbaa !56, !range !42, !noundef !43
  %41 = trunc i8 %40 to i1
  br i1 %41, label %42, label %45

42:                                               ; preds = %39
  %43 = load ptr, ptr %5, align 8, !tbaa !63
  %44 = icmp ne ptr %43, null
  br i1 %44, label %47, label %45

45:                                               ; preds = %42, %39
  %46 = load ptr, ptr %4, align 8, !tbaa !14
  call void @synerr(ptr noundef %46) #11
  unreachable

47:                                               ; preds = %42, %32
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  %48 = load ptr, ptr %4, align 8, !tbaa !14
  %49 = load ptr, ptr %4, align 8, !tbaa !14
  %50 = call i32 @comp_var(ptr noundef %49, i8 noundef 2, i32 noundef 0) #9
  %51 = call i32 @ref_arrayof(ptr noundef %48, i32 noundef %50) #9
  store i32 %51, ptr %8, align 4, !tbaa !17
  %52 = load ptr, ptr %4, align 8, !tbaa !14
  %53 = getelementptr inbounds nuw %struct.Comp, ptr %52, i32 0, i32 3
  %54 = load ptr, ptr %53, align 8, !tbaa !19
  %55 = load i32, ptr %8, align 4, !tbaa !17
  %56 = call ptr @symb_var(ptr noundef %54, i32 noundef %55) #9
  %57 = getelementptr inbounds nuw %struct.Var, ptr %56, i32 0, i32 3
  %58 = load i8, ptr %57, align 1, !tbaa !76
  %59 = zext i8 %58 to i32
  %60 = and i32 %59, 128
  %61 = icmp ne i32 %60, 0
  br i1 %61, label %64, label %62

62:                                               ; preds = %47
  %63 = load ptr, ptr %4, align 8, !tbaa !14
  call void @synerr(ptr noundef %63) #11
  unreachable

64:                                               ; preds = %47
  %65 = load ptr, ptr %5, align 8, !tbaa !63
  %66 = icmp ne ptr %65, null
  br i1 %66, label %67, label %74

67:                                               ; preds = %64
  %68 = load i8, ptr %7, align 1, !tbaa !56, !range !42, !noundef !43
  %69 = trunc i8 %68 to i1
  %70 = zext i1 %69 to i64
  %71 = select i1 %69, i32 2, i32 1
  %72 = trunc i32 %71 to i8
  %73 = load ptr, ptr %5, align 8, !tbaa !63
  store i8 %72, ptr %73, align 1, !tbaa !18
  br label %74

74:                                               ; preds = %67, %64
  %75 = load i8, ptr %7, align 1, !tbaa !56, !range !42, !noundef !43
  %76 = trunc i8 %75 to i1
  br i1 %76, label %77, label %83

77:                                               ; preds = %74
  %78 = load ptr, ptr %4, align 8, !tbaa !14
  %79 = getelementptr inbounds nuw %struct.Comp, ptr %78, i32 0, i32 20
  %80 = load ptr, ptr %79, align 8, !tbaa !53
  %81 = getelementptr inbounds i8, ptr %80, i64 2
  store ptr %81, ptr %79, align 8, !tbaa !53
  %82 = load i32, ptr %8, align 4, !tbaa !17
  store i32 %82, ptr %3, align 4
  store i32 1, ptr %9, align 4
  br label %87

83:                                               ; preds = %74
  %84 = load ptr, ptr %4, align 8, !tbaa !14
  call void @comp_open(ptr noundef %84) #9
  %85 = load ptr, ptr %4, align 8, !tbaa !14
  call void @comp_close(ptr noundef %85) #9
  %86 = load i32, ptr %8, align 4, !tbaa !17
  store i32 %86, ptr %3, align 4
  store i32 1, ptr %9, align 4
  br label %87

87:                                               ; preds = %83, %77
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  %88 = load i32, ptr %3, align 4
  ret i32 %88
}

; Function Attrs: inlinehint nounwind optsize
define internal void @comp_open(ptr noundef %0) #2 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !14
  %3 = load ptr, ptr %2, align 8, !tbaa !14
  call void @comp_need(ptr noundef %3, i8 noundef 40) #9
  ret void
}

; Function Attrs: inlinehint nounwind optsize
define internal void @comp_close(ptr noundef %0) #2 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !14
  %3 = load ptr, ptr %2, align 8, !tbaa !14
  call void @comp_need(ptr noundef %3, i8 noundef 41) #9
  ret void
}

; Function Attrs: nounwind optsize
define dso_local i32 @ref_arrayvalue(ptr noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8, !tbaa !14
  store ptr %1, ptr %5, align 8, !tbaa !96
  store ptr %2, ptr %6, align 8, !tbaa !63
  %7 = load ptr, ptr %4, align 8, !tbaa !14
  %8 = call i8 @comp_cur(ptr noundef %7) #9
  %9 = zext i8 %8 to i32
  %10 = icmp eq i32 %9, 1
  br i1 %10, label %11, label %14

11:                                               ; preds = %3
  %12 = load ptr, ptr %4, align 8, !tbaa !14
  %13 = call ptr @ref_result(ptr noundef %12) #9
  br label %15

14:                                               ; preds = %3
  br label %15

15:                                               ; preds = %14, %11
  %16 = phi ptr [ %13, %11 ], [ null, %14 ]
  %17 = load ptr, ptr %5, align 8, !tbaa !96
  store ptr %16, ptr %17, align 8, !tbaa !48
  %18 = load ptr, ptr %5, align 8, !tbaa !96
  %19 = load ptr, ptr %18, align 8, !tbaa !48
  %20 = icmp ne ptr %19, null
  br i1 %20, label %21, label %26

21:                                               ; preds = %15
  %22 = load ptr, ptr %6, align 8, !tbaa !63
  %23 = icmp ne ptr %22, null
  br i1 %23, label %24, label %26

24:                                               ; preds = %21
  %25 = load ptr, ptr %6, align 8, !tbaa !63
  store i8 1, ptr %25, align 1, !tbaa !18
  br label %26

26:                                               ; preds = %24, %21, %15
  %27 = load ptr, ptr %5, align 8, !tbaa !96
  %28 = load ptr, ptr %27, align 8, !tbaa !48
  %29 = icmp ne ptr %28, null
  br i1 %29, label %30, label %37

30:                                               ; preds = %26
  %31 = load ptr, ptr %5, align 8, !tbaa !96
  %32 = load ptr, ptr %31, align 8, !tbaa !48
  %33 = getelementptr inbounds nuw %struct.Node, ptr %32, i32 0, i32 10
  %34 = load ptr, ptr %33, align 8, !tbaa !72
  %35 = getelementptr inbounds nuw %struct.Node, ptr %34, i32 0, i32 16
  %36 = load i32, ptr %35, align 8, !tbaa !80
  br label %41

37:                                               ; preds = %26
  %38 = load ptr, ptr %4, align 8, !tbaa !14
  %39 = load ptr, ptr %6, align 8, !tbaa !63
  %40 = call i32 @ref_wholearray(ptr noundef %38, ptr noundef %39) #9
  br label %41

41:                                               ; preds = %37, %30
  %42 = phi i32 [ %36, %30 ], [ %40, %37 ]
  ret i32 %42
}

; Function Attrs: nounwind optsize
define dso_local ptr @ref_result(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca i8, align 1
  store ptr %0, ptr %3, align 8, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %4) #10
  %9 = load ptr, ptr %3, align 8, !tbaa !14
  %10 = getelementptr inbounds nuw %struct.Comp, ptr %9, i32 0, i32 20
  %11 = load ptr, ptr %10, align 8, !tbaa !53
  %12 = call i32 @comp_nameof(ptr noundef %11) #9
  store i32 %12, ptr %4, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %13 = load ptr, ptr %3, align 8, !tbaa !14
  %14 = getelementptr inbounds nuw %struct.Comp, ptr %13, i32 0, i32 3
  %15 = load ptr, ptr %14, align 8, !tbaa !19
  %16 = load i32, ptr %4, align 4, !tbaa !17
  %17 = call ptr @symb_name(ptr noundef %15, i32 noundef %16) #9
  store ptr %17, ptr %5, align 8, !tbaa !63
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %18 = load ptr, ptr %3, align 8, !tbaa !14
  %19 = getelementptr inbounds nuw %struct.Comp, ptr %18, i32 0, i32 4
  %20 = load ptr, ptr %19, align 8, !tbaa !46
  %21 = load i32, ptr %4, align 4, !tbaa !17
  %22 = load i32, ptr %4, align 4, !tbaa !17
  %23 = call ptr @scop_get(ptr noundef %20, i32 noundef %21, i32 noundef %22) #9
  store ptr %23, ptr %6, align 8, !tbaa !68
  %24 = load ptr, ptr %5, align 8, !tbaa !63
  %25 = getelementptr inbounds nuw %struct.Name, ptr %24, i32 0, i32 3
  %26 = load i8, ptr %25, align 1, !tbaa !66
  %27 = zext i8 %26 to i32
  %28 = and i32 %27, 8
  %29 = icmp ne i32 %28, 0
  br i1 %29, label %30, label %33

30:                                               ; preds = %1
  %31 = load ptr, ptr %6, align 8, !tbaa !68
  %32 = icmp ne ptr %31, null
  br i1 %32, label %34, label %33

33:                                               ; preds = %30, %1
  store ptr null, ptr %2, align 8
  store i32 1, ptr %7, align 4
  br label %109

34:                                               ; preds = %30
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  %35 = load ptr, ptr %3, align 8, !tbaa !14
  %36 = call i1 @arrayresult(ptr noundef %35) #9
  %37 = zext i1 %36 to i8
  store i8 %37, ptr %8, align 1, !tbaa !56
  %38 = load i8, ptr %8, align 1, !tbaa !56, !range !42, !noundef !43
  %39 = trunc i8 %38 to i1
  br i1 %39, label %47, label %40

40:                                               ; preds = %34
  %41 = load ptr, ptr %6, align 8, !tbaa !68
  %42 = getelementptr inbounds nuw %struct.Binding, ptr %41, i32 0, i32 5
  %43 = getelementptr inbounds [2 x i32], ptr %42, i64 0, i64 0
  %44 = load i32, ptr %43, align 4, !tbaa !17
  %45 = icmp ne i32 %44, 0
  br i1 %45, label %47, label %46

46:                                               ; preds = %40
  store ptr null, ptr %2, align 8
  store i32 1, ptr %7, align 4
  br label %108

47:                                               ; preds = %40, %34
  %48 = load ptr, ptr %5, align 8, !tbaa !63
  %49 = getelementptr inbounds nuw %struct.Name, ptr %48, i32 0, i32 1
  %50 = load i32, ptr %49, align 1, !tbaa !87
  %51 = icmp ne i32 %50, 0
  br i1 %51, label %52, label %60

52:                                               ; preds = %47
  %53 = load ptr, ptr %5, align 8, !tbaa !63
  %54 = getelementptr inbounds nuw %struct.Name, ptr %53, i32 0, i32 1
  %55 = load i32, ptr %54, align 1, !tbaa !87
  %56 = load ptr, ptr %3, align 8, !tbaa !14
  %57 = getelementptr inbounds nuw %struct.Comp, ptr %56, i32 0, i32 51
  %58 = load i32, ptr %57, align 8, !tbaa !98
  %59 = icmp eq i32 %55, %58
  br i1 %59, label %67, label %79

60:                                               ; preds = %47
  %61 = load ptr, ptr %3, align 8, !tbaa !14
  %62 = getelementptr inbounds nuw %struct.Comp, ptr %61, i32 0, i32 4
  %63 = load ptr, ptr %62, align 8, !tbaa !46
  %64 = call i32 @scop_own(ptr noundef %63) #9
  %65 = load i32, ptr %4, align 4, !tbaa !17
  %66 = icmp eq i32 %64, %65
  br i1 %66, label %67, label %79

67:                                               ; preds = %60, %52
  %68 = load ptr, ptr %3, align 8, !tbaa !14
  %69 = getelementptr inbounds nuw %struct.Comp, ptr %68, i32 0, i32 20
  %70 = load ptr, ptr %69, align 8, !tbaa !53
  %71 = call ptr @comp_skipname(ptr noundef %70) #9
  %72 = load i8, ptr %71, align 1, !tbaa !18
  %73 = zext i8 %72 to i32
  %74 = icmp ne i32 %73, 40
  br i1 %74, label %78, label %75

75:                                               ; preds = %67
  %76 = load i8, ptr %8, align 1, !tbaa !56, !range !42, !noundef !43
  %77 = trunc i8 %76 to i1
  br i1 %77, label %78, label %79

78:                                               ; preds = %75, %67
  store ptr null, ptr %2, align 8
  store i32 1, ptr %7, align 4
  br label %108

79:                                               ; preds = %75, %60, %52
  %80 = load ptr, ptr %5, align 8, !tbaa !63
  %81 = getelementptr inbounds nuw %struct.Name, ptr %80, i32 0, i32 1
  %82 = load i32, ptr %81, align 1, !tbaa !87
  %83 = icmp ne i32 %82, 0
  br i1 %83, label %84, label %94

84:                                               ; preds = %79
  %85 = load ptr, ptr %3, align 8, !tbaa !14
  %86 = load ptr, ptr %3, align 8, !tbaa !14
  %87 = getelementptr inbounds nuw %struct.Comp, ptr %86, i32 0, i32 6
  %88 = load ptr, ptr %87, align 8, !tbaa !88
  %89 = load ptr, ptr %5, align 8, !tbaa !63
  %90 = getelementptr inbounds nuw %struct.Name, ptr %89, i32 0, i32 1
  %91 = load i32, ptr %90, align 1, !tbaa !87
  %92 = call ptr @blok_proc(ptr noundef %88, i32 noundef %91) #9
  %93 = call ptr @resultcall(ptr noundef %85, ptr noundef %92) #9
  store ptr %93, ptr %2, align 8
  store i32 1, ptr %7, align 4
  br label %108

94:                                               ; preds = %79
  %95 = load ptr, ptr %3, align 8, !tbaa !14
  %96 = getelementptr inbounds nuw %struct.Comp, ptr %95, i32 0, i32 55
  %97 = load i8, ptr %96, align 8, !tbaa !99, !range !42, !noundef !43
  %98 = trunc i8 %97 to i1
  br i1 %98, label %99, label %105

99:                                               ; preds = %94
  %100 = load ptr, ptr %3, align 8, !tbaa !14
  %101 = load ptr, ptr %6, align 8, !tbaa !68
  %102 = load i8, ptr %8, align 1, !tbaa !56, !range !42, !noundef !43
  %103 = trunc i8 %102 to i1
  %104 = call ptr @resunlinked(ptr noundef %100, ptr noundef %101, i1 noundef %103) #9
  br label %106

105:                                              ; preds = %94
  br label %106

106:                                              ; preds = %105, %99
  %107 = phi ptr [ %104, %99 ], [ null, %105 ]
  store ptr %107, ptr %2, align 8
  store i32 1, ptr %7, align 4
  br label %108

108:                                              ; preds = %106, %84, %78, %46
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  br label %109

109:                                              ; preds = %108, %33
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %4) #10
  %110 = load ptr, ptr %2, align 8
  ret ptr %110
}

; Function Attrs: nounwind optsize
define dso_local ptr @ref_recplace(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca %struct.RecRef, align 4
  store ptr %0, ptr %3, align 8, !tbaa !14
  store i32 %1, ptr %4, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %7 = load ptr, ptr %3, align 8, !tbaa !14
  %8 = load i32, ptr %4, align 4, !tbaa !17
  %9 = call ptr @place(ptr noundef %7, i8 noundef -102, i32 noundef %8) #9
  store ptr %9, ptr %5, align 8, !tbaa !48
  %10 = load ptr, ptr %5, align 8, !tbaa !48
  %11 = getelementptr inbounds nuw %struct.Node, ptr %10, i32 0, i32 17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %12 = load ptr, ptr %3, align 8, !tbaa !14
  %13 = load ptr, ptr %3, align 8, !tbaa !14
  %14 = getelementptr inbounds nuw %struct.Comp, ptr %13, i32 0, i32 3
  %15 = load ptr, ptr %14, align 8, !tbaa !19
  %16 = load i32, ptr %4, align 4, !tbaa !17
  %17 = call ptr @symb_var(ptr noundef %15, i32 noundef %16) #9
  %18 = getelementptr inbounds nuw %struct.Var, ptr %17, i32 0, i32 1
  %19 = load i32, ptr %18, align 1, !tbaa !78
  %20 = sub i32 %19, 64
  call void @whole(ptr dead_on_unwind writable sret(%struct.RecRef) align 4 %6, ptr noundef %12, i32 noundef %20, i32 noundef 0) #9
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %11, ptr align 4 %6, i64 20, i1 false), !tbaa.struct !55
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  %21 = load ptr, ptr %5, align 8, !tbaa !48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  ret ptr %21
}

; Function Attrs: nounwind optsize
define internal void @whole(ptr dead_on_unwind noalias writable sret(%struct.RecRef) align 4 %0, ptr noundef %1, i32 noundef %2, i32 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  store ptr %1, ptr %5, align 8, !tbaa !14
  store i32 %2, ptr %6, align 4, !tbaa !17
  store i32 %3, ptr %7, align 4, !tbaa !17
  %8 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 0
  %9 = load i32, ptr %6, align 4, !tbaa !17
  %10 = add i32 64, %9
  store i32 %10, ptr %8, align 4, !tbaa !75
  %11 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 1
  %12 = load i32, ptr %7, align 4, !tbaa !17
  store i32 %12, ptr %11, align 4, !tbaa !100
  %13 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 2
  %14 = load ptr, ptr %5, align 8, !tbaa !14
  %15 = getelementptr inbounds nuw %struct.Comp, ptr %14, i32 0, i32 5
  %16 = load ptr, ptr %15, align 8, !tbaa !82
  %17 = load i32, ptr %6, align 4, !tbaa !17
  %18 = call ptr @decl_type(ptr noundef %16, i32 noundef %17) #9
  %19 = getelementptr inbounds nuw %struct.TypeDef, ptr %18, i32 0, i32 2
  %20 = load i32, ptr %19, align 8, !tbaa !101
  store i32 %20, ptr %13, align 4, !tbaa !77
  %21 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 3
  store i8 0, ptr %21, align 4, !tbaa !102
  %22 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 4
  store i8 0, ptr %22, align 1, !tbaa !103
  %23 = getelementptr i8, ptr %0, i64 14
  call void @llvm.memset.p0.i64(ptr align 2 %23, i8 0, i64 2, i1 false)
  %24 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 5
  store i32 0, ptr %24, align 4, !tbaa !104
  ret void
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #1

; Function Attrs: optsize
declare ptr @scop_get(ptr noundef, i32 noundef, i32 noundef) #3

; Function Attrs: optsize
declare i32 @scop_own(ptr noundef) #3

; Function Attrs: nounwind optsize
define internal ptr @resultcall(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !14
  store ptr %1, ptr %4, align 8, !tbaa !63
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %8 = load ptr, ptr %3, align 8, !tbaa !14
  %9 = getelementptr inbounds nuw %struct.Comp, ptr %8, i32 0, i32 20
  %10 = load ptr, ptr %9, align 8, !tbaa !53
  store ptr %10, ptr %5, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %11 = load ptr, ptr %3, align 8, !tbaa !14
  %12 = call ptr @ref_proc(ptr noundef %11, ptr noundef %6) #9
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %13 = load ptr, ptr %3, align 8, !tbaa !14
  %14 = load ptr, ptr %5, align 8, !tbaa !54
  %15 = load i32, ptr %6, align 4, !tbaa !17
  %16 = load ptr, ptr %4, align 8, !tbaa !63
  %17 = call ptr @ref_call(ptr noundef %13, ptr noundef %14, i32 noundef %15, ptr noundef %16, i8 noundef 0) #9
  store ptr %17, ptr %7, align 8, !tbaa !48
  %18 = load ptr, ptr %3, align 8, !tbaa !14
  %19 = load ptr, ptr %7, align 8, !tbaa !48
  %20 = call ptr @ast_last(ptr noundef %19) #9
  %21 = getelementptr inbounds nuw %struct.Node, ptr %20, i32 0, i32 10
  %22 = load ptr, ptr %21, align 8, !tbaa !72
  %23 = getelementptr inbounds nuw %struct.Node, ptr %22, i32 0, i32 16
  %24 = load i32, ptr %23, align 8, !tbaa !80
  %25 = call ptr @resplace(ptr noundef %18, i32 noundef %24) #9
  %26 = load ptr, ptr %7, align 8, !tbaa !48
  %27 = getelementptr inbounds nuw %struct.Node, ptr %26, i32 0, i32 10
  store ptr %25, ptr %27, align 8, !tbaa !72
  %28 = load ptr, ptr %7, align 8, !tbaa !48
  %29 = getelementptr inbounds nuw %struct.Node, ptr %28, i32 0, i32 17
  %30 = load ptr, ptr %7, align 8, !tbaa !48
  %31 = getelementptr inbounds nuw %struct.Node, ptr %30, i32 0, i32 10
  %32 = load ptr, ptr %31, align 8, !tbaa !72
  %33 = getelementptr inbounds nuw %struct.Node, ptr %32, i32 0, i32 17
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %29, ptr align 4 %33, i64 20, i1 false), !tbaa.struct !55
  %34 = load ptr, ptr %7, align 8, !tbaa !48
  %35 = getelementptr inbounds nuw %struct.Node, ptr %34, i32 0, i32 1
  store i8 0, ptr %35, align 1, !tbaa !73
  %36 = load ptr, ptr %7, align 8, !tbaa !48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  ret ptr %36
}

; Function Attrs: nounwind optsize
define internal ptr @resunlinked(ptr noundef %0, ptr noundef %1, i1 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i8, align 1
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca i8, align 1
  %10 = alloca i32, align 4
  %11 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8, !tbaa !14
  store ptr %1, ptr %5, align 8, !tbaa !68
  %12 = zext i1 %2 to i8
  store i8 %12, ptr %6, align 1, !tbaa !56
  %13 = load ptr, ptr %4, align 8, !tbaa !14
  %14 = getelementptr inbounds nuw %struct.Comp, ptr %13, i32 0, i32 20
  %15 = load ptr, ptr %14, align 8, !tbaa !53
  %16 = call ptr @comp_skipname(ptr noundef %15) #9
  %17 = load ptr, ptr %4, align 8, !tbaa !14
  %18 = getelementptr inbounds nuw %struct.Comp, ptr %17, i32 0, i32 20
  store ptr %16, ptr %18, align 8, !tbaa !53
  %19 = load ptr, ptr %4, align 8, !tbaa !14
  %20 = getelementptr inbounds nuw %struct.Comp, ptr %19, i32 0, i32 20
  %21 = load ptr, ptr %20, align 8, !tbaa !53
  %22 = load i8, ptr %21, align 1, !tbaa !18
  %23 = zext i8 %22 to i32
  %24 = icmp eq i32 %23, 40
  br i1 %24, label %25, label %32

25:                                               ; preds = %3
  %26 = load ptr, ptr %4, align 8, !tbaa !14
  %27 = getelementptr inbounds nuw %struct.Comp, ptr %26, i32 0, i32 20
  %28 = load ptr, ptr %27, align 8, !tbaa !53
  %29 = getelementptr inbounds nuw i8, ptr %28, i32 1
  store ptr %29, ptr %27, align 8, !tbaa !53
  %30 = load ptr, ptr %4, align 8, !tbaa !14
  call void @ref_dropargs(ptr noundef %30, i1 noundef true) #9
  %31 = load ptr, ptr %4, align 8, !tbaa !14
  call void @comp_close(ptr noundef %31) #9
  br label %32

32:                                               ; preds = %25, %3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %33 = load ptr, ptr %5, align 8, !tbaa !68
  %34 = getelementptr inbounds nuw %struct.Binding, ptr %33, i32 0, i32 5
  %35 = load i8, ptr %6, align 1, !tbaa !56, !range !42, !noundef !43
  %36 = trunc i8 %35 to i1
  %37 = zext i1 %36 to i64
  %38 = getelementptr inbounds nuw [2 x i32], ptr %34, i64 0, i64 %37
  %39 = load i32, ptr %38, align 4, !tbaa !17
  store i32 %39, ptr %7, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  %40 = load i32, ptr %7, align 4, !tbaa !17
  %41 = icmp ne i32 %40, 0
  br i1 %41, label %42, label %45

42:                                               ; preds = %32
  %43 = load i32, ptr %7, align 4, !tbaa !17
  %44 = add i32 64, %43
  br label %53

45:                                               ; preds = %32
  %46 = load ptr, ptr %5, align 8, !tbaa !68
  %47 = getelementptr inbounds nuw %struct.Binding, ptr %46, i32 0, i32 4
  %48 = load i8, ptr %6, align 1, !tbaa !56, !range !42, !noundef !43
  %49 = trunc i8 %48 to i1
  %50 = zext i1 %49 to i64
  %51 = getelementptr inbounds nuw [2 x i32], ptr %47, i64 0, i64 %50
  %52 = load i32, ptr %51, align 4, !tbaa !17
  br label %53

53:                                               ; preds = %45, %42
  %54 = phi i32 [ %44, %42 ], [ %52, %45 ]
  store i32 %54, ptr %8, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %9) #10
  %55 = load i8, ptr %6, align 1, !tbaa !56, !range !42, !noundef !43
  %56 = trunc i8 %55 to i1
  br i1 %56, label %58, label %57

57:                                               ; preds = %53
  br label %71

58:                                               ; preds = %53
  %59 = load i32, ptr %7, align 4, !tbaa !17
  %60 = icmp ne i32 %59, 0
  br i1 %60, label %61, label %62

61:                                               ; preds = %58
  br label %68

62:                                               ; preds = %58
  %63 = load i32, ptr %8, align 4, !tbaa !17
  %64 = zext i32 %63 to i64
  %65 = getelementptr inbounds nuw [8 x i8], ptr @comp_etkind, i64 0, i64 %64
  %66 = load i8, ptr %65, align 1, !tbaa !18
  %67 = zext i8 %66 to i32
  br label %68

68:                                               ; preds = %62, %61
  %69 = phi i32 [ 0, %61 ], [ %67, %62 ]
  %70 = or i32 128, %69
  br label %71

71:                                               ; preds = %68, %57
  %72 = phi i32 [ 129, %57 ], [ %70, %68 ]
  %73 = trunc i32 %72 to i8
  store i8 %73, ptr %9, align 1, !tbaa !18
  call void @llvm.lifetime.start.p0(i64 -1, ptr %10) #10
  %74 = load ptr, ptr %4, align 8, !tbaa !14
  %75 = call i32 @comp_hidden(ptr noundef %74, i8 noundef 2, i8 noundef 0, i32 noundef 0) #9
  store i32 %75, ptr %10, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %11) #10
  %76 = load ptr, ptr %4, align 8, !tbaa !14
  %77 = getelementptr inbounds nuw %struct.Comp, ptr %76, i32 0, i32 8
  %78 = load ptr, ptr %77, align 8, !tbaa !71
  %79 = call ptr @ast_new(ptr noundef %78, i8 noundef 10) #9
  store ptr %79, ptr %11, align 8, !tbaa !48
  %80 = load ptr, ptr %11, align 8, !tbaa !48
  %81 = getelementptr inbounds nuw %struct.Node, ptr %80, i32 0, i32 6
  store i8 1, ptr %81, align 2, !tbaa !105
  %82 = load ptr, ptr %4, align 8, !tbaa !14
  %83 = getelementptr inbounds nuw %struct.Comp, ptr %82, i32 0, i32 3
  %84 = load ptr, ptr %83, align 8, !tbaa !19
  %85 = load i32, ptr %10, align 4, !tbaa !17
  %86 = load i32, ptr %8, align 4, !tbaa !17
  %87 = load i8, ptr %9, align 1, !tbaa !18
  %88 = load ptr, ptr %4, align 8, !tbaa !14
  %89 = getelementptr inbounds nuw %struct.Comp, ptr %88, i32 0, i32 51
  %90 = load i32, ptr %89, align 8, !tbaa !98
  %91 = call i32 @symb_find_var(ptr noundef %84, i32 noundef %85, i32 noundef %86, i8 noundef %87, i32 noundef %90, i1 noundef false) #9
  %92 = load ptr, ptr %11, align 8, !tbaa !48
  %93 = getelementptr inbounds nuw %struct.Node, ptr %92, i32 0, i32 16
  store i32 %91, ptr %93, align 8, !tbaa !80
  %94 = load ptr, ptr %4, align 8, !tbaa !14
  %95 = load ptr, ptr %11, align 8, !tbaa !48
  %96 = getelementptr inbounds nuw %struct.Node, ptr %95, i32 0, i32 16
  %97 = load i32, ptr %96, align 8, !tbaa !80
  %98 = call ptr @resplace(ptr noundef %94, i32 noundef %97) #9
  %99 = load ptr, ptr %11, align 8, !tbaa !48
  %100 = getelementptr inbounds nuw %struct.Node, ptr %99, i32 0, i32 10
  store ptr %98, ptr %100, align 8, !tbaa !72
  %101 = load ptr, ptr %11, align 8, !tbaa !48
  %102 = getelementptr inbounds nuw %struct.Node, ptr %101, i32 0, i32 17
  %103 = load ptr, ptr %11, align 8, !tbaa !48
  %104 = getelementptr inbounds nuw %struct.Node, ptr %103, i32 0, i32 10
  %105 = load ptr, ptr %104, align 8, !tbaa !72
  %106 = getelementptr inbounds nuw %struct.Node, ptr %105, i32 0, i32 17
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %102, ptr align 4 %106, i64 20, i1 false), !tbaa.struct !55
  %107 = load ptr, ptr %11, align 8, !tbaa !48
  %108 = getelementptr inbounds nuw %struct.Node, ptr %107, i32 0, i32 1
  store i8 0, ptr %108, align 1, !tbaa !73
  %109 = load ptr, ptr %11, align 8, !tbaa !48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %11) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %10) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %9) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  ret ptr %109
}

; Function Attrs: nounwind optsize
define dso_local ptr @ref_call(ptr noundef %0, ptr noundef %1, i32 noundef %2, ptr noundef %3, i8 noundef %4) #0 {
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca ptr, align 8
  %10 = alloca i8, align 1
  %11 = alloca ptr, align 8
  %12 = alloca ptr, align 8
  store ptr %0, ptr %6, align 8, !tbaa !14
  store ptr %1, ptr %7, align 8, !tbaa !54
  store i32 %2, ptr %8, align 4, !tbaa !17
  store ptr %3, ptr %9, align 8, !tbaa !63
  store i8 %4, ptr %10, align 1, !tbaa !18
  call void @llvm.lifetime.start.p0(i64 -1, ptr %11) #10
  %13 = load ptr, ptr %6, align 8, !tbaa !14
  %14 = getelementptr inbounds nuw %struct.Comp, ptr %13, i32 0, i32 8
  %15 = load ptr, ptr %14, align 8, !tbaa !71
  %16 = call ptr @ast_new(ptr noundef %15, i8 noundef 10) #9
  store ptr %16, ptr %11, align 8, !tbaa !48
  %17 = load i32, ptr %8, align 4, !tbaa !17
  %18 = load ptr, ptr %11, align 8, !tbaa !48
  %19 = getelementptr inbounds nuw %struct.Node, ptr %18, i32 0, i32 15
  store i32 %17, ptr %19, align 4, !tbaa !106
  %20 = load ptr, ptr %11, align 8, !tbaa !48
  %21 = getelementptr inbounds nuw %struct.Node, ptr %20, i32 0, i32 11
  store ptr null, ptr %21, align 8, !tbaa !81
  %22 = load ptr, ptr %9, align 8, !tbaa !63
  %23 = getelementptr inbounds nuw %struct.Proc, ptr %22, i32 0, i32 3
  %24 = load i8, ptr %23, align 1, !tbaa !107
  %25 = zext i8 %24 to i32
  %26 = and i32 %25, 16
  %27 = icmp ne i32 %26, 0
  %28 = zext i1 %27 to i64
  %29 = select i1 %27, i32 2, i32 0
  %30 = trunc i32 %29 to i8
  %31 = load ptr, ptr %11, align 8, !tbaa !48
  %32 = getelementptr inbounds nuw %struct.Node, ptr %31, i32 0, i32 6
  store i8 %30, ptr %32, align 2, !tbaa !105
  %33 = load ptr, ptr %9, align 8, !tbaa !63
  %34 = getelementptr inbounds nuw %struct.Proc, ptr %33, i32 0, i32 9
  %35 = load i32, ptr %34, align 8, !tbaa !109
  %36 = icmp ne i32 %35, 0
  br i1 %36, label %37, label %54

37:                                               ; preds = %5
  %38 = load ptr, ptr %6, align 8, !tbaa !14
  %39 = getelementptr inbounds nuw %struct.Comp, ptr %38, i32 0, i32 3
  %40 = load ptr, ptr %39, align 8, !tbaa !19
  %41 = load ptr, ptr %9, align 8, !tbaa !63
  %42 = getelementptr inbounds nuw %struct.Proc, ptr %41, i32 0, i32 9
  %43 = load i32, ptr %42, align 8, !tbaa !109
  %44 = call ptr @symb_var(ptr noundef %40, i32 noundef %43) #9
  %45 = getelementptr inbounds nuw %struct.Var, ptr %44, i32 0, i32 3
  %46 = load i8, ptr %45, align 1, !tbaa !76
  %47 = zext i8 %46 to i32
  %48 = and i32 %47, 7
  %49 = sext i32 %48 to i64
  %50 = getelementptr inbounds [5 x i8], ptr @expr_ktype, i64 0, i64 %49
  %51 = load i8, ptr %50, align 1, !tbaa !18
  %52 = load ptr, ptr %11, align 8, !tbaa !48
  %53 = getelementptr inbounds nuw %struct.Node, ptr %52, i32 0, i32 1
  store i8 %51, ptr %53, align 1, !tbaa !73
  br label %54

54:                                               ; preds = %37, %5
  %55 = load i8, ptr %10, align 1, !tbaa !18
  %56 = zext i8 %55 to i32
  %57 = icmp eq i32 %56, 1
  br i1 %57, label %58, label %62

58:                                               ; preds = %54
  %59 = load ptr, ptr %6, align 8, !tbaa !14
  %60 = load ptr, ptr %11, align 8, !tbaa !48
  %61 = load ptr, ptr %9, align 8, !tbaa !63
  call void @args(ptr noundef %59, ptr noundef %60, ptr noundef %61) #9
  br label %106

62:                                               ; preds = %54
  %63 = load i8, ptr %10, align 1, !tbaa !18
  %64 = zext i8 %63 to i32
  %65 = icmp eq i32 %64, 0
  br i1 %65, label %66, label %82

66:                                               ; preds = %62
  %67 = load ptr, ptr %6, align 8, !tbaa !14
  %68 = getelementptr inbounds nuw %struct.Comp, ptr %67, i32 0, i32 20
  %69 = load ptr, ptr %68, align 8, !tbaa !53
  %70 = load i8, ptr %69, align 1, !tbaa !18
  %71 = zext i8 %70 to i32
  %72 = icmp eq i32 %71, 40
  br i1 %72, label %73, label %82

73:                                               ; preds = %66
  %74 = load ptr, ptr %6, align 8, !tbaa !14
  %75 = getelementptr inbounds nuw %struct.Comp, ptr %74, i32 0, i32 20
  %76 = load ptr, ptr %75, align 8, !tbaa !53
  %77 = getelementptr inbounds nuw i8, ptr %76, i32 1
  store ptr %77, ptr %75, align 8, !tbaa !53
  %78 = load ptr, ptr %6, align 8, !tbaa !14
  %79 = load ptr, ptr %11, align 8, !tbaa !48
  %80 = load ptr, ptr %9, align 8, !tbaa !63
  call void @args(ptr noundef %78, ptr noundef %79, ptr noundef %80) #9
  %81 = load ptr, ptr %6, align 8, !tbaa !14
  call void @comp_close(ptr noundef %81) #9
  br label %105

82:                                               ; preds = %66, %62
  %83 = load ptr, ptr %9, align 8, !tbaa !63
  %84 = call i16 @blok_nargs(ptr noundef %83) #9
  %85 = icmp ne i16 %84, 0
  br i1 %85, label %86, label %104

86:                                               ; preds = %82
  %87 = load ptr, ptr %7, align 8, !tbaa !54
  %88 = load ptr, ptr %6, align 8, !tbaa !14
  %89 = getelementptr inbounds nuw %struct.Comp, ptr %88, i32 0, i32 20
  store ptr %87, ptr %89, align 8, !tbaa !53
  %90 = load ptr, ptr %6, align 8, !tbaa !14
  %91 = load ptr, ptr %7, align 8, !tbaa !54
  %92 = call i32 @comp_nameof(ptr noundef %91) #9
  %93 = call i1 @is_variable(ptr noundef %90, i32 noundef %92) #9
  br i1 %93, label %94, label %100

94:                                               ; preds = %86
  %95 = load ptr, ptr %6, align 8, !tbaa !14
  %96 = getelementptr inbounds nuw %struct.Comp, ptr %95, i32 0, i32 57
  store i8 22, ptr %96, align 2, !tbaa !83
  %97 = load ptr, ptr %6, align 8, !tbaa !14
  %98 = getelementptr inbounds nuw %struct.Comp, ptr %97, i32 0, i32 0
  %99 = load ptr, ptr %98, align 8, !tbaa !60
  call void @fault_error(ptr noundef %99, i8 noundef 9) #12
  unreachable

100:                                              ; preds = %86
  %101 = load ptr, ptr %6, align 8, !tbaa !14
  %102 = getelementptr inbounds nuw %struct.Comp, ptr %101, i32 0, i32 0
  %103 = load ptr, ptr %102, align 8, !tbaa !60
  call void @fault_error(ptr noundef %103, i8 noundef 62) #12
  unreachable

104:                                              ; preds = %82
  br label %105

105:                                              ; preds = %104, %73
  br label %106

106:                                              ; preds = %105, %58
  %107 = load ptr, ptr %9, align 8, !tbaa !63
  %108 = getelementptr inbounds nuw %struct.Proc, ptr %107, i32 0, i32 3
  %109 = load i8, ptr %108, align 1, !tbaa !107
  %110 = zext i8 %109 to i32
  %111 = and i32 %110, 8
  %112 = icmp ne i32 %111, 0
  br i1 %112, label %113, label %120

113:                                              ; preds = %106
  call void @llvm.lifetime.start.p0(i64 -1, ptr %12) #10
  %114 = load ptr, ptr %11, align 8, !tbaa !48
  %115 = call ptr @ast_last(ptr noundef %114) #9
  store ptr %115, ptr %12, align 8, !tbaa !48
  %116 = load ptr, ptr %11, align 8, !tbaa !48
  %117 = load ptr, ptr %6, align 8, !tbaa !14
  %118 = load ptr, ptr %9, align 8, !tbaa !63
  %119 = call ptr @resarg(ptr noundef %117, ptr noundef %118) #9
  call void @ast_link(ptr noundef %116, ptr noundef %12, ptr noundef %119) #9
  call void @llvm.lifetime.end.p0(i64 -1, ptr %12) #10
  br label %120

120:                                              ; preds = %113, %106
  %121 = load ptr, ptr %11, align 8, !tbaa !48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %11) #10
  ret ptr %121
}

; Function Attrs: nounwind optsize
define internal void @args(ptr noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i8, align 1
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i8, align 1
  store ptr %0, ptr %4, align 8, !tbaa !14
  store ptr %1, ptr %5, align 8, !tbaa !48
  store ptr %2, ptr %6, align 8, !tbaa !63
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %11 = load ptr, ptr %6, align 8, !tbaa !63
  %12 = getelementptr inbounds nuw %struct.Proc, ptr %11, i32 0, i32 3
  %13 = load i8, ptr %12, align 1, !tbaa !107
  %14 = zext i8 %13 to i32
  %15 = and i32 %14, 2
  %16 = icmp ne i32 %15, 0
  %17 = zext i1 %16 to i8
  store i8 %17, ptr %7, align 1, !tbaa !56
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  store ptr null, ptr %8, align 8, !tbaa !48
  call void @llvm.lifetime.start.p0(i64 -1, ptr %9) #10
  store i32 0, ptr %9, align 4, !tbaa !17
  br label %18

18:                                               ; preds = %69, %3
  %19 = load i32, ptr %9, align 4, !tbaa !17
  %20 = load ptr, ptr %6, align 8, !tbaa !63
  %21 = call i16 @blok_nargs(ptr noundef %20) #9
  %22 = zext i16 %21 to i32
  %23 = icmp ult i32 %19, %22
  br i1 %23, label %25, label %24

24:                                               ; preds = %18
  call void @llvm.lifetime.end.p0(i64 -1, ptr %9) #10
  br label %72

25:                                               ; preds = %18
  %26 = load i32, ptr %9, align 4, !tbaa !17
  %27 = icmp ne i32 %26, 0
  br i1 %27, label %28, label %40

28:                                               ; preds = %25
  %29 = load ptr, ptr %4, align 8, !tbaa !14
  %30 = call i8 @comp_cur(ptr noundef %29) #9
  %31 = zext i8 %30 to i32
  %32 = icmp ne i32 %31, 44
  br i1 %32, label %33, label %35

33:                                               ; preds = %28
  %34 = load ptr, ptr %4, align 8, !tbaa !14
  call void @synerr(ptr noundef %34) #11
  unreachable

35:                                               ; preds = %28
  %36 = load ptr, ptr %4, align 8, !tbaa !14
  %37 = getelementptr inbounds nuw %struct.Comp, ptr %36, i32 0, i32 20
  %38 = load ptr, ptr %37, align 8, !tbaa !53
  %39 = getelementptr inbounds nuw i8, ptr %38, i32 1
  store ptr %39, ptr %37, align 8, !tbaa !53
  br label %40

40:                                               ; preds = %35, %25
  call void @llvm.lifetime.start.p0(i64 -1, ptr %10) #10
  %41 = load ptr, ptr %6, align 8, !tbaa !63
  %42 = getelementptr inbounds nuw %struct.Proc, ptr %41, i32 0, i32 11
  %43 = load ptr, ptr %42, align 8, !tbaa !110
  %44 = load i32, ptr %9, align 4, !tbaa !17
  %45 = zext i32 %44 to i64
  %46 = getelementptr inbounds nuw %struct.Param, ptr %43, i64 %45
  %47 = getelementptr inbounds nuw %struct.Param, ptr %46, i32 0, i32 2
  %48 = load i8, ptr %47, align 4, !tbaa !111, !range !42, !noundef !43
  %49 = trunc i8 %48 to i1
  br i1 %49, label %53, label %50

50:                                               ; preds = %40
  %51 = load i8, ptr %7, align 1, !tbaa !56, !range !42, !noundef !43
  %52 = trunc i8 %51 to i1
  br label %53

53:                                               ; preds = %50, %40
  %54 = phi i1 [ true, %40 ], [ %52, %50 ]
  %55 = zext i1 %54 to i8
  store i8 %55, ptr %10, align 1, !tbaa !56
  %56 = load ptr, ptr %5, align 8, !tbaa !48
  %57 = load ptr, ptr %4, align 8, !tbaa !14
  %58 = load ptr, ptr %6, align 8, !tbaa !63
  %59 = getelementptr inbounds nuw %struct.Proc, ptr %58, i32 0, i32 11
  %60 = load ptr, ptr %59, align 8, !tbaa !110
  %61 = load i32, ptr %9, align 4, !tbaa !17
  %62 = zext i32 %61 to i64
  %63 = getelementptr inbounds nuw %struct.Param, ptr %60, i64 %62
  %64 = getelementptr inbounds nuw %struct.Param, ptr %63, i32 0, i32 1
  %65 = load i32, ptr %64, align 4, !tbaa !113
  %66 = load i8, ptr %10, align 1, !tbaa !56, !range !42, !noundef !43
  %67 = trunc i8 %66 to i1
  %68 = call ptr @arg(ptr noundef %57, i32 noundef %65, i1 noundef %67) #9
  call void @ast_link(ptr noundef %56, ptr noundef %8, ptr noundef %68) #9
  call void @llvm.lifetime.end.p0(i64 -1, ptr %10) #10
  br label %69

69:                                               ; preds = %53
  %70 = load i32, ptr %9, align 4, !tbaa !17
  %71 = add i32 %70, 1
  store i32 %71, ptr %9, align 4, !tbaa !17
  br label %18, !llvm.loop !114

72:                                               ; preds = %24
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  ret void

; uselistorder directives
  uselistorder ptr %9, { 1, 2, 3, 4, 5, 0, 6, 7, 8 }
}

; Function Attrs: inlinehint nounwind optsize
define internal i16 @blok_nargs(ptr noundef %0) #2 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !63
  %3 = load ptr, ptr %2, align 8, !tbaa !63
  %4 = getelementptr inbounds nuw %struct.Proc, ptr %3, i32 0, i32 8
  %5 = load i16, ptr %4, align 4, !tbaa !115
  %6 = zext i16 %5 to i32
  %7 = load ptr, ptr %2, align 8, !tbaa !63
  %8 = getelementptr inbounds nuw %struct.Proc, ptr %7, i32 0, i32 3
  %9 = load i8, ptr %8, align 1, !tbaa !107
  %10 = zext i8 %9 to i32
  %11 = and i32 %10, 8
  %12 = icmp ne i32 %11, 0
  %13 = xor i1 %12, true
  %14 = xor i1 %13, true
  %15 = zext i1 %14 to i32
  %16 = sub nsw i32 %6, %15
  %17 = trunc i32 %16 to i16
  ret i16 %17
}

; Function Attrs: nounwind optsize
define internal i1 @is_variable(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !14
  store i32 %1, ptr %4, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %8 = load ptr, ptr %3, align 8, !tbaa !14
  %9 = getelementptr inbounds nuw %struct.Comp, ptr %8, i32 0, i32 4
  %10 = load ptr, ptr %9, align 8, !tbaa !46
  %11 = load i32, ptr %4, align 4, !tbaa !17
  %12 = call ptr @scop_look(ptr noundef %10, i32 noundef %11, ptr noundef %6) #9
  store ptr %12, ptr %7, align 8, !tbaa !68
  %13 = load ptr, ptr %3, align 8, !tbaa !14
  %14 = load i32, ptr %4, align 4, !tbaa !17
  %15 = call i1 @comp_param(ptr noundef %13, i32 noundef %14, i8 noundef 0, ptr noundef %5) #9
  br i1 %15, label %46, label %16

16:                                               ; preds = %2
  %17 = load ptr, ptr %3, align 8, !tbaa !14
  %18 = load i32, ptr %4, align 4, !tbaa !17
  %19 = call i1 @comp_param(ptr noundef %17, i32 noundef %18, i8 noundef -128, ptr noundef %5) #9
  br i1 %19, label %46, label %20

20:                                               ; preds = %16
  %21 = load ptr, ptr %7, align 8, !tbaa !68
  %22 = icmp ne ptr %21, null
  br i1 %22, label %23, label %44

23:                                               ; preds = %20
  %24 = load ptr, ptr %7, align 8, !tbaa !68
  %25 = getelementptr inbounds nuw %struct.Binding, ptr %24, i32 0, i32 3
  %26 = load i16, ptr %25, align 8, !tbaa !116
  %27 = zext i16 %26 to i32
  %28 = and i32 %27, -1025
  %29 = icmp ne i32 %28, 0
  br i1 %29, label %42, label %30

30:                                               ; preds = %23
  %31 = load ptr, ptr %7, align 8, !tbaa !68
  %32 = getelementptr inbounds nuw %struct.Binding, ptr %31, i32 0, i32 4
  %33 = getelementptr inbounds [2 x i32], ptr %32, i64 0, i64 0
  %34 = load i32, ptr %33, align 4, !tbaa !17
  %35 = icmp ne i32 %34, 0
  br i1 %35, label %42, label %36

36:                                               ; preds = %30
  %37 = load ptr, ptr %7, align 8, !tbaa !68
  %38 = getelementptr inbounds nuw %struct.Binding, ptr %37, i32 0, i32 4
  %39 = getelementptr inbounds [2 x i32], ptr %38, i64 0, i64 1
  %40 = load i32, ptr %39, align 4, !tbaa !17
  %41 = icmp ne i32 %40, 0
  br label %42

42:                                               ; preds = %36, %30, %23
  %43 = phi i1 [ true, %30 ], [ true, %23 ], [ %41, %36 ]
  br label %44

44:                                               ; preds = %42, %20
  %45 = phi i1 [ false, %20 ], [ %43, %42 ]
  br label %46

46:                                               ; preds = %44, %16, %2
  %47 = phi i1 [ true, %16 ], [ true, %2 ], [ %45, %44 ]
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  ret i1 %47
}

; Function Attrs: cold noinline noreturn nounwind optsize
define internal void @fault_error(ptr noundef %0, i8 noundef %1) #5 {
  %3 = alloca ptr, align 8
  %4 = alloca i8, align 1
  %5 = alloca %struct.Failure, align 8
  %6 = alloca %struct.Failure, align 8
  store ptr %0, ptr %3, align 8, !tbaa !118
  store i8 %1, ptr %4, align 1, !tbaa !18
  %7 = load ptr, ptr %3, align 8, !tbaa !118
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  call void @llvm.memset.p0.i64(ptr align 8 %5, i8 0, i64 40, i1 false)
  %8 = getelementptr inbounds nuw %struct.Failure, ptr %5, i32 0, i32 0
  %9 = load i8, ptr %4, align 1, !tbaa !18
  store i8 %9, ptr %8, align 8, !tbaa !119
  %10 = getelementptr inbounds nuw %struct.Failure, ptr %5, i32 0, i32 1
  %11 = getelementptr inbounds nuw %struct.Failure, ptr %5, i32 0, i32 2
  store i32 -1, ptr %11, align 4, !tbaa !121
  %12 = getelementptr inbounds nuw %struct.Failure, ptr %5, i32 0, i32 3
  store i32 -1, ptr %12, align 8, !tbaa !122
  %13 = getelementptr inbounds nuw %struct.Failure, ptr %5, i32 0, i32 4
  %14 = getelementptr inbounds nuw %struct.Failure, ptr %5, i32 0, i32 5
  %15 = getelementptr inbounds nuw %struct.Failure, ptr %5, i32 0, i32 6
  %16 = getelementptr inbounds nuw %struct.Failure, ptr %5, i32 0, i32 7
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %6, ptr align 8 %5, i64 40, i1 false), !tbaa.struct !123
  call void @fault_raise(ptr noundef %7, ptr nofreeobj noundef align 8 dead_on_return dereferenceable(40) %6) #11
  unreachable
}

; Function Attrs: optsize
declare ptr @ast_last(ptr noundef) #3

; Function Attrs: optsize
declare void @ast_link(ptr noundef, ptr noundef, ptr noundef) #3

; Function Attrs: nounwind optsize
define internal ptr @resarg(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca %struct.Var, align 1
  %7 = alloca i32, align 4
  %8 = alloca i8, align 1
  %9 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !14
  store ptr %1, ptr %4, align 8, !tbaa !63
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %10 = load ptr, ptr %4, align 8, !tbaa !63
  %11 = call i32 @blok_resvar(ptr noundef %10) #9
  store i32 %11, ptr %5, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %12 = load ptr, ptr %3, align 8, !tbaa !14
  %13 = getelementptr inbounds nuw %struct.Comp, ptr %12, i32 0, i32 3
  %14 = load ptr, ptr %13, align 8, !tbaa !19
  %15 = load i32, ptr %5, align 4, !tbaa !17
  %16 = call ptr @symb_var(ptr noundef %14, i32 noundef %15) #9
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %6, ptr align 1 %16, i64 16, i1 false), !tbaa.struct !125
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %17 = load ptr, ptr %3, align 8, !tbaa !14
  %18 = load ptr, ptr %3, align 8, !tbaa !14
  %19 = getelementptr inbounds nuw %struct.Comp, ptr %18, i32 0, i32 24
  %20 = load i32, ptr %19, align 8, !tbaa !126
  %21 = load ptr, ptr %3, align 8, !tbaa !14
  %22 = getelementptr inbounds nuw %struct.Comp, ptr %21, i32 0, i32 20
  %23 = load ptr, ptr %22, align 8, !tbaa !53
  %24 = load ptr, ptr %3, align 8, !tbaa !14
  %25 = getelementptr inbounds nuw %struct.Comp, ptr %24, i32 0, i32 23
  %26 = load ptr, ptr %25, align 8, !tbaa !127
  %27 = ptrtoaddr ptr %23 to i64
  %28 = ptrtoaddr ptr %26 to i64
  %29 = sub i64 %27, %28
  %30 = trunc i64 %29 to i32
  %31 = add i32 %20, %30
  %32 = call i32 @comp_hidden(ptr noundef %17, i8 noundef 2, i8 noundef 0, i32 noundef %31) #9
  store i32 %32, ptr %7, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  %33 = load ptr, ptr %3, align 8, !tbaa !14
  %34 = getelementptr inbounds nuw %struct.Comp, ptr %33, i32 0, i32 51
  %35 = load i32, ptr %34, align 8, !tbaa !98
  %36 = icmp ne i32 %35, 0
  br i1 %36, label %37, label %50

37:                                               ; preds = %2
  %38 = load ptr, ptr %3, align 8, !tbaa !14
  %39 = getelementptr inbounds nuw %struct.Comp, ptr %38, i32 0, i32 6
  %40 = load ptr, ptr %39, align 8, !tbaa !88
  %41 = load ptr, ptr %3, align 8, !tbaa !14
  %42 = getelementptr inbounds nuw %struct.Comp, ptr %41, i32 0, i32 51
  %43 = load i32, ptr %42, align 8, !tbaa !98
  %44 = call ptr @blok_proc(ptr noundef %40, i32 noundef %43) #9
  %45 = getelementptr inbounds nuw %struct.Proc, ptr %44, i32 0, i32 3
  %46 = load i8, ptr %45, align 1, !tbaa !107
  %47 = zext i8 %46 to i32
  %48 = and i32 %47, 1
  %49 = icmp ne i32 %48, 0
  br label %50

50:                                               ; preds = %37, %2
  %51 = phi i1 [ false, %2 ], [ %49, %37 ]
  %52 = zext i1 %51 to i8
  store i8 %52, ptr %8, align 1, !tbaa !56
  call void @llvm.lifetime.start.p0(i64 -1, ptr %9) #10
  %53 = load ptr, ptr %3, align 8, !tbaa !14
  %54 = getelementptr inbounds nuw %struct.Comp, ptr %53, i32 0, i32 3
  %55 = load ptr, ptr %54, align 8, !tbaa !19
  %56 = load i32, ptr %7, align 4, !tbaa !17
  %57 = getelementptr inbounds nuw %struct.Var, ptr %6, i32 0, i32 1
  %58 = load i32, ptr %57, align 1, !tbaa !78
  %59 = getelementptr inbounds nuw %struct.Var, ptr %6, i32 0, i32 3
  %60 = load i8, ptr %59, align 1, !tbaa !76
  %61 = load ptr, ptr %3, align 8, !tbaa !14
  %62 = getelementptr inbounds nuw %struct.Comp, ptr %61, i32 0, i32 51
  %63 = load i32, ptr %62, align 8, !tbaa !98
  %64 = load i8, ptr %8, align 1, !tbaa !56, !range !42, !noundef !43
  %65 = trunc i8 %64 to i1
  %66 = call i32 @symb_find_var(ptr noundef %55, i32 noundef %56, i32 noundef %58, i8 noundef %60, i32 noundef %63, i1 noundef %65) #9
  store i32 %66, ptr %9, align 4, !tbaa !17
  %67 = load ptr, ptr %3, align 8, !tbaa !14
  %68 = getelementptr inbounds nuw %struct.Comp, ptr %67, i32 0, i32 3
  %69 = load ptr, ptr %68, align 8, !tbaa !19
  %70 = load i32, ptr %5, align 4, !tbaa !17
  %71 = call i1 @symb_is_record(ptr noundef %69, i32 noundef %70) #9
  br i1 %71, label %72, label %79

72:                                               ; preds = %50
  %73 = load ptr, ptr %3, align 8, !tbaa !14
  %74 = load ptr, ptr %3, align 8, !tbaa !14
  %75 = load i32, ptr %9, align 4, !tbaa !17
  %76 = call ptr @resplace(ptr noundef %74, i32 noundef %75) #9
  %77 = load i32, ptr %5, align 4, !tbaa !17
  %78 = call ptr @argnode(ptr noundef %73, i8 noundef 2, ptr noundef %76, i32 noundef %77) #9
  br label %86

79:                                               ; preds = %50
  %80 = load ptr, ptr %3, align 8, !tbaa !14
  %81 = load ptr, ptr %3, align 8, !tbaa !14
  %82 = load i32, ptr %9, align 4, !tbaa !17
  %83 = call ptr @resplace(ptr noundef %81, i32 noundef %82) #9
  %84 = load i32, ptr %9, align 4, !tbaa !17
  %85 = call ptr @argnode(ptr noundef %80, i8 noundef 3, ptr noundef %83, i32 noundef %84) #9
  br label %86

86:                                               ; preds = %79, %72
  %87 = phi ptr [ %78, %72 ], [ %85, %79 ]
  call void @llvm.lifetime.end.p0(i64 -1, ptr %9) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  ret ptr %87
}

; Function Attrs: nounwind optsize
define dso_local ptr @ref_undef(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !14
  %5 = load ptr, ptr %2, align 8, !tbaa !14
  %6 = getelementptr inbounds nuw %struct.Comp, ptr %5, i32 0, i32 55
  %7 = load i8, ptr %6, align 8, !tbaa !99, !range !42, !noundef !43
  %8 = trunc i8 %7 to i1
  br i1 %8, label %30, label %9

9:                                                ; preds = %1
  %10 = load ptr, ptr %2, align 8, !tbaa !14
  %11 = getelementptr inbounds nuw %struct.Comp, ptr %10, i32 0, i32 3
  %12 = load ptr, ptr %11, align 8, !tbaa !19
  %13 = load ptr, ptr %2, align 8, !tbaa !14
  %14 = getelementptr inbounds nuw %struct.Comp, ptr %13, i32 0, i32 20
  %15 = load ptr, ptr %14, align 8, !tbaa !53
  %16 = call i32 @comp_nameof(ptr noundef %15) #9
  %17 = call ptr @symb_name(ptr noundef %12, i32 noundef %16) #9
  %18 = getelementptr inbounds nuw %struct.Name, ptr %17, i32 0, i32 3
  %19 = load i8, ptr %18, align 1, !tbaa !66
  %20 = zext i8 %19 to i32
  %21 = and i32 %20, 8
  %22 = icmp ne i32 %21, 0
  br i1 %22, label %23, label %26

23:                                               ; preds = %9
  %24 = load ptr, ptr %2, align 8, !tbaa !14
  %25 = getelementptr inbounds nuw %struct.Comp, ptr %24, i32 0, i32 57
  store i8 29, ptr %25, align 2, !tbaa !83
  br label %26

26:                                               ; preds = %23, %9
  %27 = load ptr, ptr %2, align 8, !tbaa !14
  %28 = getelementptr inbounds nuw %struct.Comp, ptr %27, i32 0, i32 0
  %29 = load ptr, ptr %28, align 8, !tbaa !60
  call void @fault_error(ptr noundef %29, i8 noundef 34) #12
  unreachable

30:                                               ; preds = %1
  call void @llvm.lifetime.start.p0(i64 -1, ptr %3) #10
  %31 = load ptr, ptr %2, align 8, !tbaa !14
  %32 = call i32 @comp_var(ptr noundef %31, i8 noundef 1, i32 noundef 0) #9
  store i32 %32, ptr %3, align 4, !tbaa !17
  %33 = load ptr, ptr %2, align 8, !tbaa !14
  %34 = getelementptr inbounds nuw %struct.Comp, ptr %33, i32 0, i32 20
  %35 = load ptr, ptr %34, align 8, !tbaa !53
  %36 = load i8, ptr %35, align 1, !tbaa !18
  %37 = zext i8 %36 to i32
  %38 = icmp eq i32 %37, 40
  br i1 %38, label %39, label %46

39:                                               ; preds = %30
  %40 = load ptr, ptr %2, align 8, !tbaa !14
  %41 = getelementptr inbounds nuw %struct.Comp, ptr %40, i32 0, i32 20
  %42 = load ptr, ptr %41, align 8, !tbaa !53
  %43 = getelementptr inbounds nuw i8, ptr %42, i32 1
  store ptr %43, ptr %41, align 8, !tbaa !53
  %44 = load ptr, ptr %2, align 8, !tbaa !14
  call void @ref_dropargs(ptr noundef %44, i1 noundef true) #9
  %45 = load ptr, ptr %2, align 8, !tbaa !14
  call void @comp_close(ptr noundef %45) #9
  br label %46

46:                                               ; preds = %39, %30
  call void @llvm.lifetime.start.p0(i64 -1, ptr %4) #10
  %47 = load ptr, ptr %2, align 8, !tbaa !14
  %48 = getelementptr inbounds nuw %struct.Comp, ptr %47, i32 0, i32 8
  %49 = load ptr, ptr %48, align 8, !tbaa !71
  %50 = call ptr @ast_new(ptr noundef %49, i8 noundef 10) #9
  store ptr %50, ptr %4, align 8, !tbaa !48
  %51 = load ptr, ptr %4, align 8, !tbaa !48
  %52 = getelementptr inbounds nuw %struct.Node, ptr %51, i32 0, i32 6
  store i8 1, ptr %52, align 2, !tbaa !105
  %53 = load i32, ptr %3, align 4, !tbaa !17
  %54 = load ptr, ptr %4, align 8, !tbaa !48
  %55 = getelementptr inbounds nuw %struct.Node, ptr %54, i32 0, i32 16
  store i32 %53, ptr %55, align 8, !tbaa !80
  %56 = load ptr, ptr %4, align 8, !tbaa !48
  %57 = getelementptr inbounds nuw %struct.Node, ptr %56, i32 0, i32 11
  store ptr null, ptr %57, align 8, !tbaa !81
  %58 = load ptr, ptr %2, align 8, !tbaa !14
  %59 = getelementptr inbounds nuw %struct.Comp, ptr %58, i32 0, i32 3
  %60 = load ptr, ptr %59, align 8, !tbaa !19
  %61 = load i32, ptr %3, align 4, !tbaa !17
  %62 = call ptr @symb_var(ptr noundef %60, i32 noundef %61) #9
  %63 = getelementptr inbounds nuw %struct.Var, ptr %62, i32 0, i32 3
  %64 = load i8, ptr %63, align 1, !tbaa !76
  %65 = zext i8 %64 to i32
  %66 = and i32 %65, 7
  %67 = sext i32 %66 to i64
  %68 = getelementptr inbounds [5 x i8], ptr @expr_ktype, i64 0, i64 %67
  %69 = load i8, ptr %68, align 1, !tbaa !18
  %70 = load ptr, ptr %4, align 8, !tbaa !48
  %71 = getelementptr inbounds nuw %struct.Node, ptr %70, i32 0, i32 1
  store i8 %69, ptr %71, align 1, !tbaa !73
  %72 = load ptr, ptr %4, align 8, !tbaa !48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %4) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %3) #10
  ret ptr %72
}

; Function Attrs: optsize
declare i32 @comp_scope(ptr noundef, i32 noundef) #3

; Function Attrs: optsize
declare i32 @symb_find_var(ptr noundef, i32 noundef, i32 noundef, i8 noundef, i32 noundef, i1 noundef) #3

; Function Attrs: inlinehint nounwind optsize
define internal ptr @at(i32 noundef %0) #2 {
  %2 = alloca i32, align 4
  store i32 %0, ptr %2, align 4, !tbaa !17
  %3 = load ptr, ptr @mem_base, align 8, !tbaa !54
  %4 = load i32, ptr %2, align 4, !tbaa !17
  %5 = zext i32 %4 to i64
  %6 = getelementptr inbounds nuw i8, ptr %3, i64 %5
  ret ptr %6
}

; Function Attrs: nounwind optsize
define internal ptr @reccall(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca %struct.RecRef, align 4
  store ptr %0, ptr %3, align 8, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %4) #10
  %10 = load ptr, ptr %3, align 8, !tbaa !14
  %11 = getelementptr inbounds nuw %struct.Comp, ptr %10, i32 0, i32 20
  %12 = load ptr, ptr %11, align 8, !tbaa !53
  %13 = call i32 @comp_nameof(ptr noundef %12) #9
  store i32 %13, ptr %4, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %14 = load ptr, ptr %3, align 8, !tbaa !14
  %15 = getelementptr inbounds nuw %struct.Comp, ptr %14, i32 0, i32 3
  %16 = load ptr, ptr %15, align 8, !tbaa !19
  %17 = load i32, ptr %4, align 4, !tbaa !17
  %18 = call ptr @symb_name(ptr noundef %16, i32 noundef %17) #9
  store ptr %18, ptr %5, align 8, !tbaa !63
  %19 = load ptr, ptr %5, align 8, !tbaa !63
  %20 = getelementptr inbounds nuw %struct.Name, ptr %19, i32 0, i32 3
  %21 = load i8, ptr %20, align 1, !tbaa !66
  %22 = zext i8 %21 to i32
  %23 = and i32 %22, 8
  %24 = icmp ne i32 %23, 0
  br i1 %24, label %26, label %25

25:                                               ; preds = %1
  store ptr null, ptr %2, align 8
  store i32 1, ptr %6, align 4
  br label %87

26:                                               ; preds = %1
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %27 = load ptr, ptr %3, align 8, !tbaa !14
  %28 = call ptr @ref_result(ptr noundef %27) #9
  store ptr %28, ptr %7, align 8, !tbaa !48
  %29 = load ptr, ptr %7, align 8, !tbaa !48
  %30 = icmp eq ptr %29, null
  br i1 %30, label %31, label %32

31:                                               ; preds = %26
  store ptr null, ptr %2, align 8
  store i32 1, ptr %6, align 4
  br label %86

32:                                               ; preds = %26
  %33 = load ptr, ptr %7, align 8, !tbaa !48
  %34 = getelementptr inbounds nuw %struct.Node, ptr %33, i32 0, i32 17
  %35 = getelementptr inbounds nuw %struct.RecRef, ptr %34, i32 0, i32 0
  %36 = load i32, ptr %35, align 4, !tbaa !65
  %37 = icmp ult i32 %36, 64
  br i1 %37, label %38, label %40

38:                                               ; preds = %32
  %39 = load ptr, ptr %3, align 8, !tbaa !14
  call void @mismatch(ptr noundef %39) #11
  unreachable

40:                                               ; preds = %32
  %41 = load ptr, ptr %3, align 8, !tbaa !14
  %42 = getelementptr inbounds nuw %struct.Comp, ptr %41, i32 0, i32 20
  %43 = load ptr, ptr %42, align 8, !tbaa !53
  %44 = getelementptr inbounds i8, ptr %43, i64 0
  %45 = load i8, ptr %44, align 1, !tbaa !18
  %46 = zext i8 %45 to i32
  %47 = icmp eq i32 %46, 46
  br i1 %47, label %48, label %84

48:                                               ; preds = %40
  %49 = load ptr, ptr %3, align 8, !tbaa !14
  %50 = getelementptr inbounds nuw %struct.Comp, ptr %49, i32 0, i32 20
  %51 = load ptr, ptr %50, align 8, !tbaa !53
  %52 = getelementptr inbounds i8, ptr %51, i64 1
  %53 = load i8, ptr %52, align 1, !tbaa !18
  %54 = zext i8 %53 to i32
  %55 = icmp eq i32 %54, 1
  br i1 %55, label %56, label %84

56:                                               ; preds = %48
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  %57 = load ptr, ptr %3, align 8, !tbaa !14
  %58 = getelementptr inbounds nuw %struct.Comp, ptr %57, i32 0, i32 20
  %59 = load ptr, ptr %58, align 8, !tbaa !53
  %60 = getelementptr inbounds nuw i8, ptr %59, i32 1
  store ptr %60, ptr %58, align 8, !tbaa !53
  store ptr %60, ptr %8, align 8, !tbaa !54
  %61 = load ptr, ptr %3, align 8, !tbaa !14
  %62 = getelementptr inbounds nuw %struct.Comp, ptr %61, i32 0, i32 20
  %63 = load ptr, ptr %62, align 8, !tbaa !53
  %64 = call ptr @decl_item(ptr noundef %63) #9
  %65 = load ptr, ptr %3, align 8, !tbaa !14
  %66 = getelementptr inbounds nuw %struct.Comp, ptr %65, i32 0, i32 20
  store ptr %64, ptr %66, align 8, !tbaa !53
  %67 = load ptr, ptr %7, align 8, !tbaa !48
  %68 = getelementptr inbounds nuw %struct.Node, ptr %67, i32 0, i32 17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %9) #10
  %69 = load ptr, ptr %3, align 8, !tbaa !14
  %70 = load ptr, ptr %7, align 8, !tbaa !48
  %71 = getelementptr inbounds nuw %struct.Node, ptr %70, i32 0, i32 10
  %72 = load ptr, ptr %71, align 8, !tbaa !72
  %73 = load ptr, ptr %7, align 8, !tbaa !48
  %74 = getelementptr inbounds nuw %struct.Node, ptr %73, i32 0, i32 17
  %75 = getelementptr inbounds nuw %struct.RecRef, ptr %74, i32 0, i32 0
  %76 = load i32, ptr %75, align 4, !tbaa !65
  %77 = sub i32 %76, 64
  %78 = load ptr, ptr %8, align 8, !tbaa !54
  %79 = getelementptr inbounds i8, ptr %78, i64 2
  %80 = load ptr, ptr %8, align 8, !tbaa !54
  %81 = getelementptr inbounds i8, ptr %80, i64 1
  %82 = load i8, ptr %81, align 1, !tbaa !18
  %83 = zext i8 %82 to i32
  call void @path(ptr dead_on_unwind writable sret(%struct.RecRef) align 4 %9, ptr noundef %69, ptr noundef %72, i32 noundef %77, ptr noundef %79, i32 noundef %83) #9
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %68, ptr align 4 %9, i64 20, i1 false), !tbaa.struct !55
  call void @llvm.lifetime.end.p0(i64 -1, ptr %9) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  br label %84

84:                                               ; preds = %56, %48, %40
  %85 = load ptr, ptr %7, align 8, !tbaa !48
  store ptr %85, ptr %2, align 8
  store i32 1, ptr %6, align 4
  br label %86

86:                                               ; preds = %84, %31
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  br label %87

87:                                               ; preds = %86, %25
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %4) #10
  %88 = load ptr, ptr %2, align 8
  ret ptr %88
}

; Function Attrs: optsize
declare ptr @decl_item(ptr noundef) #3

; Function Attrs: nounwind optsize
define internal void @path(ptr dead_on_unwind noalias writable sret(%struct.RecRef) align 4 %0, ptr noundef %1, ptr noundef %2, i32 noundef %3, ptr noundef %4, i32 noundef %5) #0 {
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca ptr, align 8
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  %13 = alloca ptr, align 8
  %14 = alloca i32, align 4
  %15 = alloca i32, align 4
  %16 = alloca i8, align 1
  store ptr %1, ptr %7, align 8, !tbaa !14
  store ptr %2, ptr %8, align 8, !tbaa !48
  store i32 %3, ptr %9, align 4, !tbaa !17
  store ptr %4, ptr %10, align 8, !tbaa !54
  store i32 %5, ptr %11, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %12) #10
  store i32 0, ptr %12, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %13) #10
  br label %17

17:                                               ; preds = %203, %6
  %18 = load ptr, ptr %10, align 8, !tbaa !54
  %19 = load i32, ptr %11, align 4, !tbaa !17
  %20 = sub i32 %19, 1
  %21 = zext i32 %20 to i64
  %22 = getelementptr inbounds nuw i8, ptr %18, i64 %21
  %23 = load i8, ptr %22, align 1, !tbaa !18
  %24 = zext i8 %23 to i32
  %25 = icmp slt i32 %24, 46
  br i1 %25, label %26, label %29

26:                                               ; preds = %17
  %27 = load i32, ptr %11, align 4, !tbaa !17
  %28 = add i32 %27, -1
  store i32 %28, ptr %11, align 4, !tbaa !17
  br label %29

29:                                               ; preds = %26, %17
  br label %30

30:                                               ; preds = %97, %29
  call void @llvm.lifetime.start.p0(i64 -1, ptr %14) #10
  store i32 0, ptr %14, align 4, !tbaa !17
  br label %31

31:                                               ; preds = %45, %30
  %32 = load i32, ptr %14, align 4, !tbaa !17
  %33 = load i32, ptr %11, align 4, !tbaa !17
  %34 = icmp ult i32 %32, %33
  br i1 %34, label %35, label %43

35:                                               ; preds = %31
  %36 = load ptr, ptr %10, align 8, !tbaa !54
  %37 = load i32, ptr %14, align 4, !tbaa !17
  %38 = zext i32 %37 to i64
  %39 = getelementptr inbounds nuw i8, ptr %36, i64 %38
  %40 = load i8, ptr %39, align 1, !tbaa !18
  %41 = zext i8 %40 to i32
  %42 = icmp ne i32 %41, 46
  br label %43

43:                                               ; preds = %35, %31
  %44 = phi i1 [ false, %31 ], [ %42, %35 ]
  br i1 %44, label %45, label %48

45:                                               ; preds = %43
  %46 = load i32, ptr %14, align 4, !tbaa !17
  %47 = add i32 %46, 1
  store i32 %47, ptr %14, align 4, !tbaa !17
  br label %31, !llvm.loop !128

48:                                               ; preds = %43
  %49 = load ptr, ptr %7, align 8, !tbaa !14
  %50 = load i32, ptr %9, align 4, !tbaa !17
  %51 = load ptr, ptr %10, align 8, !tbaa !54
  %52 = load i32, ptr %14, align 4, !tbaa !17
  %53 = call ptr @field(ptr noundef %49, i32 noundef %50, ptr noundef %51, i32 noundef %52) #9
  store ptr %53, ptr %13, align 8, !tbaa !63
  %54 = load ptr, ptr %13, align 8, !tbaa !63
  %55 = getelementptr inbounds nuw %struct.Field, ptr %54, i32 0, i32 3
  %56 = load i32, ptr %55, align 4, !tbaa !129
  %57 = load i32, ptr %12, align 4, !tbaa !17
  %58 = add i32 %57, %56
  store i32 %58, ptr %12, align 4, !tbaa !17
  %59 = load i32, ptr %14, align 4, !tbaa !17
  %60 = load ptr, ptr %10, align 8, !tbaa !54
  %61 = zext i32 %59 to i64
  %62 = getelementptr inbounds nuw i8, ptr %60, i64 %61
  store ptr %62, ptr %10, align 8, !tbaa !54
  %63 = load i32, ptr %14, align 4, !tbaa !17
  %64 = load i32, ptr %11, align 4, !tbaa !17
  %65 = sub i32 %64, %63
  store i32 %65, ptr %11, align 4, !tbaa !17
  %66 = load i32, ptr %11, align 4, !tbaa !17
  %67 = icmp ne i32 %66, 0
  br i1 %67, label %69, label %68

68:                                               ; preds = %48
  store i32 4, ptr %15, align 4
  br label %95

69:                                               ; preds = %48
  %70 = load ptr, ptr %13, align 8, !tbaa !63
  %71 = getelementptr inbounds nuw %struct.Field, ptr %70, i32 0, i32 2
  %72 = load i32, ptr %71, align 4, !tbaa !131
  %73 = icmp ne i32 %72, 0
  br i1 %73, label %74, label %85

74:                                               ; preds = %69
  %75 = load ptr, ptr %13, align 8, !tbaa !63
  %76 = getelementptr inbounds nuw %struct.Field, ptr %75, i32 0, i32 5
  %77 = load i8, ptr %76, align 2, !tbaa !132
  %78 = zext i8 %77 to i32
  %79 = icmp ne i32 %78, 0
  br i1 %79, label %85, label %80

80:                                               ; preds = %74
  %81 = load ptr, ptr %13, align 8, !tbaa !63
  %82 = getelementptr inbounds nuw %struct.Field, ptr %81, i32 0, i32 6
  %83 = load i8, ptr %82, align 1, !tbaa !133, !range !42, !noundef !43
  %84 = trunc i8 %83 to i1
  br i1 %84, label %85, label %87

85:                                               ; preds = %80, %74, %69
  %86 = load ptr, ptr %7, align 8, !tbaa !14
  call void @synerr(ptr noundef %86) #11
  unreachable

87:                                               ; preds = %80
  %88 = load ptr, ptr %13, align 8, !tbaa !63
  %89 = getelementptr inbounds nuw %struct.Field, ptr %88, i32 0, i32 2
  %90 = load i32, ptr %89, align 4, !tbaa !131
  store i32 %90, ptr %9, align 4, !tbaa !17
  %91 = load ptr, ptr %10, align 8, !tbaa !54
  %92 = getelementptr inbounds nuw i8, ptr %91, i32 1
  store ptr %92, ptr %10, align 8, !tbaa !54
  %93 = load i32, ptr %11, align 4, !tbaa !17
  %94 = add i32 %93, -1
  store i32 %94, ptr %11, align 4, !tbaa !17
  store i32 0, ptr %15, align 4
  br label %95

95:                                               ; preds = %87, %68
  call void @llvm.lifetime.end.p0(i64 -1, ptr %14) #10
  %96 = load i32, ptr %15, align 4
  switch i32 %96, label %209 [
    i32 0, label %97
    i32 4, label %98
  ]

97:                                               ; preds = %95
  br label %30

98:                                               ; preds = %95
  call void @llvm.lifetime.start.p0(i64 -1, ptr %16) #10
  %99 = load ptr, ptr %13, align 8, !tbaa !63
  %100 = getelementptr inbounds nuw %struct.Field, ptr %99, i32 0, i32 6
  %101 = load i8, ptr %100, align 1, !tbaa !133, !range !42, !noundef !43
  %102 = trunc i8 %101 to i1
  br i1 %102, label %116, label %103

103:                                              ; preds = %98
  %104 = load ptr, ptr %13, align 8, !tbaa !63
  %105 = getelementptr inbounds nuw %struct.Field, ptr %104, i32 0, i32 5
  %106 = load i8, ptr %105, align 2, !tbaa !132
  %107 = zext i8 %106 to i32
  %108 = icmp ne i32 %107, 0
  br i1 %108, label %109, label %125

109:                                              ; preds = %103
  %110 = load ptr, ptr %7, align 8, !tbaa !14
  %111 = getelementptr inbounds nuw %struct.Comp, ptr %110, i32 0, i32 45
  %112 = load i8, ptr %111, align 2, !tbaa !70
  %113 = zext i8 %112 to i32
  %114 = and i32 %113, 2
  %115 = icmp ne i32 %114, 0
  br i1 %115, label %116, label %125

116:                                              ; preds = %109, %98
  %117 = load ptr, ptr %7, align 8, !tbaa !14
  %118 = call i1 @field_whole(ptr noundef %117, ptr noundef %16) #9
  br i1 %118, label %119, label %125

119:                                              ; preds = %116
  %120 = load ptr, ptr %7, align 8, !tbaa !14
  %121 = load i32, ptr %9, align 4, !tbaa !17
  %122 = load ptr, ptr %13, align 8, !tbaa !63
  %123 = load i32, ptr %12, align 4, !tbaa !17
  %124 = load i8, ptr %16, align 1, !tbaa !18
  call void @field_array(ptr dead_on_unwind writable sret(%struct.RecRef) align 4 %0, ptr noundef %120, i32 noundef %121, ptr noundef %122, i32 noundef %123, i8 noundef %124) #9
  store i32 1, ptr %15, align 4
  br label %201

125:                                              ; preds = %116, %109, %103
  %126 = load ptr, ptr %13, align 8, !tbaa !63
  %127 = getelementptr inbounds nuw %struct.Field, ptr %126, i32 0, i32 6
  %128 = load i8, ptr %127, align 1, !tbaa !133, !range !42, !noundef !43
  %129 = trunc i8 %128 to i1
  br i1 %129, label %130, label %135

130:                                              ; preds = %125
  %131 = load ptr, ptr %7, align 8, !tbaa !14
  %132 = load ptr, ptr %8, align 8, !tbaa !48
  %133 = load ptr, ptr %13, align 8, !tbaa !63
  %134 = load i32, ptr %12, align 4, !tbaa !17
  call void @dyn_element(ptr noundef %131, ptr noundef %132, ptr noundef %133, i32 noundef %134) #9
  store i32 0, ptr %12, align 4, !tbaa !17
  br label %158

135:                                              ; preds = %125
  %136 = load ptr, ptr %13, align 8, !tbaa !63
  %137 = getelementptr inbounds nuw %struct.Field, ptr %136, i32 0, i32 5
  %138 = load i8, ptr %137, align 2, !tbaa !132
  %139 = icmp ne i8 %138, 0
  br i1 %139, label %140, label %156

140:                                              ; preds = %135
  %141 = load ptr, ptr %7, align 8, !tbaa !14
  %142 = getelementptr inbounds nuw %struct.Comp, ptr %141, i32 0, i32 20
  %143 = load ptr, ptr %142, align 8, !tbaa !53
  %144 = load i8, ptr %143, align 1, !tbaa !18
  %145 = zext i8 %144 to i32
  %146 = icmp ne i32 %145, 40
  br i1 %146, label %147, label %149

147:                                              ; preds = %140
  %148 = load ptr, ptr %7, align 8, !tbaa !14
  call void @synerr(ptr noundef %148) #11
  unreachable

149:                                              ; preds = %140
  %150 = load ptr, ptr %7, align 8, !tbaa !14
  %151 = load ptr, ptr %8, align 8, !tbaa !48
  %152 = load ptr, ptr %13, align 8, !tbaa !63
  %153 = call i32 @element(ptr noundef %150, ptr noundef %151, ptr noundef %152) #9
  %154 = load i32, ptr %12, align 4, !tbaa !17
  %155 = add i32 %154, %153
  store i32 %155, ptr %12, align 4, !tbaa !17
  br label %157

156:                                              ; preds = %135
  store i32 2, ptr %15, align 4
  br label %201

157:                                              ; preds = %149
  br label %158

158:                                              ; preds = %157, %130
  %159 = load ptr, ptr %13, align 8, !tbaa !63
  %160 = getelementptr inbounds nuw %struct.Field, ptr %159, i32 0, i32 2
  %161 = load i32, ptr %160, align 4, !tbaa !131
  %162 = icmp ne i32 %161, 0
  br i1 %162, label %163, label %179

163:                                              ; preds = %158
  %164 = load ptr, ptr %7, align 8, !tbaa !14
  %165 = getelementptr inbounds nuw %struct.Comp, ptr %164, i32 0, i32 20
  %166 = load ptr, ptr %165, align 8, !tbaa !53
  %167 = getelementptr inbounds i8, ptr %166, i64 0
  %168 = load i8, ptr %167, align 1, !tbaa !18
  %169 = zext i8 %168 to i32
  %170 = icmp ne i32 %169, 46
  br i1 %170, label %179, label %171

171:                                              ; preds = %163
  %172 = load ptr, ptr %7, align 8, !tbaa !14
  %173 = getelementptr inbounds nuw %struct.Comp, ptr %172, i32 0, i32 20
  %174 = load ptr, ptr %173, align 8, !tbaa !53
  %175 = getelementptr inbounds i8, ptr %174, i64 1
  %176 = load i8, ptr %175, align 1, !tbaa !18
  %177 = zext i8 %176 to i32
  %178 = icmp ne i32 %177, 1
  br i1 %178, label %179, label %180

179:                                              ; preds = %171, %163, %158
  store i32 2, ptr %15, align 4
  br label %201

180:                                              ; preds = %171
  %181 = load ptr, ptr %13, align 8, !tbaa !63
  %182 = getelementptr inbounds nuw %struct.Field, ptr %181, i32 0, i32 2
  %183 = load i32, ptr %182, align 4, !tbaa !131
  store i32 %183, ptr %9, align 4, !tbaa !17
  %184 = load ptr, ptr %7, align 8, !tbaa !14
  %185 = getelementptr inbounds nuw %struct.Comp, ptr %184, i32 0, i32 20
  %186 = load ptr, ptr %185, align 8, !tbaa !53
  %187 = getelementptr inbounds i8, ptr %186, i64 3
  store ptr %187, ptr %10, align 8, !tbaa !54
  %188 = load ptr, ptr %7, align 8, !tbaa !14
  %189 = getelementptr inbounds nuw %struct.Comp, ptr %188, i32 0, i32 20
  %190 = load ptr, ptr %189, align 8, !tbaa !53
  %191 = getelementptr inbounds i8, ptr %190, i64 2
  %192 = load i8, ptr %191, align 1, !tbaa !18
  %193 = zext i8 %192 to i32
  store i32 %193, ptr %11, align 4, !tbaa !17
  %194 = load ptr, ptr %7, align 8, !tbaa !14
  %195 = getelementptr inbounds nuw %struct.Comp, ptr %194, i32 0, i32 20
  %196 = load ptr, ptr %195, align 8, !tbaa !53
  %197 = getelementptr inbounds i8, ptr %196, i64 1
  %198 = call ptr @decl_item(ptr noundef %197) #9
  %199 = load ptr, ptr %7, align 8, !tbaa !14
  %200 = getelementptr inbounds nuw %struct.Comp, ptr %199, i32 0, i32 20
  store ptr %198, ptr %200, align 8, !tbaa !53
  store i32 0, ptr %15, align 4
  br label %201

201:                                              ; preds = %180, %179, %156, %119
  call void @llvm.lifetime.end.p0(i64 -1, ptr %16) #10
  %202 = load i32, ptr %15, align 4
  switch i32 %202, label %208 [
    i32 0, label %203
    i32 2, label %204
  ]

203:                                              ; preds = %201
  br label %17

204:                                              ; preds = %201
  %205 = load ptr, ptr %7, align 8, !tbaa !14
  %206 = load ptr, ptr %13, align 8, !tbaa !63
  %207 = load i32, ptr %12, align 4, !tbaa !17
  call void @fieldref(ptr dead_on_unwind writable sret(%struct.RecRef) align 4 %0, ptr noundef %205, ptr noundef %206, i32 noundef %207) #9
  store i32 1, ptr %15, align 4
  br label %208

208:                                              ; preds = %204, %201
  call void @llvm.lifetime.end.p0(i64 -1, ptr %13) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %12) #10
  ret void

209:                                              ; preds = %95
  unreachable
}

; Function Attrs: optsize
declare i32 @symb_find_name(ptr noundef, i32 noundef, ptr noundef, i8 noundef) #3

; Function Attrs: inlinehint nounwind optsize
define internal i32 @sc_number(i32 noundef %0) #2 {
  %2 = alloca i32, align 4
  store i32 %0, ptr %2, align 4, !tbaa !17
  %3 = load i32, ptr %2, align 4, !tbaa !17
  %4 = and i32 %3, -536870913
  ret i32 %4
}

; Function Attrs: nounwind optsize
define internal ptr @field(ptr noundef %0, i32 noundef %1, ptr noundef %2, i32 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca ptr, align 8
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  store ptr %0, ptr %6, align 8, !tbaa !14
  store i32 %1, ptr %7, align 4, !tbaa !17
  store ptr %2, ptr %8, align 8, !tbaa !54
  store i32 %3, ptr %9, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %10) #10
  %14 = load ptr, ptr %6, align 8, !tbaa !14
  %15 = getelementptr inbounds nuw %struct.Comp, ptr %14, i32 0, i32 3
  %16 = load ptr, ptr %15, align 8, !tbaa !19
  %17 = load ptr, ptr %8, align 8, !tbaa !54
  %18 = load i32, ptr %9, align 4, !tbaa !17
  %19 = trunc i32 %18 to i8
  %20 = call i32 @symb_find_name(ptr noundef %16, i32 noundef 0, ptr noundef %17, i8 noundef %19) #9
  store i32 %20, ptr %10, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %11) #10
  %21 = load ptr, ptr %6, align 8, !tbaa !14
  %22 = getelementptr inbounds nuw %struct.Comp, ptr %21, i32 0, i32 5
  %23 = load ptr, ptr %22, align 8, !tbaa !82
  %24 = load i32, ptr %7, align 4, !tbaa !17
  %25 = call ptr @decl_type(ptr noundef %23, i32 noundef %24) #9
  store ptr %25, ptr %11, align 8, !tbaa !63
  call void @llvm.lifetime.start.p0(i64 -1, ptr %12) #10
  store i32 0, ptr %12, align 4, !tbaa !17
  br label %26

26:                                               ; preds = %53, %4
  %27 = load i32, ptr %12, align 4, !tbaa !17
  %28 = load ptr, ptr %11, align 8, !tbaa !63
  %29 = getelementptr inbounds nuw %struct.TypeDef, ptr %28, i32 0, i32 1
  %30 = load i16, ptr %29, align 4, !tbaa !134
  %31 = zext i16 %30 to i32
  %32 = icmp ult i32 %27, %31
  br i1 %32, label %34, label %33

33:                                               ; preds = %26
  store i32 2, ptr %13, align 4
  br label %56

34:                                               ; preds = %26
  %35 = load ptr, ptr %11, align 8, !tbaa !63
  %36 = getelementptr inbounds nuw %struct.TypeDef, ptr %35, i32 0, i32 4
  %37 = load ptr, ptr %36, align 8, !tbaa !135
  %38 = load i32, ptr %12, align 4, !tbaa !17
  %39 = zext i32 %38 to i64
  %40 = getelementptr inbounds nuw %struct.Field, ptr %37, i64 %39
  %41 = getelementptr inbounds nuw %struct.Field, ptr %40, i32 0, i32 0
  %42 = load i32, ptr %41, align 4, !tbaa !136
  %43 = load i32, ptr %10, align 4, !tbaa !17
  %44 = icmp eq i32 %42, %43
  br i1 %44, label %45, label %52

45:                                               ; preds = %34
  %46 = load ptr, ptr %11, align 8, !tbaa !63
  %47 = getelementptr inbounds nuw %struct.TypeDef, ptr %46, i32 0, i32 4
  %48 = load ptr, ptr %47, align 8, !tbaa !135
  %49 = load i32, ptr %12, align 4, !tbaa !17
  %50 = zext i32 %49 to i64
  %51 = getelementptr inbounds nuw %struct.Field, ptr %48, i64 %50
  store ptr %51, ptr %5, align 8
  store i32 1, ptr %13, align 4
  br label %56

52:                                               ; preds = %34
  br label %53

53:                                               ; preds = %52
  %54 = load i32, ptr %12, align 4, !tbaa !17
  %55 = add i32 %54, 1
  store i32 %55, ptr %12, align 4, !tbaa !17
  br label %26, !llvm.loop !137

56:                                               ; preds = %45, %33
  call void @llvm.lifetime.end.p0(i64 -1, ptr %12) #10
  %57 = load i32, ptr %13, align 4
  switch i32 %57, label %60 [
    i32 2, label %58
  ]

58:                                               ; preds = %56
  %59 = load ptr, ptr %6, align 8, !tbaa !14
  call void @synerr(ptr noundef %59) #11
  unreachable

60:                                               ; preds = %56
  call void @llvm.lifetime.end.p0(i64 -1, ptr %11) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %10) #10
  %61 = load ptr, ptr %5, align 8
  ret ptr %61
}

; Function Attrs: nounwind optsize
define internal i1 @field_whole(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca i1, align 1
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8, !tbaa !14
  store ptr %1, ptr %5, align 8, !tbaa !63
  %6 = load ptr, ptr %4, align 8, !tbaa !14
  %7 = getelementptr inbounds nuw %struct.Comp, ptr %6, i32 0, i32 20
  %8 = load ptr, ptr %7, align 8, !tbaa !53
  %9 = getelementptr inbounds i8, ptr %8, i64 0
  %10 = load i8, ptr %9, align 1, !tbaa !18
  %11 = zext i8 %10 to i32
  %12 = icmp eq i32 %11, 255
  br i1 %12, label %13, label %22

13:                                               ; preds = %2
  %14 = load ptr, ptr %4, align 8, !tbaa !14
  %15 = getelementptr inbounds nuw %struct.Comp, ptr %14, i32 0, i32 20
  %16 = load ptr, ptr %15, align 8, !tbaa !53
  %17 = getelementptr inbounds i8, ptr %16, i64 1
  %18 = load i8, ptr %17, align 1, !tbaa !18
  %19 = zext i8 %18 to i32
  %20 = icmp eq i32 %19, 127
  br i1 %20, label %21, label %22

21:                                               ; preds = %13
  br label %42

22:                                               ; preds = %13, %2
  %23 = load ptr, ptr %4, align 8, !tbaa !14
  %24 = getelementptr inbounds nuw %struct.Comp, ptr %23, i32 0, i32 20
  %25 = load ptr, ptr %24, align 8, !tbaa !53
  %26 = getelementptr inbounds i8, ptr %25, i64 0
  %27 = load i8, ptr %26, align 1, !tbaa !18
  %28 = zext i8 %27 to i32
  %29 = icmp eq i32 %28, 40
  br i1 %29, label %30, label %38

30:                                               ; preds = %22
  %31 = load ptr, ptr %4, align 8, !tbaa !14
  %32 = getelementptr inbounds nuw %struct.Comp, ptr %31, i32 0, i32 20
  %33 = load ptr, ptr %32, align 8, !tbaa !53
  %34 = getelementptr inbounds i8, ptr %33, i64 1
  %35 = load i8, ptr %34, align 1, !tbaa !18
  %36 = zext i8 %35 to i32
  %37 = icmp eq i32 %36, 41
  br label %38

38:                                               ; preds = %30, %22
  %39 = phi i1 [ false, %22 ], [ %37, %30 ]
  %40 = zext i1 %39 to i64
  %41 = select i1 %39, i32 1, i32 0
  br label %42

42:                                               ; preds = %38, %21
  %43 = phi i32 [ 2, %21 ], [ %41, %38 ]
  %44 = trunc i32 %43 to i8
  %45 = load ptr, ptr %5, align 8, !tbaa !63
  store i8 %44, ptr %45, align 1, !tbaa !18
  %46 = load ptr, ptr %5, align 8, !tbaa !63
  %47 = load i8, ptr %46, align 1, !tbaa !18
  %48 = zext i8 %47 to i32
  %49 = icmp ne i32 %48, 0
  br i1 %49, label %50, label %55

50:                                               ; preds = %42
  %51 = load ptr, ptr %4, align 8, !tbaa !14
  %52 = getelementptr inbounds nuw %struct.Comp, ptr %51, i32 0, i32 20
  %53 = load ptr, ptr %52, align 8, !tbaa !53
  %54 = getelementptr inbounds i8, ptr %53, i64 2
  store ptr %54, ptr %52, align 8, !tbaa !53
  store i1 true, ptr %3, align 1
  br label %82

55:                                               ; preds = %42
  %56 = load ptr, ptr %4, align 8, !tbaa !14
  %57 = getelementptr inbounds nuw %struct.Comp, ptr %56, i32 0, i32 20
  %58 = load ptr, ptr %57, align 8, !tbaa !53
  %59 = getelementptr inbounds i8, ptr %58, i64 0
  %60 = load i8, ptr %59, align 1, !tbaa !18
  %61 = zext i8 %60 to i32
  %62 = icmp ne i32 %61, 40
  br i1 %62, label %80, label %63

63:                                               ; preds = %55
  %64 = load ptr, ptr %4, align 8, !tbaa !14
  %65 = getelementptr inbounds nuw %struct.Comp, ptr %64, i32 0, i32 45
  %66 = load i8, ptr %65, align 2, !tbaa !70
  %67 = zext i8 %66 to i32
  %68 = and i32 %67, 1
  %69 = icmp ne i32 %68, 0
  br i1 %69, label %70, label %78

70:                                               ; preds = %63
  %71 = load ptr, ptr %4, align 8, !tbaa !14
  %72 = getelementptr inbounds nuw %struct.Comp, ptr %71, i32 0, i32 20
  %73 = load ptr, ptr %72, align 8, !tbaa !53
  %74 = call ptr @decl_paren(ptr noundef %73) #9
  %75 = load i8, ptr %74, align 1, !tbaa !18
  %76 = zext i8 %75 to i32
  %77 = icmp ne i32 %76, 46
  br label %78

78:                                               ; preds = %70, %63
  %79 = phi i1 [ false, %63 ], [ %77, %70 ]
  br label %80

80:                                               ; preds = %78, %55
  %81 = phi i1 [ true, %55 ], [ %79, %78 ]
  store i1 %81, ptr %3, align 1
  br label %82

82:                                               ; preds = %80, %50
  %83 = load i1, ptr %3, align 1
  ret i1 %83
}

; Function Attrs: nounwind optsize
define internal void @field_array(ptr dead_on_unwind noalias writable sret(%struct.RecRef) align 4 %0, ptr noundef %1, i32 noundef %2, ptr noundef %3, i32 noundef %4, i8 noundef %5) #0 {
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca ptr, align 8
  %10 = alloca i32, align 4
  %11 = alloca i8, align 1
  %12 = alloca i32, align 4
  store ptr %1, ptr %7, align 8, !tbaa !14
  store i32 %2, ptr %8, align 4, !tbaa !17
  store ptr %3, ptr %9, align 8, !tbaa !63
  store i32 %4, ptr %10, align 4, !tbaa !17
  store i8 %5, ptr %11, align 1, !tbaa !18
  call void @llvm.lifetime.start.p0(i64 -1, ptr %12) #10
  %13 = load ptr, ptr %9, align 8, !tbaa !63
  %14 = load ptr, ptr %7, align 8, !tbaa !14
  %15 = getelementptr inbounds nuw %struct.Comp, ptr %14, i32 0, i32 5
  %16 = load ptr, ptr %15, align 8, !tbaa !82
  %17 = load i32, ptr %8, align 4, !tbaa !17
  %18 = call ptr @decl_type(ptr noundef %16, i32 noundef %17) #9
  %19 = getelementptr inbounds nuw %struct.TypeDef, ptr %18, i32 0, i32 4
  %20 = load ptr, ptr %19, align 8, !tbaa !135
  %21 = ptrtoaddr ptr %13 to i64
  %22 = ptrtoaddr ptr %20 to i64
  %23 = sub i64 %21, %22
  %24 = sdiv exact i64 %23, 24
  %25 = trunc i64 %24 to i32
  store i32 %25, ptr %12, align 4, !tbaa !17
  %26 = load ptr, ptr %9, align 8, !tbaa !63
  %27 = getelementptr inbounds nuw %struct.Field, ptr %26, i32 0, i32 6
  %28 = load i8, ptr %27, align 1, !tbaa !133, !range !42, !noundef !43
  %29 = trunc i8 %28 to i1
  br i1 %29, label %37, label %30

30:                                               ; preds = %6
  %31 = load i32, ptr %8, align 4, !tbaa !17
  %32 = icmp ugt i32 %31, 32767
  br i1 %32, label %33, label %37

33:                                               ; preds = %30
  %34 = load ptr, ptr %7, align 8, !tbaa !14
  %35 = getelementptr inbounds nuw %struct.Comp, ptr %34, i32 0, i32 0
  %36 = load ptr, ptr %35, align 8, !tbaa !60
  call void @fault_error(ptr noundef %36, i8 noundef 6) #12
  unreachable

37:                                               ; preds = %30, %6
  %38 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 0
  %39 = load ptr, ptr %9, align 8, !tbaa !63
  %40 = call i32 @decl_fieldtype(ptr noundef %39) #9
  store i32 %40, ptr %38, align 4, !tbaa !75
  %41 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 1
  %42 = load i32, ptr %10, align 4, !tbaa !17
  store i32 %42, ptr %41, align 4, !tbaa !100
  %43 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 2
  store i32 0, ptr %43, align 4, !tbaa !77
  %44 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 3
  store i8 1, ptr %44, align 4, !tbaa !102
  %45 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 4
  %46 = load i8, ptr %11, align 1, !tbaa !18
  store i8 %46, ptr %45, align 1, !tbaa !103
  %47 = getelementptr i8, ptr %0, i64 14
  call void @llvm.memset.p0.i64(ptr align 2 %47, i8 0, i64 2, i1 false)
  %48 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 5
  %49 = load ptr, ptr %9, align 8, !tbaa !63
  %50 = getelementptr inbounds nuw %struct.Field, ptr %49, i32 0, i32 6
  %51 = load i8, ptr %50, align 1, !tbaa !133, !range !42, !noundef !43
  %52 = trunc i8 %51 to i1
  br i1 %52, label %53, label %54

53:                                               ; preds = %37
  br label %58

54:                                               ; preds = %37
  %55 = load i32, ptr %8, align 4, !tbaa !17
  %56 = load i32, ptr %12, align 4, !tbaa !17
  %57 = call i32 @decl_fieldkey(i32 noundef %55, i32 noundef %56) #9
  br label %58

58:                                               ; preds = %54, %53
  %59 = phi i32 [ 0, %53 ], [ %57, %54 ]
  store i32 %59, ptr %48, align 4, !tbaa !104
  call void @llvm.lifetime.end.p0(i64 -1, ptr %12) #10
  ret void
}

; Function Attrs: nounwind optsize
define internal void @dyn_element(ptr noundef %0, ptr noundef %1, ptr noundef %2, i32 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca ptr, align 8
  %11 = alloca ptr, align 8
  %12 = alloca ptr, align 8
  %13 = alloca ptr, align 8
  store ptr %0, ptr %5, align 8, !tbaa !14
  store ptr %1, ptr %6, align 8, !tbaa !48
  store ptr %2, ptr %7, align 8, !tbaa !63
  store i32 %3, ptr %8, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %9) #10
  call void @llvm.lifetime.start.p0(i64 -1, ptr %10) #10
  %14 = load ptr, ptr %5, align 8, !tbaa !14
  %15 = call ptr @subscripts(ptr noundef %14, ptr noundef %9) #9
  store ptr %15, ptr %10, align 8, !tbaa !48
  call void @llvm.lifetime.start.p0(i64 -1, ptr %11) #10
  %16 = load ptr, ptr %6, align 8, !tbaa !48
  %17 = call ptr @steps_end(ptr noundef %16) #9
  store ptr %17, ptr %11, align 8, !tbaa !96
  br label %18

18:                                               ; preds = %21, %4
  %19 = load ptr, ptr %10, align 8, !tbaa !48
  %20 = icmp ne ptr %19, null
  br i1 %20, label %21, label %29

21:                                               ; preds = %18
  call void @llvm.lifetime.start.p0(i64 -1, ptr %12) #10
  %22 = load ptr, ptr %10, align 8, !tbaa !48
  %23 = getelementptr inbounds nuw %struct.Node, ptr %22, i32 0, i32 12
  %24 = load ptr, ptr %23, align 8, !tbaa !138
  store ptr %24, ptr %12, align 8, !tbaa !48
  %25 = load ptr, ptr %10, align 8, !tbaa !48
  %26 = getelementptr inbounds nuw %struct.Node, ptr %25, i32 0, i32 12
  store ptr null, ptr %26, align 8, !tbaa !138
  %27 = load ptr, ptr %10, align 8, !tbaa !48
  call void @step(ptr noundef %11, ptr noundef %27) #9
  %28 = load ptr, ptr %12, align 8, !tbaa !48
  store ptr %28, ptr %10, align 8, !tbaa !48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %12) #10
  br label %18, !llvm.loop !139

29:                                               ; preds = %18
  call void @llvm.lifetime.start.p0(i64 -1, ptr %13) #10
  %30 = load ptr, ptr %5, align 8, !tbaa !14
  %31 = call ptr @step_op(ptr noundef %30, ptr noundef %11, i8 noundef -5) #9
  store ptr %31, ptr %13, align 8, !tbaa !48
  %32 = load ptr, ptr %13, align 8, !tbaa !48
  %33 = load i32, ptr %8, align 4, !tbaa !17
  call void @comp_dword(ptr noundef %32, i32 noundef %33) #9
  %34 = load ptr, ptr %13, align 8, !tbaa !48
  %35 = load i32, ptr %9, align 4, !tbaa !17
  %36 = trunc i32 %35 to i8
  call void @comp_byte(ptr noundef %34, i8 noundef %36) #9
  %37 = load ptr, ptr %13, align 8, !tbaa !48
  %38 = load ptr, ptr %5, align 8, !tbaa !14
  %39 = getelementptr inbounds nuw %struct.Comp, ptr %38, i32 0, i32 5
  %40 = load ptr, ptr %39, align 8, !tbaa !82
  %41 = load ptr, ptr %7, align 8, !tbaa !63
  %42 = call i32 @decl_fieldtype(ptr noundef %41) #9
  %43 = call i32 @arry_et_size(ptr noundef %40, i32 noundef %42) #9
  call void @comp_dword(ptr noundef %37, i32 noundef %43) #9
  call void @llvm.lifetime.end.p0(i64 -1, ptr %13) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %11) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %10) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %9) #10
  ret void
}

; Function Attrs: nounwind optsize
define internal i32 @element(ptr noundef %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca ptr, align 8
  %10 = alloca ptr, align 8
  %11 = alloca %struct.RecRef, align 4
  %12 = alloca i64, align 8
  %13 = alloca i64, align 8
  %14 = alloca i32, align 4
  %15 = alloca ptr, align 8
  %16 = alloca ptr, align 8
  %17 = alloca %union.Cell, align 8
  %18 = alloca i64, align 8
  %19 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8, !tbaa !14
  store ptr %1, ptr %5, align 8, !tbaa !48
  store ptr %2, ptr %6, align 8, !tbaa !63
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %20 = load ptr, ptr %4, align 8, !tbaa !14
  %21 = getelementptr inbounds nuw %struct.Comp, ptr %20, i32 0, i32 20
  %22 = load ptr, ptr %21, align 8, !tbaa !53
  store ptr %22, ptr %7, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  call void @llvm.lifetime.start.p0(i64 -1, ptr %9) #10
  %23 = load ptr, ptr %4, align 8, !tbaa !14
  %24 = call ptr @subscripts(ptr noundef %23, ptr noundef %8) #9
  store ptr %24, ptr %9, align 8, !tbaa !48
  call void @llvm.lifetime.start.p0(i64 -1, ptr %10) #10
  %25 = load ptr, ptr %5, align 8, !tbaa !48
  %26 = call ptr @steps_end(ptr noundef %25) #9
  store ptr %26, ptr %10, align 8, !tbaa !96
  call void @llvm.lifetime.start.p0(i64 -1, ptr %11) #10
  %27 = load ptr, ptr %4, align 8, !tbaa !14
  %28 = load ptr, ptr %6, align 8, !tbaa !63
  call void @fieldref(ptr dead_on_unwind writable sret(%struct.RecRef) align 4 %11, ptr noundef %27, ptr noundef %28, i32 noundef 0) #9
  call void @llvm.lifetime.start.p0(i64 -1, ptr %12) #10
  store i64 0, ptr %12, align 8, !tbaa !140
  call void @llvm.lifetime.start.p0(i64 -1, ptr %13) #10
  %29 = call i32 @field_size(ptr noundef %11) #9
  %30 = zext i32 %29 to i64
  store i64 %30, ptr %13, align 8, !tbaa !140
  %31 = load i32, ptr %8, align 4, !tbaa !17
  %32 = load ptr, ptr %6, align 8, !tbaa !63
  %33 = getelementptr inbounds nuw %struct.Field, ptr %32, i32 0, i32 5
  %34 = load i8, ptr %33, align 2, !tbaa !132
  %35 = zext i8 %34 to i32
  %36 = icmp ne i32 %31, %35
  br i1 %36, label %37, label %44

37:                                               ; preds = %3
  %38 = load ptr, ptr %7, align 8, !tbaa !54
  %39 = load ptr, ptr %4, align 8, !tbaa !14
  %40 = getelementptr inbounds nuw %struct.Comp, ptr %39, i32 0, i32 20
  store ptr %38, ptr %40, align 8, !tbaa !53
  %41 = load ptr, ptr %4, align 8, !tbaa !14
  %42 = getelementptr inbounds nuw %struct.Comp, ptr %41, i32 0, i32 0
  %43 = load ptr, ptr %42, align 8, !tbaa !60
  call void @fault_error(ptr noundef %43, i8 noundef 8) #12
  unreachable

44:                                               ; preds = %3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %14) #10
  store i32 0, ptr %14, align 4, !tbaa !17
  br label %45

45:                                               ; preds = %123, %44
  %46 = load i32, ptr %14, align 4, !tbaa !17
  %47 = load i32, ptr %8, align 4, !tbaa !17
  %48 = icmp ult i32 %46, %47
  br i1 %48, label %50, label %49

49:                                               ; preds = %45
  call void @llvm.lifetime.end.p0(i64 -1, ptr %14) #10
  br label %126

50:                                               ; preds = %45
  call void @llvm.lifetime.start.p0(i64 -1, ptr %15) #10
  %51 = load ptr, ptr %9, align 8, !tbaa !48
  %52 = getelementptr inbounds nuw %struct.Node, ptr %51, i32 0, i32 12
  %53 = load ptr, ptr %52, align 8, !tbaa !138
  store ptr %53, ptr %15, align 8, !tbaa !48
  %54 = load ptr, ptr %9, align 8, !tbaa !48
  %55 = getelementptr inbounds nuw %struct.Node, ptr %54, i32 0, i32 12
  store ptr null, ptr %55, align 8, !tbaa !138
  call void @llvm.lifetime.start.p0(i64 -1, ptr %16) #10
  %56 = load ptr, ptr %4, align 8, !tbaa !14
  %57 = getelementptr inbounds nuw %struct.Comp, ptr %56, i32 0, i32 5
  %58 = load ptr, ptr %57, align 8, !tbaa !82
  %59 = load ptr, ptr %6, align 8, !tbaa !63
  %60 = load i32, ptr %14, align 4, !tbaa !17
  %61 = call ptr @decl_fielddim(ptr noundef %58, ptr noundef %59, i32 noundef %60) #9
  store ptr %61, ptr %16, align 8, !tbaa !63
  call void @llvm.lifetime.start.p0(i64 -1, ptr %17) #10
  %62 = load ptr, ptr %9, align 8, !tbaa !48
  %63 = call i8 @ast_type(ptr noundef %62) #9
  %64 = zext i8 %63 to i32
  %65 = icmp eq i32 %64, 0
  br i1 %65, label %66, label %100

66:                                               ; preds = %50
  %67 = load ptr, ptr %4, align 8, !tbaa !14
  %68 = load ptr, ptr %9, align 8, !tbaa !48
  %69 = call i1 @fold_number(ptr noundef %67, ptr noundef %68, ptr noundef %17) #9
  br i1 %69, label %70, label %100

70:                                               ; preds = %66
  call void @llvm.lifetime.start.p0(i64 -1, ptr %18) #10
  %71 = load i32, ptr %17, align 8, !tbaa !18
  %72 = sext i32 %71 to i64
  %73 = load ptr, ptr %16, align 8, !tbaa !63
  %74 = getelementptr inbounds nuw %struct.FieldDim, ptr %73, i32 0, i32 0
  %75 = load i32, ptr %74, align 4, !tbaa !141
  %76 = sext i32 %75 to i64
  %77 = sub nsw i64 %72, %76
  store i64 %77, ptr %18, align 8, !tbaa !140
  %78 = load i64, ptr %18, align 8, !tbaa !140
  %79 = icmp slt i64 %78, 0
  br i1 %79, label %87, label %80

80:                                               ; preds = %70
  %81 = load i64, ptr %18, align 8, !tbaa !140
  %82 = load ptr, ptr %16, align 8, !tbaa !63
  %83 = getelementptr inbounds nuw %struct.FieldDim, ptr %82, i32 0, i32 1
  %84 = load i32, ptr %83, align 4, !tbaa !143
  %85 = zext i32 %84 to i64
  %86 = icmp sge i64 %81, %85
  br i1 %86, label %87, label %94

87:                                               ; preds = %80, %70
  %88 = load ptr, ptr %7, align 8, !tbaa !54
  %89 = load ptr, ptr %4, align 8, !tbaa !14
  %90 = getelementptr inbounds nuw %struct.Comp, ptr %89, i32 0, i32 20
  store ptr %88, ptr %90, align 8, !tbaa !53
  %91 = load ptr, ptr %4, align 8, !tbaa !14
  %92 = getelementptr inbounds nuw %struct.Comp, ptr %91, i32 0, i32 0
  %93 = load ptr, ptr %92, align 8, !tbaa !60
  call void @fault_error(ptr noundef %93, i8 noundef 8) #12
  unreachable

94:                                               ; preds = %80
  %95 = load i64, ptr %18, align 8, !tbaa !140
  %96 = load i64, ptr %13, align 8, !tbaa !140
  %97 = mul i64 %95, %96
  %98 = load i64, ptr %12, align 8, !tbaa !140
  %99 = add i64 %98, %97
  store i64 %99, ptr %12, align 8, !tbaa !140
  call void @llvm.lifetime.end.p0(i64 -1, ptr %18) #10
  br label %115

100:                                              ; preds = %66, %50
  %101 = load ptr, ptr %9, align 8, !tbaa !48
  call void @step(ptr noundef %10, ptr noundef %101) #9
  call void @llvm.lifetime.start.p0(i64 -1, ptr %19) #10
  %102 = load ptr, ptr %4, align 8, !tbaa !14
  %103 = call ptr @step_op(ptr noundef %102, ptr noundef %10, i8 noundef -4) #9
  store ptr %103, ptr %19, align 8, !tbaa !48
  %104 = load ptr, ptr %19, align 8, !tbaa !48
  %105 = load ptr, ptr %16, align 8, !tbaa !63
  %106 = getelementptr inbounds nuw %struct.FieldDim, ptr %105, i32 0, i32 0
  %107 = load i32, ptr %106, align 4, !tbaa !141
  call void @comp_dword(ptr noundef %104, i32 noundef %107) #9
  %108 = load ptr, ptr %19, align 8, !tbaa !48
  %109 = load ptr, ptr %16, align 8, !tbaa !63
  %110 = getelementptr inbounds nuw %struct.FieldDim, ptr %109, i32 0, i32 1
  %111 = load i32, ptr %110, align 4, !tbaa !143
  call void @comp_dword(ptr noundef %108, i32 noundef %111) #9
  %112 = load ptr, ptr %19, align 8, !tbaa !48
  %113 = load i64, ptr %13, align 8, !tbaa !140
  %114 = trunc i64 %113 to i32
  call void @comp_dword(ptr noundef %112, i32 noundef %114) #9
  call void @llvm.lifetime.end.p0(i64 -1, ptr %19) #10
  br label %115

115:                                              ; preds = %100, %94
  %116 = load ptr, ptr %16, align 8, !tbaa !63
  %117 = getelementptr inbounds nuw %struct.FieldDim, ptr %116, i32 0, i32 1
  %118 = load i32, ptr %117, align 4, !tbaa !143
  %119 = zext i32 %118 to i64
  %120 = load i64, ptr %13, align 8, !tbaa !140
  %121 = mul i64 %120, %119
  store i64 %121, ptr %13, align 8, !tbaa !140
  %122 = load ptr, ptr %15, align 8, !tbaa !48
  store ptr %122, ptr %9, align 8, !tbaa !48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %17) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %16) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %15) #10
  br label %123

123:                                              ; preds = %115
  %124 = load i32, ptr %14, align 4, !tbaa !17
  %125 = add i32 %124, 1
  store i32 %125, ptr %14, align 4, !tbaa !17
  br label %45, !llvm.loop !144

126:                                              ; preds = %49
  %127 = load i64, ptr %12, align 8, !tbaa !140
  %128 = trunc i64 %127 to i32
  call void @llvm.lifetime.end.p0(i64 -1, ptr %13) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %12) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %11) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %10) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %9) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  ret i32 %128

; uselistorder directives
  uselistorder ptr %14, { 1, 2, 3, 0, 4, 5, 6 }
}

; Function Attrs: nounwind optsize
define internal void @fieldref(ptr dead_on_unwind noalias writable sret(%struct.RecRef) align 4 %0, ptr noundef %1, ptr noundef %2, i32 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  store ptr %1, ptr %5, align 8, !tbaa !14
  store ptr %2, ptr %6, align 8, !tbaa !63
  store i32 %3, ptr %7, align 4, !tbaa !17
  %8 = load ptr, ptr %6, align 8, !tbaa !63
  %9 = getelementptr inbounds nuw %struct.Field, ptr %8, i32 0, i32 2
  %10 = load i32, ptr %9, align 4, !tbaa !131
  %11 = icmp ne i32 %10, 0
  br i1 %11, label %12, label %18

12:                                               ; preds = %4
  %13 = load ptr, ptr %5, align 8, !tbaa !14
  %14 = load ptr, ptr %6, align 8, !tbaa !63
  %15 = getelementptr inbounds nuw %struct.Field, ptr %14, i32 0, i32 2
  %16 = load i32, ptr %15, align 4, !tbaa !131
  %17 = load i32, ptr %7, align 4, !tbaa !17
  call void @whole(ptr dead_on_unwind writable sret(%struct.RecRef) align 4 %0, ptr noundef %13, i32 noundef %16, i32 noundef %17) #9
  br label %34

18:                                               ; preds = %4
  %19 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 0
  %20 = load ptr, ptr %6, align 8, !tbaa !63
  %21 = getelementptr inbounds nuw %struct.Field, ptr %20, i32 0, i32 1
  %22 = load i32, ptr %21, align 4, !tbaa !145
  store i32 %22, ptr %19, align 4, !tbaa !75
  %23 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 1
  %24 = load i32, ptr %7, align 4, !tbaa !17
  store i32 %24, ptr %23, align 4, !tbaa !100
  %25 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 2
  %26 = load ptr, ptr %6, align 8, !tbaa !63
  %27 = getelementptr inbounds nuw %struct.Field, ptr %26, i32 0, i32 4
  %28 = load i16, ptr %27, align 4, !tbaa !146
  %29 = zext i16 %28 to i32
  store i32 %29, ptr %25, align 4, !tbaa !77
  %30 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 3
  store i8 0, ptr %30, align 4, !tbaa !102
  %31 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 4
  store i8 0, ptr %31, align 1, !tbaa !103
  %32 = getelementptr i8, ptr %0, i64 14
  call void @llvm.memset.p0.i64(ptr align 2 %32, i8 0, i64 2, i1 false)
  %33 = getelementptr inbounds nuw %struct.RecRef, ptr %0, i32 0, i32 5
  store i32 0, ptr %33, align 4, !tbaa !104
  br label %34

34:                                               ; preds = %18, %12
  ret void
}

; Function Attrs: optsize
declare ptr @decl_paren(ptr noundef) #3

; Function Attrs: inlinehint nounwind optsize
define internal i32 @decl_fieldtype(ptr noundef %0) #2 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !63
  %3 = load ptr, ptr %2, align 8, !tbaa !63
  %4 = getelementptr inbounds nuw %struct.Field, ptr %3, i32 0, i32 2
  %5 = load i32, ptr %4, align 4, !tbaa !131
  %6 = icmp ne i32 %5, 0
  br i1 %6, label %7, label %12

7:                                                ; preds = %1
  %8 = load ptr, ptr %2, align 8, !tbaa !63
  %9 = getelementptr inbounds nuw %struct.Field, ptr %8, i32 0, i32 2
  %10 = load i32, ptr %9, align 4, !tbaa !131
  %11 = add i32 64, %10
  br label %16

12:                                               ; preds = %1
  %13 = load ptr, ptr %2, align 8, !tbaa !63
  %14 = getelementptr inbounds nuw %struct.Field, ptr %13, i32 0, i32 1
  %15 = load i32, ptr %14, align 4, !tbaa !145
  br label %16

16:                                               ; preds = %12, %7
  %17 = phi i32 [ %11, %7 ], [ %15, %12 ]
  ret i32 %17
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr writeonly captures(none), i8, i64, i1 immarg) #6

; Function Attrs: inlinehint nounwind optsize
define internal i32 @decl_fieldkey(i32 noundef %0, i32 noundef %1) #2 {
  %3 = alloca i32, align 4
  %4 = alloca i32, align 4
  store i32 %0, ptr %3, align 4, !tbaa !17
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load i32, ptr %3, align 4, !tbaa !17
  %6 = shl i32 %5, 16
  %7 = load i32, ptr %4, align 4, !tbaa !17
  %8 = or i32 %6, %7
  ret i32 %8
}

; Function Attrs: nounwind optsize
define internal ptr @subscripts(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !14
  store ptr %1, ptr %4, align 8, !tbaa !61
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %9 = load ptr, ptr %3, align 8, !tbaa !14
  %10 = getelementptr inbounds nuw %struct.Comp, ptr %9, i32 0, i32 8
  %11 = load ptr, ptr %10, align 8, !tbaa !71
  %12 = call ptr @ast_new(ptr noundef %11, i8 noundef 4) #9
  store ptr %12, ptr %5, align 8, !tbaa !48
  %13 = load ptr, ptr %3, align 8, !tbaa !14
  %14 = load ptr, ptr %5, align 8, !tbaa !48
  call void @subs_args(ptr noundef %13, ptr noundef %14) #9
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %15 = load ptr, ptr %3, align 8, !tbaa !14
  %16 = getelementptr inbounds nuw %struct.Comp, ptr %15, i32 0, i32 20
  %17 = load ptr, ptr %16, align 8, !tbaa !53
  store ptr %17, ptr %6, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  store i32 0, ptr %7, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  %18 = load ptr, ptr %5, align 8, !tbaa !48
  %19 = getelementptr inbounds nuw %struct.Node, ptr %18, i32 0, i32 11
  %20 = load ptr, ptr %19, align 8, !tbaa !81
  store ptr %20, ptr %8, align 8, !tbaa !48
  br label %21

21:                                               ; preds = %36, %2
  %22 = load ptr, ptr %8, align 8, !tbaa !48
  %23 = icmp ne ptr %22, null
  br i1 %23, label %25, label %24

24:                                               ; preds = %21
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  br label %42

25:                                               ; preds = %21
  %26 = load ptr, ptr %3, align 8, !tbaa !14
  %27 = load ptr, ptr %8, align 8, !tbaa !48
  call void @sema_tree(ptr noundef %26, ptr noundef %27) #9
  %28 = load ptr, ptr %8, align 8, !tbaa !48
  %29 = call i8 @ast_type(ptr noundef %28) #9
  %30 = zext i8 %29 to i32
  %31 = and i32 %30, 64
  %32 = icmp ne i32 %31, 0
  br i1 %32, label %33, label %35

33:                                               ; preds = %25
  %34 = load ptr, ptr %3, align 8, !tbaa !14
  call void @mismatch(ptr noundef %34) #11
  unreachable

35:                                               ; preds = %25
  br label %36

36:                                               ; preds = %35
  %37 = load ptr, ptr %8, align 8, !tbaa !48
  %38 = getelementptr inbounds nuw %struct.Node, ptr %37, i32 0, i32 12
  %39 = load ptr, ptr %38, align 8, !tbaa !138
  store ptr %39, ptr %8, align 8, !tbaa !48
  %40 = load i32, ptr %7, align 4, !tbaa !17
  %41 = add i32 %40, 1
  store i32 %41, ptr %7, align 4, !tbaa !17
  br label %21, !llvm.loop !147

42:                                               ; preds = %24
  %43 = load ptr, ptr %6, align 8, !tbaa !54
  %44 = load ptr, ptr %3, align 8, !tbaa !14
  %45 = getelementptr inbounds nuw %struct.Comp, ptr %44, i32 0, i32 20
  store ptr %43, ptr %45, align 8, !tbaa !53
  %46 = load i32, ptr %7, align 4, !tbaa !17
  %47 = load ptr, ptr %4, align 8, !tbaa !61
  store i32 %46, ptr %47, align 4, !tbaa !17
  %48 = load ptr, ptr %5, align 8, !tbaa !48
  %49 = getelementptr inbounds nuw %struct.Node, ptr %48, i32 0, i32 11
  %50 = load ptr, ptr %49, align 8, !tbaa !81
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  ret ptr %50

; uselistorder directives
  uselistorder ptr %8, { 1, 2, 3, 4, 0, 5, 6, 7 }
}

; Function Attrs: nounwind optsize
define internal ptr @steps_end(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  %3 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !48
  call void @llvm.lifetime.start.p0(i64 -1, ptr %3) #10
  %4 = load ptr, ptr %2, align 8, !tbaa !48
  %5 = getelementptr inbounds nuw %struct.Node, ptr %4, i32 0, i32 10
  store ptr %5, ptr %3, align 8, !tbaa !96
  br label %6

6:                                                ; preds = %10, %1
  %7 = load ptr, ptr %3, align 8, !tbaa !96
  %8 = load ptr, ptr %7, align 8, !tbaa !48
  %9 = icmp ne ptr %8, null
  br i1 %9, label %10, label %14

10:                                               ; preds = %6
  %11 = load ptr, ptr %3, align 8, !tbaa !96
  %12 = load ptr, ptr %11, align 8, !tbaa !48
  %13 = getelementptr inbounds nuw %struct.Node, ptr %12, i32 0, i32 12
  store ptr %13, ptr %3, align 8, !tbaa !96
  br label %6, !llvm.loop !148

14:                                               ; preds = %6
  %15 = load ptr, ptr %3, align 8, !tbaa !96
  call void @llvm.lifetime.end.p0(i64 -1, ptr %3) #10
  ret ptr %15
}

; Function Attrs: nounwind optsize
define internal void @step(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !149
  store ptr %1, ptr %4, align 8, !tbaa !48
  %5 = load ptr, ptr %4, align 8, !tbaa !48
  %6 = load ptr, ptr %3, align 8, !tbaa !149
  %7 = load ptr, ptr %6, align 8, !tbaa !96
  store ptr %5, ptr %7, align 8, !tbaa !48
  %8 = load ptr, ptr %4, align 8, !tbaa !48
  %9 = getelementptr inbounds nuw %struct.Node, ptr %8, i32 0, i32 12
  %10 = load ptr, ptr %3, align 8, !tbaa !149
  store ptr %9, ptr %10, align 8, !tbaa !96
  ret void
}

; Function Attrs: nounwind optsize
define internal ptr @step_op(ptr noundef %0, ptr noundef %1, i8 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i8, align 1
  %7 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8, !tbaa !14
  store ptr %1, ptr %5, align 8, !tbaa !149
  store i8 %2, ptr %6, align 1, !tbaa !18
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  %8 = load ptr, ptr %4, align 8, !tbaa !14
  %9 = getelementptr inbounds nuw %struct.Comp, ptr %8, i32 0, i32 8
  %10 = load ptr, ptr %9, align 8, !tbaa !71
  %11 = call ptr @ast_new(ptr noundef %10, i8 noundef 17) #9
  store ptr %11, ptr %7, align 8, !tbaa !48
  %12 = load i8, ptr %6, align 1, !tbaa !18
  %13 = load ptr, ptr %7, align 8, !tbaa !48
  %14 = getelementptr inbounds nuw %struct.Node, ptr %13, i32 0, i32 3
  store i8 %12, ptr %14, align 1, !tbaa !79
  %15 = load ptr, ptr %5, align 8, !tbaa !149
  %16 = load ptr, ptr %7, align 8, !tbaa !48
  call void @step(ptr noundef %15, ptr noundef %16) #9
  %17 = load ptr, ptr %7, align 8, !tbaa !48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  ret ptr %17
}

; Function Attrs: optsize
declare void @comp_dword(ptr noundef, i32 noundef) #3

; Function Attrs: optsize
declare void @comp_byte(ptr noundef, i8 noundef) #3

; Function Attrs: inlinehint nounwind optsize
define internal i32 @arry_et_size(ptr noundef %0, i32 noundef %1) #2 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  store ptr %0, ptr %4, align 8, !tbaa !63
  store i32 %1, ptr %5, align 4, !tbaa !17
  %6 = load i32, ptr %5, align 4, !tbaa !17
  switch i32 %6, label %11 [
    i32 4, label %7
    i32 6, label %8
    i32 7, label %9
    i32 5, label %10
  ]

7:                                                ; preds = %2
  store i32 8, ptr %3, align 4
  br label %24

8:                                                ; preds = %2
  store i32 2, ptr %3, align 4
  br label %24

9:                                                ; preds = %2
  store i32 1, ptr %3, align 4
  br label %24

10:                                               ; preds = %2
  store i32 6, ptr %3, align 4
  br label %24

11:                                               ; preds = %2
  %12 = load i32, ptr %5, align 4, !tbaa !17
  %13 = icmp uge i32 %12, 64
  br i1 %13, label %14, label %21

14:                                               ; preds = %11
  %15 = load ptr, ptr %4, align 8, !tbaa !63
  %16 = load i32, ptr %5, align 4, !tbaa !17
  %17 = sub i32 %16, 64
  %18 = call ptr @decl_type(ptr noundef %15, i32 noundef %17) #9
  %19 = getelementptr inbounds nuw %struct.TypeDef, ptr %18, i32 0, i32 2
  %20 = load i32, ptr %19, align 8, !tbaa !101
  br label %22

21:                                               ; preds = %11
  br label %22

22:                                               ; preds = %21, %14
  %23 = phi i32 [ %20, %14 ], [ 4, %21 ]
  store i32 %23, ptr %3, align 4
  br label %24

24:                                               ; preds = %22, %10, %9, %8, %7
  %25 = load i32, ptr %3, align 4
  ret i32 %25
}

; Function Attrs: nounwind optsize
define internal void @subs_args(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i8, align 1
  store ptr %0, ptr %3, align 8, !tbaa !14
  store ptr %1, ptr %4, align 8, !tbaa !48
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %6 = load ptr, ptr %3, align 8, !tbaa !14
  %7 = getelementptr inbounds nuw %struct.Comp, ptr %6, i32 0, i32 45
  %8 = load i8, ptr %7, align 2, !tbaa !70
  store i8 %8, ptr %5, align 1, !tbaa !18
  %9 = load ptr, ptr %3, align 8, !tbaa !14
  %10 = getelementptr inbounds nuw %struct.Comp, ptr %9, i32 0, i32 45
  store i8 0, ptr %10, align 2, !tbaa !70
  %11 = load ptr, ptr %3, align 8, !tbaa !14
  %12 = load ptr, ptr %4, align 8, !tbaa !48
  call void @expr_args(ptr noundef %11, ptr noundef %12) #9
  %13 = load i8, ptr %5, align 1, !tbaa !18
  %14 = load ptr, ptr %3, align 8, !tbaa !14
  %15 = getelementptr inbounds nuw %struct.Comp, ptr %14, i32 0, i32 45
  store i8 %13, ptr %15, align 2, !tbaa !70
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  ret void
}

; Function Attrs: optsize
declare void @sema_tree(ptr noundef, ptr noundef) #3

; Function Attrs: optsize
declare i8 @ast_type(ptr noundef) #3

; Function Attrs: optsize
declare void @expr_args(ptr noundef, ptr noundef) #3

; Function Attrs: inlinehint nounwind optsize
define internal ptr @decl_fielddim(ptr noundef %0, ptr noundef %1, i32 noundef %2) #2 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  store ptr %0, ptr %4, align 8, !tbaa !63
  store ptr %1, ptr %5, align 8, !tbaa !63
  store i32 %2, ptr %6, align 4, !tbaa !17
  %7 = load ptr, ptr %4, align 8, !tbaa !63
  %8 = getelementptr inbounds nuw %struct.Decl, ptr %7, i32 0, i32 22
  %9 = load ptr, ptr %8, align 8, !tbaa !152
  %10 = load ptr, ptr %5, align 8, !tbaa !63
  %11 = getelementptr inbounds nuw %struct.Field, ptr %10, i32 0, i32 7
  %12 = load i16, ptr %11, align 4, !tbaa !154
  %13 = zext i16 %12 to i32
  %14 = load i32, ptr %6, align 4, !tbaa !17
  %15 = add i32 %13, %14
  %16 = zext i32 %15 to i64
  %17 = getelementptr inbounds nuw %struct.FieldDim, ptr %9, i64 %16
  ret ptr %17
}

; Function Attrs: optsize
declare i1 @fold_number(ptr noundef, ptr noundef, ptr noundef) #3

; Function Attrs: optsize
declare i8 @comp_peek(ptr noundef) #3

; Function Attrs: nounwind optsize willreturn memory(read)
declare ptr @memchr(ptr noundef, i32 noundef, i64 noundef) #7

; Function Attrs: optsize
declare i16 @comp_fix(ptr noundef, i32 noundef, i1 noundef) #3

; Function Attrs: inlinehint nounwind optsize
define internal ptr @btab_at(ptr noundef %0, i32 noundef %1) #2 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !63
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !63
  %6 = getelementptr inbounds nuw %struct.BTab, ptr %5, i32 0, i32 0
  %7 = load ptr, ptr %6, align 8, !tbaa !155
  %8 = load i32, ptr %4, align 4, !tbaa !17
  %9 = lshr i32 %8, 10
  %10 = zext i32 %9 to i64
  %11 = getelementptr inbounds nuw ptr, ptr %7, i64 %10
  %12 = load ptr, ptr %11, align 8, !tbaa !54
  %13 = load i32, ptr %4, align 4, !tbaa !17
  %14 = and i32 %13, 1023
  %15 = zext i32 %14 to i64
  %16 = load ptr, ptr %3, align 8, !tbaa !63
  %17 = getelementptr inbounds nuw %struct.BTab, ptr %16, i32 0, i32 4
  %18 = load i32, ptr %17, align 4, !tbaa !156
  %19 = zext i32 %18 to i64
  %20 = mul i64 %15, %19
  %21 = getelementptr inbounds nuw i8, ptr %12, i64 %20
  ret ptr %21
}

; Function Attrs: optsize
declare i8 @comp_next(ptr noundef) #3

; Function Attrs: optsize
declare i1 @comp_param(ptr noundef, i32 noundef, i8 noundef, ptr noundef) #3

; Function Attrs: inlinehint nounwind optsize
define internal i1 @loc_is_ref(i64 %0) #2 {
  %2 = alloca %struct.Loc, align 4
  %3 = getelementptr inbounds nuw %struct.Loc, ptr %2, i32 0, i32 0
  %4 = trunc i64 %0 to i32
  store i32 %4, ptr %3, align 4
  %5 = getelementptr inbounds nuw %struct.Loc, ptr %2, i32 0, i32 0
  %6 = load i32, ptr %5, align 4, !tbaa !157
  %7 = and i32 %6, -2147483644
  %8 = icmp eq i32 %7, -2147483644
  ret i1 %8
}

; Function Attrs: inlinehint nounwind optsize
define internal ptr @symb_loc(ptr noundef %0, i32 noundef %1) #2 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !47
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !47
  %6 = getelementptr inbounds nuw %struct.Symb, ptr %5, i32 0, i32 1
  %7 = getelementptr inbounds nuw %struct.Table, ptr %6, i32 0, i32 9
  %8 = getelementptr inbounds [6 x i32], ptr %7, i64 0, i64 4
  %9 = load i32, ptr %8, align 4, !tbaa !17
  %10 = call ptr @at(i32 noundef %9) #9
  %11 = load i32, ptr %4, align 4, !tbaa !17
  %12 = zext i32 %11 to i64
  %13 = getelementptr inbounds nuw %struct.Loc, ptr %10, i64 %12
  ret ptr %13
}

; Function Attrs: optsize
declare void @comp_need(ptr noundef, i8 noundef) #3

; Function Attrs: nounwind optsize
define internal ptr @resplace(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !14
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !14
  %6 = getelementptr inbounds nuw %struct.Comp, ptr %5, i32 0, i32 3
  %7 = load ptr, ptr %6, align 8, !tbaa !19
  %8 = load i32, ptr %4, align 4, !tbaa !17
  %9 = call i1 @symb_is_record(ptr noundef %7, i32 noundef %8) #9
  br i1 %9, label %10, label %14

10:                                               ; preds = %2
  %11 = load ptr, ptr %3, align 8, !tbaa !14
  %12 = load i32, ptr %4, align 4, !tbaa !17
  %13 = call ptr @ref_recplace(ptr noundef %11, i32 noundef %12) #9
  br label %18

14:                                               ; preds = %2
  %15 = load ptr, ptr %3, align 8, !tbaa !14
  %16 = load i32, ptr %4, align 4, !tbaa !17
  %17 = call ptr @ref_cell(ptr noundef %15, i32 noundef %16) #9
  br label %18

18:                                               ; preds = %14, %10
  %19 = phi ptr [ %13, %10 ], [ %17, %14 ]
  ret ptr %19
}

; Function Attrs: inlinehint nounwind optsize
define internal i1 @symb_is_record(ptr noundef %0, i32 noundef %1) #2 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !47
  store i32 %1, ptr %4, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %6 = load ptr, ptr %3, align 8, !tbaa !47
  %7 = load i32, ptr %4, align 4, !tbaa !17
  %8 = call ptr @symb_var(ptr noundef %6, i32 noundef %7) #9
  store ptr %8, ptr %5, align 8, !tbaa !63
  %9 = load ptr, ptr %5, align 8, !tbaa !63
  %10 = getelementptr inbounds nuw %struct.Var, ptr %9, i32 0, i32 1
  %11 = load i32, ptr %10, align 1, !tbaa !78
  %12 = icmp uge i32 %11, 64
  br i1 %12, label %13, label %20

13:                                               ; preds = %2
  %14 = load ptr, ptr %5, align 8, !tbaa !63
  %15 = getelementptr inbounds nuw %struct.Var, ptr %14, i32 0, i32 3
  %16 = load i8, ptr %15, align 1, !tbaa !76
  %17 = zext i8 %16 to i32
  %18 = and i32 %17, 131
  %19 = icmp eq i32 %18, 129
  br label %20

20:                                               ; preds = %13, %2
  %21 = phi i1 [ false, %2 ], [ %19, %13 ]
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  ret i1 %21
}

; Function Attrs: optsize
declare i32 @comp_hidden(ptr noundef, i8 noundef, i8 noundef, i32 noundef) #3

; Function Attrs: nounwind optsize
define internal ptr @arg(ptr noundef %0, i32 noundef %1, i1 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i8, align 1
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  %11 = alloca ptr, align 8
  %12 = alloca ptr, align 8
  %13 = alloca i32, align 4
  %14 = alloca ptr, align 8
  %15 = alloca i32, align 4
  %16 = alloca ptr, align 8
  %17 = alloca ptr, align 8
  %18 = alloca i32, align 4
  store ptr %0, ptr %5, align 8, !tbaa !14
  store i32 %1, ptr %6, align 4, !tbaa !17
  %19 = zext i1 %2 to i8
  store i8 %19, ptr %7, align 1, !tbaa !56
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  %20 = load ptr, ptr %5, align 8, !tbaa !14
  %21 = getelementptr inbounds nuw %struct.Comp, ptr %20, i32 0, i32 3
  %22 = load ptr, ptr %21, align 8, !tbaa !19
  %23 = load i32, ptr %6, align 4, !tbaa !17
  %24 = call ptr @symb_var(ptr noundef %22, i32 noundef %23) #9
  store ptr %24, ptr %8, align 8, !tbaa !63
  %25 = load ptr, ptr %5, align 8, !tbaa !14
  %26 = getelementptr inbounds nuw %struct.Comp, ptr %25, i32 0, i32 3
  %27 = load ptr, ptr %26, align 8, !tbaa !19
  %28 = load i32, ptr %6, align 4, !tbaa !17
  %29 = call i1 @symb_is_record(ptr noundef %27, i32 noundef %28) #9
  br i1 %29, label %30, label %34

30:                                               ; preds = %3
  %31 = load ptr, ptr %5, align 8, !tbaa !14
  %32 = load i32, ptr %6, align 4, !tbaa !17
  %33 = call ptr @recarg(ptr noundef %31, i32 noundef %32) #9
  store ptr %33, ptr %4, align 8
  store i32 1, ptr %9, align 4
  br label %217

34:                                               ; preds = %3
  %35 = load ptr, ptr %8, align 8, !tbaa !63
  %36 = getelementptr inbounds nuw %struct.Var, ptr %35, i32 0, i32 3
  %37 = load i8, ptr %36, align 1, !tbaa !76
  %38 = zext i8 %37 to i32
  %39 = and i32 %38, 128
  %40 = icmp ne i32 %39, 0
  br i1 %40, label %41, label %45

41:                                               ; preds = %34
  %42 = load ptr, ptr %5, align 8, !tbaa !14
  %43 = load i32, ptr %6, align 4, !tbaa !17
  %44 = call ptr @arrayarg(ptr noundef %42, i32 noundef %43) #9
  store ptr %44, ptr %4, align 8
  store i32 1, ptr %9, align 4
  br label %217

45:                                               ; preds = %34
  %46 = load i8, ptr %7, align 1, !tbaa !56, !range !42, !noundef !43
  %47 = trunc i8 %46 to i1
  br i1 %47, label %211, label %48

48:                                               ; preds = %45
  %49 = load ptr, ptr %5, align 8, !tbaa !14
  %50 = call i8 @comp_cur(ptr noundef %49) #9
  %51 = zext i8 %50 to i32
  %52 = icmp eq i32 %51, 1
  br i1 %52, label %53, label %211

53:                                               ; preds = %48
  call void @llvm.lifetime.start.p0(i64 -1, ptr %10) #10
  %54 = load ptr, ptr %5, align 8, !tbaa !14
  %55 = getelementptr inbounds nuw %struct.Comp, ptr %54, i32 0, i32 20
  %56 = load ptr, ptr %55, align 8, !tbaa !53
  %57 = call i32 @comp_nameof(ptr noundef %56) #9
  store i32 %57, ptr %10, align 4, !tbaa !17
  %58 = load ptr, ptr %5, align 8, !tbaa !14
  %59 = getelementptr inbounds nuw %struct.Comp, ptr %58, i32 0, i32 3
  %60 = load ptr, ptr %59, align 8, !tbaa !19
  %61 = load i32, ptr %10, align 4, !tbaa !17
  %62 = call ptr @symb_name(ptr noundef %60, i32 noundef %61) #9
  %63 = getelementptr inbounds nuw %struct.Name, ptr %62, i32 0, i32 3
  %64 = load i8, ptr %63, align 1, !tbaa !66
  %65 = zext i8 %64 to i32
  %66 = and i32 %65, 14
  %67 = icmp ne i32 %66, 0
  br i1 %67, label %207, label %68

68:                                               ; preds = %53
  %69 = load ptr, ptr %5, align 8, !tbaa !14
  %70 = getelementptr inbounds nuw %struct.Comp, ptr %69, i32 0, i32 4
  %71 = load ptr, ptr %70, align 8, !tbaa !46
  %72 = load i32, ptr %10, align 4, !tbaa !17
  %73 = call i1 @scop_con(ptr noundef %71, i32 noundef %72) #9
  br i1 %73, label %207, label %74

74:                                               ; preds = %68
  call void @llvm.lifetime.start.p0(i64 -1, ptr %11) #10
  %75 = load ptr, ptr %5, align 8, !tbaa !14
  %76 = getelementptr inbounds nuw %struct.Comp, ptr %75, i32 0, i32 20
  %77 = load ptr, ptr %76, align 8, !tbaa !53
  store ptr %77, ptr %11, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %12) #10
  %78 = load ptr, ptr %11, align 8, !tbaa !54
  %79 = call ptr @comp_skipname(ptr noundef %78) #9
  store ptr %79, ptr %12, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %13) #10
  %80 = load ptr, ptr %5, align 8, !tbaa !14
  %81 = getelementptr inbounds nuw %struct.Comp, ptr %80, i32 0, i32 3
  %82 = load ptr, ptr %81, align 8, !tbaa !19
  %83 = load i32, ptr %6, align 4, !tbaa !17
  %84 = call ptr @symb_var(ptr noundef %82, i32 noundef %83) #9
  %85 = getelementptr inbounds nuw %struct.Var, ptr %84, i32 0, i32 1
  %86 = load i32, ptr %85, align 1, !tbaa !78
  store i32 %86, ptr %13, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %14) #10
  %87 = load ptr, ptr %5, align 8, !tbaa !14
  %88 = call ptr @ref_record(ptr noundef %87) #9
  store ptr %88, ptr %14, align 8, !tbaa !48
  %89 = load ptr, ptr %14, align 8, !tbaa !48
  %90 = icmp ne ptr %89, null
  br i1 %90, label %91, label %102

91:                                               ; preds = %74
  %92 = load ptr, ptr %5, align 8, !tbaa !14
  %93 = call i8 @comp_cur(ptr noundef %92) #9
  %94 = call i1 @aend(i8 noundef %93) #9
  br i1 %94, label %95, label %101

95:                                               ; preds = %91
  %96 = load ptr, ptr %5, align 8, !tbaa !14
  %97 = load ptr, ptr %14, align 8, !tbaa !48
  %98 = load i32, ptr %6, align 4, !tbaa !17
  %99 = load ptr, ptr %11, align 8, !tbaa !54
  %100 = call ptr @fieldarg(ptr noundef %96, ptr noundef %97, i32 noundef %98, ptr noundef %99) #9
  store ptr %100, ptr %4, align 8
  store i32 1, ptr %9, align 4
  br label %204

101:                                              ; preds = %91
  br label %163

102:                                              ; preds = %74
  %103 = load ptr, ptr %12, align 8, !tbaa !54
  %104 = load i8, ptr %103, align 1, !tbaa !18
  %105 = zext i8 %104 to i32
  %106 = icmp eq i32 %105, 40
  br i1 %106, label %107, label %162

107:                                              ; preds = %102
  call void @llvm.lifetime.start.p0(i64 -1, ptr %15) #10
  %108 = load ptr, ptr %5, align 8, !tbaa !14
  %109 = call i32 @comp_var(ptr noundef %108, i8 noundef 0, i32 noundef 0) #9
  store i32 %109, ptr %15, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %16) #10
  %110 = load ptr, ptr %5, align 8, !tbaa !14
  %111 = getelementptr inbounds nuw %struct.Comp, ptr %110, i32 0, i32 3
  %112 = load ptr, ptr %111, align 8, !tbaa !19
  %113 = load i32, ptr %15, align 4, !tbaa !17
  %114 = call ptr @symb_var(ptr noundef %112, i32 noundef %113) #9
  store ptr %114, ptr %16, align 8, !tbaa !63
  %115 = load ptr, ptr %16, align 8, !tbaa !63
  %116 = getelementptr inbounds nuw %struct.Var, ptr %115, i32 0, i32 3
  %117 = load i8, ptr %116, align 1, !tbaa !76
  %118 = zext i8 %117 to i32
  %119 = and i32 %118, 128
  %120 = icmp ne i32 %119, 0
  br i1 %120, label %121, label %158

121:                                              ; preds = %107
  %122 = load ptr, ptr %5, align 8, !tbaa !14
  %123 = load i32, ptr %15, align 4, !tbaa !17
  %124 = call i16 @comp_fix(ptr noundef %122, i32 noundef %123, i1 noundef true) #9
  %125 = icmp ne i16 %124, 0
  br i1 %125, label %158, label %126

126:                                              ; preds = %121
  %127 = load ptr, ptr %16, align 8, !tbaa !63
  %128 = getelementptr inbounds nuw %struct.Var, ptr %127, i32 0, i32 1
  %129 = load i32, ptr %128, align 1, !tbaa !78
  %130 = load i32, ptr %13, align 4, !tbaa !17
  %131 = icmp eq i32 %129, %130
  br i1 %131, label %132, label %158

132:                                              ; preds = %126
  call void @llvm.lifetime.start.p0(i64 -1, ptr %17) #10
  %133 = load ptr, ptr %5, align 8, !tbaa !14
  %134 = load i32, ptr %15, align 4, !tbaa !17
  %135 = call ptr @place(ptr noundef %133, i8 noundef -101, i32 noundef %134) #9
  store ptr %135, ptr %17, align 8, !tbaa !48
  %136 = load ptr, ptr %5, align 8, !tbaa !14
  %137 = call i8 @comp_cur(ptr noundef %136) #9
  %138 = call i1 @aend(i8 noundef %137) #9
  br i1 %138, label %139, label %154

139:                                              ; preds = %132
  %140 = load ptr, ptr %5, align 8, !tbaa !14
  %141 = load i32, ptr %13, align 4, !tbaa !17
  %142 = icmp eq i32 %141, 6
  br i1 %142, label %146, label %143

143:                                              ; preds = %139
  %144 = load i32, ptr %13, align 4, !tbaa !17
  %145 = icmp eq i32 %144, 7
  br label %146

146:                                              ; preds = %143, %139
  %147 = phi i1 [ true, %139 ], [ %145, %143 ]
  %148 = zext i1 %147 to i64
  %149 = select i1 %147, i32 4, i32 2
  %150 = trunc i32 %149 to i8
  %151 = load ptr, ptr %17, align 8, !tbaa !48
  %152 = load i32, ptr %6, align 4, !tbaa !17
  %153 = call ptr @argnode(ptr noundef %140, i8 noundef %150, ptr noundef %151, i32 noundef %152) #9
  store ptr %153, ptr %4, align 8
  store i32 1, ptr %9, align 4
  br label %155

154:                                              ; preds = %132
  store i32 0, ptr %9, align 4
  br label %155

155:                                              ; preds = %154, %146
  call void @llvm.lifetime.end.p0(i64 -1, ptr %17) #10
  %156 = load i32, ptr %9, align 4
  switch i32 %156, label %159 [
    i32 0, label %157
  ]

157:                                              ; preds = %155
  br label %158

158:                                              ; preds = %157, %126, %121, %107
  store i32 0, ptr %9, align 4
  br label %159

159:                                              ; preds = %158, %155
  call void @llvm.lifetime.end.p0(i64 -1, ptr %16) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %15) #10
  %160 = load i32, ptr %9, align 4
  switch i32 %160, label %204 [
    i32 0, label %161
  ]

161:                                              ; preds = %159
  br label %162

162:                                              ; preds = %161, %102
  br label %163

163:                                              ; preds = %162, %101
  %164 = load ptr, ptr %11, align 8, !tbaa !54
  %165 = load ptr, ptr %5, align 8, !tbaa !14
  %166 = getelementptr inbounds nuw %struct.Comp, ptr %165, i32 0, i32 20
  store ptr %164, ptr %166, align 8, !tbaa !53
  %167 = load ptr, ptr %12, align 8, !tbaa !54
  %168 = load i8, ptr %167, align 1, !tbaa !18
  %169 = call i1 @aend(i8 noundef %168) #9
  br i1 %169, label %170, label %203

170:                                              ; preds = %163
  call void @llvm.lifetime.start.p0(i64 -1, ptr %18) #10
  %171 = load ptr, ptr %5, align 8, !tbaa !14
  %172 = call i32 @comp_var(ptr noundef %171, i8 noundef 0, i32 noundef 0) #9
  store i32 %172, ptr %18, align 4, !tbaa !17
  %173 = load ptr, ptr %5, align 8, !tbaa !14
  %174 = load i32, ptr %18, align 4, !tbaa !17
  %175 = load i32, ptr %6, align 4, !tbaa !17
  %176 = load ptr, ptr %11, align 8, !tbaa !54
  call void @ptm(ptr noundef %173, i32 noundef %174, i32 noundef %175, ptr noundef %176) #9
  %177 = load ptr, ptr %5, align 8, !tbaa !14
  %178 = getelementptr inbounds nuw %struct.Comp, ptr %177, i32 0, i32 4
  %179 = load ptr, ptr %178, align 8, !tbaa !46
  %180 = load ptr, ptr %5, align 8, !tbaa !14
  %181 = getelementptr inbounds nuw %struct.Comp, ptr %180, i32 0, i32 3
  %182 = load ptr, ptr %181, align 8, !tbaa !19
  %183 = load i32, ptr %18, align 4, !tbaa !17
  %184 = call ptr @symb_var(ptr noundef %182, i32 noundef %183) #9
  %185 = getelementptr inbounds nuw %struct.Var, ptr %184, i32 0, i32 2
  %186 = load i32, ptr %185, align 1, !tbaa !44
  %187 = call i16 @scop_fix(ptr noundef %179, i32 noundef %186, i1 noundef false) #9
  %188 = icmp ne i16 %187, 0
  br i1 %188, label %196, label %189

189:                                              ; preds = %170
  %190 = load ptr, ptr %5, align 8, !tbaa !14
  %191 = load ptr, ptr %5, align 8, !tbaa !14
  %192 = load i32, ptr %18, align 4, !tbaa !17
  %193 = call ptr @ref_cell(ptr noundef %191, i32 noundef %192) #9
  %194 = load i32, ptr %6, align 4, !tbaa !17
  %195 = call ptr @argnode(ptr noundef %190, i8 noundef 1, ptr noundef %193, i32 noundef %194) #9
  store ptr %195, ptr %4, align 8
  store i32 1, ptr %9, align 4
  br label %200

196:                                              ; preds = %170
  %197 = load ptr, ptr %11, align 8, !tbaa !54
  %198 = load ptr, ptr %5, align 8, !tbaa !14
  %199 = getelementptr inbounds nuw %struct.Comp, ptr %198, i32 0, i32 20
  store ptr %197, ptr %199, align 8, !tbaa !53
  store i32 0, ptr %9, align 4
  br label %200

200:                                              ; preds = %196, %189
  call void @llvm.lifetime.end.p0(i64 -1, ptr %18) #10
  %201 = load i32, ptr %9, align 4
  switch i32 %201, label %204 [
    i32 0, label %202
  ]

202:                                              ; preds = %200
  br label %203

203:                                              ; preds = %202, %163
  store i32 0, ptr %9, align 4
  br label %204

204:                                              ; preds = %203, %200, %159, %95
  call void @llvm.lifetime.end.p0(i64 -1, ptr %14) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %13) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %12) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %11) #10
  %205 = load i32, ptr %9, align 4
  switch i32 %205, label %208 [
    i32 0, label %206
  ]

206:                                              ; preds = %204
  br label %207

207:                                              ; preds = %206, %68, %53
  store i32 0, ptr %9, align 4
  br label %208

208:                                              ; preds = %207, %204
  call void @llvm.lifetime.end.p0(i64 -1, ptr %10) #10
  %209 = load i32, ptr %9, align 4
  switch i32 %209, label %217 [
    i32 0, label %210
  ]

210:                                              ; preds = %208
  br label %211

211:                                              ; preds = %210, %48, %45
  %212 = load ptr, ptr %5, align 8, !tbaa !14
  %213 = load ptr, ptr %5, align 8, !tbaa !14
  %214 = call ptr @expr_arg(ptr noundef %213) #9
  %215 = load i32, ptr %6, align 4, !tbaa !17
  %216 = call ptr @argnode(ptr noundef %212, i8 noundef 0, ptr noundef %214, i32 noundef %215) #9
  store ptr %216, ptr %4, align 8
  store i32 1, ptr %9, align 4
  br label %217

217:                                              ; preds = %211, %208, %41, %30
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  %218 = load ptr, ptr %4, align 8
  ret ptr %218
}

; Function Attrs: nounwind optsize
define internal ptr @recarg(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !14
  store i32 %1, ptr %4, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %5) #10
  %7 = load ptr, ptr %3, align 8, !tbaa !14
  %8 = getelementptr inbounds nuw %struct.Comp, ptr %7, i32 0, i32 20
  %9 = load ptr, ptr %8, align 8, !tbaa !53
  store ptr %9, ptr %5, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %10 = load ptr, ptr %3, align 8, !tbaa !14
  %11 = call i8 @comp_cur(ptr noundef %10) #9
  %12 = zext i8 %11 to i32
  %13 = icmp eq i32 %12, 1
  br i1 %13, label %14, label %17

14:                                               ; preds = %2
  %15 = load ptr, ptr %3, align 8, !tbaa !14
  %16 = call ptr @ref_record(ptr noundef %15) #9
  br label %18

17:                                               ; preds = %2
  br label %18

18:                                               ; preds = %17, %14
  %19 = phi ptr [ %16, %14 ], [ null, %17 ]
  store ptr %19, ptr %6, align 8, !tbaa !48
  %20 = load ptr, ptr %6, align 8, !tbaa !48
  %21 = icmp eq ptr %20, null
  br i1 %21, label %26, label %22

22:                                               ; preds = %18
  %23 = load ptr, ptr %3, align 8, !tbaa !14
  %24 = call i8 @comp_cur(ptr noundef %23) #9
  %25 = call i1 @aend(i8 noundef %24) #9
  br i1 %25, label %28, label %26

26:                                               ; preds = %22, %18
  %27 = load ptr, ptr %3, align 8, !tbaa !14
  call void @synerr(ptr noundef %27) #11
  unreachable

28:                                               ; preds = %22
  %29 = load ptr, ptr %6, align 8, !tbaa !48
  %30 = getelementptr inbounds nuw %struct.Node, ptr %29, i32 0, i32 17
  %31 = getelementptr inbounds nuw %struct.RecRef, ptr %30, i32 0, i32 0
  %32 = load i32, ptr %31, align 4, !tbaa !65
  %33 = load ptr, ptr %3, align 8, !tbaa !14
  %34 = getelementptr inbounds nuw %struct.Comp, ptr %33, i32 0, i32 3
  %35 = load ptr, ptr %34, align 8, !tbaa !19
  %36 = load i32, ptr %4, align 4, !tbaa !17
  %37 = call ptr @symb_var(ptr noundef %35, i32 noundef %36) #9
  %38 = getelementptr inbounds nuw %struct.Var, ptr %37, i32 0, i32 1
  %39 = load i32, ptr %38, align 1, !tbaa !78
  %40 = icmp ne i32 %32, %39
  br i1 %40, label %41, label %48

41:                                               ; preds = %28
  %42 = load ptr, ptr %5, align 8, !tbaa !54
  %43 = load ptr, ptr %3, align 8, !tbaa !14
  %44 = getelementptr inbounds nuw %struct.Comp, ptr %43, i32 0, i32 20
  store ptr %42, ptr %44, align 8, !tbaa !53
  %45 = load ptr, ptr %3, align 8, !tbaa !14
  %46 = getelementptr inbounds nuw %struct.Comp, ptr %45, i32 0, i32 0
  %47 = load ptr, ptr %46, align 8, !tbaa !60
  call void @fault_error(ptr noundef %47, i8 noundef 44) #12
  unreachable

48:                                               ; preds = %28
  %49 = load ptr, ptr %3, align 8, !tbaa !14
  %50 = load ptr, ptr %6, align 8, !tbaa !48
  %51 = load i32, ptr %4, align 4, !tbaa !17
  %52 = call ptr @argnode(ptr noundef %49, i8 noundef 2, ptr noundef %50, i32 noundef %51) #9
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %5) #10
  ret ptr %52
}

; Function Attrs: nounwind optsize
define internal ptr @arrayarg(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca ptr, align 8
  %11 = alloca i32, align 4
  store ptr %0, ptr %4, align 8, !tbaa !14
  store i32 %1, ptr %5, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %6) #10
  %12 = load ptr, ptr %4, align 8, !tbaa !14
  %13 = getelementptr inbounds nuw %struct.Comp, ptr %12, i32 0, i32 20
  %14 = load ptr, ptr %13, align 8, !tbaa !53
  store ptr %14, ptr %6, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %7) #10
  call void @llvm.lifetime.start.p0(i64 -1, ptr %8) #10
  %15 = load ptr, ptr %4, align 8, !tbaa !14
  %16 = call ptr @ref_arrayfield(ptr noundef %15, ptr noundef %7, i8 noundef 2) #9
  store ptr %16, ptr %8, align 8, !tbaa !48
  %17 = load ptr, ptr %8, align 8, !tbaa !48
  %18 = icmp ne ptr %17, null
  br i1 %18, label %19, label %51

19:                                               ; preds = %2
  %20 = load i32, ptr %7, align 4, !tbaa !17
  %21 = load ptr, ptr %4, align 8, !tbaa !14
  %22 = getelementptr inbounds nuw %struct.Comp, ptr %21, i32 0, i32 3
  %23 = load ptr, ptr %22, align 8, !tbaa !19
  %24 = load i32, ptr %5, align 4, !tbaa !17
  %25 = call ptr @symb_var(ptr noundef %23, i32 noundef %24) #9
  %26 = getelementptr inbounds nuw %struct.Var, ptr %25, i32 0, i32 1
  %27 = load i32, ptr %26, align 1, !tbaa !78
  %28 = icmp ne i32 %20, %27
  br i1 %28, label %29, label %36

29:                                               ; preds = %19
  %30 = load ptr, ptr %6, align 8, !tbaa !54
  %31 = load ptr, ptr %4, align 8, !tbaa !14
  %32 = getelementptr inbounds nuw %struct.Comp, ptr %31, i32 0, i32 20
  store ptr %30, ptr %32, align 8, !tbaa !53
  %33 = load ptr, ptr %4, align 8, !tbaa !14
  %34 = getelementptr inbounds nuw %struct.Comp, ptr %33, i32 0, i32 0
  %35 = load ptr, ptr %34, align 8, !tbaa !60
  call void @fault_error(ptr noundef %35, i8 noundef 44) #12
  unreachable

36:                                               ; preds = %19
  %37 = load ptr, ptr %4, align 8, !tbaa !14
  %38 = load ptr, ptr %8, align 8, !tbaa !48
  %39 = getelementptr inbounds nuw %struct.Node, ptr %38, i32 0, i32 10
  %40 = load ptr, ptr %39, align 8, !tbaa !72
  %41 = getelementptr inbounds nuw %struct.Node, ptr %40, i32 0, i32 17
  %42 = getelementptr inbounds nuw %struct.RecRef, ptr %41, i32 0, i32 5
  %43 = load i32, ptr %42, align 4, !tbaa !159
  %44 = icmp ne i32 %43, 0
  %45 = zext i1 %44 to i64
  %46 = select i1 %44, i32 5, i32 3
  %47 = trunc i32 %46 to i8
  %48 = load ptr, ptr %8, align 8, !tbaa !48
  %49 = load i32, ptr %5, align 4, !tbaa !17
  %50 = call ptr @argnode(ptr noundef %37, i8 noundef %47, ptr noundef %48, i32 noundef %49) #9
  store ptr %50, ptr %3, align 8
  store i32 1, ptr %9, align 4
  br label %86

51:                                               ; preds = %2
  call void @llvm.lifetime.start.p0(i64 -1, ptr %10) #10
  call void @llvm.lifetime.start.p0(i64 -1, ptr %11) #10
  %52 = load ptr, ptr %4, align 8, !tbaa !14
  %53 = call i32 @ref_arrayvalue(ptr noundef %52, ptr noundef %10, ptr noundef null) #9
  store i32 %53, ptr %11, align 4, !tbaa !17
  %54 = load ptr, ptr %4, align 8, !tbaa !14
  %55 = getelementptr inbounds nuw %struct.Comp, ptr %54, i32 0, i32 3
  %56 = load ptr, ptr %55, align 8, !tbaa !19
  %57 = load i32, ptr %11, align 4, !tbaa !17
  %58 = call i1 @symb_is_record(ptr noundef %56, i32 noundef %57) #9
  br i1 %58, label %59, label %66

59:                                               ; preds = %51
  %60 = load ptr, ptr %6, align 8, !tbaa !54
  %61 = load ptr, ptr %4, align 8, !tbaa !14
  %62 = getelementptr inbounds nuw %struct.Comp, ptr %61, i32 0, i32 20
  store ptr %60, ptr %62, align 8, !tbaa !53
  %63 = load ptr, ptr %4, align 8, !tbaa !14
  %64 = getelementptr inbounds nuw %struct.Comp, ptr %63, i32 0, i32 0
  %65 = load ptr, ptr %64, align 8, !tbaa !60
  call void @fault_error(ptr noundef %65, i8 noundef 44) #12
  unreachable

66:                                               ; preds = %51
  %67 = load ptr, ptr %4, align 8, !tbaa !14
  %68 = load i32, ptr %11, align 4, !tbaa !17
  %69 = load i32, ptr %5, align 4, !tbaa !17
  %70 = load ptr, ptr %6, align 8, !tbaa !54
  call void @ptm(ptr noundef %67, i32 noundef %68, i32 noundef %69, ptr noundef %70) #9
  %71 = load ptr, ptr %4, align 8, !tbaa !14
  %72 = load i32, ptr %11, align 4, !tbaa !17
  call void @link_given(ptr noundef %71, i32 noundef %72) #9
  %73 = load ptr, ptr %4, align 8, !tbaa !14
  %74 = load ptr, ptr %10, align 8, !tbaa !48
  %75 = icmp ne ptr %74, null
  br i1 %75, label %76, label %78

76:                                               ; preds = %66
  %77 = load ptr, ptr %10, align 8, !tbaa !48
  br label %82

78:                                               ; preds = %66
  %79 = load ptr, ptr %4, align 8, !tbaa !14
  %80 = load i32, ptr %11, align 4, !tbaa !17
  %81 = call ptr @ref_cell(ptr noundef %79, i32 noundef %80) #9
  br label %82

82:                                               ; preds = %78, %76
  %83 = phi ptr [ %77, %76 ], [ %81, %78 ]
  %84 = load i32, ptr %11, align 4, !tbaa !17
  %85 = call ptr @argnode(ptr noundef %73, i8 noundef 3, ptr noundef %83, i32 noundef %84) #9
  store ptr %85, ptr %3, align 8
  store i32 1, ptr %9, align 4
  call void @llvm.lifetime.end.p0(i64 -1, ptr %11) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %10) #10
  br label %86

86:                                               ; preds = %82, %36
  call void @llvm.lifetime.end.p0(i64 -1, ptr %8) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %7) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %6) #10
  %87 = load ptr, ptr %3, align 8
  ret ptr %87
}

; Function Attrs: optsize
declare i1 @scop_con(ptr noundef, i32 noundef) #3

; Function Attrs: nounwind optsize
define internal ptr @fieldarg(ptr noundef %0, ptr noundef %1, i32 noundef %2, ptr noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca ptr, align 8
  %10 = alloca ptr, align 8
  %11 = alloca i32, align 4
  %12 = alloca i8, align 1
  %13 = alloca i32, align 4
  store ptr %0, ptr %6, align 8, !tbaa !14
  store ptr %1, ptr %7, align 8, !tbaa !48
  store i32 %2, ptr %8, align 4, !tbaa !17
  store ptr %3, ptr %9, align 8, !tbaa !54
  call void @llvm.lifetime.start.p0(i64 -1, ptr %10) #10
  %14 = load ptr, ptr %7, align 8, !tbaa !48
  %15 = getelementptr inbounds nuw %struct.Node, ptr %14, i32 0, i32 17
  store ptr %15, ptr %10, align 8, !tbaa !63
  call void @llvm.lifetime.start.p0(i64 -1, ptr %11) #10
  %16 = load ptr, ptr %6, align 8, !tbaa !14
  %17 = getelementptr inbounds nuw %struct.Comp, ptr %16, i32 0, i32 3
  %18 = load ptr, ptr %17, align 8, !tbaa !19
  %19 = load i32, ptr %8, align 4, !tbaa !17
  %20 = call ptr @symb_var(ptr noundef %18, i32 noundef %19) #9
  %21 = getelementptr inbounds nuw %struct.Var, ptr %20, i32 0, i32 1
  %22 = load i32, ptr %21, align 1, !tbaa !78
  store i32 %22, ptr %11, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %12) #10
  %23 = load ptr, ptr %10, align 8, !tbaa !63
  %24 = getelementptr inbounds nuw %struct.RecRef, ptr %23, i32 0, i32 0
  %25 = load i32, ptr %24, align 4, !tbaa !75
  %26 = icmp eq i32 %25, 5
  br i1 %26, label %27, label %32

27:                                               ; preds = %4
  %28 = load ptr, ptr %10, align 8, !tbaa !63
  %29 = getelementptr inbounds nuw %struct.RecRef, ptr %28, i32 0, i32 2
  %30 = load i32, ptr %29, align 4, !tbaa !77
  %31 = icmp ne i32 %30, 0
  br label %32

32:                                               ; preds = %27, %4
  %33 = phi i1 [ false, %4 ], [ %31, %27 ]
  %34 = zext i1 %33 to i8
  store i8 %34, ptr %12, align 1, !tbaa !56
  %35 = load i8, ptr %12, align 1, !tbaa !56, !range !42, !noundef !43
  %36 = trunc i8 %35 to i1
  br i1 %36, label %37, label %49

37:                                               ; preds = %32
  %38 = load i32, ptr %11, align 4, !tbaa !17
  %39 = icmp eq i32 %38, 5
  br i1 %39, label %40, label %49

40:                                               ; preds = %37
  %41 = load ptr, ptr %9, align 8, !tbaa !54
  %42 = load ptr, ptr %6, align 8, !tbaa !14
  %43 = getelementptr inbounds nuw %struct.Comp, ptr %42, i32 0, i32 20
  store ptr %41, ptr %43, align 8, !tbaa !53
  %44 = load ptr, ptr %6, align 8, !tbaa !14
  %45 = load ptr, ptr %6, align 8, !tbaa !14
  %46 = call ptr @expr_arg(ptr noundef %45) #9
  %47 = load i32, ptr %8, align 4, !tbaa !17
  %48 = call ptr @argnode(ptr noundef %44, i8 noundef 0, ptr noundef %46, i32 noundef %47) #9
  store ptr %48, ptr %5, align 8
  store i32 1, ptr %13, align 4
  br label %80

49:                                               ; preds = %37, %32
  %50 = load i8, ptr %12, align 1, !tbaa !56, !range !42, !noundef !43
  %51 = trunc i8 %50 to i1
  br i1 %51, label %68, label %52

52:                                               ; preds = %49
  %53 = load ptr, ptr %10, align 8, !tbaa !63
  %54 = getelementptr inbounds nuw %struct.RecRef, ptr %53, i32 0, i32 0
  %55 = load i32, ptr %54, align 4, !tbaa !75
  %56 = load i32, ptr %11, align 4, !tbaa !17
  %57 = icmp ne i32 %55, %56
  br i1 %57, label %68, label %58

58:                                               ; preds = %52
  %59 = load ptr, ptr %10, align 8, !tbaa !63
  %60 = getelementptr inbounds nuw %struct.RecRef, ptr %59, i32 0, i32 0
  %61 = load i32, ptr %60, align 4, !tbaa !75
  %62 = icmp eq i32 %61, 6
  br i1 %62, label %68, label %63

63:                                               ; preds = %58
  %64 = load ptr, ptr %10, align 8, !tbaa !63
  %65 = getelementptr inbounds nuw %struct.RecRef, ptr %64, i32 0, i32 0
  %66 = load i32, ptr %65, align 4, !tbaa !75
  %67 = icmp eq i32 %66, 7
  br i1 %67, label %68, label %75

68:                                               ; preds = %63, %58, %52, %49
  %69 = load ptr, ptr %9, align 8, !tbaa !54
  %70 = load ptr, ptr %6, align 8, !tbaa !14
  %71 = getelementptr inbounds nuw %struct.Comp, ptr %70, i32 0, i32 20
  store ptr %69, ptr %71, align 8, !tbaa !53
  %72 = load ptr, ptr %6, align 8, !tbaa !14
  %73 = getelementptr inbounds nuw %struct.Comp, ptr %72, i32 0, i32 0
  %74 = load ptr, ptr %73, align 8, !tbaa !60
  call void @fault_error(ptr noundef %74, i8 noundef 44) #12
  unreachable

75:                                               ; preds = %63
  %76 = load ptr, ptr %6, align 8, !tbaa !14
  %77 = load ptr, ptr %7, align 8, !tbaa !48
  %78 = load i32, ptr %8, align 4, !tbaa !17
  %79 = call ptr @argnode(ptr noundef %76, i8 noundef 2, ptr noundef %77, i32 noundef %78) #9
  store ptr %79, ptr %5, align 8
  store i32 1, ptr %13, align 4
  br label %80

80:                                               ; preds = %75, %40
  call void @llvm.lifetime.end.p0(i64 -1, ptr %12) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %11) #10
  call void @llvm.lifetime.end.p0(i64 -1, ptr %10) #10
  %81 = load ptr, ptr %5, align 8
  ret ptr %81
}

; Function Attrs: nounwind optsize
define internal ptr @argnode(ptr noundef %0, i8 noundef %1, ptr noundef %2, i32 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca i8, align 1
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca ptr, align 8
  store ptr %0, ptr %5, align 8, !tbaa !14
  store i8 %1, ptr %6, align 1, !tbaa !18
  store ptr %2, ptr %7, align 8, !tbaa !48
  store i32 %3, ptr %8, align 4, !tbaa !17
  call void @llvm.lifetime.start.p0(i64 -1, ptr %9) #10
  %10 = load ptr, ptr %5, align 8, !tbaa !14
  %11 = getelementptr inbounds nuw %struct.Comp, ptr %10, i32 0, i32 8
  %12 = load ptr, ptr %11, align 8, !tbaa !71
  %13 = call ptr @ast_new(ptr noundef %12, i8 noundef 11) #9
  store ptr %13, ptr %9, align 8, !tbaa !48
  %14 = load i8, ptr %6, align 1, !tbaa !18
  %15 = load ptr, ptr %9, align 8, !tbaa !48
  %16 = getelementptr inbounds nuw %struct.Node, ptr %15, i32 0, i32 3
  store i8 %14, ptr %16, align 1, !tbaa !79
  %17 = load ptr, ptr %7, align 8, !tbaa !48
  %18 = load ptr, ptr %9, align 8, !tbaa !48
  %19 = getelementptr inbounds nuw %struct.Node, ptr %18, i32 0, i32 10
  store ptr %17, ptr %19, align 8, !tbaa !72
  %20 = load i32, ptr %8, align 4, !tbaa !17
  %21 = load ptr, ptr %9, align 8, !tbaa !48
  %22 = getelementptr inbounds nuw %struct.Node, ptr %21, i32 0, i32 16
  store i32 %20, ptr %22, align 8, !tbaa !80
  %23 = load ptr, ptr %9, align 8, !tbaa !48
  call void @llvm.lifetime.end.p0(i64 -1, ptr %9) #10
  ret ptr %23
}

; Function Attrs: nounwind optsize
define internal void @ptm(ptr noundef %0, i32 noundef %1, i32 noundef %2, ptr noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  store ptr %0, ptr %5, align 8, !tbaa !14
  store i32 %1, ptr %6, align 4, !tbaa !17
  store i32 %2, ptr %7, align 4, !tbaa !17
  store ptr %3, ptr %8, align 8, !tbaa !54
  %9 = load ptr, ptr %5, align 8, !tbaa !14
  %10 = getelementptr inbounds nuw %struct.Comp, ptr %9, i32 0, i32 3
  %11 = load ptr, ptr %10, align 8, !tbaa !19
  %12 = load i32, ptr %6, align 4, !tbaa !17
  %13 = call ptr @symb_var(ptr noundef %11, i32 noundef %12) #9
  %14 = getelementptr inbounds nuw %struct.Var, ptr %13, i32 0, i32 1
  %15 = load i32, ptr %14, align 1, !tbaa !78
  %16 = load ptr, ptr %5, align 8, !tbaa !14
  %17 = getelementptr inbounds nuw %struct.Comp, ptr %16, i32 0, i32 3
  %18 = load ptr, ptr %17, align 8, !tbaa !19
  %19 = load i32, ptr %7, align 4, !tbaa !17
  %20 = call ptr @symb_var(ptr noundef %18, i32 noundef %19) #9
  %21 = getelementptr inbounds nuw %struct.Var, ptr %20, i32 0, i32 1
  %22 = load i32, ptr %21, align 1, !tbaa !78
  %23 = icmp ne i32 %15, %22
  br i1 %23, label %24, label %31

24:                                               ; preds = %4
  %25 = load ptr, ptr %8, align 8, !tbaa !54
  %26 = load ptr, ptr %5, align 8, !tbaa !14
  %27 = getelementptr inbounds nuw %struct.Comp, ptr %26, i32 0, i32 20
  store ptr %25, ptr %27, align 8, !tbaa !53
  %28 = load ptr, ptr %5, align 8, !tbaa !14
  %29 = getelementptr inbounds nuw %struct.Comp, ptr %28, i32 0, i32 0
  %30 = load ptr, ptr %29, align 8, !tbaa !60
  call void @fault_error(ptr noundef %30, i8 noundef 44) #12
  unreachable

31:                                               ; preds = %4
  ret void
}

; Function Attrs: optsize
declare i16 @scop_fix(ptr noundef, i32 noundef, i1 noundef) #3

; Function Attrs: optsize
declare void @link_given(ptr noundef, i32 noundef) #3

; Function Attrs: optsize
declare ptr @scop_look(ptr noundef, i32 noundef, ptr noundef) #3

; Function Attrs: inlinehint noreturn nounwind optsize
define internal void @fault_raise(ptr noundef %0, ptr nofreeobj noundef align 8 dead_on_return dereferenceable(40) %1) #8 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !118
  store ptr %1, ptr %4, align 8, !tbaa !63
  %5 = load ptr, ptr %3, align 8, !tbaa !118
  %6 = getelementptr inbounds nuw %struct.Fault, ptr %5, i32 0, i32 0
  %7 = load ptr, ptr %6, align 8, !tbaa !160
  %8 = load ptr, ptr %3, align 8, !tbaa !118
  call void %7(ptr noundef %8, ptr noundef %1) #9
  unreachable
}

; Function Attrs: inlinehint nounwind optsize
define internal i32 @blok_resvar(ptr noundef %0) #2 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !63
  %3 = load ptr, ptr %2, align 8, !tbaa !63
  %4 = getelementptr inbounds nuw %struct.Proc, ptr %3, i32 0, i32 11
  %5 = load ptr, ptr %4, align 8, !tbaa !110
  %6 = load ptr, ptr %2, align 8, !tbaa !63
  %7 = getelementptr inbounds nuw %struct.Proc, ptr %6, i32 0, i32 8
  %8 = load i16, ptr %7, align 4, !tbaa !115
  %9 = zext i16 %8 to i32
  %10 = sub nsw i32 %9, 1
  %11 = sext i32 %10 to i64
  %12 = getelementptr inbounds %struct.Param, ptr %5, i64 %11
  %13 = getelementptr inbounds nuw %struct.Param, ptr %12, i32 0, i32 1
  %14 = load i32, ptr %13, align 4, !tbaa !113
  ret i32 %14
}

; uselistorder directives
uselistorder ptr @llvm.lifetime.start.p0, { 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 40, 66, 64, 65, 67, 68, 69, 70, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 107, 108, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 31, 32, 33, 34, 109, 110, 35, 36, 37, 38, 39, 41, 42, 43, 115, 116, 111, 112, 113, 114, 117, 118, 119, 44, 45, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 46, 47, 135, 136, 137, 138, 139, 140, 141, 48, 49, 50, 142, 143, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 144, 106, 146, 145 }
uselistorder ptr @symb_var, { 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 14, 0, 15, 16, 17, 11, 18, 19, 12, 13, 20, 21 }
uselistorder ptr @llvm.lifetime.end.p0, { 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 38, 64, 62, 63, 65, 66, 67, 68, 49, 50, 51, 52, 53, 54, 55, 57, 58, 59, 60, 61, 56, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 105, 106, 0, 1, 2, 3, 4, 5, 6, 7, 29, 30, 32, 31, 107, 108, 33, 34, 35, 36, 37, 39, 40, 41, 113, 114, 109, 110, 111, 112, 115, 116, 117, 42, 43, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 44, 45, 133, 134, 135, 136, 137, 138, 139, 46, 47, 48, 140, 141, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 142, 104, 144, 143 }
uselistorder ptr @synerr, { 0, 2, 3, 4, 1, 5, 6, 7, 8, 9 }
uselistorder ptr @ast_new, { 0, 3, 4, 5, 6, 1, 2, 7 }
uselistorder ptr @desc_field, { 1, 0, 2 }
uselistorder ptr @va_pack, { 0, 1, 2, 3, 4, 5, 7, 6 }
uselistorder ptr @place, { 0, 4, 5, 3, 2, 1, 8, 7, 6 }
uselistorder ptr @decl_type, { 1, 2, 3, 0, 4 }
uselistorder ptr @va_kind, { 1, 0 }
uselistorder ptr @symb_name, { 0, 3, 4, 5, 1, 2, 6 }
uselistorder ptr @comp_nameof, { 0, 2, 4, 5, 6, 7, 3, 1, 8 }
uselistorder ptr @comp_skipname, { 0, 1, 4, 5, 6, 3, 2, 7 }
uselistorder ptr @ref_dropargs, { 1, 0 }
uselistorder ptr @nrec, { 2, 1, 0, 3 }
uselistorder ptr @comp_close, { 1, 2, 0, 3 }
uselistorder ptr @whole, { 0, 2, 1, 3 }
uselistorder ptr @llvm.memcpy.p0.p0.i64, { 4, 0, 1, 2, 3, 8, 7, 6, 5, 9 }
uselistorder ptr @args, { 1, 0 }
uselistorder ptr @blok_nargs, { 1, 0 }
uselistorder ptr @fault_error, { 0, 1, 2, 3, 4, 7, 8, 9, 10, 6, 5, 12, 11 }
uselistorder ptr @ast_link, { 1, 0 }
uselistorder ptr @symb_find_var, { 2, 1, 0 }
uselistorder ptr @at, { 0, 2, 1 }
uselistorder ptr @decl_item, { 0, 2, 1 }
uselistorder ptr @path, { 2, 1, 0 }
uselistorder ptr @fieldref, { 1, 0 }
uselistorder ptr @decl_fieldtype, { 1, 0 }
uselistorder ptr @llvm.memset.p0.i64, { 1, 0, 3, 2 }
uselistorder ptr @subscripts, { 1, 0 }
uselistorder ptr @steps_end, { 1, 0 }
uselistorder ptr @step, { 1, 2, 0 }
uselistorder ptr @step_op, { 1, 0 }
uselistorder ptr @comp_dword, { 4, 3, 2, 1, 0 }
uselistorder ptr @btab_at, { 1, 0 }
uselistorder ptr @comp_param, { 3, 2, 1, 0 }
uselistorder ptr @comp_need, { 1, 0 }
uselistorder ptr @resplace, { 3, 2, 1, 0 }
uselistorder ptr @symb_is_record, { 1, 2, 0, 3 }
uselistorder ptr @comp_hidden, { 1, 0 }
uselistorder ptr @argnode, { 1, 0, 9, 8, 7, 6, 5, 4, 3, 2 }
uselistorder ptr @ptm, { 1, 0 }

attributes #0 = { nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { inlinehint nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #3 = { optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #4 = { noreturn nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #5 = { cold noinline noreturn nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #6 = { nocallback nofree nosync nounwind willreturn memory(argmem: write) }
attributes #7 = { nounwind optsize willreturn memory(read) "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #8 = { inlinehint noreturn nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #9 = { optsize }
attributes #10 = { nounwind }
attributes #11 = { noreturn optsize }
attributes #12 = { cold noreturn optsize }
attributes #13 = { nounwind optsize willreturn memory(read) }

!llvm.module.flags = !{!0, !1, !2, !3, !4, !5, !6, !7}
!llvm.ident = !{!8}
!llvm.errno.tbaa = !{!9}

!0 = !{i32 1, !"ptrauth-elf-got", i32 0}
!1 = !{i32 1, !"ptrauth-init-fini", i32 0}
!2 = !{i32 1, !"ptrauth-init-fini-address-discrimination", i32 0}
!3 = !{i32 1, !"ptrauth-sign-personality", i32 0}
!4 = !{i32 1, !"aarch64-elf-pauthabi-platform", i32 268435458}
!5 = !{i32 1, !"aarch64-elf-pauthabi-version", i32 0}
!6 = !{i32 8, !"PIC Level", i32 2}
!7 = !{i32 7, !"PIE Level", i32 2}
!8 = !{!"clang version 24.0.0git (https://github.com/llvm/llvm-project.git d1106deb71cc81016406a1917d0508d2df296266)"}
!9 = !{!10, !11, i64 0}
!10 = !{!"__libc_errno", !11, i64 0}
!11 = !{!"int", !12, i64 0}
!12 = !{!"omnipotent char", !13, i64 0}
!13 = !{!"Simple C/C++ TBAA"}
!14 = !{!15, !15, i64 0}
!15 = !{!"p1 _ZTS4Comp", !16, i64 0}
!16 = !{!"any pointer", !12, i64 0}
!17 = !{!11, !11, i64 0}
!18 = !{!12, !12, i64 0}
!19 = !{!20, !22, i64 24}
!20 = !{!"Comp", !21, i64 0, !16, i64 8, !16, i64 16, !22, i64 24, !16, i64 32, !16, i64 40, !16, i64 48, !16, i64 56, !16, i64 64, !23, i64 72, !24, i64 80, !25, i64 88, !26, i64 96, !27, i64 104, !28, i64 112, !29, i64 120, !30, i64 128, !31, i64 136, !32, i64 144, !33, i64 152, !34, i64 160, !34, i64 168, !11, i64 176, !34, i64 184, !11, i64 192, !12, i64 196, !35, i64 198, !11, i64 200, !12, i64 204, !12, i64 205, !34, i64 208, !12, i64 216, !36, i64 217, !36, i64 218, !34, i64 224, !12, i64 232, !12, i64 233, !11, i64 236, !34, i64 240, !37, i64 248, !12, i64 256, !11, i64 320, !38, i64 328, !38, i64 336, !35, i64 344, !12, i64 346, !35, i64 348, !11, i64 352, !11, i64 356, !36, i64 360, !11, i64 364, !11, i64 368, !11, i64 372, !36, i64 376, !11, i64 380, !36, i64 384, !36, i64 385, !12, i64 386, !35, i64 388, !39, i64 392, !34, i64 400, !34, i64 408, !11, i64 416, !36, i64 420, !36, i64 421, !12, i64 424}
!21 = !{!"p1 _ZTS5Fault", !16, i64 0}
!22 = !{!"p1 _ZTS4Symb", !16, i64 0}
!23 = !{!"p1 _ZTS4Ctrl", !16, i64 0}
!24 = !{!"p1 _ZTS4Expr", !16, i64 0}
!25 = !{!"p1 _ZTS4Link", !16, i64 0}
!26 = !{!"p1 _ZTS4List", !16, i64 0}
!27 = !{!"p1 _ZTS4Cons", !16, i64 0}
!28 = !{!"p1 _ZTS2Vm", !16, i64 0}
!29 = !{!"p1 _ZTS4Dbug", !16, i64 0}
!30 = !{!"p1 _ZTS7CompRun", !16, i64 0}
!31 = !{!"p1 _ZTS4Modu", !16, i64 0}
!32 = !{!"p1 _ZTS4Natv", !16, i64 0}
!33 = !{!"p1 _ZTS8ImptFind", !16, i64 0}
!34 = !{!"p1 omnipotent char", !16, i64 0}
!35 = !{!"short", !12, i64 0}
!36 = !{!"bool", !12, i64 0}
!37 = !{!"p1 _ZTS8BlockEnt", !16, i64 0}
!38 = !{!"p1 _ZTS4Node", !16, i64 0}
!39 = !{!"long", !12, i64 0}
!40 = !{!20, !11, i64 372}
!41 = !{!20, !36, i64 376}
!42 = !{i8 0, i8 2}
!43 = !{}
!44 = !{!45, !11, i64 8}
!45 = !{!"", !11, i64 0, !11, i64 4, !11, i64 8, !12, i64 12, !36, i64 13, !12, i64 14}
!46 = !{!20, !16, i64 32}
!47 = !{!22, !22, i64 0}
!48 = !{!38, !38, i64 0}
!49 = !{!50, !36, i64 64}
!50 = !{!"Node", !12, i64 0, !12, i64 1, !12, i64 2, !12, i64 3, !36, i64 4, !12, i64 5, !12, i64 6, !12, i64 7, !36, i64 8, !38, i64 16, !38, i64 24, !38, i64 32, !35, i64 40, !11, i64 44, !11, i64 48, !51, i64 52, !11, i64 72, !12, i64 76, !36, i64 77, !52, i64 78, !12, i64 90, !34, i64 104}
!51 = !{!"", !11, i64 0, !11, i64 4, !11, i64 8, !36, i64 12, !12, i64 13, !11, i64 16}
!52 = !{!"", !11, i64 0, !11, i64 4, !11, i64 8}
!53 = !{!20, !34, i64 160}
!54 = !{!34, !34, i64 0}
!55 = !{i64 0, i64 4, !17, i64 4, i64 4, !17, i64 8, i64 4, !17, i64 12, i64 1, !56, i64 13, i64 1, !18, i64 16, i64 4, !17}
!56 = !{!36, !36, i64 0}
!57 = !{!20, !11, i64 364}
!58 = distinct !{!58, !59}
!59 = !{!"llvm.loop.mustprogress"}
!60 = !{!20, !21, i64 0}
!61 = !{!62, !62, i64 0}
!62 = !{!"p1 int", !16, i64 0}
!63 = !{!16, !16, i64 0}
!64 = !{!50, !12, i64 65}
!65 = !{!50, !11, i64 52}
!66 = !{!67, !12, i64 12}
!67 = !{!"", !11, i64 0, !11, i64 4, !11, i64 8, !12, i64 12, !12, i64 13, !35, i64 14}
!68 = !{!69, !69, i64 0}
!69 = !{!"p1 _ZTS7Binding", !16, i64 0}
!70 = !{!20, !12, i64 346}
!71 = !{!20, !16, i64 64}
!72 = !{!50, !38, i64 16}
!73 = !{!50, !12, i64 1}
!74 = !{!50, !12, i64 2}
!75 = !{!51, !11, i64 0}
!76 = !{!45, !12, i64 12}
!77 = !{!51, !11, i64 8}
!78 = !{!45, !11, i64 4}
!79 = !{!50, !12, i64 3}
!80 = !{!50, !11, i64 48}
!81 = !{!50, !38, i64 24}
!82 = !{!20, !16, i64 40}
!83 = !{!20, !12, i64 386}
!84 = !{!85, !11, i64 24}
!85 = !{!"", !11, i64 0, !35, i64 4, !11, i64 8, !11, i64 12, !16, i64 16, !11, i64 24, !11, i64 28, !62, i64 32, !11, i64 40, !11, i64 44, !62, i64 48}
!86 = !{!85, !11, i64 40}
!87 = !{!67, !11, i64 4}
!88 = !{!20, !16, i64 48}
!89 = !{!90, !11, i64 64}
!90 = !{!"", !91, i64 0, !93, i64 32, !93, i64 56, !11, i64 80}
!91 = !{!"", !92, i64 0, !92, i64 8, !34, i64 16, !39, i64 24}
!92 = !{!"p1 _ZTS10ArenaBlock", !16, i64 0}
!93 = !{!"", !94, i64 0, !11, i64 8, !11, i64 12, !11, i64 16, !11, i64 20}
!94 = !{!"p2 omnipotent char", !95, i64 0}
!95 = !{!"any p2 pointer", !16, i64 0}
!96 = !{!97, !97, i64 0}
!97 = !{!"p2 _ZTS4Node", !95, i64 0}
!98 = !{!20, !11, i64 368}
!99 = !{!20, !36, i64 384}
!100 = !{!51, !11, i64 4}
!101 = !{!85, !11, i64 8}
!102 = !{!51, !36, i64 12}
!103 = !{!51, !12, i64 13}
!104 = !{!51, !11, i64 16}
!105 = !{!50, !12, i64 6}
!106 = !{!50, !11, i64 44}
!107 = !{!108, !12, i64 9}
!108 = !{!"", !11, i64 0, !11, i64 4, !12, i64 8, !12, i64 9, !11, i64 12, !11, i64 16, !11, i64 20, !11, i64 24, !35, i64 28, !11, i64 32, !11, i64 36, !16, i64 40, !11, i64 48, !16, i64 56, !12, i64 64}
!109 = !{!108, !11, i64 32}
!110 = !{!108, !16, i64 40}
!111 = !{!112, !36, i64 8}
!112 = !{!"", !11, i64 0, !11, i64 4, !36, i64 8}
!113 = !{!112, !11, i64 4}
!114 = distinct !{!114, !59}
!115 = !{!108, !35, i64 28}
!116 = !{!117, !35, i64 16}
!117 = !{!"Binding", !11, i64 0, !11, i64 4, !69, i64 8, !35, i64 16, !12, i64 20, !12, i64 28, !12, i64 36, !11, i64 40, !11, i64 44}
!118 = !{!21, !21, i64 0}
!119 = !{!120, !12, i64 0}
!120 = !{!"", !12, i64 0, !12, i64 1, !11, i64 4, !11, i64 8, !34, i64 16, !11, i64 24, !35, i64 28, !34, i64 32}
!121 = !{!120, !11, i64 4}
!122 = !{!120, !11, i64 8}
!123 = !{i64 0, i64 1, !18, i64 1, i64 1, !18, i64 4, i64 4, !17, i64 8, i64 4, !17, i64 16, i64 8, !54, i64 24, i64 4, !17, i64 28, i64 2, !124, i64 32, i64 8, !54}
!124 = !{!35, !35, i64 0}
!125 = !{i64 0, i64 4, !17, i64 4, i64 4, !17, i64 8, i64 4, !17, i64 12, i64 1, !18, i64 13, i64 1, !56, i64 14, i64 2, !18}
!126 = !{!20, !11, i64 192}
!127 = !{!20, !34, i64 184}
!128 = distinct !{!128, !59}
!129 = !{!130, !11, i64 12}
!130 = !{!"", !11, i64 0, !11, i64 4, !11, i64 8, !11, i64 12, !35, i64 16, !12, i64 18, !36, i64 19, !35, i64 20}
!131 = !{!130, !11, i64 8}
!132 = !{!130, !12, i64 18}
!133 = !{!130, !36, i64 19}
!134 = !{!85, !35, i64 4}
!135 = !{!85, !16, i64 16}
!136 = !{!130, !11, i64 0}
!137 = distinct !{!137, !59}
!138 = !{!50, !38, i64 32}
!139 = distinct !{!139, !59}
!140 = !{!39, !39, i64 0}
!141 = !{!142, !11, i64 0}
!142 = !{!"", !11, i64 0, !11, i64 4}
!143 = !{!142, !11, i64 4}
!144 = distinct !{!144, !59}
!145 = !{!130, !11, i64 4}
!146 = !{!130, !35, i64 16}
!147 = distinct !{!147, !59}
!148 = distinct !{!148, !59}
!149 = !{!150, !150, i64 0}
!150 = !{!"p3 _ZTS4Node", !151, i64 0}
!151 = !{!"any p3 pointer", !95, i64 0}
!152 = !{!153, !16, i64 136}
!153 = !{!"", !91, i64 0, !21, i64 32, !11, i64 40, !11, i64 44, !11, i64 48, !11, i64 52, !11, i64 56, !11, i64 60, !36, i64 64, !36, i64 65, !36, i64 66, !36, i64 67, !36, i64 68, !34, i64 72, !11, i64 80, !11, i64 84, !11, i64 88, !11, i64 92, !16, i64 96, !93, i64 104, !11, i64 128, !11, i64 132, !16, i64 136, !11, i64 144, !11, i64 148, !16, i64 152}
!154 = !{!130, !35, i64 20}
!155 = !{!93, !94, i64 0}
!156 = !{!93, !11, i64 20}
!157 = !{!158, !11, i64 0}
!158 = !{!"", !11, i64 0}
!159 = !{!50, !11, i64 68}
!160 = !{!161, !16, i64 0}
!161 = !{!"Fault", !16, i64 0, !162, i64 8}
!162 = !{!"p1 _ZTS5Catch", !16, i64 0}
