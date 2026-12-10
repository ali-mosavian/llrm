// flags: -O0 | -O2 | -Os
// targets: x86-m64
/* Loads, stores, lane reads and bit casts of `_Bool` vectors (`<N x i1>`, packed bits in memory), 8 to 64 lanes, one carried
   across blocks: no object was produced (`CannotSelect(Load)`, `CannotSelect(Store)`, `split extract of lanes with no
   address`, `Unsupported BitCast promote operand`). */
extern void report(long value);
typedef _Bool b8 __attribute__((ext_vector_type(8)));
typedef _Bool b16 __attribute__((ext_vector_type(16)));
typedef _Bool b32 __attribute__((ext_vector_type(32)));
typedef _Bool b64 __attribute__((ext_vector_type(64)));
#define LANES(T, N, U) \
__attribute__((noinline)) U get_##N(const T *p) { U r = 0; T v = *p; for (int i = 0; i < N; ++i) r |= (U)(v[i] ? 1 : 0) << i; return r; } \
__attribute__((noinline)) void put_##N(T *p, U bits, int skip) { T v; for (int i = 0; i < N; ++i) v[i] = (bits >> i) & 1; v[skip] = !v[skip]; *p = v; } \
__attribute__((noinline)) int lane_##N(const T *p, int i) { return (*p)[i]; }
LANES(b8, 8, unsigned char)
LANES(b16, 16, unsigned short)
LANES(b32, 32, unsigned int)
LANES(b64, 64, unsigned long long)
#define CARRY(T, N, U) \
__attribute__((noinline)) U carry_##N(U a, U b, int k) { T m = __builtin_bit_cast(T, a); T o = __builtin_bit_cast(T, b); if (k) m = m ^ o; return __builtin_bit_cast(U, m); }
CARRY(b8, 8, unsigned char)
CARRY(b16, 16, unsigned short)
CARRY(b32, 32, unsigned int)
CARRY(b64, 64, unsigned long long)
volatile unsigned long long seed[4] = {0xA5, 0x9C3B, 0xF00F1234u, 0x8000000000000001ull};
int main(void)
{
    unsigned char m8 = 0; unsigned short m16 = 0; unsigned int m32 = 0; unsigned long long m64 = 0;
    put_8((b8 *)&m8, seed[0], 3);       report(m8);  report(get_8((b8 *)&m8)); report(lane_8((b8 *)&m8, 5));
    put_16((b16 *)&m16, seed[1], 7);    report(m16); report(get_16((b16 *)&m16)); report(lane_16((b16 *)&m16, 7));
    put_32((b32 *)&m32, seed[2], 31);   report((long)m32); report((long)get_32((b32 *)&m32)); report(lane_32((b32 *)&m32, 31));
    put_64((b64 *)&m64, seed[3], 0);    report((long)(m64 >> 32)); report((long)(m64 & 0xffffffffu)); report((long)(get_64((b64 *)&m64) >> 33)); report(lane_64((b64 *)&m64, 63));
    report(carry_8(0xA5, 0x3C, 1)); report(carry_8(0xA5, 0x3C, 0));
    report(carry_16(0x9C3B, 0x0FF0, 1)); report(carry_16(0x9C3B, 0x0FF0, 0));
    report((long)carry_32(0xF00F1234u, 0xFFFF0000u, 1)); report((long)carry_32(0xF00F1234u, 0xFFFF0000u, 0));
    report((long)(carry_64(0x8000000000000001ull, 0xF000000000000000ull, 1) >> 32)); report((long)(carry_64(0x8000000000000001ull, 0xF000000000000000ull, 0) & 0xffffffffu));
    return 0;
}
// x86-widths: the .out holds 64-bit values (a 64-lane mask)
