; ModuleID = 'src_jpeg_fixed.c'
source_filename = "src_jpeg_fixed.c"
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"
target triple = "aarch64-unknown-linux-gnu"

@.str = private unnamed_addr constant [10 x i8] c"PHOTO.JPG\00", align 1
@infile = internal global i32 0, align 4
@.str.1 = private unnamed_addr constant [22 x i8] c"PHOTO.JPG not found\0D\0A\00", align 1
@.str.2 = private unnamed_addr constant [13 x i8] c"not a JPEG\0D\0A\00", align 1
@bad = internal global i32 0, align 4
@.str.3 = private unnamed_addr constant [43 x i8] c"16-bit quantization tables not supported\0D\0A\00", align 1
@quant = internal global [4 x [64 x i32]] zeroinitializer, align 4
@valptr = internal global [4 x [17 x i32]] zeroinitializer, align 4
@mincode = internal global [4 x [17 x i32]] zeroinitializer, align 4
@maxcode = internal global [4 x [18 x i32]] zeroinitializer, align 4
@huffval = internal global [4 x [256 x i8]] zeroinitializer, align 1
@.str.4 = private unnamed_addr constant [35 x i8] c"only 8-bit samples are supported\0D\0A\00", align 1
@.str.5 = private unnamed_addr constant [33 x i8] c"progressive JPEG not supported\0D\0A\00", align 1
@.str.6 = private unnamed_addr constant [38 x i8] c"arithmetic-coded JPEG not supported\0D\0A\00", align 1
@.str.7 = private unnamed_addr constant [34 x i8] c"only baseline JPEG is supported\0D\0A\00", align 1
@.str.8 = private unnamed_addr constant [19 x i8] c"unsupported JPEG\0D\0A\00", align 1
@bmp = internal global [54 x i8] zeroinitializer, align 1
@.str.9 = private unnamed_addr constant [8 x i8] c"OUT.BMP\00", align 1
@.str.10 = private unnamed_addr constant [23 x i8] c"cannot write OUT.BMP\0D\0A\00", align 1
@coef = internal global [64 x i64] zeroinitializer, align 8
@zigzag = internal constant [64 x i8] c"\00\01\08\10\09\02\03\0A\11\18 \19\12\0B\04\05\0C\13\1A!(0)\22\1B\14\0D\06\07\0E\15\1C#*1892+$\1D\16\0F\17\1E%,3:;4-&\1F'.5<=6/7>?", align 1
@line = internal global [771 x i8] zeroinitializer, align 1
@adler_b = internal global i64 0, align 8
@adler_a = internal global i64 1, align 8
@inpos = internal global i32 0, align 4
@inlen = internal global i32 0, align 4
@inbuf = internal global [512 x i8] zeroinitializer, align 1
@bitcnt = internal global i32 0, align 4
@bitbuf = internal global i32 0, align 4
@cosine = internal constant [8 x [8 x i32]] [[8 x i32] [i32 362, i32 502, i32 473, i32 426, i32 362, i32 284, i32 196, i32 100], [8 x i32] [i32 362, i32 426, i32 196, i32 -100, i32 -362, i32 -502, i32 -473, i32 -284], [8 x i32] [i32 362, i32 284, i32 -196, i32 -502, i32 -362, i32 100, i32 473, i32 426], [8 x i32] [i32 362, i32 100, i32 -473, i32 -284, i32 362, i32 426, i32 -196, i32 -502], [8 x i32] [i32 362, i32 -100, i32 -473, i32 284, i32 362, i32 -426, i32 -196, i32 502], [8 x i32] [i32 362, i32 -284, i32 -196, i32 502, i32 -362, i32 -100, i32 473, i32 -426], [8 x i32] [i32 362, i32 -426, i32 196, i32 100, i32 -362, i32 502, i32 -473, i32 284], [8 x i32] [i32 362, i32 -502, i32 473, i32 -426, i32 362, i32 -284, i32 196, i32 -100]], align 4
@planes = internal global [3 x [16 x [256 x i8]]] zeroinitializer, align 1

; Function Attrs: nounwind optsize
define dso_local i64 @bench_jpeg_fixed() #0 {
entry:
  %retval = alloca i64, align 8
  %id = alloca [3 x i32], align 4
  %sample = alloca [3 x i32], align 4
  %qsel = alloca [3 x i32], align 4
  %dcsel = alloca [3 x i32], align 4
  %acsel = alloca [3 x i32], align 4
  %pred = alloca [3 x i32], align 4
  %width = alloca i32, align 4
  %height = alloca i32, align 4
  %interval = alloca i32, align 4
  %scanned = alloca i32, align 4
  %comps = alloca i32, align 4
  %marker = alloca i32, align 4
  %length = alloca i32, align 4
  %i = alloca i32, align 4
  %k = alloca i32, align 4
  %c = alloca i32, align 4
  %t = alloca i32, align 4
  %hmax = alloca i32, align 4
  %vmax = alloca i32, align 4
  %mcus_x = alloca i32, align 4
  %mcus_y = alloca i32, align 4
  %mx = alloca i32, align 4
  %my = alloca i32, align 4
  %bx = alloca i32, align 4
  %by = alloca i32, align 4
  %bw = alloca i32, align 4
  %bh = alloca i32, align 4
  %stride = alloca i32, align 4
  %left = alloca i32, align 4
  %out = alloca i32, align 4
  %size = alloca i64, align 8
  %cleanup.dest.slot = alloca i32, align 4
  %counts = alloca [17 x i32], align 4
  %code = alloca i32, align 4
  %at = alloca i32, align 4
  %n = alloca i32, align 4
  %n183 = alloca i32, align 4
  %want = alloca i32, align 4
  %selector = alloca i32, align 4
  %h = alloca i32, align 4
  %v = alloca i32, align 4
  %rs = alloca i32, align 4
  %run = alloca i32, align 4
  %size_ = alloca i32, align 4
  call void @llvm.lifetime.start.p0(i64 -1, ptr %id) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %sample) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %qsel) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %dcsel) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %acsel) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %pred) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %width) #3
  store i32 0, ptr %width, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %height) #3
  store i32 0, ptr %height, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %interval) #3
  store i32 0, ptr %interval, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %scanned) #3
  store i32 0, ptr %scanned, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %comps) #3
  store i32 0, ptr %comps, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %marker) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %length) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %i) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %k) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %c) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %t) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %hmax) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %vmax) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %mcus_x) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %mcus_y) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %mx) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %my) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %bx) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %by) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %bw) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %bh) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %stride) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %left) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %out) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %size) #3
  %call = call i32 @llrm_os_open(ptr noundef @.str, i8 noundef 0) #4
  store i32 %call, ptr @infile, align 4, !tbaa !14
  %0 = load i32, ptr @infile, align 4, !tbaa !14
  %cmp = icmp slt i32 %0, 0
  br i1 %cmp, label %if.then, label %if.end

if.then:                                          ; preds = %entry
  call void @message(ptr noundef @.str.1) #4
  store i64 0, ptr %retval, align 8
  store i32 1, ptr %cleanup.dest.slot, align 4
  br label %cleanup481

if.end:                                           ; preds = %entry
  %call1 = call i32 @next() #4
  %cmp2 = icmp ne i32 %call1, 255
  br i1 %cmp2, label %if.then5, label %lor.lhs.false

lor.lhs.false:                                    ; preds = %if.end
  %call3 = call i32 @next() #4
  %cmp4 = icmp ne i32 %call3, 216
  br i1 %cmp4, label %if.then5, label %if.end6

if.then5:                                         ; preds = %lor.lhs.false, %if.end
  call void @message(ptr noundef @.str.2) #4
  store i64 0, ptr %retval, align 8
  store i32 1, ptr %cleanup.dest.slot, align 4
  br label %cleanup481

if.end6:                                          ; preds = %lor.lhs.false
  br label %while.cond

while.cond:                                       ; preds = %while.end230, %if.end6
  %1 = load i32, ptr %scanned, align 4, !tbaa !14
  %tobool = icmp ne i32 %1, 0
  br i1 %tobool, label %land.end, label %land.rhs

land.rhs:                                         ; preds = %while.cond
  %2 = load i32, ptr @bad, align 4, !tbaa !14
  %tobool7 = icmp ne i32 %2, 0
  %lnot = xor i1 %tobool7, true
  br label %land.end

land.end:                                         ; preds = %land.rhs, %while.cond
  %3 = phi i1 [ false, %while.cond ], [ %lnot, %land.rhs ]
  br i1 %3, label %while.body, label %while.end231

while.body:                                       ; preds = %land.end
  br label %while.cond8

while.cond8:                                      ; preds = %while.body15, %while.body
  %call9 = call i32 @next() #4
  %cmp10 = icmp ne i32 %call9, 255
  br i1 %cmp10, label %land.rhs11, label %land.end14

land.rhs11:                                       ; preds = %while.cond8
  %4 = load i32, ptr @bad, align 4, !tbaa !14
  %tobool12 = icmp ne i32 %4, 0
  %lnot13 = xor i1 %tobool12, true
  br label %land.end14

land.end14:                                       ; preds = %land.rhs11, %while.cond8
  %5 = phi i1 [ false, %while.cond8 ], [ %lnot13, %land.rhs11 ]
  br i1 %5, label %while.body15, label %while.end

while.body15:                                     ; preds = %land.end14
  br label %while.cond8, !llvm.loop !15

while.end:                                        ; preds = %land.end14
  br label %while.cond16

while.cond16:                                     ; preds = %while.body19, %while.end
  %call17 = call i32 @next() #4
  store i32 %call17, ptr %marker, align 4, !tbaa !14
  %cmp18 = icmp eq i32 %call17, 255
  br i1 %cmp18, label %while.body19, label %while.end20

while.body19:                                     ; preds = %while.cond16
  br label %while.cond16, !llvm.loop !17

while.end20:                                      ; preds = %while.cond16
  %call21 = call i32 @next16() #4
  %sub = sub nsw i32 %call21, 2
  store i32 %sub, ptr %length, align 4, !tbaa !14
  %6 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp22 = icmp eq i32 %6, 219
  br i1 %cmp22, label %if.then23, label %if.else

if.then23:                                        ; preds = %while.end20
  br label %while.cond24

while.cond24:                                     ; preds = %for.end, %if.then23
  %7 = load i32, ptr %length, align 4, !tbaa !14
  %cmp25 = icmp sgt i32 %7, 0
  br i1 %cmp25, label %while.body26, label %while.end36

while.body26:                                     ; preds = %while.cond24
  %call27 = call i32 @next() #4
  store i32 %call27, ptr %t, align 4, !tbaa !14
  %8 = load i32, ptr %t, align 4, !tbaa !14
  %shr = ashr i32 %8, 4
  %tobool28 = icmp ne i32 %shr, 0
  br i1 %tobool28, label %if.then29, label %if.end30

if.then29:                                        ; preds = %while.body26
  call void @message(ptr noundef @.str.3) #4
  store i64 0, ptr %retval, align 8
  store i32 1, ptr %cleanup.dest.slot, align 4
  br label %cleanup481

if.end30:                                         ; preds = %while.body26
  store i32 0, ptr %k, align 4, !tbaa !14
  br label %for.cond

for.cond:                                         ; preds = %for.inc, %if.end30
  %9 = load i32, ptr %k, align 4, !tbaa !14
  %cmp31 = icmp slt i32 %9, 64
  br i1 %cmp31, label %for.body, label %for.end

for.body:                                         ; preds = %for.cond
  %call32 = call i32 @next() #4
  %10 = load i32, ptr %t, align 4, !tbaa !14
  %and = and i32 %10, 3
  %idxprom = sext i32 %and to i64
  %arrayidx = getelementptr inbounds [4 x [64 x i32]], ptr @quant, i64 0, i64 %idxprom
  %11 = load i32, ptr %k, align 4, !tbaa !14
  %idxprom33 = sext i32 %11 to i64
  %arrayidx34 = getelementptr inbounds [64 x i32], ptr %arrayidx, i64 0, i64 %idxprom33
  store i32 %call32, ptr %arrayidx34, align 4, !tbaa !14
  br label %for.inc

for.inc:                                          ; preds = %for.body
  %12 = load i32, ptr %k, align 4, !tbaa !14
  %inc = add nsw i32 %12, 1
  store i32 %inc, ptr %k, align 4, !tbaa !14
  br label %for.cond, !llvm.loop !18

for.end:                                          ; preds = %for.cond
  %13 = load i32, ptr %length, align 4, !tbaa !14
  %sub35 = sub nsw i32 %13, 65
  store i32 %sub35, ptr %length, align 4, !tbaa !14
  br label %while.cond24, !llvm.loop !19

while.end36:                                      ; preds = %while.cond24
  br label %if.end224

if.else:                                          ; preds = %while.end20
  %14 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp37 = icmp eq i32 %14, 196
  br i1 %cmp37, label %if.then38, label %if.else102

if.then38:                                        ; preds = %if.else
  br label %while.cond39

while.cond39:                                     ; preds = %for.end98, %if.then38
  %15 = load i32, ptr %length, align 4, !tbaa !14
  %cmp40 = icmp sgt i32 %15, 0
  br i1 %cmp40, label %land.rhs41, label %land.end44

land.rhs41:                                       ; preds = %while.cond39
  %16 = load i32, ptr @bad, align 4, !tbaa !14
  %tobool42 = icmp ne i32 %16, 0
  %lnot43 = xor i1 %tobool42, true
  br label %land.end44

land.end44:                                       ; preds = %land.rhs41, %while.cond39
  %17 = phi i1 [ false, %while.cond39 ], [ %lnot43, %land.rhs41 ]
  br i1 %17, label %while.body45, label %while.end101

while.body45:                                     ; preds = %land.end44
  call void @llvm.lifetime.start.p0(i64 -1, ptr %counts) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %code) #3
  store i32 0, ptr %code, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %at) #3
  store i32 0, ptr %at, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %n) #3
  store i32 0, ptr %n, align 4, !tbaa !14
  %call46 = call i32 @next() #4
  store i32 %call46, ptr %t, align 4, !tbaa !14
  %18 = load i32, ptr %t, align 4, !tbaa !14
  %shr47 = ashr i32 %18, 4
  %mul = mul nsw i32 %shr47, 2
  %19 = load i32, ptr %t, align 4, !tbaa !14
  %and48 = and i32 %19, 1
  %add = add nsw i32 %mul, %and48
  store i32 %add, ptr %t, align 4, !tbaa !14
  store i32 1, ptr %k, align 4, !tbaa !14
  br label %for.cond49

