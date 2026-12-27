target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$var_heap.heads = internal unnamed_addr global [26 x i8] zeroinitializer, align 2
@$var_heap.occupied = internal unnamed_addr global [2 x i8] zeroinitializer, align 2
@$var_heap.end = internal unnamed_addr global [2 x i8] zeroinitializer, align 2
@$var_format.width = internal unnamed_addr global [1 x i8] zeroinitializer
@$var_format.radix = internal unnamed_addr global [1 x i8] c"\0A"
@$var_format.fill = internal global [1 x i8] c" "
@$var_format.left = internal unnamed_addr global [1 x i8] zeroinitializer
@$var_format.sink = internal unnamed_addr global [2 x i8] zeroinitializer, align 2
@$var_format.scratch = internal global [48 x i8] zeroinitializer
@$str10 = internal constant [14 x i8] c"\08\00\07\00\07\00panic: \00"
@$str11 = internal constant [9 x i8] c"\08\00\02\00\02\00\0D\0A\00"
@$str12 = internal constant [35 x i8] c"\08\00\1C\00\1C\00division by zero or overflow\00"
@$str13 = internal constant [21 x i8] c"\08\00\0E\00\0E\00stack overflow\00"
@$str14 = internal constant [37 x i8] c"\08\00\1E\00\1E\00float outside the integer type\00"
@$str15 = internal constant [31 x i8] c"\08\00\18\00\18\00shift count out of range\00"
@$str16 = internal constant [26 x i8] c"\08\00\13\00\13\00index out of bounds\00"
@$str17 = internal constant [20 x i8] c"\08\00\0D\00\0D\00key not found\00"
@$str18 = internal constant [20 x i8] c"\08\00\0D\00\0D\00out of memory\00"
@$str19 = internal constant [28 x i8] c"\08\00\15\00\15\00pop from an empty vec\00"
@$str20 = internal constant [11 x i8] c"\08\00\04\00\04\00true\00"
@$str21 = internal constant [12 x i8] c"\08\00\05\00\05\00false\00"
@$str22 = internal constant [10 x i8] c"\08\00\03\00\03\00inf\00"
@$str23 = internal constant [10 x i8] c"\08\00\03\00\03\00nan\00"
@$str24 = internal constant [10 x i8] c"\08\00\03\00\03\000.0\00"
@$str25 = internal constant [9 x i8] c"\08\00\02\00\02\000.\00"

define internal cc 1005 void @errors.panic(i16 range(i16 13, 31) %0, ptr %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = addrspacecast ptr %1 to ptr addrspace(1)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !49)
  %3 = tail call addrspace(1) i32 @LL$WRITE_FILE(i16 1, ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str10, i16 6) to ptr addrspace(1)), i16 7)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !46)
  %4 = tail call addrspace(1) i32 @LL$WRITE_FILE(i16 1, ptr addrspace(1) %2, i16 %0)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !43)
  %5 = tail call addrspace(1) i32 @LL$WRITE_FILE(i16 1, ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6) to ptr addrspace(1)), i16 2)
  tail call addrspace(1) void @LL$EXIT(i8 zeroext -1)
  ret void
}

define cc 1005 void @N$EDIV() addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @errors.panic(i16 28, ptr getelementptr inbounds nuw (i8, ptr @$str12, i16 6))
  ret void
}

define cc 1005 void @N$ESTK() addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @errors.panic(i16 14, ptr getelementptr inbounds nuw (i8, ptr @$str13, i16 6))
  ret void
}

define cc 1005 void @N$ECNV() addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @errors.panic(i16 30, ptr getelementptr inbounds nuw (i8, ptr @$str14, i16 6))
  ret void
}

define cc 1005 void @N$ESHF() addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @errors.panic(i16 24, ptr getelementptr inbounds nuw (i8, ptr @$str15, i16 6))
  ret void
}

define cc 1005 void @N$EBND() addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @errors.panic(i16 19, ptr getelementptr inbounds nuw (i8, ptr @$str16, i16 6))
  ret void
}

define cc 1005 void @N$EKEY() addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @errors.panic(i16 13, ptr getelementptr inbounds nuw (i8, ptr @$str17, i16 6))
  ret void
}

