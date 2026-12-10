/* Vector arguments and results, one function per type: `add_T` and `many_T`
   are ours for gcc to call; `call_T`, `call_many_T` and `call_mix_T` call gcc's. */
#define NAME(p, t) p##_##t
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
#define EACH(F) F(v8i8) F(v4i16) F(v2i32) F(v2f32) F(v16i8) F(v8i16) F(v4i32) F(v2i64) F(v4f32) F(v2f64)
#define DECLARE(t)                                                                    \
    t gadd_##t(t, t);                                                                 \
    t gmany_##t(t, t, t, t, t, t, t, t, t, t);                                        \
    t gmix_##t(long, t, double, t, int, t);                                           \
    t add_##t(t a, t b) { return a + b; }                                             \
    t call_##t(t a, t b) { return gadd_##t(a, b); }                                   \
    t many_##t(t a, t b, t c, t d, t e, t f, t g, t h, t i, t j) {                    \
        return a + b * c - d + e * f - g + h * i - j;                                 \
    }                                                                                 \
    t call_many_##t(t a, t b, t c, t d, t e, t f, t g, t h, t i, t j) {               \
        return gmany_##t(j, i, h, g, f, e, d, c, b, a);                               \
    }                                                                                 \
    t mix_##t(long n, t a, double x, t b, int m, t c) { t r = a + b + c; r[0] += n + m + (long)x; return r; } \
    t call_mix_##t(long n, t a, double x, t b, int m, t c) { return gmix_##t(n, a, x, b, m, c); }
EACH(DECLARE)
