/* A vector the register holds more lanes of (`<4 x i16>` in an xmm register of eight) carried across blocks by a phi,
   then extended: the copy to the register was an any-extend and the copy back a truncate between types of different
   lane counts, and `zext (trunc x)` folded to an any-extend of the wide register, which no instruction selects. */
#include <stdio.h>
typedef unsigned short v4h __attribute__((vector_size(8)));
typedef unsigned int v4u __attribute__((vector_size(16)));
typedef signed short s4h __attribute__((vector_size(8)));
typedef int v4i __attribute__((vector_size(16)));
__attribute__((noinline)) unsigned zero_extended(const v4h *a, int n)
{
    v4h v = *a;
    for (int i = 0; i < n; ++i) {
        v4u z = __builtin_convertvector(v, v4u) + (v4u){1, 2, 3, 4};
        v4h t = __builtin_convertvector(z, v4h);
        v4h m = __builtin_convertvector(z == 5, v4h);
        v = t & ~m;
    }
    v4u r = __builtin_convertvector(v, v4u);
    return r[0] + 10 * r[1] + 100 * r[2] + 1000 * r[3];
}
__attribute__((noinline)) int sign_extended(const s4h *a, const s4h *b, int n)
{
    s4h v = *a;
    for (int i = 0; i < n; ++i) {
        v4i s = __builtin_convertvector(v, v4i);
        v = __builtin_convertvector(s - 7, s4h) ^ *b;
    }
    v4i r = __builtin_convertvector(v, v4i);
    return r[0] + 10 * r[1] + 100 * r[2] + 1000 * r[3];
}
int main(void)
{
    v4h a = {1, 2, 3, 65535};
    s4h b = {5, -6, 7, -8}, c = {-1, 2, -3, 4};
    printf("%u %u %u\n", zero_extended(&a, 0), zero_extended(&a, 1), zero_extended(&a, 4));
    printf("%d %d %d\n", sign_extended(&c, &b, 0), sign_extended(&c, &b, 1), sign_extended(&c, &b, 3));
    return 0;
}
