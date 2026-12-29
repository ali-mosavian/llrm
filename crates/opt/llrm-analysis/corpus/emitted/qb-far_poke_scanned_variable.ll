target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$data = internal global [8 x i8] zeroinitializer
@$qb$statementTable = internal constant [0 x i8] zeroinitializer
@"Z%" = internal global [1 x i16] zeroinitializer, align 1
@"W%" = internal global [1 x i16] zeroinitializer, align 1
@"ROUND%" = internal global [1 x i16] zeroinitializer, align 1
@"HI%" = internal global [1 x i16] zeroinitializer, align 1
@"LO%" = internal global [1 x i16] zeroinitializer, align 1
@"BSE%" = internal global [1 x i16] zeroinitializer, align 1
@"SG%" = internal global [1 x i16] zeroinitializer, align 1
@b$seg = external global [2 x i8]
@"FOUND%" = internal global [1 x i16] zeroinitializer, align 1
@"O%" = internal global [1 x i16] zeroinitializer, align 1

define internal cc 1000 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" {
b1:
  store i16 1, ptr @"W%", !tbaa !2
  store i16 1, ptr @"ROUND%", !tbaa !2
  store i16 3, ptr @$data, !tbaa !2
  %0 = getelementptr i8, ptr @$data, i16 2
  store i16 1, ptr %0, !tbaa !2
  br label %b2

b2:
  %1 = getelementptr i8, ptr @$data, i16 2
  %2 = load i16, ptr %1, !tbaa !2
  %3 = icmp sge i16 %2, 0
  br i1 %3, label %b3, label %b4

b3:
  %4 = load i16, ptr @"ROUND%", !tbaa !2
  %5 = load i16, ptr @$data, !tbaa !2
  %6 = icmp sle i16 %4, %5
  br i1 %6, label %b5, label %b6

b4:
  %7 = load i16, ptr @"ROUND%", !tbaa !2
  %8 = load i16, ptr @$data, !tbaa !2
  %9 = icmp sge i16 %7, %8
  br i1 %9, label %b5, label %b6

b5:
  %10 = load i16, ptr @"ROUND%", !tbaa !2
  %11 = mul i16 257, %10
  %12 = add i16 21000, %11
  store i16 %12, ptr @"Z%", !tbaa !2
  %13 = load i16, ptr @"Z%", !tbaa !2
  %14 = sdiv i16 %13, 256
  store i16 %14, ptr @"HI%", !tbaa !2
  %15 = load i16, ptr @"Z%", !tbaa !2
  %16 = and i16 %15, 255
  store i16 %16, ptr @"LO%", !tbaa !2
  %17 = addrspacecast ptr @"W%" to ptr addrspace(1)
  %18 = ptrtoint ptr addrspace(1) %17 to i16
  %19 = sub i16 %18, 1024
  store i16 %19, ptr @"BSE%", !tbaa !2
  %20 = load i16, ptr @"BSE%", !tbaa !2
  %21 = icmp slt i16 %20, 0
  br i1 %21, label %b7, label %b8

b6:
  %22 = load i16, ptr @"Z%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %22)
  ret void

b7:
  store i16 0, ptr @"BSE%", !tbaa !2
  br label %b9

b8:
  br label %b9

b9:
  %23 = addrspacecast ptr @"W%" to ptr addrspace(1)
  %24 = addrspacecast ptr addrspace(1) %23 to ptr addrspace(2)
  %25 = ptrtoint ptr addrspace(2) %24 to i16
  %26 = add i16 %25, 0
  store i16 %26, ptr @"SG%", !tbaa !2
  %27 = load i16, ptr @"SG%", !tbaa !2
  store i16 %27, ptr @b$seg, !tbaa !2
  store i16 -1, ptr @"FOUND%", !tbaa !2
  %28 = load i16, ptr @"BSE%", !tbaa !2
  store i16 %28, ptr @"O%", !tbaa !2
  %29 = load i16, ptr @"BSE%", !tbaa !2
  %30 = add i16 %29, 2048
  %31 = getelementptr i8, ptr @$data, i16 4
  store i16 %30, ptr %31, !tbaa !2
  %32 = getelementptr i8, ptr @$data, i16 6
  store i16 1, ptr %32, !tbaa !2
  br label %b10

b10:
  %33 = getelementptr i8, ptr @$data, i16 6
  %34 = load i16, ptr %33, !tbaa !2
  %35 = icmp sge i16 %34, 0
  br i1 %35, label %b11, label %b12

b11:
  %36 = load i16, ptr @"O%", !tbaa !2
  %37 = getelementptr i8, ptr @$data, i16 4
  %38 = load i16, ptr %37, !tbaa !2
  %39 = icmp sle i16 %36, %38
  br i1 %39, label %b13, label %b14

