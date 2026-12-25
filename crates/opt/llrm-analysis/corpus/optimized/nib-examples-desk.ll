target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [14 x i8] c"\08\00\07\00\07\00closed \00"
@$str3 = internal constant [14 x i8] c"\08\00\07\00\07\00 after \00"
@$str4 = internal constant [13 x i8] c"\08\00\06\00\06\00 steps\00"
@$str5 = internal constant [14 x i8] c"\08\00\07\00\07\00printer\00"
@$str6 = internal constant [13 x i8] c"\08\00\06\00\06\00unplug\00"
@$str7 = internal constant [13 x i8] c"\08\00\06\00\06\00replug\00"
@$str8 = internal constant [12 x i8] c"\08\00\05\00\05\00login\00"
@$str9 = internal constant [12 x i8] c"\08\00\05\00\05\00reset\00"
@$str10 = internal constant [12 x i8] c"\08\00\05\00\05\00retry\00"
@$str11 = internal constant [11 x i8] c"\08\00\04\00\04\00wifi\00"
@$str12 = internal constant [13 x i8] c"\08\00\06\00\06\00reboot\00"
@$str13 = internal constant [15 x i8] c"\08\00\08\00\08\00call isp\00"
@$str14 = internal constant [22 x i8] c"\08\00\0F\00\0F\00no login ticket\00"
@$str15 = internal constant [12 x i8] c"\08\00\05\00\05\00email\00"
@$str16 = internal constant [22 x i8] c"\08\00\0F\00\0F\00no email ticket\00"
@$str17 = internal constant [17 x i8] c"\08\00\0A\00\0A\00 waiting, \00"
@$str18 = internal constant [14 x i8] c"\08\00\07\00\07\00 closed\00"
@$str19 = internal constant [9 x i8] c"\08\00\02\00\02\00  \00"

define internal cc 1006 void @Ticket.new(ptr addrspace(5) nocapture nofree writeonly initializes((0, 4)) "llrm.reads"="" "llrm.writes"="0:4" %0, i16 range(i16 4, 8) %1, i16 range(i16 4, 8) %2, ptr %3, i16 range(i16 5, 7) %4, i16 range(i16 5, 7) %5, ptr %6, i16 range(i16 5, 9) %7, i16 range(i16 5, 9) %8, ptr %9) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %10 = addrspacecast ptr %3 to ptr addrspace(1)
  %11 = addrspacecast ptr %6 to ptr addrspace(1)
  %12 = addrspacecast ptr %9 to ptr addrspace(1)
  %13 = alloca [8 x i8]
  %14 = alloca [8 x i8]
  %15 = alloca [8 x i8]
  store i16 %1, ptr %15, !tbaa !2
  %16 = getelementptr inbounds nuw i8, ptr %15, i16 2
  store i16 %2, ptr %16, !tbaa !2
  %17 = getelementptr inbounds nuw i8, ptr %15, i16 4
  store ptr addrspace(1) %10, ptr %17, !tbaa !2
  %18 = addrspacecast ptr %15 to ptr addrspace(1)
  store i16 %4, ptr %14, !tbaa !2
  %19 = getelementptr inbounds nuw i8, ptr %14, i16 2
  store i16 %5, ptr %19, !tbaa !2
  %20 = getelementptr inbounds nuw i8, ptr %14, i16 4
  store ptr addrspace(1) %11, ptr %20, !tbaa !2
  %21 = addrspacecast ptr %14 to ptr addrspace(1)
  store i16 %7, ptr %13, !tbaa !2
  %22 = getelementptr inbounds nuw i8, ptr %13, i16 2
  store i16 %8, ptr %22, !tbaa !2
  %23 = getelementptr inbounds nuw i8, ptr %13, i16 4
  store ptr addrspace(1) %12, ptr %23, !tbaa !2
  %24 = addrspacecast ptr %13 to ptr addrspace(1)
  %25 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %18)
  %26 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 1, i16 2)
  %27 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %21)
  store ptr %27, ptr %26
  %28 = getelementptr i8, ptr %26, i16 -4
  %29 = load i16, ptr %28
  %30 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %26, i16 1, i16 2)
  %31 = shl i16 %29, 1
  %32 = getelementptr inbounds i8, ptr %30, i16 %31
  %33 = call cc 1005 addrspace(1) ptr @N$VCPY(ptr addrspace(1) %24)
  store ptr %33, ptr %32
  store ptr %25, ptr addrspace(5) %0
  %34 = getelementptr i8, ptr addrspace(5) %0, i16 2
  store ptr %30, ptr addrspace(5) %34
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  ret void
}

