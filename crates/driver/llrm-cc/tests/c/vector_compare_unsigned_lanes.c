/* Unsigned compares of 8, 16 and 32-bit lanes: LowerVSETCC makes pminub+pcmpeqb or psubus+pcmpeq where the pin does, else flips the signs. */
#include <stdio.h>
typedef unsigned char u8x __attribute__((vector_size(16)));
typedef unsigned short u16x __attribute__((vector_size(16)));
typedef unsigned int u32x __attribute__((vector_size(16)));
typedef signed char s8x __attribute__((vector_size(16)));
typedef short s16x __attribute__((vector_size(16)));
typedef int s32x __attribute__((vector_size(16)));
#define VAR(name, T, R, op) __attribute__((noinline)) void name(R *r, T *a, T *b) { *r = (R)(*a op *b); }
#define ALL(p, T, R) VAR(p##_ugt, T, R, >) VAR(p##_ult, T, R, <) VAR(p##_uge, T, R, >=) VAR(p##_ule, T, R, <=) VAR(p##_eq, T, R, ==) VAR(p##_ne, T, R, !=)
ALL(b, u8x, s8x) ALL(w, u16x, s16x) ALL(d, u32x, s32x)
__attribute__((noinline)) void b_ult_c(s8x *r, u8x *a) { *r = (s8x)(*a < (u8x){26,26,26,26,26,26,26,26,26,26,26,26,26,26,26,26}); }
__attribute__((noinline)) void b_ugt_c(s8x *r, u8x *a) { *r = (s8x)(*a > (u8x){96,96,96,96,96,96,96,96,96,96,96,96,96,96,96,96}); }
__attribute__((noinline)) void b_ult_0(s8x *r, u8x *a) { *r = (s8x)(*a < (u8x){0}); }
__attribute__((noinline)) void b_ugt_max(s8x *r, u8x *a) { *r = (s8x)(*a > (u8x){255,255,255,255,255,255,255,255,255,255,255,255,255,255,255,255}); }
__attribute__((noinline)) void w_ult_c(s16x *r, u16x *a) { *r = (s16x)(*a < (u16x){26,26,26,26,26,26,26,26}); }
__attribute__((noinline)) void w_ugt_c(s16x *r, u16x *a) { *r = (s16x)(*a > (u16x){96,96,96,96,96,96,96,96}); }
__attribute__((noinline)) void b_ult_low(s8x *r, u8x *a, u8x *b) { u8x x = *a & 127, y = *b & 127; *r = (s8x)(x < y); }
__attribute__((noinline)) void b_ne_min(s8x *r, s8x *a) { *r = (s8x)(*a != (s8x){-128,-128,-128,-128,-128,-128,-128,-128,-128,-128,-128,-128,-128,-128,-128,-128}); }
__attribute__((noinline)) void d_ne_max(s32x *r, s32x *a) { *r = (s32x)(*a != (s32x){2147483647, 2147483647, 2147483647, 2147483647}); }
static unsigned long long sum;
static void fold(const unsigned char *p) { for (int i = 0; i < 16; i++) sum = sum * 1000003ULL + p[i]; }
#define V(f, A, B) do { s8x r; f((void *)&r, (void *)&A, (void *)&B); fold((const unsigned char *)&r); } while (0)
#define U(f, A) do { s8x r; f((void *)&r, (void *)&A); fold((const unsigned char *)&r); } while (0)
#define ALLCALL(p, A, B) V(p##_ugt, A, B); V(p##_ult, A, B); V(p##_uge, A, B); V(p##_ule, A, B); V(p##_eq, A, B); V(p##_ne, A, B)
int main(void)
{
    static const unsigned edge[] = {0, 1, 2, 25, 26, 27, 95, 96, 97, 126, 127, 128, 129, 254, 255, 256, 257, 32767, 32768, 32769, 65534, 65535, 0x7fffffffu, 0x80000000u, 0x80000001u, 0xfffffffeu, 0xffffffffu};
    int n = sizeof edge / sizeof edge[0];
    for (int i = 0; i < n; i++)
        for (int j = 0; j < n; j++) {
            u8x ab, bb; u16x aw, bw; u32x ad, bd;
            for (int k = 0; k < 16; k++) { ab[k] = edge[(i + k) % n]; bb[k] = edge[(j + 3 * k) % n]; }
            for (int k = 0; k < 8; k++) { aw[k] = edge[(i + k) % n]; bw[k] = edge[(j + 3 * k) % n]; }
            for (int k = 0; k < 4; k++) { ad[k] = edge[(i + k) % n]; bd[k] = edge[(j + 3 * k) % n]; }
            ALLCALL(b, ab, bb); ALLCALL(w, aw, bw); ALLCALL(d, ad, bd);
            U(b_ult_c, ab); U(b_ugt_c, ab); U(b_ult_0, ab); U(b_ugt_max, ab); U(w_ult_c, aw); U(w_ugt_c, aw);
            V(b_ult_low, ab, bb); U(b_ne_min, ab); U(d_ne_max, ad);
        }
    printf("%llu\n", sum);
    return 0;
}
