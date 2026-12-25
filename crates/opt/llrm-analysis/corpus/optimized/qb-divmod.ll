target datalayout = "e-p:16:16-p1:32:16:16:16-p2:16:16-p3:32:16:16:32-p4:32:16:16:16-i32:16-i64:16-f32:16:32-f64:16:64-f80:16-n8:16:32-S16-ni:2:3"

@"R&" = internal unnamed_addr global [1 x i32] zeroinitializer, align 4
@"CAUGHT%" = internal unnamed_addr global [1 x i16] zeroinitializer, align 2
@$string3 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string3, i16 4), [6 x i8] c"DIV1=\00" }>
@$string4 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string4, i16 4), [6 x i8] c"MOD1=\00" }>
@$string5 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string5, i16 4), [6 x i8] c"DIV2=\00" }>
@$string6 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string6, i16 4), [6 x i8] c"MOD2=\00" }>
@$string7 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string7, i16 4), [6 x i8] c"DIV3=\00" }>
@$string8 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string8, i16 4), [6 x i8] c"MOD3=\00" }>
@$string9 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string9, i16 4), [6 x i8] c"DIV4=\00" }>
@$string10 = internal constant <{ [2 x i8], ptr, [6 x i8] }> <{ [2 x i8] c"\05\00", ptr getelementptr (i8, ptr @$string10, i16 4), [6 x i8] c"MOD4=\00" }>
@$string11 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string11, i16 4), [8 x i8] c"DIVBIG=\00" }>
@$string12 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string12, i16 4), [8 x i8] c"MODBIG=\00" }>
@$string13 = internal constant <{ [2 x i8], ptr, [10 x i8] }> <{ [2 x i8] c"\09\00", ptr getelementptr (i8, ptr @$string13, i16 4), [10 x i8] c"MULSMALL=\00" }>
@$string14 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string14, i16 4), [8 x i8] c"SHDIV1=\00" }>
@$string15 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string15, i16 4), [8 x i8] c"SHMOD1=\00" }>
@$string16 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string16, i16 4), [8 x i8] c"SHDIV2=\00" }>
@$string17 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string17, i16 4), [8 x i8] c"SHMOD2=\00" }>
@$string18 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string18, i16 4), [8 x i8] c"SHDIV3=\00" }>
@$string19 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string19, i16 4), [8 x i8] c"SHMOD3=\00" }>
@$string20 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string20, i16 4), [8 x i8] c"SHDIV4=\00" }>
@$string21 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string21, i16 4), [8 x i8] c"SHMOD4=\00" }>
@$string22 = internal constant <{ [2 x i8], ptr, [8 x i8] }> <{ [2 x i8] c"\07\00", ptr getelementptr (i8, ptr @$string22, i16 4), [8 x i8] c"MULOVF=\00" }>
@$string23 = internal constant <{ [2 x i8], ptr, [4 x i8] }> <{ [2 x i8] c"\04\00", ptr getelementptr (i8, ptr @$string23, i16 4), [4 x i8] c"DONE" }>

define internal cc 1000 void @__main() addrspace(1) norecurse noinline runtimeframe "llrm-fp-eval"="x87-extended" noreturn personality ptr addrspace(1) @llrm.qb.personality {
frame:
  %site = alloca i16
  call addrspace(1) void @llrm.qb.frame(ptr nonnull %site)
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string3)
          to label %b10 unwind label %landing

b10:
  store i16 0, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 3)
          to label %b11 unwind label %landing

b11:
  %0 = phi i32 [ 7, %b10 ], [ %232, %landing ]
  %1 = phi i32 [ 2, %b10 ], [ %233, %landing ]
  %2 = phi i32 [ 7, %b10 ], [ %234, %landing ]
  %3 = phi i32 [ 7, %b10 ], [ %235, %landing ]
  %4 = phi i32 [ 2, %b10 ], [ %236, %landing ]
  %5 = phi i32 [ 2, %b10 ], [ %237, %landing ]
  %6 = phi i32 [ 7, %b10 ], [ %238, %landing ]
  %7 = phi i32 [ 2, %b10 ], [ %239, %landing ]
  %8 = phi i32 [ 7, %b10 ], [ %240, %landing ]
  %9 = phi i32 [ 7, %b10 ], [ %241, %landing ]
  %10 = phi i32 [ 2, %b10 ], [ %242, %landing ]
  %11 = phi i32 [ 2, %b10 ], [ %243, %landing ]
  %12 = phi i32 [ 7, %b10 ], [ %244, %landing ]
  %13 = phi i32 [ 2, %b10 ], [ %245, %landing ]
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string4)
          to label %249 unwind label %landing

b12:
  store i16 1, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11)
          to label %252 unwind label %landing

b17:
  %14 = phi i32 [ %1, %250 ], [ %233, %landing ]
  %15 = phi i32 [ %4, %250 ], [ %236, %landing ]
  %16 = phi i32 [ %5, %250 ], [ %237, %landing ]
  %17 = phi i32 [ %7, %250 ], [ %239, %landing ]
  %18 = phi i32 [ %10, %250 ], [ %242, %landing ]
  %19 = phi i32 [ %11, %250 ], [ %243, %landing ]
  %20 = phi i32 [ %13, %250 ], [ %245, %landing ]
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string5)
          to label %253 unwind label %landing

b19:
  store i16 2, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11)
          to label %256 unwind label %landing

b24:
  %21 = phi i32 [ -7, %254 ], [ %232, %landing ]
  %22 = phi i32 [ %14, %254 ], [ %233, %landing ]
  %23 = phi i32 [ -7, %254 ], [ %234, %landing ]
  %24 = phi i32 [ -7, %254 ], [ %235, %landing ]
  %25 = phi i32 [ %15, %254 ], [ %236, %landing ]
  %26 = phi i32 [ %16, %254 ], [ %237, %landing ]
  %27 = phi i32 [ -7, %254 ], [ %238, %landing ]
  %28 = phi i32 [ %17, %254 ], [ %239, %landing ]
  %29 = phi i32 [ -7, %254 ], [ %240, %landing ]
  %30 = phi i32 [ -7, %254 ], [ %241, %landing ]
  %31 = phi i32 [ %18, %254 ], [ %242, %landing ]
  %32 = phi i32 [ %19, %254 ], [ %243, %landing ]
  %33 = phi i32 [ -7, %254 ], [ %244, %landing ]
  %34 = phi i32 [ %19, %254 ], [ %245, %landing ]
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string6)
          to label %257 unwind label %landing