define internal cc 1005 void @heap.unlink(ptr nocapture nofree readonly "llrm.reads"="0:6" "llrm.writes"="" %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(readwrite, inaccessiblemem: none) nounwind nofree nosync norecurse {
b1:
  %1 = getelementptr i8, ptr %0, i16 2
  %2 = load ptr, ptr %1
  %3 = getelementptr i8, ptr %0, i16 4
  %4 = load ptr, ptr %3
  %5 = icmp eq ptr %4, null
  br i1 %5, label %b2, label %b4

b2:
  %6 = load i16, ptr %0
  %7 = lshr i16 %6, 4
  %8 = icmp eq i16 %7, 0
  br i1 %8, label %16, label %9

9:
  br label %10

10:
  %11 = phi i16 [ %13, %10 ], [ 0, %9 ]
  %12 = phi i16 [ %14, %10 ], [ %7, %9 ]
  %13 = add nuw nsw i16 %11, 1
  %14 = lshr i16 %12, 1
  %15 = icmp eq i16 %14, 0
  br i1 %15, label %16, label %10

16:
  %17 = phi i16 [ 0, %b2 ], [ %13, %10 ]
  %18 = getelementptr inbounds [2 x i8], ptr @$var_heap.heads, i16 %17
  store ptr %2, ptr %18, !tbaa !2
  %19 = icmp eq ptr %2, null
  br i1 %19, label %b4.thread, label %b8

b4:
  %20 = getelementptr i8, ptr %4, i16 2
  store ptr %2, ptr %20
  %21 = icmp eq ptr %2, null
  br i1 %21, label %b10, label %b8

b4.thread:
  %22 = load i16, ptr @$var_heap.occupied, !tbaa !2
  %23 = shl nuw i16 1, %17
  %24 = xor i16 %23, -1
  %25 = and i16 %22, %24
  store i16 %25, ptr @$var_heap.occupied, !tbaa !2
  br label %b10

b8:
  %26 = getelementptr i8, ptr %2, i16 4
  store ptr %4, ptr %26
  br label %b10

b10:
  ret void
}

define internal cc 1005 ptr @heap.fit(i16 range(i16 8, -3) %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = lshr i16 %0, 4
  %2 = icmp eq i16 %1, 0
  br i1 %2, label %10, label %3

3:
  br label %4

4:
  %5 = phi i16 [ %7, %4 ], [ 0, %3 ]
  %6 = phi i16 [ %8, %4 ], [ %1, %3 ]
  %7 = add nuw nsw i16 %5, 1
  %8 = lshr i16 %6, 1
  %9 = icmp eq i16 %8, 0
  br i1 %9, label %10, label %4

10:
  %11 = phi i16 [ 0, %b1 ], [ %7, %4 ]
  %12 = getelementptr inbounds [2 x i8], ptr @$var_heap.heads, i16 %11
  %13 = load ptr, ptr %12
  %14 = icmp eq ptr %13, null
  br i1 %14, label %b4, label %15

15:
  br label %b3

b3:
  %16 = phi ptr [ %22, %b7 ], [ %13, %15 ]
  %17 = load i16, ptr %16
  %18 = and i16 %17, -4
  %19 = icmp ult i16 %18, %0
  br i1 %19, label %b7, label %common.ret

b4:
  %20 = icmp ult i16 %11, 16
  br i1 %20, label %b9, label %b8, !prof !40

common.ret:
  %common.op = phi ptr [ %37, %b17 ], [ null, %b9 ], [ %16, %b3 ]
  ret ptr %common.op

b7:
  %21 = getelementptr i8, ptr %16, i16 2
  %22 = load ptr, ptr %21
  %23 = icmp eq ptr %22, null
  br i1 %23, label %b4, label %b3

b8:
  tail call cc 1005 addrspace(1) void @N$ESHF()
  unreachable

b9:
  %24 = load i16, ptr @$var_heap.occupied, !tbaa !2
  %25 = shl i16 -2, %11
  %26 = and i16 %24, %25
  %27 = icmp eq i16 %26, 0
  br i1 %27, label %common.ret, label %28

28:
  br label %b14

b14:
  %29 = phi i16 [ %32, %b14 ], [ 0, %28 ]
  %30 = phi i16 [ %31, %b14 ], [ %26, %28 ]
  %31 = lshr exact i16 %30, 1
  %32 = add i16 %29, 1
  %33 = and i16 %30, 2
  %34 = icmp eq i16 %33, 0
  br i1 %34, label %b14, label %b15

b15:
  %35 = icmp ult i16 %32, 13
  br i1 %35, label %b17, label %b16, !prof !40

b16:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b17:
  %36 = getelementptr inbounds nuw [2 x i8], ptr @$var_heap.heads, i16 %32
  %37 = load ptr, ptr %36, !tbaa !2
  br label %common.ret
}

define internal cc 1005 void @heap.trim(ptr %0, i16 range(i16 8, -3) %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(readwrite, inaccessiblemem: none) nounwind nofree nosync norecurse {
b1:
  %2 = load i16, ptr %0
  %3 = and i16 %2, -4
  %4 = sub i16 %3, %1
  %5 = icmp ult i16 %4, 8
  br i1 %5, label %common.ret, label %b4

common.ret:
  ret void

b4:
  %6 = getelementptr i8, ptr %0, i16 %1
  %7 = or i16 %4, 3
  store i16 %7, ptr %6
  %8 = load i16, ptr %0
  %9 = and i16 %8, 3
  %10 = or i16 %9, %1
  store i16 %10, ptr %0
  %11 = getelementptr i8, ptr %6, i16 2
  tail call cc 1005 addrspace(1) void @heap.release(ptr %11)
  ret void
}

define internal cc 1005 ptr @heap.allocate(i16 %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = icmp ugt i16 %0, -16
  br i1 %1, label %2, label %3

2:
  tail call cc 1005 addrspace(1) void @errors.panic(i16 13, ptr getelementptr inbounds nuw (i8, ptr @$str18, i16 6))
  br label %3

3:
  %4 = add i16 %0, 5
  %5 = and i16 %4, -4
  %6 = tail call i16 @llvm.umax.i16(i16 %5, i16 8)
  %7 = tail call cc 1005 addrspace(1) ptr @heap.fit(i16 %6)
  %8 = icmp eq ptr %7, null
  br i1 %8, label %b2, label %b4

b2:
  %9 = add i16 %6, 4
  %10 = tail call i16 @llvm.umax.i16(i16 %9, i16 1024)
  %11 = load ptr, ptr @$var_heap.end, !tbaa !2
  %12 = icmp eq ptr %11, null
  %13 = select i1 %12, i16 2, i16 0
  %14 = or disjoint i16 %13, %10
  %15 = tail call addrspace(1) ptr @LL$MORE(i16 %14)
  %16 = icmp eq ptr %15, null
  br i1 %16, label %17, label %21

17:
  %18 = or disjoint i16 %13, %9
  %19 = tail call addrspace(1) ptr @LL$MORE(i16 %18)
  %20 = icmp eq ptr %19, null
  br i1 %20, label %42, label %21

21:
  %22 = phi ptr [ %19, %17 ], [ %15, %b2 ]
  %23 = phi i16 [ %9, %17 ], [ %10, %b2 ]
  %24 = icmp eq ptr %11, null
  %25 = load ptr, ptr @$var_heap.end
  %26 = getelementptr i8, ptr %25, i16 2
  %27 = icmp ne ptr %22, %26
  %28 = xor i1 %24, true
  %29 = select i1 %28, i1 %27, i1 false
  %30 = select i1 %24, i1 true, i1 %27
  %31 = select i1 %30, ptr %22, ptr %25
  br i1 %30, label %32, label %33

32:
  store i16 2, ptr %22
  br label %33

33:
  %34 = add i16 %23, -4
  %35 = select i1 %29, i16 %34, i16 %23
  %36 = getelementptr i8, ptr %31, i16 %35
  store ptr %36, ptr @$var_heap.end, !tbaa !2
  store i16 3, ptr %36
  %37 = or i16 %35, 1
  %38 = load i16, ptr %31
  %39 = and i16 %38, 2
  %40 = or i16 %37, %39
  store i16 %40, ptr %31
  %41 = getelementptr i8, ptr %31, i16 2
  tail call cc 1005 addrspace(1) void @heap.release(ptr %41)
  br label %42

42:
  %43 = tail call cc 1005 addrspace(1) ptr @heap.fit(i16 %6)
  %44 = icmp eq ptr %43, null
  br i1 %44, label %b5, label %b4

b4:
  %45 = phi ptr [ null, %b5 ], [ %43, %42 ], [ %7, %3 ]
  tail call cc 1005 addrspace(1) void @heap.unlink(ptr %45)
  %46 = load i16, ptr %45
  %47 = and i16 %46, -4
  %48 = or disjoint i16 %47, 1
  %49 = and i16 %46, 2
  %50 = or disjoint i16 %48, %49
  store i16 %50, ptr %45
  %51 = getelementptr i8, ptr %45, i16 %47
  %52 = load i16, ptr %51
  %53 = or i16 %52, 2
  store i16 %53, ptr %51
  tail call cc 1005 addrspace(1) void @heap.trim(ptr %45, i16 %6)
  %54 = getelementptr i8, ptr %45, i16 2
  ret ptr %54

b5:
  tail call cc 1005 addrspace(1) void @errors.panic(i16 13, ptr getelementptr inbounds nuw (i8, ptr @$str18, i16 6))
  br label %b4
}

define internal cc 1005 void @heap.release(ptr %0) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(readwrite, inaccessiblemem: none) nounwind nofree nosync norecurse {
b1:
  %1 = icmp eq ptr %0, null
  br i1 %1, label %common.ret, label %b4

common.ret:
  ret void

b4:
  %2 = getelementptr i8, ptr %0, i16 -2
  %3 = load i16, ptr %2
  %4 = and i16 %3, -4
  %5 = getelementptr i8, ptr %2, i16 %4
  %6 = load i16, ptr %5
  %7 = and i16 %6, 1
  %8 = icmp eq i16 %7, 0
  br i1 %8, label %b5, label %b7

b5:
  tail call cc 1005 addrspace(1) void @heap.unlink(ptr %5)
  %9 = getelementptr i8, ptr %2, i16 %4
  %10 = load i16, ptr %9
  %11 = and i16 %10, -4
  %12 = add i16 %11, %4
  %13 = load i16, ptr %2
  br label %b7

b7:
  %14 = phi i16 [ %13, %b5 ], [ %3, %b4 ]
  %15 = phi i16 [ %12, %b5 ], [ %4, %b4 ]
  %16 = and i16 %14, 2
  %17 = icmp eq i16 %16, 0
  br i1 %17, label %b8, label %b10

b8:
  %18 = getelementptr i8, ptr %0, i16 -4
  %19 = load i16, ptr %18
  %20 = sub i16 0, %19
  %21 = getelementptr i8, ptr %2, i16 %20
  tail call cc 1005 addrspace(1) void @heap.unlink(ptr %21)
  %22 = add i16 %19, %15
  %23 = getelementptr i8, ptr %0, i16 %20
  %24 = getelementptr i8, ptr %23, i16 -2
  %25 = load i16, ptr %24
  %26 = and i16 %25, 2
  br label %b10

b10:
  %27 = phi i16 [ %16, %b7 ], [ %26, %b8 ]
  %28 = phi i16 [ %22, %b8 ], [ %15, %b7 ]
  %29 = phi ptr [ %21, %b8 ], [ %2, %b7 ]
  %30 = or i16 %27, %28
  store i16 %30, ptr %29
  %31 = getelementptr i8, ptr %29, i16 %28
  %32 = getelementptr i8, ptr %31, i16 -2
  store i16 %28, ptr %32
  %33 = load i16, ptr %31
  %34 = and i16 %33, -3
  store i16 %34, ptr %31
  %35 = lshr i16 %28, 4
  %36 = icmp eq i16 %35, 0
  br i1 %36, label %44, label %37

37:
  br label %38

38:
  %39 = phi i16 [ %41, %38 ], [ 0, %37 ]
  %40 = phi i16 [ %42, %38 ], [ %35, %37 ]
  %41 = add nuw nsw i16 %39, 1
  %42 = lshr i16 %40, 1
  %43 = icmp eq i16 %42, 0
  br i1 %43, label %44, label %38

44:
  %45 = phi i16 [ 0, %b10 ], [ %41, %38 ]
  %46 = getelementptr inbounds [2 x i8], ptr @$var_heap.heads, i16 %45
  %47 = load ptr, ptr %46, !tbaa !2
  %48 = getelementptr i8, ptr %29, i16 2
  store ptr %47, ptr %48
  %49 = getelementptr i8, ptr %29, i16 4
  store ptr null, ptr %49
  %50 = icmp eq ptr %47, null
  br i1 %50, label %53, label %51

51:
  %52 = getelementptr i8, ptr %47, i16 4
  store ptr %29, ptr %52
  br label %53

53:
  %54 = mul i16 %45, 2
  %55 = getelementptr inbounds i8, ptr @$var_heap.heads, i16 %54
  store ptr %29, ptr %55, !tbaa !2
  %56 = load i16, ptr @$var_heap.occupied, !tbaa !2
  %57 = shl nuw i16 1, %45
  %58 = or i16 %56, %57
  store i16 %58, ptr @$var_heap.occupied, !tbaa !2
  br label %common.ret
}

define internal cc 1005 ptr @buffers.allocate(i16 %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = icmp eq i16 %1, 0
  br i1 %2, label %b4, label %3

3:
  %4 = udiv i16 -23, %1
  %5 = icmp ugt i16 %0, %4
  br i1 %5, label %b2, label %b4

b2:
  tail call cc 1005 addrspace(1) void @errors.panic(i16 13, ptr getelementptr inbounds nuw (i8, ptr @$str18, i16 6))
  br label %b4

b4:
  %6 = mul i16 %1, %0
  %7 = add i16 %6, 7
  %8 = tail call cc 1005 addrspace(1) ptr @heap.allocate(i16 %7)
  %9 = getelementptr i8, ptr %8, i16 6
  store i8 1, ptr %8
  %10 = getelementptr i8, ptr %8, i16 1
  store i8 0, ptr %10
  %11 = getelementptr i8, ptr %8, i16 2
  store i16 0, ptr %11
  %12 = getelementptr i8, ptr %8, i16 4
  store i16 %0, ptr %12
  store i8 0, ptr %9, align 2
  ret ptr %9
}

define cc 1005 ptr @N$BRES(ptr %0, i16 %1, i16 %2) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %3 = getelementptr i8, ptr %0, i16 -4
  %4 = load i16, ptr %3
  %5 = getelementptr i8, ptr %0, i16 -2
  %6 = load i16, ptr %5
  %7 = tail call i16 @llvm.umax.i16(i16 %1, i16 %4)
  %8 = getelementptr i8, ptr %0, i16 -6
  %9 = load i8, ptr %8, align 2
  %10 = and i8 %9, 9
  %11 = icmp ne i8 %10, 1
  %12 = icmp ult i16 %6, %7
  %or.cond = select i1 %11, i1 true, i1 %12
  br i1 %or.cond, label %b7, label %common.ret

common.ret:
  %common.op = phi ptr [ %0, %b17 ], [ %0, %b1 ], [ %30, %45 ], [ %30, %46 ]
  ret ptr %common.op

b7:
  %13 = icmp sgt i16 %6, -1
  %14 = zext i1 %13 to i16
  %15 = shl nuw i16 %6, %14
  %16 = icmp ult i16 %7, %15
  br i1 %16, label %b12, label %24

b12:
  %17 = icmp eq i16 %2, 0
  br i1 %17, label %26, label %b13

b13:
  %18 = udiv i16 -23, %2
  %19 = icmp ugt i16 %15, %18
  %cond.fr = freeze i1 %19
  br i1 %cond.fr, label %22, label %20

20:
  %21 = icmp ne i8 %10, 1
  br i1 %21, label %b19, label %87

22:
  %23 = icmp ne i8 %10, 1
  br i1 %23, label %b19, label %85

24:
  %25 = icmp ne i8 %10, 1
  br i1 %25, label %b19, label %b21

26:
  %27 = icmp ne i8 %10, 1
  br i1 %27, label %b19, label %b20

b17:
  tail call cc 1005 addrspace(1) void @heap.trim(ptr %53, i16 %60)
  %28 = getelementptr i8, ptr %0, i16 -2
  store i16 %51, ptr %28
  br label %common.ret

b19:
  %29 = phi i16 [ %15, %26 ], [ %89, %87 ], [ %7, %24 ], [ %51, %80 ], [ %51, %64 ], [ %15, %20 ], [ %7, %22 ]
  %30 = tail call cc 1005 addrspace(1) ptr @buffers.allocate(i16 %29, i16 %2)
  %31 = mul i16 %4, %2
  %32 = icmp eq i16 %31, -1
  br i1 %32, label %46, label %33

33:
  %34 = sub i16 -1, %31
  %35 = getelementptr i8, ptr %0, i16 1
  %36 = getelementptr i8, ptr %35, i16 %31
  %37 = getelementptr i8, ptr %30, i16 1
  %38 = getelementptr i8, ptr %37, i16 %31
  br label %39

39:
  %40 = phi i16 [ %34, %33 ], [ %math, %39 ]
  %41 = getelementptr i8, ptr %38, i16 %40
  %42 = getelementptr i8, ptr %36, i16 %40
  %43 = load i8, ptr %42
  store i8 %43, ptr %41
  %44 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %40, i16 1)
  %math = extractvalue { i16, i1 } %44, 0
  %ov = extractvalue { i16, i1 } %44, 1
  br i1 %ov, label %46, label %39

45:
  tail call cc 1005 addrspace(1) void @heap.release(ptr %8)
  br label %common.ret

46:
  %47 = getelementptr i8, ptr %30, i16 -4
  store i16 %4, ptr %47
  %48 = load i8, ptr %8, align 2
  %49 = and i8 %48, 1
  %50 = icmp eq i8 %49, 0
  br i1 %50, label %common.ret, label %45

b20:
  %51 = phi i16 [ %89, %87 ], [ %7, %b21 ], [ %15, %26 ]
  %52 = mul i16 %51, %2
  %53 = getelementptr i8, ptr %0, i16 -8
  %54 = add i16 %52, 22
  %55 = icmp ult i16 %54, 15
  br i1 %55, label %56, label %57

56:
  tail call cc 1005 addrspace(1) void @errors.panic(i16 13, ptr getelementptr inbounds nuw (i8, ptr @$str18, i16 6))
  br label %57

57:
  %58 = add i16 %52, 12
  %59 = and i16 %58, -4
  %60 = tail call i16 @llvm.umax.i16(i16 %59, i16 8)
  %61 = load i16, ptr %53
  %62 = and i16 %61, -4
  %63 = icmp ult i16 %62, %60
  br i1 %63, label %64, label %b17

64:
  %65 = getelementptr i8, ptr %53, i16 %62
  %66 = load i16, ptr %65
  %67 = and i16 %66, 1
  %68 = icmp eq i16 %67, 0
  br i1 %68, label %80, label %b19

69:
  tail call cc 1005 addrspace(1) void @heap.unlink(ptr %65)
  %70 = getelementptr i8, ptr %53, i16 %62
  %71 = load i16, ptr %70
  %72 = and i16 %71, -4
  %73 = add i16 %72, %62
  %74 = load i16, ptr %53
  %75 = and i16 %74, 3
  %76 = or disjoint i16 %73, %75
  store i16 %76, ptr %53
  %77 = getelementptr i8, ptr %53, i16 %73
  %78 = load i16, ptr %77
  %79 = or i16 %78, 2
  store i16 %79, ptr %77
  br label %b17

80:
  %81 = and i16 %66, -4
  %82 = add i16 %81, %62
  %83 = icmp ult i16 %82, %60
  br i1 %83, label %b19, label %69

b21:
  %84 = icmp eq i16 %2, 0
  br i1 %84, label %b20, label %85

85:
  %86 = udiv i16 -23, %2
  br label %87

87:
  %88 = phi i16 [ %86, %85 ], [ %18, %20 ]
  %89 = phi i16 [ %7, %85 ], [ %15, %20 ]
  %90 = icmp ugt i16 %89, %88
  br i1 %90, label %b19, label %b20
}

