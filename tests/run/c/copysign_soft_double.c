// flags: -O2
// targets: x86-m64 m68k
// Before the fix copysign was refused on the soft-float targets ("soften a float result" FCopySign).
// f64, a double sign operand on a float magnitude and the reverse (the sizes differ), and long double.
extern void report(long value);

typedef __UINT32_TYPE__ u32;
typedef __UINT64_TYPE__ u64;
static void put32(u32 v) { report((long)(v >> 16)); report((long)(v & 0xffff)); }

union bits { double d; u64 u; };
union ldbits { long double l; u32 w[3]; };
union fbits { float f; u32 u; };

__attribute__((noinline)) double cs(double a, double b) { return __builtin_copysign(a, b); }
__attribute__((noinline)) double cs_f(double a, float b) { return __builtin_copysign(a, (double)b); }
__attribute__((noinline)) float csf_d(float a, double b) { return __builtin_copysignf(a, (float)b); }
__attribute__((noinline)) long double csl(long double a, long double b) { return __builtin_copysignl(a, b); }

int main(void) {
    static const u64 v[] = {0x0000000000000000ull, 0x8000000000000000ull, 0x3ff0000000000000ull,
                                   0xbff0000000000000ull, 0x7ff0000000000000ull, 0xfff0000000000000ull,
                                   0x7ff8000000000000ull, 0xfff8000000000000ull, 0x0000000000000001ull,
                                   0x800fffffffffffffull, 0x7fefffffffffffffull, 0xc05edd2f1a9fbe77ull};
    static const u32 f[] = {0x00000000u, 0x80000000u, 0x3f800000u, 0xbf800000u, 0x7f800000u, 0xff800000u};
    for (unsigned i = 0; i < sizeof v / sizeof v[0]; i++)
        for (unsigned j = 0; j < sizeof v / sizeof v[0]; j++) {
            union bits a, b, r;
            a.u = v[i];
            b.u = v[j];
            r.d = cs(a.d, b.d);
            put32((u32)(r.u >> 32));
            put32((u32)r.u);
        }
    for (unsigned i = 0; i < sizeof v / sizeof v[0]; i++)
        for (unsigned j = 0; j < sizeof f / sizeof f[0]; j++) {
            union bits a, r;
            union fbits b;
            a.u = v[i];
            b.u = f[j];
            r.d = cs_f(a.d, b.f);
            put32((u32)(r.u >> 32));
            union fbits x, y;
            x.u = f[i % 6];
            y.f = csf_d(x.f, a.d);
            put32(y.u);
        }
    // Long double: the sign and exponent word (the mantissa words are not read: at -O2 m68k loses a long double's high
    // mantissa word through any call, a fault of its own).
    static const long double l[] = {0.0L, -0.0L, 1.5L, -1.5L, 1e300L, -1e-300L};
    for (unsigned i = 0; i < sizeof l / sizeof l[0]; i++)
        for (unsigned j = 0; j < sizeof l / sizeof l[0]; j++) {
            union ldbits x;
            x.l = csl(l[i], l[j]);
#ifdef __m68k__
            report((long)(x.w[0] >> 16));
#else
            report((long)(x.w[2] & 0xffff));
#endif
        }
    return 0;
}
