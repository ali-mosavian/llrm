#include <stdio.h>
typedef unsigned u2 __attribute__((vector_size(8)));
typedef double d2 __attribute__((vector_size(16)));

__attribute__((noinline)) d2 conv(const u2 *x) { return __builtin_convertvector(*x, d2); }

int main(void)
{
    unsigned v[] = {0u, 1u, 0x7fffffffu, 0x80000000u, 0xffffffffu, 123456789u};
    for (int i = 0; i < 6; i++)
        for (int j = 0; j < 6; j++) {
            u2 x = {v[i], v[j]};
            d2 r = conv(&x);
            printf("%.1f %.1f\n", r[0], r[1]);
        }
    return 0;
}