define internal cc 1005 void @Desk.open(ptr addrspace(5) nocapture nofree "llrm.reads"="0:2" "llrm.writes"="0:2" %0, ptr addrspace(5) nocapture nofree "llrm.reads"="0:4" "llrm.writes"="0:4" %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  %2 = load ptr, ptr addrspace(5) %0
  %3 = getelementptr i8, ptr %2, i16 -4
  %4 = load i16, ptr %3
  %5 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr %2, i16 1, i16 4)
  store ptr %5, ptr addrspace(5) %0
  %6 = shl i16 %4, 2
  %7 = getelementptr inbounds i8, ptr %5, i16 %6
  %8 = load i32, ptr addrspace(5) %1, align 1
  store i32 %8, ptr %7, align 1
  store ptr null, ptr addrspace(5) %1
  %9 = getelementptr i8, ptr addrspace(5) %1, i16 2
  store ptr null, ptr addrspace(5) %9
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  %10 = load ptr, ptr addrspace(5) %1
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %10)
  ret void
}

define internal cc 1005 void @Desk.claim(ptr addrspace(5) nocapture nofree writeonly "llrm.reads"="" "llrm.writes"="0:6" %0, ptr addrspace(5) nocapture nofree "llrm.reads"="0:2" "llrm.writes"="0:2" %1, ptr %2) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %3 = addrspacecast ptr %2 to ptr addrspace(1)
  %4 = alloca [8 x i8]
  %5 = alloca [8 x i8]
  store i32 327685, ptr %5
  %6 = getelementptr inbounds nuw i8, ptr %5, i16 4
  store ptr addrspace(1) %3, ptr %6, !tbaa !2
  %7 = addrspacecast ptr %5 to ptr addrspace(1)
  %8 = load ptr, ptr addrspace(5) %1
  %9 = getelementptr i8, ptr %8, i16 -4
  %10 = load i16, ptr %9
  %11 = icmp eq i16 %10, 0
  br i1 %11, label %16, label %12

12:
  %13 = addrspacecast ptr %4 to ptr addrspace(1)
  br label %b3

14:
  %15 = zext nneg i8 %62 to i16
  br label %16

16:
  %17 = phi i16 [ undef, %b1 ], [ %64, %14 ]
  %18 = phi i16 [ undef, %b1 ], [ %63, %14 ]
  %19 = phi i16 [ 1, %b1 ], [ %15, %14 ]
  %20 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %b1 ], [ %61, %14 ]
  %21 = getelementptr i8, ptr %20, i16 -4
  %22 = load i16, ptr %21
  %23 = icmp eq i16 %22, 0
  br i1 %23, label %b24, label %24

24:
  br label %b21

b3:
  %25 = phi ptr [ %8, %12 ], [ %65, %b15 ]
  %26 = phi i16 [ undef, %12 ], [ %64, %b15 ]
  %27 = phi i16 [ undef, %12 ], [ %63, %b15 ]
  %28 = phi i8 [ 1, %12 ], [ %62, %b15 ]
  %29 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %12 ], [ %61, %b15 ]
  %30 = call cc 1005 addrspace(1) i16 @N$BSHR(ptr nonnull %25, i16 1)
  %31 = shl i16 %30, 2
  %32 = getelementptr inbounds i8, ptr %25, i16 %31
  %copyload11 = load i16, ptr %32, align 1
  %sroa_idx5 = getelementptr inbounds nuw i8, ptr %32, i16 2
  %copyload12 = load i16, ptr %sroa_idx5, align 1
  %33 = inttoptr i16 %copyload11 to ptr
  %34 = getelementptr i8, ptr %33, i16 -4
  %35 = load i16, ptr %34
  %36 = addrspacecast ptr %33 to ptr addrspace(1)
  store i16 %35, ptr %4, !tbaa !2
  %37 = getelementptr inbounds i8, ptr %4, i16 2
  store i16 %35, ptr %37, !tbaa !2
  %38 = getelementptr inbounds i8, ptr %4, i16 4
  store ptr addrspace(1) %36, ptr %38, !tbaa !2
  %39 = call cc 1005 addrspace(1) i8 @N$VCMP(ptr addrspace(1) %13, ptr addrspace(1) %7)
  %40 = icmp eq i8 %39, 0
  br i1 %40, label %b5, label %b6

b5:
  %41 = icmp eq i8 %28, 0
  br i1 %41, label %b9, label %b15