define cc 1005 void @N$BDRP(ptr %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" memory(readwrite, inaccessiblemem: none) nounwind nofree nosync norecurse {
b1:
  %1 = icmp eq ptr %0, null
  br i1 %1, label %b4, label %b5

b2:
  tail call cc 1005 addrspace(1) void @heap.release(ptr %2)
  ret void

b4:
  ret void

b5:
  %2 = getelementptr i8, ptr %0, i16 -6
  %3 = load i8, ptr %2
  %4 = and i8 %3, 1
  %5 = icmp eq i8 %4, 0
  br i1 %5, label %b4, label %b2
}

define cc 1005 ptr @N$BGRW(ptr %0, i16 %1, i16 %2) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %3 = getelementptr i8, ptr %0, i16 -4
  %4 = load i16, ptr %3
  %5 = add i16 %4, %1
  %6 = tail call cc 1005 addrspace(1) ptr @N$BRES(ptr %0, i16 %5, i16 %2)
  %7 = getelementptr i8, ptr %6, i16 -4
  store i16 %5, ptr %7
  ret ptr %6
}

define cc 1005 i16 @N$BSHR(ptr nofree nocapture %0, i16 %1) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = getelementptr i8, ptr %0, i16 -4
  %3 = load i16, ptr %2
  %4 = icmp ult i16 %3, %1
  br i1 %4, label %b2, label %b4

b2:
  tail call cc 1005 addrspace(1) void @errors.panic(i16 21, ptr getelementptr inbounds nuw (i8, ptr @$str19, i16 6))
  br label %b4

b4:
  %5 = sub i16 %3, %1
  %6 = getelementptr i8, ptr %0, i16 -4
  store i16 %5, ptr %6
  ret i16 %5
}

define cc 1005 ptr @N$BCLN(ptr nofree readonly nocapture %0, i16 %1) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %2 = getelementptr i8, ptr %0, i16 -4
  %3 = load i16, ptr %2
  %4 = tail call cc 1005 addrspace(1) ptr @buffers.allocate(i16 %3, i16 %1)
  %5 = mul i16 %3, %1
  %6 = icmp eq i16 %5, -1
  br i1 %6, label %19, label %7

7:
  %8 = sub i16 -1, %5
  %9 = getelementptr i8, ptr %0, i16 1
  %10 = getelementptr i8, ptr %9, i16 %5
  %11 = getelementptr i8, ptr %4, i16 1
  %12 = getelementptr i8, ptr %11, i16 %5
  br label %13

13:
  %14 = phi i16 [ %8, %7 ], [ %math, %13 ]
  %15 = getelementptr i8, ptr %12, i16 %14
  %16 = getelementptr i8, ptr %10, i16 %14
  %17 = load i8, ptr %16
  store i8 %17, ptr %15
  %18 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %14, i16 1)
  %math = extractvalue { i16, i1 } %18, 0
  %ov = extractvalue { i16, i1 } %18, 1
  br i1 %ov, label %19, label %13

19:
  %20 = getelementptr i8, ptr %4, i16 -4
  store i16 %3, ptr %20
  ret ptr %4
}

define cc 1005 ptr @N$DRES(ptr %0, i16 %1) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %2 = getelementptr i8, ptr %0, i16 -4
  %3 = load i16, ptr %2
  %4 = getelementptr i8, ptr %0, i16 -2
  %5 = load i16, ptr %4
  %6 = shl i16 %5, 2
  %7 = add i16 %6, 4
  %8 = mul i16 %3, 3
  %9 = icmp ugt i16 %7, %8
  br i1 %9, label %b4, label %common.ret

common.ret:
  %common.op = phi ptr [ %0, %b1 ], [ %14, %33 ], [ %14, %32 ]
  ret ptr %common.op

b4:
  %10 = icmp ult i16 %3, 8
  %11 = shl i16 %3, 1
  %12 = select i1 %10, i16 8, i16 %11
  %13 = add i16 %12, -1
  %14 = tail call cc 1005 addrspace(1) ptr @buffers.allocate(i16 %12, i16 %1)
  %15 = mul i16 %12, %1
  %16 = icmp eq i16 %15, 0
  br i1 %16, label %18, label %17

17:
  tail call void @llvm.memset.p0.i16(ptr align 1 %14, i8 0, i16 %15, i1 false)
  br label %18

18:
  %19 = icmp eq i16 %3, 0
  br i1 %19, label %33, label %20

20:
  %21 = sub i16 0, %1
  %22 = getelementptr i8, ptr %0, i16 %1
  br label %b13

b13:
  %23 = phi ptr [ %31, %b14 ], [ %22, %20 ]
  %24 = phi i16 [ 0, %20 ], [ %30, %b14 ]
  %25 = mul i16 %24, %1
  %26 = getelementptr i8, ptr %0, i16 %25
  %27 = load i16, ptr %26
  %28 = icmp eq i16 %27, 0
  br i1 %28, label %b14, label %29

29:
  br label %b19

b14:
  %30 = add nuw i16 %24, 1
  %31 = getelementptr i8, ptr %23, i16 %1
  %exitcond1 = icmp eq i16 %30, %3
  br i1 %exitcond1, label %33, label %b13

32:
  tail call cc 1005 addrspace(1) void @heap.release(ptr %36)
  br label %common.ret

33:
  %34 = getelementptr i8, ptr %14, i16 -4
  store i16 %12, ptr %34
  %35 = getelementptr i8, ptr %14, i16 -2
  store i16 %5, ptr %35
  %36 = getelementptr i8, ptr %0, i16 -6
  %37 = load i8, ptr %36, align 2
  %38 = and i8 %37, 1
  %39 = icmp eq i8 %38, 0
  br i1 %39, label %common.ret, label %32

b19:
  %40 = phi i16 [ %46, %b19 ], [ %27, %29 ]
  %41 = and i16 %40, %13
  %42 = mul i16 %41, %1
  %43 = getelementptr i8, ptr %14, i16 %42
  %44 = load i16, ptr %43
  %45 = icmp eq i16 %44, 0
  %46 = add i16 %41, 1
  br i1 %45, label %b21, label %b19

b21:
  %47 = icmp eq i16 %1, 0
  br i1 %47, label %b14, label %48

48:
  %49 = add i16 %41, 1
  %50 = mul i16 %1, %49
  %51 = getelementptr i8, ptr %14, i16 %50
  br label %52

52:
  %53 = phi i16 [ %21, %48 ], [ %math, %52 ]
  %54 = getelementptr i8, ptr %51, i16 %53
  %55 = getelementptr i8, ptr %23, i16 %53
  %56 = load i8, ptr %55
  store i8 %56, ptr %54
  %57 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %53, i16 1)
  %math = extractvalue { i16, i1 } %57, 0
  %ov = extractvalue { i16, i1 } %57, 1
  br i1 %ov, label %b14, label %52
}

define internal cc 1006 ptr @strings.append_bytes(ptr %0, ptr addrspace(1) nocapture nofree readonly %1, i16 %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %3 = getelementptr i8, ptr %0, i16 -4
  %4 = load i16, ptr %3
  %5 = add i16 %4, %2
  %6 = tail call cc 1005 addrspace(1) ptr @N$BRES(ptr %0, i16 %5, i16 1)
  %7 = icmp eq i16 %2, 0
  br i1 %7, label %19, label %8

8:
  %9 = sub i16 0, %2
  %10 = getelementptr i8, ptr addrspace(1) %1, i16 %2
  %11 = add i16 %4, %2
  %12 = getelementptr i8, ptr %6, i16 %11
  br label %13

13:
  %14 = phi i16 [ %9, %8 ], [ %math, %13 ]
  %15 = getelementptr i8, ptr %12, i16 %14
  %16 = getelementptr i8, ptr addrspace(1) %10, i16 %14
  %17 = load i8, ptr addrspace(1) %16
  store i8 %17, ptr %15
  %18 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %14, i16 1)
  %math = extractvalue { i16, i1 } %18, 0
  %ov = extractvalue { i16, i1 } %18, 1
  br i1 %ov, label %19, label %13

19:
  %20 = getelementptr i8, ptr %6, i16 -4
  store i16 %5, ptr %20
  %21 = getelementptr i8, ptr %6, i16 %5
  store i8 0, ptr %21
  ret ptr %6
}

define cc 1005 ptr @N$TAPP(ptr %0, ptr nofree readonly nocapture %1) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = addrspacecast ptr %1 to ptr addrspace(1)
  %3 = getelementptr i8, ptr %1, i16 -4
  %4 = load i16, ptr %3
  %5 = tail call cc 1006 addrspace(1) ptr @strings.append_bytes(ptr %0, ptr addrspace(1) %2, i16 %4)
  ret ptr %5
}

define cc 1005 ptr @N$TCAT(ptr nofree readonly nocapture %0, ptr nocapture nofree readonly %1) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %2 = getelementptr i8, ptr %0, i16 -4
  %3 = load i16, ptr %2
  %4 = getelementptr i8, ptr %1, i16 -4
  %5 = load i16, ptr %4
  %6 = add i16 %5, %3
  %7 = tail call cc 1005 addrspace(1) ptr @buffers.allocate(i16 %6, i16 1)
  %8 = icmp eq i16 %3, 0
  br i1 %8, label %19, label %9

9:
  %10 = sub i16 0, %3
  %11 = getelementptr i8, ptr %0, i16 %3
  %12 = getelementptr i8, ptr %7, i16 %3
  br label %13

13:
  %14 = phi i16 [ %10, %9 ], [ %math, %13 ]
  %15 = getelementptr i8, ptr %12, i16 %14
  %16 = getelementptr i8, ptr %11, i16 %14
  %17 = load i8, ptr %16
  store i8 %17, ptr %15
  %18 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %14, i16 1)
  %math = extractvalue { i16, i1 } %18, 0
  %ov = extractvalue { i16, i1 } %18, 1
  br i1 %ov, label %19, label %13

19:
  %20 = getelementptr i8, ptr %7, i16 -4
  store i16 %3, ptr %20
  %21 = addrspacecast ptr %1 to ptr addrspace(1)
  %22 = getelementptr i8, ptr %1, i16 -4
  %23 = load i16, ptr %22
  %24 = tail call cc 1006 addrspace(1) ptr @strings.append_bytes(ptr %7, ptr addrspace(1) %21, i16 %23)
  ret ptr %24
}

define cc 1005 ptr @N$VCPY(ptr addrspace(1) noalias readonly dereferenceable(8) nocapture "llrm.reads"="0:2,4:8" "llrm.writes"="" %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %1 = load i16, ptr addrspace(1) %0
  %2 = tail call cc 1005 addrspace(1) ptr @buffers.allocate(i16 %1, i16 1)
  %3 = getelementptr inbounds nuw i8, ptr addrspace(1) %0, i16 4
  %4 = load ptr addrspace(1), ptr addrspace(1) %3
  %5 = icmp eq i16 %1, 0
  br i1 %5, label %16, label %6

6:
  %7 = sub i16 0, %1
  %8 = getelementptr i8, ptr addrspace(1) %4, i16 %1
  %9 = getelementptr i8, ptr %2, i16 %1
  br label %10

10:
  %11 = phi i16 [ %7, %6 ], [ %math, %10 ]
  %12 = getelementptr i8, ptr %9, i16 %11
  %13 = getelementptr i8, ptr addrspace(1) %8, i16 %11
  %14 = load i8, ptr addrspace(1) %13
  store i8 %14, ptr %12
  %15 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %11, i16 1)
  %math = extractvalue { i16, i1 } %15, 0
  %ov = extractvalue { i16, i1 } %15, 1
  br i1 %ov, label %16, label %10

