target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$str1 = internal constant [7 x i8] c"\08\00\00\00\00\00\00"
@$str2 = internal constant [11 x i8] c"\08\00\04\00\04\00rope\00"
@$str3 = internal constant [11 x i8] c"\08\00\04\00\04\00lamp\00"
@$str4 = internal constant [8 x i8] c"\08\00\01\00\01\00s\00"
@$str5 = internal constant [14 x i8] c"\08\00\07\00\07\00torch x\00"
@$str6 = internal constant [15 x i8] c"\08\00\08\00\08\00 kinds, \00"
@$str7 = internal constant [16 x i8] c"\08\00\09\00\09\00 in stock\00"
@$str8 = internal constant [9 x i8] c"\08\00\02\00\02\00  \00"
@$str9 = internal constant [9 x i8] c"\08\00\02\00\02\00: \00"
@$str10 = internal constant [14 x i8] c"\08\00\07\00\07\00popped \00"
@$str11 = internal constant [9 x i8] c"\08\00\02\00\02\00, \00"
@$str12 = internal constant [12 x i8] c"\08\00\05\00\05\00 left\00"
@$str13 = internal constant [12 x i8] c"\08\00\05\00\05\00north\00"
@$str14 = internal constant [11 x i8] c"\08\00\04\00\04\00east\00"
@$str15 = internal constant [12 x i8] c"\08\00\05\00\05\00south\00"
@$str16 = internal constant [9 x i8] c"\08\00\02\00\02\00up\00"
@$str17 = internal constant [8 x i8] c"\08\00\01\00\01\00 \00"

define cc 1005 i16 @main() addrspace(1) nearcode runtimeframe "llrm-fp-eval"="x87-extended" llrm-end-biased {
b1:
  %0 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 1, i16 4)
  store ptr getelementptr inbounds nuw (i8, ptr @$str2, i16 6), ptr %0
  %1 = getelementptr i8, ptr %0, i16 2
  store i16 3, ptr %1
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  %2 = tail call cc 1005 addrspace(1) ptr @N$TCAT(ptr getelementptr inbounds nuw (i8, ptr @$str3, i16 6), ptr getelementptr inbounds nuw (i8, ptr @$str4, i16 6))
  %3 = getelementptr i8, ptr %0, i16 -4
  %4 = load i16, ptr %3
  %5 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr %0, i16 1, i16 4)
  %6 = shl i16 %4, 2
  %7 = getelementptr inbounds i8, ptr %5, i16 %6
  store ptr %2, ptr %7
  %8 = getelementptr i8, ptr %7, i16 2
  store i16 2, ptr %8
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  tail call cc 1005 addrspace(1) void @N$PBEG()
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str5, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 4)
  %9 = tail call cc 1005 addrspace(1) ptr @N$PEND()
  %10 = getelementptr i8, ptr %5, i16 -4
  %11 = load i16, ptr %10
  %12 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr %5, i16 1, i16 4)
  %13 = shl i16 %11, 2
  %14 = getelementptr inbounds i8, ptr %12, i16 %13
  store ptr %9, ptr %14
  %15 = getelementptr i8, ptr %14, i16 2
  store i16 1, ptr %15
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  %16 = getelementptr i8, ptr %12, i16 -4
  %17 = load i16, ptr %16
  %18 = icmp eq i16 %17, 0
  br i1 %18, label %29, label %19

19:
  %20 = getelementptr i8, ptr %12, i16 2
  br label %21

21:
  %22 = phi ptr [ %20, %19 ], [ %28, %21 ]
  %23 = phi i16 [ %17, %19 ], [ %27, %21 ]
  %24 = phi i16 [ %26, %21 ], [ 0, %19 ]
  %25 = load i16, ptr %22
  %26 = add i16 %25, %24
  %27 = add i16 %23, -1
  %28 = getelementptr i8, ptr %22, i16 4
  %exitcond = icmp eq i16 %27, 0
  br i1 %exitcond, label %29, label %21