for.cond49:                                       ; preds = %for.inc56, %while.body45
  %20 = load i32, ptr %k, align 4, !tbaa !14
  %cmp50 = icmp sle i32 %20, 16
  br i1 %cmp50, label %for.body51, label %for.end58

for.body51:                                       ; preds = %for.cond49
  %call52 = call i32 @next() #4
  %21 = load i32, ptr %k, align 4, !tbaa !14
  %idxprom53 = sext i32 %21 to i64
  %arrayidx54 = getelementptr inbounds [17 x i32], ptr %counts, i64 0, i64 %idxprom53
  store i32 %call52, ptr %arrayidx54, align 4, !tbaa !14
  %22 = load i32, ptr %n, align 4, !tbaa !14
  %add55 = add nsw i32 %22, %call52
  store i32 %add55, ptr %n, align 4, !tbaa !14
  br label %for.inc56

for.inc56:                                        ; preds = %for.body51
  %23 = load i32, ptr %k, align 4, !tbaa !14
  %inc57 = add nsw i32 %23, 1
  store i32 %inc57, ptr %k, align 4, !tbaa !14
  br label %for.cond49, !llvm.loop !20

for.end58:                                        ; preds = %for.cond49
  store i32 1, ptr %k, align 4, !tbaa !14
  br label %for.cond59

for.cond59:                                       ; preds = %for.inc85, %for.end58
  %24 = load i32, ptr %k, align 4, !tbaa !14
  %cmp60 = icmp sle i32 %24, 16
  br i1 %cmp60, label %for.body61, label %for.end87

for.body61:                                       ; preds = %for.cond59
  %25 = load i32, ptr %at, align 4, !tbaa !14
  %26 = load i32, ptr %t, align 4, !tbaa !14
  %idxprom62 = sext i32 %26 to i64
  %arrayidx63 = getelementptr inbounds [4 x [17 x i32]], ptr @valptr, i64 0, i64 %idxprom62
  %27 = load i32, ptr %k, align 4, !tbaa !14
  %idxprom64 = sext i32 %27 to i64
  %arrayidx65 = getelementptr inbounds [17 x i32], ptr %arrayidx63, i64 0, i64 %idxprom64
  store i32 %25, ptr %arrayidx65, align 4, !tbaa !14
  %28 = load i32, ptr %code, align 4, !tbaa !14
  %29 = load i32, ptr %t, align 4, !tbaa !14
  %idxprom66 = sext i32 %29 to i64
  %arrayidx67 = getelementptr inbounds [4 x [17 x i32]], ptr @mincode, i64 0, i64 %idxprom66
  %30 = load i32, ptr %k, align 4, !tbaa !14
  %idxprom68 = sext i32 %30 to i64
  %arrayidx69 = getelementptr inbounds [17 x i32], ptr %arrayidx67, i64 0, i64 %idxprom68
  store i32 %28, ptr %arrayidx69, align 4, !tbaa !14
  %31 = load i32, ptr %k, align 4, !tbaa !14
  %idxprom70 = sext i32 %31 to i64
  %arrayidx71 = getelementptr inbounds [17 x i32], ptr %counts, i64 0, i64 %idxprom70
  %32 = load i32, ptr %arrayidx71, align 4, !tbaa !14
  %33 = load i32, ptr %code, align 4, !tbaa !14
  %add72 = add nsw i32 %33, %32
  store i32 %add72, ptr %code, align 4, !tbaa !14
  %34 = load i32, ptr %k, align 4, !tbaa !14
  %idxprom73 = sext i32 %34 to i64
  %arrayidx74 = getelementptr inbounds [17 x i32], ptr %counts, i64 0, i64 %idxprom73
  %35 = load i32, ptr %arrayidx74, align 4, !tbaa !14
  %36 = load i32, ptr %at, align 4, !tbaa !14
  %add75 = add nsw i32 %36, %35
  store i32 %add75, ptr %at, align 4, !tbaa !14
  %37 = load i32, ptr %k, align 4, !tbaa !14
  %idxprom76 = sext i32 %37 to i64
  %arrayidx77 = getelementptr inbounds [17 x i32], ptr %counts, i64 0, i64 %idxprom76
  %38 = load i32, ptr %arrayidx77, align 4, !tbaa !14
  %tobool78 = icmp ne i32 %38, 0
  br i1 %tobool78, label %cond.true, label %cond.false

cond.true:                                        ; preds = %for.body61
  %39 = load i32, ptr %code, align 4, !tbaa !14
  %sub79 = sub nsw i32 %39, 1
  br label %cond.end

cond.false:                                       ; preds = %for.body61
  br label %cond.end

cond.end:                                         ; preds = %cond.false, %cond.true
  %cond = phi i32 [ %sub79, %cond.true ], [ -1, %cond.false ]
  %40 = load i32, ptr %t, align 4, !tbaa !14
  %idxprom80 = sext i32 %40 to i64
  %arrayidx81 = getelementptr inbounds [4 x [18 x i32]], ptr @maxcode, i64 0, i64 %idxprom80
  %41 = load i32, ptr %k, align 4, !tbaa !14
  %idxprom82 = sext i32 %41 to i64
  %arrayidx83 = getelementptr inbounds [18 x i32], ptr %arrayidx81, i64 0, i64 %idxprom82
  store i32 %cond, ptr %arrayidx83, align 4, !tbaa !14
  %42 = load i32, ptr %code, align 4, !tbaa !14
  %mul84 = mul nsw i32 %42, 2
  store i32 %mul84, ptr %code, align 4, !tbaa !14
  br label %for.inc85

for.inc85:                                        ; preds = %cond.end
  %43 = load i32, ptr %k, align 4, !tbaa !14
  %inc86 = add nsw i32 %43, 1
  store i32 %inc86, ptr %k, align 4, !tbaa !14
  br label %for.cond59, !llvm.loop !21

for.end87:                                        ; preds = %for.cond59
  store i32 0, ptr %k, align 4, !tbaa !14
  br label %for.cond88

for.cond88:                                       ; preds = %for.inc96, %for.end87
  %44 = load i32, ptr %k, align 4, !tbaa !14
  %45 = load i32, ptr %n, align 4, !tbaa !14
  %cmp89 = icmp slt i32 %44, %45
  br i1 %cmp89, label %for.body90, label %for.end98

for.body90:                                       ; preds = %for.cond88
  %call91 = call i32 @next() #4
  %conv = trunc i32 %call91 to i8
  %46 = load i32, ptr %t, align 4, !tbaa !14
  %idxprom92 = sext i32 %46 to i64
  %arrayidx93 = getelementptr inbounds [4 x [256 x i8]], ptr @huffval, i64 0, i64 %idxprom92
  %47 = load i32, ptr %k, align 4, !tbaa !14
  %idxprom94 = sext i32 %47 to i64
  %arrayidx95 = getelementptr inbounds [256 x i8], ptr %arrayidx93, i64 0, i64 %idxprom94
  store i8 %conv, ptr %arrayidx95, align 1, !tbaa !22
  br label %for.inc96

for.inc96:                                        ; preds = %for.body90
  %48 = load i32, ptr %k, align 4, !tbaa !14
  %inc97 = add nsw i32 %48, 1
  store i32 %inc97, ptr %k, align 4, !tbaa !14
  br label %for.cond88, !llvm.loop !23

for.end98:                                        ; preds = %for.cond88
  %49 = load i32, ptr %n, align 4, !tbaa !14
  %add99 = add nsw i32 17, %49
  %50 = load i32, ptr %length, align 4, !tbaa !14
  %sub100 = sub nsw i32 %50, %add99
  store i32 %sub100, ptr %length, align 4, !tbaa !14
  call void @llvm.lifetime.end.p0(i64 -1, ptr %n) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %at) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %code) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %counts) #3
  br label %while.cond39, !llvm.loop !24

while.end101:                                     ; preds = %land.end44
  br label %if.end223

if.else102:                                       ; preds = %if.else
  %51 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp103 = icmp eq i32 %51, 192
  br i1 %cmp103, label %if.then105, label %if.else144

if.then105:                                       ; preds = %if.else102
  %call106 = call i32 @next() #4
  %cmp107 = icmp ne i32 %call106, 8
  br i1 %cmp107, label %if.then109, label %if.end110

if.then109:                                       ; preds = %if.then105
  call void @message(ptr noundef @.str.4) #4
  store i64 0, ptr %retval, align 8
  store i32 1, ptr %cleanup.dest.slot, align 4
  br label %cleanup481

if.end110:                                        ; preds = %if.then105
  %call111 = call i32 @next16() #4
  store i32 %call111, ptr %height, align 4, !tbaa !14
  %call112 = call i32 @next16() #4
  store i32 %call112, ptr %width, align 4, !tbaa !14
  %call113 = call i32 @next() #4
  store i32 %call113, ptr %comps, align 4, !tbaa !14
  store i32 0, ptr %i, align 4, !tbaa !14
  br label %for.cond114

for.cond114:                                      ; preds = %for.inc132, %if.end110
  %52 = load i32, ptr %i, align 4, !tbaa !14
  %53 = load i32, ptr %comps, align 4, !tbaa !14
  %cmp115 = icmp slt i32 %52, %53
  br i1 %cmp115, label %land.rhs117, label %land.end120

land.rhs117:                                      ; preds = %for.cond114
  %54 = load i32, ptr %i, align 4, !tbaa !14
  %cmp118 = icmp slt i32 %54, 3
  br label %land.end120

land.end120:                                      ; preds = %land.rhs117, %for.cond114
  %55 = phi i1 [ false, %for.cond114 ], [ %cmp118, %land.rhs117 ]
  br i1 %55, label %for.body121, label %for.end134

for.body121:                                      ; preds = %land.end120
  %call122 = call i32 @next() #4
  %56 = load i32, ptr %i, align 4, !tbaa !14
  %idxprom123 = sext i32 %56 to i64
  %arrayidx124 = getelementptr inbounds [3 x i32], ptr %id, i64 0, i64 %idxprom123
  store i32 %call122, ptr %arrayidx124, align 4, !tbaa !14
  %call125 = call i32 @next() #4
  %57 = load i32, ptr %i, align 4, !tbaa !14
  %idxprom126 = sext i32 %57 to i64
  %arrayidx127 = getelementptr inbounds [3 x i32], ptr %sample, i64 0, i64 %idxprom126
  store i32 %call125, ptr %arrayidx127, align 4, !tbaa !14
  %call128 = call i32 @next() #4
  %and129 = and i32 %call128, 3
  %58 = load i32, ptr %i, align 4, !tbaa !14
  %idxprom130 = sext i32 %58 to i64
  %arrayidx131 = getelementptr inbounds [3 x i32], ptr %qsel, i64 0, i64 %idxprom130
  store i32 %and129, ptr %arrayidx131, align 4, !tbaa !14
  br label %for.inc132

for.inc132:                                       ; preds = %for.body121
  %59 = load i32, ptr %i, align 4, !tbaa !14
  %inc133 = add nsw i32 %59, 1
  store i32 %inc133, ptr %i, align 4, !tbaa !14
  br label %for.cond114, !llvm.loop !25

for.end134:                                       ; preds = %land.end120
  %60 = load i32, ptr %comps, align 4, !tbaa !14
  %cmp135 = icmp slt i32 %60, 3
  br i1 %cmp135, label %cond.true137, label %cond.false138

cond.true137:                                     ; preds = %for.end134
  %61 = load i32, ptr %comps, align 4, !tbaa !14
  br label %cond.end139

cond.false138:                                    ; preds = %for.end134
  br label %cond.end139

cond.end139:                                      ; preds = %cond.false138, %cond.true137
  %cond140 = phi i32 [ %61, %cond.true137 ], [ 3, %cond.false138 ]
  %mul141 = mul nsw i32 3, %cond140
  %add142 = add nsw i32 6, %mul141
  %62 = load i32, ptr %length, align 4, !tbaa !14
  %sub143 = sub nsw i32 %62, %add142
  store i32 %sub143, ptr %length, align 4, !tbaa !14
  br label %if.end222

if.else144:                                       ; preds = %if.else102
  %63 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp145 = icmp eq i32 %63, 194
  br i1 %cmp145, label %if.then147, label %if.else148

if.then147:                                       ; preds = %if.else144
  call void @message(ptr noundef @.str.5) #4
  store i64 0, ptr %retval, align 8
  store i32 1, ptr %cleanup.dest.slot, align 4
  br label %cleanup481

if.else148:                                       ; preds = %if.else144
  %64 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp149 = icmp sge i32 %64, 201
  br i1 %cmp149, label %land.lhs.true, label %if.else157

land.lhs.true:                                    ; preds = %if.else148
  %65 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp151 = icmp sle i32 %65, 207
  br i1 %cmp151, label %land.lhs.true153, label %if.else157

land.lhs.true153:                                 ; preds = %land.lhs.true
  %66 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp154 = icmp ne i32 %66, 204
  br i1 %cmp154, label %if.then156, label %if.else157

if.then156:                                       ; preds = %land.lhs.true153
  call void @message(ptr noundef @.str.6) #4
  store i64 0, ptr %retval, align 8
  store i32 1, ptr %cleanup.dest.slot, align 4
  br label %cleanup481

if.else157:                                       ; preds = %land.lhs.true153, %land.lhs.true, %if.else148
  %67 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp158 = icmp sge i32 %67, 193
  br i1 %cmp158, label %land.lhs.true160, label %if.else173

land.lhs.true160:                                 ; preds = %if.else157
  %68 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp161 = icmp sle i32 %68, 207
  br i1 %cmp161, label %land.lhs.true163, label %if.else173

land.lhs.true163:                                 ; preds = %land.lhs.true160
  %69 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp164 = icmp ne i32 %69, 196
  br i1 %cmp164, label %land.lhs.true166, label %if.else173

land.lhs.true166:                                 ; preds = %land.lhs.true163
  %70 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp167 = icmp ne i32 %70, 200
  br i1 %cmp167, label %land.lhs.true169, label %if.else173

land.lhs.true169:                                 ; preds = %land.lhs.true166
  %71 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp170 = icmp ne i32 %71, 204
  br i1 %cmp170, label %if.then172, label %if.else173

if.then172:                                       ; preds = %land.lhs.true169
  call void @message(ptr noundef @.str.7) #4
  store i64 0, ptr %retval, align 8
  store i32 1, ptr %cleanup.dest.slot, align 4
  br label %cleanup481