16:
  %17 = getelementptr i8, ptr %2, i16 %1
  store i8 0, ptr %17
  %18 = getelementptr i8, ptr %2, i16 -4
  store i16 %1, ptr %18
  ret ptr %2
}

define cc 1005 range(i8 -1, 2) i8 @N$VCMP(ptr addrspace(1) noalias readonly dereferenceable(8) nocapture "llrm.reads"="0:2,4:8" "llrm.writes"="" %0, ptr addrspace(1) noalias readonly dereferenceable(8) nocapture "llrm.reads"="0:2,4:8" "llrm.writes"="" %1) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" memory(read, inaccessiblemem: none) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  %2 = load i16, ptr addrspace(1) %0
  %3 = load i16, ptr addrspace(1) %1
  %4 = tail call i16 @llvm.umin.i16(i16 %2, i16 %3)
  %5 = getelementptr inbounds nuw i8, ptr addrspace(1) %0, i16 4
  %6 = load ptr addrspace(1), ptr addrspace(1) %5
  %7 = getelementptr inbounds nuw i8, ptr addrspace(1) %1, i16 4
  %8 = load ptr addrspace(1), ptr addrspace(1) %7
  %9 = icmp eq i16 %4, 0
  br i1 %9, label %b8, label %10

10:
  %11 = getelementptr i8, ptr addrspace(1) %8, i16 %4
  %12 = sub i16 0, %4
  %13 = getelementptr i8, ptr addrspace(1) %6, i16 %4
  br label %b6

b5:
  %14 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %15, i16 1)
  %math = extractvalue { i16, i1 } %14, 0
  %ov = extractvalue { i16, i1 } %14, 1
  br i1 %ov, label %b8, label %b6

b6:
  %15 = phi i16 [ %12, %10 ], [ %math, %b5 ]
  %16 = getelementptr i8, ptr addrspace(1) %13, i16 %15
  %17 = load i8, ptr addrspace(1) %16
  %18 = getelementptr i8, ptr addrspace(1) %11, i16 %15
  %19 = load i8, ptr addrspace(1) %18
  %20 = icmp eq i8 %17, %19
  br i1 %20, label %b5, label %b9

b8:
  %21 = icmp ult i16 %2, %3
  %22 = icmp eq i16 %2, %3
  %23 = select i1 %21, i8 -1, i8 1
  %24 = select i1 %22, i8 0, i8 %23
  br label %common.ret

b9:
  %25 = icmp ult i8 %17, %19
  %26 = select i1 %25, i8 -1, i8 1
  br label %common.ret

common.ret:
  %common.op = phi i8 [ %26, %b9 ], [ %24, %b8 ]
  ret i8 %common.op
}

define internal cc 1006 void @format.put(ptr addrspace(1) %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = load ptr, ptr @$var_format.sink, !tbaa !2
  %3 = icmp eq ptr %2, null
  br i1 %3, label %b2, label %b3

b2:
  %4 = tail call addrspace(1) i32 @LL$WRITE_FILE(i16 1, ptr addrspace(1) %0, i16 %1)
  ret void

b3:
  %5 = tail call cc 1006 addrspace(1) ptr @strings.append_bytes(ptr nonnull %2, ptr addrspace(1) %0, i16 %1)
  store ptr %5, ptr @$var_format.sink, !tbaa !2
  br label %b4

b4:
  ret void
}

define internal cc 1006 void @format.field(ptr addrspace(1) %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = load i8, ptr @$var_format.width, !tbaa !2
  %3 = zext i8 %2 to i16
  %4 = icmp ugt i16 %3, %1
  %5 = sub i16 %3, %1
  %6 = select i1 %4, i16 %5, i16 0
  store i8 0, ptr @$var_format.width, !tbaa !2
  store i8 10, ptr @$var_format.radix, !tbaa !2
  %7 = load i8, ptr @$var_format.left, !tbaa !2, !range !22
  %8 = icmp ne i8 %7, 0
  %9 = icmp eq i16 %6, 0
  %or.cond1 = select i1 %8, i1 true, i1 %9
  br i1 %or.cond1, label %14, label %10

10:
  br label %11

11:
  %12 = phi i16 [ %6, %10 ], [ %13, %11 ]
  tail call cc 1006 addrspace(1) void @format.put(ptr addrspace(1) addrspacecast (ptr @$var_format.fill to ptr addrspace(1)), i16 1)
  %13 = add i16 %12, -1
  %exitcond1 = icmp eq i16 %13, 0
  br i1 %exitcond1, label %14, label %11

14:
  %15 = icmp eq i16 %6, 0
  tail call cc 1006 addrspace(1) void @format.put(ptr addrspace(1) %0, i16 %1)
  %16 = load i8, ptr @$var_format.left, !tbaa !2, !range !23
  %17 = icmp eq i8 %16, 0
  %or.cond = select i1 %17, i1 true, i1 %15
  br i1 %or.cond, label %22, label %18

18:
  br label %19

19:
  %20 = phi i16 [ %6, %18 ], [ %21, %19 ]
  tail call cc 1006 addrspace(1) void @format.put(ptr addrspace(1) addrspacecast (ptr @$var_format.fill to ptr addrspace(1)), i16 1)
  %21 = add i16 %20, -1
  %exitcond = icmp eq i16 %21, 0
  br i1 %exitcond, label %22, label %19

22:
  store i8 32, ptr @$var_format.fill, !tbaa !2
  store i8 0, ptr @$var_format.left, !tbaa !2
  ret void
}

define internal cc 1005 void @format.number(ptr %0, i16 %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = load i8, ptr @$var_format.fill, !tbaa !2
  %3 = icmp eq i8 %2, 48
  br i1 %3, label %b7, label %b4

b2:
  %4 = addrspacecast ptr %0 to ptr addrspace(1)
  tail call cc 1006 addrspace(1) void @format.put(ptr addrspace(1) %4, i16 1)
  %5 = getelementptr i8, ptr %0, i16 1
  %6 = add i16 %1, -1
  %7 = load i8, ptr @$var_format.width, !tbaa !2
  %8 = icmp eq i8 %7, 0
  br i1 %8, label %b4, label %b8

b4:
  %9 = phi i16 [ %6, %b8 ], [ %6, %b2 ], [ %1, %b5 ], [ %1, %b7 ], [ %1, %b1 ]
  %10 = phi ptr [ %5, %b8 ], [ %5, %b2 ], [ %0, %b5 ], [ %0, %b7 ], [ %0, %b1 ]
  %11 = addrspacecast ptr %10 to ptr addrspace(1)
  tail call cc 1006 addrspace(1) void @format.field(ptr addrspace(1) %11, i16 %9)
  ret void

b5:
  %12 = load i8, ptr %0
  %13 = icmp eq i8 %12, 45
  br i1 %13, label %b2, label %b4

b7:
  %14 = load i8, ptr @$var_format.left, !tbaa !2, !range !24
  %15 = icmp eq i8 %14, 0
  %16 = icmp ne i16 %1, 0
  %or.cond = select i1 %15, i1 %16, i1 false
  br i1 %or.cond, label %b5, label %b4

b8:
  %17 = add i8 %7, -1
  store i8 %17, ptr @$var_format.width, !tbaa !2
  br label %b4
}

define internal cc 1005 void @format.integer(i32 %0, i8 range(i8 0, 2) %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = load i8, ptr @$var_format.radix, !tbaa !2
  %3 = zext i8 %2 to i32
  br label %4

4:
  %5 = phi i16 [ 0, %b1 ], [ %8, %4 ]
  %6 = phi i32 [ %0, %b1 ], [ %16, %4 ]
  %7 = urem i32 %6, %3
  %8 = add i16 %5, 1
  %9 = xor i16 %5, -1
  %10 = getelementptr i8, ptr getelementptr (i8, ptr @$var_format.scratch, i16 16), i16 %9
  %11 = icmp samesign ult i32 %7, 10
  %12 = trunc nuw i32 %7 to i8
  %13 = or disjoint i8 %12, 48
  %14 = add i8 %12, 87
  %15 = select i1 %11, i8 %13, i8 %14
  store i8 %15, ptr %10
  %16 = udiv i32 %6, %3
  %17 = icmp ult i32 %6, %3
  br i1 %17, label %18, label %4

18:
  %19 = icmp eq i8 %1, 0
  br i1 %19, label %b4, label %b2

b2:
  %20 = add i16 %5, 2
  %21 = sub i16 0, %5
  %22 = getelementptr i8, ptr getelementptr (i8, ptr @$var_format.scratch, i16 16), i16 -2
  %23 = getelementptr i8, ptr %22, i16 %21
  store i8 45, ptr %23
  br label %b4

b4:
  %24 = phi i16 [ %20, %b2 ], [ %8, %18 ]
  %25 = sub i16 0, %24
  %26 = getelementptr i8, ptr getelementptr (i8, ptr @$var_format.scratch, i16 16), i16 %25
  tail call cc 1005 addrspace(1) void @format.number(ptr %26, i16 %24)
  ret void
}

define cc 1005 void @N$PI1(i8 %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = sext i8 %0 to i32
  %2 = tail call i32 @llvm.abs.i32(i32 %1, i1 true)
  %3 = lshr i32 %1, 31
  %4 = trunc nuw nsw i32 %3 to i8
  tail call cc 1005 addrspace(1) void @format.integer(i32 %2, i8 %4)
  ret void
}

define cc 1005 void @N$PU1(i8 %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = zext i8 %0 to i32
  tail call cc 1005 addrspace(1) void @format.integer(i32 %1, i8 0)
  ret void
}

define cc 1005 void @N$PI2(i16 %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = sext i16 %0 to i32
  %2 = tail call i32 @llvm.abs.i32(i32 %1, i1 true)
  %3 = lshr i32 %1, 31
  %4 = trunc nuw nsw i32 %3 to i8
  tail call cc 1005 addrspace(1) void @format.integer(i32 %2, i8 %4)
  ret void
}

define cc 1005 void @N$PU2(i16 %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = zext i16 %0 to i32
  tail call cc 1005 addrspace(1) void @format.integer(i32 %1, i8 0)
  ret void
}

define cc 1005 void @N$PI4(i32 %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = tail call i32 @llvm.abs.i32(i32 %0, i1 false)
  %2 = lshr i32 %0, 31
  %3 = trunc nuw nsw i32 %2 to i8
  tail call cc 1005 addrspace(1) void @format.integer(i32 %1, i8 %3)
  ret void
}

define cc 1005 void @N$PU4(i32 %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @format.integer(i32 %0, i8 0)
  ret void
}

define cc 1005 void @N$PQ4(i32 %0, i8 %1) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %2 = icmp slt i32 %0, 0
  br i1 %2, label %b2, label %b4

b2:
  store i8 45, ptr @$var_format.scratch, align 16
  %3 = sub i32 0, %0
  br label %b4

b4:
  %4 = phi i32 [ %3, %b2 ], [ %0, %b1 ]
  %5 = phi i16 [ 1, %b2 ], [ 0, %b1 ]
  %6 = zext i8 %1 to i32
  %7 = lshr i32 %4, %6
  br label %8