b12:
  %40 = load i16, ptr @"O%", !tbaa !2
  %41 = getelementptr i8, ptr @$data, i16 4
  %42 = load i16, ptr %41, !tbaa !2
  %43 = icmp sge i16 %40, %42
  br i1 %43, label %b13, label %b14

b13:
  %44 = load i16, ptr @"O%", !tbaa !2
  %45 = load i16, ptr @b$seg, !tbaa !2
  %46 = inttoptr i16 %45 to ptr addrspace(2)
  %47 = addrspacecast ptr addrspace(2) %46 to ptr addrspace(1)
  %48 = getelementptr i8, ptr addrspace(1) %47, i16 %44
  %49 = load volatile i8, ptr addrspace(1) %48
  %50 = zext i8 %49 to i16
  %51 = load i16, ptr @"LO%", !tbaa !2
  %52 = icmp eq i16 %50, %51
  %53 = sext i1 %52 to i16
  %54 = load i16, ptr @"O%", !tbaa !2
  %55 = add i16 %54, 1
  %56 = load i16, ptr @b$seg, !tbaa !2
  %57 = inttoptr i16 %56 to ptr addrspace(2)
  %58 = addrspacecast ptr addrspace(2) %57 to ptr addrspace(1)
  %59 = getelementptr i8, ptr addrspace(1) %58, i16 %55
  %60 = load volatile i8, ptr addrspace(1) %59
  %61 = zext i8 %60 to i16
  %62 = load i16, ptr @"HI%", !tbaa !2
  %63 = icmp eq i16 %61, %62
  %64 = sext i1 %63 to i16
  %65 = and i16 %53, %64
  %66 = icmp ne i16 %65, 0
  br i1 %66, label %b15, label %b16

b14:
  %67 = load i16, ptr @"FOUND%", !tbaa !2
  %68 = icmp sge i16 %67, 0
  br i1 %68, label %b19, label %b20

b15:
  %69 = load i16, ptr @"O%", !tbaa !2
  store i16 %69, ptr @"FOUND%", !tbaa !2
  br label %b14

b16:
  br label %b17

b17:
  %70 = load i16, ptr @"O%", !tbaa !2
  %71 = getelementptr i8, ptr @$data, i16 6
  %72 = load i16, ptr %71, !tbaa !2
  %73 = add nsw i16 %70, %72
  store i16 %73, ptr @"O%", !tbaa !2
  br label %b10

b19:
  %74 = load i16, ptr @"FOUND%", !tbaa !2
  %75 = load i16, ptr @"ROUND%", !tbaa !2
  %76 = add i16 99, %75
  %77 = trunc i16 %76 to i8
  %78 = load i16, ptr @b$seg, !tbaa !2
  %79 = inttoptr i16 %78 to ptr addrspace(2)
  %80 = addrspacecast ptr addrspace(2) %79 to ptr addrspace(1)
  %81 = getelementptr i8, ptr addrspace(1) %80, i16 %74
  store volatile i8 %77, ptr addrspace(1) %81
  %82 = load i16, ptr @"FOUND%", !tbaa !2
  %83 = add i16 %82, 1
  %84 = load i16, ptr @b$seg, !tbaa !2
  %85 = inttoptr i16 %84 to ptr addrspace(2)
  %86 = addrspacecast ptr addrspace(2) %85 to ptr addrspace(1)
  %87 = getelementptr i8, ptr addrspace(1) %86, i16 %83
  store volatile i8 0, ptr addrspace(1) %87
  br label %b21

b20:
  br label %b21

b21:
  call cc 1000 addrspace(1) void @llrm.qb.B$DSG0()
  %88 = load i16, ptr @"ROUND%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PSI2(i16 %88)
  %89 = load i16, ptr @"FOUND%", !tbaa !2
  %90 = icmp sge i16 %89, 0
  %91 = sext i1 %90 to i16
  call cc 1000 addrspace(1) void @llrm.qb.B$PSI2(i16 %91)
  %92 = load i16, ptr @"Z%", !tbaa !2
  call cc 1000 addrspace(1) void @llrm.qb.B$PEI2(i16 %92)
  %93 = load i16, ptr @"ROUND%", !tbaa !2
  %94 = getelementptr i8, ptr @$data, i16 2
  %95 = load i16, ptr %94, !tbaa !2
  %96 = add nsw i16 %93, %95
  store i16 %96, ptr @"ROUND%", !tbaa !2
  br label %b2
}

declare cc 1000 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1000 void @llrm.qb.B$DSG0() addrspace(1)

declare cc 1000 void @llrm.qb.B$PSI2(i16) addrspace(1)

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
