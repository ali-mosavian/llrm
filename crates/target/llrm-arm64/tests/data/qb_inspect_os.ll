; ModuleID = 'inspect.c'
source_filename = "inspect.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

%struct.DebugFrame = type { i32, i32, i32 }
%struct.Proc = type { i32, i32, i8, i8, i32, i32, i32, i32, i16, i32, i32, ptr, i32, ptr, i8 }
%struct.InspVar = type { i32, i32, i8, i8 }
%struct.Session = type { %struct.Vm, %struct.Allo, %struct.Ast, %struct.Arry, %struct.Blok, %struct.Chai, %struct.Chnl, %struct.Comp, %struct.Cons, %struct.Ctrl, %struct.Dbug, %struct.Decl, %struct.Diag, %struct.Evnt, %struct.Expr, %struct.Code, %struct.Fault, %struct.LexrNames, %struct.ImptFind, %struct.UsngOut, %struct.File, %struct.Flow, %struct.Lexr, %struct.Link, %struct.List, %struct.Modu, %struct.Natv, %struct.Prog, %struct.ProgUser, %struct.CompRun, %struct.Repl, %struct.Rndm, %struct.Scop, %struct.Srcr, %struct.StmtState, %struct.Strg, %struct.Symb, %struct.Syst, %struct.Usng, %struct.Vdev }
%struct.Vm = type { ptr, ptr, ptr, ptr, ptr, %struct.Stak, i32, ptr, ptr, ptr, i32, i32, i16, i8, %struct.Place, %struct.anon, i8, [1 x %struct.__jmp_buf_tag] }
%struct.Stak = type { ptr, i32, i32, i32 }
%struct.Place = type { i32, i32 }
%struct.anon = type { i32, i8, i16, i16, i16, %struct.Place, %struct.Place }
%struct.__jmp_buf_tag = type { [22 x i64], i32, %struct.__sigset_t }
%struct.__sigset_t = type { [16 x i64] }
%struct.Allo = type { ptr, i32, [8 x %struct.AlloBlock], i32, i32, i32, i32, i32, i32, i32, i32, i32 }
%struct.AlloBlock = type { i32, i32, ptr }
%struct.Ast = type { %struct.Arena, ptr, ptr, ptr }
%struct.Arena = type { ptr, ptr, ptr, i64 }
%struct.Arry = type { ptr, ptr, ptr, ptr, ptr, ptr, i32, i32, [64 x i32], [64 x i32], [64 x i32] }
%struct.Blok = type { %struct.Arena, %struct.BTab, %struct.BTab, i32 }
%struct.BTab = type { ptr, i32, i32, i32, i32 }
%struct.Chai = type { ptr, ptr, i8, i32, i32, ptr, ptr, i32, i32 }
%struct.Chnl = type { ptr, [17 x %struct.Chan], i8, i8, i16, i8, i8, i8, i16 }
%struct.Chan = type { i8, i8, i8, i8, i16, i16, i16, i16, i8, i8, i32, i32, i16, ptr }
%struct.Comp = type { ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, ptr, i32, ptr, i32, i8, i16, i32, i8, i8, ptr, i8, i8, i8, ptr, i8, i8, i32, ptr, ptr, [16 x i32], i32, ptr, ptr, i16, i8, i16, i32, i32, i8, i32, i32, i32, i8, i32, i8, i8, i8, i16, i64, ptr, ptr, i32, i8, i8, [1024 x %struct.anon.0] }
%struct.anon.0 = type { %struct.MemoKey, i32, i32, i8 }
%struct.MemoKey = type { i32, i32, i8, i8, i8, i8 }
%struct.Cons = type { ptr, ptr, i8, i8, i32, i32, i32, i8, i8, i8, i16, ptr, ptr, [256 x i8] }
%struct.Ctrl = type { i32, i16, i32, i8, i8, i8 }
%struct.Dbug = type { i8, i8, i8, i8, i8, i8, i32, i32, ptr, i8 }
%struct.Decl = type { %struct.Arena, ptr, i32, i32, i32, i32, i32, i32, i8, i8, i8, i8, i8, ptr, i32, i32, i32, i32, ptr, %struct.BTab, i32, i32, ptr, i32, i32, ptr }
%struct.Diag = type { ptr, ptr, i16, i8, i8, i32, i32, i8, ptr, i32, ptr, ptr, ptr, ptr, [16 x i8], [160 x i8], [32 x i8], ptr, i8, i8 }
%struct.Evnt = type { [40 x %struct.EventSlot], i32, i32, [11 x i16], i8, i32, i32, i32 }
%struct.EventSlot = type { i32, i8, i8, i16 }
%struct.Expr = type { i8 }
%struct.Code = type { ptr, ptr, ptr, i8, i8, ptr, ptr, ptr, ptr, i8, ptr, i8, i8 }
%struct.Fault = type { ptr, ptr }
%struct.LexrNames = type { ptr }
%struct.ImptFind = type { ptr }
%struct.UsngOut = type { ptr, ptr }
%struct.File = type { ptr, ptr, ptr, ptr, i8, i32, i32, ptr, [128 x i8], [264 x i8] }
%struct.Flow = type { i32, %union.Cell }
%union.Cell = type { double }
%struct.Lexr = type { ptr, ptr, ptr, ptr, ptr, ptr, i8, i32, i16, i8, ptr, i32, ptr, ptr, ptr, i8, ptr, i8, i8, i8, i8 }
%struct.Link = type { i32, i32, i32, i32, i32, i32, i32, i8, i32, [32 x %struct.LinkMiss], i32, [32 x %struct.LinkEmpty], i32, ptr, i32 }
%struct.LinkMiss = type { i32, i32, i8 }
%struct.LinkEmpty = type { i32, i32 }
%struct.List = type { ptr, i32, i8, i8 }
%struct.Modu = type { ptr, i32, i32, ptr, i32, i32, ptr, i32, i32, ptr, ptr, i32, i32, ptr, i32, i32, i32, i32, ptr }
%struct.Natv = type { ptr, i32, i32, %struct.QxHost, ptr, i8 }
%struct.QxHost = type { i32, i32, i32, ptr, ptr, ptr, ptr, ptr, ptr, ptr }
%struct.Prog = type { %struct.AlloOwner, ptr, ptr, ptr, i32, i32, i32, ptr, i32, i8, i32, i16, i16 }
%struct.AlloOwner = type { ptr }
%struct.ProgUser = type { ptr, ptr }
%struct.CompRun = type { ptr }
%struct.Repl = type { ptr, ptr, i8, i16, i16, i32, i8, i8, i8, i8, ptr, i32, i8, i8, [4096 x i8], [4096 x i8] }
%struct.Rndm = type { i32 }
%struct.Scop = type { %struct.Arena, ptr, i32, i32, [4 x %struct.ScopFrame], ptr, i8, i32, [512 x %struct.ScopLook] }
%struct.ScopFrame = type { i32, i8 }
%struct.ScopLook = type { i32, i32, i32, i32, ptr, i32 }
%struct.Srcr = type { %struct.LexrSource, i32, i8, i8, %struct.SrcrCont, ptr, ptr, ptr }
%struct.LexrSource = type { ptr, ptr }
%struct.SrcrCont = type { i8, i8, i8, i8, [3 x i8] }
%struct.StmtState = type { ptr, ptr, i32, i32, i8, i32, ptr, ptr, i8 }
%struct.Strg = type { ptr, ptr, ptr, i32, i32, i32, ptr, [256 x i8] }
%struct.Symb = type { ptr, %struct.Table, %struct.Table, %struct.Table, i32, i32, i32, %struct.Table, [26 x i8], [1024 x i32], [1024 x i32] }
%struct.Table = type { %struct.AlloOwner, ptr, ptr, i32, i32, i32, i32, i32, [6 x i32], [6 x i32] }
%struct.Syst = type { ptr, i32, [128 x i8], i16 }
%struct.Usng = type { ptr, ptr, [255 x i8], i32, i32, %struct.UsngField, [100 x i8], i32, i32, i8, i8, [335 x i8], [343 x i8] }
%struct.UsngField = type { i32, i32, i8, i8, i8, i8, i8, i32, i32, i8, i32 }
%struct.Vdev = type { [2 x %struct.VdevButton] }
%struct.VdevButton = type { i8, %struct.PmouPress }
%struct.PmouPress = type { i16, i8, i8, i16, i16 }
%struct.Param = type { i32, i32, i8 }
%struct.VarX = type { i32, i32, i32, i8, i8, i8, i8 }
%struct.Var = type { i32, i32, i32, i8, i8, [2 x i8] }
%struct.Binding = type { i32, i32, ptr, i16, [2 x i32], [2 x i32], [2 x i16], i32, i32 }
%struct.InspValue = type { i8, i16, i32, i32, i32 }
%struct.ArrView = type { i32, i32, i8, ptr, ptr }
%struct.Name = type { i32, i32, i32, i8, i8, i16 }
%struct.Desc = type <{ i16, i32 }>
%struct.TypeDef = type { i32, i16, i32, i32, ptr, i32, i32, ptr, i32, i32, ptr }
%struct.Field = type { i32, i32, i32, i32, i16, i8, i8, i16 }
%struct.ArrSlot = type { i32, i32 }

@.str = private unnamed_addr constant [4 x i8] c" = \00", align 1
@sfx_type = internal constant [5 x i8] c"\01\02\03\04\05", align 1
@sfx_char = internal constant [6 x i8] c"%&!#$\00", align 1
@__const.frame.d = private unnamed_addr constant %struct.DebugFrame { i32 0, i32 0, i32 -1 }, align 4
@blok_noproc = external constant %struct.Proc, align 8
@sfx_of = internal constant [6 x i8] c"\00%&\00#$", align 1
@mem_base = external global ptr, align 8

; Function Attrs: nounwind optsize
define dso_local i32 @insp_frames(ptr noundef %0) #0 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !14
  %3 = load ptr, ptr %2, align 8, !tbaa !14
  %4 = call i32 @session_nframes(ptr noundef %3) #6
  ret i32 %4
}

; Function Attrs: optsize
declare i32 @session_nframes(ptr noundef) #1

; Function Attrs: nounwind optsize
define dso_local i32 @insp_line(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca %struct.DebugFrame, align 4
  %6 = alloca [2 x i64], align 8
  store ptr %0, ptr %3, align 8, !tbaa !14
  store i32 %1, ptr %4, align 4, !tbaa !17
  %7 = load ptr, ptr %3, align 8, !tbaa !14
  %8 = load i32, ptr %4, align 4, !tbaa !17
  %9 = call [2 x i64] @frame(ptr noundef %7, i32 noundef %8) #6
  store [2 x i64] %9, ptr %6, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %5, ptr align 8 %6, i64 12, i1 false)
  %10 = getelementptr inbounds nuw %struct.DebugFrame, ptr %5, i32 0, i32 0
  %11 = load i32, ptr %10, align 4, !tbaa !18
  ret i32 %11
}

; Function Attrs: nounwind optsize
define internal [2 x i64] @frame(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca %struct.DebugFrame, align 4
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca [2 x i64], align 8
  store ptr %0, ptr %4, align 8, !tbaa !14
  store i32 %1, ptr %5, align 4, !tbaa !17
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %3, ptr align 4 @__const.frame.d, i64 12, i1 false)
  %7 = load ptr, ptr %4, align 8, !tbaa !14
  %8 = load i32, ptr %5, align 4, !tbaa !17
  %9 = call i1 @session_frame(ptr noundef %7, i32 noundef %8, ptr noundef %3) #6
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %6, ptr align 4 %3, i64 12, i1 false)
  %10 = load [2 x i64], ptr %6, align 8
  ret [2 x i64] %10
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.memcpy.p0.p0.i64(ptr noalias writeonly captures(none), ptr noalias readonly captures(none), i64, i1 immarg) #2

; Function Attrs: nounwind optsize
define dso_local i1 @insp_newest(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca i1, align 1
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca i32, align 4
  %7 = alloca %struct.DebugFrame, align 4
  %8 = alloca [2 x i64], align 8
  %9 = alloca i32, align 4
  %10 = alloca %struct.DebugFrame, align 4
  %11 = alloca [2 x i64], align 8
  store ptr %0, ptr %4, align 8, !tbaa !14
  store i32 %1, ptr %5, align 4, !tbaa !17
  %12 = load ptr, ptr %4, align 8, !tbaa !14
  %13 = load i32, ptr %5, align 4, !tbaa !17
  %14 = call [2 x i64] @frame(ptr noundef %12, i32 noundef %13) #6
  store [2 x i64] %14, ptr %8, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %7, ptr align 8 %8, i64 12, i1 false)
  %15 = getelementptr inbounds nuw %struct.DebugFrame, ptr %7, i32 0, i32 1
  %16 = load i32, ptr %15, align 4, !tbaa !20
  store i32 %16, ptr %6, align 4, !tbaa !17
  store i32 0, ptr %9, align 4, !tbaa !17
  br label %17

17:                                               ; preds = %31, %2
  %18 = load i32, ptr %9, align 4, !tbaa !17
  %19 = load i32, ptr %5, align 4, !tbaa !17
  %20 = icmp ult i32 %18, %19
  br i1 %20, label %21, label %34

21:                                               ; preds = %17
  %22 = load ptr, ptr %4, align 8, !tbaa !14
  %23 = load i32, ptr %9, align 4, !tbaa !17
  %24 = call [2 x i64] @frame(ptr noundef %22, i32 noundef %23) #6
  store [2 x i64] %24, ptr %11, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %10, ptr align 8 %11, i64 12, i1 false)
  %25 = getelementptr inbounds nuw %struct.DebugFrame, ptr %10, i32 0, i32 1
  %26 = load i32, ptr %25, align 4, !tbaa !20
  %27 = load i32, ptr %6, align 4, !tbaa !17
  %28 = icmp eq i32 %26, %27
  br i1 %28, label %29, label %30

29:                                               ; preds = %21
  store i1 false, ptr %3, align 1
  br label %35

30:                                               ; preds = %21
  br label %31

31:                                               ; preds = %30
  %32 = load i32, ptr %9, align 4, !tbaa !17
  %33 = add i32 %32, 1
  store i32 %33, ptr %9, align 4, !tbaa !17
  br label %17, !llvm.loop !21

34:                                               ; preds = %17
  store i1 true, ptr %3, align 1
  br label %35

35:                                               ; preds = %34, %29
  %36 = load i1, ptr %3, align 1
  ret i1 %36
}

; Function Attrs: nounwind optsize
define dso_local i16 @insp_eval(ptr noundef %0, i32 noundef %1, ptr noundef %2, ptr noundef align 1 dereferenceable(80) %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  store ptr %0, ptr %5, align 8, !tbaa !14
  store i32 %1, ptr %6, align 4, !tbaa !17
  store ptr %2, ptr %7, align 8, !tbaa !23
  store ptr %3, ptr %8, align 8, !tbaa !23
  %9 = load ptr, ptr %5, align 8, !tbaa !14
  %10 = load ptr, ptr %5, align 8, !tbaa !14
  %11 = load i32, ptr %6, align 4, !tbaa !17
  %12 = call i32 @insp_scope(ptr noundef %10, i32 noundef %11) #6
  %13 = load ptr, ptr %7, align 8, !tbaa !23
  %14 = load ptr, ptr %8, align 8, !tbaa !23
  %15 = call i16 @insp_eval_in(ptr noundef %9, i32 noundef %12, ptr noundef %13, ptr noundef %14) #6
  ret i16 %15
}

; Function Attrs: nounwind optsize
define dso_local i16 @insp_eval_in(ptr noundef %0, i32 noundef %1, ptr noundef %2, ptr noundef align 1 dereferenceable(80) %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  store ptr %0, ptr %5, align 8, !tbaa !14
  store i32 %1, ptr %6, align 4, !tbaa !17
  store ptr %2, ptr %7, align 8, !tbaa !23
  store ptr %3, ptr %8, align 8, !tbaa !23
  %9 = load ptr, ptr %5, align 8, !tbaa !14
  %10 = load ptr, ptr %7, align 8, !tbaa !23
  %11 = load i32, ptr %6, align 4, !tbaa !17
  %12 = load ptr, ptr %8, align 8, !tbaa !23
  %13 = call i16 @session_eval(ptr noundef %9, ptr noundef %10, i32 noundef %11, ptr noundef %12) #6
  ret i16 %13
}

; Function Attrs: nounwind optsize
define dso_local i32 @insp_scope(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca %struct.DebugFrame, align 4
  %6 = alloca [2 x i64], align 8
  store ptr %0, ptr %3, align 8, !tbaa !14
  store i32 %1, ptr %4, align 4, !tbaa !17
  %7 = load ptr, ptr %3, align 8, !tbaa !14
  %8 = load i32, ptr %4, align 4, !tbaa !17
  %9 = call [2 x i64] @frame(ptr noundef %7, i32 noundef %8) #6
  store [2 x i64] %9, ptr %6, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %5, ptr align 8 %6, i64 12, i1 false)
  %10 = getelementptr inbounds nuw %struct.DebugFrame, ptr %5, i32 0, i32 1
  %11 = load i32, ptr %10, align 4, !tbaa !20
  ret i32 %11
}

; Function Attrs: optsize
declare i16 @session_eval(ptr noundef, ptr noundef, i32 noundef, ptr noundef) #1

; Function Attrs: nounwind optsize
define dso_local i1 @insp_settable(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca %struct.DebugFrame, align 4
  %6 = alloca [2 x i64], align 8
  store ptr %0, ptr %3, align 8, !tbaa !14
  store i32 %1, ptr %4, align 4, !tbaa !17
  %7 = load ptr, ptr %3, align 8, !tbaa !14
  %8 = call i1 @session_in_direct(ptr noundef %7) #6
  br i1 %8, label %22, label %9

9:                                                ; preds = %2
  %10 = load i32, ptr %4, align 4, !tbaa !17
  %11 = icmp ne i32 %10, 0
  br i1 %11, label %12, label %20

12:                                               ; preds = %9
  %13 = load ptr, ptr %3, align 8, !tbaa !14
  %14 = load i32, ptr %4, align 4, !tbaa !17
  %15 = call [2 x i64] @frame(ptr noundef %13, i32 noundef %14) #6
  store [2 x i64] %15, ptr %6, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %5, ptr align 8 %6, i64 12, i1 false)
  %16 = getelementptr inbounds nuw %struct.DebugFrame, ptr %5, i32 0, i32 1
  %17 = load i32, ptr %16, align 4, !tbaa !20
  %18 = icmp ne i32 %17, 0
  %19 = xor i1 %18, true
  br label %20