8:
  %9 = phi i16 [ 0, %b4 ], [ %12, %8 ]
  %10 = phi i32 [ %7, %b4 ], [ %17, %8 ]
  %11 = urem i32 %10, 10
  %12 = add i16 %9, 1
  %13 = xor i16 %9, -1
  %14 = getelementptr i8, ptr getelementptr (i8, ptr @$var_format.scratch, i16 16), i16 %13
  %15 = trunc nuw nsw i32 %11 to i8
  %16 = or disjoint i8 %15, 48
  store i8 %16, ptr %14
  %17 = udiv i32 %10, 10
  %18 = icmp ult i32 %10, 10
  br i1 %18, label %19, label %8

19:
  %20 = getelementptr i8, ptr @$var_format.scratch, i16 %5
  %21 = icmp eq i16 %12, 0
  br i1 %21, label %35, label %22

22:
  %23 = sub i16 -1, %9
  %24 = sub i16 -2, %9
  br label %25

25:
  %26 = phi ptr [ %20, %22 ], [ %34, %25 ]
  %27 = phi i16 [ %24, %22 ], [ %33, %25 ]
  %28 = phi i16 [ %23, %22 ], [ %math, %25 ]
  %29 = getelementptr i8, ptr @$var_format.scratch, i16 %27
  %30 = getelementptr i8, ptr %29, i16 17
  %31 = load i8, ptr %30
  store i8 %31, ptr %26
  %32 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %28, i16 1)
  %math = extractvalue { i16, i1 } %32, 0
  %ov = extractvalue { i16, i1 } %32, 1
  %33 = add i16 %27, 1
  %34 = getelementptr i8, ptr %26, i16 1
  br i1 %ov, label %35, label %25

35:
  %36 = add i16 %12, %5
  %37 = getelementptr i8, ptr @$var_format.scratch, i16 %36
  store i8 46, ptr %37
  %38 = add i16 %36, 1
  %39 = shl nuw i32 1, %6
  %40 = add i32 %39, -1
  %41 = and i32 %4, %40
  %42 = icmp eq i32 %41, 0
  br i1 %42, label %b7.thread, label %45

b7.thread:
  %43 = getelementptr i8, ptr @$var_format.scratch, i16 %38
  store i8 48, ptr %43
  %44 = add i16 %36, 2
  br label %b10

45:
  %46 = udiv i32 %39, 10
  %47 = urem i32 %39, 10
  %48 = trunc nuw nsw i32 %47 to i16
  %49 = add nuw nsw i16 %48, 9
  %50 = udiv i16 %49, 10
  %51 = zext nneg i16 %50 to i32
  %52 = add nuw nsw i32 %46, %51
  br label %53

53:
  %54 = phi i16 [ %72, %b13 ], [ %38, %45 ]
  %55 = phi i32 [ %68, %b13 ], [ %41, %45 ]
  %56 = icmp ult i32 %55, %52
  br i1 %56, label %b13, label %57

57:
  br label %b11

b10:
  %58 = phi i16 [ %44, %b7.thread ], [ %72, %b13 ]
  tail call cc 1005 addrspace(1) void @format.number(ptr @$var_format.scratch, i16 %58)
  ret void

b11:
  %59 = phi i16 [ %60, %b14 ], [ 1, %57 ]
  %60 = add nuw nsw i16 %59, 1
  %exitcond1 = icmp eq i16 %60, 10
  br i1 %exitcond1, label %b13, label %b14

b13:
  %61 = phi i16 [ 0, %53 ], [ 9, %b11 ], [ %59, %b14 ]
  %62 = zext nneg i16 %61 to i32
  %63 = mul nuw i32 %46, %62
  %64 = sub i32 %55, %63
  %65 = mul i32 %64, 10
  %66 = mul nuw nsw i16 %61, %48
  %67 = zext nneg i16 %66 to i32
  %68 = sub i32 %65, %67
  %69 = getelementptr i8, ptr @$var_format.scratch, i16 %54
  %70 = trunc nuw nsw i16 %61 to i8
  %71 = or disjoint i8 %70, 48
  store i8 %71, ptr %69
  %72 = add i16 %54, 1
  %73 = icmp eq i32 %68, 0
  br i1 %73, label %b10, label %53

b14:
  %74 = zext nneg i16 %60 to i32
  %75 = mul nuw i32 %46, %74
  %76 = mul nuw nsw i16 %60, %48
  %77 = add nuw nsw i16 %76, 9
  %78 = udiv i16 %77, 10
  %79 = zext nneg i16 %78 to i32
  %80 = add nuw i32 %75, %79
  %81 = icmp ult i32 %55, %80
  br i1 %81, label %b13, label %b11
}

define cc 1005 void @N$PQ2(i16 %0, i8 %1) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = sext i16 %0 to i32
  tail call cc 1005 addrspace(1) void @N$PQ4(i32 %2, i8 zeroext %1)
  ret void
}

define cc 1005 void @N$PB(i8 %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = icmp eq i8 %0, 0
  %2 = select i1 %1, ptr getelementptr inbounds nuw (i8, ptr @$str21, i16 6), ptr getelementptr inbounds nuw (i8, ptr @$str20, i16 6)
  %3 = select i1 %1, ptr getelementptr (i8, ptr @$str21, i16 2), ptr getelementptr (i8, ptr @$str20, i16 2)
  %4 = load i16, ptr %3
  %5 = addrspacecast ptr %2 to ptr addrspace(1)
  tail call void @llvm.experimental.noalias.scope.decl(metadata !52)
  tail call cc 1006 addrspace(1) void @format.field(ptr addrspace(1) %5, i16 %4)
  ret void
}

define cc 1005 void @N$PC(i8 %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  store i8 %0, ptr @$var_format.scratch, align 16
  tail call cc 1006 addrspace(1) void @format.field(ptr addrspace(1) addrspacecast (ptr @$var_format.scratch to ptr addrspace(1)), i16 1)
  ret void
}

define cc 1005 void @N$PS(ptr %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = addrspacecast ptr %0 to ptr addrspace(1)
  %2 = getelementptr i8, ptr %0, i16 -4
  %3 = load i16, ptr %2
  tail call cc 1006 addrspace(1) void @format.field(ptr addrspace(1) %1, i16 %3)
  ret void
}

define cc 1005 void @N$PV(ptr addrspace(1) noalias readonly dereferenceable(8) nocapture "llrm.reads"="0:2,4:8" "llrm.writes"="" %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = getelementptr inbounds nuw i8, ptr addrspace(1) %0, i16 4
  %2 = load ptr addrspace(1), ptr addrspace(1) %1
  %3 = load i16, ptr addrspace(1) %0
  tail call cc 1006 addrspace(1) void @format.field(ptr addrspace(1) %2, i16 %3)
  ret void
}

define cc 1005 void @N$PN() addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1006 addrspace(1) void @format.put(ptr addrspace(1) addrspacecast (ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6) to ptr addrspace(1)), i16 2)
  ret void
}

define cc 1005 void @N$PFLD(i8 %0, i8 %1, i8 %2, i8 %3) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" memory(write, argmem: none, inaccessiblemem: none) willreturn nounwind nofree nosync norecurse {
b1:
  store i8 %0, ptr @$var_format.width, !tbaa !2
  store i8 %1, ptr @$var_format.radix, !tbaa !2
  store i8 %2, ptr @$var_format.fill, !tbaa !2
  %4 = icmp ne i8 %3, 0
  %5 = zext i1 %4 to i8
  store i8 %5, ptr @$var_format.left, !tbaa !2
  ret void
}

define cc 1005 void @N$PBEG() addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %0 = tail call cc 1005 addrspace(1) ptr @heap.allocate(i16 23)
  %1 = getelementptr i8, ptr %0, i16 6
  store i8 1, ptr %0
  %2 = getelementptr i8, ptr %0, i16 1
  store i8 0, ptr %2
  %3 = getelementptr i8, ptr %0, i16 2
  store i16 0, ptr %3
  %4 = getelementptr i8, ptr %0, i16 4
  store i16 16, ptr %4
  store i8 0, ptr %1, align 2
  store ptr %1, ptr @$var_format.sink, !tbaa !2
  ret void
}

define cc 1005 ptr @N$PEND() addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" memory(readwrite, argmem: none, inaccessiblemem: none) willreturn nounwind nofree nosync norecurse {
b1:
  %0 = load ptr, ptr @$var_format.sink, !tbaa !2
  store ptr null, ptr @$var_format.sink, !tbaa !2
  ret ptr %0
}

define internal cc 1005 void @floats.shift(ptr nocapture nofree %0, i16 range(i16 0, 1900) %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" memory(argmem: readwrite) nounwind nofree nosync norecurse llrm-end-biased {
b1:
  %2 = lshr i16 %1, 4
  %3 = mul nsw i16 %2, -2
  %4 = getelementptr i8, ptr %0, i16 %3
  br label %b3

b3:
  %5 = phi i16 [ 71, %b1 ], [ %18, %b7 ]
  %6 = phi i16 [ 144, %b1 ], [ %17, %b7 ]
  %7 = icmp samesign ult i16 %5, %2
  br i1 %7, label %b7, label %b5

b4:
  %8 = and i16 %1, 15
  %9 = icmp eq i16 %8, 0
  br i1 %9, label %b10, label %10

10:
  br label %b12

b5:
  %11 = getelementptr i8, ptr %4, i16 %6
  %12 = getelementptr i8, ptr %11, i16 -2
  %13 = load i16, ptr %12
  br label %b7

b7:
  %14 = phi i16 [ %13, %b5 ], [ 0, %b3 ]
  %15 = getelementptr i8, ptr %0, i16 %6
  %16 = getelementptr i8, ptr %15, i16 -2
  store i16 %14, ptr %16
  %17 = add nsw i16 %6, -2
  %18 = add nsw i16 %5, -1
  %19 = icmp eq i16 %17, 0
  br i1 %19, label %b4, label %b3

b10:
  ret void

b12:
  %20 = phi i16 [ 142, %10 ], [ %27, %b12 ]
  %21 = getelementptr i8, ptr %0, i16 %20
  %22 = load i16, ptr %21
  %23 = getelementptr i8, ptr %0, i16 %20
  %24 = getelementptr i8, ptr %23, i16 -2
  %25 = load i16, ptr %24
  %26 = tail call i16 @llvm.fshl.i16(i16 %22, i16 %25, i16 %8)
  store i16 %26, ptr %21
  %27 = add nsw i16 %20, -2
  %exitcond = icmp eq i16 %27, 0
  br i1 %exitcond, label %b13, label %b12

b13:
  %28 = load i16, ptr %0
  %29 = shl i16 %28, %8
  store i16 %29, ptr %0
  br label %b10
}

define internal cc 1006 void @floats.print_float(ptr addrspace(5) nocapture nofree readonly %0, i16 range(i16 2, 5) %1, i16 range(i16 4, 8) %2, i16 range(i16 255, 2048) %3, i16 range(i16 150, 1076) %4) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
  %6 = tail call cc 1005 addrspace(1) ptr @heap.allocate(i16 752)
  %7 = add nsw i16 %1, -1
  %8 = shl nuw nsw i16 %7, 1
  %9 = getelementptr i8, ptr addrspace(5) %0, i16 %8
  %10 = load i16, ptr addrspace(5) %9
  %11 = shl nuw nsw i16 1, %2
  %12 = add nsw i16 %11, -1
  %13 = and i16 %10, %12
  %14 = icmp eq i16 %13, 0
  %15 = zext i1 %14 to i8
  br label %b3

b3:
  %16 = phi i8 [ %28, %b7 ], [ %15, %5 ]
  %17 = phi i16 [ %29, %b7 ], [ 0, %5 ]
  %18 = icmp eq i8 %16, 0
  br i1 %18, label %b7, label %b6

b5:
  %19 = getelementptr i8, ptr %6, i16 720
  %20 = lshr i16 %10, %2
  %21 = and i16 %20, %3
  %22 = icmp sgt i16 %10, -1
  br i1 %22, label %b10, label %b11