b25:
  store i16 3, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11)
          to label %260 unwind label %landing

b30:
  %35 = phi i32 [ %21, %258 ], [ %232, %landing ]
  %36 = phi i32 [ %23, %258 ], [ %234, %landing ]
  %37 = phi i32 [ %24, %258 ], [ %235, %landing ]
  %38 = phi i32 [ %27, %258 ], [ %238, %landing ]
  %39 = phi i32 [ %29, %258 ], [ %240, %landing ]
  %40 = phi i32 [ %30, %258 ], [ %241, %landing ]
  %41 = phi i32 [ %30, %258 ], [ %244, %landing ]
  store i16 4, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string7)
          to label %b36 unwind label %landing

b36:
  %42 = sdiv i32 %39, -2
  store i16 4, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %42)
          to label %b37 unwind label %landing

b37:
  %43 = phi i32 [ %35, %b36 ], [ %232, %landing ]
  %44 = phi i32 [ -2, %b36 ], [ %233, %landing ]
  %45 = phi i32 [ %36, %b36 ], [ %234, %landing ]
  %46 = phi i32 [ %37, %b36 ], [ %235, %landing ]
  %47 = phi i32 [ -2, %b36 ], [ %236, %landing ]
  %48 = phi i32 [ -2, %b36 ], [ %237, %landing ]
  %49 = phi i32 [ %38, %b36 ], [ %238, %landing ]
  %50 = phi i32 [ -2, %b36 ], [ %239, %landing ]
  %51 = phi i32 [ %39, %b36 ], [ %240, %landing ]
  %52 = phi i32 [ %39, %b36 ], [ %241, %landing ]
  %53 = phi i32 [ -2, %b36 ], [ %242, %landing ]
  %54 = phi i32 [ -2, %b36 ], [ %243, %landing ]
  %55 = phi i32 [ %39, %b36 ], [ %244, %landing ]
  %56 = phi i32 [ -2, %b36 ], [ %245, %landing ]
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string8)
          to label %261 unwind label %landing

b38:
  store i16 5, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11)
          to label %264 unwind label %landing

b43:
  %57 = phi i32 [ %44, %262 ], [ %233, %landing ]
  %58 = phi i32 [ %47, %262 ], [ %236, %landing ]
  %59 = phi i32 [ %48, %262 ], [ %237, %landing ]
  %60 = phi i32 [ %50, %262 ], [ %239, %landing ]
  %61 = phi i32 [ %50, %262 ], [ %242, %landing ]
  %62 = phi i32 [ %50, %262 ], [ %243, %landing ]
  %63 = phi i32 [ %50, %262 ], [ %245, %landing ]
  store i16 6, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string9)
          to label %265 unwind label %landing

b45:
  store i16 6, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11)
          to label %268 unwind label %landing

b50:
  %64 = phi i32 [ 7, %266 ], [ %232, %landing ]
  %65 = phi i32 [ %57, %266 ], [ %233, %landing ]
  %66 = phi i32 [ 7, %266 ], [ %234, %landing ]
  %67 = phi i32 [ 7, %266 ], [ %235, %landing ]
  %68 = phi i32 [ %58, %266 ], [ %236, %landing ]
  %69 = phi i32 [ %59, %266 ], [ %237, %landing ]
  %70 = phi i32 [ 7, %266 ], [ %238, %landing ]
  %71 = phi i32 [ %59, %266 ], [ %239, %landing ]
  %72 = phi i32 [ 7, %266 ], [ %240, %landing ]
  %73 = phi i32 [ 7, %266 ], [ %241, %landing ]
  %74 = phi i32 [ %59, %266 ], [ %242, %landing ]
  %75 = phi i32 [ %59, %266 ], [ %243, %landing ]
  %76 = phi i32 [ 7, %266 ], [ %244, %landing ]
  %77 = phi i32 [ %59, %266 ], [ %245, %landing ]
  store i16 7, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string10)
          to label %269 unwind label %landing

b51:
  store i16 7, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11)
          to label %272 unwind label %landing

b56:
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string11)
          to label %b63 unwind label %landing

b63:
  store i16 8, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 0)
          to label %b64 unwind label %landing

b64:
  %78 = phi i32 [ 305419896, %b63 ], [ %232, %landing ]
  %79 = phi i32 [ 252645135, %b63 ], [ %233, %landing ]
  %80 = phi i32 [ 305419896, %b63 ], [ %234, %landing ]
  %81 = phi i32 [ 305419896, %b63 ], [ %235, %landing ]
  %82 = phi i32 [ 252645135, %b63 ], [ %236, %landing ]
  %83 = phi i32 [ 252645135, %b63 ], [ %237, %landing ]
  %84 = phi i32 [ 305419896, %b63 ], [ %238, %landing ]
  %85 = phi i32 [ 252645135, %b63 ], [ %239, %landing ]
  %86 = phi i32 [ 305419896, %b63 ], [ %240, %landing ]
  %87 = phi i32 [ 305419896, %b63 ], [ %241, %landing ]
  %88 = phi i32 [ 252645135, %b63 ], [ %242, %landing ]
  %89 = phi i32 [ 252645135, %b63 ], [ %243, %landing ]
  %90 = phi i32 [ 305419896, %b63 ], [ %244, %landing ]
  %91 = phi i32 [ 252645135, %b63 ], [ %245, %landing ]
  store i16 9, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string12)
          to label %273 unwind label %landing

b65:
  store i16 9, ptr %site
  invoke cc 1000 addrspace(1) void @llrm.qb.B$SERR(i16 11)
          to label %276 unwind label %landing

