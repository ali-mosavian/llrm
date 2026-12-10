// RUN: llrm-cc %s --target=x86_32-wat -mabi=sysv -march=i486 -O2 -S -o /dev/stdout
// DEVIATE X87-FCMP-AH (-O2, -O3). One flag reader after an x87 compare reads the status word: `test ah, mask` is 1 clock
// on a 486, `sahf` 2 (x_ld_abs: 256 sahf, +239 clk against gcc, which tests ah). `==` reads the word as a value (DEVIATE X87-STATUS, #9921).
// CHECK-LABEL: _f proc
// CHECK: fnstsw ax
// CHECK-NEXT: test ah, 65
// CHECK-NEXT: je
// CHECK-NOT: sahf
// CHECK-LABEL: _g proc
// CHECK: fnstsw ax
// CHECK-NEXT: test ah, 1
// CHECK-NEXT: sete cl
// CHECK-NOT: sahf
// CHECK-LABEL: _h proc
// CHECK: fnstsw ax
// CHECK-NOT: sahf
// CHECK: and e{{..}}, 17664
// CHECK: cmp e{{..}}, 16384
double f(double a, double b) { return a > b ? a : b; }
int g(double a, double b) { return a >= b; }
int h(double a, double b) { return a == b; }