b6:
  %23 = shl nuw nsw i16 %17, 1
  %24 = getelementptr i8, ptr addrspace(5) %0, i16 %23
  %25 = load i16, ptr addrspace(5) %24
  %26 = icmp eq i16 %25, 0
  %27 = zext i1 %26 to i8
  br label %b7

b7:
  %28 = phi i8 [ %27, %b6 ], [ 0, %b3 ]
  %29 = add nuw nsw i16 %17, 1
  %exitcond16 = icmp eq i16 %29, %7
  br i1 %exitcond16, label %b5, label %b3

b8:
  store i8 45, ptr %19
  br label %b10

b10:
  %30 = phi i16 [ 1, %b8 ], [ 0, %b11 ], [ 0, %b5 ]
  %31 = icmp eq i16 %21, %3
  br i1 %31, label %b13, label %b14

b11:
  %32 = icmp ne i16 %21, %3
  %33 = icmp ne i8 %28, 0
  %or.cond = select i1 %32, i1 true, i1 %33
  br i1 %or.cond, label %b8, label %b10

b13:
  %34 = icmp eq i8 %28, 0
  %35 = select i1 %34, ptr getelementptr inbounds nuw (i8, ptr @$str23, i16 6), ptr getelementptr inbounds nuw (i8, ptr @$str22, i16 6)
  %36 = select i1 %34, ptr getelementptr (i8, ptr @$str23, i16 2), ptr getelementptr (i8, ptr @$str22, i16 2)
  %37 = load i16, ptr %36
  tail call void @llvm.experimental.noalias.scope.decl(metadata !56)
  %38 = icmp eq i16 %37, 0
  br i1 %38, label %b15, label %39

39:
  %40 = sub i16 0, %37
  %41 = getelementptr i8, ptr %35, i16 %37
  %42 = sub i16 0, %30
  %43 = add i16 %30, %37
  %44 = getelementptr i8, ptr %6, i16 720
  %45 = getelementptr i8, ptr %44, i16 %43
  br label %46

46:
  %47 = phi i16 [ %40, %39 ], [ %math, %46 ]
  %48 = getelementptr i8, ptr %41, i16 %47
  %49 = load i8, ptr %48, !alias.scope !57
  %50 = getelementptr i8, ptr %45, i16 %47
  store i8 %49, ptr %50, !noalias !57
  %51 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %47, i16 1)
  %math = extractvalue { i16, i1 } %51, 0
  %ov = extractvalue { i16, i1 } %51, 1
  br i1 %ov, label %57, label %46

b14:
  %52 = icmp eq i16 %21, 0
  %53 = icmp ne i8 %28, 0
  %or.cond1 = select i1 %52, i1 %53, i1 false
  br i1 %or.cond1, label %54, label %73

54:
  %55 = getelementptr i8, ptr %6, i16 720
  %56 = getelementptr i8, ptr %55, i16 %30
  br label %65

57:
  %58 = sub i16 %37, %42
  br label %b15

59:
  %60 = add i16 %30, %math1
  %61 = add i16 %60, 3
  br label %b15

62:
  %63 = sub i16 %485, %501
  br label %b15

b15:
  %64 = phi i16 [ %491, %488 ], [ %547, %536 ], [ %58, %57 ], [ %61, %59 ], [ %63, %62 ], [ %30, %b13 ], [ %466, %458 ], [ %455, %454 ]
  tail call cc 1005 addrspace(1) void @format.number(ptr %19, i16 %64)
  tail call cc 1005 addrspace(1) void @heap.release(ptr %6)
  ret void

65:
  %66 = phi i16 [ -3, %54 ], [ %math1, %65 ]
  %67 = getelementptr i8, ptr @$str24, i16 %66
  %68 = getelementptr i8, ptr %67, i16 9
  %69 = load i8, ptr %68
  %70 = getelementptr i8, ptr %56, i16 %66
  %71 = getelementptr i8, ptr %70, i16 3
  store i8 %69, ptr %71
  %72 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %66, i16 1)
  %math1 = extractvalue { i16, i1 } %72, 0
  %ov1 = extractvalue { i16, i1 } %72, 1
  br i1 %ov1, label %59, label %65

73:
  tail call void @llvm.memset.p0.i16(ptr align 2 %6, i8 0, i16 144, i1 false)
  %74 = shl nuw nsw i16 %1, 1
  %75 = add nsw i16 %74, -2
  br label %b24

b24:
  %76 = phi i16 [ %80, %b24 ], [ 0, %73 ]
  %77 = getelementptr i8, ptr %6, i16 %76
  %78 = getelementptr i8, ptr addrspace(5) %0, i16 %76
  %79 = load i16, ptr addrspace(5) %78
  store i16 %79, ptr %77
  %80 = add nuw nsw i16 %76, 2
  %exitcond17 = icmp eq i16 %75, %80
  br i1 %exitcond17, label %b26, label %b24

b26:
  %81 = icmp eq i16 %21, 0
  %82 = getelementptr i8, ptr %6, i16 %8
  %83 = select i1 %81, i16 0, i16 %11
  %84 = or i16 %83, %13
  store i16 %84, ptr %82
  %85 = tail call i16 @llvm.umax.i16(i16 %21, i16 1)
  %86 = sub nsw i16 %85, %4
  %87 = getelementptr i8, ptr %6, i16 736
  %88 = icmp samesign ugt i16 %21, 1
  %89 = load i16, ptr addrspace(5) %0
  %90 = getelementptr i8, ptr %6, i16 144
  %91 = getelementptr i8, ptr %6, i16 288
  %92 = getelementptr i8, ptr %6, i16 432
  %93 = getelementptr i8, ptr %6, i16 576
  %94 = zext nneg i8 %28 to i16
  %95 = select i1 %88, i16 %94, i16 0
  %96 = icmp sgt i16 %86, -1
  %97 = add nuw nsw i16 %95, 1
  br i1 %96, label %98, label %105

98:
  %99 = add nuw nsw i16 %97, %86
  tail call cc 1005 addrspace(1) void @floats.shift(ptr nonnull %6, i16 %99)
  %100 = shl nuw nsw i16 2, %95
  %101 = getelementptr i8, ptr %6, i16 146
  tail call void @llvm.memset.p0.i16(ptr align 2 %101, i8 0, i16 142, i1 false)
  %102 = getelementptr i8, ptr %6, i16 144
  store i16 %100, ptr %102
  %103 = getelementptr i8, ptr %6, i16 434
  tail call void @llvm.memset.p0.i16(ptr align 2 %103, i8 0, i16 142, i1 false)
  %104 = getelementptr i8, ptr %6, i16 432
  store i16 1, ptr %104
  tail call cc 1005 addrspace(1) void @floats.shift(ptr %92, i16 %86)
  br label %112

105:
  tail call cc 1005 addrspace(1) void @floats.shift(ptr nonnull %6, i16 %97)
  %106 = getelementptr i8, ptr %6, i16 146
  tail call void @llvm.memset.p0.i16(ptr align 2 %106, i8 0, i16 142, i1 false)
  %107 = getelementptr i8, ptr %6, i16 144
  store i16 1, ptr %107
  %108 = sub nsw i16 %95, %86
  %109 = add nuw nsw i16 %108, 1
  tail call cc 1005 addrspace(1) void @floats.shift(ptr %90, i16 %109)
  %110 = getelementptr i8, ptr %6, i16 434
  tail call void @llvm.memset.p0.i16(ptr align 2 %110, i8 0, i16 142, i1 false)
  %111 = getelementptr i8, ptr %6, i16 432
  store i16 1, ptr %111
  br label %112

112:
  tail call void @llvm.memcpy.p0.p0.i16(ptr align 2 %91, ptr align 2 %92, i16 144, i1 false), !llrm.forward !53
  tail call cc 1005 addrspace(1) void @floats.shift(ptr %91, i16 %95)
  %113 = and i16 %89, 1
  br label %114

114:
  %115 = phi i16 [ %165, %163 ], [ 1, %112 ]
  %116 = phi i16 [ 0, %112 ], [ %164, %163 ]
  tail call void @llvm.memcpy.p0.p0.i16(ptr %93, ptr nonnull %6, i16 144, i1 false)
  br label %117

117:
  %118 = phi i16 [ %132, %117 ], [ -144, %114 ]
  %119 = phi i32 [ %131, %117 ], [ 0, %114 ]
  %120 = getelementptr i8, ptr %6, i16 %118
  %121 = getelementptr i8, ptr %120, i16 720
  %122 = load i16, ptr %121
  %123 = zext i16 %122 to i32
  %124 = getelementptr i8, ptr %6, i16 %118
  %125 = getelementptr i8, ptr %124, i16 432
  %126 = load i16, ptr %125
  %127 = zext i16 %126 to i32
  %128 = add nuw nsw i32 %119, %123
  %129 = add nuw nsw i32 %128, %127
  %130 = trunc i32 %129 to i16
  store i16 %130, ptr %121
  %131 = lshr i32 %129, 16
  %132 = add nsw i16 %118, 2
  %exitcond14 = icmp eq i16 %132, 0
  br i1 %exitcond14, label %133, label %117

133:
  br label %137

134:
  %135 = add nsw i16 %138, -2
  %136 = icmp eq i16 %135, 0
  br i1 %136, label %149, label %137

137:
  %138 = phi i16 [ 144, %133 ], [ %135, %134 ]
  %139 = getelementptr i8, ptr %6, i16 %138
  %140 = getelementptr i8, ptr %139, i16 574
  %141 = load i16, ptr %140
  %142 = getelementptr i8, ptr %6, i16 %138
  %143 = getelementptr i8, ptr %142, i16 142
  %144 = load i16, ptr %143
  %145 = icmp eq i16 %141, %144
  br i1 %145, label %134, label %146

146:
  %147 = icmp ult i16 %141, %144
  br i1 %147, label %148, label %151

148:
  br label %166

149:
  %150 = icmp eq i16 %113, 0
  br i1 %150, label %148, label %151

151:
  br label %152

152:
  %153 = phi i16 [ -144, %151 ], [ %162, %152 ]
  %154 = phi i32 [ %161, %152 ], [ 0, %151 ]
  %155 = getelementptr i8, ptr %91, i16 %153
  %156 = load i16, ptr %155
  %157 = zext i16 %156 to i32
  %158 = mul nuw nsw i32 %157, 10
  %159 = add nuw nsw i32 %158, %154
  %160 = trunc i32 %159 to i16
  store i16 %160, ptr %155
  %161 = lshr i32 %159, 16
  %162 = add nsw i16 %153, 2
  %exitcond13 = icmp eq i16 %162, 0
  br i1 %exitcond13, label %163, label %152

163:
  %164 = add i16 %116, 1
  %165 = add i16 %115, -1
  br label %114

166:
  %167 = phi i16 [ %115, %148 ], [ %254, %252 ]
  %168 = phi i16 [ %253, %252 ], [ %116, %148 ]
  tail call void @llvm.memcpy.p0.p0.i16(ptr %93, ptr nonnull %6, i16 144, i1 false)
  br label %169

169:
  %170 = phi i16 [ %184, %169 ], [ -144, %166 ]
  %171 = phi i32 [ %183, %169 ], [ 0, %166 ]
  %172 = getelementptr i8, ptr %6, i16 %170
  %173 = getelementptr i8, ptr %172, i16 720
  %174 = load i16, ptr %173
  %175 = zext i16 %174 to i32
  %176 = getelementptr i8, ptr %6, i16 %170
  %177 = getelementptr i8, ptr %176, i16 432
  %178 = load i16, ptr %177
  %179 = zext i16 %178 to i32
  %180 = add nuw nsw i32 %171, %175
  %181 = add nuw nsw i32 %180, %179
  %182 = trunc i32 %181 to i16
  store i16 %182, ptr %173
  %183 = lshr i32 %181, 16
  %184 = add nsw i16 %170, 2
  %exitcond11 = icmp eq i16 %184, 0
  br i1 %exitcond11, label %185, label %169