b70:
  %92 = phi i32 [ %78, %274 ], [ %232, %landing ]
  %93 = phi i32 [ %79, %274 ], [ %233, %landing ]
  %94 = phi i32 [ %80, %274 ], [ %234, %landing ]
  %95 = phi i32 [ %80, %274 ], [ %235, %landing ]
  %96 = phi i32 [ %79, %274 ], [ %236, %landing ]
  %97 = phi i32 [ %79, %274 ], [ %237, %landing ]
  %98 = phi i32 [ %80, %274 ], [ %238, %landing ]
  %99 = phi i32 [ %79, %274 ], [ %239, %landing ]
  %100 = phi i32 [ %80, %274 ], [ %240, %landing ]
  %101 = phi i32 [ %80, %274 ], [ %241, %landing ]
  %102 = phi i32 [ %79, %274 ], [ %242, %landing ]
  %103 = phi i32 [ %79, %274 ], [ %243, %landing ]
  %104 = phi i32 [ %80, %274 ], [ %244, %landing ]
  %105 = phi i32 [ %79, %274 ], [ %245, %landing ]
  store i16 10, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string13)
          to label %277 unwind label %landing

b71:
  %106 = phi i32 [ %92, %277 ], [ %232, %landing ]
  %107 = phi i32 [ %93, %277 ], [ %233, %landing ]
  %108 = phi i32 [ %92, %277 ], [ %234, %landing ]
  %109 = phi i32 [ %92, %277 ], [ %235, %landing ]
  %110 = phi i32 [ %96, %277 ], [ %236, %landing ]
  %111 = phi i32 [ %97, %277 ], [ %237, %landing ]
  %112 = phi i32 [ %92, %277 ], [ %238, %landing ]
  %113 = phi i32 [ %99, %277 ], [ %239, %landing ]
  %114 = phi i32 [ %92, %277 ], [ %240, %landing ]
  %115 = phi i32 [ %92, %277 ], [ %241, %landing ]
  %116 = phi i32 [ %102, %277 ], [ %242, %landing ]
  %117 = phi i32 [ %103, %277 ], [ %243, %landing ]
  %118 = phi i32 [ %92, %277 ], [ %244, %landing ]
  %119 = phi i32 [ %105, %277 ], [ %245, %landing ]
  store i32 -7, ptr @"R&", align 4, !tbaa !2
  store i16 11, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string14)
          to label %279 unwind label %landing

b73:
  %120 = phi i32 [ %106, %279 ], [ %232, %landing ]
  %121 = phi i32 [ %107, %279 ], [ %233, %landing ]
  %122 = phi i32 [ %108, %279 ], [ %234, %landing ]
  %123 = phi i32 [ %109, %279 ], [ %235, %landing ]
  %124 = phi i32 [ %110, %279 ], [ %236, %landing ]
  %125 = phi i32 [ %111, %279 ], [ %237, %landing ]
  %126 = phi i32 [ %112, %279 ], [ %238, %landing ]
  %127 = phi i32 [ %113, %279 ], [ %239, %landing ]
  %128 = phi i32 [ %114, %279 ], [ %240, %landing ]
  %129 = phi i32 [ %115, %279 ], [ %241, %landing ]
  %130 = phi i32 [ %116, %279 ], [ %242, %landing ]
  %131 = phi i32 [ %117, %279 ], [ %243, %landing ]
  %132 = phi i32 [ %118, %279 ], [ %244, %landing ]
  %133 = phi i32 [ %119, %279 ], [ %245, %landing ]
  store i16 12, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string15)
          to label %282 unwind label %landing

b74:
  %134 = phi i32 [ %120, %282 ], [ %232, %landing ]
  %135 = phi i32 [ %121, %282 ], [ %233, %landing ]
  %136 = phi i32 [ %122, %282 ], [ %234, %landing ]
  %137 = phi i32 [ %123, %282 ], [ %235, %landing ]
  %138 = phi i32 [ %124, %282 ], [ %236, %landing ]
  %139 = phi i32 [ %125, %282 ], [ %237, %landing ]
  %140 = phi i32 [ %126, %282 ], [ %238, %landing ]
  %141 = phi i32 [ %127, %282 ], [ %239, %landing ]
  %142 = phi i32 [ %128, %282 ], [ %240, %landing ]
  %143 = phi i32 [ %129, %282 ], [ %241, %landing ]
  %144 = phi i32 [ %130, %282 ], [ %242, %landing ]
  %145 = phi i32 [ %131, %282 ], [ %243, %landing ]
  %146 = phi i32 [ %132, %282 ], [ %244, %landing ]
  %147 = phi i32 [ %133, %282 ], [ %245, %landing ]
  store i16 13, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string16)
          to label %285 unwind label %landing

b75:
  %148 = phi i32 [ %134, %285 ], [ %232, %landing ]
  %149 = phi i32 [ %135, %285 ], [ %233, %landing ]
  %150 = phi i32 [ %136, %285 ], [ %234, %landing ]
  %151 = phi i32 [ %137, %285 ], [ %235, %landing ]
  %152 = phi i32 [ %138, %285 ], [ %236, %landing ]
  %153 = phi i32 [ %139, %285 ], [ %237, %landing ]
  %154 = phi i32 [ %140, %285 ], [ %238, %landing ]
  %155 = phi i32 [ %141, %285 ], [ %239, %landing ]
  %156 = phi i32 [ %142, %285 ], [ %240, %landing ]
  %157 = phi i32 [ %143, %285 ], [ %241, %landing ]
  %158 = phi i32 [ %144, %285 ], [ %242, %landing ]
  %159 = phi i32 [ %145, %285 ], [ %243, %landing ]
  %160 = phi i32 [ %146, %285 ], [ %244, %landing ]
  %161 = phi i32 [ %147, %285 ], [ %245, %landing ]
  store i16 14, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string17)
          to label %288 unwind label %landing