if.else173:                                       ; preds = %land.lhs.true169, %land.lhs.true166, %land.lhs.true163, %land.lhs.true160, %if.else157
  %72 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp174 = icmp eq i32 %72, 221
  br i1 %cmp174, label %if.then176, label %if.else179

if.then176:                                       ; preds = %if.else173
  %call177 = call i32 @next16() #4
  store i32 %call177, ptr %interval, align 4, !tbaa !14
  %73 = load i32, ptr %length, align 4, !tbaa !14
  %sub178 = sub nsw i32 %73, 2
  store i32 %sub178, ptr %length, align 4, !tbaa !14
  br label %if.end218

if.else179:                                       ; preds = %if.else173
  %74 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp180 = icmp eq i32 %74, 218
  br i1 %cmp180, label %if.then182, label %if.end217

if.then182:                                       ; preds = %if.else179
  call void @llvm.lifetime.start.p0(i64 -1, ptr %n183) #3
  %call184 = call i32 @next() #4
  store i32 %call184, ptr %n183, align 4, !tbaa !14
  store i32 0, ptr %i, align 4, !tbaa !14
  br label %for.cond185

for.cond185:                                      ; preds = %for.inc211, %if.then182
  %75 = load i32, ptr %i, align 4, !tbaa !14
  %76 = load i32, ptr %n183, align 4, !tbaa !14
  %cmp186 = icmp slt i32 %75, %76
  br i1 %cmp186, label %for.body188, label %for.end213

for.body188:                                      ; preds = %for.cond185
  call void @llvm.lifetime.start.p0(i64 -1, ptr %want) #3
  %call189 = call i32 @next() #4
  store i32 %call189, ptr %want, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %selector) #3
  %call190 = call i32 @next() #4
  store i32 %call190, ptr %selector, align 4, !tbaa !14
  store i32 0, ptr %c, align 4, !tbaa !14
  br label %for.cond191

for.cond191:                                      ; preds = %for.inc208, %for.body188
  %77 = load i32, ptr %c, align 4, !tbaa !14
  %cmp192 = icmp slt i32 %77, 3
  br i1 %cmp192, label %for.body194, label %for.end210

for.body194:                                      ; preds = %for.cond191
  %78 = load i32, ptr %c, align 4, !tbaa !14
  %idxprom195 = sext i32 %78 to i64
  %arrayidx196 = getelementptr inbounds [3 x i32], ptr %id, i64 0, i64 %idxprom195
  %79 = load i32, ptr %arrayidx196, align 4, !tbaa !14
  %80 = load i32, ptr %want, align 4, !tbaa !14
  %cmp197 = icmp eq i32 %79, %80
  br i1 %cmp197, label %if.then199, label %if.end207

if.then199:                                       ; preds = %for.body194
  %81 = load i32, ptr %selector, align 4, !tbaa !14
  %shr200 = ashr i32 %81, 4
  %82 = load i32, ptr %c, align 4, !tbaa !14
  %idxprom201 = sext i32 %82 to i64
  %arrayidx202 = getelementptr inbounds [3 x i32], ptr %dcsel, i64 0, i64 %idxprom201
  store i32 %shr200, ptr %arrayidx202, align 4, !tbaa !14
  %83 = load i32, ptr %selector, align 4, !tbaa !14
  %and203 = and i32 %83, 1
  %add204 = add nsw i32 2, %and203
  %84 = load i32, ptr %c, align 4, !tbaa !14
  %idxprom205 = sext i32 %84 to i64
  %arrayidx206 = getelementptr inbounds [3 x i32], ptr %acsel, i64 0, i64 %idxprom205
  store i32 %add204, ptr %arrayidx206, align 4, !tbaa !14
  br label %if.end207

if.end207:                                        ; preds = %if.then199, %for.body194
  br label %for.inc208

for.inc208:                                       ; preds = %if.end207
  %85 = load i32, ptr %c, align 4, !tbaa !14
  %inc209 = add nsw i32 %85, 1
  store i32 %inc209, ptr %c, align 4, !tbaa !14
  br label %for.cond191, !llvm.loop !26

for.end210:                                       ; preds = %for.cond191
  call void @llvm.lifetime.end.p0(i64 -1, ptr %selector) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %want) #3
  br label %for.inc211

for.inc211:                                       ; preds = %for.end210
  %86 = load i32, ptr %i, align 4, !tbaa !14
  %inc212 = add nsw i32 %86, 1
  store i32 %inc212, ptr %i, align 4, !tbaa !14
  br label %for.cond185, !llvm.loop !27

for.end213:                                       ; preds = %for.cond185
  %call214 = call i32 @next() #4
  %call215 = call i32 @next() #4
  %call216 = call i32 @next() #4
  store i32 1, ptr %scanned, align 4, !tbaa !14
  store i32 0, ptr %length, align 4, !tbaa !14
  call void @llvm.lifetime.end.p0(i64 -1, ptr %n183) #3
  br label %if.end217

if.end217:                                        ; preds = %for.end213, %if.else179
  br label %if.end218

if.end218:                                        ; preds = %if.end217, %if.then176
  br label %if.end219

if.end219:                                        ; preds = %if.end218
  br label %if.end220

if.end220:                                        ; preds = %if.end219
  br label %if.end221

if.end221:                                        ; preds = %if.end220
  br label %if.end222

if.end222:                                        ; preds = %if.end221, %cond.end139
  br label %if.end223

if.end223:                                        ; preds = %if.end222, %while.end101
  br label %if.end224

if.end224:                                        ; preds = %if.end223, %while.end36
  br label %while.cond225

while.cond225:                                    ; preds = %while.body228, %if.end224
  %87 = load i32, ptr %length, align 4, !tbaa !14
  %dec = add nsw i32 %87, -1
  store i32 %dec, ptr %length, align 4, !tbaa !14
  %cmp226 = icmp sgt i32 %87, 0
  br i1 %cmp226, label %while.body228, label %while.end230

while.body228:                                    ; preds = %while.cond225
  %call229 = call i32 @next() #4
  br label %while.cond225, !llvm.loop !28

while.end230:                                     ; preds = %while.cond225
  br label %while.cond, !llvm.loop !29

while.end231:                                     ; preds = %land.end
  %arrayidx232 = getelementptr inbounds [3 x i32], ptr %sample, i64 0, i64 0
  %88 = load i32, ptr %arrayidx232, align 4, !tbaa !14
  %shr233 = ashr i32 %88, 4
  store i32 %shr233, ptr %hmax, align 4, !tbaa !14
  %arrayidx234 = getelementptr inbounds [3 x i32], ptr %sample, i64 0, i64 0
  %89 = load i32, ptr %arrayidx234, align 4, !tbaa !14
  %and235 = and i32 %89, 15
  store i32 %and235, ptr %vmax, align 4, !tbaa !14
  %90 = load i32, ptr @bad, align 4, !tbaa !14
  %tobool236 = icmp ne i32 %90, 0
  br i1 %tobool236, label %if.then269, label %lor.lhs.false237

lor.lhs.false237:                                 ; preds = %while.end231
  %91 = load i32, ptr %comps, align 4, !tbaa !14
  %cmp238 = icmp ne i32 %91, 3
  br i1 %cmp238, label %if.then269, label %lor.lhs.false240

lor.lhs.false240:                                 ; preds = %lor.lhs.false237
  %92 = load i32, ptr %hmax, align 4, !tbaa !14
  %cmp241 = icmp slt i32 %92, 1
  br i1 %cmp241, label %if.then269, label %lor.lhs.false243

lor.lhs.false243:                                 ; preds = %lor.lhs.false240
  %93 = load i32, ptr %hmax, align 4, !tbaa !14
  %cmp244 = icmp sgt i32 %93, 2
  br i1 %cmp244, label %if.then269, label %lor.lhs.false246

lor.lhs.false246:                                 ; preds = %lor.lhs.false243
  %94 = load i32, ptr %vmax, align 4, !tbaa !14
  %cmp247 = icmp slt i32 %94, 1
  br i1 %cmp247, label %if.then269, label %lor.lhs.false249

lor.lhs.false249:                                 ; preds = %lor.lhs.false246
  %95 = load i32, ptr %vmax, align 4, !tbaa !14
  %cmp250 = icmp sgt i32 %95, 2
  br i1 %cmp250, label %if.then269, label %lor.lhs.false252

lor.lhs.false252:                                 ; preds = %lor.lhs.false249
  %arrayidx253 = getelementptr inbounds [3 x i32], ptr %sample, i64 0, i64 1
  %96 = load i32, ptr %arrayidx253, align 4, !tbaa !14
  %cmp254 = icmp ne i32 %96, 17
  br i1 %cmp254, label %if.then269, label %lor.lhs.false256

lor.lhs.false256:                                 ; preds = %lor.lhs.false252
  %arrayidx257 = getelementptr inbounds [3 x i32], ptr %sample, i64 0, i64 2
  %97 = load i32, ptr %arrayidx257, align 4, !tbaa !14
  %cmp258 = icmp ne i32 %97, 17
  br i1 %cmp258, label %if.then269, label %lor.lhs.false260

lor.lhs.false260:                                 ; preds = %lor.lhs.false256
  %98 = load i32, ptr %width, align 4, !tbaa !14
  %cmp261 = icmp slt i32 %98, 1
  br i1 %cmp261, label %if.then269, label %lor.lhs.false263

lor.lhs.false263:                                 ; preds = %lor.lhs.false260
  %99 = load i32, ptr %width, align 4, !tbaa !14
  %cmp264 = icmp sgt i32 %99, 256
  br i1 %cmp264, label %if.then269, label %lor.lhs.false266

lor.lhs.false266:                                 ; preds = %lor.lhs.false263
  %100 = load i32, ptr %height, align 4, !tbaa !14
  %cmp267 = icmp slt i32 %100, 1
  br i1 %cmp267, label %if.then269, label %if.end270

if.then269:                                       ; preds = %lor.lhs.false266, %lor.lhs.false263, %lor.lhs.false260, %lor.lhs.false256, %lor.lhs.false252, %lor.lhs.false249, %lor.lhs.false246, %lor.lhs.false243, %lor.lhs.false240, %lor.lhs.false237, %while.end231
  call void @message(ptr noundef @.str.8) #4
  store i64 0, ptr %retval, align 8
  store i32 1, ptr %cleanup.dest.slot, align 4
  br label %cleanup481

if.end270:                                        ; preds = %lor.lhs.false266
  %101 = load i32, ptr %hmax, align 4, !tbaa !14
  %mul271 = mul nsw i32 8, %101
  store i32 %mul271, ptr %bw, align 4, !tbaa !14
  %102 = load i32, ptr %vmax, align 4, !tbaa !14
  %mul272 = mul nsw i32 8, %102
  store i32 %mul272, ptr %bh, align 4, !tbaa !14
  %103 = load i32, ptr %width, align 4, !tbaa !14
  %104 = load i32, ptr %bw, align 4, !tbaa !14
  %add273 = add nsw i32 %103, %104
  %sub274 = sub nsw i32 %add273, 1
  %105 = load i32, ptr %bw, align 4, !tbaa !14
  %div = sdiv i32 %sub274, %105
  store i32 %div, ptr %mcus_x, align 4, !tbaa !14
  %106 = load i32, ptr %height, align 4, !tbaa !14
  %107 = load i32, ptr %bh, align 4, !tbaa !14
  %add275 = add nsw i32 %106, %107
  %sub276 = sub nsw i32 %add275, 1
  %108 = load i32, ptr %bh, align 4, !tbaa !14
  %div277 = sdiv i32 %sub276, %108
  store i32 %div277, ptr %mcus_y, align 4, !tbaa !14
  %109 = load i32, ptr %width, align 4, !tbaa !14
  %mul278 = mul nsw i32 %109, 3
  %add279 = add nsw i32 %mul278, 3
  %and280 = and i32 %add279, -4
  store i32 %and280, ptr %stride, align 4, !tbaa !14
  %110 = load i32, ptr %stride, align 4, !tbaa !14
  %conv281 = sext i32 %110 to i64
  %111 = load i32, ptr %height, align 4, !tbaa !14
  %conv282 = sext i32 %111 to i64
  %mul283 = mul i64 %conv281, %conv282
  %add284 = add i64 54, %mul283
  store i64 %add284, ptr %size, align 8, !tbaa !30
  store i8 66, ptr @bmp, align 1, !tbaa !22
  store i8 77, ptr getelementptr inbounds nuw (i8, ptr @bmp, i64 1), align 1, !tbaa !22
  %112 = load i64, ptr %size, align 8, !tbaa !30
  call void @put32(i32 noundef 2, i64 noundef %112) #4
  call void @put32(i32 noundef 10, i64 noundef 54) #4
  call void @put32(i32 noundef 14, i64 noundef 40) #4
  %113 = load i32, ptr %width, align 4, !tbaa !14
  %conv285 = sext i32 %113 to i64
  call void @put32(i32 noundef 18, i64 noundef %conv285) #4
  %114 = load i32, ptr %height, align 4, !tbaa !14
  %conv286 = sext i32 %114 to i64
  %sub287 = sub nsw i64 0, %conv286
  call void @put32(i32 noundef 22, i64 noundef %sub287) #4
  store i8 1, ptr getelementptr inbounds nuw (i8, ptr @bmp, i64 26), align 1, !tbaa !22
  store i8 24, ptr getelementptr inbounds nuw (i8, ptr @bmp, i64 28), align 1, !tbaa !22
  %115 = load i64, ptr %size, align 8, !tbaa !30
  %sub288 = sub i64 %115, 54
  call void @put32(i32 noundef 34, i64 noundef %sub288) #4
  call void @put32(i32 noundef 38, i64 noundef 2835) #4
  call void @put32(i32 noundef 42, i64 noundef 2835) #4
  %call289 = call i32 @llrm_os_create(ptr noundef @.str.9) #4
  store i32 %call289, ptr %out, align 4, !tbaa !14
  %116 = load i32, ptr %out, align 4, !tbaa !14
  %cmp290 = icmp slt i32 %116, 0
  br i1 %cmp290, label %if.then292, label %if.end293

if.then292:                                       ; preds = %if.end270
  call void @message(ptr noundef @.str.10) #4
  store i64 0, ptr %retval, align 8
  store i32 1, ptr %cleanup.dest.slot, align 4
  br label %cleanup481

if.end293:                                        ; preds = %if.end270
  %117 = load i32, ptr %out, align 4, !tbaa !14
  call void @emit(i32 noundef %117, ptr noundef @bmp, i32 noundef 54) #4
  store i32 0, ptr %i, align 4, !tbaa !14
  br label %for.cond294

