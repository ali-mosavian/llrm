/* A vector of 3, 5, 6, 7 or 10 lanes is widened to a power of two. Its load and store touch exactly its own bytes: the bytes around the result must stay as they were. */
#include <stdio.h>
#include <string.h>
#define T(N, ELT, LANES) typedef ELT N __attribute__((vector_size(LANES * sizeof(ELT))));
T(v3i, int, 3) T(v5i, int, 5) T(v6i, int, 6) T(v7i, int, 7) T(v10i, int, 10)
T(v3l, long long, 3) T(v5l, long long, 5) T(v6l, long long, 6)
T(v5h, short, 5) T(v6h, short, 6) T(v10h, short, 10) T(v12h, short, 12)
T(v6b, signed char, 6) T(v10b, signed char, 10)
T(v5f, float, 5) T(v7f, float, 7) T(v3d, double, 3) T(v5d, double, 5)

#define OP(N, T) __attribute__((noinline)) void N(T *r, const T *a, const T *b) { *r = *a + *b; }
OP(add_v3i, v3i) OP(add_v5i, v5i) OP(add_v6i, v6i) OP(add_v7i, v7i) OP(add_v10i, v10i)
OP(add_v3l, v3l) OP(add_v5l, v5l) OP(add_v6l, v6l)
OP(add_v5h, v5h) OP(add_v6h, v6h) OP(add_v10h, v10h) OP(add_v12h, v12h)
OP(add_v6b, v6b) OP(add_v10b, v10b)
OP(add_v5f, v5f) OP(add_v7f, v7f) OP(add_v3d, v3d) OP(add_v5d, v5d)

/* The same through pointers one byte off any alignment. */
#define OPU(N, T) __attribute__((noinline)) void N(char *r, const char *a, const char *b) { \
    T x, y; memcpy(&x, a, sizeof x); memcpy(&y, b, sizeof y); x += y; memcpy(r, &x, sizeof x); }
OPU(addu_v5i, v5i) OPU(addu_v6i, v6i) OPU(addu_v3l, v3l) OPU(addu_v6h, v6h) OPU(addu_v6b, v6b)

static void dump(const char *name, const void *p, int size)
{
    printf("%s:", name);
    for (int i = 0; i < size; i++) printf(" %02x", ((const unsigned char *)p)[i]);
    printf("\n");
}

#define RUN(N, T, OWN)                                                                                                   \
    do {                                                                                                              \
        unsigned char x[64] __attribute__((aligned(64))), y[64] __attribute__((aligned(64))), z[64] __attribute__((aligned(64))); \
        for (int i = 0; i < 64; i++) { x[i] = i * 7 + 1; y[i] = i * 3 + 5; z[i] = 0xaa; }                             \
        N((T *)z, (const T *)x, (const T *)y);                                                                        \
        dump(#N, z, OWN); dump("  after", z + sizeof(T), sizeof(T) + 8 < 64 ? 8 : 64 - sizeof(T));                      \
    } while (0)
/* Floats: lanes from numbers, so no NaN payload depends on the operand order. */
#define RUNF(N, T, E, OWN)                                                                                               \
    do {                                                                                                              \
        E x[16] __attribute__((aligned(64))), y[16] __attribute__((aligned(64))), z[16] __attribute__((aligned(64))); \
        for (int i = 0; i < 16; i++) { x[i] = 1.5 * (i + 1); y[i] = 0.25 * (i + 3); z[i] = -1; }                      \
        N((T *)z, (const T *)x, (const T *)y);                                                                        \
        dump(#N, z, OWN); dump("  after", (char *)z + sizeof(T), sizeof(T) + 8 < sizeof z ? 8 : sizeof z - sizeof(T));      \
    } while (0)
#define RUNU(N, T, OWN)                                                                                                \
    do {                                                                                                              \
        unsigned char x[80], y[80], z[80];                                                                            \
        for (int i = 0; i < 80; i++) { x[i] = i * 7 + 1; y[i] = i * 3 + 5; z[i] = 0xaa; }                             \
        N((char *)z + 1, (const char *)x + 1, (const char *)y + 1);                                                   \
        dump(#N, z, 1 + OWN); dump("  after", z + 1 + sizeof(T), 8);                                                                                       \
    } while (0)

int main(void)
{
    RUN(add_v3i, v3i, 12); RUN(add_v5i, v5i, 20); RUN(add_v6i, v6i, 24); RUN(add_v7i, v7i, 28); RUN(add_v10i, v10i, 40);
    RUN(add_v3l, v3l, 24); RUN(add_v5l, v5l, 40); RUN(add_v6l, v6l, 48);
    RUN(add_v5h, v5h, 10); RUN(add_v6h, v6h, 12); RUN(add_v10h, v10h, 20); RUN(add_v12h, v12h, 24);
    RUN(add_v6b, v6b, 6); RUN(add_v10b, v10b, 10);
    RUNF(add_v5f, v5f, float, 20); RUNF(add_v7f, v7f, float, 28); RUNF(add_v3d, v3d, double, 24); RUNF(add_v5d, v5d, double, 40);
    RUNU(addu_v5i, v5i, 20); RUNU(addu_v6i, v6i, 24); RUNU(addu_v3l, v3l, 24); RUNU(addu_v6h, v6h, 12); RUNU(addu_v6b, v6b, 6);
    
    return 0;
}
