#include "struct_returns.h"
static long sys3(long n,long a,long b,long c){register long d0 __asm__("d0")=n,d1 __asm__("d1")=a,d2 __asm__("d2")=b,d3 __asm__("d3")=c;__asm__ volatile("trap #0":"+d"(d0):"d"(d1),"d"(d2),"d"(d3):"memory");return d0;}
static int sumc(int x, int n) { int s = 0; for (int i = 0; i < n; i++) s += (signed char)(x + i); return s; }
/* the failing line is the exit code: 0 is all right */
int main(void) {
    int x = 17;
    if (use1(x) != x) return 1;
    if (use2(x) != x) return 2;
    if (use3(x) != sumc(x, 3)) return 3;
    if (use4(x) != x) return 4;
    if (use5(x) != sumc(x, 5)) return 5;
    if (use6(x) != 3 * x + 3) return 6;
    if (use8(x) != 2 * x + 1) return 8;
    if (use12(x) != 3 * x + 3) return 12;
    if (use16(x) != 4 * x + 6) return 16;
    if (usef(x) != x) return 20;
    if (useu(x) != x) return 21;
    if (usebig(x) != sumc(x, 40)) return 22;
    if (usecf(x) != 2 * x + 1) return 23;
    return 0;
}
void _start(void) { int r = main(); sys3(1, r, 0, 0); for (;;); }