b6:
  %42 = getelementptr i8, ptr %29, i16 -4
  %43 = load i16, ptr %42
  %44 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %29, i16 1, i16 4)
  %45 = shl i16 %43, 2
  %46 = getelementptr inbounds i8, ptr %44, i16 %45
  store i16 %copyload11, ptr %46, align 1
  %sroa_idx4 = getelementptr inbounds nuw i8, ptr %46, i16 2
  store i16 %copyload12, ptr %sroa_idx4, align 1
  br label %b15

b9:
  %47 = icmp eq i16 %27, 0
  br i1 %47, label %b10, label %b11

b10:
  %48 = inttoptr i16 %27 to ptr
  call cc 1005 addrspace(1) void @N$BDRP(ptr %48)
  %49 = inttoptr i16 %26 to ptr
  call cc 1005 addrspace(1) void @N$BDRP(ptr %49)
  br label %b15

b11:
  %50 = inttoptr i16 %27 to ptr
  %51 = getelementptr i8, ptr %50, i16 -4
  %52 = load i16, ptr %51
  %53 = icmp eq i16 %52, 0
  br i1 %53, label %b10, label %54

54:
  %55 = inttoptr i16 %27 to ptr
  br label %b14

b14:
  %56 = phi ptr [ %55, %54 ], [ %60, %b14 ]
  %57 = phi i16 [ %52, %54 ], [ %59, %b14 ]
  %58 = load ptr, ptr %56
  call cc 1005 addrspace(1) void @N$BDRP(ptr %58)
  %59 = add i16 %57, -1
  %60 = getelementptr i8, ptr %56, i16 2
  %exitcond = icmp eq i16 %59, 0
  br i1 %exitcond, label %b10, label %b14

b15:
  %61 = phi ptr [ %44, %b6 ], [ %29, %b10 ], [ %29, %b5 ]
  %62 = phi i8 [ %28, %b6 ], [ 0, %b10 ], [ 0, %b5 ]
  %63 = phi i16 [ %27, %b6 ], [ %copyload12, %b10 ], [ %copyload12, %b5 ]
  %64 = phi i16 [ %26, %b6 ], [ %copyload11, %b10 ], [ %copyload11, %b5 ]
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  %65 = load ptr, ptr addrspace(5) %1
  %66 = getelementptr i8, ptr %65, i16 -4
  %67 = load i16, ptr %66
  %68 = icmp eq i16 %67, 0
  br i1 %68, label %14, label %b3

b21:
  %69 = load ptr, ptr addrspace(5) %1
  %70 = getelementptr i8, ptr %69, i16 -4
  %71 = load i16, ptr %70
  %72 = call cc 1005 addrspace(1) ptr @N$BGRW(ptr %69, i16 1, i16 4)
  store ptr %72, ptr addrspace(5) %1
  %73 = shl i16 %71, 2
  %74 = getelementptr inbounds i8, ptr %72, i16 %73
  %75 = call cc 1005 addrspace(1) i16 @N$BSHR(ptr nonnull %20, i16 1)
  %76 = shl i16 %75, 2
  %77 = getelementptr inbounds i8, ptr %20, i16 %76
  %copyload13 = load i32, ptr %77, align 1
  store i32 %copyload13, ptr %74, align 1
  %78 = getelementptr i8, ptr %20, i16 -4
  %79 = load i16, ptr %78
  %80 = icmp eq i16 %79, 0
  br i1 %80, label %b24, label %b21

b23:
  call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %20)
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  ret void

b24:
  store i16 %19, ptr addrspace(5) %0, align 1
  %81 = getelementptr inbounds nuw i8, ptr addrspace(5) %0, i16 2
  store i16 %17, ptr addrspace(5) %81, align 1
  %82 = getelementptr inbounds nuw i8, ptr addrspace(5) %0, i16 4
  store i16 %18, ptr addrspace(5) %82, align 1
  %83 = getelementptr i8, ptr %20, i16 -4
  %84 = load i16, ptr %83
  %85 = icmp eq i16 %84, 0
  br i1 %85, label %b23, label %86

86:
  br label %b27

b27:
  %87 = phi i16 [ %95, %b28 ], [ 0, %86 ]
  %88 = shl i16 %87, 2
  %89 = getelementptr inbounds i8, ptr %20, i16 %88
  %90 = getelementptr i8, ptr %89, i16 2
  %91 = load ptr, ptr %90
  %92 = icmp eq ptr %91, null
  br i1 %92, label %b28, label %b29

