/* Population count, bit reversal and absolute value of vectors. SSE2 has no
   vector form of them, so each lane is done as a scalar; a vector narrower or wider than a register is widened or split
   first. */
#include <stdio.h>
typedef signed char v16b __attribute__((vector_size(16)));
typedef short v8h __attribute__((vector_size(16)));
typedef int v4i __attribute__((vector_size(16)));
typedef long long v2l __attribute__((vector_size(16)));
typedef signed char v8b __attribute__((vector_size(8)));
typedef short v4h __attribute__((vector_size(8)));
typedef int v2i __attribute__((vector_size(8)));
typedef int v8i __attribute__((vector_size(32)));

#define OPS(T)                                                                                                    \
    __attribute__((noinline)) void popcnt_##T(T *r, const T *a) { *r = __builtin_elementwise_popcount(*a); }     \
    __attribute__((noinline)) void bitrev_##T(T *r, const T *a) { *r = __builtin_elementwise_bitreverse(*a); }   \
    __attribute__((noinline)) void abs_##T(T *r, const T *a) { *r = __builtin_elementwise_abs(*a); }
OPS(v16b)
OPS(v8h)
OPS(v4i)
OPS(v2l)
OPS(v8b)
OPS(v4h)
OPS(v2i)
OPS(v8i)

#define SHOW(T, vals)                                                                                            \
    {                                                                                                            \
        T a = {vals}, r;                                                                                         \
        int n = sizeof a / sizeof a[0];                                                                          \
        popcnt_##T(&r, &a);                                                                                      \
        printf(#T " popcnt");                                                                                    \
        for (int i = 0; i < n; i++) printf(" %lld", (long long)((__typeof__(a[0]) *)&r)[i]);                     \
        bitrev_##T(&r, &a);                                                                                      \
        printf("\n" #T " bitrev");                                                                               \
        for (int i = 0; i < n; i++) printf(" %lld", (long long)((__typeof__(a[0]) *)&r)[i]);                     \
        abs_##T(&r, &a);                                                                                         \
        printf("\n" #T " abs");                                                                                  \
        for (int i = 0; i < n; i++) printf(" %lld", (long long)((__typeof__(a[0]) *)&r)[i]);                     \
        printf("\n");                                                                                            \
    }
#define L(...) __VA_ARGS__
int main(void)
{
    SHOW(v16b, L(1, -2, 3, 0, 127, -128, 64, -1, 5, 6, 7, 8, 9, 10, -11, 12))
    SHOW(v8h, L(1, -2, 300, 0, 32767, -32768, 64, -1))
    SHOW(v4i, L(1, -2, 100000, 0))
    SHOW(v2l, L(1, -5000000000LL))
    SHOW(v8b, L(1, -2, 3, 0, 127, -128, 64, -1))
    SHOW(v4h, L(1, -2, 300, 0))
    SHOW(v2i, L(7, -9))
    SHOW(v8i, L(1, -2, 3, 0, 1 << 30, -1, 255, 65536))
    return 0;
}
