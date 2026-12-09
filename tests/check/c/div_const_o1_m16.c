// RUN: llrm-cc %s -mabi=regparm3 -m16 {-O1 | -Os} -S -o /dev/stdout
// A long remainder by a constant. -O1 prices a byte as -O2 does (SPEED-O1,
// clocks decide), so it is the reciprocal multiply, as the pin has it. -Os
// keeps the `idiv`: the multiply is ~30 B in real mode (66 prefix per 32-bit
// op), and recmany's three `% 5/3/7` made 394 B against bcc's 191.
long r(long a) { return a % 5; }
// CHECK-LABEL: _r@3 proc
// CHECK-NOT[-O1]: idiv
// CHECK[-O1]: imul
// CHECK[-Os]: idiv ecx
// CHECK-NOT[-Os]: imul
// CHECK: _r@3 endp