for.cond294:                                      ; preds = %for.inc300, %if.end293
  %118 = load i32, ptr %i, align 4, !tbaa !14
  %cmp295 = icmp slt i32 %118, 3
  br i1 %cmp295, label %for.body297, label %for.end302

for.body297:                                      ; preds = %for.cond294
  %119 = load i32, ptr %i, align 4, !tbaa !14
  %idxprom298 = sext i32 %119 to i64
  %arrayidx299 = getelementptr inbounds [3 x i32], ptr %pred, i64 0, i64 %idxprom298
  store i32 0, ptr %arrayidx299, align 4, !tbaa !14
  br label %for.inc300

for.inc300:                                       ; preds = %for.body297
  %120 = load i32, ptr %i, align 4, !tbaa !14
  %inc301 = add nsw i32 %120, 1
  store i32 %inc301, ptr %i, align 4, !tbaa !14
  br label %for.cond294, !llvm.loop !32

for.end302:                                       ; preds = %for.cond294
  %121 = load i32, ptr %interval, align 4, !tbaa !14
  store i32 %121, ptr %left, align 4, !tbaa !14
  store i32 0, ptr %my, align 4, !tbaa !14
  br label %for.cond303

for.cond303:                                      ; preds = %for.inc474, %for.end302
  %122 = load i32, ptr %my, align 4, !tbaa !14
  %123 = load i32, ptr %mcus_y, align 4, !tbaa !14
  %cmp304 = icmp slt i32 %122, %123
  br i1 %cmp304, label %land.rhs306, label %land.end309

land.rhs306:                                      ; preds = %for.cond303
  %124 = load i32, ptr @bad, align 4, !tbaa !14
  %tobool307 = icmp ne i32 %124, 0
  %lnot308 = xor i1 %tobool307, true
  br label %land.end309

land.end309:                                      ; preds = %land.rhs306, %for.cond303
  %125 = phi i1 [ false, %for.cond303 ], [ %lnot308, %land.rhs306 ]
  br i1 %125, label %for.body310, label %for.end476

for.body310:                                      ; preds = %land.end309
  store i32 0, ptr %mx, align 4, !tbaa !14
  br label %for.cond311

for.cond311:                                      ; preds = %for.inc446, %for.body310
  %126 = load i32, ptr %mx, align 4, !tbaa !14
  %127 = load i32, ptr %mcus_x, align 4, !tbaa !14
  %cmp312 = icmp slt i32 %126, %127
  br i1 %cmp312, label %land.rhs314, label %land.end317

land.rhs314:                                      ; preds = %for.cond311
  %128 = load i32, ptr @bad, align 4, !tbaa !14
  %tobool315 = icmp ne i32 %128, 0
  %lnot316 = xor i1 %tobool315, true
  br label %land.end317

land.end317:                                      ; preds = %land.rhs314, %for.cond311
  %129 = phi i1 [ false, %for.cond311 ], [ %lnot316, %land.rhs314 ]
  br i1 %129, label %for.body318, label %for.end448

for.body318:                                      ; preds = %land.end317
  %130 = load i32, ptr %interval, align 4, !tbaa !14
  %tobool319 = icmp ne i32 %130, 0
  br i1 %tobool319, label %land.lhs.true320, label %if.end333

land.lhs.true320:                                 ; preds = %for.body318
  %131 = load i32, ptr %left, align 4, !tbaa !14
  %cmp321 = icmp eq i32 %131, 0
  br i1 %cmp321, label %if.then323, label %if.end333

if.then323:                                       ; preds = %land.lhs.true320
  call void @restart() #4
  store i32 0, ptr %i, align 4, !tbaa !14
  br label %for.cond324

for.cond324:                                      ; preds = %for.inc330, %if.then323
  %132 = load i32, ptr %i, align 4, !tbaa !14
  %cmp325 = icmp slt i32 %132, 3
  br i1 %cmp325, label %for.body327, label %for.end332

for.body327:                                      ; preds = %for.cond324
  %133 = load i32, ptr %i, align 4, !tbaa !14
  %idxprom328 = sext i32 %133 to i64
  %arrayidx329 = getelementptr inbounds [3 x i32], ptr %pred, i64 0, i64 %idxprom328
  store i32 0, ptr %arrayidx329, align 4, !tbaa !14
  br label %for.inc330

for.inc330:                                       ; preds = %for.body327
  %134 = load i32, ptr %i, align 4, !tbaa !14
  %inc331 = add nsw i32 %134, 1
  store i32 %inc331, ptr %i, align 4, !tbaa !14
  br label %for.cond324, !llvm.loop !33

for.end332:                                       ; preds = %for.cond324
  %135 = load i32, ptr %interval, align 4, !tbaa !14
  store i32 %135, ptr %left, align 4, !tbaa !14
  br label %if.end333

if.end333:                                        ; preds = %for.end332, %land.lhs.true320, %for.body318
  %136 = load i32, ptr %left, align 4, !tbaa !14
  %dec334 = add nsw i32 %136, -1
  store i32 %dec334, ptr %left, align 4, !tbaa !14
  store i32 0, ptr %c, align 4, !tbaa !14
  br label %for.cond335

for.cond335:                                      ; preds = %for.inc443, %if.end333
  %137 = load i32, ptr %c, align 4, !tbaa !14
  %cmp336 = icmp slt i32 %137, 3
  br i1 %cmp336, label %for.body338, label %for.end445

for.body338:                                      ; preds = %for.cond335
  call void @llvm.lifetime.start.p0(i64 -1, ptr %h) #3
  %138 = load i32, ptr %c, align 4, !tbaa !14
  %tobool339 = icmp ne i32 %138, 0
  br i1 %tobool339, label %cond.true340, label %cond.false341

cond.true340:                                     ; preds = %for.body338
  br label %cond.end342

cond.false341:                                    ; preds = %for.body338
  %139 = load i32, ptr %hmax, align 4, !tbaa !14
  br label %cond.end342

cond.end342:                                      ; preds = %cond.false341, %cond.true340
  %cond343 = phi i32 [ 1, %cond.true340 ], [ %139, %cond.false341 ]
  store i32 %cond343, ptr %h, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %v) #3
  %140 = load i32, ptr %c, align 4, !tbaa !14
  %tobool344 = icmp ne i32 %140, 0
  br i1 %tobool344, label %cond.true345, label %cond.false346

cond.true345:                                     ; preds = %cond.end342
  br label %cond.end347

cond.false346:                                    ; preds = %cond.end342
  %141 = load i32, ptr %vmax, align 4, !tbaa !14
  br label %cond.end347

cond.end347:                                      ; preds = %cond.false346, %cond.true345
  %cond348 = phi i32 [ 1, %cond.true345 ], [ %141, %cond.false346 ]
  store i32 %cond348, ptr %v, align 4, !tbaa !14
  store i32 0, ptr %by, align 4, !tbaa !14
  br label %for.cond349

for.cond349:                                      ; preds = %for.inc440, %cond.end347
  %142 = load i32, ptr %by, align 4, !tbaa !14
  %143 = load i32, ptr %v, align 4, !tbaa !14
  %cmp350 = icmp slt i32 %142, %143
  br i1 %cmp350, label %for.body352, label %for.end442

for.body352:                                      ; preds = %for.cond349
  store i32 0, ptr %bx, align 4, !tbaa !14
  br label %for.cond353

for.cond353:                                      ; preds = %for.inc437, %for.body352
  %144 = load i32, ptr %bx, align 4, !tbaa !14
  %145 = load i32, ptr %h, align 4, !tbaa !14
  %cmp354 = icmp slt i32 %144, %145
  br i1 %cmp354, label %for.body356, label %for.end439

for.body356:                                      ; preds = %for.cond353
  store i32 0, ptr %k, align 4, !tbaa !14
  br label %for.cond357

for.cond357:                                      ; preds = %for.inc363, %for.body356
  %146 = load i32, ptr %k, align 4, !tbaa !14
  %cmp358 = icmp slt i32 %146, 64
  br i1 %cmp358, label %for.body360, label %for.end365

for.body360:                                      ; preds = %for.cond357
  %147 = load i32, ptr %k, align 4, !tbaa !14
  %idxprom361 = sext i32 %147 to i64
  %arrayidx362 = getelementptr inbounds [64 x i64], ptr @coef, i64 0, i64 %idxprom361
  store i64 0, ptr %arrayidx362, align 8, !tbaa !30
  br label %for.inc363

for.inc363:                                       ; preds = %for.body360
  %148 = load i32, ptr %k, align 4, !tbaa !14
  %inc364 = add nsw i32 %148, 1
  store i32 %inc364, ptr %k, align 4, !tbaa !14
  br label %for.cond357, !llvm.loop !34

for.end365:                                       ; preds = %for.cond357
  %149 = load i32, ptr %c, align 4, !tbaa !14
  %idxprom366 = sext i32 %149 to i64
  %arrayidx367 = getelementptr inbounds [3 x i32], ptr %dcsel, i64 0, i64 %idxprom366
  %150 = load i32, ptr %arrayidx367, align 4, !tbaa !14
  %call368 = call i32 @decode(i32 noundef %150) #4
  store i32 %call368, ptr %t, align 4, !tbaa !14
  %151 = load i32, ptr %t, align 4, !tbaa !14
  %tobool369 = icmp ne i32 %151, 0
  br i1 %tobool369, label %if.then370, label %if.end376

if.then370:                                       ; preds = %for.end365
  %152 = load i32, ptr %t, align 4, !tbaa !14
  %call371 = call i32 @receive(i32 noundef %152) #4
  %153 = load i32, ptr %t, align 4, !tbaa !14
  %call372 = call i32 @extend(i32 noundef %call371, i32 noundef %153) #4
  %154 = load i32, ptr %c, align 4, !tbaa !14
  %idxprom373 = sext i32 %154 to i64
  %arrayidx374 = getelementptr inbounds [3 x i32], ptr %pred, i64 0, i64 %idxprom373
  %155 = load i32, ptr %arrayidx374, align 4, !tbaa !14
  %add375 = add nsw i32 %155, %call372
  store i32 %add375, ptr %arrayidx374, align 4, !tbaa !14
  br label %if.end376

if.end376:                                        ; preds = %if.then370, %for.end365
  %156 = load i32, ptr %c, align 4, !tbaa !14
  %idxprom377 = sext i32 %156 to i64
  %arrayidx378 = getelementptr inbounds [3 x i32], ptr %pred, i64 0, i64 %idxprom377
  %157 = load i32, ptr %arrayidx378, align 4, !tbaa !14
  %conv379 = sext i32 %157 to i64
  %158 = load i32, ptr %c, align 4, !tbaa !14
  %idxprom380 = sext i32 %158 to i64
  %arrayidx381 = getelementptr inbounds [3 x i32], ptr %qsel, i64 0, i64 %idxprom380
  %159 = load i32, ptr %arrayidx381, align 4, !tbaa !14
  %idxprom382 = sext i32 %159 to i64
  %arrayidx383 = getelementptr inbounds [4 x [64 x i32]], ptr @quant, i64 0, i64 %idxprom382
  %arrayidx384 = getelementptr inbounds [64 x i32], ptr %arrayidx383, i64 0, i64 0
  %160 = load i32, ptr %arrayidx384, align 4, !tbaa !14
  %conv385 = sext i32 %160 to i64
  %mul386 = mul nsw i64 %conv379, %conv385
  store i64 %mul386, ptr @coef, align 8, !tbaa !30
  store i32 1, ptr %k, align 4, !tbaa !14
  br label %while.cond387

while.cond387:                                    ; preds = %cleanup.cont, %cleanup, %if.end376
  %161 = load i32, ptr %k, align 4, !tbaa !14
  %cmp388 = icmp slt i32 %161, 64
  br i1 %cmp388, label %land.rhs390, label %land.end393

land.rhs390:                                      ; preds = %while.cond387
  %162 = load i32, ptr @bad, align 4, !tbaa !14
  %tobool391 = icmp ne i32 %162, 0
  %lnot392 = xor i1 %tobool391, true
  br label %land.end393

land.end393:                                      ; preds = %land.rhs390, %while.cond387
  %163 = phi i1 [ false, %while.cond387 ], [ %lnot392, %land.rhs390 ]
  br i1 %163, label %while.body394, label %while.end432

while.body394:                                    ; preds = %land.end393
  call void @llvm.lifetime.start.p0(i64 -1, ptr %rs) #3
  %164 = load i32, ptr %c, align 4, !tbaa !14
  %idxprom395 = sext i32 %164 to i64
  %arrayidx396 = getelementptr inbounds [3 x i32], ptr %acsel, i64 0, i64 %idxprom395
  %165 = load i32, ptr %arrayidx396, align 4, !tbaa !14
  %call397 = call i32 @decode(i32 noundef %165) #4
  store i32 %call397, ptr %rs, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %run) #3
  %166 = load i32, ptr %rs, align 4, !tbaa !14
  %shr398 = ashr i32 %166, 4
  store i32 %shr398, ptr %run, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %size_) #3
  %167 = load i32, ptr %rs, align 4, !tbaa !14
  %and399 = and i32 %167, 15
  store i32 %and399, ptr %size_, align 4, !tbaa !14
  %168 = load i32, ptr %size_, align 4, !tbaa !14
  %cmp400 = icmp eq i32 %168, 0
  br i1 %cmp400, label %if.then402, label %if.end408

if.then402:                                       ; preds = %while.body394
  %169 = load i32, ptr %run, align 4, !tbaa !14
  %cmp403 = icmp ne i32 %169, 15
  br i1 %cmp403, label %if.then405, label %if.end406

if.then405:                                       ; preds = %if.then402
  store i32 60, ptr %cleanup.dest.slot, align 4
  br label %cleanup

if.end406:                                        ; preds = %if.then402
  %170 = load i32, ptr %k, align 4, !tbaa !14
  %add407 = add nsw i32 %170, 16
  store i32 %add407, ptr %k, align 4, !tbaa !14
  store i32 59, ptr %cleanup.dest.slot, align 4
  br label %cleanup, !llvm.loop !35

if.end408:                                        ; preds = %while.body394
  %171 = load i32, ptr %run, align 4, !tbaa !14
  %172 = load i32, ptr %k, align 4, !tbaa !14
  %add409 = add nsw i32 %172, %171
  store i32 %add409, ptr %k, align 4, !tbaa !14
  %173 = load i32, ptr %k, align 4, !tbaa !14
  %cmp410 = icmp sgt i32 %173, 63
  br i1 %cmp410, label %if.then412, label %if.end413