185:
  br label %186

186:
  %187 = phi i16 [ -144, %185 ], [ %197, %186 ]
  %188 = phi i32 [ %196, %186 ], [ 0, %185 ]
  %189 = getelementptr i8, ptr %6, i16 %187
  %190 = getelementptr i8, ptr %189, i16 720
  %191 = load i16, ptr %190
  %192 = zext i16 %191 to i32
  %193 = mul nuw nsw i32 %192, 10
  %194 = add nuw nsw i32 %193, %188
  %195 = trunc i32 %194 to i16
  store i16 %195, ptr %190
  %196 = lshr i32 %194, 16
  %197 = add nsw i16 %187, 2
  %exitcond10 = icmp eq i16 %197, 0
  br i1 %exitcond10, label %198, label %186

198:
  br label %202

199:
  %200 = add nsw i16 %203, -2
  %201 = icmp eq i16 %200, 0
  br i1 %201, label %214, label %202

202:
  %203 = phi i16 [ 144, %198 ], [ %200, %199 ]
  %204 = getelementptr i8, ptr %6, i16 %203
  %205 = getelementptr i8, ptr %204, i16 574
  %206 = load i16, ptr %205
  %207 = getelementptr i8, ptr %6, i16 %203
  %208 = getelementptr i8, ptr %207, i16 142
  %209 = load i16, ptr %208
  %210 = icmp eq i16 %206, %209
  br i1 %210, label %199, label %211

211:
  %212 = icmp ult i16 %206, %209
  br i1 %212, label %216, label %213

213:
  br label %255

214:
  %215 = icmp eq i16 %113, 0
  br i1 %215, label %216, label %213

216:
  br label %217

217:
  %218 = phi i16 [ -144, %216 ], [ %227, %217 ]
  %219 = phi i32 [ %226, %217 ], [ 0, %216 ]
  %220 = getelementptr i8, ptr %90, i16 %218
  %221 = load i16, ptr %220
  %222 = zext i16 %221 to i32
  %223 = mul nuw nsw i32 %222, 10
  %224 = add nuw nsw i32 %223, %219
  %225 = trunc i32 %224 to i16
  store i16 %225, ptr %220
  %226 = lshr i32 %224, 16
  %227 = add nsw i16 %218, 2
  %exitcond9 = icmp eq i16 %227, 0
  br i1 %exitcond9, label %228, label %217

228:
  br label %229

229:
  %230 = phi i16 [ -144, %228 ], [ %239, %229 ]
  %231 = phi i32 [ %238, %229 ], [ 0, %228 ]
  %232 = getelementptr i8, ptr %92, i16 %230
  %233 = load i16, ptr %232
  %234 = zext i16 %233 to i32
  %235 = mul nuw nsw i32 %234, 10
  %236 = add nuw nsw i32 %235, %231
  %237 = trunc i32 %236 to i16
  store i16 %237, ptr %232
  %238 = lshr i32 %236, 16
  %239 = add nsw i16 %230, 2
  %exitcond8 = icmp eq i16 %239, 0
  br i1 %exitcond8, label %240, label %229

240:
  br label %241

241:
  %242 = phi i16 [ -144, %240 ], [ %251, %241 ]
  %243 = phi i32 [ %250, %241 ], [ 0, %240 ]
  %244 = getelementptr i8, ptr %93, i16 %242
  %245 = load i16, ptr %244
  %246 = zext i16 %245 to i32
  %247 = mul nuw nsw i32 %246, 10
  %248 = add nuw nsw i32 %247, %243
  %249 = trunc i32 %248 to i16
  store i16 %249, ptr %244
  %250 = lshr i32 %248, 16
  %251 = add nsw i16 %242, 2
  %exitcond7 = icmp eq i16 %251, 0
  br i1 %exitcond7, label %252, label %241

252:
  %253 = add i16 %168, -1
  %254 = add i16 %167, 1
  br label %166

255:
  %256 = phi i16 [ %167, %213 ], [ %392, %387 ]
  %257 = phi i16 [ %391, %387 ], [ 0, %213 ]
  br label %258

258:
  %259 = phi i16 [ %269, %258 ], [ -144, %255 ]
  %260 = phi i32 [ 0, %255 ], [ %268, %258 ]
  %261 = getelementptr i8, ptr %6, i16 %259
  %262 = getelementptr i8, ptr %261, i16 144
  %263 = load i16, ptr %262
  %264 = zext i16 %263 to i32
  %265 = mul nuw nsw i32 %264, 10
  %266 = add nuw nsw i32 %265, %260
  %267 = trunc i32 %266 to i16
  store i16 %267, ptr %262
  %268 = lshr i32 %266, 16
  %269 = add nsw i16 %259, 2
  %exitcond6 = icmp eq i16 %269, 0
  br i1 %exitcond6, label %270, label %258

270:
  br label %271

271:
  %272 = phi i16 [ -144, %270 ], [ %282, %271 ]
  %273 = phi i32 [ %281, %271 ], [ 0, %270 ]
  %274 = getelementptr i8, ptr %6, i16 %272
  %275 = getelementptr i8, ptr %274, i16 432
  %276 = load i16, ptr %275
  %277 = zext i16 %276 to i32
  %278 = mul nuw nsw i32 %277, 10
  %279 = add nuw nsw i32 %278, %273
  %280 = trunc i32 %279 to i16
  store i16 %280, ptr %275
  %281 = lshr i32 %279, 16
  %282 = add nsw i16 %272, 2
  %exitcond5 = icmp eq i16 %282, 0
  br i1 %exitcond5, label %283, label %271

283:
  br label %284

284:
  %285 = phi i16 [ -144, %283 ], [ %295, %284 ]
  %286 = phi i32 [ %294, %284 ], [ 0, %283 ]
  %287 = getelementptr i8, ptr %6, i16 %285
  %288 = getelementptr i8, ptr %287, i16 576
  %289 = load i16, ptr %288
  %290 = zext i16 %289 to i32
  %291 = mul nuw nsw i32 %290, 10
  %292 = add nuw nsw i32 %291, %286
  %293 = trunc i32 %292 to i16
  store i16 %293, ptr %288
  %294 = lshr i32 %292, 16
  %295 = add nsw i16 %285, 2
  %exitcond41 = icmp eq i16 %295, 0
  br i1 %exitcond41, label %296, label %284

296:
  br label %297

297:
  %298 = phi i8 [ %332, %331 ], [ 0, %296 ]
  br label %302

299:
  %300 = add nsw i16 %303, -2
  %301 = icmp eq i16 %300, 0
  br i1 %301, label %314, label %302

302:
  %303 = phi i16 [ 144, %297 ], [ %300, %299 ]
  %304 = getelementptr i8, ptr %6, i16 %303
  %305 = getelementptr i8, ptr %304, i16 -2
  %306 = load i16, ptr %305
  %307 = getelementptr i8, ptr %6, i16 %303
  %308 = getelementptr i8, ptr %307, i16 142
  %309 = load i16, ptr %308
  %310 = icmp eq i16 %306, %309
  br i1 %310, label %299, label %311

311:
  %312 = icmp ult i16 %306, %309
  br i1 %312, label %313, label %314

313:
  br label %336

314:
  br label %315

315:
  %316 = phi i16 [ -144, %314 ], [ %330, %315 ]
  %317 = phi i32 [ %329, %315 ], [ 0, %314 ]
  %318 = getelementptr i8, ptr %90, i16 %316
  %319 = load i16, ptr %318
  %320 = zext i16 %319 to i32
  %321 = getelementptr i8, ptr %90, i16 %316
  %322 = getelementptr i8, ptr %321, i16 144
  %323 = load i16, ptr %322
  %324 = zext i16 %323 to i32
  %325 = add nuw nsw i32 %317, %324
  %326 = sub nsw i32 %320, %325
  %327 = trunc i32 %326 to i16
  store i16 %327, ptr %318
  %328 = lshr i32 %326, 16
  %329 = and i32 %328, 1
  %330 = add nsw i16 %316, 2
  %exitcond31 = icmp eq i16 %330, 0
  br i1 %exitcond31, label %331, label %315

331:
  %332 = add i8 %298, 1
  br label %297

333:
  %334 = add nsw i16 %337, -2
  %335 = icmp eq i16 %334, 0
  br i1 %335, label %347, label %336

336:
  %337 = phi i16 [ 144, %313 ], [ %334, %333 ]
  %338 = getelementptr i8, ptr %6, i16 %337
  %339 = getelementptr i8, ptr %338, i16 -2
  %340 = load i16, ptr %339
  %341 = getelementptr i8, ptr %6, i16 %337
  %342 = getelementptr i8, ptr %341, i16 430
  %343 = load i16, ptr %342
  %344 = icmp ne i16 %340, %343
  br i1 %344, label %345, label %333

345:
  %346 = icmp ult i16 %340, %343
  br i1 %346, label %347, label %351

347:
  %348 = icmp ne i16 %340, %343
  %349 = icmp eq i16 %113, 0
  %350 = or i1 %349, %348
  br label %351

351:
  %352 = phi i1 [ %350, %347 ], [ false, %345 ]
  tail call void @llvm.memcpy.p0.p0.i16(ptr %93, ptr nonnull %6, i16 144, i1 false)
  br label %353

353:
  %354 = phi i16 [ %368, %353 ], [ -144, %351 ]
  %355 = phi i32 [ %367, %353 ], [ 0, %351 ]
  %356 = getelementptr i8, ptr %6, i16 %354
  %357 = getelementptr i8, ptr %356, i16 720
  %358 = load i16, ptr %357
  %359 = zext i16 %358 to i32
  %360 = getelementptr i8, ptr %6, i16 %354
  %361 = getelementptr i8, ptr %360, i16 432
  %362 = load i16, ptr %361
  %363 = zext i16 %362 to i32
  %364 = add nuw nsw i32 %355, %359
  %365 = add nuw nsw i32 %364, %363
  %366 = trunc i32 %365 to i16
  store i16 %366, ptr %357
  %367 = lshr i32 %365, 16
  %368 = add nsw i16 %354, 2
  %exitcond12 = icmp eq i16 %368, 0
  br i1 %exitcond12, label %369, label %353

369:
  br label %372

370:
  %371 = icmp eq i16 %374, 0
  br i1 %371, label %383, label %372

372:
  %373 = phi i16 [ %374, %370 ], [ 72, %369 ]
  %374 = add nsw i16 %373, -1
  %375 = shl nuw nsw i16 %374, 1
  %376 = getelementptr i8, ptr %93, i16 %375
  %377 = load i16, ptr %376
  %378 = getelementptr i8, ptr %90, i16 %375
  %379 = load i16, ptr %378
  %380 = icmp eq i16 %377, %379
  br i1 %380, label %370, label %381

381:
  %382 = icmp ult i16 %377, %379
  br i1 %382, label %383, label %393

383:
  %384 = phi i16 [ %373, %381 ], [ %374, %370 ]
  %385 = or i16 %384, %113
  %386 = icmp eq i16 %385, 0
  %or.cond2 = select i1 %352, i1 true, i1 %386
  br i1 %or.cond2, label %393, label %387

387:
  %388 = add i8 %298, 48
  %389 = getelementptr i8, ptr %6, i16 %257
  %390 = getelementptr i8, ptr %389, i16 736
  store i8 %388, ptr %390
  %391 = add i16 %257, 1
  %392 = add i16 %256, 1
  br label %255

393:
  %394 = phi i1 [ %386, %383 ], [ true, %381 ]
  %395 = sub nsw i16 0, %168
  %or.cond11 = select i1 %352, i1 %394, i1 false
  br i1 %or.cond11, label %396, label %413

396:
  tail call void @llvm.memcpy.p0.p0.i16(ptr %93, ptr nonnull %6, i16 144, i1 false)
  tail call cc 1005 addrspace(1) void @floats.shift(ptr %93, i16 1)
  br label %400

