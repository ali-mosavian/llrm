// RUN: llrm-cc %s -m16 -O1 -march=i386 -S -o /dev/stdout
// -O1 prices a byte as -O2 does (SPEED-O1, #10006), where `test ah, mask` for `sahf` is a tie at m16's rate (2 bytes for
// 1 clock), so `sahf` stays, as the pin has it.
// CHECK-LABEL: f{{.*}} proc
// CHECK: fnstsw ax
// CHECK-NEXT: sahf
// CHECK-NOT: test ah
double f(double a, double b) { return a > b ? a : b; }
