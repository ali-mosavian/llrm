/* Saturating addition and subtraction of vectors. SSE2 has `paddusb`, `paddsb`, `psubusb`, `psubsb` and the word forms;
   the other types are `expandAddSubSat`, and a vector narrower or wider than a register is widened or split first. */
#include <stdio.h>
typedef signed char v16b __attribute__((vector_size(16)));
typedef unsigned char v16bu __attribute__((vector_size(16)));
typedef short v8h __attribute__((vector_size(16)));
typedef unsigned short v8hu __attribute__((vector_size(16)));
typedef int v4i __attribute__((vector_size(16)));
typedef unsigned v4u __attribute__((vector_size(16)));
typedef signed char v8b __attribute__((vector_size(8)));
typedef unsigned char v8bu __attribute__((vector_size(8)));
typedef short v4h __attribute__((vector_size(8)));
typedef unsigned short v4hu __attribute__((vector_size(8)));
typedef int v2i __attribute__((vector_size(8)));
typedef unsigned v2u __attribute__((vector_size(8)));
typedef int v8i __attribute__((vector_size(32)));
typedef unsigned short v16hu __attribute__((vector_size(32)));

#define OPS(T)                                                                                                    \
    __attribute__((noinline)) void addsat_##T(T *r, const T *a, const T *b) { *r = __builtin_elementwise_add_sat(*a, *b); } \
    __attribute__((noinline)) void subsat_##T(T *r, const T *a, const T *b) { *r = __builtin_elementwise_sub_sat(*a, *b); }
OPS(v16b)
OPS(v16bu)
OPS(v8h)
OPS(v8hu)
OPS(v4i)
OPS(v4u)
OPS(v8b)
OPS(v8bu)
OPS(v4h)
OPS(v4hu)
OPS(v2i)
OPS(v2u)
OPS(v8i)
OPS(v16hu)

#define SHOW(T, A, B)                                                                                            \
    {                                                                                                            \
        T a = {A}, b = {B}, r;                                                                                   \
        int n = sizeof a / sizeof a[0];                                                                          \
        addsat_##T(&r, &a, &b);                                                                                     \
        printf(#T " addsat");                                                                                       \
        for (int i = 0; i < n; i++) printf(" %lld", (long long)((__typeof__(a[0]) *)&r)[i]);                     \
        subsat_##T(&r, &a, &b);                                                                                     \
        printf("\n" #T " subsat");                                                                                  \
        for (int i = 0; i < n; i++) printf(" %lld", (long long)((__typeof__(a[0]) *)&r)[i]);                     \
        printf("\n");                                                                                            \
    }
#define L(...) __VA_ARGS__
int main(void)
{
    SHOW(v16b, L(100, -100, 3, 0, 127, -128, 64, -1, 5, 6, 7, 8, 9, 10, -11, 12),
         L(100, -100, 3, 1, -128, 127, -64, 1, 5, 7, 6, -8, 9, -10, 11, 12))
    SHOW(v16bu, L(1, 200, 3, 0, 127, 128, 64, 255, 5, 6, 7, 8, 9, 10, 250, 12),
         L(255, 2, 3, 1, 128, 127, 70, 1, 5, 7, 6, 8, 9, 190, 11, 12))
    SHOW(v8h, L(30000, -30000, 300, 0, 32767, -32768, 64, -1), L(30000, -30000, 300, 1, -32768, 32767, -64, 1))
    SHOW(v8hu, L(1, 60000, 300, 0, 32767, 32768, 64, 65535), L(65535, 2, 300, 1, 32768, 32767, 70, 1))
    SHOW(v4i, L(2000000000, -2000000000, 100000, 0), L(2000000000, -2000000000, 100000, -7))
    SHOW(v4u, L(1, 4000000000u, 100000, 0), L(4000000000u, 2, 100000, 7))
    SHOW(v8b, L(100, -100, 3, 0, 127, -128, 64, -1), L(100, -100, 3, 1, -128, 127, -64, 1))
    SHOW(v8bu, L(1, 200, 3, 0, 127, 128, 64, 255), L(255, 2, 3, 1, 128, 127, 70, 1))
    SHOW(v4h, L(30000, -30000, 300, 0), L(30000, -30000, 300, 1))
    SHOW(v4hu, L(1, 60000, 300, 0), L(65535, 2, 300, 1))
    SHOW(v2i, L(2000000000, -2000000000), L(2000000000, -2000000000))
    SHOW(v2u, L(7, 4000000000u), L(4000000000u, 9))
    SHOW(v8i, L(1, -2, 3, 0, 1 << 30, -1, 255, 65536), L(-1, 2, 3, 1, 1 << 30, 1, -255, 65535))
    SHOW(v16hu, L(1, 60000, 300, 0, 32767, 32768, 64, 65535, 5, 6, 7, 8, 9, 10, 11, 12),
         L(65535, 2, 300, 1, 32768, 32767, 70, 1, 5, 7, 6, 8, 9, 10, 11, 13))
    return 0;
}
