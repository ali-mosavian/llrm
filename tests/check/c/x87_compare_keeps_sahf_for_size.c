// RUN: llrm-cc %s --target=x86_32-wat -mabi=sysv -march=i486 {-O1 | -Os} -S -o /dev/stdout
// DEVIATE X87-FCMP-AH is not made for size: `test ah, mask` is 2 bytes longer than `sahf`. x86-32 prices -O1 by clocks
// (DEVIATE SPEED-O1, #9860), so there it is made.
// CHECK-LABEL: _f proc
// CHECK: fnstsw ax
// CHECK-NEXT[-O1]: test ah, 65
// CHECK-NEXT[-Os]: sahf
double f(double a, double b) { return a > b ? a : b; }
