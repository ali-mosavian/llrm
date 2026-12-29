target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@$arguments$1 = internal global [2 x i8] zeroinitializer
@$string4 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string4, i16 4), [2 x i8] c"U\00" }>
@$string5 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string5, i16 4), [2 x i8] c"S\00" }>
@$string6 = internal constant <{ [2 x i8], ptr, [2 x i8] }> <{ [2 x i8] c"\01\00", ptr getelementptr (i8, ptr @$string6, i16 4), [2 x i8] c"T\00" }>

define internal cc 1005 void @__main() addrspace(1) norecurse "llrm-fp-eval"="x87-extended" noreturn {
b1:
  store i16 3, ptr @$arguments$1, !tbaa !2
  tail call cc 1000 addrspace(1) void @PROBE(ptr @$arguments$1)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable
}

define cc 1000 void @KEEP(ptr dereferenceable(4) nonnull noundef nocapture nofree readnone %0) addrspace(1) mustprogress "llrm-fp-eval"="x87-extended" memory(none) willreturn nounwind nofree nosync norecurse {
b1:
  ret void
}

define cc 1000 void @PROBE(ptr dereferenceable(2) nonnull noundef nocapture nofree readonly "llrm.reads"="0:2" "llrm.writes"="" %0) addrspace(1) "llrm-fp-eval"="x87-extended" norecurse {
b1:
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string4)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 0)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 0)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 0)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 0)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 0)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 0)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 0)
  %1 = load i16, ptr %0
  %2 = icmp slt i16 %1, 1
  br i1 %2, label %b6, label %3

3:
  %4 = sub i16 0, %1
  %5 = zext i16 %4 to i32
  br label %b5