397:
  %398 = add nsw i16 %401, -2
  %399 = icmp eq i16 %398, 0
  br i1 %399, label %411, label %400

400:
  %401 = phi i16 [ 144, %396 ], [ %398, %397 ]
  %402 = getelementptr i8, ptr %6, i16 %401
  %403 = getelementptr i8, ptr %402, i16 574
  %404 = load i16, ptr %403
  %405 = getelementptr i8, ptr %6, i16 %401
  %406 = getelementptr i8, ptr %405, i16 142
  %407 = load i16, ptr %406
  %408 = icmp eq i16 %404, %407
  br i1 %408, label %397, label %409

409:
  %410 = icmp ult i16 %404, %407
  br i1 %410, label %416, label %411

411:
  %412 = add i8 %298, 1
  br label %416

413:
  %414 = zext i1 %394 to i8
  %415 = add i8 %298, %414
  br label %416

416:
  %417 = phi i8 [ %415, %413 ], [ %412, %411 ], [ %298, %409 ]
  %418 = add i8 %417, 48
  %419 = getelementptr i8, ptr %87, i16 %257
  store i8 %418, ptr %419
  %420 = add i16 %257, 1
  %421 = add i16 %168, -1
  %422 = add i16 %168, 3
  %423 = icmp ult i16 %422, 20
  br i1 %423, label %424, label %430

424:
  %425 = icmp slt i16 %421, 0
  br i1 %425, label %427, label %426

426:
  br label %469

427:
  %428 = getelementptr i8, ptr %6, i16 720
  %429 = getelementptr i8, ptr %428, i16 %30
  br label %435

430:
  %431 = load i8, ptr %87
  %432 = getelementptr i8, ptr %19, i16 %30
  store i8 %431, ptr %432
  %433 = add nuw nsw i16 %30, 1
  %434 = icmp ugt i16 %420, 1
  br i1 %434, label %505, label %511

435:
  %436 = phi i16 [ -2, %427 ], [ %math2, %435 ]
  %437 = getelementptr i8, ptr @$str25, i16 %436
  %438 = getelementptr i8, ptr %437, i16 8
  %439 = load i8, ptr %438
  %440 = getelementptr i8, ptr %429, i16 %436
  %441 = getelementptr i8, ptr %440, i16 2
  store i8 %439, ptr %441
  %442 = call { i16, i1 } @llvm.uadd.with.overflow.i16(i16 %436, i16 1)
  %math2 = extractvalue { i16, i1 } %442, 0
  %ov2 = extractvalue { i16, i1 } %442, 1
  br i1 %ov2, label %443, label %435

443:
  %444 = icmp eq i16 %168, 0
  %445 = add i16 %30, %math2
  %446 = add i16 %445, 2
  br i1 %444, label %454, label %447

447:
  %448 = getelementptr i8, ptr %6, i16 720
  %449 = getelementptr i8, ptr %448, i16 %30
  %450 = getelementptr i8, ptr %449, i16 %math2
  %451 = getelementptr i8, ptr %450, i16 2
  tail call void @llvm.memset.p0.i16(ptr align 1 %451, i8 48, i16 %395, i1 false)
  %452 = or disjoint i16 %30, 2
  %453 = sub i16 %452, %168
  br label %454

454:
  %455 = phi i16 [ %453, %447 ], [ %446, %443 ]
  %456 = icmp eq i16 %420, 0
  br i1 %456, label %b15, label %457

457:
  br label %458

458:
  %459 = phi i16 [ -1, %457 ], [ %467, %458 ]
  %460 = phi i16 [ %466, %458 ], [ %455, %457 ]
  %461 = getelementptr i8, ptr %6, i16 %459
  %462 = getelementptr i8, ptr %461, i16 737
  %463 = load i8, ptr %462
  %464 = getelementptr i8, ptr %6, i16 %460
  %465 = getelementptr i8, ptr %464, i16 720
  store i8 %463, ptr %465
  %466 = add i16 %460, 1
  %467 = add i16 %459, 1
  %468 = icmp eq i16 %257, %467
  br i1 %468, label %b15, label %458

469:
  %470 = phi i16 [ %485, %481 ], [ %30, %426 ]
  %471 = phi i16 [ %486, %481 ], [ 0, %426 ]
  %472 = icmp ult i16 %471, %420
  br i1 %472, label %477, label %481

473:
  %474 = getelementptr i8, ptr %19, i16 %485
  store i8 46, ptr %474
  %475 = icmp ugt i16 %420, %168
  br i1 %475, label %476, label %488

476:
  br label %492

477:
  %478 = getelementptr i8, ptr %6, i16 %471
  %479 = getelementptr i8, ptr %478, i16 736
  %480 = load i8, ptr %479
  br label %481

481:
  %482 = phi i8 [ %480, %477 ], [ 48, %469 ]
  %483 = getelementptr i8, ptr %6, i16 %470
  %484 = getelementptr i8, ptr %483, i16 720
  store i8 %482, ptr %484
  %485 = add i16 %470, 1
  %486 = add nuw i16 %471, 1
  %487 = icmp eq i16 %168, %486
  br i1 %487, label %473, label %469

488:
  %489 = getelementptr i8, ptr %6, i16 %485
  %490 = getelementptr i8, ptr %489, i16 721
  store i8 48, ptr %490
  %491 = add i16 %485, 2
  br label %b15

492:
  %493 = phi i16 [ %256, %476 ], [ %503, %492 ]
  %494 = phi ptr [ %6, %476 ], [ %502, %492 ]
  %495 = phi i16 [ -1, %476 ], [ %501, %492 ]
  %496 = getelementptr i8, ptr %494, i16 %168
  %497 = getelementptr i8, ptr %496, i16 736
  %498 = load i8, ptr %497
  %499 = getelementptr i8, ptr %494, i16 %485
  %500 = getelementptr i8, ptr %499, i16 721
  store i8 %498, ptr %500
  %501 = add i16 %495, -1
  %502 = getelementptr i8, ptr %494, i16 1
  %503 = add i16 %493, -1
  %504 = icmp eq i16 %503, 0
  br i1 %504, label %62, label %492

505:
  %506 = getelementptr i8, ptr %6, i16 %433
  %507 = getelementptr i8, ptr %506, i16 720
  store i8 46, ptr %507
  %508 = getelementptr i8, ptr %6, i16 722
  br label %520

509:
  %510 = sub i16 %30, %526
  br label %511

511:
  %512 = phi i16 [ %510, %509 ], [ %433, %430 ]
  %513 = getelementptr i8, ptr %19, i16 %512
  store i8 101, ptr %513
  %514 = icmp slt i16 %421, 0
  %515 = select i1 %514, i8 45, i8 43
  %516 = getelementptr i8, ptr %513, i16 1
  store i8 %515, ptr %516
  %517 = add i16 %512, 2
  %518 = tail call i16 @llvm.abs.i16(i16 %421, i1 false)
  %519 = icmp ugt i16 %518, 99
  br i1 %519, label %530, label %536

520:
  %521 = phi ptr [ %527, %520 ], [ %508, %505 ]
  %522 = phi i16 [ %526, %520 ], [ -2, %505 ]
  %523 = getelementptr i8, ptr %521, i16 15
  %524 = load i8, ptr %523
  %525 = getelementptr i8, ptr %521, i16 %30
  store i8 %524, ptr %525
  %526 = add i16 %522, -1
  %527 = getelementptr i8, ptr %521, i16 1
  %528 = add i16 %257, %526
  %529 = icmp eq i16 %528, -2
  br i1 %529, label %509, label %520

530:
  %531 = udiv i16 %518, 100
  %532 = trunc i16 %531 to i8
  %533 = add i8 %532, 48
  %534 = getelementptr i8, ptr %19, i16 %517
  store i8 %533, ptr %534
  %535 = add i16 %512, 3
  br label %536

536:
  %537 = phi i16 [ %535, %530 ], [ %517, %511 ]
  %538 = udiv i16 %518, 10
  %539 = urem i16 %538, 10
  %540 = trunc nuw nsw i16 %539 to i8
  %541 = or disjoint i8 %540, 48
  %542 = getelementptr i8, ptr %19, i16 %537
  store i8 %541, ptr %542
  %543 = urem i16 %518, 10
  %544 = trunc nuw nsw i16 %543 to i8
  %545 = or disjoint i8 %544, 48
  %546 = getelementptr i8, ptr %542, i16 1
  store i8 %545, ptr %546
  %547 = add i16 %537, 2
  br label %b15
}

define cc 1005 void @N$PR8(double %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca double
  store double %0, ptr %1, !tbaa !2
  %2 = addrspacecast ptr %1 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @floats.print_float(ptr addrspace(5) %2, i16 4, i16 4, i16 2047, i16 1075)
  ret void
}

define cc 1005 void @N$PR4(float %0) addrspace(1) runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %1 = alloca float
  store float %0, ptr %1, !tbaa !2
  %2 = addrspacecast ptr %1 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @floats.print_float(ptr addrspace(5) %2, i16 2, i16 7, i16 255, i16 150)
  ret void
}

declare i32 @LL$WRITE_FILE(i16, ptr addrspace(1), i16) addrspace(1)

declare void @LL$EXIT(i8) addrspace(1)

declare ptr @LL$MORE(i16) addrspace(1)

declare i16 @llvm.fshl.i16(i16, i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare void @llvm.experimental.noalias.scope.decl(metadata) nocallback nofree nosync nounwind willreturn memory(inaccessiblemem: readwrite)

declare i16 @llvm.umax.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare void @llvm.memset.p0.i16(ptr nocapture writeonly, i8, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare i16 @llvm.umin.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare i32 @llvm.abs.i32(i32, i1 immarg) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare void @llvm.memmove.p0.p0.i16(ptr nocapture writeonly, ptr nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare i16 @llvm.abs.i16(i16, i1 immarg) nocallback nofree nosync nounwind speculatable willreturn memory(none)

declare { i16, i1 } @llvm.uadd.with.overflow.i16(i16, i16) nocallback nofree nosync nounwind speculatable willreturn memory(none)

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
!16 = !{i8 0, i8 2}
!17 = !{i8 0, i8 2}
!18 = !{i8 0, i8 2}
!19 = !{i8 0, i8 2}
!20 = !{i8 0, i8 2}
!21 = !{i8 0, i8 2}
!22 = !{i8 0, i8 2}
!23 = !{i8 0, i8 2}
!24 = !{i8 0, i8 2}
!25 = !{i8 0, i8 2}
!26 = !{i8 0, i8 2}
!27 = !{i8 0, i8 2}
!28 = !{i8 0, i8 2}
!29 = !{i8 0, i8 2}
!30 = !{i8 0, i8 2}
!31 = !{i8 0, i8 2}
!32 = !{i8 0, i8 2}
!33 = !{i8 0, i8 2}
!34 = !{i8 0, i8 2}
!35 = !{i8 0, i8 2}
!36 = !{i8 0, i8 2}
!37 = !{i8 0, i8 2}
!38 = !{i8 0, i8 2}
!39 = !{!"branch_weights", i32 1, i32 1048575}
!40 = !{!"branch_weights", i32 1048575, i32 1}
!41 = distinct !{!41, !"inlined"}
!42 = distinct !{!42, !41, !"inlined: argument 0"}
!43 = !{!42}
!44 = distinct !{!44, !"inlined"}
!45 = distinct !{!45, !44, !"inlined: argument 0"}
!46 = !{!45}
!47 = distinct !{!47, !"inlined"}
!48 = distinct !{!48, !47, !"inlined: argument 0"}
!49 = !{!48}
!50 = distinct !{!50, !"inlined"}
!51 = distinct !{!51, !50, !"inlined: argument 0"}
!52 = !{!51}
!53 = !{}
!54 = distinct !{!54, !"inlined"}
!55 = distinct !{!55, !54, !"inlined: argument 0"}
!56 = !{!55}
!57 = !{!55}