20:                                               ; preds = %12, %9
  %21 = phi i1 [ true, %9 ], [ %19, %12 ]
  br label %22

22:                                               ; preds = %20, %2
  %23 = phi i1 [ false, %2 ], [ %21, %20 ]
  ret i1 %23
}

; Function Attrs: optsize
declare i1 @session_in_direct(ptr noundef) #1

; Function Attrs: nounwind optsize
define dso_local i16 @insp_set(ptr noundef %0, i32 noundef %1, ptr noundef %2, ptr noundef %3) #0 {
  %5 = alloca i16, align 2
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca ptr, align 8
  %10 = alloca [512 x i8], align 1
  %11 = alloca [80 x i8], align 1
  %12 = alloca i64, align 8
  %13 = alloca i64, align 8
  %14 = alloca %struct.DebugFrame, align 4
  %15 = alloca [2 x i64], align 8
  store ptr %0, ptr %6, align 8, !tbaa !14
  store i32 %1, ptr %7, align 4, !tbaa !17
  store ptr %2, ptr %8, align 8, !tbaa !23
  store ptr %3, ptr %9, align 8, !tbaa !23
  %16 = load ptr, ptr %8, align 8, !tbaa !23
  %17 = call i64 @strlen(ptr noundef %16) #7
  store i64 %17, ptr %12, align 8, !tbaa !25
  %18 = load ptr, ptr %9, align 8, !tbaa !23
  %19 = call i64 @strlen(ptr noundef %18) #7
  store i64 %19, ptr %13, align 8, !tbaa !25
  %20 = load i64, ptr %12, align 8, !tbaa !25
  %21 = load i64, ptr %13, align 8, !tbaa !25
  %22 = add i64 %20, %21
  %23 = add i64 %22, 4
  %24 = icmp ugt i64 %23, 512
  br i1 %24, label %25, label %26

25:                                               ; preds = %4
  store i16 17, ptr %5, align 2
  br label %49

26:                                               ; preds = %4
  %27 = getelementptr inbounds [512 x i8], ptr %10, i64 0, i64 0
  %28 = load ptr, ptr %8, align 8, !tbaa !23
  %29 = load i64, ptr %12, align 8, !tbaa !25
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %27, ptr align 1 %28, i64 %29, i1 false)
  %30 = getelementptr inbounds [512 x i8], ptr %10, i64 0, i64 0
  %31 = load i64, ptr %12, align 8, !tbaa !25
  %32 = getelementptr inbounds nuw i8, ptr %30, i64 %31
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %32, ptr align 1 @.str, i64 3, i1 false)
  %33 = getelementptr inbounds [512 x i8], ptr %10, i64 0, i64 0
  %34 = load i64, ptr %12, align 8, !tbaa !25
  %35 = getelementptr inbounds nuw i8, ptr %33, i64 %34
  %36 = getelementptr inbounds i8, ptr %35, i64 3
  %37 = load ptr, ptr %9, align 8, !tbaa !23
  %38 = load i64, ptr %13, align 8, !tbaa !25
  %39 = add i64 %38, 1
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %36, ptr align 1 %37, i64 %39, i1 false)
  %40 = load ptr, ptr %6, align 8, !tbaa !14
  %41 = getelementptr inbounds [512 x i8], ptr %10, i64 0, i64 0
  %42 = load ptr, ptr %6, align 8, !tbaa !14
  %43 = load i32, ptr %7, align 4, !tbaa !17
  %44 = call [2 x i64] @frame(ptr noundef %42, i32 noundef %43) #6
  store [2 x i64] %44, ptr %15, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %14, ptr align 8 %15, i64 12, i1 false)
  %45 = getelementptr inbounds nuw %struct.DebugFrame, ptr %14, i32 0, i32 1
  %46 = load i32, ptr %45, align 4, !tbaa !20
  %47 = getelementptr inbounds [80 x i8], ptr %11, i64 0, i64 0
  %48 = call i16 @session_exec(ptr noundef %40, ptr noundef %41, i32 noundef %46, ptr noundef %47) #6
  store i16 %48, ptr %5, align 2
  br label %49

49:                                               ; preds = %26, %25
  %50 = load i16, ptr %5, align 2
  ret i16 %50
}

; Function Attrs: nounwind optsize willreturn memory(read)
declare i64 @strlen(ptr noundef) #3

; Function Attrs: optsize
declare i16 @session_exec(ptr noundef, ptr noundef, i32 noundef, ptr noundef) #1

; Function Attrs: nounwind optsize
define dso_local i32 @insp_params(ptr noundef %0, i32 noundef %1, ptr noundef %2, i32 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca %struct.DebugFrame, align 4
  %11 = alloca [2 x i64], align 8
  %12 = alloca i16, align 2
  %13 = alloca i32, align 4
  %14 = alloca %struct.InspVar, align 4
  %15 = alloca [2 x i64], align 8
  store ptr %0, ptr %5, align 8, !tbaa !14
  store i32 %1, ptr %6, align 4, !tbaa !17
  store ptr %2, ptr %7, align 8, !tbaa !27
  store i32 %3, ptr %8, align 4, !tbaa !17
  %16 = load ptr, ptr %5, align 8, !tbaa !14
  %17 = load i32, ptr %6, align 4, !tbaa !17
  %18 = call [2 x i64] @frame(ptr noundef %16, i32 noundef %17) #6
  store [2 x i64] %18, ptr %11, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %10, ptr align 8 %11, i64 12, i1 false)
  %19 = getelementptr inbounds nuw %struct.DebugFrame, ptr %10, i32 0, i32 1
  %20 = load i32, ptr %19, align 4, !tbaa !20
  store i32 %20, ptr %9, align 4, !tbaa !17
  %21 = load i32, ptr %9, align 4, !tbaa !17
  %22 = icmp ne i32 %21, 0
  br i1 %22, label %23, label %31

23:                                               ; preds = %4
  %24 = load ptr, ptr %5, align 8, !tbaa !14
  %25 = getelementptr inbounds nuw %struct.Session, ptr %24, i32 0, i32 4
  %26 = load i32, ptr %9, align 4, !tbaa !17
  %27 = call ptr @blok_proc(ptr noundef %25, i32 noundef %26) #6
  %28 = getelementptr inbounds nuw %struct.Proc, ptr %27, i32 0, i32 8
  %29 = load i16, ptr %28, align 4, !tbaa !28
  %30 = zext i16 %29 to i32
  br label %32

31:                                               ; preds = %4
  br label %32

32:                                               ; preds = %31, %23
  %33 = phi i32 [ %30, %23 ], [ 0, %31 ]
  %34 = trunc i32 %33 to i16
  store i16 %34, ptr %12, align 2, !tbaa !31
  store i32 0, ptr %13, align 4, !tbaa !17
  br label %35

35:                                               ; preds = %64, %32
  %36 = load i32, ptr %13, align 4, !tbaa !17
  %37 = load i16, ptr %12, align 2, !tbaa !31
  %38 = zext i16 %37 to i32
  %39 = icmp ult i32 %36, %38
  br i1 %39, label %40, label %44

40:                                               ; preds = %35
  %41 = load i32, ptr %13, align 4, !tbaa !17
  %42 = load i32, ptr %8, align 4, !tbaa !17
  %43 = icmp ult i32 %41, %42
  br label %44

44:                                               ; preds = %40, %35
  %45 = phi i1 [ false, %35 ], [ %43, %40 ]
  br i1 %45, label %46, label %67

46:                                               ; preds = %44
  %47 = load ptr, ptr %7, align 8, !tbaa !27
  %48 = load i32, ptr %13, align 4, !tbaa !17
  %49 = zext i32 %48 to i64
  %50 = getelementptr inbounds nuw %struct.InspVar, ptr %47, i64 %49
  %51 = load ptr, ptr %5, align 8, !tbaa !14
  %52 = load ptr, ptr %5, align 8, !tbaa !14
  %53 = getelementptr inbounds nuw %struct.Session, ptr %52, i32 0, i32 4
  %54 = load i32, ptr %9, align 4, !tbaa !17
  %55 = call ptr @blok_proc(ptr noundef %53, i32 noundef %54) #6
  %56 = getelementptr inbounds nuw %struct.Proc, ptr %55, i32 0, i32 11
  %57 = load ptr, ptr %56, align 8, !tbaa !32
  %58 = load i32, ptr %13, align 4, !tbaa !17
  %59 = zext i32 %58 to i64
  %60 = getelementptr inbounds nuw %struct.Param, ptr %57, i64 %59
  %61 = getelementptr inbounds nuw %struct.Param, ptr %60, i32 0, i32 1
  %62 = load i32, ptr %61, align 4, !tbaa !33
  %63 = call [2 x i64] @var_of(ptr noundef %51, i32 noundef %62) #6
  store [2 x i64] %63, ptr %15, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %14, ptr align 8 %15, i64 12, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %50, ptr align 4 %14, i64 12, i1 false), !tbaa.struct !36
  br label %64

64:                                               ; preds = %46
  %65 = load i32, ptr %13, align 4, !tbaa !17
  %66 = add i32 %65, 1
  store i32 %66, ptr %13, align 4, !tbaa !17
  br label %35, !llvm.loop !39

67:                                               ; preds = %44
  %68 = load i32, ptr %13, align 4, !tbaa !17
  ret i32 %68
}

; Function Attrs: inlinehint nounwind optsize
define internal ptr @blok_proc(ptr noundef %0, i32 noundef %1) #4 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !27
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load i32, ptr %4, align 4, !tbaa !17
  %6 = icmp ne i32 %5, 0
  br i1 %6, label %7, label %19

7:                                                ; preds = %2
  %8 = load i32, ptr %4, align 4, !tbaa !17
  %9 = load ptr, ptr %3, align 8, !tbaa !27
  %10 = getelementptr inbounds nuw %struct.Blok, ptr %9, i32 0, i32 2
  %11 = getelementptr inbounds nuw %struct.BTab, ptr %10, i32 0, i32 1
  %12 = load i32, ptr %11, align 8, !tbaa !40
  %13 = icmp ult i32 %8, %12
  br i1 %13, label %14, label %19

14:                                               ; preds = %7
  %15 = load ptr, ptr %3, align 8, !tbaa !27
  %16 = getelementptr inbounds nuw %struct.Blok, ptr %15, i32 0, i32 2
  %17 = load i32, ptr %4, align 4, !tbaa !17
  %18 = call ptr @btab_at(ptr noundef %16, i32 noundef %17) #6
  br label %20

19:                                               ; preds = %7, %2
  br label %20

20:                                               ; preds = %19, %14
  %21 = phi ptr [ %18, %14 ], [ @blok_noproc, %19 ]
  ret ptr %21
}

; Function Attrs: nounwind optsize
define internal [2 x i64] @var_of(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca %struct.InspVar, align 4
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca [2 x i64], align 8
  store ptr %0, ptr %4, align 8, !tbaa !14
  store i32 %1, ptr %5, align 4, !tbaa !17
  %9 = load ptr, ptr %4, align 8, !tbaa !14
  %10 = getelementptr inbounds nuw %struct.Session, ptr %9, i32 0, i32 36
  %11 = load i32, ptr %5, align 4, !tbaa !17
  %12 = call ptr @symb_var(ptr noundef %10, i32 noundef %11) #6
  store ptr %12, ptr %6, align 8, !tbaa !27
  %13 = load ptr, ptr %4, align 8, !tbaa !14
  %14 = getelementptr inbounds nuw %struct.Session, ptr %13, i32 0, i32 36
  %15 = load i32, ptr %5, align 4, !tbaa !17
  %16 = call ptr @symb_varx(ptr noundef %14, i32 noundef %15) #6
  %17 = getelementptr inbounds nuw %struct.VarX, ptr %16, i32 0, i32 2
  %18 = load i32, ptr %17, align 1, !tbaa !47
  store i32 %18, ptr %7, align 4, !tbaa !17
  %19 = getelementptr inbounds nuw %struct.InspVar, ptr %3, i32 0, i32 0
  %20 = load i32, ptr %5, align 4, !tbaa !17
  store i32 %20, ptr %19, align 4, !tbaa !49
  %21 = getelementptr inbounds nuw %struct.InspVar, ptr %3, i32 0, i32 1
  %22 = load ptr, ptr %6, align 8, !tbaa !27
  %23 = getelementptr inbounds nuw %struct.Var, ptr %22, i32 0, i32 2
  %24 = load i32, ptr %23, align 1, !tbaa !51
  store i32 %24, ptr %21, align 4, !tbaa !53
  %25 = getelementptr inbounds nuw %struct.InspVar, ptr %3, i32 0, i32 2
  %26 = load ptr, ptr %6, align 8, !tbaa !27
  %27 = getelementptr inbounds nuw %struct.Var, ptr %26, i32 0, i32 1
  %28 = load i32, ptr %27, align 1, !tbaa !54
  %29 = icmp ule i32 %28, 5
  br i1 %29, label %30, label %38

30:                                               ; preds = %2
  %31 = load ptr, ptr %6, align 8, !tbaa !27
  %32 = getelementptr inbounds nuw %struct.Var, ptr %31, i32 0, i32 1
  %33 = load i32, ptr %32, align 1, !tbaa !54
  %34 = zext i32 %33 to i64
  %35 = getelementptr inbounds nuw [6 x i8], ptr @sfx_of, i64 0, i64 %34
  %36 = load i8, ptr %35, align 1, !tbaa !37
  %37 = zext i8 %36 to i32
  br label %39

38:                                               ; preds = %2
  br label %39

39:                                               ; preds = %38, %30
  %40 = phi i32 [ %37, %30 ], [ 0, %38 ]
  %41 = trunc i32 %40 to i8
  store i8 %41, ptr %25, align 4, !tbaa !55
  %42 = getelementptr inbounds nuw %struct.InspVar, ptr %3, i32 0, i32 3
  %43 = load i32, ptr %7, align 4, !tbaa !17
  %44 = and i32 %43, -536870913
  %45 = icmp ne i32 %44, 0
  %46 = zext i1 %45 to i8
  store i8 %46, ptr %42, align 1, !tbaa !56
  %47 = getelementptr i8, ptr %3, i64 10
  call void @llvm.memset.p0.i64(ptr align 2 %47, i8 0, i64 2, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %8, ptr align 4 %3, i64 12, i1 false)
  %48 = load [2 x i64], ptr %8, align 8
  ret [2 x i64] %48
}

; Function Attrs: nounwind optsize
define dso_local i32 @insp_vars(ptr noundef %0, i32 noundef %1, ptr noundef %2, i32 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca %struct.DebugFrame, align 4
  %11 = alloca [2 x i64], align 8
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  %14 = alloca %struct.InspVar, align 4
  %15 = alloca [2 x i64], align 8
  store ptr %0, ptr %5, align 8, !tbaa !14
  store i32 %1, ptr %6, align 4, !tbaa !17
  store ptr %2, ptr %7, align 8, !tbaa !27
  store i32 %3, ptr %8, align 4, !tbaa !17
  %16 = load ptr, ptr %5, align 8, !tbaa !14
  %17 = load i32, ptr %6, align 4, !tbaa !17
  %18 = call [2 x i64] @frame(ptr noundef %16, i32 noundef %17) #6
  store [2 x i64] %18, ptr %11, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %10, ptr align 8 %11, i64 12, i1 false)
  %19 = getelementptr inbounds nuw %struct.DebugFrame, ptr %10, i32 0, i32 1
  %20 = load i32, ptr %19, align 4, !tbaa !20
  store i32 %20, ptr %9, align 4, !tbaa !17
  %21 = load ptr, ptr %5, align 8, !tbaa !14
  %22 = load i32, ptr %6, align 4, !tbaa !17
  %23 = load ptr, ptr %7, align 8, !tbaa !27
  %24 = load i32, ptr %8, align 4, !tbaa !17
  %25 = call i32 @insp_params(ptr noundef %21, i32 noundef %22, ptr noundef %23, i32 noundef %24) #6
  store i32 %25, ptr %12, align 4, !tbaa !17
  store i32 1, ptr %13, align 4, !tbaa !17
  br label %26

26:                                               ; preds = %67, %4
  %27 = load i32, ptr %13, align 4, !tbaa !17
  %28 = load ptr, ptr %5, align 8, !tbaa !14
  %29 = getelementptr inbounds nuw %struct.Session, ptr %28, i32 0, i32 36
  %30 = getelementptr inbounds nuw %struct.Symb, ptr %29, i32 0, i32 5
  %31 = load i32, ptr %30, align 4, !tbaa !57
  %32 = icmp ult i32 %27, %31
  br i1 %32, label %33, label %37

33:                                               ; preds = %26
  %34 = load i32, ptr %12, align 4, !tbaa !17
  %35 = load i32, ptr %8, align 4, !tbaa !17
  %36 = icmp ult i32 %34, %35
  br label %37

37:                                               ; preds = %33, %26
  %38 = phi i1 [ false, %26 ], [ %36, %33 ]
  br i1 %38, label %39, label %70

39:                                               ; preds = %37
  %40 = load ptr, ptr %5, align 8, !tbaa !14
  %41 = getelementptr inbounds nuw %struct.Session, ptr %40, i32 0, i32 36
  %42 = load i32, ptr %13, align 4, !tbaa !17
  %43 = call ptr @symb_varx(ptr noundef %41, i32 noundef %42) #6
  %44 = getelementptr inbounds nuw %struct.VarX, ptr %43, i32 0, i32 2
  %45 = load i32, ptr %44, align 1, !tbaa !47
  %46 = load i32, ptr %9, align 4, !tbaa !17
  %47 = icmp eq i32 %45, %46
  br i1 %47, label %48, label %66

48:                                               ; preds = %39
  %49 = load ptr, ptr %5, align 8, !tbaa !14
  %50 = load i32, ptr %13, align 4, !tbaa !17
  %51 = call i1 @hidden(ptr noundef %49, i32 noundef %50) #6
  br i1 %51, label %66, label %52

