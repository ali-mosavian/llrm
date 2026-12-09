// RUN: llrm-cc %s --target=x86_32-wat -mabi=sysv -march=i486 -Os -S -o /dev/stdout
// `sum += blk[i][i]` keeps a counter and a pointer, as the pin: m32 searches the uses in one order (LU14 dropped, #11060).
// CHECK-LABEL: _diag proc
// CHECK: inc e{{..}}
// CHECK-NEXT: add e{{..}}, 36
// CHECK-NEXT: cmp e{{..}}, 8
// CHECK-NEXT: jne
int blk[8][8];
long diag(long sum)
{
    int i;
    for (i = 0; i < 8; ++i) sum += blk[i][i];
    return sum;
}
