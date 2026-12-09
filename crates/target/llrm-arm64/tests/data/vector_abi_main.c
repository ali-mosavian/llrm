#include <stdio.h>
#include <string.h>
typedef signed char v8i8 __attribute__((vector_size(8)));
typedef short v4i16 __attribute__((vector_size(8)));
typedef int v2i32 __attribute__((vector_size(8)));
typedef float v2f32 __attribute__((vector_size(8)));
typedef signed char v16i8 __attribute__((vector_size(16)));
typedef short v8i16 __attribute__((vector_size(16)));
typedef int v4i32 __attribute__((vector_size(16)));
typedef long v2i64 __attribute__((vector_size(16)));
typedef float v4f32 __attribute__((vector_size(16)));
typedef double v2f64 __attribute__((vector_size(16)));
static int bad;
#define SAME(what, x, y, size) do { __typeof__(x) _x = (x), _y = (y); if (memcmp(&_x, &_y, size)) { printf("%s\n", what); bad = 1; } } while (0)
#define EACH(F) F(v8i8) F(v4i16) F(v2i32) F(v2f32) F(v16i8) F(v8i16) F(v4i32) F(v2i64) F(v4f32) F(v2f64)
#define DECLARE(t)                                                                           \
    t add_##t(t, t); t call_##t(t, t);                                                       \
    t many_##t(t, t, t, t, t, t, t, t, t, t); t call_many_##t(t, t, t, t, t, t, t, t, t, t); \
    t mix_##t(long, t, double, t, int, t); t call_mix_##t(long, t, double, t, int, t);       \
    t gadd_##t(t a, t b) { return a + b; }                                                   \
    t gmany_##t(t a, t b, t c, t d, t e, t f, t g, t h, t i, t j) {                          \
        return a + b * c - d + e * f - g + h * i - j;                                        \
    }                                                                                        \
    t gmix_##t(long n, t a, double x, t b, int m, t c) { t r = a + b + c; r[0] += n + m + (long)x; return r; } \
    static t make_##t(int seed) {                                                            \
        t v;                                                                                 \
        for (unsigned i = 0; i < sizeof(t) / sizeof(v[0]); i++) v[i] = seed + i + 1;         \
        return v;                                                                            \
    }                                                                                        \
    static void check_##t(void) {                                                            \
        t v[10];                                                                             \
        for (int i = 0; i < 10; i++) v[i] = make_##t(3 * i + 1);                             \
        SAME(#t " add", add_##t(v[0], v[1]), gadd_##t(v[0], v[1]), sizeof(t));               \
        SAME(#t " call", call_##t(v[0], v[1]), gadd_##t(v[0], v[1]), sizeof(t));             \
        SAME(#t " many", many_##t(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]), \
             gmany_##t(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]), sizeof(t)); \
        SAME(#t " call_many", call_many_##t(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9]), \
             gmany_##t(v[9], v[8], v[7], v[6], v[5], v[4], v[3], v[2], v[1], v[0]), sizeof(t)); \
        SAME(#t " mix", mix_##t(5, v[0], 3.0, v[1], 7, v[2]), gmix_##t(5, v[0], 3.0, v[1], 7, v[2]), sizeof(t)); \
        SAME(#t " call_mix", call_mix_##t(5, v[0], 3.0, v[1], 7, v[2]), gmix_##t(5, v[0], 3.0, v[1], 7, v[2]), sizeof(t)); \
    }
EACH(DECLARE)
#define RUN(t) check_##t();
int main(void) {
    EACH(RUN)
    return bad;
}
