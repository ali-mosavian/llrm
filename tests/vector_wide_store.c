#include <stdio.h>
typedef unsigned char u8x16 __attribute__((ext_vector_type(16)));
typedef unsigned char u8x32 __attribute__((ext_vector_type(32)));
typedef unsigned char u8x48 __attribute__((ext_vector_type(48)));

unsigned char in[3][16], out[48];

/* Three registers laid out one after the other: a 48-byte vector store. */
__attribute__((noinline)) void join3(const u8x16 *p, unsigned char *q)
{
    u8x32 ab = __builtin_shufflevector(p[0], p[1], 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
                                       20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31);
    u8x32 c = __builtin_shufflevector(p[2], p[2], 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5,
                                      6, 7, 8, 9, 10, 11, 12, 13, 14, 15);
    u8x48 v = __builtin_shufflevector(ab, c, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20,
                                      21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41,
                                      42, 43, 44, 45, 46, 47);
    *(u8x48 *)q = v;
}

/* Their bytes interleaved, three apart: every output register reads all three. */
__attribute__((noinline)) void interleave3(const u8x16 *p, unsigned char *q)
{
    u8x32 ab = __builtin_shufflevector(p[0], p[1], 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19,
                                       20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31);
    u8x32 c = __builtin_shufflevector(p[2], p[2], 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5,
                                      6, 7, 8, 9, 10, 11, 12, 13, 14, 15);
    u8x48 v = __builtin_shufflevector(ab, c, 0, 16, 32, 1, 17, 33, 2, 18, 34, 3, 19, 35, 4, 20, 36, 5, 21, 37, 6, 22, 38,
                                      7, 23, 39, 8, 24, 40, 9, 25, 41, 10, 26, 42, 11, 27, 43, 12, 28, 44, 13, 29, 45, 14,
                                      30, 46, 15, 31, 47);
    *(u8x48 *)q = v;
}

int main(void)
{
    for (int i = 0; i < 48; ++i)
        in[i / 16][i % 16] = (unsigned char)(i * 37 + 11);
    long long sum = 0;
    join3((const u8x16 *)in, out);
    for (int i = 0; i < 48; ++i)
        sum = sum * 31 + out[i];
    interleave3((const u8x16 *)in, out);
    for (int i = 0; i < 48; ++i)
        sum = sum * 31 + out[i];
    printf("%lld\n", sum);
    return 0;
}
