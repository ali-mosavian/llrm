// flags: -O2
// targets: m68k
// Before the fix GVN read a stored long double as the 10 bytes of its i80: on m68k, whose image has a pad word, the words read folded to 0.
// The three 32-bit words of a long double read through a union: exponent word, mantissa high, mantissa low.
extern void report(long value);

typedef __UINT32_TYPE__ u32;
union ldwords { long double l; u32 w[3]; };

static void put32(u32 v) { report((long)(v >> 16)); report((long)(v & 0xffff)); }

__attribute__((noinline)) long double pass(long double a) { return a; }

int main(void) {
    static const long double values[] = {1.5L, -1.5L, 0x1.0000000000000002p0L};
    for (unsigned i = 0; i < 3; i++) {
        union ldwords x;
        x.l = pass(values[i]);
        put32(x.w[0]);
        put32(x.w[1]);
        put32(x.w[2]);
    }
    return 0;
}
