/* The product of two zero-extended 32-bit lanes is one `pmuludq` a pair of lanes: the high halves of the
   `punpckl/h(x, 0)` operands are known zero (the pin: `computeKnownBitsForTargetNode` of the shuffle). */
#include <stdio.h>
void f(unsigned long *o, const unsigned *a) {
    for (int i = 0; i < 1024; i++) { unsigned long x = a[i]; o[i] = x * x; }
}
int main(void) {
    static unsigned a[1024];
    static unsigned long o[1024];
    unsigned long long h = 1469598103934665603ULL;
    for (int i = 0; i < 1024; i++) a[i] = (unsigned)(i * 2654435761u) ^ (i % 7 == 0 ? 0xFFFFFFFFu : 0);
    f(o, a);
    for (int i = 0; i < 1024; i++) h = (h ^ o[i]) * 1099511628211ULL;
    printf("%llu\n", h);
    return 0;
}
