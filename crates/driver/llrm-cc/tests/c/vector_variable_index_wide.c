/* A lane written at a runtime position of a vector wider than a register: the vector is split, and the lane written in a stack copy. Expected: the lines in the .out file. */
#include <stdio.h>
#include <string.h>
typedef int v8i __attribute__((vector_size(32)));
typedef long long v4l __attribute__((vector_size(32)));

__attribute__((noinline)) void wide_int(void *out, const int *in, int at, int x)
{
    v8i v;
    memcpy(&v, in, 32);
    v[at & 7] = x;
    memcpy(out, &v, 32);
}
__attribute__((noinline)) void wide_long(void *out, const long long *in, int at, long long x)
{
    v4l v;
    memcpy(&v, in, 32);
    v[at & 3] = x;
    memcpy(out, &v, 32);
}

int main(void)
{
    int eight[8] = {1, 2, 3, 4, 5, 6, 7, 8}, oe[8];
    for (int at = 0; at < 8; at++) {
        wide_int(oe, eight, at, 70 + at);
        for (int i = 0; i < 8; i++) printf("%d ", oe[i]);
        printf("\n");
    }
    long long four[4] = {10, 20, 30, 40}, of4[4];
    for (int at = 0; at < 4; at++) {
        wide_long(of4, four, at, -6000000000LL - at);
        printf("%lld %lld %lld %lld\n", of4[0], of4[1], of4[2], of4[3]);
    }
    return 0;
}