b76:
  %162 = phi i32 [ %148, %288 ], [ %232, %landing ]
  %163 = phi i32 [ %149, %288 ], [ %233, %landing ]
  %164 = phi i32 [ %150, %288 ], [ %234, %landing ]
  %165 = phi i32 [ %151, %288 ], [ %235, %landing ]
  %166 = phi i32 [ %152, %288 ], [ %236, %landing ]
  %167 = phi i32 [ %153, %288 ], [ %237, %landing ]
  %168 = phi i32 [ %154, %288 ], [ %238, %landing ]
  %169 = phi i32 [ %155, %288 ], [ %239, %landing ]
  %170 = phi i32 [ %156, %288 ], [ %240, %landing ]
  %171 = phi i32 [ %157, %288 ], [ %241, %landing ]
  %172 = phi i32 [ %158, %288 ], [ %242, %landing ]
  %173 = phi i32 [ %159, %288 ], [ %243, %landing ]
  %174 = phi i32 [ %160, %288 ], [ %244, %landing ]
  %175 = phi i32 [ %161, %288 ], [ %245, %landing ]
  store i32 -1000000, ptr @"R&", align 4, !tbaa !2
  store i16 15, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string18)
          to label %291 unwind label %landing

b78:
  %176 = phi i32 [ %162, %291 ], [ %232, %landing ]
  %177 = phi i32 [ %163, %291 ], [ %233, %landing ]
  %178 = phi i32 [ %164, %291 ], [ %234, %landing ]
  %179 = phi i32 [ %165, %291 ], [ %235, %landing ]
  %180 = phi i32 [ %166, %291 ], [ %236, %landing ]
  %181 = phi i32 [ %167, %291 ], [ %237, %landing ]
  %182 = phi i32 [ %168, %291 ], [ %238, %landing ]
  %183 = phi i32 [ %169, %291 ], [ %239, %landing ]
  %184 = phi i32 [ %170, %291 ], [ %240, %landing ]
  %185 = phi i32 [ %171, %291 ], [ %241, %landing ]
  %186 = phi i32 [ %172, %291 ], [ %242, %landing ]
  %187 = phi i32 [ %173, %291 ], [ %243, %landing ]
  %188 = phi i32 [ %174, %291 ], [ %244, %landing ]
  %189 = phi i32 [ %175, %291 ], [ %245, %landing ]
  store i16 16, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string19)
          to label %294 unwind label %landing

b79:
  %190 = phi i32 [ %176, %294 ], [ %232, %landing ]
  %191 = phi i32 [ %177, %294 ], [ %233, %landing ]
  %192 = phi i32 [ %178, %294 ], [ %234, %landing ]
  %193 = phi i32 [ %179, %294 ], [ %235, %landing ]
  %194 = phi i32 [ %180, %294 ], [ %236, %landing ]
  %195 = phi i32 [ %181, %294 ], [ %237, %landing ]
  %196 = phi i32 [ %182, %294 ], [ %238, %landing ]
  %197 = phi i32 [ %183, %294 ], [ %239, %landing ]
  %198 = phi i32 [ %184, %294 ], [ %240, %landing ]
  %199 = phi i32 [ %185, %294 ], [ %241, %landing ]
  %200 = phi i32 [ %186, %294 ], [ %242, %landing ]
  %201 = phi i32 [ %187, %294 ], [ %243, %landing ]
  %202 = phi i32 [ %188, %294 ], [ %244, %landing ]
  %203 = phi i32 [ %189, %294 ], [ %245, %landing ]
  store i32 1000000, ptr @"R&", align 4, !tbaa !2
  store i16 17, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string20)
          to label %297 unwind label %landing

b81:
  %204 = phi i32 [ %190, %297 ], [ %232, %landing ]
  %205 = phi i32 [ %191, %297 ], [ %233, %landing ]
  %206 = phi i32 [ %192, %297 ], [ %234, %landing ]
  %207 = phi i32 [ %193, %297 ], [ %235, %landing ]
  %208 = phi i32 [ %194, %297 ], [ %236, %landing ]
  %209 = phi i32 [ %195, %297 ], [ %237, %landing ]
  %210 = phi i32 [ %196, %297 ], [ %238, %landing ]
  %211 = phi i32 [ %197, %297 ], [ %239, %landing ]
  %212 = phi i32 [ %198, %297 ], [ %240, %landing ]
  %213 = phi i32 [ %199, %297 ], [ %241, %landing ]
  %214 = phi i32 [ %200, %297 ], [ %242, %landing ]
  %215 = phi i32 [ %201, %297 ], [ %243, %landing ]
  %216 = phi i32 [ %202, %297 ], [ %244, %landing ]
  %217 = phi i32 [ %203, %297 ], [ %245, %landing ]
  store i16 18, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string21)
          to label %300 unwind label %landing

b82:
  store i16 0, ptr @"CAUGHT%", !tbaa !2
  store i32 992614664, ptr @"R&", align 4, !tbaa !2
  store i16 19, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PSSD(ptr @$string22)
          to label %303 unwind label %landing

b87:
  %218 = phi i32 [ 305419896, %303 ], [ %232, %landing ]
  %219 = phi i32 [ 252645135, %303 ], [ %233, %landing ]
  %220 = phi i32 [ 305419896, %303 ], [ %234, %landing ]
  %221 = phi i32 [ 305419896, %303 ], [ %235, %landing ]
  %222 = phi i32 [ 252645135, %303 ], [ %236, %landing ]
  %223 = phi i32 [ 252645135, %303 ], [ %237, %landing ]
  %224 = phi i32 [ 305419896, %303 ], [ %238, %landing ]
  %225 = phi i32 [ 252645135, %303 ], [ %239, %landing ]
  %226 = phi i32 [ 305419896, %303 ], [ %240, %landing ]
  %227 = phi i32 [ 305419896, %303 ], [ %241, %landing ]
  %228 = phi i32 [ 252645135, %303 ], [ %242, %landing ]
  %229 = phi i32 [ 252645135, %303 ], [ %243, %landing ]
  %230 = phi i32 [ 305419896, %303 ], [ %244, %landing ]
  %231 = phi i32 [ 252645135, %303 ], [ %245, %landing ]
  store i16 20, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PESD(ptr @$string23)
          to label %b88 unwind label %landing

b88:
  call cc 1005 addrspace(1) void @llrm.qb.B$CEND()
  unreachable