if.then412:                                       ; preds = %if.end408
  store i32 60, ptr %cleanup.dest.slot, align 4
  br label %cleanup

if.end413:                                        ; preds = %if.end408
  %174 = load i32, ptr %size_, align 4, !tbaa !14
  %call414 = call i32 @receive(i32 noundef %174) #4
  %175 = load i32, ptr %size_, align 4, !tbaa !14
  %call415 = call i32 @extend(i32 noundef %call414, i32 noundef %175) #4
  %conv416 = sext i32 %call415 to i64
  %176 = load i32, ptr %c, align 4, !tbaa !14
  %idxprom417 = sext i32 %176 to i64
  %arrayidx418 = getelementptr inbounds [3 x i32], ptr %qsel, i64 0, i64 %idxprom417
  %177 = load i32, ptr %arrayidx418, align 4, !tbaa !14
  %idxprom419 = sext i32 %177 to i64
  %arrayidx420 = getelementptr inbounds [4 x [64 x i32]], ptr @quant, i64 0, i64 %idxprom419
  %178 = load i32, ptr %k, align 4, !tbaa !14
  %idxprom421 = sext i32 %178 to i64
  %arrayidx422 = getelementptr inbounds [64 x i32], ptr %arrayidx420, i64 0, i64 %idxprom421
  %179 = load i32, ptr %arrayidx422, align 4, !tbaa !14
  %conv423 = sext i32 %179 to i64
  %mul424 = mul nsw i64 %conv416, %conv423
  %180 = load i32, ptr %k, align 4, !tbaa !14
  %idxprom425 = sext i32 %180 to i64
  %arrayidx426 = getelementptr inbounds [64 x i8], ptr @zigzag, i64 0, i64 %idxprom425
  %181 = load i8, ptr %arrayidx426, align 1, !tbaa !22
  %idxprom427 = zext i8 %181 to i64
  %arrayidx428 = getelementptr inbounds nuw [64 x i64], ptr @coef, i64 0, i64 %idxprom427
  store i64 %mul424, ptr %arrayidx428, align 8, !tbaa !30
  %182 = load i32, ptr %k, align 4, !tbaa !14
  %inc429 = add nsw i32 %182, 1
  store i32 %inc429, ptr %k, align 4, !tbaa !14
  store i32 0, ptr %cleanup.dest.slot, align 4
  br label %cleanup

cleanup:                                          ; preds = %if.end413, %if.then412, %if.end406, %if.then405
  call void @llvm.lifetime.end.p0(i64 -1, ptr %size_) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %run) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %rs) #3
  %cleanup.dest = load i32, ptr %cleanup.dest.slot, align 4
  switch i32 %cleanup.dest, label %unreachable [
    i32 0, label %cleanup.cont
    i32 60, label %while.end432
    i32 59, label %while.cond387
  ]

cleanup.cont:                                     ; preds = %cleanup
  br label %while.cond387, !llvm.loop !35

while.end432:                                     ; preds = %cleanup, %land.end393
  %183 = load i32, ptr %c, align 4, !tbaa !14
  %184 = load i32, ptr %mx, align 4, !tbaa !14
  %185 = load i32, ptr %h, align 4, !tbaa !14
  %mul433 = mul nsw i32 %184, %185
  %186 = load i32, ptr %bx, align 4, !tbaa !14
  %add434 = add nsw i32 %mul433, %186
  %mul435 = mul nsw i32 %add434, 8
  %187 = load i32, ptr %by, align 4, !tbaa !14
  %mul436 = mul nsw i32 %187, 8
  call void @idct(i32 noundef %183, i32 noundef %mul435, i32 noundef %mul436) #4
  br label %for.inc437

for.inc437:                                       ; preds = %while.end432
  %188 = load i32, ptr %bx, align 4, !tbaa !14
  %inc438 = add nsw i32 %188, 1
  store i32 %inc438, ptr %bx, align 4, !tbaa !14
  br label %for.cond353, !llvm.loop !36

for.end439:                                       ; preds = %for.cond353
  br label %for.inc440

for.inc440:                                       ; preds = %for.end439
  %189 = load i32, ptr %by, align 4, !tbaa !14
  %inc441 = add nsw i32 %189, 1
  store i32 %inc441, ptr %by, align 4, !tbaa !14
  br label %for.cond349, !llvm.loop !37

for.end442:                                       ; preds = %for.cond349
  call void @llvm.lifetime.end.p0(i64 -1, ptr %v) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %h) #3
  br label %for.inc443

for.inc443:                                       ; preds = %for.end442
  %190 = load i32, ptr %c, align 4, !tbaa !14
  %inc444 = add nsw i32 %190, 1
  store i32 %inc444, ptr %c, align 4, !tbaa !14
  br label %for.cond335, !llvm.loop !38

for.end445:                                       ; preds = %for.cond335
  br label %for.inc446

for.inc446:                                       ; preds = %for.end445
  %191 = load i32, ptr %mx, align 4, !tbaa !14
  %inc447 = add nsw i32 %191, 1
  store i32 %inc447, ptr %mx, align 4, !tbaa !14
  br label %for.cond311, !llvm.loop !39

for.end448:                                       ; preds = %land.end317
  store i32 0, ptr %i, align 4, !tbaa !14
  br label %for.cond449

for.cond449:                                      ; preds = %for.inc471, %for.end448
  %192 = load i32, ptr %i, align 4, !tbaa !14
  %193 = load i32, ptr %bh, align 4, !tbaa !14
  %cmp450 = icmp slt i32 %192, %193
  br i1 %cmp450, label %land.rhs452, label %land.end457

land.rhs452:                                      ; preds = %for.cond449
  %194 = load i32, ptr %my, align 4, !tbaa !14
  %195 = load i32, ptr %bh, align 4, !tbaa !14
  %mul453 = mul nsw i32 %194, %195
  %196 = load i32, ptr %i, align 4, !tbaa !14
  %add454 = add nsw i32 %mul453, %196
  %197 = load i32, ptr %height, align 4, !tbaa !14
  %cmp455 = icmp slt i32 %add454, %197
  br label %land.end457

land.end457:                                      ; preds = %land.rhs452, %for.cond449
  %198 = phi i1 [ false, %for.cond449 ], [ %cmp455, %land.rhs452 ]
  br i1 %198, label %for.body458, label %for.end473

for.body458:                                      ; preds = %land.end457
  %199 = load i32, ptr %i, align 4, !tbaa !14
  %200 = load i32, ptr %width, align 4, !tbaa !14
  %201 = load i32, ptr %hmax, align 4, !tbaa !14
  %sub459 = sub nsw i32 %201, 1
  %202 = load i32, ptr %vmax, align 4, !tbaa !14
  %sub460 = sub nsw i32 %202, 1
  call void @convert(i32 noundef %199, i32 noundef %200, i32 noundef %sub459, i32 noundef %sub460) #4
  %203 = load i32, ptr %width, align 4, !tbaa !14
  %mul461 = mul nsw i32 %203, 3
  store i32 %mul461, ptr %k, align 4, !tbaa !14
  br label %for.cond462

for.cond462:                                      ; preds = %for.inc468, %for.body458
  %204 = load i32, ptr %k, align 4, !tbaa !14
  %205 = load i32, ptr %stride, align 4, !tbaa !14
  %cmp463 = icmp slt i32 %204, %205
  br i1 %cmp463, label %for.body465, label %for.end470

for.body465:                                      ; preds = %for.cond462
  %206 = load i32, ptr %k, align 4, !tbaa !14
  %idxprom466 = sext i32 %206 to i64
  %arrayidx467 = getelementptr inbounds [771 x i8], ptr @line, i64 0, i64 %idxprom466
  store i8 0, ptr %arrayidx467, align 1, !tbaa !22
  br label %for.inc468

for.inc468:                                       ; preds = %for.body465
  %207 = load i32, ptr %k, align 4, !tbaa !14
  %inc469 = add nsw i32 %207, 1
  store i32 %inc469, ptr %k, align 4, !tbaa !14
  br label %for.cond462, !llvm.loop !40

for.end470:                                       ; preds = %for.cond462
  %208 = load i32, ptr %out, align 4, !tbaa !14
  %209 = load i32, ptr %stride, align 4, !tbaa !14
  call void @emit(i32 noundef %208, ptr noundef @line, i32 noundef %209) #4
  br label %for.inc471

for.inc471:                                       ; preds = %for.end470
  %210 = load i32, ptr %i, align 4, !tbaa !14
  %inc472 = add nsw i32 %210, 1
  store i32 %inc472, ptr %i, align 4, !tbaa !14
  br label %for.cond449, !llvm.loop !41

for.end473:                                       ; preds = %land.end457
  br label %for.inc474

for.inc474:                                       ; preds = %for.end473
  %211 = load i32, ptr %my, align 4, !tbaa !14
  %inc475 = add nsw i32 %211, 1
  store i32 %inc475, ptr %my, align 4, !tbaa !14
  br label %for.cond303, !llvm.loop !42

for.end476:                                       ; preds = %land.end309
  %212 = load i32, ptr %out, align 4, !tbaa !14
  %call477 = call i64 @llrm_os_close(i32 noundef %212) #4
  %conv478 = trunc i64 %call477 to i32
  %213 = load i32, ptr @infile, align 4, !tbaa !14
  %call479 = call i64 @llrm_os_close(i32 noundef %213) #4
  %conv480 = trunc i64 %call479 to i32
  %214 = load i64, ptr @adler_b, align 8, !tbaa !30
  %shl = shl i64 %214, 16
  %215 = load i64, ptr @adler_a, align 8, !tbaa !30
  %or = or i64 %shl, %215
  store i64 %or, ptr %retval, align 8
  store i32 1, ptr %cleanup.dest.slot, align 4
  br label %cleanup481

cleanup481:                                       ; preds = %for.end476, %if.then292, %if.then269, %if.then172, %if.then156, %if.then147, %if.then109, %if.then29, %if.then5, %if.then
  call void @llvm.lifetime.end.p0(i64 -1, ptr %size) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %out) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %left) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %stride) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %bh) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %bw) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %by) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %bx) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %my) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %mx) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %mcus_y) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %mcus_x) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %vmax) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %hmax) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %t) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %c) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %k) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %i) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %length) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %marker) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %comps) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %scanned) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %interval) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %height) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %width) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %pred) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %acsel) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %dcsel) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %qsel) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %sample) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %id) #3
  %216 = load i64, ptr %retval, align 8
  ret i64 %216

unreachable:                                      ; preds = %cleanup
  unreachable
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.start.p0(i64 immarg, ptr captures(none)) #1

; Function Attrs: optsize
declare i32 @llrm_os_open(ptr noundef, i8 noundef) #2

; Function Attrs: nounwind optsize
define internal void @message(ptr noundef %text) #0 {
entry:
  %text.addr = alloca ptr, align 8
  %length = alloca i32, align 4
  store ptr %text, ptr %text.addr, align 8, !tbaa !43
  call void @llvm.lifetime.start.p0(i64 -1, ptr %length) #3
  store i32 0, ptr %length, align 4, !tbaa !14
  br label %while.cond

while.cond:                                       ; preds = %while.body, %entry
  %0 = load ptr, ptr %text.addr, align 8, !tbaa !43
  %1 = load i32, ptr %length, align 4, !tbaa !14
  %idxprom = sext i32 %1 to i64
  %arrayidx = getelementptr inbounds i8, ptr %0, i64 %idxprom
  %2 = load i8, ptr %arrayidx, align 1, !tbaa !22
  %tobool = icmp ne i8 %2, 0
  br i1 %tobool, label %while.body, label %while.end

while.body:                                       ; preds = %while.cond
  %3 = load i32, ptr %length, align 4, !tbaa !14
  %inc = add nsw i32 %3, 1
  store i32 %inc, ptr %length, align 4, !tbaa !14
  br label %while.cond, !llvm.loop !46

while.end:                                        ; preds = %while.cond
  %4 = load ptr, ptr %text.addr, align 8, !tbaa !43
  %5 = load i32, ptr %length, align 4, !tbaa !14
  %conv = sext i32 %5 to i64
  %call = call i32 @llrm_os_write_file(i32 noundef 1, ptr noundef %4, i64 noundef %conv) #4
  call void @llvm.lifetime.end.p0(i64 -1, ptr %length) #3
  ret void
}

; Function Attrs: nounwind optsize
define internal i32 @next() #0 {
entry:
  %retval = alloca i32, align 4
  %0 = load i32, ptr @inpos, align 4, !tbaa !14
  %1 = load i32, ptr @inlen, align 4, !tbaa !14
  %cmp = icmp eq i32 %0, %1
  br i1 %cmp, label %if.then, label %if.end3

if.then:                                          ; preds = %entry
  %2 = load i32, ptr @infile, align 4, !tbaa !14
  %call = call i32 @llrm_os_read(i32 noundef %2, ptr noundef @inbuf, i64 noundef 512) #4
  store i32 %call, ptr @inlen, align 4, !tbaa !14
  store i32 0, ptr @inpos, align 4, !tbaa !14
  %3 = load i32, ptr @inlen, align 4, !tbaa !14
  %cmp1 = icmp sle i32 %3, 0
  br i1 %cmp1, label %if.then2, label %if.end

if.then2:                                         ; preds = %if.then
  store i32 0, ptr @inlen, align 4, !tbaa !14
  store i32 1, ptr @bad, align 4, !tbaa !14
  store i32 0, ptr %retval, align 4
  br label %return

if.end:                                           ; preds = %if.then
  br label %if.end3

if.end3:                                          ; preds = %if.end, %entry
  %4 = load i32, ptr @inpos, align 4, !tbaa !14
  %inc = add nsw i32 %4, 1
  store i32 %inc, ptr @inpos, align 4, !tbaa !14
  %idxprom = sext i32 %4 to i64
  %arrayidx = getelementptr inbounds [512 x i8], ptr @inbuf, i64 0, i64 %idxprom
  %5 = load i8, ptr %arrayidx, align 1, !tbaa !22
  %conv = zext i8 %5 to i32
  store i32 %conv, ptr %retval, align 4
  br label %return

return:                                           ; preds = %if.end3, %if.then2
  %6 = load i32, ptr %retval, align 4
  ret i32 %6
}

