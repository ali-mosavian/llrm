// flags: -O1 | -O2 | -Os
// The products of 13 extreme words and longs at twice their width, in the four mixes of signs, as one checksum a function. A signed factor is
// carried by arithmetic shifts, by a mask and a subtract, or by the target's signed routine. A shift of the wrong kind, or a correction by the
// wrong factor, changes the high half of the products with a negative factor only.
extern void report(long value);

typedef __INT16_TYPE__ s16;
typedef __UINT16_TYPE__ u16;
typedef __INT32_TYPE__ s32;
typedef __UINT32_TYPE__ u32;
typedef __INT64_TYPE__ s64;
typedef __UINT64_TYPE__ u64;

static const u32 edges[] = {0, 1, 0xFFFFFFFFu, 0x7FFFFFFFu, 0x80000000u, 0x80000001u, 0x0000FFFFu, 0xFFFF0000u, 0x00010000u, 0x7FFF8000u, 0x80007FFFu,
    0x12345678u, 0xFEDCBA98u};
enum { N = sizeof edges / sizeof *edges };

#define PRODUCT(name, wide, a_type, b_type) \
    __attribute__((noinline)) static wide name(a_type a, b_type b) { return (wide)a * (wide)b; }
PRODUCT(ss32, s64, s32, s32)
PRODUCT(su32, s64, s32, u32)
PRODUCT(us32, s64, u32, s32)
PRODUCT(uu32, u64, u32, u32)
PRODUCT(ss16, s32, s16, s16)
PRODUCT(su16, s32, s16, u16)
PRODUCT(us16, s32, u16, s16)
PRODUCT(sm, s64, s16, s32)
__attribute__((noinline)) static u64 general(u64 a, s32 b) { return a * (u64)(s64)b; }
__attribute__((noinline)) static s32 high(s32 a, s32 b) { return (s32)((s64)a * b >> 32); }
__attribute__((noinline)) static s32 q16(s32 a, s32 b) { return (s32)((s64)a * b >> 16); }

int main(void) {
    u64 sum[11] = {0};
    for (int i = 0; i < N; i++)
        for (int j = 0; j < N; j++) {
            u32 a = edges[i], b = edges[j];
            u64 got[11] = {(u64)ss32(a, b), (u64)su32(a, b), (u64)us32(a, b), uu32(a, b), (u64)ss16(a >> 8, b >> 8), (u64)su16(a >> 8, b >> 8),
                (u64)us16(a >> 8, b >> 8), (u64)sm(a >> 8, b), general(((u64)a << 17) ^ b, b), (u64)high(a, b), (u64)q16(a, b)};
            for (int k = 0; k < 11; k++) sum[k] = sum[k] * 31 + got[k];
        }
    for (int k = 0; k < 11; k++) {
        report((s32)sum[k]);
        report((s32)(sum[k] >> 32));
    }
    return 0;
}