b28:
  call cc 1005 addrspace(1) void @N$BDRP(ptr %91)
  %93 = getelementptr inbounds i8, ptr %20, i16 %88
  %94 = load ptr, ptr %93
  call cc 1005 addrspace(1) void @N$BDRP(ptr %94)
  %95 = add nuw i16 %87, 1
  %exitcond2 = icmp eq i16 %95, %84
  br i1 %exitcond2, label %b23, label %b27

b29:
  %96 = getelementptr i8, ptr %91, i16 -4
  %97 = load i16, ptr %96
  %98 = icmp eq i16 %97, 0
  br i1 %98, label %b28, label %99

99:
  br label %b32

b32:
  %100 = phi ptr [ %91, %99 ], [ %104, %b32 ]
  %101 = phi i16 [ %97, %99 ], [ %103, %b32 ]
  %102 = load ptr, ptr %100
  call cc 1005 addrspace(1) void @N$BDRP(ptr %102)
  %103 = add i16 %101, -1
  %104 = getelementptr i8, ptr %100, i16 2
  %exitcond1 = icmp eq i16 %103, 0
  br i1 %exitcond1, label %b28, label %b32
}

define internal cc 1005 void @Desk.close(ptr addrspace(5) nocapture nofree "llrm.reads"="2:4" "llrm.writes"="2:4" %0, ptr addrspace(5) nocapture nofree "llrm.reads"="0:4" "llrm.writes"="0:4" %1) addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" {
b1:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6))
  %2 = load ptr, ptr addrspace(5) %1
  tail call cc 1005 addrspace(1) void @N$PS(ptr %2)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6))
  %3 = getelementptr i8, ptr addrspace(5) %1, i16 2
  %4 = load ptr, ptr addrspace(5) %3
  %5 = getelementptr i8, ptr %4, i16 -4
  %6 = load i16, ptr %5
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %6)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  %7 = getelementptr inbounds nuw i8, ptr addrspace(5) %0, i16 2
  %8 = load ptr, ptr addrspace(5) %7
  %9 = getelementptr i8, ptr %8, i16 -4
  %10 = load i16, ptr %9
  %11 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr %8, i16 1, i16 4)
  store ptr %11, ptr addrspace(5) %7
  %12 = shl i16 %10, 2
  %13 = getelementptr inbounds i8, ptr %11, i16 %12
  %14 = load i32, ptr addrspace(5) %1, align 2
  store i32 %14, ptr %13, align 1
  store ptr null, ptr addrspace(5) %1
  store ptr null, ptr addrspace(5) %3
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  %15 = load ptr, ptr addrspace(5) %1
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %15)
  ret void
}

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = alloca [4 x i8], align 2
  %1 = alloca [4 x i8], align 2
  %2 = alloca [6 x i8]
  %3 = alloca [4 x i8], align 2
  %4 = alloca [6 x i8]
  %5 = alloca [4 x i8], align 1
  %6 = alloca [4 x i8], align 1
  %7 = alloca [4 x i8], align 1
  %8 = alloca [4 x i8]
  store ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), ptr %8, !tbaa !2
  %9 = getelementptr inbounds nuw i8, ptr %8, i16 2
  store ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), ptr %9, !tbaa !2
  %10 = addrspacecast ptr %8 to ptr addrspace(5)
  %11 = addrspacecast ptr %7 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @Ticket.new(ptr addrspace(5) %11, i16 7, i16 7, ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6), i16 6, i16 6, ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6), i16 6, i16 6, ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  call cc 1005 addrspace(1) void @Desk.open(ptr addrspace(5) %10, ptr addrspace(5) %11)
  %12 = addrspacecast ptr %6 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @Ticket.new(ptr addrspace(5) %12, i16 5, i16 5, ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6), i16 5, i16 5, ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6), i16 5, i16 5, ptr getelementptr inbounds nuw (i8, ptr @$str10, i16 6))
  call cc 1005 addrspace(1) void @Desk.open(ptr addrspace(5) %10, ptr addrspace(5) %12)
  %13 = addrspacecast ptr %5 to ptr addrspace(5)
  call cc 1006 addrspace(1) void @Ticket.new(ptr addrspace(5) %13, i16 4, i16 4, ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6), i16 6, i16 6, ptr getelementptr inbounds nuw (i8, ptr @$str12, i16 6), i16 8, i16 8, ptr getelementptr inbounds nuw (i8, ptr @$str13, i16 6))
  call cc 1005 addrspace(1) void @Desk.open(ptr addrspace(5) %10, ptr addrspace(5) %13)
  %14 = addrspacecast ptr %4 to ptr addrspace(5)
  call cc 1005 addrspace(1) void @Desk.claim(ptr addrspace(5) %14, ptr addrspace(5) %10, ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6))
  %15 = load i8, ptr %4, !tbaa !2, !range !12
  %16 = icmp eq i8 %15, 0
  br i1 %16, label %b4, label %b3