52:                                               ; preds = %48
  %53 = load ptr, ptr %5, align 8, !tbaa !14
  %54 = load i32, ptr %9, align 4, !tbaa !17
  %55 = load i32, ptr %13, align 4, !tbaa !17
  %56 = call i1 @is_param(ptr noundef %53, i32 noundef %54, i32 noundef %55) #6
  br i1 %56, label %66, label %57

57:                                               ; preds = %52
  %58 = load ptr, ptr %7, align 8, !tbaa !27
  %59 = load i32, ptr %12, align 4, !tbaa !17
  %60 = add i32 %59, 1
  store i32 %60, ptr %12, align 4, !tbaa !17
  %61 = zext i32 %59 to i64
  %62 = getelementptr inbounds nuw %struct.InspVar, ptr %58, i64 %61
  %63 = load ptr, ptr %5, align 8, !tbaa !14
  %64 = load i32, ptr %13, align 4, !tbaa !17
  %65 = call [2 x i64] @var_of(ptr noundef %63, i32 noundef %64) #6
  store [2 x i64] %65, ptr %15, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %14, ptr align 8 %15, i64 12, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %62, ptr align 4 %14, i64 12, i1 false), !tbaa.struct !36
  br label %66

66:                                               ; preds = %57, %52, %48, %39
  br label %67

67:                                               ; preds = %66
  %68 = load i32, ptr %13, align 4, !tbaa !17
  %69 = add i32 %68, 1
  store i32 %69, ptr %13, align 4, !tbaa !17
  br label %26, !llvm.loop !131

70:                                               ; preds = %37
  %71 = load i32, ptr %12, align 4, !tbaa !17
  ret i32 %71
}

; Function Attrs: inlinehint nounwind optsize
define internal ptr @symb_varx(ptr noundef %0, i32 noundef %1) #4 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !132
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !132
  %6 = getelementptr inbounds nuw %struct.Symb, ptr %5, i32 0, i32 1
  %7 = getelementptr inbounds nuw %struct.Table, ptr %6, i32 0, i32 9
  %8 = getelementptr inbounds [6 x i32], ptr %7, i64 0, i64 2
  %9 = load i32, ptr %8, align 4, !tbaa !17
  %10 = call ptr @at(i32 noundef %9) #6
  %11 = load i32, ptr %4, align 4, !tbaa !17
  %12 = zext i32 %11 to i64
  %13 = getelementptr inbounds nuw %struct.VarX, ptr %10, i64 %12
  ret ptr %13
}

; Function Attrs: nounwind optsize
define internal i1 @hidden(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !14
  store i32 %1, ptr %4, align 4, !tbaa !17
  %6 = load ptr, ptr %3, align 8, !tbaa !14
  %7 = getelementptr inbounds nuw %struct.Session, ptr %6, i32 0, i32 36
  %8 = load i32, ptr %4, align 4, !tbaa !17
  %9 = call ptr @symb_var(ptr noundef %7, i32 noundef %8) #6
  store ptr %9, ptr %5, align 8, !tbaa !27
  %10 = load ptr, ptr %5, align 8, !tbaa !27
  %11 = getelementptr inbounds nuw %struct.Var, ptr %10, i32 0, i32 3
  %12 = load i8, ptr %11, align 1, !tbaa !133
  %13 = zext i8 %12 to i32
  %14 = and i32 %13, 131
  %15 = icmp eq i32 %14, 3
  br i1 %15, label %31, label %16

16:                                               ; preds = %2
  %17 = load ptr, ptr %3, align 8, !tbaa !14
  %18 = getelementptr inbounds nuw %struct.Session, ptr %17, i32 0, i32 36
  %19 = load ptr, ptr %5, align 8, !tbaa !27
  %20 = getelementptr inbounds nuw %struct.Var, ptr %19, i32 0, i32 2
  %21 = load i32, ptr %20, align 1, !tbaa !51
  %22 = call ptr @symb_text(ptr noundef %18, i32 noundef %21) #6
  %23 = getelementptr inbounds i8, ptr %22, i64 1
  %24 = load i8, ptr %23, align 1, !tbaa !37
  %25 = zext i8 %24 to i32
  %26 = icmp eq i32 %25, 1
  br i1 %26, label %31, label %27

27:                                               ; preds = %16
  %28 = load ptr, ptr %3, align 8, !tbaa !14
  %29 = load i32, ptr %4, align 4, !tbaa !17
  %30 = call i1 @record_name(ptr noundef %28, i32 noundef %29) #6
  br label %31

31:                                               ; preds = %27, %16, %2
  %32 = phi i1 [ true, %16 ], [ true, %2 ], [ %30, %27 ]
  ret i1 %32
}

; Function Attrs: nounwind optsize
define internal i1 @is_param(ptr noundef %0, i32 noundef %1, i32 noundef %2) #0 {
  %4 = alloca i1, align 1
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  %9 = alloca i16, align 2
  store ptr %0, ptr %5, align 8, !tbaa !14
  store i32 %1, ptr %6, align 4, !tbaa !17
  store i32 %2, ptr %7, align 4, !tbaa !17
  %10 = load i32, ptr %6, align 4, !tbaa !17
  %11 = icmp ne i32 %10, 0
  br i1 %11, label %13, label %12

12:                                               ; preds = %3
  store i1 false, ptr %4, align 1
  br label %43

13:                                               ; preds = %3
  %14 = load ptr, ptr %5, align 8, !tbaa !14
  %15 = getelementptr inbounds nuw %struct.Session, ptr %14, i32 0, i32 4
  %16 = load i32, ptr %6, align 4, !tbaa !17
  %17 = call ptr @blok_proc(ptr noundef %15, i32 noundef %16) #6
  store ptr %17, ptr %8, align 8, !tbaa !27
  store i16 0, ptr %9, align 2, !tbaa !31
  br label %18

18:                                               ; preds = %39, %13
  %19 = load i16, ptr %9, align 2, !tbaa !31
  %20 = zext i16 %19 to i32
  %21 = load ptr, ptr %8, align 8, !tbaa !27
  %22 = getelementptr inbounds nuw %struct.Proc, ptr %21, i32 0, i32 8
  %23 = load i16, ptr %22, align 4, !tbaa !28
  %24 = zext i16 %23 to i32
  %25 = icmp slt i32 %20, %24
  br i1 %25, label %26, label %42

26:                                               ; preds = %18
  %27 = load ptr, ptr %8, align 8, !tbaa !27
  %28 = getelementptr inbounds nuw %struct.Proc, ptr %27, i32 0, i32 11
  %29 = load ptr, ptr %28, align 8, !tbaa !32
  %30 = load i16, ptr %9, align 2, !tbaa !31
  %31 = zext i16 %30 to i64
  %32 = getelementptr inbounds nuw %struct.Param, ptr %29, i64 %31
  %33 = getelementptr inbounds nuw %struct.Param, ptr %32, i32 0, i32 1
  %34 = load i32, ptr %33, align 4, !tbaa !33
  %35 = load i32, ptr %7, align 4, !tbaa !17
  %36 = icmp eq i32 %34, %35
  br i1 %36, label %37, label %38

37:                                               ; preds = %26
  store i1 true, ptr %4, align 1
  br label %43

38:                                               ; preds = %26
  br label %39

39:                                               ; preds = %38
  %40 = load i16, ptr %9, align 2, !tbaa !31
  %41 = add i16 %40, 1
  store i16 %41, ptr %9, align 2, !tbaa !31
  br label %18, !llvm.loop !134

42:                                               ; preds = %18
  store i1 false, ptr %4, align 1
  br label %43

43:                                               ; preds = %42, %37, %12
  %44 = load i1, ptr %4, align 1
  ret i1 %44
}

; Function Attrs: nounwind optsize
define dso_local i32 @insp_shared(ptr noundef %0, i32 noundef %1, ptr noundef %2, i32 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca i32, align 4
  %10 = alloca %struct.DebugFrame, align 4
  %11 = alloca [2 x i64], align 8
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  %14 = alloca %struct.InspVar, align 4
  %15 = alloca [2 x i64], align 8
  store ptr %0, ptr %5, align 8, !tbaa !14
  store i32 %1, ptr %6, align 4, !tbaa !17
  store ptr %2, ptr %7, align 8, !tbaa !27
  store i32 %3, ptr %8, align 4, !tbaa !17
  %16 = load ptr, ptr %5, align 8, !tbaa !14
  %17 = load i32, ptr %6, align 4, !tbaa !17
  %18 = call [2 x i64] @frame(ptr noundef %16, i32 noundef %17) #6
  store [2 x i64] %18, ptr %11, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %10, ptr align 8 %11, i64 12, i1 false)
  %19 = getelementptr inbounds nuw %struct.DebugFrame, ptr %10, i32 0, i32 1
  %20 = load i32, ptr %19, align 4, !tbaa !20
  store i32 %20, ptr %9, align 4, !tbaa !17
  store i32 0, ptr %12, align 4, !tbaa !17
  store i32 1, ptr %13, align 4, !tbaa !17
  br label %21

21:                                               ; preds = %64, %4
  %22 = load i32, ptr %9, align 4, !tbaa !17
  %23 = icmp ne i32 %22, 0
  br i1 %23, label %24, label %35

24:                                               ; preds = %21
  %25 = load i32, ptr %13, align 4, !tbaa !17
  %26 = load ptr, ptr %5, align 8, !tbaa !14
  %27 = getelementptr inbounds nuw %struct.Session, ptr %26, i32 0, i32 36
  %28 = getelementptr inbounds nuw %struct.Symb, ptr %27, i32 0, i32 5
  %29 = load i32, ptr %28, align 4, !tbaa !57
  %30 = icmp ult i32 %25, %29
  br i1 %30, label %31, label %35

31:                                               ; preds = %24
  %32 = load i32, ptr %12, align 4, !tbaa !17
  %33 = load i32, ptr %8, align 4, !tbaa !17
  %34 = icmp ult i32 %32, %33
  br label %35

35:                                               ; preds = %31, %24, %21
  %36 = phi i1 [ false, %24 ], [ false, %21 ], [ %34, %31 ]
  br i1 %36, label %37, label %67

37:                                               ; preds = %35
  %38 = load ptr, ptr %5, align 8, !tbaa !14
  %39 = getelementptr inbounds nuw %struct.Session, ptr %38, i32 0, i32 36
  %40 = load i32, ptr %13, align 4, !tbaa !17
  %41 = call ptr @symb_varx(ptr noundef %39, i32 noundef %40) #6
  %42 = getelementptr inbounds nuw %struct.VarX, ptr %41, i32 0, i32 2
  %43 = load i32, ptr %42, align 1, !tbaa !47
  %44 = icmp ne i32 %43, 0
  br i1 %44, label %63, label %45

45:                                               ; preds = %37
  %46 = load ptr, ptr %5, align 8, !tbaa !14
  %47 = load i32, ptr %13, align 4, !tbaa !17
  %48 = call i1 @hidden(ptr noundef %46, i32 noundef %47) #6
  br i1 %48, label %63, label %49

49:                                               ; preds = %45
  %50 = load ptr, ptr %5, align 8, !tbaa !14
  %51 = load i32, ptr %9, align 4, !tbaa !17
  %52 = load i32, ptr %13, align 4, !tbaa !17
  %53 = call i1 @seen(ptr noundef %50, i32 noundef %51, i32 noundef %52) #6
  br i1 %53, label %54, label %63

54:                                               ; preds = %49
  %55 = load ptr, ptr %7, align 8, !tbaa !27
  %56 = load i32, ptr %12, align 4, !tbaa !17
  %57 = add i32 %56, 1
  store i32 %57, ptr %12, align 4, !tbaa !17
  %58 = zext i32 %56 to i64
  %59 = getelementptr inbounds nuw %struct.InspVar, ptr %55, i64 %58
  %60 = load ptr, ptr %5, align 8, !tbaa !14
  %61 = load i32, ptr %13, align 4, !tbaa !17
  %62 = call [2 x i64] @var_of(ptr noundef %60, i32 noundef %61) #6
  store [2 x i64] %62, ptr %15, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %14, ptr align 8 %15, i64 12, i1 false)
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %59, ptr align 4 %14, i64 12, i1 false), !tbaa.struct !36
  br label %63

63:                                               ; preds = %54, %49, %45, %37
  br label %64

64:                                               ; preds = %63
  %65 = load i32, ptr %13, align 4, !tbaa !17
  %66 = add i32 %65, 1
  store i32 %66, ptr %13, align 4, !tbaa !17
  br label %21, !llvm.loop !135

67:                                               ; preds = %35
  %68 = load i32, ptr %12, align 4, !tbaa !17
  ret i32 %68
}

; Function Attrs: nounwind optsize
define internal i1 @seen(ptr noundef %0, i32 noundef %1, i32 noundef %2) #0 {
  %4 = alloca i1, align 1
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca i32, align 4
  %9 = alloca ptr, align 8
  store ptr %0, ptr %5, align 8, !tbaa !14
  store i32 %1, ptr %6, align 4, !tbaa !17
  store i32 %2, ptr %7, align 4, !tbaa !17
  %10 = load ptr, ptr %5, align 8, !tbaa !14
  %11 = getelementptr inbounds nuw %struct.Session, ptr %10, i32 0, i32 36
  %12 = load i32, ptr %7, align 4, !tbaa !17
  %13 = call ptr @symb_var(ptr noundef %11, i32 noundef %12) #6
  %14 = getelementptr inbounds nuw %struct.Var, ptr %13, i32 0, i32 2
  %15 = load i32, ptr %14, align 1, !tbaa !51
  store i32 %15, ptr %8, align 4, !tbaa !17
  %16 = load ptr, ptr %5, align 8, !tbaa !14
  %17 = getelementptr inbounds nuw %struct.Session, ptr %16, i32 0, i32 32
  %18 = load i32, ptr %8, align 4, !tbaa !17
  %19 = call ptr @scop_get(ptr noundef %17, i32 noundef 0, i32 noundef %18) #6
  store ptr %19, ptr %9, align 8, !tbaa !136
  %20 = load ptr, ptr %9, align 8, !tbaa !136
  %21 = icmp ne ptr %20, null
  br i1 %21, label %22, label %30

22:                                               ; preds = %3
  %23 = load ptr, ptr %9, align 8, !tbaa !136
  %24 = getelementptr inbounds nuw %struct.Binding, ptr %23, i32 0, i32 3
  %25 = load i16, ptr %24, align 8, !tbaa !138
  %26 = zext i16 %25 to i32
  %27 = and i32 %26, 1
  %28 = icmp ne i32 %27, 0
  br i1 %28, label %29, label %30

29:                                               ; preds = %22
  store i1 true, ptr %4, align 1
  br label %52

30:                                               ; preds = %22, %3
  %31 = load ptr, ptr %5, align 8, !tbaa !14
  %32 = getelementptr inbounds nuw %struct.Session, ptr %31, i32 0, i32 32
  %33 = load ptr, ptr %5, align 8, !tbaa !14
  %34 = getelementptr inbounds nuw %struct.Session, ptr %33, i32 0, i32 4
  %35 = load i32, ptr %6, align 4, !tbaa !17
  %36 = call ptr @blok_proc(ptr noundef %34, i32 noundef %35) #6
  %37 = getelementptr inbounds nuw %struct.Proc, ptr %36, i32 0, i32 1
  %38 = load i32, ptr %37, align 4, !tbaa !140
  %39 = load i32, ptr %8, align 4, !tbaa !17
  %40 = call ptr @scop_get(ptr noundef %32, i32 noundef %38, i32 noundef %39) #6
  store ptr %40, ptr %9, align 8, !tbaa !136
  %41 = load ptr, ptr %9, align 8, !tbaa !136
  %42 = icmp ne ptr %41, null
  br i1 %42, label %43, label %50

43:                                               ; preds = %30
  %44 = load ptr, ptr %9, align 8, !tbaa !136
  %45 = getelementptr inbounds nuw %struct.Binding, ptr %44, i32 0, i32 3
  %46 = load i16, ptr %45, align 8, !tbaa !138
  %47 = zext i16 %46 to i32
  %48 = and i32 %47, 2
  %49 = icmp ne i32 %48, 0
  br label %50

50:                                               ; preds = %43, %30
  %51 = phi i1 [ false, %30 ], [ %49, %43 ]
  store i1 %51, ptr %4, align 1
  br label %52

52:                                               ; preds = %50, %29
  %53 = load i1, ptr %4, align 1
  ret i1 %53
}

; Function Attrs: nounwind optsize
define dso_local [2 x i64] @insp_var(ptr noundef %0, i32 noundef %1, ptr noundef %2) #0 {
  %4 = alloca %struct.InspValue, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca %struct.DebugFrame, align 4
  %10 = alloca [2 x i64], align 8
  %11 = alloca i32, align 4
  %12 = alloca %struct.ArrView, align 8
  store ptr %0, ptr %5, align 8, !tbaa !14
  store i32 %1, ptr %6, align 4, !tbaa !17
  store ptr %2, ptr %7, align 8, !tbaa !27
  %13 = load ptr, ptr %5, align 8, !tbaa !14
  %14 = getelementptr inbounds nuw %struct.Session, ptr %13, i32 0, i32 36
  %15 = load ptr, ptr %7, align 8, !tbaa !27
  %16 = getelementptr inbounds nuw %struct.InspVar, ptr %15, i32 0, i32 0
  %17 = load i32, ptr %16, align 4, !tbaa !49
  %18 = call ptr @symb_var(ptr noundef %14, i32 noundef %17) #6
  store ptr %18, ptr %8, align 8, !tbaa !27
  %19 = load ptr, ptr %5, align 8, !tbaa !14
  %20 = load i32, ptr %6, align 4, !tbaa !17
  %21 = call [2 x i64] @frame(ptr noundef %19, i32 noundef %20) #6
  store [2 x i64] %21, ptr %10, align 8
  call void @llvm.memcpy.p0.p0.i64(ptr align 4 %9, ptr align 8 %10, i64 12, i1 false)
  %22 = load ptr, ptr %5, align 8, !tbaa !14
  %23 = load ptr, ptr %7, align 8, !tbaa !27
  %24 = getelementptr inbounds nuw %struct.InspVar, ptr %23, i32 0, i32 0
  %25 = load i32, ptr %24, align 4, !tbaa !49
  %26 = call i32 @session_cell(ptr noundef %22, ptr noundef %9, i32 noundef %25, i32 noundef -1) #6
  store i32 %26, ptr %11, align 4, !tbaa !17
  %27 = load ptr, ptr %5, align 8, !tbaa !14
  %28 = getelementptr inbounds nuw %struct.Session, ptr %27, i32 0, i32 36
  %29 = load ptr, ptr %7, align 8, !tbaa !27
  %30 = getelementptr inbounds nuw %struct.InspVar, ptr %29, i32 0, i32 0
  %31 = load i32, ptr %30, align 4, !tbaa !49
  %32 = call i1 @symb_is_record(ptr noundef %28, i32 noundef %31) #6
  br i1 %32, label %33, label %57