b5:
  %6 = phi i16 [ 2, %3 ], [ %160, %b5 ]
  %7 = phi i16 [ 3, %3 ], [ %159, %b5 ]
  %8 = phi i16 [ 4, %3 ], [ %158, %b5 ]
  %9 = phi i16 [ 5, %3 ], [ %157, %b5 ]
  %10 = phi i16 [ 6, %3 ], [ %156, %b5 ]
  %11 = phi i16 [ 7, %3 ], [ %155, %b5 ]
  %12 = phi i16 [ 8, %3 ], [ %154, %b5 ]
  %13 = phi i16 [ 9, %3 ], [ %153, %b5 ]
  %14 = phi i16 [ 10, %3 ], [ %152, %b5 ]
  %15 = phi i16 [ 11, %3 ], [ %151, %b5 ]
  %16 = phi i16 [ 12, %3 ], [ %150, %b5 ]
  %17 = phi i16 [ 13, %3 ], [ %149, %b5 ]
  %18 = phi i32 [ 1, %3 ], [ %147, %b5 ]
  %19 = phi i32 [ %106, %b5 ], [ 0, %3 ]
  %20 = phi i32 [ %103, %b5 ], [ 0, %3 ]
  %21 = phi i32 [ %100, %b5 ], [ 0, %3 ]
  %22 = phi i32 [ %97, %b5 ], [ 0, %3 ]
  %23 = phi i32 [ %94, %b5 ], [ 0, %3 ]
  %24 = phi i32 [ %91, %b5 ], [ 0, %3 ]
  %25 = phi i32 [ %88, %b5 ], [ 0, %3 ]
  %26 = phi i32 [ %85, %b5 ], [ 0, %3 ]
  %27 = phi i32 [ %82, %b5 ], [ 0, %3 ]
  %28 = phi i32 [ %79, %b5 ], [ 0, %3 ]
  %29 = phi i32 [ %76, %b5 ], [ 0, %3 ]
  %30 = phi i32 [ %73, %b5 ], [ 0, %3 ]
  %31 = phi i32 [ %145, %b5 ], [ 0, %3 ]
  %32 = phi i32 [ %144, %b5 ], [ 0, %3 ]
  %33 = phi i32 [ %143, %b5 ], [ 0, %3 ]
  %34 = phi i32 [ %142, %b5 ], [ 0, %3 ]
  %35 = phi i32 [ %141, %b5 ], [ 0, %3 ]
  %36 = phi i32 [ %140, %b5 ], [ 0, %3 ]
  %37 = phi i32 [ %139, %b5 ], [ 0, %3 ]
  %38 = phi i32 [ %138, %b5 ], [ 0, %3 ]
  %39 = phi i32 [ %137, %b5 ], [ 0, %3 ]
  %40 = phi i32 [ %136, %b5 ], [ 0, %3 ]
  %41 = phi i32 [ %135, %b5 ], [ 0, %3 ]
  %42 = phi i32 [ %134, %b5 ], [ 0, %3 ]
  %43 = phi i32 [ %133, %b5 ], [ 0, %3 ]
  %44 = phi i32 [ %132, %b5 ], [ 0, %3 ]
  %45 = phi i32 [ %131, %b5 ], [ 0, %3 ]
  %46 = phi i32 [ %130, %b5 ], [ 0, %3 ]
  %47 = phi i32 [ %129, %b5 ], [ 0, %3 ]
  %48 = phi i32 [ %128, %b5 ], [ 0, %3 ]
  %49 = phi i32 [ %127, %b5 ], [ 0, %3 ]
  %50 = phi i32 [ %126, %b5 ], [ 0, %3 ]
  %51 = phi i32 [ %125, %b5 ], [ 0, %3 ]
  %52 = phi i32 [ %124, %b5 ], [ 0, %3 ]
  %53 = phi i32 [ %123, %b5 ], [ 0, %3 ]
  %54 = phi i32 [ %122, %b5 ], [ 0, %3 ]
  %55 = phi i32 [ %121, %b5 ], [ 0, %3 ]
  %56 = phi i32 [ %120, %b5 ], [ 0, %3 ]
  %57 = phi i32 [ %119, %b5 ], [ 0, %3 ]
  %58 = phi i32 [ %118, %b5 ], [ 0, %3 ]
  %59 = phi i32 [ %117, %b5 ], [ 0, %3 ]
  %60 = phi i32 [ %116, %b5 ], [ 0, %3 ]
  %61 = phi i32 [ %115, %b5 ], [ 0, %3 ]
  %62 = phi i32 [ %114, %b5 ], [ 0, %3 ]
  %63 = phi i32 [ %113, %b5 ], [ 0, %3 ]
  %64 = phi i32 [ %146, %b5 ], [ 0, %3 ]
  %65 = phi i32 [ %112, %b5 ], [ 0, %3 ]
  %66 = phi i32 [ %111, %b5 ], [ 0, %3 ]
  %67 = phi i32 [ %110, %b5 ], [ 0, %3 ]
  %68 = phi i32 [ %109, %b5 ], [ 0, %3 ]
  %69 = phi i32 [ %108, %b5 ], [ 0, %3 ]
  %70 = phi i32 [ %107, %b5 ], [ 0, %3 ]
  %71 = sext i16 %6 to i32
  %72 = add i32 %30, %70
  %73 = add i32 %72, %71
  %74 = sext i16 %7 to i32
  %75 = add i32 %69, %74
  %76 = add i32 %75, %29
  %77 = sext i16 %8 to i32
  %78 = add i32 %68, %77
  %79 = add i32 %78, %28
  %80 = sext i16 %9 to i32
  %81 = add i32 %67, %80
  %82 = add i32 %81, %27
  %83 = sext i16 %10 to i32
  %84 = add i32 %66, %83
  %85 = add i32 %84, %26
  %86 = sext i16 %11 to i32
  %87 = add i32 %65, %86
  %88 = add i32 %87, %25
  %89 = sext i16 %12 to i32
  %90 = add i32 %63, %89
  %91 = add i32 %90, %24
  %92 = sext i16 %13 to i32
  %93 = add i32 %62, %92
  %94 = add i32 %93, %23
  %95 = sext i16 %14 to i32
  %96 = add i32 %61, %95
  %97 = add i32 %96, %22
  %98 = sext i16 %15 to i32
  %99 = add i32 %60, %98
  %100 = add i32 %99, %21
  %101 = sext i16 %16 to i32
  %102 = add i32 %59, %101
  %103 = add i32 %102, %20
  %104 = sext i16 %17 to i32
  %105 = add i32 %58, %104
  %106 = add i32 %105, %19
  %107 = add i32 %70, %18
  %108 = add i32 %107, %69
  %109 = add i32 %108, %68
  %110 = add i32 %109, %67
  %111 = add i32 %110, %66
  %112 = add i32 %111, %65
  %113 = add i32 %112, %63
  %114 = add i32 %113, %62
  %115 = add i32 %114, %61
  %116 = add i32 %115, %60
  %117 = add i32 %116, %59
  %118 = add i32 %117, %58
  %119 = add i32 %118, %57
  %120 = add i32 %119, %56
  %121 = add i32 %120, %55
  %122 = add i32 %121, %54
  %123 = add i32 %122, %53
  %124 = add i32 %123, %52
  %125 = add i32 %124, %51
  %126 = add i32 %125, %50
  %127 = add i32 %126, %49
  %128 = add i32 %127, %48
  %129 = add i32 %128, %47
  %130 = add i32 %129, %46
  %131 = add i32 %130, %45
  %132 = add i32 %131, %44
  %133 = add i32 %132, %43
  %134 = add i32 %133, %42
  %135 = add i32 %134, %41
  %136 = add i32 %135, %40
  %137 = add i32 %136, %39
  %138 = add i32 %137, %38
  %139 = add i32 %138, %37
  %140 = add i32 %139, %36
  %141 = add i32 %140, %35
  %142 = add i32 %141, %34
  %143 = add i32 %142, %33
  %144 = add i32 %143, %32
  %145 = add i32 %144, %31
  %146 = add i32 %145, %64
  %147 = add nuw nsw i32 %18, 1
  %148 = add i32 %5, %147
  %tmp = trunc i32 %148 to i16
  %149 = add i16 %17, 13
  %150 = add i16 %16, 12
  %151 = add i16 %15, 11
  %152 = add i16 %14, 10
  %153 = add i16 %13, 9
  %154 = add i16 %12, 8
  %155 = add i16 %11, 7
  %156 = add i16 %10, 6
  %157 = add i16 %9, 5
  %158 = add i16 %8, 4
  %159 = add i16 %7, 3
  %160 = add i16 %6, 2
  %161 = icmp eq i16 %tmp, 1
  br i1 %161, label %b6, label %b5