b2:
  %17 = addrspacecast ptr %2 to ptr addrspace(5)
  call cc 1005 addrspace(1) void @Desk.claim(ptr addrspace(5) %17, ptr addrspace(5) %10, ptr getelementptr inbounds nuw (i8, ptr @$str15, i16 6))
  %18 = load i8, ptr %2, !tbaa !2, !range !12
  %19 = icmp eq i8 %18, 0
  br i1 %19, label %b20, label %b19

b3:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str14, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  br label %b2

b4:
  %20 = getelementptr inbounds nuw i8, ptr %4, i16 2
  %copyload = load ptr, ptr %20, align 1
  %21 = getelementptr inbounds nuw i8, ptr %4, i16 4
  %copyload2 = load ptr, ptr %21, align 1
  store ptr %copyload, ptr %3, align 2
  %sroa_idx1 = getelementptr inbounds nuw i8, ptr %3, i16 2
  store ptr %copyload2, ptr %sroa_idx1, align 2
  %22 = addrspacecast ptr %3 to ptr addrspace(5)
  call cc 1005 addrspace(1) void @Desk.close(ptr addrspace(5) %10, ptr addrspace(5) %22)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  br label %b2

b18:
  %23 = load ptr, ptr addrspace(5) %10
  %24 = getelementptr i8, ptr %23, i16 -4
  %25 = load i16, ptr %24
  %26 = icmp eq i16 %25, 0
  br i1 %26, label %b38, label %27

27:
  %28 = addrspacecast ptr %0 to ptr addrspace(5)
  br label %b39

b19:
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str16, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  br label %b18

b20:
  %29 = getelementptr inbounds nuw i8, ptr %2, i16 2
  %copyload4 = load ptr, ptr %29, align 1
  %30 = getelementptr inbounds nuw i8, ptr %2, i16 4
  %copyload6 = load ptr, ptr %30, align 1
  store ptr %copyload4, ptr %1, align 2
  %sroa_idx3 = getelementptr inbounds nuw i8, ptr %1, i16 2
  store ptr %copyload6, ptr %sroa_idx3, align 2
  %31 = addrspacecast ptr %1 to ptr addrspace(5)
  call cc 1005 addrspace(1) void @Desk.close(ptr addrspace(5) %10, ptr addrspace(5) %31)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  br label %b18

b38:
  tail call cc 1005 addrspace(1) void @N$PU2(i16 0)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str17, i16 6))
  %32 = getelementptr inbounds i8, ptr %8, i16 2
  %33 = load ptr, ptr %32, !tbaa !2
  %34 = getelementptr i8, ptr %33, i16 -4
  %35 = load i16, ptr %34
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %35)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str18, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  %36 = load i16, ptr %34
  %37 = icmp eq i16 %36, 0
  br i1 %37, label %b57.thread, label %38

38:
  br label %b54

b39:
  %39 = tail call cc 1005 addrspace(1) i16 @N$BSHR(ptr nonnull %23, i16 1)
  %40 = shl i16 %39, 2
  %41 = getelementptr inbounds i8, ptr %23, i16 %40
  %copyload121 = load i16, ptr %41, align 1
  %sroa_idx6 = getelementptr inbounds nuw i8, ptr %41, i16 2
  %copyload122 = load i16, ptr %sroa_idx6, align 1
  %42 = inttoptr i16 %copyload121 to ptr
  %43 = inttoptr i16 %copyload122 to ptr
  store ptr %42, ptr %0, align 2
  %44 = getelementptr inbounds i8, ptr %0, i16 2
  store ptr %43, ptr %44, align 2
  call cc 1005 addrspace(1) void @Desk.close(ptr addrspace(5) %10, ptr addrspace(5) %28)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  %45 = getelementptr i8, ptr %23, i16 -4
  %46 = load i16, ptr %45
  %47 = icmp eq i16 %46, 0
  br i1 %47, label %b38, label %b39