; Function Attrs: nounwind optsize
define internal i32 @next16() #0 {
entry:
  %high = alloca i32, align 4
  call void @llvm.lifetime.start.p0(i64 -1, ptr %high) #3
  %call = call i32 @next() #4
  store i32 %call, ptr %high, align 4, !tbaa !14
  %0 = load i32, ptr %high, align 4, !tbaa !14
  %mul = mul nsw i32 %0, 256
  %call1 = call i32 @next() #4
  %add = add nsw i32 %mul, %call1
  call void @llvm.lifetime.end.p0(i64 -1, ptr %high) #3
  ret i32 %add
}

; Function Attrs: nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)
declare void @llvm.lifetime.end.p0(i64 immarg, ptr captures(none)) #1

; Function Attrs: nounwind optsize
define internal void @put32(i32 noundef %at, i64 noundef %value) #0 {
entry:
  %at.addr = alloca i32, align 4
  %value.addr = alloca i64, align 8
  %i = alloca i32, align 4
  store i32 %at, ptr %at.addr, align 4, !tbaa !14
  store i64 %value, ptr %value.addr, align 8, !tbaa !30
  call void @llvm.lifetime.start.p0(i64 -1, ptr %i) #3
  store i32 0, ptr %i, align 4, !tbaa !14
  br label %for.cond

for.cond:                                         ; preds = %for.inc, %entry
  %0 = load i32, ptr %i, align 4, !tbaa !14
  %cmp = icmp slt i32 %0, 4
  br i1 %cmp, label %for.body, label %for.end

for.body:                                         ; preds = %for.cond
  %1 = load i64, ptr %value.addr, align 8, !tbaa !30
  %2 = load i32, ptr %i, align 4, !tbaa !14
  %mul = mul nsw i32 8, %2
  %sh_prom = zext i32 %mul to i64
  %shr = lshr i64 %1, %sh_prom
  %conv = trunc i64 %shr to i8
  %3 = load i32, ptr %at.addr, align 4, !tbaa !14
  %4 = load i32, ptr %i, align 4, !tbaa !14
  %add = add nsw i32 %3, %4
  %idxprom = sext i32 %add to i64
  %arrayidx = getelementptr inbounds [54 x i8], ptr @bmp, i64 0, i64 %idxprom
  store i8 %conv, ptr %arrayidx, align 1, !tbaa !22
  br label %for.inc

for.inc:                                          ; preds = %for.body
  %5 = load i32, ptr %i, align 4, !tbaa !14
  %inc = add nsw i32 %5, 1
  store i32 %inc, ptr %i, align 4, !tbaa !14
  br label %for.cond, !llvm.loop !47

for.end:                                          ; preds = %for.cond
  call void @llvm.lifetime.end.p0(i64 -1, ptr %i) #3
  ret void
}

; Function Attrs: optsize
declare i32 @llrm_os_create(ptr noundef) #2

; Function Attrs: nounwind optsize
define internal void @emit(i32 noundef %out, ptr noundef %data, i32 noundef %count) #0 {
entry:
  %out.addr = alloca i32, align 4
  %data.addr = alloca ptr, align 8
  %count.addr = alloca i32, align 4
  %i = alloca i32, align 4
  store i32 %out, ptr %out.addr, align 4, !tbaa !14
  store ptr %data, ptr %data.addr, align 8, !tbaa !43
  store i32 %count, ptr %count.addr, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %i) #3
  %0 = load i32, ptr %out.addr, align 4, !tbaa !14
  %1 = load ptr, ptr %data.addr, align 8, !tbaa !43
  %2 = load i32, ptr %count.addr, align 4, !tbaa !14
  %conv = sext i32 %2 to i64
  %call = call i32 @llrm_os_write_file(i32 noundef %0, ptr noundef %1, i64 noundef %conv) #4
  store i32 0, ptr %i, align 4, !tbaa !14
  br label %for.cond

for.cond:                                         ; preds = %for.inc, %entry
  %3 = load i32, ptr %i, align 4, !tbaa !14
  %4 = load i32, ptr %count.addr, align 4, !tbaa !14
  %cmp = icmp slt i32 %3, %4
  br i1 %cmp, label %for.body, label %for.end

for.body:                                         ; preds = %for.cond
  %5 = load ptr, ptr %data.addr, align 8, !tbaa !43
  %6 = load i32, ptr %i, align 4, !tbaa !14
  %idxprom = sext i32 %6 to i64
  %arrayidx = getelementptr inbounds i8, ptr %5, i64 %idxprom
  %7 = load i8, ptr %arrayidx, align 1, !tbaa !22
  %conv2 = zext i8 %7 to i64
  %8 = load i64, ptr @adler_a, align 8, !tbaa !30
  %add = add i64 %8, %conv2
  store i64 %add, ptr @adler_a, align 8, !tbaa !30
  %9 = load i64, ptr @adler_a, align 8, !tbaa !30
  %cmp3 = icmp uge i64 %9, 65521
  br i1 %cmp3, label %if.then, label %if.end

if.then:                                          ; preds = %for.body
  %10 = load i64, ptr @adler_a, align 8, !tbaa !30
  %sub = sub i64 %10, 65521
  store i64 %sub, ptr @adler_a, align 8, !tbaa !30
  br label %if.end

if.end:                                           ; preds = %if.then, %for.body
  %11 = load i64, ptr @adler_a, align 8, !tbaa !30
  %12 = load i64, ptr @adler_b, align 8, !tbaa !30
  %add5 = add i64 %12, %11
  store i64 %add5, ptr @adler_b, align 8, !tbaa !30
  %13 = load i64, ptr @adler_b, align 8, !tbaa !30
  %cmp6 = icmp uge i64 %13, 65521
  br i1 %cmp6, label %if.then8, label %if.end10

if.then8:                                         ; preds = %if.end
  %14 = load i64, ptr @adler_b, align 8, !tbaa !30
  %sub9 = sub i64 %14, 65521
  store i64 %sub9, ptr @adler_b, align 8, !tbaa !30
  br label %if.end10

if.end10:                                         ; preds = %if.then8, %if.end
  br label %for.inc

for.inc:                                          ; preds = %if.end10
  %15 = load i32, ptr %i, align 4, !tbaa !14
  %inc = add nsw i32 %15, 1
  store i32 %inc, ptr %i, align 4, !tbaa !14
  br label %for.cond, !llvm.loop !48

for.end:                                          ; preds = %for.cond
  call void @llvm.lifetime.end.p0(i64 -1, ptr %i) #3
  ret void
}

; Function Attrs: nounwind optsize
define internal void @restart() #0 {
entry:
  %marker = alloca i32, align 4
  call void @llvm.lifetime.start.p0(i64 -1, ptr %marker) #3
  store i32 0, ptr @bitcnt, align 4, !tbaa !14
  br label %do.body

do.body:                                          ; preds = %land.end6, %entry
  br label %while.cond

while.cond:                                       ; preds = %while.body, %do.body
  %call = call i32 @next() #4
  %cmp = icmp ne i32 %call, 255
  br i1 %cmp, label %land.rhs, label %land.end

land.rhs:                                         ; preds = %while.cond
  %0 = load i32, ptr @bad, align 4, !tbaa !14
  %tobool = icmp ne i32 %0, 0
  %lnot = xor i1 %tobool, true
  br label %land.end

land.end:                                         ; preds = %land.rhs, %while.cond
  %1 = phi i1 [ false, %while.cond ], [ %lnot, %land.rhs ]
  br i1 %1, label %while.body, label %while.end

while.body:                                       ; preds = %land.end
  br label %while.cond, !llvm.loop !49

while.end:                                        ; preds = %land.end
  %call1 = call i32 @next() #4
  store i32 %call1, ptr %marker, align 4, !tbaa !14
  br label %do.cond

do.cond:                                          ; preds = %while.end
  %2 = load i32, ptr @bad, align 4, !tbaa !14
  %tobool2 = icmp ne i32 %2, 0
  br i1 %tobool2, label %land.end6, label %land.rhs3

land.rhs3:                                        ; preds = %do.cond
  %3 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp4 = icmp slt i32 %3, 208
  br i1 %cmp4, label %lor.end, label %lor.rhs

lor.rhs:                                          ; preds = %land.rhs3
  %4 = load i32, ptr %marker, align 4, !tbaa !14
  %cmp5 = icmp sgt i32 %4, 215
  br label %lor.end

lor.end:                                          ; preds = %lor.rhs, %land.rhs3
  %5 = phi i1 [ true, %land.rhs3 ], [ %cmp5, %lor.rhs ]
  br label %land.end6

land.end6:                                        ; preds = %lor.end, %do.cond
  %6 = phi i1 [ false, %do.cond ], [ %5, %lor.end ]
  br i1 %6, label %do.body, label %do.end, !llvm.loop !50

do.end:                                           ; preds = %land.end6
  call void @llvm.lifetime.end.p0(i64 -1, ptr %marker) #3
  ret void
}

; Function Attrs: nounwind optsize
define internal i32 @decode(i32 noundef %table) #0 {
entry:
  %retval = alloca i32, align 4
  %table.addr = alloca i32, align 4
  %code = alloca i32, align 4
  %length = alloca i32, align 4
  %cleanup.dest.slot = alloca i32, align 4
  store i32 %table, ptr %table.addr, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %code) #3
  %call = call i32 @getbit() #4
  store i32 %call, ptr %code, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %length) #3
  store i32 1, ptr %length, align 4, !tbaa !14
  br label %while.cond

while.cond:                                       ; preds = %if.end, %entry
  %0 = load i32, ptr %code, align 4, !tbaa !14
  %1 = load i32, ptr %table.addr, align 4, !tbaa !14
  %idxprom = sext i32 %1 to i64
  %arrayidx = getelementptr inbounds [4 x [18 x i32]], ptr @maxcode, i64 0, i64 %idxprom
  %2 = load i32, ptr %length, align 4, !tbaa !14
  %idxprom1 = sext i32 %2 to i64
  %arrayidx2 = getelementptr inbounds [18 x i32], ptr %arrayidx, i64 0, i64 %idxprom1
  %3 = load i32, ptr %arrayidx2, align 4, !tbaa !14
  %cmp = icmp sgt i32 %0, %3
  br i1 %cmp, label %while.body, label %while.end

while.body:                                       ; preds = %while.cond
  %4 = load i32, ptr %code, align 4, !tbaa !14
  %mul = mul nsw i32 %4, 2
  %call3 = call i32 @getbit() #4
  %add = add nsw i32 %mul, %call3
  store i32 %add, ptr %code, align 4, !tbaa !14
  %5 = load i32, ptr %length, align 4, !tbaa !14
  %inc = add nsw i32 %5, 1
  store i32 %inc, ptr %length, align 4, !tbaa !14
  %cmp4 = icmp sgt i32 %inc, 16
  br i1 %cmp4, label %if.then, label %if.end

if.then:                                          ; preds = %while.body
  store i32 1, ptr @bad, align 4, !tbaa !14
  store i32 0, ptr %retval, align 4
  store i32 1, ptr %cleanup.dest.slot, align 4
  br label %cleanup

if.end:                                           ; preds = %while.body
  br label %while.cond, !llvm.loop !51

while.end:                                        ; preds = %while.cond
  %6 = load i32, ptr %table.addr, align 4, !tbaa !14
  %idxprom5 = sext i32 %6 to i64
  %arrayidx6 = getelementptr inbounds [4 x [256 x i8]], ptr @huffval, i64 0, i64 %idxprom5
  %7 = load i32, ptr %table.addr, align 4, !tbaa !14
  %idxprom7 = sext i32 %7 to i64
  %arrayidx8 = getelementptr inbounds [4 x [17 x i32]], ptr @valptr, i64 0, i64 %idxprom7
  %8 = load i32, ptr %length, align 4, !tbaa !14
  %idxprom9 = sext i32 %8 to i64
  %arrayidx10 = getelementptr inbounds [17 x i32], ptr %arrayidx8, i64 0, i64 %idxprom9
  %9 = load i32, ptr %arrayidx10, align 4, !tbaa !14
  %10 = load i32, ptr %code, align 4, !tbaa !14
  %add11 = add nsw i32 %9, %10
  %11 = load i32, ptr %table.addr, align 4, !tbaa !14
  %idxprom12 = sext i32 %11 to i64
  %arrayidx13 = getelementptr inbounds [4 x [17 x i32]], ptr @mincode, i64 0, i64 %idxprom12
  %12 = load i32, ptr %length, align 4, !tbaa !14
  %idxprom14 = sext i32 %12 to i64
  %arrayidx15 = getelementptr inbounds [17 x i32], ptr %arrayidx13, i64 0, i64 %idxprom14
  %13 = load i32, ptr %arrayidx15, align 4, !tbaa !14
  %sub = sub nsw i32 %add11, %13
  %idxprom16 = sext i32 %sub to i64
  %arrayidx17 = getelementptr inbounds [256 x i8], ptr %arrayidx6, i64 0, i64 %idxprom16
  %14 = load i8, ptr %arrayidx17, align 1, !tbaa !22
  %conv = zext i8 %14 to i32
  store i32 %conv, ptr %retval, align 4
  store i32 1, ptr %cleanup.dest.slot, align 4
  br label %cleanup

cleanup:                                          ; preds = %while.end, %if.then
  call void @llvm.lifetime.end.p0(i64 -1, ptr %length) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %code) #3
  %15 = load i32, ptr %retval, align 4
  ret i32 %15
}

; Function Attrs: nounwind optsize
define internal i32 @extend(i32 noundef %value, i32 noundef %size) #0 {
entry:
  %value.addr = alloca i32, align 4
  %size.addr = alloca i32, align 4
  store i32 %value, ptr %value.addr, align 4, !tbaa !14
  store i32 %size, ptr %size.addr, align 4, !tbaa !14
  %0 = load i32, ptr %value.addr, align 4, !tbaa !14
  %1 = load i32, ptr %size.addr, align 4, !tbaa !14
  %sub = sub nsw i32 %1, 1
  %shl = shl i32 1, %sub
  %cmp = icmp sge i32 %0, %shl
  br i1 %cmp, label %cond.true, label %cond.false

cond.true:                                        ; preds = %entry
  %2 = load i32, ptr %value.addr, align 4, !tbaa !14
  br label %cond.end

cond.false:                                       ; preds = %entry
  %3 = load i32, ptr %value.addr, align 4, !tbaa !14
  %4 = load i32, ptr %size.addr, align 4, !tbaa !14
  %shl1 = shl i32 1, %4
  %sub2 = sub nsw i32 %3, %shl1
  %add = add nsw i32 %sub2, 1
  br label %cond.end

