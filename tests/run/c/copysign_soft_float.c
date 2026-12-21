// flags: -O2
// Before the fix copysign was refused on the soft-float targets ("soften a float result" FCopySign).
// Every pair of a magnitude and a sign operand, f32: signed zeros, infinities, NaNs of both signs.
extern void report(long value);

typedef __UINT32_TYPE__ u32;
static void put32(u32 v) { report((long)(v >> 16)); report((long)(v & 0xffff)); }

union bits { float f; u32 u; };

__attribute__((noinline)) float cs(float a, float b) { return __builtin_copysignf(a, b); }

int main(void) {
    static const u32 v[] = {0x00000000u, 0x80000000u, 0x3f800000u, 0xbf800000u, 0x7f800000u, 0xff800000u,
                                 0x7fc00000u, 0xffc00000u, 0x00000001u, 0x807fffffu, 0x7f7fffffu, 0xc2f6e979u};
    for (unsigned i = 0; i < sizeof v / sizeof v[0]; i++)
        for (unsigned j = 0; j < sizeof v / sizeof v[0]; j++) {
            union bits a, b, r;
            a.u = v[i];
            b.u = v[j];
            r.f = cs(a.f, b.f);
            put32(r.u);
        }
    return 0;
}