landing:
  %232 = phi i32 [ %218, %b87 ], [ 305419896, %303 ], [ 305419896, %b82 ], [ %204, %300 ], [ %204, %b81 ], [ %190, %297 ], [ %190, %b79 ], [ %176, %294 ], [ %176, %b78 ], [ %162, %291 ], [ %162, %b76 ], [ %148, %288 ], [ %148, %b75 ], [ %134, %285 ], [ %134, %b74 ], [ %120, %282 ], [ %120, %b73 ], [ %106, %279 ], [ %106, %b71 ], [ %92, %277 ], [ %92, %b70 ], [ %78, %b65 ], [ %78, %274 ], [ %78, %b64 ], [ 305419896, %b63 ], [ 305419896, %b56 ], [ %64, %b51 ], [ %64, %270 ], [ %64, %b50 ], [ 7, %b45 ], [ 7, %266 ], [ 7, %b43 ], [ %43, %b38 ], [ %43, %262 ], [ %43, %b37 ], [ %35, %b36 ], [ %35, %b30 ], [ %21, %b25 ], [ %21, %258 ], [ %21, %b24 ], [ -7, %b19 ], [ -7, %254 ], [ -7, %b17 ], [ %0, %b12 ], [ %0, %250 ], [ %0, %b11 ], [ 7, %b10 ], [ 7, %frame ]
  %233 = phi i32 [ %219, %b87 ], [ 252645135, %303 ], [ 252645135, %b82 ], [ %205, %300 ], [ %205, %b81 ], [ %191, %297 ], [ %191, %b79 ], [ %177, %294 ], [ %177, %b78 ], [ %163, %291 ], [ %163, %b76 ], [ %149, %288 ], [ %149, %b75 ], [ %135, %285 ], [ %135, %b74 ], [ %121, %282 ], [ %121, %b73 ], [ %107, %279 ], [ %107, %b71 ], [ %93, %277 ], [ %93, %b70 ], [ %79, %b65 ], [ %79, %274 ], [ %79, %b64 ], [ 252645135, %b63 ], [ 252645135, %b56 ], [ %65, %b51 ], [ %65, %270 ], [ %65, %b50 ], [ %57, %b45 ], [ %57, %266 ], [ %57, %b43 ], [ %44, %b38 ], [ %44, %262 ], [ %44, %b37 ], [ -2, %b36 ], [ -2, %b30 ], [ %22, %b25 ], [ %22, %258 ], [ %22, %b24 ], [ %14, %b19 ], [ %14, %254 ], [ %14, %b17 ], [ %1, %b12 ], [ %1, %250 ], [ %1, %b11 ], [ 2, %b10 ], [ 2, %frame ]
  %234 = phi i32 [ %220, %b87 ], [ 305419896, %303 ], [ 305419896, %b82 ], [ %206, %300 ], [ %206, %b81 ], [ %192, %297 ], [ %192, %b79 ], [ %178, %294 ], [ %178, %b78 ], [ %164, %291 ], [ %164, %b76 ], [ %150, %288 ], [ %150, %b75 ], [ %136, %285 ], [ %136, %b74 ], [ %122, %282 ], [ %122, %b73 ], [ %108, %279 ], [ %108, %b71 ], [ %92, %277 ], [ %94, %b70 ], [ 0, %b65 ], [ %80, %274 ], [ %80, %b64 ], [ 305419896, %b63 ], [ 305419896, %b56 ], [ %66, %b51 ], [ %66, %270 ], [ %66, %b50 ], [ 7, %b45 ], [ 7, %266 ], [ 7, %b43 ], [ %45, %b38 ], [ %45, %262 ], [ %45, %b37 ], [ %36, %b36 ], [ %36, %b30 ], [ %23, %b25 ], [ %23, %258 ], [ %23, %b24 ], [ -7, %b19 ], [ -7, %254 ], [ -7, %b17 ], [ %2, %b12 ], [ %2, %250 ], [ %2, %b11 ], [ 7, %b10 ], [ 7, %frame ]
  %235 = phi i32 [ %221, %b87 ], [ 305419896, %303 ], [ 305419896, %b82 ], [ %207, %300 ], [ %207, %b81 ], [ %193, %297 ], [ %193, %b79 ], [ %179, %294 ], [ %179, %b78 ], [ %165, %291 ], [ %165, %b76 ], [ %151, %288 ], [ %151, %b75 ], [ %137, %285 ], [ %137, %b74 ], [ %123, %282 ], [ %123, %b73 ], [ %109, %279 ], [ %109, %b71 ], [ %92, %277 ], [ %95, %b70 ], [ 0, %b65 ], [ %80, %274 ], [ %81, %b64 ], [ 305419896, %b63 ], [ 305419896, %b56 ], [ %67, %b51 ], [ %67, %270 ], [ %67, %b50 ], [ 7, %b45 ], [ 7, %266 ], [ 7, %b43 ], [ %46, %b38 ], [ %46, %262 ], [ %46, %b37 ], [ %37, %b36 ], [ %37, %b30 ], [ %24, %b25 ], [ %24, %258 ], [ %24, %b24 ], [ -7, %b19 ], [ -7, %254 ], [ -7, %b17 ], [ %3, %b12 ], [ %3, %250 ], [ %3, %b11 ], [ 7, %b10 ], [ 7, %frame ]
  %236 = phi i32 [ %222, %b87 ], [ 252645135, %303 ], [ 252645135, %b82 ], [ %208, %300 ], [ %208, %b81 ], [ %194, %297 ], [ %194, %b79 ], [ %180, %294 ], [ %180, %b78 ], [ %166, %291 ], [ %166, %b76 ], [ %152, %288 ], [ %152, %b75 ], [ %138, %285 ], [ %138, %b74 ], [ %124, %282 ], [ %124, %b73 ], [ %110, %279 ], [ %110, %b71 ], [ %96, %277 ], [ %96, %b70 ], [ %82, %b65 ], [ %79, %274 ], [ %82, %b64 ], [ 252645135, %b63 ], [ 252645135, %b56 ], [ 0, %b51 ], [ %68, %270 ], [ %68, %b50 ], [ %58, %b45 ], [ %58, %266 ], [ %58, %b43 ], [ %47, %b38 ], [ %47, %262 ], [ %47, %b37 ], [ -2, %b36 ], [ -2, %b30 ], [ %25, %b25 ], [ %25, %258 ], [ %25, %b24 ], [ %15, %b19 ], [ %15, %254 ], [ %15, %b17 ], [ %4, %b12 ], [ %4, %250 ], [ %4, %b11 ], [ 2, %b10 ], [ 2, %frame ]
  %237 = phi i32 [ %223, %b87 ], [ 252645135, %303 ], [ 252645135, %b82 ], [ %209, %300 ], [ %209, %b81 ], [ %195, %297 ], [ %195, %b79 ], [ %181, %294 ], [ %181, %b78 ], [ %167, %291 ], [ %167, %b76 ], [ %153, %288 ], [ %153, %b75 ], [ %139, %285 ], [ %139, %b74 ], [ %125, %282 ], [ %125, %b73 ], [ %111, %279 ], [ %111, %b71 ], [ %97, %277 ], [ %97, %b70 ], [ %83, %b65 ], [ %79, %274 ], [ %83, %b64 ], [ 252645135, %b63 ], [ 252645135, %b56 ], [ 0, %b51 ], [ %68, %270 ], [ %69, %b50 ], [ 0, %b45 ], [ %59, %266 ], [ %59, %b43 ], [ %48, %b38 ], [ %48, %262 ], [ %48, %b37 ], [ -2, %b36 ], [ -2, %b30 ], [ %26, %b25 ], [ %26, %258 ], [ %26, %b24 ], [ %16, %b19 ], [ %16, %254 ], [ %16, %b17 ], [ %5, %b12 ], [ %5, %250 ], [ %5, %b11 ], [ 2, %b10 ], [ 2, %frame ]
  %238 = phi i32 [ %224, %b87 ], [ 305419896, %303 ], [ 305419896, %b82 ], [ %210, %300 ], [ %210, %b81 ], [ %196, %297 ], [ %196, %b79 ], [ %182, %294 ], [ %182, %b78 ], [ %168, %291 ], [ %168, %b76 ], [ %154, %288 ], [ %154, %b75 ], [ %140, %285 ], [ %140, %b74 ], [ %126, %282 ], [ %126, %b73 ], [ %112, %279 ], [ %112, %b71 ], [ %92, %277 ], [ %98, %b70 ], [ 0, %b65 ], [ %80, %274 ], [ %84, %b64 ], [ 305419896, %b63 ], [ 305419896, %b56 ], [ %70, %b51 ], [ %67, %270 ], [ %70, %b50 ], [ 7, %b45 ], [ 7, %266 ], [ 7, %b43 ], [ %49, %b38 ], [ %49, %262 ], [ %49, %b37 ], [ %38, %b36 ], [ %38, %b30 ], [ %27, %b25 ], [ %27, %258 ], [ %27, %b24 ], [ -7, %b19 ], [ -7, %254 ], [ -7, %b17 ], [ %6, %b12 ], [ %6, %250 ], [ %6, %b11 ], [ 7, %b10 ], [ 7, %frame ]
  %239 = phi i32 [ %225, %b87 ], [ 252645135, %303 ], [ 252645135, %b82 ], [ %211, %300 ], [ %211, %b81 ], [ %197, %297 ], [ %197, %b79 ], [ %183, %294 ], [ %183, %b78 ], [ %169, %291 ], [ %169, %b76 ], [ %155, %288 ], [ %155, %b75 ], [ %141, %285 ], [ %141, %b74 ], [ %127, %282 ], [ %127, %b73 ], [ %113, %279 ], [ %113, %b71 ], [ %99, %277 ], [ %99, %b70 ], [ %85, %b65 ], [ %79, %274 ], [ %85, %b64 ], [ 252645135, %b63 ], [ 252645135, %b56 ], [ 0, %b51 ], [ %68, %270 ], [ %71, %b50 ], [ 0, %b45 ], [ %59, %266 ], [ %60, %b43 ], [ 0, %b38 ], [ %50, %262 ], [ %50, %b37 ], [ -2, %b36 ], [ -2, %b30 ], [ %28, %b25 ], [ %28, %258 ], [ %28, %b24 ], [ %17, %b19 ], [ %17, %254 ], [ %17, %b17 ], [ %7, %b12 ], [ %7, %250 ], [ %7, %b11 ], [ 2, %b10 ], [ 2, %frame ]
  %240 = phi i32 [ %226, %b87 ], [ 305419896, %303 ], [ 305419896, %b82 ], [ %212, %300 ], [ %212, %b81 ], [ %198, %297 ], [ %198, %b79 ], [ %184, %294 ], [ %184, %b78 ], [ %170, %291 ], [ %170, %b76 ], [ %156, %288 ], [ %156, %b75 ], [ %142, %285 ], [ %142, %b74 ], [ %128, %282 ], [ %128, %b73 ], [ %114, %279 ], [ %114, %b71 ], [ %92, %277 ], [ %100, %b70 ], [ 0, %b65 ], [ %80, %274 ], [ %86, %b64 ], [ 305419896, %b63 ], [ 305419896, %b56 ], [ %72, %b51 ], [ %67, %270 ], [ %72, %b50 ], [ 7, %b45 ], [ 7, %266 ], [ 7, %b43 ], [ %51, %b38 ], [ %49, %262 ], [ %51, %b37 ], [ %39, %b36 ], [ %39, %b30 ], [ %29, %b25 ], [ %29, %258 ], [ %29, %b24 ], [ -7, %b19 ], [ -7, %254 ], [ -7, %b17 ], [ %8, %b12 ], [ %8, %250 ], [ %8, %b11 ], [ 7, %b10 ], [ 7, %frame ]
  %241 = phi i32 [ %227, %b87 ], [ 305419896, %303 ], [ 305419896, %b82 ], [ %213, %300 ], [ %213, %b81 ], [ %199, %297 ], [ %199, %b79 ], [ %185, %294 ], [ %185, %b78 ], [ %171, %291 ], [ %171, %b76 ], [ %157, %288 ], [ %157, %b75 ], [ %143, %285 ], [ %143, %b74 ], [ %129, %282 ], [ %129, %b73 ], [ %115, %279 ], [ %115, %b71 ], [ %92, %277 ], [ %101, %b70 ], [ 0, %b65 ], [ %80, %274 ], [ %87, %b64 ], [ 305419896, %b63 ], [ 305419896, %b56 ], [ %73, %b51 ], [ %67, %270 ], [ %73, %b50 ], [ 7, %b45 ], [ 7, %266 ], [ 7, %b43 ], [ %52, %b38 ], [ %49, %262 ], [ %52, %b37 ], [ %39, %b36 ], [ %40, %b30 ], [ %30, %b25 ], [ %30, %258 ], [ %30, %b24 ], [ -7, %b19 ], [ -7, %254 ], [ -7, %b17 ], [ %9, %b12 ], [ %9, %250 ], [ %9, %b11 ], [ 7, %b10 ], [ 7, %frame ]
  %242 = phi i32 [ %228, %b87 ], [ 252645135, %303 ], [ 252645135, %b82 ], [ %214, %300 ], [ %214, %b81 ], [ %200, %297 ], [ %200, %b79 ], [ %186, %294 ], [ %186, %b78 ], [ %172, %291 ], [ %172, %b76 ], [ %158, %288 ], [ %158, %b75 ], [ %144, %285 ], [ %144, %b74 ], [ %130, %282 ], [ %130, %b73 ], [ %116, %279 ], [ %116, %b71 ], [ %102, %277 ], [ %102, %b70 ], [ %88, %b65 ], [ %79, %274 ], [ %88, %b64 ], [ 252645135, %b63 ], [ 252645135, %b56 ], [ 0, %b51 ], [ %68, %270 ], [ %74, %b50 ], [ 0, %b45 ], [ %59, %266 ], [ %61, %b43 ], [ 0, %b38 ], [ %50, %262 ], [ %53, %b37 ], [ -2, %b36 ], [ -2, %b30 ], [ 0, %b25 ], [ %31, %258 ], [ %31, %b24 ], [ %18, %b19 ], [ %18, %254 ], [ %18, %b17 ], [ %10, %b12 ], [ %10, %250 ], [ %10, %b11 ], [ 2, %b10 ], [ 2, %frame ]
  %243 = phi i32 [ %229, %b87 ], [ 252645135, %303 ], [ 252645135, %b82 ], [ %215, %300 ], [ %215, %b81 ], [ %201, %297 ], [ %201, %b79 ], [ %187, %294 ], [ %187, %b78 ], [ %173, %291 ], [ %173, %b76 ], [ %159, %288 ], [ %159, %b75 ], [ %145, %285 ], [ %145, %b74 ], [ %131, %282 ], [ %131, %b73 ], [ %117, %279 ], [ %117, %b71 ], [ %103, %277 ], [ %103, %b70 ], [ %89, %b65 ], [ %79, %274 ], [ %89, %b64 ], [ 252645135, %b63 ], [ 252645135, %b56 ], [ 0, %b51 ], [ %68, %270 ], [ %75, %b50 ], [ 0, %b45 ], [ %59, %266 ], [ %62, %b43 ], [ 0, %b38 ], [ %50, %262 ], [ %54, %b37 ], [ -2, %b36 ], [ -2, %b30 ], [ 0, %b25 ], [ %31, %258 ], [ %32, %b24 ], [ 0, %b19 ], [ %19, %254 ], [ %19, %b17 ], [ %11, %b12 ], [ %11, %250 ], [ %11, %b11 ], [ 2, %b10 ], [ 2, %frame ]
  %244 = phi i32 [ %230, %b87 ], [ 305419896, %303 ], [ 305419896, %b82 ], [ %216, %300 ], [ %216, %b81 ], [ %202, %297 ], [ %202, %b79 ], [ %188, %294 ], [ %188, %b78 ], [ %174, %291 ], [ %174, %b76 ], [ %160, %288 ], [ %160, %b75 ], [ %146, %285 ], [ %146, %b74 ], [ %132, %282 ], [ %132, %b73 ], [ %118, %279 ], [ %118, %b71 ], [ %92, %277 ], [ %104, %b70 ], [ 0, %b65 ], [ %80, %274 ], [ %90, %b64 ], [ 305419896, %b63 ], [ 305419896, %b56 ], [ %76, %b51 ], [ %67, %270 ], [ %76, %b50 ], [ 7, %b45 ], [ 7, %266 ], [ 7, %b43 ], [ %55, %b38 ], [ %49, %262 ], [ %55, %b37 ], [ %39, %b36 ], [ %41, %b30 ], [ %33, %b25 ], [ %30, %258 ], [ %33, %b24 ], [ -7, %b19 ], [ -7, %254 ], [ -7, %b17 ], [ %12, %b12 ], [ %12, %250 ], [ %12, %b11 ], [ 7, %b10 ], [ 7, %frame ]
  %245 = phi i32 [ %231, %b87 ], [ 252645135, %303 ], [ 252645135, %b82 ], [ %217, %300 ], [ %217, %b81 ], [ %203, %297 ], [ %203, %b79 ], [ %189, %294 ], [ %189, %b78 ], [ %175, %291 ], [ %175, %b76 ], [ %161, %288 ], [ %161, %b75 ], [ %147, %285 ], [ %147, %b74 ], [ %133, %282 ], [ %133, %b73 ], [ %119, %279 ], [ %119, %b71 ], [ %105, %277 ], [ %105, %b70 ], [ %91, %b65 ], [ %79, %274 ], [ %91, %b64 ], [ 252645135, %b63 ], [ 252645135, %b56 ], [ 0, %b51 ], [ %68, %270 ], [ %77, %b50 ], [ 0, %b45 ], [ %59, %266 ], [ %63, %b43 ], [ 0, %b38 ], [ %50, %262 ], [ %56, %b37 ], [ -2, %b36 ], [ -2, %b30 ], [ 0, %b25 ], [ %31, %258 ], [ %34, %b24 ], [ 0, %b19 ], [ %19, %254 ], [ %20, %b17 ], [ 0, %b12 ], [ %13, %250 ], [ %13, %b11 ], [ 2, %b10 ], [ 2, %frame ]
  %landed = landingpad { ptr, i32 }
          catch ptr null
  call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 false)
  %246 = extractvalue { ptr, i32 } %landed, 1
  %247 = trunc i32 %246 to i16
  call fastcc addrspace(1) void @__main$handler(i16 %247)
  %248 = load i16, ptr %site
  switch i16 %248, label %305 [
    i16 0, label %b11
    i16 1, label %b17
    i16 2, label %b24
    i16 3, label %b30
    i16 4, label %b37
    i16 5, label %b43
    i16 6, label %b50
    i16 7, label %b56
    i16 8, label %b64
    i16 9, label %b70
    i16 10, label %b71
    i16 11, label %b73
    i16 12, label %b74
    i16 13, label %b75
    i16 14, label %b76
    i16 15, label %b78
    i16 16, label %b79
    i16 17, label %b81
    i16 18, label %b82
    i16 19, label %b87
    i16 20, label %b88
  ]