b54:
  %48 = phi i16 [ %52, %b54 ], [ 0, %38 ]
  %49 = shl i16 %48, 2
  %50 = getelementptr inbounds i8, ptr %33, i16 %49
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str19, i16 6))
  %51 = load ptr, ptr %50
  tail call cc 1005 addrspace(1) void @N$PS(ptr %51)
  tail call cc 1005 addrspace(1) void @N$PN()
  %52 = add nuw i16 %48, 1
  %exitcond = icmp eq i16 %52, %36
  br i1 %exitcond, label %b58, label %b54

b57:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %33)
  %53 = icmp eq ptr %23, null
  br i1 %53, label %b67, label %b68

b58:
  %54 = getelementptr i8, ptr %33, i16 -4
  %55 = load i16, ptr %54
  %56 = icmp eq i16 %55, 0
  br i1 %56, label %b57.thread, label %57

57:
  br label %b61

b57.thread:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %33)
  br label %b68

b61:
  %58 = phi i16 [ %66, %b62 ], [ 0, %57 ]
  %59 = shl i16 %58, 2
  %60 = getelementptr inbounds i8, ptr %33, i16 %59
  %61 = getelementptr i8, ptr %60, i16 2
  %62 = load ptr, ptr %61
  %63 = icmp eq ptr %62, null
  br i1 %63, label %b62, label %b63

b62:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %62)
  %64 = getelementptr inbounds i8, ptr %33, i16 %59
  %65 = load ptr, ptr %64
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %65)
  %66 = add nuw i16 %58, 1
  %exitcond2 = icmp eq i16 %66, %55
  br i1 %exitcond2, label %b57, label %b61

b63:
  %67 = getelementptr i8, ptr %62, i16 -4
  %68 = load i16, ptr %67
  %69 = icmp eq i16 %68, 0
  br i1 %69, label %b62, label %70

70:
  br label %b66

b66:
  %71 = phi ptr [ %62, %70 ], [ %75, %b66 ]
  %72 = phi i16 [ %68, %70 ], [ %74, %b66 ]
  %73 = load ptr, ptr %71
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %73)
  %74 = add i16 %72, -1
  %75 = getelementptr i8, ptr %71, i16 2
  %exitcond1 = icmp eq i16 %74, 0
  br i1 %exitcond1, label %b62, label %b66

b67:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %23)
  ret i16 0

b68:
  %76 = getelementptr i8, ptr %23, i16 -4
  %77 = load i16, ptr %76
  %78 = icmp eq i16 %77, 0
  br i1 %78, label %b67, label %79

79:
  br label %b71

b71:
  %80 = phi i16 [ %88, %b72 ], [ 0, %79 ]
  %81 = shl i16 %80, 2
  %82 = getelementptr inbounds i8, ptr %23, i16 %81
  %83 = getelementptr i8, ptr %82, i16 2
  %84 = load ptr, ptr %83
  %85 = icmp eq ptr %84, null
  br i1 %85, label %b72, label %b73

b72:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %84)
  %86 = getelementptr inbounds i8, ptr %23, i16 %81
  %87 = load ptr, ptr %86
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %87)
  %88 = add nuw i16 %80, 1
  %exitcond4 = icmp eq i16 %88, %77
  br i1 %exitcond4, label %b67, label %b71

b73:
  %89 = getelementptr i8, ptr %84, i16 -4
  %90 = load i16, ptr %89
  %91 = icmp eq i16 %90, 0
  br i1 %91, label %b72, label %92

92:
  br label %b76

b76:
  %93 = phi ptr [ %84, %92 ], [ %97, %b76 ]
  %94 = phi i16 [ %90, %92 ], [ %96, %b76 ]
  %95 = load ptr, ptr %93
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %95)
  %96 = add i16 %94, -1
  %97 = getelementptr i8, ptr %93, i16 2
  %exitcond3 = icmp eq i16 %96, 0
  br i1 %exitcond3, label %b72, label %b76
}

declare cc 1005 ptr @N$VCPY(ptr addrspace(1)) addrspace(1)

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare void @llvm.memcpy.p0.p1.i16(ptr noalias nocapture writeonly, ptr addrspace(1) noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare void @llvm.memcpy.p1.p0.i16(ptr addrspace(1) noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg) nocallback nofree nosync nounwind willreturn memory(argmem: readwrite)

declare cc 1005 i16 @N$BSHR(ptr, i16) addrspace(1)

declare cc 1005 i8 @N$VCMP(ptr addrspace(1), ptr addrspace(1)) addrspace(1) memory(read)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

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
!11 = !{i8 0, i8 2}
!12 = !{i8 0, i8 2}