29:
  %30 = phi i16 [ 0, %b1 ], [ %26, %21 ]
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %17)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str6, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %30)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str7, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  %31 = getelementptr i8, ptr %12, i16 -4
  %32 = load i16, ptr %31
  %33 = icmp eq i16 %32, 0
  br i1 %33, label %b9, label %34

34:
  %35 = getelementptr i8, ptr %12, i16 2
  br label %b3

b3:
  %36 = phi ptr [ %35, %34 ], [ %42, %b3 ]
  %37 = phi i16 [ %32, %34 ], [ %41, %b3 ]
  %38 = getelementptr i8, ptr %36, i16 -2
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str8, i16 6))
  %39 = load ptr, ptr %38
  tail call cc 1005 addrspace(1) void @N$PS(ptr %39)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str9, i16 6))
  %40 = load i16, ptr %36
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %40)
  tail call cc 1005 addrspace(1) void @N$PN()
  %41 = add i16 %37, -1
  %42 = getelementptr i8, ptr %36, i16 4
  %exitcond1 = icmp eq i16 %41, 0
  br i1 %exitcond1, label %b5, label %b3

b5:
  %43 = getelementptr i8, ptr %12, i16 -4
  %44 = load i16, ptr %43
  %45 = icmp eq i16 %44, 0
  br i1 %45, label %b9, label %46

46:
  %47 = getelementptr i8, ptr %12, i16 2
  br label %b7

b7:
  %48 = phi ptr [ %47, %46 ], [ %58, %b7 ]
  %49 = phi i16 [ %44, %46 ], [ %57, %b7 ]
  %50 = phi ptr [ %53, %b7 ], [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %46 ]
  %51 = getelementptr i8, ptr %50, i16 -4
  %52 = load i16, ptr %51
  %53 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr nonnull %50, i16 1, i16 2)
  %54 = shl i16 %52, 1
  %55 = getelementptr inbounds i8, ptr %53, i16 %54
  %56 = load i16, ptr %48
  store i16 %56, ptr %55
  %57 = add i16 %49, -1
  %58 = getelementptr i8, ptr %48, i16 4
  %exitcond2 = icmp eq i16 %57, 0
  br i1 %exitcond2, label %b9, label %b7

b9:
  %59 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %b5 ], [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %29 ], [ %53, %b7 ]
  %60 = getelementptr i8, ptr %59, i16 -4
  %61 = load i16, ptr %60
  %62 = icmp eq i16 %61, 0
  br i1 %62, label %b13, label %63

63:
  br label %b11

b11:
  %64 = phi ptr [ %59, %63 ], [ %75, %b11 ]
  %65 = phi i16 [ %61, %63 ], [ %74, %b11 ]
  %66 = phi ptr [ %69, %b11 ], [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %63 ]
  %67 = getelementptr i8, ptr %66, i16 -4
  %68 = load i16, ptr %67
  %69 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr nonnull %66, i16 1, i16 2)
  %70 = shl i16 %68, 1
  %71 = getelementptr inbounds i8, ptr %69, i16 %70
  %72 = load i16, ptr %64
  %73 = shl i16 %72, 1
  store i16 %73, ptr %71
  %74 = add i16 %65, -1
  %75 = getelementptr i8, ptr %64, i16 2
  %exitcond3 = icmp eq i16 %74, 0
  br i1 %exitcond3, label %b13, label %b11

b13:
  %76 = phi ptr [ getelementptr inbounds nuw (i8, ptr @$str1, i16 6), %b9 ], [ %69, %b11 ]
  %77 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 2, i16 2)
  br label %b16

b15:
  %78 = getelementptr i8, ptr %77, i16 -4
  %79 = load i16, ptr %78
  %80 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr nonnull %77, i16 1, i16 2)
  %81 = getelementptr i8, ptr %76, i16 -4
  %82 = load i16, ptr %81
  %83 = icmp eq i16 %82, 0
  br i1 %83, label %b17, label %b18, !prof !11