33:                                               ; preds = %3
  %34 = load i32, ptr %11, align 4, !tbaa !17
  %35 = icmp ne i32 %34, 0
  br i1 %35, label %36, label %49

36:                                               ; preds = %33
  %37 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 0
  store i8 2, ptr %37, align 4, !tbaa !141
  %38 = getelementptr i8, ptr %4, i64 1
  call void @llvm.memset.p0.i64(ptr align 1 %38, i8 0, i64 1, i1 false)
  %39 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 1
  store i16 0, ptr %39, align 2, !tbaa !143
  %40 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 2
  %41 = load ptr, ptr %8, align 8, !tbaa !27
  %42 = getelementptr inbounds nuw %struct.Var, ptr %41, i32 0, i32 1
  %43 = load i32, ptr %42, align 1, !tbaa !54
  store i32 %43, ptr %40, align 4, !tbaa !144
  %44 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 3
  %45 = load i32, ptr %11, align 4, !tbaa !17
  call void @arry_view(ptr dead_on_unwind writable sret(%struct.ArrView) align 8 %12, i32 noundef %45) #6
  %46 = getelementptr inbounds nuw %struct.ArrView, ptr %12, i32 0, i32 0
  %47 = load i32, ptr %46, align 8, !tbaa !145
  store i32 %47, ptr %44, align 4, !tbaa !147
  %48 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 4
  store i32 0, ptr %48, align 4, !tbaa !148
  br label %56

49:                                               ; preds = %33
  %50 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 0
  store i8 0, ptr %50, align 4, !tbaa !141
  %51 = getelementptr i8, ptr %4, i64 1
  call void @llvm.memset.p0.i64(ptr align 1 %51, i8 0, i64 1, i1 false)
  %52 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 1
  store i16 0, ptr %52, align 2, !tbaa !143
  %53 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 2
  store i32 0, ptr %53, align 4, !tbaa !144
  %54 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 3
  store i32 0, ptr %54, align 4, !tbaa !147
  %55 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 4
  store i32 0, ptr %55, align 4, !tbaa !148
  br label %56

56:                                               ; preds = %49, %36
  br label %88

57:                                               ; preds = %3
  %58 = load ptr, ptr %8, align 8, !tbaa !27
  %59 = getelementptr inbounds nuw %struct.Var, ptr %58, i32 0, i32 3
  %60 = load i8, ptr %59, align 1, !tbaa !133
  %61 = zext i8 %60 to i32
  %62 = and i32 %61, 128
  %63 = icmp ne i32 %62, 0
  br i1 %63, label %64, label %78

64:                                               ; preds = %57
  %65 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 0
  store i8 3, ptr %65, align 4, !tbaa !141
  %66 = getelementptr i8, ptr %4, i64 1
  call void @llvm.memset.p0.i64(ptr align 1 %66, i8 0, i64 1, i1 false)
  %67 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 1
  store i16 0, ptr %67, align 2, !tbaa !143
  %68 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 2
  %69 = load ptr, ptr %5, align 8, !tbaa !14
  %70 = getelementptr inbounds nuw %struct.Session, ptr %69, i32 0, i32 36
  %71 = load ptr, ptr %7, align 8, !tbaa !27
  %72 = getelementptr inbounds nuw %struct.InspVar, ptr %71, i32 0, i32 0
  %73 = load i32, ptr %72, align 4, !tbaa !49
  %74 = call i32 @arry_var_et(ptr noundef %70, i32 noundef %73) #6
  store i32 %74, ptr %68, align 4, !tbaa !144
  %75 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 3
  %76 = load i32, ptr %11, align 4, !tbaa !17
  store i32 %76, ptr %75, align 4, !tbaa !147
  %77 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 4
  store i32 0, ptr %77, align 4, !tbaa !148
  br label %88

78:                                               ; preds = %57
  %79 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 0
  store i8 1, ptr %79, align 4, !tbaa !141
  %80 = getelementptr i8, ptr %4, i64 1
  call void @llvm.memset.p0.i64(ptr align 1 %80, i8 0, i64 1, i1 false)
  %81 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 1
  store i16 0, ptr %81, align 2, !tbaa !143
  %82 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 2
  %83 = load ptr, ptr %8, align 8, !tbaa !27
  %84 = call i32 @cell_type(ptr noundef %83) #6
  store i32 %84, ptr %82, align 4, !tbaa !144
  %85 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 3
  %86 = load i32, ptr %11, align 4, !tbaa !17
  store i32 %86, ptr %85, align 4, !tbaa !147
  %87 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 4
  store i32 0, ptr %87, align 4, !tbaa !148
  br label %88

88:                                               ; preds = %78, %64, %56
  %89 = load [2 x i64], ptr %4, align 4
  ret [2 x i64] %89
}

; Function Attrs: inlinehint nounwind optsize
define internal ptr @symb_var(ptr noundef %0, i32 noundef %1) #4 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !132
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !132
  %6 = getelementptr inbounds nuw %struct.Symb, ptr %5, i32 0, i32 1
  %7 = getelementptr inbounds nuw %struct.Table, ptr %6, i32 0, i32 9
  %8 = getelementptr inbounds [6 x i32], ptr %7, i64 0, i64 1
  %9 = load i32, ptr %8, align 4, !tbaa !17
  %10 = call ptr @at(i32 noundef %9) #6
  %11 = load i32, ptr %4, align 4, !tbaa !17
  %12 = zext i32 %11 to i64
  %13 = getelementptr inbounds nuw %struct.Var, ptr %10, i64 %12
  ret ptr %13
}

; Function Attrs: optsize
declare i32 @session_cell(ptr noundef, ptr noundef, i32 noundef, i32 noundef) #1

; Function Attrs: inlinehint nounwind optsize
define internal i1 @symb_is_record(ptr noundef %0, i32 noundef %1) #4 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !132
  store i32 %1, ptr %4, align 4, !tbaa !17
  %6 = load ptr, ptr %3, align 8, !tbaa !132
  %7 = load i32, ptr %4, align 4, !tbaa !17
  %8 = call ptr @symb_var(ptr noundef %6, i32 noundef %7) #6
  store ptr %8, ptr %5, align 8, !tbaa !27
  %9 = load ptr, ptr %5, align 8, !tbaa !27
  %10 = getelementptr inbounds nuw %struct.Var, ptr %9, i32 0, i32 1
  %11 = load i32, ptr %10, align 1, !tbaa !54
  %12 = icmp uge i32 %11, 64
  br i1 %12, label %13, label %20

13:                                               ; preds = %2
  %14 = load ptr, ptr %5, align 8, !tbaa !27
  %15 = getelementptr inbounds nuw %struct.Var, ptr %14, i32 0, i32 3
  %16 = load i8, ptr %15, align 1, !tbaa !133
  %17 = zext i8 %16 to i32
  %18 = and i32 %17, 131
  %19 = icmp eq i32 %18, 129
  br label %20

20:                                               ; preds = %13, %2
  %21 = phi i1 [ false, %2 ], [ %19, %13 ]
  ret i1 %21
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: write)
declare void @llvm.memset.p0.i64(ptr writeonly captures(none), i8, i64, i1 immarg) #5

; Function Attrs: optsize
declare void @arry_view(ptr dead_on_unwind writable sret(%struct.ArrView) align 8, i32 noundef) #1

; Function Attrs: inlinehint nounwind optsize
define internal i32 @arry_var_et(ptr noundef %0, i32 noundef %1) #4 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  %6 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8, !tbaa !132
  store i32 %1, ptr %5, align 4, !tbaa !17
  %7 = load ptr, ptr %4, align 8, !tbaa !132
  %8 = load i32, ptr %5, align 4, !tbaa !17
  %9 = call ptr @symb_var(ptr noundef %7, i32 noundef %8) #6
  store ptr %9, ptr %6, align 8, !tbaa !27
  %10 = load ptr, ptr %6, align 8, !tbaa !27
  %11 = getelementptr inbounds nuw %struct.Var, ptr %10, i32 0, i32 1
  %12 = load i32, ptr %11, align 1, !tbaa !54
  %13 = icmp uge i32 %12, 64
  br i1 %13, label %14, label %18

14:                                               ; preds = %2
  %15 = load ptr, ptr %6, align 8, !tbaa !27
  %16 = getelementptr inbounds nuw %struct.Var, ptr %15, i32 0, i32 1
  %17 = load i32, ptr %16, align 1, !tbaa !54
  store i32 %17, ptr %3, align 4
  br label %59

18:                                               ; preds = %2
  %19 = load ptr, ptr %6, align 8, !tbaa !27
  %20 = getelementptr inbounds nuw %struct.Var, ptr %19, i32 0, i32 3
  %21 = load i8, ptr %20, align 1, !tbaa !133
  %22 = zext i8 %21 to i32
  %23 = and i32 %22, 4
  %24 = icmp ne i32 %23, 0
  br i1 %24, label %25, label %26

25:                                               ; preds = %18
  store i32 4, ptr %3, align 4
  br label %59

26:                                               ; preds = %18
  %27 = load ptr, ptr %6, align 8, !tbaa !27
  %28 = getelementptr inbounds nuw %struct.Var, ptr %27, i32 0, i32 1
  %29 = load i32, ptr %28, align 1, !tbaa !54
  %30 = icmp eq i32 %29, 6
  br i1 %30, label %36, label %31

31:                                               ; preds = %26
  %32 = load ptr, ptr %6, align 8, !tbaa !27
  %33 = getelementptr inbounds nuw %struct.Var, ptr %32, i32 0, i32 1
  %34 = load i32, ptr %33, align 1, !tbaa !54
  %35 = icmp eq i32 %34, 7
  br i1 %35, label %36, label %40

36:                                               ; preds = %31, %26
  %37 = load ptr, ptr %6, align 8, !tbaa !27
  %38 = getelementptr inbounds nuw %struct.Var, ptr %37, i32 0, i32 1
  %39 = load i32, ptr %38, align 1, !tbaa !54
  store i32 %39, ptr %3, align 4
  br label %59

40:                                               ; preds = %31
  %41 = load ptr, ptr %6, align 8, !tbaa !27
  %42 = getelementptr inbounds nuw %struct.Var, ptr %41, i32 0, i32 3
  %43 = load i8, ptr %42, align 1, !tbaa !133
  %44 = zext i8 %43 to i32
  %45 = and i32 %44, 3
  %46 = icmp eq i32 %45, 2
  br i1 %46, label %47, label %48

47:                                               ; preds = %40
  br label %57

48:                                               ; preds = %40
  %49 = load ptr, ptr %6, align 8, !tbaa !27
  %50 = getelementptr inbounds nuw %struct.Var, ptr %49, i32 0, i32 3
  %51 = load i8, ptr %50, align 1, !tbaa !133
  %52 = zext i8 %51 to i32
  %53 = and i32 %52, 3
  %54 = icmp eq i32 %53, 1
  %55 = zext i1 %54 to i64
  %56 = select i1 %54, i32 2, i32 3
  br label %57

57:                                               ; preds = %48, %47
  %58 = phi i32 [ 5, %47 ], [ %56, %48 ]
  store i32 %58, ptr %3, align 4
  br label %59

59:                                               ; preds = %57, %36, %25, %14
  %60 = load i32, ptr %3, align 4
  ret i32 %60
}

; Function Attrs: nounwind optsize
define internal i32 @cell_type(ptr noundef %0) #0 {
  %2 = alloca i32, align 4
  %3 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !27
  %4 = load ptr, ptr %3, align 8, !tbaa !27
  %5 = getelementptr inbounds nuw %struct.Var, ptr %4, i32 0, i32 3
  %6 = load i8, ptr %5, align 1, !tbaa !133
  %7 = zext i8 %6 to i32
  %8 = and i32 %7, 4
  %9 = icmp ne i32 %8, 0
  br i1 %9, label %10, label %11

10:                                               ; preds = %1
  store i32 4, ptr %2, align 4
  br label %20

11:                                               ; preds = %1
  %12 = load ptr, ptr %3, align 8, !tbaa !27
  %13 = getelementptr inbounds nuw %struct.Var, ptr %12, i32 0, i32 3
  %14 = load i8, ptr %13, align 1, !tbaa !133
  %15 = zext i8 %14 to i32
  %16 = and i32 %15, 3
  switch i32 %16, label %19 [
    i32 2, label %17
    i32 1, label %18
  ]

17:                                               ; preds = %11
  store i32 5, ptr %2, align 4
  br label %20

18:                                               ; preds = %11
  store i32 2, ptr %2, align 4
  br label %20

19:                                               ; preds = %11
  store i32 3, ptr %2, align 4
  br label %20

20:                                               ; preds = %19, %18, %17, %10
  %21 = load i32, ptr %2, align 4
  ret i32 %21
}

; Function Attrs: nounwind optsize
define dso_local ptr @insp_name(ptr noundef %0, ptr noundef %1, i32 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca ptr, align 8
  store ptr %0, ptr %4, align 8, !tbaa !14
  store ptr %1, ptr %5, align 8, !tbaa !23
  store i32 %2, ptr %6, align 4, !tbaa !17
  %8 = load ptr, ptr %4, align 8, !tbaa !14
  %9 = getelementptr inbounds nuw %struct.Session, ptr %8, i32 0, i32 36
  %10 = load i32, ptr %6, align 4, !tbaa !17
  %11 = call ptr @symb_text(ptr noundef %9, i32 noundef %10) #6
  store ptr %11, ptr %7, align 8, !tbaa !23
  %12 = load ptr, ptr %5, align 8, !tbaa !23
  %13 = load ptr, ptr %7, align 8, !tbaa !23
  %14 = getelementptr inbounds i8, ptr %13, i64 1
  %15 = load ptr, ptr %7, align 8, !tbaa !23
  %16 = getelementptr inbounds i8, ptr %15, i64 0
  %17 = load i8, ptr %16, align 1, !tbaa !37
  %18 = zext i8 %17 to i64
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %12, ptr align 1 %14, i64 %18, i1 false)
  %19 = load ptr, ptr %5, align 8, !tbaa !23
  %20 = load ptr, ptr %7, align 8, !tbaa !23
  %21 = getelementptr inbounds i8, ptr %20, i64 0
  %22 = load i8, ptr %21, align 1, !tbaa !37
  %23 = zext i8 %22 to i32
  %24 = sext i32 %23 to i64
  %25 = getelementptr inbounds i8, ptr %19, i64 %24
  ret ptr %25
}

; Function Attrs: inlinehint nounwind optsize
define internal ptr @symb_text(ptr noundef %0, i32 noundef %1) #4 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !132
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !132
  %6 = getelementptr inbounds nuw %struct.Symb, ptr %5, i32 0, i32 3
  %7 = getelementptr inbounds nuw %struct.Table, ptr %6, i32 0, i32 9
  %8 = getelementptr inbounds [6 x i32], ptr %7, i64 0, i64 0
  %9 = load i32, ptr %8, align 4, !tbaa !17
  %10 = load ptr, ptr %3, align 8, !tbaa !132
  %11 = load i32, ptr %4, align 4, !tbaa !17
  %12 = call ptr @symb_name(ptr noundef %10, i32 noundef %11) #6
  %13 = getelementptr inbounds nuw %struct.Name, ptr %12, i32 0, i32 0
  %14 = load i32, ptr %13, align 1, !tbaa !149
  %15 = add i32 %9, %14
  %16 = call ptr @at(i32 noundef %15) #6
  ret ptr %16
}

; Function Attrs: nounwind optsize
define dso_local i1 @insp_is(ptr noundef %0, ptr noundef %1, ptr noundef %2, i32 noundef %3, i8 noundef %4) #0 {
  %6 = alloca i1, align 1
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca ptr, align 8
  %10 = alloca i32, align 4
  %11 = alloca i8, align 1
  %12 = alloca ptr, align 8
  %13 = alloca ptr, align 8
  %14 = alloca i32, align 4
  store ptr %0, ptr %7, align 8, !tbaa !14
  store ptr %1, ptr %8, align 8, !tbaa !27
  store ptr %2, ptr %9, align 8, !tbaa !23
  store i32 %3, ptr %10, align 4, !tbaa !17
  store i8 %4, ptr %11, align 1, !tbaa !37
  %15 = load ptr, ptr %7, align 8, !tbaa !14
  %16 = getelementptr inbounds nuw %struct.Session, ptr %15, i32 0, i32 36
  %17 = load ptr, ptr %8, align 8, !tbaa !27
  %18 = getelementptr inbounds nuw %struct.InspVar, ptr %17, i32 0, i32 0
  %19 = load i32, ptr %18, align 4, !tbaa !49
  %20 = call ptr @symb_var(ptr noundef %16, i32 noundef %19) #6
  store ptr %20, ptr %12, align 8, !tbaa !27
  %21 = load i8, ptr %11, align 1, !tbaa !37
  %22 = zext i8 %21 to i32
  %23 = icmp ne i32 %22, 0
  br i1 %23, label %24, label %38

24:                                               ; preds = %5
  %25 = load i8, ptr %11, align 1, !tbaa !37
  %26 = zext i8 %25 to i32
  %27 = call ptr @strchr(ptr noundef @sfx_char, i32 noundef %26) #7
  %28 = ptrtoaddr ptr %27 to i64
  %29 = sub i64 %28, ptrtoaddr (ptr @sfx_char to i64)
  %30 = getelementptr inbounds [5 x i8], ptr @sfx_type, i64 0, i64 %29
  %31 = load i8, ptr %30, align 1, !tbaa !37
  %32 = zext i8 %31 to i32
  %33 = load ptr, ptr %12, align 8, !tbaa !27
  %34 = getelementptr inbounds nuw %struct.Var, ptr %33, i32 0, i32 1
  %35 = load i32, ptr %34, align 1, !tbaa !54
  %36 = icmp ne i32 %32, %35
  br i1 %36, label %37, label %38