b6:
  %162 = phi i32 [ 0, %b1 ], [ %106, %b5 ]
  %163 = phi i32 [ 0, %b1 ], [ %103, %b5 ]
  %164 = phi i32 [ 0, %b1 ], [ %100, %b5 ]
  %165 = phi i32 [ 0, %b1 ], [ %97, %b5 ]
  %166 = phi i32 [ 0, %b1 ], [ %94, %b5 ]
  %167 = phi i32 [ 0, %b1 ], [ %91, %b5 ]
  %168 = phi i32 [ 0, %b1 ], [ %88, %b5 ]
  %169 = phi i32 [ 0, %b1 ], [ %85, %b5 ]
  %170 = phi i32 [ 0, %b1 ], [ %82, %b5 ]
  %171 = phi i32 [ 0, %b1 ], [ %79, %b5 ]
  %172 = phi i32 [ 0, %b1 ], [ %76, %b5 ]
  %173 = phi i32 [ 0, %b1 ], [ %73, %b5 ]
  %174 = phi i32 [ 0, %b1 ], [ %145, %b5 ]
  %175 = phi i32 [ 0, %b1 ], [ %144, %b5 ]
  %176 = phi i32 [ 0, %b1 ], [ %143, %b5 ]
  %177 = phi i32 [ 0, %b1 ], [ %142, %b5 ]
  %178 = phi i32 [ 0, %b1 ], [ %141, %b5 ]
  %179 = phi i32 [ 0, %b1 ], [ %140, %b5 ]
  %180 = phi i32 [ 0, %b1 ], [ %139, %b5 ]
  %181 = phi i32 [ 0, %b1 ], [ %138, %b5 ]
  %182 = phi i32 [ 0, %b1 ], [ %137, %b5 ]
  %183 = phi i32 [ 0, %b1 ], [ %136, %b5 ]
  %184 = phi i32 [ 0, %b1 ], [ %135, %b5 ]
  %185 = phi i32 [ 0, %b1 ], [ %134, %b5 ]
  %186 = phi i32 [ 0, %b1 ], [ %133, %b5 ]
  %187 = phi i32 [ 0, %b1 ], [ %132, %b5 ]
  %188 = phi i32 [ 0, %b1 ], [ %131, %b5 ]
  %189 = phi i32 [ 0, %b1 ], [ %130, %b5 ]
  %190 = phi i32 [ 0, %b1 ], [ %129, %b5 ]
  %191 = phi i32 [ 0, %b1 ], [ %128, %b5 ]
  %192 = phi i32 [ 0, %b1 ], [ %127, %b5 ]
  %193 = phi i32 [ 0, %b1 ], [ %126, %b5 ]
  %194 = phi i32 [ 0, %b1 ], [ %125, %b5 ]
  %195 = phi i32 [ 0, %b1 ], [ %124, %b5 ]
  %196 = phi i32 [ 0, %b1 ], [ %123, %b5 ]
  %197 = phi i32 [ 0, %b1 ], [ %122, %b5 ]
  %198 = phi i32 [ 0, %b1 ], [ %121, %b5 ]
  %199 = phi i32 [ 0, %b1 ], [ %120, %b5 ]
  %200 = phi i32 [ 0, %b1 ], [ %119, %b5 ]
  %201 = phi i32 [ 0, %b1 ], [ %118, %b5 ]
  %202 = phi i32 [ 0, %b1 ], [ %117, %b5 ]
  %203 = phi i32 [ 0, %b1 ], [ %116, %b5 ]
  %204 = phi i32 [ 0, %b1 ], [ %115, %b5 ]
  %205 = phi i32 [ 0, %b1 ], [ %114, %b5 ]
  %206 = phi i32 [ 0, %b1 ], [ %113, %b5 ]
  %207 = phi i32 [ 0, %b1 ], [ %146, %b5 ]
  %208 = phi i32 [ 0, %b1 ], [ %112, %b5 ]
  %209 = phi i32 [ 0, %b1 ], [ %111, %b5 ]
  %210 = phi i32 [ 0, %b1 ], [ %110, %b5 ]
  %211 = phi i32 [ 0, %b1 ], [ %109, %b5 ]
  %212 = phi i32 [ 0, %b1 ], [ %108, %b5 ]
  %213 = phi i32 [ 0, %b1 ], [ %107, %b5 ]
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string5)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 %213)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 %212)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 %211)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 %210)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 %209)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSI4(i32 %208)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %207)
  %214 = add i32 %212, %213
  %215 = add i32 %214, %211
  %216 = add i32 %215, %210
  %217 = add i32 %216, %209
  %218 = add i32 %217, %208
  %219 = add i32 %218, %207
  %220 = add i32 %219, %206
  %221 = add i32 %220, %205
  %222 = add i32 %221, %204
  %223 = add i32 %222, %203
  %224 = add i32 %223, %202
  %225 = add i32 %224, %201
  %226 = add i32 %225, %200
  %227 = add i32 %226, %199
  %228 = add i32 %227, %198
  %229 = add i32 %228, %197
  %230 = add i32 %229, %196
  %231 = add i32 %230, %195
  %232 = add i32 %231, %194
  %233 = add i32 %232, %193
  %234 = add i32 %233, %192
  %235 = add i32 %234, %191
  %236 = add i32 %235, %190
  %237 = add i32 %236, %189
  %238 = add i32 %237, %188
  %239 = add i32 %238, %187
  %240 = add i32 %239, %186
  %241 = add i32 %240, %185
  %242 = add i32 %241, %184
  %243 = add i32 %242, %183
  %244 = add i32 %243, %182
  %245 = add i32 %244, %181
  %246 = add i32 %245, %180
  %247 = add i32 %246, %179
  %248 = add i32 %247, %178
  %249 = add i32 %248, %177
  %250 = add i32 %249, %176
  %251 = add i32 %250, %175
  %252 = add i32 %251, %174
  %253 = add i32 %252, %173
  %254 = add i32 %253, %172
  %255 = add i32 %254, %171
  %256 = add i32 %255, %170
  %257 = add i32 %256, %169
  %258 = add i32 %257, %168
  %259 = add i32 %258, %167
  %260 = add i32 %259, %166
  %261 = add i32 %260, %165
  %262 = add i32 %261, %164
  %263 = add i32 %262, %163
  %264 = add i32 %263, %162
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string6)
  tail call cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %264)
  ret void
}

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nocallback nounwind noreturn

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PSI4(i32) addrspace(1) nocallback

declare cc 1005 void @llrm.qb.B$PEI4(i32) addrspace(1) nocallback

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