b16:
  %84 = phi i16 [ 0, %b13 ], [ 1, %b16 ]
  %85 = shl nuw nsw i16 %84, 1
  %86 = getelementptr inbounds nuw i8, ptr %77, i16 %85
  store i16 7, ptr %86
  %87 = icmp eq i16 %84, 0
  br i1 %87, label %b16, label %b15

b17:
  tail call cc 1005 addrspace(1) void @N$EBND()
  unreachable

b18:
  %88 = shl i16 %79, 1
  %89 = getelementptr inbounds i8, ptr %80, i16 %88
  %90 = load i16, ptr %76
  store i16 %90, ptr %89
  %91 = tail call cc 1005 addrspace(1) i16 @N$BSHR(ptr %80, i16 1)
  %92 = shl i16 %91, 1
  %93 = getelementptr inbounds i8, ptr %80, i16 %92
  %94 = load i16, ptr %93
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str10, i16 6))
  tail call cc 1005 addrspace(1) void @N$PI2(i16 %94)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str11, i16 6))
  %95 = getelementptr i8, ptr %80, i16 -4
  %96 = load i16, ptr %95
  tail call cc 1005 addrspace(1) void @N$PU2(i16 %96)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str12, i16 6))
  tail call cc 1005 addrspace(1) void @N$PN()
  %97 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr getelementptr inbounds nuw (i8, ptr @$str1, i16 6), i16 2, i16 2)
  store ptr getelementptr inbounds nuw (i8, ptr @$str13, i16 6), ptr %97
  %98 = getelementptr inbounds nuw i8, ptr %97, i16 2
  store ptr getelementptr inbounds nuw (i8, ptr @$str14, i16 6), ptr %98
  %99 = tail call cc 1005 addrspace(1) ptr @N$BCLN(ptr %97, i16 2)
  %100 = getelementptr i8, ptr %99, i16 -4
  %101 = load i16, ptr %100
  %102 = icmp eq i16 %101, 0
  br i1 %102, label %b20, label %103

103:
  br label %b21

104:
  %105 = getelementptr i8, ptr %99, i16 -4
  %106 = load i16, ptr %105
  %107 = shl i16 %106, 1
  br label %b20

b20:
  %108 = phi i16 [ %107, %104 ], [ 0, %b18 ]
  %109 = tail call cc 1005 addrspace(1) ptr @N$BGRW(ptr nonnull %99, i16 1, i16 2)
  %110 = getelementptr inbounds i8, ptr %109, i16 %108
  store ptr getelementptr inbounds nuw (i8, ptr @$str15, i16 6), ptr %110
  %111 = getelementptr i8, ptr %109, i16 -4
  %112 = load i16, ptr %111
  %113 = icmp eq i16 %112, 0
  br i1 %113, label %b17, label %b22, !prof !12

b21:
  %114 = phi ptr [ %99, %103 ], [ %119, %b21 ]
  %115 = phi i16 [ %101, %103 ], [ %118, %b21 ]
  %116 = load ptr, ptr %114
  %117 = tail call cc 1005 addrspace(1) ptr @N$BCLN(ptr %116, i16 1)
  store ptr %117, ptr %114
  %118 = add i16 %115, -1
  %119 = getelementptr i8, ptr %114, i16 2
  %exitcond4 = icmp eq i16 %118, 0
  br i1 %exitcond4, label %104, label %b21

b22:
  %120 = load ptr, ptr %109
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %120)
  store ptr getelementptr inbounds nuw (i8, ptr @$str16, i16 6), ptr %109
  %121 = getelementptr i8, ptr %97, i16 -4
  %122 = load i16, ptr %121
  %123 = icmp eq i16 %122, 0
  br i1 %123, label %b17, label %b23, !prof !13

b23:
  %124 = load ptr, ptr %97
  tail call cc 1005 addrspace(1) void @N$PS(ptr %124)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str17, i16 6))
  %125 = getelementptr i8, ptr %109, i16 -4
  %126 = load i16, ptr %125
  %127 = icmp eq i16 %126, 0
  br i1 %127, label %b17, label %b24, !prof !14

