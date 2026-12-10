// RUN: llrm-cc %s -m32 -mabi=sysv -march=i486 -O2 --isel=dag -S -o /dev/stdout
// A byte load widened for an add is the pin's `movzx` (ZL1 not made on m32, #11311).
// CHECK-LABEL: {{_?total_?(@0)?}} proc
// CHECK: movzx e{{[a-d]}}x, byte ptr
// CHECK-NOT: mov {{[a-d]l}}, byte ptr
// CHECK: {{_?total_?(@0)?}} endp
unsigned char b[64];
int total(void) { int i, s = 0; for (i = 0; i < 64; i++) s += b[i]; return s; }