249:
  %cond = icmp eq i32 %13, 0
  br i1 %cond, label %b12, label %250

250:
  %251 = srem i32 %12, %13
  store i16 1, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %251)
          to label %b17 unwind label %landing

252:
  unreachable

253:
  %cond1 = icmp eq i32 %19, 0
  br i1 %cond1, label %b19, label %254

254:
  %255 = sdiv i32 -7, %19
  store i16 2, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %255)
          to label %b24 unwind label %landing

256:
  unreachable

257:
  %cond2 = icmp eq i32 %31, 0
  br i1 %cond2, label %b25, label %258

258:
  %259 = srem i32 %30, %31
  store i16 3, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %259)
          to label %b30 unwind label %landing

260:
  unreachable

261:
  %cond3 = icmp eq i32 %50, 0
  br i1 %cond3, label %b38, label %262

262:
  %263 = srem i32 %49, %50
  store i16 5, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %263)
          to label %b43 unwind label %landing

264:
  unreachable

265:
  %cond4 = icmp eq i32 %59, 0
  br i1 %cond4, label %b45, label %266

266:
  %267 = sdiv i32 7, %59
  store i16 6, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %267)
          to label %b50 unwind label %landing

268:
  unreachable

269:
  %cond5 = icmp eq i32 %68, 0
  br i1 %cond5, label %b51, label %270