b24:
  %128 = load ptr, ptr %109
  tail call cc 1005 addrspace(1) void @N$PS(ptr %128)
  tail call cc 1005 addrspace(1) void @N$PS(ptr getelementptr inbounds nuw (i8, ptr @$str17, i16 6))
  %129 = getelementptr i8, ptr %109, i16 -4
  %130 = load i16, ptr %129
  %131 = icmp ugt i16 %130, 2
  br i1 %131, label %b27, label %b17, !prof !10

b27:
  %132 = getelementptr inbounds nuw i8, ptr %109, i16 4
  %133 = load ptr, ptr %132
  tail call cc 1005 addrspace(1) void @N$PS(ptr %133)
  tail call cc 1005 addrspace(1) void @N$PN()
  %134 = getelementptr i8, ptr %109, i16 -4
  %135 = load i16, ptr %134
  %136 = icmp eq i16 %135, 0
  br i1 %136, label %b32, label %137

137:
  br label %b30

b30:
  %138 = phi ptr [ %109, %137 ], [ %142, %b30 ]
  %139 = phi i16 [ %135, %137 ], [ %141, %b30 ]
  %140 = load ptr, ptr %138
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %140)
  %141 = add i16 %139, -1
  %142 = getelementptr i8, ptr %138, i16 2
  %exitcond5 = icmp eq i16 %141, 0
  br i1 %exitcond5, label %b32, label %b30

b32:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %109)
  %143 = getelementptr i8, ptr %97, i16 -4
  %144 = load i16, ptr %143
  %145 = icmp eq i16 %144, 0
  br i1 %145, label %b37, label %146

146:
  br label %b35

b35:
  %147 = phi ptr [ %97, %146 ], [ %151, %b35 ]
  %148 = phi i16 [ %144, %146 ], [ %150, %b35 ]
  %149 = load ptr, ptr %147
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %149)
  %150 = add i16 %148, -1
  %151 = getelementptr i8, ptr %147, i16 2
  %exitcond6 = icmp eq i16 %150, 0
  br i1 %exitcond6, label %b37, label %b35

b36:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %12)
  ret i16 0

b37:
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %97)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %80)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %76)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr nonnull %59)
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr null)
  %152 = getelementptr i8, ptr %12, i16 -4
  %153 = load i16, ptr %152
  %154 = icmp eq i16 %153, 0
  br i1 %154, label %b36, label %155

155:
  br label %b40

b40:
  %156 = phi ptr [ %12, %155 ], [ %160, %b40 ]
  %157 = phi i16 [ %153, %155 ], [ %159, %b40 ]
  %158 = load ptr, ptr %156
  tail call cc 1005 addrspace(1) void @N$BDRP(ptr %158)
  %159 = add i16 %157, -1
  %160 = getelementptr i8, ptr %156, i16 4
  %exitcond7 = icmp eq i16 %159, 0
  br i1 %exitcond7, label %b36, label %b40
}

declare cc 1005 ptr @N$BGRW(ptr, i16, i16) addrspace(1)

declare cc 1005 void @N$BDRP(ptr) addrspace(1)

declare cc 1005 ptr @N$TCAT(ptr, ptr) addrspace(1)

declare cc 1005 void @N$PBEG() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PS(ptr) addrspace(1)

declare cc 1005 void @N$PI2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 ptr @N$PEND() addrspace(1)

declare cc 1005 void @N$PU2(i16) addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$PN() addrspace(1) memory(inaccessiblemem: readwrite)

declare cc 1005 void @N$EBND() addrspace(1) noreturn memory(inaccessiblemem: readwrite)

declare cc 1005 i16 @N$BSHR(ptr, i16) addrspace(1)

declare cc 1005 ptr @N$BCLN(ptr, i16) addrspace(1)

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
!11 = !{!"branch_weights", i32 1, i32 1048575}
!12 = !{!"branch_weights", i32 1, i32 1048575}
!13 = !{!"branch_weights", i32 1, i32 1048575}
!14 = !{!"branch_weights", i32 1, i32 1048575}
