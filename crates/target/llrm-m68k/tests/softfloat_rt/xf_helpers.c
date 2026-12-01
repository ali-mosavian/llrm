/* Each long double helper called as gcc's -msoft-float code calls it: the 12-byte images on the stack, the result
   through the buffer in %a1. The images are built word by word (sign and exponent over a zero pad, then the mantissa),
   so a helper that reads another layout or only 53 mantissa bits fails. */
#include "check.h"
typedef union {
    u32 w[3];
    long double x;
} LD;
static long double ld(u32 w0, u32 w1, u32 w2)
{
    LD v = {{w0, w1, w2}};
    return v.x;
}
static int is(long double x, u32 w0, u32 w1, u32 w2)
{
    LD v;
    v.x = x;
    return v.w[0] == w0 && v.w[1] == w1 && v.w[2] == w2;
}
#define CHECK_LD(name, got, w0, w1, w2) CHECK(name, is((got), w0, w1, w2), 1)

static volatile u32 v32;
static volatile u64 v64;
static volatile long double a, b;
static volatile double d;
static volatile float f;

int __lexf2(long double, long double);
int __ltxf2(long double, long double);
int __gexf2(long double, long double);
int __gtxf2(long double, long double);

int main(void)
{
    a = ld(0x3FFF0000, 0xC0000000, 0); /* 1.5 */
    b = ld(0x40000000, 0x90000000, 0); /* 2.25 */
    CHECK_LD("__addxf3", a + b, 0x40000000, 0xF0000000, 0);
    CHECK_LD("__subxf3", a - b, 0xBFFE0000, 0xC0000000, 0);
    CHECK_LD("__mulxf3", a * b, 0x40000000, 0xD8000000, 0);
    CHECK_LD("__divxf3", b / a, 0x3FFF0000, 0xC0000000, 0);
    /* the mantissa is 64 bits: 1 + 2^-63 is not 1, and the difference is exact */
    a = ld(0x3FFF0000, 0x80000000, 1);
    b = ld(0x3FFF0000, 0x80000000, 0);
    CHECK("__nexf2 mantissa", a != b, 1);
    CHECK_LD("__subxf3 mantissa", a - b, 0x3FC00000, 0x80000000, 0);
    /* conversions to a long double */
    f = 1.5f;
    CHECK_LD("__extendsfxf2", (long double)f, 0x3FFF0000, 0xC0000000, 0);
    d = 2.25;
    CHECK_LD("__extenddfxf2", (long double)d, 0x40000000, 0x90000000, 0);
    v32 = 0xFFFFFFF9u;
    CHECK_LD("__floatsixf", (long double)(int)v32, 0xC0010000, 0xE0000000, 0);
    v32 = 0xFFFFFFFEu;
    CHECK_LD("__floatunsixf", (long double)v32, 0x401E0000, 0xFFFFFFFE, 0);
    v64 = 0xFFFFFFFE00000001ull; /* -8589934591 */
    CHECK_LD("__floatdixf", (long double)(long long)v64, 0xC01F0000, 0xFFFFFFFF, 0x80000000);
    v64 = 0xFEDCBA9876543210ull;
    CHECK_LD("__floatundixf", (long double)v64, 0x403E0000, 0xFEDCBA98, 0x76543210);
    /* conversions from one */
    a = ld(0x3FFF0000, 0xC0000000, 0);
    b = ld(0x40010000, 0xA0000000, 0); /* 5 */
    CHECK("(int)(1.5L*10)", (int)(a * (long double)(int)(v32 = 10)), 15);
    CHECK("__fixxfsi", (int)(-b), -5);
    a = ld(0xC01E0000, 0xFFFFFFFF, 0); /* -4294967295.0 */
    CHECK("__fixxfdi", (long long)a, -4294967295ll);
    a = ld(0x403E0000, 0x8AC72304, 0x89E80000); /* 1e19 */
    CHECK("__fixunsxfdi", (unsigned long long)a, 10000000000000000000ull);
    a = ld(0x401E0000, 0xB2D05E00, 0); /* 3000000000.0 */
    CHECK("__fixunsxfsi", (u32)a, 3000000000u);
    a = ld(0x403E0000, 0xFEDCBA98, 0x76543210);
    CHECK("__fixunsxfdi full", (unsigned long long)a, 0xFEDCBA9876543210ull);
    a = ld(0x3FFF0000, 0xC0000000, 0);
    CHECK("__truncxfdf2", (double)a, 1.5);
    CHECK("__truncxfsf2", (float)a, 1.5f);
    /* the six comparisons and the unordered one, with a NaN */
    a = ld(0x3FFF0000, 0x80000000, 0);
    b = ld(0x40000000, 0x80000000, 0);
    CHECK("lt", a < b, 1);
    CHECK("lt false", b < a, 0);
    CHECK("le", a <= a, 1);
    CHECK("gt", b > a, 1);
    CHECK("ge", a >= b, 0);
    CHECK("eq", a == a, 1);
    CHECK("ne", a != b, 1);
    b = ld(0x7FFF0000, 0xC0000000, 0);
    CHECK("lt nan", a < b, 0);
    CHECK("le nan", a <= b, 0);
    CHECK("gt nan", a > b, 0);
    CHECK("ge nan", a >= b, 0);
    CHECK("eq nan", a == b, 0);
    CHECK("ne nan", a != b, 1);
    /* the routines' own answers: three-way, an unordered pair on the side that makes the compare false */
    CHECK("__lexf2 unordered", __lexf2(a, b), 1);
    CHECK("__ltxf2 unordered", __ltxf2(a, b), 1);
    CHECK("__gexf2 unordered", __gexf2(a, b), -1);
    CHECK("__gtxf2 unordered", __gtxf2(a, b), -1);
    b = ld(0x40000000, 0x90000000, 0); /* 2.25; a is 1.0 */
    CHECK("__lexf2 less", __lexf2(a, b), -1);
    CHECK("__lexf2 equal", __lexf2(a, a), 0);
    CHECK("__lexf2 greater", __lexf2(b, a), 1);
    CHECK("__ltxf2 less", __ltxf2(a, b), -1);
    CHECK("__gexf2 less", __gexf2(a, b), -1);
    CHECK("__gexf2 equal", __gexf2(a, a), 0);
    CHECK("__gexf2 greater", __gexf2(b, a), 1);
    CHECK("__gtxf2 greater", __gtxf2(b, a), 1);
    b = ld(0x7FFF0000, 0xC0000000, 0);
    CHECK("__unordxf2", __builtin_isunordered(a, b), 1);
    CHECK("__unordxf2 num", __builtin_isunordered(a, a), 0);
    if (!bad)
        say("ALL OK\n");
    return bad != 0;
}
