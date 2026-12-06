/* Division and remainder of vectors: SSE2 has no vector divide, so each lane is divided as a scalar; a vector narrower than a register is widened and only its own lanes are divided (an undefined lane would trap). */
#include <stdio.h>
typedef int v4i __attribute__((vector_size(16)));
typedef unsigned v4u __attribute__((vector_size(16)));
typedef short v8h __attribute__((vector_size(16)));
typedef unsigned short v8hu __attribute__((vector_size(16)));
typedef signed char v16b __attribute__((vector_size(16)));
typedef unsigned char v16bu __attribute__((vector_size(16)));
typedef long long v2l __attribute__((vector_size(16)));
typedef unsigned long long v2lu __attribute__((vector_size(16)));
typedef int v2i __attribute__((vector_size(8)));
typedef short v4h __attribute__((vector_size(8)));
typedef signed char v8b __attribute__((vector_size(8)));
typedef int v8i __attribute__((vector_size(32)));

#define OPS(N, T, P)                                                                                             \
    __attribute__((noinline)) void N##_sdiv_(T *r, const T *a, const T *b) { *r = *a / *b; }                      \
    __attribute__((noinline)) void N##_srem_(T *r, const T *a, const T *b) { *r = *a % *b; }
OPS(v4i, v4i, 0)
OPS(v4u, v4u, 0)
OPS(v8h, v8h, 0)
OPS(v8hu, v8hu, 0)
OPS(v16b, v16b, 0)
OPS(v16bu, v16bu, 0)
OPS(v2l, v2l, 0)
OPS(v2lu, v2lu, 0)
OPS(v2i, v2i, 0)
OPS(v4h, v4h, 0)
OPS(v8b, v8b, 0)
OPS(v8i, v8i, 0)

/* A lane through memory: a variable index into a vector is not what this file tests. */
#define LANE(v, i) (((__typeof__((v)[0]) *)&(v))[i])
#define CALL(F, a, b) ({ __typeof__(a) r_; F(&r_, &a, &b); r_; })
int main(void)
{
    v4i a = {100, -77, 31, 5}, b = {7, 9, -4, 3};
    v4i r = CALL(v4i_sdiv_, a, b), s = CALL(v4i_srem_, a, b);
    printf("%d %d %d %d | %d %d %d %d\n", r[0], r[1], r[2], r[3], s[0], s[1], s[2], s[3]);
    v4u ua = {100, 4000000000u, 31, 5}, ub = {7, 9, 4, 3};
    v4u ur = CALL(v4u_sdiv_, ua, ub), us = CALL(v4u_srem_, ua, ub);
    printf("%u %u %u %u | %u %u %u %u\n", ur[0], ur[1], ur[2], ur[3], us[0], us[1], us[2], us[3]);
    v8h ha = {100, -300, 31, 5, 7000, -1, 2, 99}, hb = {7, 9, -4, 3, 70, 1, -2, 10};
    v8h hr = CALL(v8h_sdiv_, ha, hb), hs = CALL(v8h_srem_, ha, hb);
    for (int i = 0; i < 8; i++) printf("%d/%d ", LANE(hr, i), LANE(hs, i));
    printf("\n");
    v8hu hua = {100, 65000, 31, 5, 7000, 1, 2, 99}, hub = {7, 9, 4, 3, 70, 1, 2, 10};
    v8hu hur = CALL(v8hu_sdiv_, hua, hub), hus = CALL(v8hu_srem_, hua, hub);
    for (int i = 0; i < 8; i++) printf("%d/%d ", LANE(hur, i), LANE(hus, i));
    printf("\n");
    v16b ba = {100, -100, 31, 5, 7, -1, 2, 99, 1, 2, 3, 4, 5, 6, 7, -128}, bb = {7, 9, -4, 3, 70, 1, -2, 10, 1, 1, 1, 1, 2, 2, 2, 3};
    v16b br = CALL(v16b_sdiv_, ba, bb), bs = CALL(v16b_srem_, ba, bb);
    for (int i = 0; i < 16; i++) printf("%d/%d ", LANE(br, i), LANE(bs, i));
    printf("\n");
    v16bu bua = {200, 100, 31, 5, 7, 255, 2, 99, 1, 2, 3, 4, 5, 6, 7, 128}, bub = {7, 9, 4, 3, 70, 1, 2, 10, 1, 1, 1, 1, 2, 2, 2, 3};
    v16bu bur = CALL(v16bu_sdiv_, bua, bub), bus = CALL(v16bu_srem_, bua, bub);
    for (int i = 0; i < 16; i++) printf("%d/%d ", LANE(bur, i), LANE(bus, i));
    printf("\n");
    v2l la = {1000000000000LL, -77}, lb = {7, 9};
    v2l lr = CALL(v2l_sdiv_, la, lb), ls = CALL(v2l_srem_, la, lb);
    printf("%lld %lld | %lld %lld\n", lr[0], lr[1], ls[0], ls[1]);
    v2lu lua = {18000000000000000000ULL, 77}, lub = {7, 9};
    v2lu lur = CALL(v2lu_sdiv_, lua, lub), lus = CALL(v2lu_srem_, lua, lub);
    printf("%llu %llu | %llu %llu\n", lur[0], lur[1], lus[0], lus[1]);
    v2i ia = {100, -77}, ib = {7, 9};
    v2i ir = CALL(v2i_sdiv_, ia, ib), is = CALL(v2i_srem_, ia, ib);
    printf("%d %d | %d %d\n", ir[0], ir[1], is[0], is[1]);
    v4h qa = {100, -300, 31, 5}, qb = {7, 9, -4, 3};
    v4h qr = CALL(v4h_sdiv_, qa, qb), qs = CALL(v4h_srem_, qa, qb);
    printf("%d %d %d %d | %d %d %d %d\n", qr[0], qr[1], qr[2], qr[3], qs[0], qs[1], qs[2], qs[3]);
    v8b wa = {100, -100, 31, 5, 7, -1, 2, 99}, wb = {7, 9, -4, 3, 70, 1, -2, 10};
    v8b wr = CALL(v8b_sdiv_, wa, wb), ws = CALL(v8b_srem_, wa, wb);
    for (int i = 0; i < 8; i++) printf("%d/%d ", LANE(wr, i), LANE(ws, i));
    printf("\n");
    v8i ea = {1, 2, 3, 4, 5, 6, 7, 8}, eb = {1, 1, 2, 2, 3, 3, 4, 4};
    v8i er = CALL(v8i_sdiv_, ea, eb), es = CALL(v8i_srem_, ea, eb);
    for (int i = 0; i < 8; i++) printf("%d/%d ", LANE(er, i), LANE(es, i));
    printf("\n");
    return 0;
}
