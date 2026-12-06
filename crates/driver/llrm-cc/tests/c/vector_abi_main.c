/* The callers of vector_abi_callee.c, built by the other compiler. */
#include <stdio.h>
#include <string.h>
typedef unsigned char v16b __attribute__((vector_size(16)));
typedef unsigned short v8h __attribute__((vector_size(16)));
typedef int v4i __attribute__((vector_size(16)));
typedef long long v2l __attribute__((vector_size(16)));
typedef float v4f __attribute__((vector_size(16)));
typedef double v2d __attribute__((vector_size(16)));
typedef v4i (*binop)(v4i, v4i);

v4i add4(v4i a, v4i b);
v16b mix(int x, v16b a, double d, v16b b, int y);
v4f scale(v4f v, float s);
v2l many(v2l a, v2l b, v2l c, v2l d, v2l e, v2l f, v2l g, v2l h, v2l i, v2l j);
v8h halves(v8h a, int k, v8h b);
v2d dbl(v2d a, double s);
double lane1(v2d a);
v4i apply(binop f, v4i a, v4i b);
v4i twice(v4i a);
v2l pick(int c, v2l a, v2l b);

__attribute__((noinline)) static void show4(v4i v)
{
    printf("%d %d %d %d\n", v[0], v[1], v[2], v[3]);
}
__attribute__((noinline)) static void show2(v2l v)
{
    printf("%lld %lld\n", v[0], v[1]);
}

int main(void)
{
    v4i a = {1, 2, 3, 4}, b = {10, 20, 30, 40};
    show4(add4(a, b));
    v16b p = {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16};
    v16b q = {250, 251, 252, 253, 254, 255, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9};
    v16b m = mix(3, p, 4.5, q, 5);
    unsigned char bytes[16];
    memcpy(bytes, &m, 16);
    for (int i = 0; i < 16; i++) printf("%d ", bytes[i]);
    printf("\n");
    v4f f = {1.5f, -2.5f, 3.25f, 0.125f};
    v4f s = scale(f, 4.0f);
    printf("%g %g %g %g\n", s[0], s[1], s[2], s[3]);
    v2l v1 = {1, 2}, v2 = {3, 4}, v3 = {5, 6}, v4 = {7, 8}, v5 = {9, 10}, v6 = {11, 12}, v7 = {13, 14}, v8 = {15, 16},
        v9 = {17, 18}, v10 = {19, 20};
    show2(many(v1, v2, v3, v4, v5, v6, v7, v8, v9, v10));
    v8h h1 = {1000, 2000, 3000, 4000, 5000, 6000, 7000, 8000}, h2 = {1, 2, 3, 4, 5, 6, 7, 8};
    v8h h = halves(h1, 65535, h2);
    unsigned short words[8];
    memcpy(words, &h, 16);
    for (int i = 0; i < 8; i++) printf("%d ", words[i]);
    printf("\n");
    v2d d = {1.25, -8.5};
    v2d e = dbl(d, 2.0);
    printf("%g %g %g\n", e[0], e[1], lane1(e));
    show4(apply(add4, a, b));
    show4(twice(b));
    show2(pick(1, v1, v2));
    show2(pick(0, v1, v2));
    return 0;
}