37:                                               ; preds = %24
  store i1 false, ptr %6, align 1
  br label %81

38:                                               ; preds = %24, %5
  %39 = load ptr, ptr %7, align 8, !tbaa !14
  %40 = getelementptr inbounds nuw %struct.Session, ptr %39, i32 0, i32 36
  %41 = load ptr, ptr %12, align 8, !tbaa !27
  %42 = getelementptr inbounds nuw %struct.Var, ptr %41, i32 0, i32 2
  %43 = load i32, ptr %42, align 1, !tbaa !51
  %44 = call ptr @symb_text(ptr noundef %40, i32 noundef %43) #6
  store ptr %44, ptr %13, align 8, !tbaa !23
  %45 = load i32, ptr %10, align 4, !tbaa !17
  %46 = trunc i32 %45 to i8
  %47 = zext i8 %46 to i32
  %48 = load ptr, ptr %13, align 8, !tbaa !23
  %49 = getelementptr inbounds i8, ptr %48, i64 0
  %50 = load i8, ptr %49, align 1, !tbaa !37
  %51 = zext i8 %50 to i32
  %52 = icmp ne i32 %47, %51
  br i1 %52, label %53, label %54

53:                                               ; preds = %38
  store i1 false, ptr %6, align 1
  br label %81

54:                                               ; preds = %38
  store i32 0, ptr %14, align 4, !tbaa !17
  br label %55

55:                                               ; preds = %77, %54
  %56 = load i32, ptr %14, align 4, !tbaa !17
  %57 = load i32, ptr %10, align 4, !tbaa !17
  %58 = icmp ult i32 %56, %57
  br i1 %58, label %59, label %80

59:                                               ; preds = %55
  %60 = load ptr, ptr %9, align 8, !tbaa !23
  %61 = load i32, ptr %14, align 4, !tbaa !17
  %62 = zext i32 %61 to i64
  %63 = getelementptr inbounds nuw i8, ptr %60, i64 %62
  %64 = load i8, ptr %63, align 1, !tbaa !37
  %65 = call i8 @upcase(i8 noundef %64) #6
  %66 = zext i8 %65 to i32
  %67 = load ptr, ptr %13, align 8, !tbaa !23
  %68 = load i32, ptr %14, align 4, !tbaa !17
  %69 = add i32 1, %68
  %70 = zext i32 %69 to i64
  %71 = getelementptr inbounds nuw i8, ptr %67, i64 %70
  %72 = load i8, ptr %71, align 1, !tbaa !37
  %73 = zext i8 %72 to i32
  %74 = icmp ne i32 %66, %73
  br i1 %74, label %75, label %76

75:                                               ; preds = %59
  store i1 false, ptr %6, align 1
  br label %81

76:                                               ; preds = %59
  br label %77

77:                                               ; preds = %76
  %78 = load i32, ptr %14, align 4, !tbaa !17
  %79 = add i32 %78, 1
  store i32 %79, ptr %14, align 4, !tbaa !17
  br label %55, !llvm.loop !151

80:                                               ; preds = %55
  store i1 true, ptr %6, align 1
  br label %81

81:                                               ; preds = %80, %75, %53, %37
  %82 = load i1, ptr %6, align 1
  ret i1 %82
}

; Function Attrs: nounwind optsize willreturn memory(read)
declare ptr @strchr(ptr noundef, i32 noundef) #3

; Function Attrs: inlinehint nounwind optsize
define internal i8 @upcase(i8 noundef %0) #4 {
  %2 = alloca i8, align 1
  store i8 %0, ptr %2, align 1, !tbaa !37
  %3 = load i8, ptr %2, align 1, !tbaa !37
  %4 = zext i8 %3 to i32
  %5 = icmp sge i32 %4, 97
  br i1 %5, label %6, label %14

6:                                                ; preds = %1
  %7 = load i8, ptr %2, align 1, !tbaa !37
  %8 = zext i8 %7 to i32
  %9 = icmp sle i32 %8, 122
  br i1 %9, label %10, label %14

10:                                               ; preds = %6
  %11 = load i8, ptr %2, align 1, !tbaa !37
  %12 = zext i8 %11 to i32
  %13 = sub nsw i32 %12, 32
  br label %17

14:                                               ; preds = %6, %1
  %15 = load i8, ptr %2, align 1, !tbaa !37
  %16 = zext i8 %15 to i32
  br label %17

17:                                               ; preds = %14, %10
  %18 = phi i32 [ %13, %10 ], [ %16, %14 ]
  %19 = trunc i32 %18 to i8
  ret i8 %19
}

; Function Attrs: nounwind optsize
define dso_local i32 @insp_chars(ptr noundef %0, ptr noundef %1, ptr noundef %2, i32 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca ptr, align 8
  %10 = alloca ptr, align 8
  %11 = alloca i32, align 4
  %12 = alloca i32, align 4
  store ptr %0, ptr %5, align 8, !tbaa !14
  store ptr %1, ptr %6, align 8, !tbaa !27
  store ptr %2, ptr %7, align 8, !tbaa !23
  store i32 %3, ptr %8, align 4, !tbaa !17
  %13 = load ptr, ptr %6, align 8, !tbaa !27
  %14 = getelementptr inbounds nuw %struct.InspValue, ptr %13, i32 0, i32 3
  %15 = load i32, ptr %14, align 4, !tbaa !147
  %16 = call ptr @at(i32 noundef %15) #6
  store ptr %16, ptr %9, align 8, !tbaa !27
  %17 = load ptr, ptr %6, align 8, !tbaa !27
  %18 = getelementptr inbounds nuw %struct.InspValue, ptr %17, i32 0, i32 1
  %19 = load i16, ptr %18, align 2, !tbaa !143
  %20 = zext i16 %19 to i32
  %21 = icmp ne i32 %20, 0
  br i1 %21, label %22, label %27

22:                                               ; preds = %4
  %23 = load ptr, ptr %6, align 8, !tbaa !27
  %24 = getelementptr inbounds nuw %struct.InspValue, ptr %23, i32 0, i32 3
  %25 = load i32, ptr %24, align 4, !tbaa !147
  %26 = call ptr @at(i32 noundef %25) #6
  br label %32

27:                                               ; preds = %4
  %28 = load ptr, ptr %9, align 8, !tbaa !27
  %29 = getelementptr inbounds nuw %struct.Desc, ptr %28, i32 0, i32 1
  %30 = load i32, ptr %29, align 1, !tbaa !152
  %31 = call ptr @at(i32 noundef %30) #6
  br label %32

32:                                               ; preds = %27, %22
  %33 = phi ptr [ %26, %22 ], [ %31, %27 ]
  store ptr %33, ptr %10, align 8, !tbaa !23
  %34 = load ptr, ptr %6, align 8, !tbaa !27
  %35 = getelementptr inbounds nuw %struct.InspValue, ptr %34, i32 0, i32 1
  %36 = load i16, ptr %35, align 2, !tbaa !143
  %37 = zext i16 %36 to i32
  %38 = icmp ne i32 %37, 0
  br i1 %38, label %39, label %44

39:                                               ; preds = %32
  %40 = load ptr, ptr %6, align 8, !tbaa !27
  %41 = getelementptr inbounds nuw %struct.InspValue, ptr %40, i32 0, i32 1
  %42 = load i16, ptr %41, align 2, !tbaa !143
  %43 = zext i16 %42 to i32
  br label %49

44:                                               ; preds = %32
  %45 = load ptr, ptr %9, align 8, !tbaa !27
  %46 = getelementptr inbounds nuw %struct.Desc, ptr %45, i32 0, i32 0
  %47 = load i16, ptr %46, align 1, !tbaa !154
  %48 = zext i16 %47 to i32
  br label %49

49:                                               ; preds = %44, %39
  %50 = phi i32 [ %43, %39 ], [ %48, %44 ]
  store i32 %50, ptr %11, align 4, !tbaa !17
  store i32 0, ptr %12, align 4, !tbaa !17
  br label %51

51:                                               ; preds = %84, %49
  %52 = load i32, ptr %12, align 4, !tbaa !17
  %53 = load i32, ptr %11, align 4, !tbaa !17
  %54 = icmp ult i32 %52, %53
  br i1 %54, label %55, label %59

55:                                               ; preds = %51
  %56 = load i32, ptr %12, align 4, !tbaa !17
  %57 = load i32, ptr %8, align 4, !tbaa !17
  %58 = icmp ult i32 %56, %57
  br label %59

59:                                               ; preds = %55, %51
  %60 = phi i1 [ false, %51 ], [ %58, %55 ]
  br i1 %60, label %61, label %87

61:                                               ; preds = %59
  %62 = load ptr, ptr %10, align 8, !tbaa !23
  %63 = load i32, ptr %12, align 4, !tbaa !17
  %64 = zext i32 %63 to i64
  %65 = getelementptr inbounds nuw i8, ptr %62, i64 %64
  %66 = load i8, ptr %65, align 1, !tbaa !37
  %67 = zext i8 %66 to i32
  %68 = icmp ne i32 %67, 0
  br i1 %68, label %69, label %76

69:                                               ; preds = %61
  %70 = load ptr, ptr %10, align 8, !tbaa !23
  %71 = load i32, ptr %12, align 4, !tbaa !17
  %72 = zext i32 %71 to i64
  %73 = getelementptr inbounds nuw i8, ptr %70, i64 %72
  %74 = load i8, ptr %73, align 1, !tbaa !37
  %75 = zext i8 %74 to i32
  br label %77

76:                                               ; preds = %61
  br label %77

77:                                               ; preds = %76, %69
  %78 = phi i32 [ %75, %69 ], [ 32, %76 ]
  %79 = trunc i32 %78 to i8
  %80 = load ptr, ptr %7, align 8, !tbaa !23
  %81 = load i32, ptr %12, align 4, !tbaa !17
  %82 = zext i32 %81 to i64
  %83 = getelementptr inbounds nuw i8, ptr %80, i64 %82
  store i8 %79, ptr %83, align 1, !tbaa !37
  br label %84

84:                                               ; preds = %77
  %85 = load i32, ptr %12, align 4, !tbaa !17
  %86 = add i32 %85, 1
  store i32 %86, ptr %12, align 4, !tbaa !17
  br label %51, !llvm.loop !155

87:                                               ; preds = %59
  %88 = load i32, ptr %11, align 4, !tbaa !17
  ret i32 %88
}

; Function Attrs: inlinehint nounwind optsize
define internal ptr @at(i32 noundef %0) #4 {
  %2 = alloca i32, align 4
  store i32 %0, ptr %2, align 4, !tbaa !17
  %3 = load ptr, ptr @mem_base, align 8, !tbaa !23
  %4 = load i32, ptr %2, align 4, !tbaa !17
  %5 = zext i32 %4 to i64
  %6 = getelementptr inbounds nuw i8, ptr %3, i64 %5
  ret ptr %6
}

; Function Attrs: nounwind optsize
define dso_local ptr @insp_text(ptr noundef %0, ptr noundef %1, ptr noundef %2, i32 noundef %3) #0 {
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca ptr, align 8
  %9 = alloca i32, align 4
  %10 = alloca [32 x i8], align 1
  %11 = alloca i32, align 4
  %12 = alloca double, align 8
  %13 = alloca i32, align 4
  %14 = alloca ptr, align 8
  store ptr %0, ptr %6, align 8, !tbaa !14
  store ptr %1, ptr %7, align 8, !tbaa !27
  store ptr %2, ptr %8, align 8, !tbaa !23
  store i32 %3, ptr %9, align 4, !tbaa !17
  %15 = load ptr, ptr %7, align 8, !tbaa !27
  %16 = getelementptr inbounds nuw %struct.InspValue, ptr %15, i32 0, i32 2
  %17 = load i32, ptr %16, align 4, !tbaa !144
  switch i32 %17, label %72 [
    i32 4, label %18
    i32 3, label %26
    i32 0, label %26
    i32 5, label %33
    i32 6, label %56
    i32 7, label %64
  ]

18:                                               ; preds = %4
  %19 = load ptr, ptr %7, align 8, !tbaa !27
  %20 = getelementptr inbounds nuw %struct.InspValue, ptr %19, i32 0, i32 3
  %21 = load i32, ptr %20, align 4, !tbaa !147
  %22 = call ptr @at(i32 noundef %21) #6
  call void @llvm.memcpy.p0.p0.i64(ptr align 8 %12, ptr align 1 %22, i64 8, i1 false)
  %23 = load double, ptr %12, align 8, !tbaa !156
  %24 = getelementptr inbounds [32 x i8], ptr %10, i64 0, i64 0
  %25 = call i32 @dubl_fmt(double noundef %23, ptr noundef %24) #6
  store i32 %25, ptr %11, align 4, !tbaa !17
  br label %80

26:                                               ; preds = %4, %4
  %27 = load ptr, ptr %7, align 8, !tbaa !27
  %28 = getelementptr inbounds nuw %struct.InspValue, ptr %27, i32 0, i32 3
  %29 = load i32, ptr %28, align 4, !tbaa !147
  %30 = call i32 @rd32(i32 noundef %29) #6
  %31 = getelementptr inbounds [32 x i8], ptr %10, i64 0, i64 0
  %32 = call i32 @dubl_fmtf(i32 noundef %30, ptr noundef %31) #6
  store i32 %32, ptr %11, align 4, !tbaa !17
  br label %80

33:                                               ; preds = %4
  %34 = load ptr, ptr %8, align 8, !tbaa !23
  %35 = getelementptr inbounds nuw i8, ptr %34, i32 1
  store ptr %35, ptr %8, align 8, !tbaa !23
  store i8 34, ptr %34, align 1, !tbaa !37
  %36 = load ptr, ptr %6, align 8, !tbaa !14
  %37 = load ptr, ptr %7, align 8, !tbaa !27
  %38 = load ptr, ptr %8, align 8, !tbaa !23
  %39 = load i32, ptr %9, align 4, !tbaa !17
  %40 = call i32 @insp_chars(ptr noundef %36, ptr noundef %37, ptr noundef %38, i32 noundef %39) #6
  store i32 %40, ptr %13, align 4, !tbaa !17
  %41 = load i32, ptr %13, align 4, !tbaa !17
  %42 = load i32, ptr %9, align 4, !tbaa !17
  %43 = icmp ult i32 %41, %42
  br i1 %43, label %44, label %46

44:                                               ; preds = %33
  %45 = load i32, ptr %13, align 4, !tbaa !17
  br label %48

46:                                               ; preds = %33
  %47 = load i32, ptr %9, align 4, !tbaa !17
  br label %48

48:                                               ; preds = %46, %44
  %49 = phi i32 [ %45, %44 ], [ %47, %46 ]
  %50 = load ptr, ptr %8, align 8, !tbaa !23
  %51 = zext i32 %49 to i64
  %52 = getelementptr inbounds nuw i8, ptr %50, i64 %51
  store ptr %52, ptr %8, align 8, !tbaa !23
  %53 = load ptr, ptr %8, align 8, !tbaa !23
  %54 = getelementptr inbounds nuw i8, ptr %53, i32 1
  store ptr %54, ptr %8, align 8, !tbaa !23
  store i8 34, ptr %53, align 1, !tbaa !37
  %55 = load ptr, ptr %8, align 8, !tbaa !23
  store ptr %55, ptr %5, align 8
  br label %100

56:                                               ; preds = %4
  %57 = load ptr, ptr %7, align 8, !tbaa !27
  %58 = getelementptr inbounds nuw %struct.InspValue, ptr %57, i32 0, i32 3
  %59 = load i32, ptr %58, align 4, !tbaa !147
  %60 = call i16 @rd16(i32 noundef %59) #6
  %61 = sitofp i16 %60 to double
  %62 = getelementptr inbounds [32 x i8], ptr %10, i64 0, i64 0
  %63 = call i32 @dubl_fmt(double noundef %61, ptr noundef %62) #6
  store i32 %63, ptr %11, align 4, !tbaa !17
  br label %80

64:                                               ; preds = %4
  %65 = load ptr, ptr %7, align 8, !tbaa !27
  %66 = getelementptr inbounds nuw %struct.InspValue, ptr %65, i32 0, i32 3
  %67 = load i32, ptr %66, align 4, !tbaa !147
  %68 = call i8 @rd8(i32 noundef %67) #6
  %69 = uitofp i8 %68 to double
  %70 = getelementptr inbounds [32 x i8], ptr %10, i64 0, i64 0
  %71 = call i32 @dubl_fmt(double noundef %69, ptr noundef %70) #6
  store i32 %71, ptr %11, align 4, !tbaa !17
  br label %80

72:                                               ; preds = %4
  %73 = load ptr, ptr %7, align 8, !tbaa !27
  %74 = getelementptr inbounds nuw %struct.InspValue, ptr %73, i32 0, i32 3
  %75 = load i32, ptr %74, align 4, !tbaa !147
  %76 = call i32 @rd32(i32 noundef %75) #6
  %77 = sitofp i32 %76 to double
  %78 = getelementptr inbounds [32 x i8], ptr %10, i64 0, i64 0
  %79 = call i32 @dubl_fmt(double noundef %77, ptr noundef %78) #6
  store i32 %79, ptr %11, align 4, !tbaa !17
  br label %80

80:                                               ; preds = %72, %64, %56, %26, %18
  %81 = getelementptr inbounds [32 x i8], ptr %10, i64 0, i64 0
  store ptr %81, ptr %14, align 8, !tbaa !23
  %82 = load ptr, ptr %14, align 8, !tbaa !23
  %83 = load i8, ptr %82, align 1, !tbaa !37
  %84 = zext i8 %83 to i32
  %85 = icmp eq i32 %84, 32
  br i1 %85, label %86, label %91

86:                                               ; preds = %80
  %87 = load ptr, ptr %14, align 8, !tbaa !23
  %88 = getelementptr inbounds nuw i8, ptr %87, i32 1
  store ptr %88, ptr %14, align 8, !tbaa !23
  %89 = load i32, ptr %11, align 4, !tbaa !17
  %90 = add i32 %89, -1
  store i32 %90, ptr %11, align 4, !tbaa !17
  br label %91

