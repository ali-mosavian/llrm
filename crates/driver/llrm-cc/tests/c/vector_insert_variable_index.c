/* A vector built by a loop of lane writes: `insertelement` at a variable index. Expected: the lines in the .out file. */
#include <stdio.h>
#include <string.h>
typedef unsigned char v16b __attribute__((vector_size(16)));
typedef unsigned short v8h __attribute__((vector_size(16)));
typedef int v4i __attribute__((vector_size(16)));
typedef long long v2l __attribute__((vector_size(16)));
typedef float v4f __attribute__((vector_size(16)));

__attribute__((noinline)) void bytes(void *out, const unsigned char *s, int n)
{
    v16b v = {0};
    for (int i = 0; i < n; i++) v[i] = s[i];
    memcpy(out, &v, 16);
}
__attribute__((noinline)) void halves(void *out, const unsigned short *s, int n)
{
    v8h v = {0};
    for (int i = 0; i < n; i++) v[i] = s[i];
    memcpy(out, &v, 16);
}
__attribute__((noinline)) void ints(void *out, const int *s, int n)
{
    v4i v = {0};
    for (int i = 0; i < n; i++) v[i] = s[i];
    memcpy(out, &v, 16);
}
__attribute__((noinline)) void longs(void *out, const long long *s, int n)
{
    v2l v = {0};
    for (int i = 0; i < n; i++) v[i] = s[i];
    memcpy(out, &v, 16);
}
__attribute__((noinline)) void floats(void *out, const float *s, int n)
{
    v4f v = {0};
    for (int i = 0; i < n; i++) v[i] = s[i];
    memcpy(out, &v, 16);
}
/* One lane at a runtime position over a vector that is not zero. */
__attribute__((noinline)) void one_lane(void *out, const int *in, int at, int x)
{
    v4i v;
    memcpy(&v, in, 16);
    v[at & 3] = x;
    memcpy(out, &v, 16);
}

int main(void)
{
    unsigned char b[16], ob[16];
    unsigned short h[8], oh[8];
    int w[4], ow[4];
    long long l[2], ol[2];
    float f[4], of[4];
    for (int i = 0; i < 16; i++) b[i] = 200 - i;
    for (int i = 0; i < 8; i++) h[i] = 60000 + i;
    for (int i = 0; i < 4; i++) w[i] = -100000 * (i + 1), f[i] = i + 0.5f;
    l[0] = -5000000000LL, l[1] = 7000000000LL;
    for (int n = 0; n <= 16; n += 5) {
        bytes(ob, b, n);
        for (int i = 0; i < 16; i++) printf("%d ", ob[i]);
        printf("\n");
    }
    for (int n = 0; n <= 8; n += 4) {
        halves(oh, h, n);
        for (int i = 0; i < 8; i++) printf("%d ", oh[i]);
        printf("\n");
    }
    for (int n = 0; n <= 4; n += 2) {
        ints(ow, w, n);
        for (int i = 0; i < 4; i++) printf("%d ", ow[i]);
        printf("\n");
        floats(of, f, n);
        for (int i = 0; i < 4; i++) printf("%g ", of[i]);
        printf("\n");
    }
    for (int n = 0; n <= 2; n++) {
        longs(ol, l, n);
        printf("%lld %lld\n", ol[0], ol[1]);
    }
    int base[4] = {1, 2, 3, 4};
    for (int at = 0; at < 4; at++) {
        one_lane(ow, base, at, 90 + at);
        printf("%d %d %d %d\n", ow[0], ow[1], ow[2], ow[3]);
    }
    return 0;
}