270:
  %271 = srem i32 %67, %68
  store i16 7, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %271)
          to label %b56 unwind label %landing

272:
  unreachable

273:
  %cond6 = icmp eq i32 %80, 0
  br i1 %cond6, label %b65, label %274

274:
  %275 = srem i32 %79, %80
  store i16 9, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %275)
          to label %b70 unwind label %landing

276:
  unreachable

277:
  %278 = mul nsw i32 %92, 3
  store i16 10, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %278)
          to label %b71 unwind label %landing

279:
  %280 = load i32, ptr @"R&", align 4, !tbaa !2
  %281 = sdiv i32 %280, 2
  store i16 11, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %281)
          to label %b73 unwind label %landing

282:
  %283 = load i32, ptr @"R&", align 4, !tbaa !2
  %284 = srem i32 %283, 2
  store i16 12, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %284)
          to label %b74 unwind label %landing

285:
  %286 = load i32, ptr @"R&", align 4, !tbaa !2
  %287 = sdiv i32 %286, 512
  store i16 13, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %287)
          to label %b75 unwind label %landing

288:
  %289 = load i32, ptr @"R&", align 4, !tbaa !2
  %290 = srem i32 %289, 512
  store i16 14, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %290)
          to label %b76 unwind label %landing

291:
  %292 = load i32, ptr @"R&", align 4, !tbaa !2
  %293 = sdiv i32 %292, 512
  store i16 15, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %293)
          to label %b78 unwind label %landing