91:                                               ; preds = %86, %80
  %92 = load ptr, ptr %8, align 8, !tbaa !23
  %93 = load ptr, ptr %14, align 8, !tbaa !23
  %94 = load i32, ptr %11, align 4, !tbaa !17
  %95 = zext i32 %94 to i64
  call void @llvm.memcpy.p0.p0.i64(ptr align 1 %92, ptr align 1 %93, i64 %95, i1 false)
  %96 = load ptr, ptr %8, align 8, !tbaa !23
  %97 = load i32, ptr %11, align 4, !tbaa !17
  %98 = zext i32 %97 to i64
  %99 = getelementptr inbounds nuw i8, ptr %96, i64 %98
  store ptr %99, ptr %5, align 8
  br label %100

100:                                              ; preds = %91, %48
  %101 = load ptr, ptr %5, align 8
  ret ptr %101
}

; Function Attrs: optsize
declare i32 @dubl_fmt(double noundef, ptr noundef) #1

; Function Attrs: optsize
declare i32 @dubl_fmtf(i32 noundef, ptr noundef) #1

; Function Attrs: inlinehint nounwind optsize
define internal i32 @rd32(i32 noundef %0) #4 {
  %2 = alloca i32, align 4
  store i32 %0, ptr %2, align 4, !tbaa !17
  %3 = load i32, ptr %2, align 4, !tbaa !17
  %4 = call ptr @at(i32 noundef %3) #6
  %5 = call i32 @load32(ptr noundef %4) #6
  ret i32 %5
}

; Function Attrs: inlinehint nounwind optsize
define internal i16 @rd16(i32 noundef %0) #4 {
  %2 = alloca i32, align 4
  store i32 %0, ptr %2, align 4, !tbaa !17
  %3 = load i32, ptr %2, align 4, !tbaa !17
  %4 = call ptr @at(i32 noundef %3) #6
  %5 = call i16 @load16(ptr noundef %4) #6
  ret i16 %5
}

; Function Attrs: inlinehint nounwind optsize
define internal i8 @rd8(i32 noundef %0) #4 {
  %2 = alloca i32, align 4
  store i32 %0, ptr %2, align 4, !tbaa !17
  %3 = load i32, ptr %2, align 4, !tbaa !17
  %4 = call ptr @at(i32 noundef %3) #6
  %5 = load i8, ptr %4, align 1, !tbaa !37
  ret i8 %5
}

; Function Attrs: nounwind optsize
define dso_local i32 @insp_type(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !14
  store ptr %1, ptr %4, align 8, !tbaa !27
  %5 = load ptr, ptr %3, align 8, !tbaa !14
  %6 = getelementptr inbounds nuw %struct.Session, ptr %5, i32 0, i32 11
  %7 = load ptr, ptr %4, align 8, !tbaa !27
  %8 = getelementptr inbounds nuw %struct.InspValue, ptr %7, i32 0, i32 2
  %9 = load i32, ptr %8, align 4, !tbaa !144
  %10 = sub i32 %9, 64
  %11 = call ptr @decl_type(ptr noundef %6, i32 noundef %10) #6
  %12 = getelementptr inbounds nuw %struct.TypeDef, ptr %11, i32 0, i32 0
  %13 = load i32, ptr %12, align 8, !tbaa !158
  ret i32 %13
}

; Function Attrs: inlinehint nounwind optsize
define internal ptr @decl_type(ptr noundef %0, i32 noundef %1) #4 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !27
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !27
  %6 = getelementptr inbounds nuw %struct.Decl, ptr %5, i32 0, i32 19
  %7 = load i32, ptr %4, align 4, !tbaa !17
  %8 = call ptr @btab_at(ptr noundef %6, i32 noundef %7) #6
  ret ptr %8
}

; Function Attrs: nounwind optsize
define dso_local i32 @insp_nfields(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !14
  store ptr %1, ptr %4, align 8, !tbaa !27
  %5 = load ptr, ptr %3, align 8, !tbaa !14
  %6 = getelementptr inbounds nuw %struct.Session, ptr %5, i32 0, i32 11
  %7 = load ptr, ptr %4, align 8, !tbaa !27
  %8 = getelementptr inbounds nuw %struct.InspValue, ptr %7, i32 0, i32 2
  %9 = load i32, ptr %8, align 4, !tbaa !144
  %10 = sub i32 %9, 64
  %11 = call ptr @decl_type(ptr noundef %6, i32 noundef %10) #6
  %12 = getelementptr inbounds nuw %struct.TypeDef, ptr %11, i32 0, i32 1
  %13 = load i16, ptr %12, align 4, !tbaa !160
  %14 = zext i16 %13 to i32
  ret i32 %14
}

; Function Attrs: nounwind optsize
define dso_local [2 x i64] @insp_field(ptr noundef %0, ptr noundef %1, i32 noundef %2, ptr noundef %3) #0 {
  %5 = alloca %struct.InspValue, align 4
  %6 = alloca ptr, align 8
  %7 = alloca ptr, align 8
  %8 = alloca i32, align 4
  %9 = alloca ptr, align 8
  %10 = alloca i32, align 4
  %11 = alloca ptr, align 8
  %12 = alloca i32, align 4
  %13 = alloca i32, align 4
  store ptr %0, ptr %6, align 8, !tbaa !14
  store ptr %1, ptr %7, align 8, !tbaa !27
  store i32 %2, ptr %8, align 4, !tbaa !17
  store ptr %3, ptr %9, align 8, !tbaa !161
  %14 = load ptr, ptr %7, align 8, !tbaa !27
  %15 = getelementptr inbounds nuw %struct.InspValue, ptr %14, i32 0, i32 2
  %16 = load i32, ptr %15, align 4, !tbaa !144
  %17 = sub i32 %16, 64
  store i32 %17, ptr %10, align 4, !tbaa !17
  %18 = load ptr, ptr %6, align 8, !tbaa !14
  %19 = getelementptr inbounds nuw %struct.Session, ptr %18, i32 0, i32 11
  %20 = load i32, ptr %10, align 4, !tbaa !17
  %21 = call ptr @decl_type(ptr noundef %19, i32 noundef %20) #6
  %22 = getelementptr inbounds nuw %struct.TypeDef, ptr %21, i32 0, i32 4
  %23 = load ptr, ptr %22, align 8, !tbaa !162
  %24 = load i32, ptr %8, align 4, !tbaa !17
  %25 = zext i32 %24 to i64
  %26 = getelementptr inbounds nuw %struct.Field, ptr %23, i64 %25
  store ptr %26, ptr %11, align 8, !tbaa !27
  %27 = load ptr, ptr %7, align 8, !tbaa !27
  %28 = getelementptr inbounds nuw %struct.InspValue, ptr %27, i32 0, i32 3
  %29 = load i32, ptr %28, align 4, !tbaa !147
  %30 = load ptr, ptr %11, align 8, !tbaa !27
  %31 = getelementptr inbounds nuw %struct.Field, ptr %30, i32 0, i32 3
  %32 = load i32, ptr %31, align 4, !tbaa !163
  %33 = add i32 %29, %32
  store i32 %33, ptr %12, align 4, !tbaa !17
  %34 = load ptr, ptr %11, align 8, !tbaa !27
  %35 = call i32 @decl_fieldtype(ptr noundef %34) #6
  store i32 %35, ptr %13, align 4, !tbaa !17
  %36 = load ptr, ptr %11, align 8, !tbaa !27
  %37 = getelementptr inbounds nuw %struct.Field, ptr %36, i32 0, i32 0
  %38 = load i32, ptr %37, align 4, !tbaa !165
  %39 = load ptr, ptr %9, align 8, !tbaa !161
  store i32 %38, ptr %39, align 4, !tbaa !17
  %40 = load ptr, ptr %11, align 8, !tbaa !27
  %41 = getelementptr inbounds nuw %struct.Field, ptr %40, i32 0, i32 5
  %42 = load i8, ptr %41, align 2, !tbaa !166
  %43 = icmp ne i8 %42, 0
  br i1 %43, label %44, label %59

44:                                               ; preds = %4
  %45 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 0
  store i8 3, ptr %45, align 4, !tbaa !141
  %46 = getelementptr i8, ptr %5, i64 1
  call void @llvm.memset.p0.i64(ptr align 1 %46, i8 0, i64 1, i1 false)
  %47 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 1
  %48 = load ptr, ptr %11, align 8, !tbaa !27
  %49 = getelementptr inbounds nuw %struct.Field, ptr %48, i32 0, i32 4
  %50 = load i16, ptr %49, align 4, !tbaa !167
  store i16 %50, ptr %47, align 2, !tbaa !143
  %51 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 2
  %52 = load i32, ptr %13, align 4, !tbaa !17
  store i32 %52, ptr %51, align 4, !tbaa !144
  %53 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 3
  %54 = load i32, ptr %12, align 4, !tbaa !17
  store i32 %54, ptr %53, align 4, !tbaa !147
  %55 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 4
  %56 = load i32, ptr %10, align 4, !tbaa !17
  %57 = load i32, ptr %8, align 4, !tbaa !17
  %58 = call i32 @decl_fieldkey(i32 noundef %56, i32 noundef %57) #6
  store i32 %58, ptr %55, align 4, !tbaa !148
  br label %102

59:                                               ; preds = %4
  %60 = load ptr, ptr %11, align 8, !tbaa !27
  %61 = getelementptr inbounds nuw %struct.Field, ptr %60, i32 0, i32 6
  %62 = load i8, ptr %61, align 1, !tbaa !168, !range !169, !noundef !170
  %63 = trunc i8 %62 to i1
  br i1 %63, label %64, label %76

64:                                               ; preds = %59
  %65 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 0
  store i8 3, ptr %65, align 4, !tbaa !141
  %66 = getelementptr i8, ptr %5, i64 1
  call void @llvm.memset.p0.i64(ptr align 1 %66, i8 0, i64 1, i1 false)
  %67 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 1
  store i16 0, ptr %67, align 2, !tbaa !143
  %68 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 2
  %69 = load i32, ptr %13, align 4, !tbaa !17
  store i32 %69, ptr %68, align 4, !tbaa !144
  %70 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 3
  %71 = load i32, ptr %12, align 4, !tbaa !17
  %72 = call ptr @at(i32 noundef %71) #6
  %73 = getelementptr inbounds nuw %struct.ArrSlot, ptr %72, i32 0, i32 0
  %74 = load i32, ptr %73, align 4, !tbaa !171
  store i32 %74, ptr %70, align 4, !tbaa !147
  %75 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 4
  store i32 0, ptr %75, align 4, !tbaa !148
  br label %102

76:                                               ; preds = %59
  %77 = load ptr, ptr %11, align 8, !tbaa !27
  %78 = getelementptr inbounds nuw %struct.Field, ptr %77, i32 0, i32 2
  %79 = load i32, ptr %78, align 4, !tbaa !172
  %80 = icmp ne i32 %79, 0
  br i1 %80, label %81, label %90

81:                                               ; preds = %76
  %82 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 0
  store i8 2, ptr %82, align 4, !tbaa !141
  %83 = getelementptr i8, ptr %5, i64 1
  call void @llvm.memset.p0.i64(ptr align 1 %83, i8 0, i64 1, i1 false)
  %84 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 1
  store i16 0, ptr %84, align 2, !tbaa !143
  %85 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 2
  %86 = load i32, ptr %13, align 4, !tbaa !17
  store i32 %86, ptr %85, align 4, !tbaa !144
  %87 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 3
  %88 = load i32, ptr %12, align 4, !tbaa !17
  store i32 %88, ptr %87, align 4, !tbaa !147
  %89 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 4
  store i32 0, ptr %89, align 4, !tbaa !148
  br label %102

90:                                               ; preds = %76
  %91 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 0
  store i8 1, ptr %91, align 4, !tbaa !141
  %92 = getelementptr i8, ptr %5, i64 1
  call void @llvm.memset.p0.i64(ptr align 1 %92, i8 0, i64 1, i1 false)
  %93 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 1
  %94 = load ptr, ptr %11, align 8, !tbaa !27
  %95 = getelementptr inbounds nuw %struct.Field, ptr %94, i32 0, i32 4
  %96 = load i16, ptr %95, align 4, !tbaa !167
  store i16 %96, ptr %93, align 2, !tbaa !143
  %97 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 2
  %98 = load i32, ptr %13, align 4, !tbaa !17
  store i32 %98, ptr %97, align 4, !tbaa !144
  %99 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 3
  %100 = load i32, ptr %12, align 4, !tbaa !17
  store i32 %100, ptr %99, align 4, !tbaa !147
  %101 = getelementptr inbounds nuw %struct.InspValue, ptr %5, i32 0, i32 4
  store i32 0, ptr %101, align 4, !tbaa !148
  br label %102

102:                                              ; preds = %90, %81, %64, %44
  %103 = load [2 x i64], ptr %5, align 4
  ret [2 x i64] %103
}

; Function Attrs: inlinehint nounwind optsize
define internal i32 @decl_fieldtype(ptr noundef %0) #4 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !27
  %3 = load ptr, ptr %2, align 8, !tbaa !27
  %4 = getelementptr inbounds nuw %struct.Field, ptr %3, i32 0, i32 2
  %5 = load i32, ptr %4, align 4, !tbaa !172
  %6 = icmp ne i32 %5, 0
  br i1 %6, label %7, label %12

7:                                                ; preds = %1
  %8 = load ptr, ptr %2, align 8, !tbaa !27
  %9 = getelementptr inbounds nuw %struct.Field, ptr %8, i32 0, i32 2
  %10 = load i32, ptr %9, align 4, !tbaa !172
  %11 = add i32 64, %10
  br label %16

12:                                               ; preds = %1
  %13 = load ptr, ptr %2, align 8, !tbaa !27
  %14 = getelementptr inbounds nuw %struct.Field, ptr %13, i32 0, i32 1
  %15 = load i32, ptr %14, align 4, !tbaa !173
  br label %16

16:                                               ; preds = %12, %7
  %17 = phi i32 [ %11, %7 ], [ %15, %12 ]
  ret i32 %17
}

; Function Attrs: inlinehint nounwind optsize
define internal i32 @decl_fieldkey(i32 noundef %0, i32 noundef %1) #4 {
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
define dso_local i8 @insp_dims(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca %struct.ArrView, align 8
  store ptr %0, ptr %3, align 8, !tbaa !14
  store ptr %1, ptr %4, align 8, !tbaa !27
  %6 = load ptr, ptr %3, align 8, !tbaa !14
  %7 = load ptr, ptr %4, align 8, !tbaa !27
  call void @view(ptr dead_on_unwind writable sret(%struct.ArrView) align 8 %5, ptr noundef %6, ptr noundef %7) #6
  %8 = getelementptr inbounds nuw %struct.ArrView, ptr %5, i32 0, i32 2
  %9 = load i8, ptr %8, align 8, !tbaa !174
  ret i8 %9
}

; Function Attrs: nounwind optsize
define internal void @view(ptr dead_on_unwind noalias writable sret(%struct.ArrView) align 8 %0, ptr noundef %1, ptr noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  store ptr %1, ptr %4, align 8, !tbaa !14
  store ptr %2, ptr %5, align 8, !tbaa !27
  %6 = load ptr, ptr %5, align 8, !tbaa !27
  %7 = getelementptr inbounds nuw %struct.InspValue, ptr %6, i32 0, i32 4
  %8 = load i32, ptr %7, align 4, !tbaa !148
  %9 = icmp ne i32 %8, 0
  br i1 %9, label %10, label %19

10:                                               ; preds = %3
  %11 = load ptr, ptr %4, align 8, !tbaa !14
  %12 = getelementptr inbounds nuw %struct.Session, ptr %11, i32 0, i32 3
  %13 = load ptr, ptr %5, align 8, !tbaa !27
  %14 = getelementptr inbounds nuw %struct.InspValue, ptr %13, i32 0, i32 3
  %15 = load i32, ptr %14, align 4, !tbaa !147
  %16 = load ptr, ptr %5, align 8, !tbaa !27
  %17 = getelementptr inbounds nuw %struct.InspValue, ptr %16, i32 0, i32 4
  %18 = load i32, ptr %17, align 4, !tbaa !148
  call void @arry_view_field(ptr dead_on_unwind writable sret(%struct.ArrView) align 8 %0, ptr noundef %12, i32 noundef %15, i32 noundef %18) #6
  br label %35

19:                                               ; preds = %3
  %20 = load ptr, ptr %5, align 8, !tbaa !27
  %21 = getelementptr inbounds nuw %struct.InspValue, ptr %20, i32 0, i32 3
  %22 = load i32, ptr %21, align 4, !tbaa !147
  %23 = icmp ne i32 %22, 0
  br i1 %23, label %24, label %28

24:                                               ; preds = %19
  %25 = load ptr, ptr %5, align 8, !tbaa !27
  %26 = getelementptr inbounds nuw %struct.InspValue, ptr %25, i32 0, i32 3
  %27 = load i32, ptr %26, align 4, !tbaa !147
  call void @arry_view(ptr dead_on_unwind writable sret(%struct.ArrView) align 8 %0, i32 noundef %27) #6
  br label %34

28:                                               ; preds = %19
  call void @llvm.memset.p0.i64(ptr align 8 %0, i8 0, i64 32, i1 false)
  %29 = getelementptr inbounds nuw %struct.ArrView, ptr %0, i32 0, i32 0
  %30 = getelementptr inbounds nuw %struct.ArrView, ptr %0, i32 0, i32 1
  %31 = getelementptr inbounds nuw %struct.ArrView, ptr %0, i32 0, i32 2
  %32 = getelementptr inbounds nuw %struct.ArrView, ptr %0, i32 0, i32 3
  %33 = getelementptr inbounds nuw %struct.ArrView, ptr %0, i32 0, i32 4
  br label %34

34:                                               ; preds = %28, %24
  br label %35

35:                                               ; preds = %34, %10
  ret void
}

; Function Attrs: nounwind optsize
define dso_local i32 @insp_lbound(ptr noundef %0, ptr noundef %1, i8 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i8, align 1
  %7 = alloca %struct.ArrView, align 8
  store ptr %0, ptr %4, align 8, !tbaa !14
  store ptr %1, ptr %5, align 8, !tbaa !27
  store i8 %2, ptr %6, align 1, !tbaa !37
  %8 = load ptr, ptr %4, align 8, !tbaa !14
  %9 = load ptr, ptr %5, align 8, !tbaa !27
  call void @view(ptr dead_on_unwind writable sret(%struct.ArrView) align 8 %7, ptr noundef %8, ptr noundef %9) #6
  %10 = load i8, ptr %6, align 1, !tbaa !37
  %11 = zext i8 %10 to i32
  %12 = call i32 @arry_view_lbound(ptr noundef %7, i32 noundef %11) #6
  ret i32 %12
}

