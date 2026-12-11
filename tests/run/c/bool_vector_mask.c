// flags: -O0 | -O2 | -Os
// targets: x86-m64
/* A `_Bool` vector read as a bit mask and widened back (`<N x i1>` <-> `iN`, `pmovmskb` and the broadcast-and-compare
   idiom): the casts went through the stack lane by lane, or were refused. */
extern void report(long value);
typedef _Bool b8 __attribute__((ext_vector_type(8)));
typedef _Bool b16 __attribute__((ext_vector_type(16)));
typedef _Bool b32 __attribute__((ext_vector_type(32)));
typedef signed char v8 __attribute__((vector_size(8)));
typedef signed char v16 __attribute__((vector_size(16)));
typedef signed char v32 __attribute__((vector_size(32)));
typedef short s8 __attribute__((vector_size(16)));
typedef int i4 __attribute__((vector_size(16)));

#define MASK(N, T, U) \
__attribute__((noinline)) U mask_##N(T a, T b) { return __builtin_bit_cast(U, __builtin_convertvector(a < b, b##N)); } \
__attribute__((noinline)) T widen_##N(U bits) { return __builtin_convertvector(__builtin_bit_cast(b##N, bits), T); } \
__attribute__((noinline)) T select_##N(U bits, T x, T y) { b##N m = __builtin_bit_cast(b##N, bits); T r; for (int i = 0; i < N; ++i) r[i] = m[i] ? x[i] : y[i]; return r; }
MASK(16, v16, unsigned short)
MASK(8, s8, unsigned char)

static long fold16(v16 v) { long r = 0; for (int i = 0; i < 16; ++i) r = r * 3 + v[i]; return r; }
static long fold8(s8 v) { long r = 0; for (int i = 0; i < 8; ++i) r = r * 3 + v[i]; return r; }

int main(void)
{
    v16 a = {1, 5, 3, 9, 2, 7, 7, 0, 4, 4, 8, 1, 6, 2, 9, 3}, b = {2, 4, 3, 10, 1, 8, 6, 0, 5, 3, 9, 1, 7, 1, 9, 4};
    s8 c = {1, 5, 3, 9, 2, 7, 7, 0}, d = {2, 4, 3, 10, 1, 8, 6, 0};
    report(mask_16(a, b));
    report(mask_8(c, d));
    report(fold16(widen_16(0xA5C3)));
    report(fold16(widen_16(0x8001)));
    report(fold8(widen_8(0x96)));
    report(fold16(select_16(0x0FF0, a, b)));
    report(fold8(select_8(0xB1, c, d)));
    return 0;
}