294:
  %295 = load i32, ptr @"R&", align 4, !tbaa !2
  %296 = srem i32 %295, 512
  store i16 16, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %296)
          to label %b79 unwind label %landing

297:
  %298 = load i32, ptr @"R&", align 4, !tbaa !2
  %299 = sdiv i32 %298, 512
  store i16 17, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %299)
          to label %b81 unwind label %landing

300:
  %301 = load i32, ptr @"R&", align 4, !tbaa !2
  %302 = srem i32 %301, 512
  store i16 18, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI4(i32 %302)
          to label %b82 unwind label %landing

303:
  %304 = load i16, ptr @"CAUGHT%", !tbaa !2
  store i16 19, ptr %site
  invoke cc 1005 addrspace(1) void @llrm.qb.B$PEI2(i16 %304)
          to label %b87 unwind label %landing

305:
  unreachable
}

declare cc 1000 void @llrm.qb.B$SERR(i16) addrspace(1) noreturn

declare cc 1000 i16 @llrm.qb.B$FERR() addrspace(1) nounwind

declare cc 1005 void @llrm.qb.B$PSSD(ptr) addrspace(1)

declare cc 1005 void @llrm.qb.B$PEI4(i32) addrspace(1)

declare cc 1005 void @llrm.qb.B$PEI2(i16) addrspace(1)

declare cc 1005 void @llrm.qb.B$PESD(ptr) addrspace(1)

declare cc 1005 void @llrm.qb.B$CEND() addrspace(1) nounwind noreturn

define internal fastcc void @__main$handler(i16 %0) addrspace(1) "llrm-fp-eval"="x87-extended" nounwind norecurse personality ptr addrspace(1) @llrm.qb.personality {
entry:
  store i16 %0, ptr @"CAUGHT%", !tbaa !2
  tail call cc 1000 addrspace(1) void @llrm.qb.onerror(i1 true)
  ret void
}

declare i32 @llrm.qb.personality(...) addrspace(1)

declare cc 1000 void @llrm.qb.onerror(i1) addrspace(1) nounwind frame_bound

declare cc 1000 void @llrm.qb.frame(ptr) addrspace(1) nounwind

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