; Function Attrs: optsize
declare i32 @arry_view_lbound(ptr noundef, i32 noundef) #1

; Function Attrs: nounwind optsize
define dso_local i32 @insp_count(ptr noundef %0, ptr noundef %1, i8 noundef %2) #0 {
  %4 = alloca ptr, align 8
  %5 = alloca ptr, align 8
  %6 = alloca i8, align 1
  %7 = alloca %struct.ArrView, align 8
  store ptr %0, ptr %4, align 8, !tbaa !14
  store ptr %1, ptr %5, align 8, !tbaa !27
  store i8 %2, ptr %6, align 1, !tbaa !37
  %8 = load ptr, ptr %4, align 8, !tbaa !14
  %9 = load ptr, ptr %5, align 8, !tbaa !27
  call void @view(ptr dead_on_unwind writable sret(%struct.ArrView) align 8 %7, ptr noundef %8, ptr noundef %9) #6
  %10 = load i8, ptr %6, align 1, !tbaa !37
  %11 = zext i8 %10 to i32
  %12 = call i32 @arry_view_count(ptr noundef %7, i32 noundef %11) #6
  ret i32 %12
}

; Function Attrs: optsize
declare i32 @arry_view_count(ptr noundef, i32 noundef) #1

; Function Attrs: nounwind optsize
define dso_local i32 @insp_elems(ptr noundef %0, ptr noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca ptr, align 8
  %5 = alloca %struct.ArrView, align 8
  store ptr %0, ptr %3, align 8, !tbaa !14
  store ptr %1, ptr %4, align 8, !tbaa !27
  %6 = load ptr, ptr %3, align 8, !tbaa !14
  %7 = load ptr, ptr %4, align 8, !tbaa !27
  call void @view(ptr dead_on_unwind writable sret(%struct.ArrView) align 8 %5, ptr noundef %6, ptr noundef %7) #6
  %8 = getelementptr inbounds nuw %struct.ArrView, ptr %5, i32 0, i32 2
  %9 = load i8, ptr %8, align 8, !tbaa !174
  %10 = zext i8 %9 to i32
  %11 = icmp ne i32 %10, 0
  br i1 %11, label %12, label %14

12:                                               ; preds = %2
  %13 = call i32 @arry_view_elems(ptr noundef %5) #6
  br label %15

14:                                               ; preds = %2
  br label %15

15:                                               ; preds = %14, %12
  %16 = phi i32 [ %13, %12 ], [ 0, %14 ]
  ret i32 %16
}

; Function Attrs: optsize
declare i32 @arry_view_elems(ptr noundef) #1

; Function Attrs: nounwind optsize
define dso_local [2 x i64] @insp_elem(ptr noundef %0, ptr noundef %1, i32 noundef %2) #0 {
  %4 = alloca %struct.InspValue, align 4
  %5 = alloca ptr, align 8
  %6 = alloca ptr, align 8
  %7 = alloca i32, align 4
  %8 = alloca %struct.ArrView, align 8
  %9 = alloca i32, align 4
  %10 = alloca i32, align 4
  store ptr %0, ptr %5, align 8, !tbaa !14
  store ptr %1, ptr %6, align 8, !tbaa !27
  store i32 %2, ptr %7, align 4, !tbaa !17
  %11 = load ptr, ptr %5, align 8, !tbaa !14
  %12 = load ptr, ptr %6, align 8, !tbaa !27
  call void @view(ptr dead_on_unwind writable sret(%struct.ArrView) align 8 %8, ptr noundef %11, ptr noundef %12) #6
  %13 = load ptr, ptr %6, align 8, !tbaa !27
  %14 = getelementptr inbounds nuw %struct.InspValue, ptr %13, i32 0, i32 1
  %15 = load i16, ptr %14, align 2, !tbaa !143
  %16 = zext i16 %15 to i32
  %17 = icmp ne i32 %16, 0
  br i1 %17, label %18, label %23

18:                                               ; preds = %3
  %19 = load ptr, ptr %6, align 8, !tbaa !27
  %20 = getelementptr inbounds nuw %struct.InspValue, ptr %19, i32 0, i32 1
  %21 = load i16, ptr %20, align 2, !tbaa !143
  %22 = zext i16 %21 to i32
  br label %29

23:                                               ; preds = %3
  %24 = load ptr, ptr %5, align 8, !tbaa !14
  %25 = getelementptr inbounds nuw %struct.Session, ptr %24, i32 0, i32 11
  %26 = getelementptr inbounds nuw %struct.ArrView, ptr %8, i32 0, i32 1
  %27 = load i32, ptr %26, align 4, !tbaa !175
  %28 = call i32 @arry_et_size(ptr noundef %25, i32 noundef %27) #6
  br label %29

29:                                               ; preds = %23, %18
  %30 = phi i32 [ %22, %18 ], [ %28, %23 ]
  store i32 %30, ptr %9, align 4, !tbaa !17
  %31 = getelementptr inbounds nuw %struct.ArrView, ptr %8, i32 0, i32 0
  %32 = load i32, ptr %31, align 8, !tbaa !145
  %33 = load i32, ptr %7, align 4, !tbaa !17
  %34 = load i32, ptr %9, align 4, !tbaa !17
  %35 = mul i32 %33, %34
  %36 = add i32 %32, %35
  store i32 %36, ptr %10, align 4, !tbaa !17
  %37 = getelementptr inbounds nuw %struct.ArrView, ptr %8, i32 0, i32 1
  %38 = load i32, ptr %37, align 4, !tbaa !175
  %39 = icmp uge i32 %38, 64
  br i1 %39, label %40, label %50

40:                                               ; preds = %29
  %41 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 0
  store i8 2, ptr %41, align 4, !tbaa !141
  %42 = getelementptr i8, ptr %4, i64 1
  call void @llvm.memset.p0.i64(ptr align 1 %42, i8 0, i64 1, i1 false)
  %43 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 1
  store i16 0, ptr %43, align 2, !tbaa !143
  %44 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 2
  %45 = getelementptr inbounds nuw %struct.ArrView, ptr %8, i32 0, i32 1
  %46 = load i32, ptr %45, align 4, !tbaa !175
  store i32 %46, ptr %44, align 4, !tbaa !144
  %47 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 3
  %48 = load i32, ptr %10, align 4, !tbaa !17
  store i32 %48, ptr %47, align 4, !tbaa !147
  %49 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 4
  store i32 0, ptr %49, align 4, !tbaa !148
  br label %63

50:                                               ; preds = %29
  %51 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 0
  store i8 1, ptr %51, align 4, !tbaa !141
  %52 = getelementptr i8, ptr %4, i64 1
  call void @llvm.memset.p0.i64(ptr align 1 %52, i8 0, i64 1, i1 false)
  %53 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 1
  %54 = load ptr, ptr %6, align 8, !tbaa !27
  %55 = getelementptr inbounds nuw %struct.InspValue, ptr %54, i32 0, i32 1
  %56 = load i16, ptr %55, align 2, !tbaa !143
  store i16 %56, ptr %53, align 2, !tbaa !143
  %57 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 2
  %58 = getelementptr inbounds nuw %struct.ArrView, ptr %8, i32 0, i32 1
  %59 = load i32, ptr %58, align 4, !tbaa !175
  store i32 %59, ptr %57, align 4, !tbaa !144
  %60 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 3
  %61 = load i32, ptr %10, align 4, !tbaa !17
  store i32 %61, ptr %60, align 4, !tbaa !147
  %62 = getelementptr inbounds nuw %struct.InspValue, ptr %4, i32 0, i32 4
  store i32 0, ptr %62, align 4, !tbaa !148
  br label %63

63:                                               ; preds = %50, %40
  %64 = load [2 x i64], ptr %4, align 4
  ret [2 x i64] %64
}

; Function Attrs: inlinehint nounwind optsize
define internal i32 @arry_et_size(ptr noundef %0, i32 noundef %1) #4 {
  %3 = alloca i32, align 4
  %4 = alloca ptr, align 8
  %5 = alloca i32, align 4
  store ptr %0, ptr %4, align 8, !tbaa !27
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
  %15 = load ptr, ptr %4, align 8, !tbaa !27
  %16 = load i32, ptr %5, align 4, !tbaa !17
  %17 = sub i32 %16, 64
  %18 = call ptr @decl_type(ptr noundef %15, i32 noundef %17) #6
  %19 = getelementptr inbounds nuw %struct.TypeDef, ptr %18, i32 0, i32 2
  %20 = load i32, ptr %19, align 8, !tbaa !176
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

; Function Attrs: optsize
declare i1 @session_frame(ptr noundef, i32 noundef, ptr noundef) #1

; Function Attrs: inlinehint nounwind optsize
define internal ptr @btab_at(ptr noundef %0, i32 noundef %1) #4 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !27
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !27
  %6 = getelementptr inbounds nuw %struct.BTab, ptr %5, i32 0, i32 0
  %7 = load ptr, ptr %6, align 8, !tbaa !177
  %8 = load i32, ptr %4, align 4, !tbaa !17
  %9 = lshr i32 %8, 10
  %10 = zext i32 %9 to i64
  %11 = getelementptr inbounds nuw ptr, ptr %7, i64 %10
  %12 = load ptr, ptr %11, align 8, !tbaa !23
  %13 = load i32, ptr %4, align 4, !tbaa !17
  %14 = and i32 %13, 1023
  %15 = zext i32 %14 to i64
  %16 = load ptr, ptr %3, align 8, !tbaa !27
  %17 = getelementptr inbounds nuw %struct.BTab, ptr %16, i32 0, i32 4
  %18 = load i32, ptr %17, align 4, !tbaa !178
  %19 = zext i32 %18 to i64
  %20 = mul i64 %15, %19
  %21 = getelementptr inbounds nuw i8, ptr %12, i64 %20
  ret ptr %21
}

; Function Attrs: nounwind optsize
define internal i1 @record_name(ptr noundef %0, i32 noundef %1) #0 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  %5 = alloca ptr, align 8
  %6 = alloca i32, align 4
  %7 = alloca i32, align 4
  %8 = alloca ptr, align 8
  store ptr %0, ptr %3, align 8, !tbaa !14
  store i32 %1, ptr %4, align 4, !tbaa !17
  %9 = load ptr, ptr %3, align 8, !tbaa !14
  %10 = getelementptr inbounds nuw %struct.Session, ptr %9, i32 0, i32 36
  %11 = load i32, ptr %4, align 4, !tbaa !17
  %12 = call ptr @symb_var(ptr noundef %10, i32 noundef %11) #6
  store ptr %12, ptr %5, align 8, !tbaa !27
  %13 = load ptr, ptr %3, align 8, !tbaa !14
  %14 = getelementptr inbounds nuw %struct.Session, ptr %13, i32 0, i32 36
  %15 = load i32, ptr %4, align 4, !tbaa !17
  %16 = call ptr @symb_varx(ptr noundef %14, i32 noundef %15) #6
  %17 = getelementptr inbounds nuw %struct.VarX, ptr %16, i32 0, i32 2
  %18 = load i32, ptr %17, align 1, !tbaa !47
  store i32 %18, ptr %6, align 4, !tbaa !17
  %19 = load i32, ptr %6, align 4, !tbaa !17
  %20 = call i1 @sc_is_proc(i32 noundef %19) #6
  br i1 %20, label %21, label %28

21:                                               ; preds = %2
  %22 = load ptr, ptr %3, align 8, !tbaa !14
  %23 = getelementptr inbounds nuw %struct.Session, ptr %22, i32 0, i32 4
  %24 = load i32, ptr %6, align 4, !tbaa !17
  %25 = call ptr @blok_proc(ptr noundef %23, i32 noundef %24) #6
  %26 = getelementptr inbounds nuw %struct.Proc, ptr %25, i32 0, i32 1
  %27 = load i32, ptr %26, align 4, !tbaa !140
  br label %30

28:                                               ; preds = %2
  %29 = load i32, ptr %6, align 4, !tbaa !17
  br label %30

30:                                               ; preds = %28, %21
  %31 = phi i32 [ %27, %21 ], [ %29, %28 ]
  store i32 %31, ptr %7, align 4, !tbaa !17
  %32 = load ptr, ptr %5, align 8, !tbaa !27
  %33 = getelementptr inbounds nuw %struct.Var, ptr %32, i32 0, i32 1
  %34 = load i32, ptr %33, align 1, !tbaa !54
  %35 = icmp ult i32 %34, 64
  br i1 %35, label %36, label %44

36:                                               ; preds = %30
  %37 = load ptr, ptr %3, align 8, !tbaa !14
  %38 = getelementptr inbounds nuw %struct.Session, ptr %37, i32 0, i32 32
  %39 = load i32, ptr %7, align 4, !tbaa !17
  %40 = load ptr, ptr %5, align 8, !tbaa !27
  %41 = getelementptr inbounds nuw %struct.Var, ptr %40, i32 0, i32 2
  %42 = load i32, ptr %41, align 1, !tbaa !51
  %43 = call ptr @scop_get(ptr noundef %38, i32 noundef %39, i32 noundef %42) #6
  br label %45

44:                                               ; preds = %30
  br label %45

45:                                               ; preds = %44, %36
  %46 = phi ptr [ %43, %36 ], [ null, %44 ]
  store ptr %46, ptr %8, align 8, !tbaa !136
  %47 = load ptr, ptr %8, align 8, !tbaa !136
  %48 = icmp ne ptr %47, null
  br i1 %48, label %49, label %65

49:                                               ; preds = %45
  %50 = load ptr, ptr %8, align 8, !tbaa !136
  %51 = getelementptr inbounds nuw %struct.Binding, ptr %50, i32 0, i32 5
  %52 = load ptr, ptr %5, align 8, !tbaa !27
  %53 = getelementptr inbounds nuw %struct.Var, ptr %52, i32 0, i32 3
  %54 = load i8, ptr %53, align 1, !tbaa !133
  %55 = zext i8 %54 to i32
  %56 = and i32 %55, 128
  %57 = icmp ne i32 %56, 0
  %58 = xor i1 %57, true
  %59 = xor i1 %58, true
  %60 = zext i1 %59 to i32
  %61 = sext i32 %60 to i64
  %62 = getelementptr inbounds [2 x i32], ptr %51, i64 0, i64 %61
  %63 = load i32, ptr %62, align 4, !tbaa !17
  %64 = icmp ne i32 %63, 0
  br label %65

65:                                               ; preds = %49, %45
  %66 = phi i1 [ false, %45 ], [ %64, %49 ]
  ret i1 %66
}

; Function Attrs: inlinehint nounwind optsize
define internal i1 @sc_is_proc(i32 noundef %0) #4 {
  %2 = alloca i32, align 4
  store i32 %0, ptr %2, align 4, !tbaa !17
  %3 = load i32, ptr %2, align 4, !tbaa !17
  %4 = icmp ne i32 %3, 0
  br i1 %4, label %5, label %10

5:                                                ; preds = %1
  %6 = load i32, ptr %2, align 4, !tbaa !17
  %7 = and i32 %6, 536870912
  %8 = icmp ne i32 %7, 0
  %9 = xor i1 %8, true
  br label %10

10:                                               ; preds = %5, %1
  %11 = phi i1 [ false, %1 ], [ %9, %5 ]
  ret i1 %11
}

; Function Attrs: optsize
declare ptr @scop_get(ptr noundef, i32 noundef, i32 noundef) #1

; Function Attrs: inlinehint nounwind optsize
define internal ptr @symb_name(ptr noundef %0, i32 noundef %1) #4 {
  %3 = alloca ptr, align 8
  %4 = alloca i32, align 4
  store ptr %0, ptr %3, align 8, !tbaa !132
  store i32 %1, ptr %4, align 4, !tbaa !17
  %5 = load ptr, ptr %3, align 8, !tbaa !132
  %6 = getelementptr inbounds nuw %struct.Symb, ptr %5, i32 0, i32 2
  %7 = getelementptr inbounds nuw %struct.Table, ptr %6, i32 0, i32 9
  %8 = getelementptr inbounds [6 x i32], ptr %7, i64 0, i64 0
  %9 = load i32, ptr %8, align 4, !tbaa !17
  %10 = call ptr @at(i32 noundef %9) #6
  %11 = load i32, ptr %4, align 4, !tbaa !17
  %12 = zext i32 %11 to i64
  %13 = getelementptr inbounds nuw %struct.Name, ptr %10, i64 %12
  ret ptr %13
}

; Function Attrs: inlinehint nounwind optsize
define internal i32 @load32(ptr noundef %0) #4 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !27
  %3 = load ptr, ptr %2, align 8, !tbaa !27
  %4 = load i32, ptr %3, align 1, !tbaa !37
  ret i32 %4
}

; Function Attrs: inlinehint nounwind optsize
define internal i16 @load16(ptr noundef %0) #4 {
  %2 = alloca ptr, align 8
  store ptr %0, ptr %2, align 8, !tbaa !27
  %3 = load ptr, ptr %2, align 8, !tbaa !27
  %4 = load i16, ptr %3, align 1, !tbaa !37
  ret i16 %4
}

; Function Attrs: optsize
declare void @arry_view_field(ptr dead_on_unwind writable sret(%struct.ArrView) align 8, ptr noundef, i32 noundef, i32 noundef) #1

