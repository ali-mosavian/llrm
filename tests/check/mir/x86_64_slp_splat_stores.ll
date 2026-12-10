; RUN: llrm-llc -Os -S -o /dev/stdout %s
; Eight adjacent stores of one value are a broadcast and one vector store, as the pin. The SLP tree was
; dropped for its gathered value, and integer lanes had no price: copy_runs -Os was 658 B, the pin 529.
target datalayout = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
target triple = "x86_64-unknown-linux-gnu"

@t = global [9 x i16] zeroinitializer, align 16

define void @smear() {
  %x = load i16, ptr @t, align 16
  store i16 %x, ptr getelementptr (i8, ptr @t, i64 2), align 2
  store i16 %x, ptr getelementptr (i8, ptr @t, i64 4), align 4
  store i16 %x, ptr getelementptr (i8, ptr @t, i64 6), align 2
  store i16 %x, ptr getelementptr (i8, ptr @t, i64 8), align 8
  store i16 %x, ptr getelementptr (i8, ptr @t, i64 10), align 2
  store i16 %x, ptr getelementptr (i8, ptr @t, i64 12), align 4
  store i16 %x, ptr getelementptr (i8, ptr @t, i64 14), align 2
  store i16 %x, ptr getelementptr (i8, ptr @t, i64 16), align 16
  ret void
}

; CHECK-LABEL: smear proc
; CHECK: pshuflw
; CHECK-NOT: mov word ptr
; CHECK: movups xmmword ptr t+2
; CHECK: ret
