target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32"

%union.anon = type { i32 }

@V = global [1024 x [2 x i32]] zeroinitializer, align 4

define i32 @six_then_convert(i32 noundef %n) nounwind "frame-pointer"="non-leaf-no-reserve" "no-builtins" "no-trapping-math"="true" "stack-protector-buffer-size"="8" "target-cpu"="generic" "target-features"="+fp-armv8,+neon,+outline-atomics,+v8a,-fmv" memory(read, argmem: none, inaccessiblemem: none) nofree nosync norecurse {
entry:
  %0 = icmp sgt i32 %n, 0
  br i1 %0, label %1, label %for.cond.cleanup

1:
  %wide.trip.count = zext nneg i32 %n to i64
  br label %for.body

2:
  %3 = phi i32 [ %24, %for.body ]
  br label %for.cond.cleanup

for.cond.cleanup:
  %acc.0.lcssa = phi i32 [ 0, %entry ], [ %3, %2 ]
  ret i32 %acc.0.lcssa

for.body:
  %4 = phi i64 [ 0, %1 ], [ %25, %for.body ]
  %5 = phi i32 [ %24, %for.body ], [ 0, %1 ]
  %6 = getelementptr inbounds nuw [8 x i8], ptr @V, i64 %4
  %7 = load i32, ptr %6, align 4, !tbaa !15
  %8 = getelementptr inbounds nuw i8, ptr %6, i64 4
  %9 = load float, ptr %8, align 4, !tbaa !15
  %10 = bitcast i32 %7 to float
  %cmp5 = fcmp ogt float %9, %10
  %conv = zext i1 %cmp5 to i32
  %cmp6 = fcmp oeq float %9, %10
  %11 = select i1 %cmp6, i32 2, i32 0
  %cmp8 = fcmp olt float %9, %10
  %12 = select i1 %cmp8, i32 4, i32 0
  %cmp12 = fcmp une float %9, %10
  %13 = select i1 %cmp12, i32 8, i32 0
  %cmp16 = fcmp oge float %9, %10
  %14 = select i1 %cmp16, i32 16, i32 0
  %cmp20 = fcmp ole float %9, %10
  %15 = select i1 %cmp20, i32 32, i32 0
  %16 = and i32 %7, 2139095040
  %17 = icmp samesign ult i32 %16, 1317011456
  %conv27 = fptosi float %10 to i32
  %18 = select i1 %17, i32 %conv27, i32 0
  %19 = add i32 %5, %conv
  %add24 = add i32 %19, %11
  %20 = add i32 %add24, %12
  %21 = add i32 %20, %13
  %22 = add i32 %21, %14
  %23 = add i32 %22, %15
  %24 = add i32 %23, %18
  %25 = add nuw nsw i64 %4, 1
  %exitcond = icmp eq i64 %25, %wide.trip.count
  br i1 %exitcond, label %2, label %for.body, !llvm.loop !19
}

declare void @llvm.lifetime.start.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

declare void @llvm.lifetime.end.p0(i64 immarg, ptr nocapture) nocallback nofree nosync nounwind willreturn memory(argmem: write)

!llvm.module.flags = !{!0, !1, !2, !3, !4, !5, !6, !7, !8}
!llvm.ident = !{!9}
!llvm.errno.tbaa = !{!10}

!0 = !{i32 1, !"ptrauth-elf-got", i32 0}
!1 = !{i32 1, !"ptrauth-init-fini", i32 0}
!2 = !{i32 1, !"ptrauth-init-fini-address-discrimination", i32 0}
!3 = !{i32 1, !"ptrauth-sign-personality", i32 0}
!4 = !{i32 1, !"aarch64-elf-pauthabi-platform", i32 268435458}
!5 = !{i32 1, !"aarch64-elf-pauthabi-version", i32 0}
!6 = !{i32 8, !"PIC Level", i32 2}
!7 = !{i32 7, !"PIE Level", i32 2}
!8 = !{i32 7, !"frame-pointer", i32 4}
!9 = !{!"clang version 24.0.0git (https://github.com/llvm/llvm-project.git d1106deb71cc81016406a1917d0508d2df296266)"}
!10 = !{!11, !12, i64 0}
!11 = !{!"__libc_errno", !12, i64 0}
!12 = !{!"int", !13, i64 0}
!13 = !{!"omnipotent char", !14, i64 0}
!14 = !{!"Simple C/C++ TBAA"}
!15 = !{!12, !12, i64 0}
!16 = !{!13, !13, i64 0}
!17 = !{!18, !18, i64 0}
!18 = !{!"float", !13, i64 0}
!19 = distinct !{!19, !20}
!20 = !{!"llvm.loop.mustprogress"}
