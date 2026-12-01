/* Each soft-float helper called as gcc's -msoft-float code calls it, its result compared by bits. */
#include "check.h"
static double dbl(u64 bits)
{
    union {
        u64 u;
        double d;
    } x = {bits};
    return x.d;
}
static u64 bits(double d)
{
    union {
        u64 u;
        double d;
    } x = {.d = d};
    return x.u;
}
static float flt(u32 bits)
{
    union {
        u32 u;
        float f;
    } x = {bits};
    return x.f;
}
static u32 fbits(float f)
{
    union {
        u32 u;
        float f;
    } x = {.f = f};
    return x.u;
}
/* volatile: the compiler may not fold the call away */
static volatile u32 v32;
static volatile u64 v64;

int main(void)
{
    v32 = 0x3FC00000; /* 1.5f */
    CHECK("__extendsfdf2", bits((double)flt(v32)), 0x3FF8000000000000ull);
    v64 = 0x3FF8000000000000ull; /* 1.5 */
    CHECK("__truncdfsf2", fbits((float)dbl(v64)), 0x3FC00000u);
    v32 = (u32)-7;
    CHECK("__floatsidf", bits((double)(int)v32), 0xC01C000000000000ull);
    v32 = 0xFFFFFFFFu;
    CHECK("__floatunsidf", bits((double)v32), 0x41EFFFFFFFE00000ull);
    v64 = 0xC007333333333333ull; /* -2.9 */
    CHECK("__fixdfsi", (int)dbl(v64), -2);
    v32 = 0xC039999Au; /* -2.9f */
    CHECK("__fixsfsi", (int)flt(v32), -2);
    v64 = 0x41E65A0BC0000000ull; /* 3000000000.0 */
    CHECK("__fixunsdfsi", (u32)dbl(v64), 3000000000u);
    v64 = 0xC1EFFFFFFFC00000ull; /* -4294967294.0 */
    CHECK("__fixdfdi", (long long)dbl(v64), -4294967294ll);
    v64 = 0x43ABC16D674EC800ull; /* 1e18 */
    CHECK("__fixdfdi big", (long long)dbl(v64), 1000000000000000000ll);
    v64 = 0x7FF8000000000000ull; /* a NaN */
    CHECK("__unorddf2 nan", __builtin_isunordered(dbl(v64), 1.0), 1);
    v64 = 0x3FF0000000000000ull;
    CHECK("__unorddf2 num", __builtin_isunordered(dbl(v64), 1.0), 0);
    v64 = 0x3FF8000000000000ull;
    CHECK("__adddf3", bits(dbl(v64) + 2.25), 0x400E000000000000ull);
    if (!bad)
        say("ALL OK\n");
    return bad != 0;
}