cond.end:                                         ; preds = %cond.false, %cond.true
  %cond = phi i32 [ %2, %cond.true ], [ %add, %cond.false ]
  ret i32 %cond
}

; Function Attrs: nounwind optsize
define internal i32 @receive(i32 noundef %count) #0 {
entry:
  %count.addr = alloca i32, align 4
  %value = alloca i32, align 4
  store i32 %count, ptr %count.addr, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %value) #3
  store i32 0, ptr %value, align 4, !tbaa !14
  br label %while.cond

while.cond:                                       ; preds = %while.body, %entry
  %0 = load i32, ptr %count.addr, align 4, !tbaa !14
  %dec = add nsw i32 %0, -1
  store i32 %dec, ptr %count.addr, align 4, !tbaa !14
  %tobool = icmp ne i32 %0, 0
  br i1 %tobool, label %while.body, label %while.end

while.body:                                       ; preds = %while.cond
  %1 = load i32, ptr %value, align 4, !tbaa !14
  %mul = mul nsw i32 %1, 2
  %call = call i32 @getbit() #4
  %add = add nsw i32 %mul, %call
  store i32 %add, ptr %value, align 4, !tbaa !14
  br label %while.cond, !llvm.loop !52

while.end:                                        ; preds = %while.cond
  %2 = load i32, ptr %value, align 4, !tbaa !14
  call void @llvm.lifetime.end.p0(i64 -1, ptr %value) #3
  ret i32 %2
}

; Function Attrs: nounwind optsize
define internal void @idct(i32 noundef %p, i32 noundef %x0, i32 noundef %y0) #0 {
entry:
  %p.addr = alloca i32, align 4
  %x0.addr = alloca i32, align 4
  %y0.addr = alloca i32, align 4
  %tmp = alloca [64 x i64], align 8
  %sum = alloca i64, align 8
  %v = alloca i32, align 4
  %x = alloca i32, align 4
  %u = alloca i32, align 4
  %y = alloca i32, align 4
  %value = alloca i32, align 4
  store i32 %p, ptr %p.addr, align 4, !tbaa !14
  store i32 %x0, ptr %x0.addr, align 4, !tbaa !14
  store i32 %y0, ptr %y0.addr, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %tmp) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %sum) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %v) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %x) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %u) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %y) #3
  call void @llvm.lifetime.start.p0(i64 -1, ptr %value) #3
  store i32 0, ptr %v, align 4, !tbaa !14
  br label %for.cond

for.cond:                                         ; preds = %for.inc20, %entry
  %0 = load i32, ptr %v, align 4, !tbaa !14
  %cmp = icmp slt i32 %0, 8
  br i1 %cmp, label %for.body, label %for.end22

for.body:                                         ; preds = %for.cond
  store i32 0, ptr %x, align 4, !tbaa !14
  br label %for.cond1

for.cond1:                                        ; preds = %for.inc17, %for.body
  %1 = load i32, ptr %x, align 4, !tbaa !14
  %cmp2 = icmp slt i32 %1, 8
  br i1 %cmp2, label %for.body3, label %for.end19

for.body3:                                        ; preds = %for.cond1
  store i64 0, ptr %sum, align 8, !tbaa !30
  store i32 0, ptr %u, align 4, !tbaa !14
  br label %for.cond4

for.cond4:                                        ; preds = %for.inc, %for.body3
  %2 = load i32, ptr %u, align 4, !tbaa !14
  %cmp5 = icmp slt i32 %2, 8
  br i1 %cmp5, label %for.body6, label %for.end

for.body6:                                        ; preds = %for.cond4
  %3 = load i32, ptr %x, align 4, !tbaa !14
  %idxprom = sext i32 %3 to i64
  %arrayidx = getelementptr inbounds [8 x [8 x i32]], ptr @cosine, i64 0, i64 %idxprom
  %4 = load i32, ptr %u, align 4, !tbaa !14
  %idxprom7 = sext i32 %4 to i64
  %arrayidx8 = getelementptr inbounds [8 x i32], ptr %arrayidx, i64 0, i64 %idxprom7
  %5 = load i32, ptr %arrayidx8, align 4, !tbaa !14
  %conv = sext i32 %5 to i64
  %6 = load i32, ptr %v, align 4, !tbaa !14
  %mul = mul nsw i32 %6, 8
  %7 = load i32, ptr %u, align 4, !tbaa !14
  %add = add nsw i32 %mul, %7
  %idxprom9 = sext i32 %add to i64
  %arrayidx10 = getelementptr inbounds [64 x i64], ptr @coef, i64 0, i64 %idxprom9
  %8 = load i64, ptr %arrayidx10, align 8, !tbaa !30
  %mul11 = mul nsw i64 %8, 1024
  %call = call i64 @tmul(i64 noundef %conv, i64 noundef %mul11) #4
  %9 = load i64, ptr %sum, align 8, !tbaa !30
  %add12 = add nsw i64 %9, %call
  store i64 %add12, ptr %sum, align 8, !tbaa !30
  br label %for.inc

for.inc:                                          ; preds = %for.body6
  %10 = load i32, ptr %u, align 4, !tbaa !14
  %inc = add nsw i32 %10, 1
  store i32 %inc, ptr %u, align 4, !tbaa !14
  br label %for.cond4, !llvm.loop !53

for.end:                                          ; preds = %for.cond4
  %11 = load i64, ptr %sum, align 8, !tbaa !30
  %12 = load i32, ptr %v, align 4, !tbaa !14
  %mul13 = mul nsw i32 %12, 8
  %13 = load i32, ptr %x, align 4, !tbaa !14
  %add14 = add nsw i32 %mul13, %13
  %idxprom15 = sext i32 %add14 to i64
  %arrayidx16 = getelementptr inbounds [64 x i64], ptr %tmp, i64 0, i64 %idxprom15
  store i64 %11, ptr %arrayidx16, align 8, !tbaa !30
  br label %for.inc17

for.inc17:                                        ; preds = %for.end
  %14 = load i32, ptr %x, align 4, !tbaa !14
  %inc18 = add nsw i32 %14, 1
  store i32 %inc18, ptr %x, align 4, !tbaa !14
  br label %for.cond1, !llvm.loop !54

for.end19:                                        ; preds = %for.cond1
  br label %for.inc20

for.inc20:                                        ; preds = %for.end19
  %15 = load i32, ptr %v, align 4, !tbaa !14
  %inc21 = add nsw i32 %15, 1
  store i32 %inc21, ptr %v, align 4, !tbaa !14
  br label %for.cond, !llvm.loop !55

for.end22:                                        ; preds = %for.cond
  store i32 0, ptr %y, align 4, !tbaa !14
  br label %for.cond23

for.cond23:                                       ; preds = %for.inc70, %for.end22
  %16 = load i32, ptr %y, align 4, !tbaa !14
  %cmp24 = icmp slt i32 %16, 8
  br i1 %cmp24, label %for.body26, label %for.end72

for.body26:                                       ; preds = %for.cond23
  store i32 0, ptr %x, align 4, !tbaa !14
  br label %for.cond27

for.cond27:                                       ; preds = %for.inc67, %for.body26
  %17 = load i32, ptr %x, align 4, !tbaa !14
  %cmp28 = icmp slt i32 %17, 8
  br i1 %cmp28, label %for.body30, label %for.end69

for.body30:                                       ; preds = %for.cond27
  store i64 131584, ptr %sum, align 8, !tbaa !30
  store i32 0, ptr %v, align 4, !tbaa !14
  br label %for.cond31

for.cond31:                                       ; preds = %for.inc46, %for.body30
  %18 = load i32, ptr %v, align 4, !tbaa !14
  %cmp32 = icmp slt i32 %18, 8
  br i1 %cmp32, label %for.body34, label %for.end48

for.body34:                                       ; preds = %for.cond31
  %19 = load i32, ptr %y, align 4, !tbaa !14
  %idxprom35 = sext i32 %19 to i64
  %arrayidx36 = getelementptr inbounds [8 x [8 x i32]], ptr @cosine, i64 0, i64 %idxprom35
  %20 = load i32, ptr %v, align 4, !tbaa !14
  %idxprom37 = sext i32 %20 to i64
  %arrayidx38 = getelementptr inbounds [8 x i32], ptr %arrayidx36, i64 0, i64 %idxprom37
  %21 = load i32, ptr %arrayidx38, align 4, !tbaa !14
  %conv39 = sext i32 %21 to i64
  %22 = load i32, ptr %v, align 4, !tbaa !14
  %mul40 = mul nsw i32 %22, 8
  %23 = load i32, ptr %x, align 4, !tbaa !14
  %add41 = add nsw i32 %mul40, %23
  %idxprom42 = sext i32 %add41 to i64
  %arrayidx43 = getelementptr inbounds [64 x i64], ptr %tmp, i64 0, i64 %idxprom42
  %24 = load i64, ptr %arrayidx43, align 8, !tbaa !30
  %call44 = call i64 @tmul(i64 noundef %conv39, i64 noundef %24) #4
  %25 = load i64, ptr %sum, align 8, !tbaa !30
  %add45 = add nsw i64 %25, %call44
  store i64 %add45, ptr %sum, align 8, !tbaa !30
  br label %for.inc46

for.inc46:                                        ; preds = %for.body34
  %26 = load i32, ptr %v, align 4, !tbaa !14
  %inc47 = add nsw i32 %26, 1
  store i32 %inc47, ptr %v, align 4, !tbaa !14
  br label %for.cond31, !llvm.loop !56

for.end48:                                        ; preds = %for.cond31
  %27 = load i64, ptr %sum, align 8, !tbaa !30
  %div = sdiv i64 %27, 1024
  %conv49 = trunc i64 %div to i32
  store i32 %conv49, ptr %value, align 4, !tbaa !14
  %28 = load i32, ptr %value, align 4, !tbaa !14
  %cmp50 = icmp slt i32 %28, 0
  br i1 %cmp50, label %cond.true, label %cond.false

cond.true:                                        ; preds = %for.end48
  br label %cond.end56

cond.false:                                       ; preds = %for.end48
  %29 = load i32, ptr %value, align 4, !tbaa !14
  %cmp52 = icmp sgt i32 %29, 255
  br i1 %cmp52, label %cond.true54, label %cond.false55

cond.true54:                                      ; preds = %cond.false
  br label %cond.end

cond.false55:                                     ; preds = %cond.false
  %30 = load i32, ptr %value, align 4, !tbaa !14
  br label %cond.end

cond.end:                                         ; preds = %cond.false55, %cond.true54
  %cond = phi i32 [ 255, %cond.true54 ], [ %30, %cond.false55 ]
  br label %cond.end56

cond.end56:                                       ; preds = %cond.end, %cond.true
  %cond57 = phi i32 [ 0, %cond.true ], [ %cond, %cond.end ]
  %conv58 = trunc i32 %cond57 to i8
  %31 = load i32, ptr %p.addr, align 4, !tbaa !14
  %idxprom59 = sext i32 %31 to i64
  %arrayidx60 = getelementptr inbounds [3 x [16 x [256 x i8]]], ptr @planes, i64 0, i64 %idxprom59
  %32 = load i32, ptr %y0.addr, align 4, !tbaa !14
  %33 = load i32, ptr %y, align 4, !tbaa !14
  %add61 = add nsw i32 %32, %33
  %idxprom62 = sext i32 %add61 to i64
  %arrayidx63 = getelementptr inbounds [16 x [256 x i8]], ptr %arrayidx60, i64 0, i64 %idxprom62
  %34 = load i32, ptr %x0.addr, align 4, !tbaa !14
  %35 = load i32, ptr %x, align 4, !tbaa !14
  %add64 = add nsw i32 %34, %35
  %idxprom65 = sext i32 %add64 to i64
  %arrayidx66 = getelementptr inbounds [256 x i8], ptr %arrayidx63, i64 0, i64 %idxprom65
  store i8 %conv58, ptr %arrayidx66, align 1, !tbaa !22
  br label %for.inc67

for.inc67:                                        ; preds = %cond.end56
  %36 = load i32, ptr %x, align 4, !tbaa !14
  %inc68 = add nsw i32 %36, 1
  store i32 %inc68, ptr %x, align 4, !tbaa !14
  br label %for.cond27, !llvm.loop !57

for.end69:                                        ; preds = %for.cond27
  br label %for.inc70

for.inc70:                                        ; preds = %for.end69
  %37 = load i32, ptr %y, align 4, !tbaa !14
  %inc71 = add nsw i32 %37, 1
  store i32 %inc71, ptr %y, align 4, !tbaa !14
  br label %for.cond23, !llvm.loop !58

for.end72:                                        ; preds = %for.cond23
  call void @llvm.lifetime.end.p0(i64 -1, ptr %value) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %y) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %u) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %x) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %v) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %sum) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %tmp) #3
  ret void
}

; Function Attrs: nounwind optsize
define internal void @convert(i32 noundef %y, i32 noundef %width, i32 noundef %hshift, i32 noundef %vshift) #0 {
entry:
  %y.addr = alloca i32, align 4
  %width.addr = alloca i32, align 4
  %hshift.addr = alloca i32, align 4
  %vshift.addr = alloca i32, align 4
  %x = alloca i32, align 4
  %luma = alloca i64, align 8
  %blue = alloca i64, align 8
  %red = alloca i64, align 8
  store i32 %y, ptr %y.addr, align 4, !tbaa !14
  store i32 %width, ptr %width.addr, align 4, !tbaa !14
  store i32 %hshift, ptr %hshift.addr, align 4, !tbaa !14
  store i32 %vshift, ptr %vshift.addr, align 4, !tbaa !14
  call void @llvm.lifetime.start.p0(i64 -1, ptr %x) #3
  store i32 0, ptr %x, align 4, !tbaa !14
  br label %for.cond

for.cond:                                         ; preds = %for.inc, %entry
  %0 = load i32, ptr %x, align 4, !tbaa !14
  %1 = load i32, ptr %width.addr, align 4, !tbaa !14
  %cmp = icmp slt i32 %0, %1
  br i1 %cmp, label %for.body, label %for.end