attributes #0 = { nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #1 = { optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #2 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #3 = { nounwind optsize willreturn memory(read) "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #4 = { inlinehint nounwind optsize "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #5 = { nocallback nofree nosync nounwind willreturn memory(argmem: write) }
attributes #6 = { optsize }
attributes #7 = { nounwind optsize willreturn memory(read) }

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
!15 = !{!"p1 _ZTS7Session", !16, i64 0}
!16 = !{!"any pointer", !12, i64 0}
!17 = !{!11, !11, i64 0}
!18 = !{!19, !11, i64 0}
!19 = !{!"", !11, i64 0, !11, i64 4, !11, i64 8}
!20 = !{!19, !11, i64 4}
!21 = distinct !{!21, !22}
!22 = !{!"llvm.loop.mustprogress"}
!23 = !{!24, !24, i64 0}
!24 = !{!"p1 omnipotent char", !16, i64 0}
!25 = !{!26, !26, i64 0}
!26 = !{!"long", !12, i64 0}
!27 = !{!16, !16, i64 0}
!28 = !{!29, !30, i64 28}
!29 = !{!"", !11, i64 0, !11, i64 4, !12, i64 8, !12, i64 9, !11, i64 12, !11, i64 16, !11, i64 20, !11, i64 24, !30, i64 28, !11, i64 32, !11, i64 36, !16, i64 40, !11, i64 48, !16, i64 56, !12, i64 64}
!30 = !{!"short", !12, i64 0}
!31 = !{!30, !30, i64 0}
!32 = !{!29, !16, i64 40}
!33 = !{!34, !11, i64 4}
!34 = !{!"", !11, i64 0, !11, i64 4, !35, i64 8}
!35 = !{!"bool", !12, i64 0}
!36 = !{i64 0, i64 4, !17, i64 4, i64 4, !17, i64 8, i64 1, !37, i64 9, i64 1, !38}
!37 = !{!12, !12, i64 0}
!38 = !{!35, !35, i64 0}
!39 = distinct !{!39, !22}
!40 = !{!41, !11, i64 64}
!41 = !{!"", !42, i64 0, !44, i64 32, !44, i64 56, !11, i64 80}
!42 = !{!"", !43, i64 0, !43, i64 8, !24, i64 16, !26, i64 24}
!43 = !{!"p1 _ZTS10ArenaBlock", !16, i64 0}
!44 = !{!"", !45, i64 0, !11, i64 8, !11, i64 12, !11, i64 16, !11, i64 20}
!45 = !{!"p2 omnipotent char", !46, i64 0}
!46 = !{!"any p2 pointer", !16, i64 0}
!47 = !{!48, !11, i64 8}
!48 = !{!"", !11, i64 0, !11, i64 4, !11, i64 8, !12, i64 12, !12, i64 13, !12, i64 14, !12, i64 15}
!49 = !{!50, !11, i64 0}
!50 = !{!"", !11, i64 0, !11, i64 4, !12, i64 8, !35, i64 9}
!51 = !{!52, !11, i64 8}
!52 = !{!"", !11, i64 0, !11, i64 4, !11, i64 8, !12, i64 12, !35, i64 13, !12, i64 14}
!53 = !{!50, !11, i64 4}
!54 = !{!52, !11, i64 4}
!55 = !{!50, !12, i64 8}
!56 = !{!50, !35, i64 9}
!57 = !{!58, !11, i64 55764}
!58 = !{!"Session", !59, i64 0, !63, i64 464, !65, i64 648, !67, i64 704, !41, i64 1528, !70, i64 1616, !72, i64 1672, !74, i64 2376, !85, i64 27376, !86, i64 27688, !87, i64 27704, !88, i64 27736, !89, i64 27896, !90, i64 28200, !91, i64 28564, !92, i64 28568, !93, i64 28656, !95, i64 28672, !96, i64 28680, !97, i64 28688, !98, i64 28704, !99, i64 29152, !100, i64 29168, !104, i64 29296, !105, i64 30000, !106, i64 30016, !107, i64 30120, !109, i64 30224, !112, i64 30296, !113, i64 30312, !114, i64 30320, !116, i64 38560, !117, i64 38568, !119, i64 55048, !122, i64 55104, !123, i64 55160, !124, i64 55464, !126, i64 64096, !127, i64 64240, !130, i64 65344}
!59 = !{!"Vm", !24, i64 0, !24, i64 8, !16, i64 16, !16, i64 24, !16, i64 32, !60, i64 40, !11, i64 64, !16, i64 72, !16, i64 80, !16, i64 88, !11, i64 96, !11, i64 100, !30, i64 104, !12, i64 106, !61, i64 108, !62, i64 116, !35, i64 144, !12, i64 152}
!60 = !{!"", !16, i64 0, !11, i64 8, !11, i64 12, !11, i64 16}
!61 = !{!"", !11, i64 0, !11, i64 4}
!62 = !{!"", !11, i64 0, !35, i64 4, !30, i64 6, !30, i64 8, !30, i64 10, !61, i64 12, !61, i64 20}
!63 = !{!"", !64, i64 0, !11, i64 8, !12, i64 16, !11, i64 144, !11, i64 148, !11, i64 152, !11, i64 156, !11, i64 160, !11, i64 164, !11, i64 168, !11, i64 172, !11, i64 176}
!64 = !{!"p1 _ZTS5Fault", !16, i64 0}
!65 = !{!"", !42, i64 0, !64, i64 32, !66, i64 40, !66, i64 48}
!66 = !{!"p1 _ZTS4Node", !16, i64 0}
!67 = !{!"Arry", !16, i64 0, !64, i64 8, !68, i64 16, !16, i64 24, !16, i64 32, !69, i64 40, !11, i64 48, !11, i64 52, !12, i64 56, !12, i64 312, !12, i64 568}
!68 = !{!"p1 _ZTS4Symb", !16, i64 0}
!69 = !{!"p1 _ZTS2Vm", !16, i64 0}
!70 = !{!"Chai", !24, i64 0, !24, i64 8, !35, i64 16, !11, i64 20, !11, i64 24, !71, i64 32, !24, i64 40, !11, i64 48, !11, i64 52}
!71 = !{!"p1 int", !16, i64 0}
!72 = !{!"", !73, i64 0, !12, i64 8, !12, i64 688, !12, i64 689, !30, i64 690, !12, i64 692, !12, i64 693, !35, i64 694, !30, i64 696}
!73 = !{!"p1 _ZTS4Cons", !16, i64 0}
!74 = !{!"Comp", !64, i64 0, !16, i64 8, !16, i64 16, !68, i64 24, !16, i64 32, !16, i64 40, !16, i64 48, !16, i64 56, !16, i64 64, !75, i64 72, !76, i64 80, !77, i64 88, !78, i64 96, !73, i64 104, !69, i64 112, !79, i64 120, !80, i64 128, !81, i64 136, !82, i64 144, !83, i64 152, !24, i64 160, !24, i64 168, !11, i64 176, !24, i64 184, !11, i64 192, !12, i64 196, !30, i64 198, !11, i64 200, !12, i64 204, !12, i64 205, !24, i64 208, !12, i64 216, !35, i64 217, !35, i64 218, !24, i64 224, !12, i64 232, !12, i64 233, !11, i64 236, !24, i64 240, !84, i64 248, !12, i64 256, !11, i64 320, !66, i64 328, !66, i64 336, !30, i64 344, !12, i64 346, !30, i64 348, !11, i64 352, !11, i64 356, !35, i64 360, !11, i64 364, !11, i64 368, !11, i64 372, !35, i64 376, !11, i64 380, !35, i64 384, !35, i64 385, !12, i64 386, !30, i64 388, !26, i64 392, !24, i64 400, !24, i64 408, !11, i64 416, !35, i64 420, !35, i64 421, !12, i64 424}
!75 = !{!"p1 _ZTS4Ctrl", !16, i64 0}
!76 = !{!"p1 _ZTS4Expr", !16, i64 0}
!77 = !{!"p1 _ZTS4Link", !16, i64 0}
!78 = !{!"p1 _ZTS4List", !16, i64 0}
!79 = !{!"p1 _ZTS4Dbug", !16, i64 0}
!80 = !{!"p1 _ZTS7CompRun", !16, i64 0}
!81 = !{!"p1 _ZTS4Modu", !16, i64 0}
!82 = !{!"p1 _ZTS4Natv", !16, i64 0}
!83 = !{!"p1 _ZTS8ImptFind", !16, i64 0}
!84 = !{!"p1 _ZTS8BlockEnt", !16, i64 0}
!85 = !{!"Cons", !16, i64 0, !69, i64 8, !12, i64 16, !12, i64 17, !11, i64 20, !11, i64 24, !11, i64 28, !35, i64 32, !35, i64 33, !12, i64 34, !30, i64 36, !24, i64 40, !24, i64 48, !12, i64 56}
!86 = !{!"Ctrl", !11, i64 0, !30, i64 4, !11, i64 8, !12, i64 12, !12, i64 13, !35, i64 14}
!87 = !{!"Dbug", !12, i64 0, !35, i64 1, !35, i64 2, !35, i64 3, !35, i64 4, !35, i64 5, !11, i64 8, !11, i64 12, !16, i64 16, !35, i64 24}
!88 = !{!"", !42, i64 0, !64, i64 32, !11, i64 40, !11, i64 44, !11, i64 48, !11, i64 52, !11, i64 56, !11, i64 60, !35, i64 64, !35, i64 65, !35, i64 66, !35, i64 67, !35, i64 68, !24, i64 72, !11, i64 80, !11, i64 84, !11, i64 88, !11, i64 92, !16, i64 96, !44, i64 104, !11, i64 128, !11, i64 132, !16, i64 136, !11, i64 144, !11, i64 148, !16, i64 152}
!89 = !{!"", !73, i64 0, !24, i64 8, !30, i64 16, !12, i64 18, !12, i64 19, !11, i64 20, !11, i64 24, !35, i64 28, !24, i64 32, !11, i64 40, !24, i64 48, !24, i64 56, !24, i64 64, !24, i64 72, !12, i64 80, !12, i64 96, !12, i64 256, !24, i64 288, !35, i64 296, !12, i64 297}
!90 = !{!"", !12, i64 0, !11, i64 320, !11, i64 324, !12, i64 328, !35, i64 350, !11, i64 352, !11, i64 356, !11, i64 360}
!91 = !{!"Expr", !35, i64 0}
!92 = !{!"", !24, i64 0, !24, i64 8, !24, i64 16, !35, i64 24, !12, i64 25, !24, i64 32, !24, i64 40, !24, i64 48, !24, i64 56, !12, i64 64, !24, i64 72, !12, i64 80, !35, i64 81}
!93 = !{!"Fault", !16, i64 0, !94, i64 8}
!94 = !{!"p1 _ZTS5Catch", !16, i64 0}
!95 = !{!"LexrNames", !16, i64 0}
!96 = !{!"ImptFind", !16, i64 0}
!97 = !{!"UsngOut", !16, i64 0, !16, i64 8}
!98 = !{!"", !16, i64 0, !16, i64 8, !73, i64 16, !64, i64 24, !12, i64 32, !11, i64 36, !11, i64 40, !16, i64 48, !12, i64 56, !12, i64 184}
!99 = !{!"", !11, i64 0, !12, i64 8}
!100 = !{!"", !64, i64 0, !101, i64 8, !102, i64 16, !24, i64 24, !24, i64 32, !24, i64 40, !35, i64 48, !11, i64 52, !30, i64 56, !35, i64 58, !103, i64 64, !11, i64 72, !24, i64 80, !24, i64 88, !24, i64 96, !35, i64 104, !24, i64 112, !35, i64 120, !35, i64 121, !35, i64 122, !35, i64 123}
!101 = !{!"p1 _ZTS9LexrNames", !16, i64 0}
!102 = !{!"p1 _ZTS10LexrSource", !16, i64 0}
!103 = !{!"p1 short", !16, i64 0}
!104 = !{!"Link", !11, i64 0, !11, i64 4, !11, i64 8, !11, i64 12, !11, i64 16, !11, i64 20, !11, i64 24, !35, i64 28, !11, i64 32, !12, i64 36, !11, i64 420, !12, i64 424, !11, i64 680, !71, i64 688, !11, i64 696}
!105 = !{!"List", !24, i64 0, !11, i64 8, !12, i64 12, !35, i64 13}
!106 = !{!"Modu", !16, i64 0, !11, i64 8, !11, i64 12, !16, i64 16, !11, i64 24, !11, i64 28, !16, i64 32, !11, i64 40, !11, i64 44, !71, i64 48, !24, i64 56, !11, i64 64, !11, i64 68, !24, i64 72, !11, i64 80, !11, i64 84, !11, i64 88, !11, i64 92, !64, i64 96}
!107 = !{!"Natv", !16, i64 0, !11, i64 8, !11, i64 12, !108, i64 16, !64, i64 88, !35, i64 96}
!108 = !{!"QxHost", !11, i64 0, !11, i64 4, !11, i64 8, !16, i64 16, !16, i64 24, !16, i64 32, !16, i64 40, !16, i64 48, !16, i64 56, !16, i64 64}
!109 = !{!"", !110, i64 0, !16, i64 8, !64, i64 16, !111, i64 24, !11, i64 32, !11, i64 36, !11, i64 40, !24, i64 48, !11, i64 56, !12, i64 60, !11, i64 64, !30, i64 68, !30, i64 70}
!110 = !{!"AlloOwner", !16, i64 0}
!111 = !{!"p1 _ZTS8ProgUser", !16, i64 0}
!112 = !{!"ProgUser", !16, i64 0, !16, i64 8}
!113 = !{!"CompRun", !16, i64 0}
!114 = !{!"", !16, i64 0, !115, i64 8, !12, i64 16, !30, i64 18, !30, i64 20, !11, i64 24, !35, i64 28, !35, i64 29, !35, i64 30, !35, i64 31, !24, i64 32, !11, i64 40, !35, i64 44, !35, i64 45, !12, i64 46, !12, i64 4142}
!115 = !{!"p1 _ZTS13__jmp_buf_tag", !16, i64 0}
!116 = !{!"", !11, i64 0}
!117 = !{!"", !42, i64 0, !64, i64 32, !11, i64 40, !11, i64 44, !12, i64 48, !118, i64 80, !35, i64 88, !11, i64 92, !12, i64 96}
!118 = !{!"p2 _ZTS7Binding", !46, i64 0}
!119 = !{!"", !120, i64 0, !11, i64 16, !35, i64 20, !35, i64 21, !121, i64 22, !73, i64 32, !16, i64 40, !103, i64 48}
!120 = !{!"LexrSource", !16, i64 0, !24, i64 8}
!121 = !{!"", !12, i64 0, !12, i64 1, !35, i64 2, !35, i64 3, !12, i64 4}
!122 = !{!"", !24, i64 0, !24, i64 8, !11, i64 16, !11, i64 20, !35, i64 24, !11, i64 28, !24, i64 32, !24, i64 40, !35, i64 48}
!123 = !{!"", !16, i64 0, !64, i64 8, !16, i64 16, !11, i64 24, !11, i64 28, !11, i64 32, !46, i64 40, !12, i64 48}
!124 = !{!"Symb", !64, i64 0, !125, i64 8, !125, i64 104, !125, i64 200, !11, i64 296, !11, i64 300, !11, i64 304, !125, i64 312, !12, i64 408, !12, i64 436, !12, i64 4532}
!125 = !{!"Table", !110, i64 0, !16, i64 8, !16, i64 16, !11, i64 24, !11, i64 28, !11, i64 32, !11, i64 36, !11, i64 40, !12, i64 44, !12, i64 68}
!126 = !{!"", !24, i64 0, !11, i64 8, !12, i64 12, !30, i64 140}
!127 = !{!"", !64, i64 0, !128, i64 8, !12, i64 16, !11, i64 272, !11, i64 276, !129, i64 280, !12, i64 312, !11, i64 412, !11, i64 416, !35, i64 420, !35, i64 421, !12, i64 422, !12, i64 757}
!128 = !{!"p1 _ZTS7UsngOut", !16, i64 0}
!129 = !{!"", !11, i64 0, !11, i64 4, !35, i64 8, !12, i64 9, !35, i64 10, !35, i64 11, !35, i64 12, !11, i64 16, !11, i64 20, !35, i64 24, !11, i64 28}
!130 = !{!"", !12, i64 0}
!131 = distinct !{!131, !22}
!132 = !{!68, !68, i64 0}
!133 = !{!52, !12, i64 12}
!134 = distinct !{!134, !22}
!135 = distinct !{!135, !22}
!136 = !{!137, !137, i64 0}
!137 = !{!"p1 _ZTS7Binding", !16, i64 0}
!138 = !{!139, !30, i64 16}
!139 = !{!"Binding", !11, i64 0, !11, i64 4, !137, i64 8, !30, i64 16, !12, i64 20, !12, i64 28, !12, i64 36, !11, i64 40, !11, i64 44}
!140 = !{!29, !11, i64 4}
!141 = !{!142, !12, i64 0}
!142 = !{!"", !12, i64 0, !30, i64 2, !11, i64 4, !11, i64 8, !11, i64 12}
!143 = !{!142, !30, i64 2}
!144 = !{!142, !11, i64 4}
!145 = !{!146, !11, i64 0}
!146 = !{!"ArrView", !11, i64 0, !11, i64 4, !12, i64 8, !16, i64 16, !16, i64 24}
!147 = !{!142, !11, i64 8}
!148 = !{!142, !11, i64 12}
!149 = !{!150, !11, i64 0}
!150 = !{!"", !11, i64 0, !11, i64 4, !11, i64 8, !12, i64 12, !12, i64 13, !30, i64 14}
!151 = distinct !{!151, !22}
!152 = !{!153, !11, i64 2}
!153 = !{!"", !30, i64 0, !11, i64 2}
!154 = !{!153, !30, i64 0}
!155 = distinct !{!155, !22}
!156 = !{!157, !157, i64 0}
!157 = !{!"double", !12, i64 0}
!158 = !{!159, !11, i64 0}
!159 = !{!"", !11, i64 0, !30, i64 4, !11, i64 8, !11, i64 12, !16, i64 16, !11, i64 24, !11, i64 28, !71, i64 32, !11, i64 40, !11, i64 44, !71, i64 48}
!160 = !{!159, !30, i64 4}
!161 = !{!71, !71, i64 0}
!162 = !{!159, !16, i64 16}
!163 = !{!164, !11, i64 12}
!164 = !{!"", !11, i64 0, !11, i64 4, !11, i64 8, !11, i64 12, !30, i64 16, !12, i64 18, !35, i64 19, !30, i64 20}
!165 = !{!164, !11, i64 0}
!166 = !{!164, !12, i64 18}
!167 = !{!164, !30, i64 16}
!168 = !{!164, !35, i64 19}
!169 = !{i8 0, i8 2}
!170 = !{}
!171 = !{!61, !11, i64 0}
!172 = !{!164, !11, i64 8}
!173 = !{!164, !11, i64 4}
!174 = !{!146, !12, i64 8}
!175 = !{!146, !11, i64 4}
!176 = !{!159, !11, i64 8}
!177 = !{!44, !45, i64 0}
!178 = !{!44, !11, i64 20}