for.body:                                         ; preds = %for.cond
  call void @llvm.lifetime.start.p0(i64 -1, ptr %luma) #3
  %2 = load i32, ptr %y.addr, align 4, !tbaa !14
  %idxprom = sext i32 %2 to i64
  %arrayidx = getelementptr inbounds [16 x [256 x i8]], ptr @planes, i64 0, i64 %idxprom
  %3 = load i32, ptr %x, align 4, !tbaa !14
  %idxprom1 = sext i32 %3 to i64
  %arrayidx2 = getelementptr inbounds [256 x i8], ptr %arrayidx, i64 0, i64 %idxprom1
  %4 = load i8, ptr %arrayidx2, align 1, !tbaa !22
  %conv = zext i8 %4 to i64
  %mul = mul nsw i64 %conv, 1024
  store i64 %mul, ptr %luma, align 8, !tbaa !30
  call void @llvm.lifetime.start.p0(i64 -1, ptr %blue) #3
  %5 = load i32, ptr %y.addr, align 4, !tbaa !14
  %6 = load i32, ptr %vshift.addr, align 4, !tbaa !14
  %shr = ashr i32 %5, %6
  %idxprom3 = sext i32 %shr to i64
  %arrayidx4 = getelementptr inbounds [16 x [256 x i8]], ptr getelementptr inbounds nuw (i8, ptr @planes, i64 4096), i64 0, i64 %idxprom3
  %7 = load i32, ptr %x, align 4, !tbaa !14
  %8 = load i32, ptr %hshift.addr, align 4, !tbaa !14
  %shr5 = ashr i32 %7, %8
  %idxprom6 = sext i32 %shr5 to i64
  %arrayidx7 = getelementptr inbounds [256 x i8], ptr %arrayidx4, i64 0, i64 %idxprom6
  %9 = load i8, ptr %arrayidx7, align 1, !tbaa !22
  %conv8 = zext i8 %9 to i64
  %sub = sub nsw i64 %conv8, 128
  %mul9 = mul nsw i64 %sub, 1024
  store i64 %mul9, ptr %blue, align 8, !tbaa !30
  call void @llvm.lifetime.start.p0(i64 -1, ptr %red) #3
  %10 = load i32, ptr %y.addr, align 4, !tbaa !14
  %11 = load i32, ptr %vshift.addr, align 4, !tbaa !14
  %shr10 = ashr i32 %10, %11
  %idxprom11 = sext i32 %shr10 to i64
  %arrayidx12 = getelementptr inbounds [16 x [256 x i8]], ptr getelementptr inbounds nuw (i8, ptr @planes, i64 8192), i64 0, i64 %idxprom11
  %12 = load i32, ptr %x, align 4, !tbaa !14
  %13 = load i32, ptr %hshift.addr, align 4, !tbaa !14
  %shr13 = ashr i32 %12, %13
  %idxprom14 = sext i32 %shr13 to i64
  %arrayidx15 = getelementptr inbounds [256 x i8], ptr %arrayidx12, i64 0, i64 %idxprom14
  %14 = load i8, ptr %arrayidx15, align 1, !tbaa !22
  %conv16 = zext i8 %14 to i64
  %sub17 = sub nsw i64 %conv16, 128
  %mul18 = mul nsw i64 %sub17, 1024
  store i64 %mul18, ptr %red, align 8, !tbaa !30
  %15 = load i64, ptr %luma, align 8, !tbaa !30
  %16 = load i64, ptr %blue, align 8, !tbaa !30
  %call = call i64 @tmul(i64 noundef 1815, i64 noundef %16) #4
  %add = add nsw i64 %15, %call
  %add19 = add nsw i64 %add, 512
  %div = sdiv i64 %add19, 1024
  %call20 = call i32 @clamp(i64 noundef %div) #4
  %conv21 = trunc i32 %call20 to i8
  %17 = load i32, ptr %x, align 4, !tbaa !14
  %mul22 = mul nsw i32 3, %17
  %idxprom23 = sext i32 %mul22 to i64
  %arrayidx24 = getelementptr inbounds [771 x i8], ptr @line, i64 0, i64 %idxprom23
  store i8 %conv21, ptr %arrayidx24, align 1, !tbaa !22
  %18 = load i64, ptr %luma, align 8, !tbaa !30
  %19 = load i64, ptr %blue, align 8, !tbaa !30
  %call25 = call i64 @tmul(i64 noundef 352, i64 noundef %19) #4
  %sub26 = sub nsw i64 %18, %call25
  %20 = load i64, ptr %red, align 8, !tbaa !30
  %call27 = call i64 @tmul(i64 noundef 731, i64 noundef %20) #4
  %sub28 = sub nsw i64 %sub26, %call27
  %add29 = add nsw i64 %sub28, 512
  %div30 = sdiv i64 %add29, 1024
  %call31 = call i32 @clamp(i64 noundef %div30) #4
  %conv32 = trunc i32 %call31 to i8
  %21 = load i32, ptr %x, align 4, !tbaa !14
  %mul33 = mul nsw i32 3, %21
  %add34 = add nsw i32 %mul33, 1
  %idxprom35 = sext i32 %add34 to i64
  %arrayidx36 = getelementptr inbounds [771 x i8], ptr @line, i64 0, i64 %idxprom35
  store i8 %conv32, ptr %arrayidx36, align 1, !tbaa !22
  %22 = load i64, ptr %luma, align 8, !tbaa !30
  %23 = load i64, ptr %red, align 8, !tbaa !30
  %call37 = call i64 @tmul(i64 noundef 1436, i64 noundef %23) #4
  %add38 = add nsw i64 %22, %call37
  %add39 = add nsw i64 %add38, 512
  %div40 = sdiv i64 %add39, 1024
  %call41 = call i32 @clamp(i64 noundef %div40) #4
  %conv42 = trunc i32 %call41 to i8
  %24 = load i32, ptr %x, align 4, !tbaa !14
  %mul43 = mul nsw i32 3, %24
  %add44 = add nsw i32 %mul43, 2
  %idxprom45 = sext i32 %add44 to i64
  %arrayidx46 = getelementptr inbounds [771 x i8], ptr @line, i64 0, i64 %idxprom45
  store i8 %conv42, ptr %arrayidx46, align 1, !tbaa !22
  call void @llvm.lifetime.end.p0(i64 -1, ptr %red) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %blue) #3
  call void @llvm.lifetime.end.p0(i64 -1, ptr %luma) #3
  br label %for.inc

for.inc:                                          ; preds = %for.body
  %25 = load i32, ptr %x, align 4, !tbaa !14
  %inc = add nsw i32 %25, 1
  store i32 %inc, ptr %x, align 4, !tbaa !14
  br label %for.cond, !llvm.loop !59

for.end:                                          ; preds = %for.cond
  call void @llvm.lifetime.end.p0(i64 -1, ptr %x) #3
  ret void
}

; Function Attrs: optsize
declare i64 @llrm_os_close(i32 noundef) #2

; Function Attrs: nounwind optsize
define dso_local i32 @main() #0 {
entry:
  %call = call i64 @bench_jpeg_fixed() #4
  call void @report(i64 noundef %call) #4
  ret i32 0
}

; Function Attrs: optsize
declare void @report(i64 noundef) #2

; Function Attrs: optsize
declare i32 @llrm_os_write_file(i32 noundef, ptr noundef, i64 noundef) #2

; Function Attrs: optsize
declare i32 @llrm_os_read(i32 noundef, ptr noundef, i64 noundef) #2

; Function Attrs: nounwind optsize
define internal i32 @getbit() #0 {
entry:
  %0 = load i32, ptr @bitcnt, align 4, !tbaa !14
  %cmp = icmp eq i32 %0, 0
  br i1 %cmp, label %if.then, label %if.end5

if.then:                                          ; preds = %entry
  %call = call i32 @next() #4
  store i32 %call, ptr @bitbuf, align 4, !tbaa !14
  %1 = load i32, ptr @bitbuf, align 4, !tbaa !14
  %cmp1 = icmp eq i32 %1, 255
  br i1 %cmp1, label %land.lhs.true, label %if.end

land.lhs.true:                                    ; preds = %if.then
  %call2 = call i32 @next() #4
  %cmp3 = icmp ne i32 %call2, 0
  br i1 %cmp3, label %if.then4, label %if.end

if.then4:                                         ; preds = %land.lhs.true
  store i32 1, ptr @bad, align 4, !tbaa !14
  br label %if.end

if.end:                                           ; preds = %if.then4, %land.lhs.true, %if.then
  store i32 8, ptr @bitcnt, align 4, !tbaa !14
  br label %if.end5

if.end5:                                          ; preds = %if.end, %entry
  %2 = load i32, ptr @bitcnt, align 4, !tbaa !14
  %dec = add nsw i32 %2, -1
  store i32 %dec, ptr @bitcnt, align 4, !tbaa !14
  %3 = load i32, ptr @bitbuf, align 4, !tbaa !14
  %4 = load i32, ptr @bitcnt, align 4, !tbaa !14
  %shr = ashr i32 %3, %4
  %and = and i32 %shr, 1
  ret i32 %and
}

; Function Attrs: nounwind optsize
define internal i64 @tmul(i64 noundef %a, i64 noundef %b) #0 {
entry:
  %a.addr = alloca i64, align 8
  %b.addr = alloca i64, align 8
  store i64 %a, ptr %a.addr, align 8, !tbaa !30
  store i64 %b, ptr %b.addr, align 8, !tbaa !30
  %0 = load i64, ptr %a.addr, align 8, !tbaa !30
  %1 = load i64, ptr %b.addr, align 8, !tbaa !30
  %mul = mul nsw i64 %0, %1
  %div = sdiv i64 %mul, 1024
  ret i64 %div
}

; Function Attrs: nounwind optsize
define internal i32 @clamp(i64 noundef %value) #0 {
entry:
  %value.addr = alloca i64, align 8
  store i64 %value, ptr %value.addr, align 8, !tbaa !30
  %0 = load i64, ptr %value.addr, align 8, !tbaa !30
  %cmp = icmp slt i64 %0, 0
  br i1 %cmp, label %cond.true, label %cond.false

cond.true:                                        ; preds = %entry
  br label %cond.end4

cond.false:                                       ; preds = %entry
  %1 = load i64, ptr %value.addr, align 8, !tbaa !30
  %cmp1 = icmp sgt i64 %1, 255
  br i1 %cmp1, label %cond.true2, label %cond.false3

cond.true2:                                       ; preds = %cond.false
  br label %cond.end

cond.false3:                                      ; preds = %cond.false
  %2 = load i64, ptr %value.addr, align 8, !tbaa !30
  %conv = trunc i64 %2 to i32
  br label %cond.end

cond.end:                                         ; preds = %cond.false3, %cond.true2
  %cond = phi i32 [ 255, %cond.true2 ], [ %conv, %cond.false3 ]
  br label %cond.end4

cond.end4:                                        ; preds = %cond.end, %cond.true
  %cond5 = phi i32 [ 0, %cond.true ], [ %cond, %cond.end ]
  ret i32 %cond5
}

; uselistorder directives
uselistorder ptr @llvm.lifetime.start.p0, { 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 61, 60, 59, 58, 57, 56, 55, 54, 53, 52, 51, 50, 49, 48, 47, 46, 45, 44, 43, 42, 41, 40, 39, 38, 37, 36, 35, 34, 33, 32, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19 }
uselistorder ptr @message, { 8, 7, 6, 5, 4, 3, 2, 1, 0 }
uselistorder ptr @next, { 0, 1, 2, 3, 4, 5, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6 }
uselistorder ptr @next16, { 3, 2, 1, 0 }
uselistorder ptr @llvm.lifetime.end.p0, { 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 61, 60, 59, 58, 57, 56, 55, 54, 53, 52, 51, 50, 49, 48, 47, 46, 45, 44, 43, 42, 41, 40, 39, 38, 37, 36, 35, 34, 33, 32, 31, 30, 29, 28, 27, 26, 25, 24, 23, 22, 21, 20, 19, 18, 17 }
uselistorder ptr @put32, { 7, 6, 5, 4, 3, 2, 1, 0 }
uselistorder ptr @emit, { 1, 0 }
uselistorder ptr @decode, { 1, 0 }
uselistorder ptr @extend, { 1, 0 }
uselistorder ptr @receive, { 1, 0 }
uselistorder ptr @llrm_os_close, { 1, 0 }
uselistorder ptr @llrm_os_write_file, { 1, 0 }
uselistorder ptr @getbit, { 2, 1, 0 }
uselistorder ptr @tmul, { 5, 4, 3, 2, 1, 0 }
uselistorder ptr @clamp, { 2, 1, 0 }

attributes #0 = { nounwind optsize "no-builtins" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #1 = { nocallback nofree nosync nounwind willreturn memory(argmem: readwrite) }
attributes #2 = { optsize "no-builtins" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" }
attributes #3 = { nounwind }
attributes #4 = { nobuiltin optsize "no-builtins" }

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
!14 = !{!11, !11, i64 0}
!15 = distinct !{!15, !16}
!16 = !{!"llvm.loop.mustprogress"}
!17 = distinct !{!17, !16}
!18 = distinct !{!18, !16}
!19 = distinct !{!19, !16}
!20 = distinct !{!20, !16}
!21 = distinct !{!21, !16}
!22 = !{!12, !12, i64 0}
!23 = distinct !{!23, !16}
!24 = distinct !{!24, !16}
!25 = distinct !{!25, !16}
!26 = distinct !{!26, !16}
!27 = distinct !{!27, !16}
!28 = distinct !{!28, !16}
!29 = distinct !{!29, !16}
!30 = !{!31, !31, i64 0}
!31 = !{!"long", !12, i64 0}
!32 = distinct !{!32, !16}
!33 = distinct !{!33, !16}
!34 = distinct !{!34, !16}
!35 = distinct !{!35, !16}
!36 = distinct !{!36, !16}
!37 = distinct !{!37, !16}
!38 = distinct !{!38, !16}
!39 = distinct !{!39, !16}
!40 = distinct !{!40, !16}
!41 = distinct !{!41, !16}
!42 = distinct !{!42, !16}
!43 = !{!44, !44, i64 0}
!44 = !{!"p1 omnipotent char", !45, i64 0}
!45 = !{!"any pointer", !12, i64 0}
!46 = distinct !{!46, !16}
!47 = distinct !{!47, !16}
!48 = distinct !{!48, !16}
!49 = distinct !{!49, !16}
!50 = distinct !{!50, !16}
!51 = distinct !{!51, !16}
!52 = distinct !{!52, !16}
!53 = distinct !{!53, !16}
!54 = distinct !{!54, !16}
!55 = distinct !{!55, !16}
!56 = distinct !{!56, !16}
!57 = distinct !{!57, !16}
!58 = distinct !{!58, !16}
!59 = distinct !{!59, !16}
