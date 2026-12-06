/* `<2 x i64>` compares and min/max have no SSE2 instruction: LowerVSETCC builds them from `pcmpgtd` on the halves. */
#include <stdio.h>
typedef long long v2 __attribute__((vector_size(16)));
typedef unsigned long long u2 __attribute__((vector_size(16)));
#define CMP(name, type, op) \
    __attribute__((noinline)) void name(v2 *r, type *a, type *b) { *r = (v2)(*a op *b); }
CMP(gt, v2, >) CMP(lt, v2, <) CMP(ge, v2, >=) CMP(le, v2, <=) CMP(eq, v2, ==) CMP(ne, v2, !=)
CMP(ugt, u2, >) CMP(ult, u2, <) CMP(uge, u2, >=) CMP(ule, u2, <=)
__attribute__((noinline)) void negative(v2 *r, v2 *a) { *r = *a < (v2){0, 0}; }
__attribute__((noinline)) void above_minus_one(v2 *r, v2 *a) { *r = *a > (v2){-1, -1}; }
__attribute__((noinline)) void not_min(v2 *r, v2 *a) { *r = *a != (v2){-9223372036854775807LL - 1, -9223372036854775807LL - 1}; }
__attribute__((noinline)) void not_max(v2 *r, v2 *a) { *r = *a != (v2){9223372036854775807LL, 9223372036854775807LL}; }
__attribute__((noinline)) void not_zero(v2 *r, v2 *a) { *r = (*a & (v2){0x7fffffffffffffffLL, 0x7fffffffffffffffLL}) != (v2){0, 0}; }
__attribute__((noinline)) void narrow_gt(v2 *r, v2 *a, v2 *b) { *r = (*a << 32 >> 32) > (*b << 32 >> 32); }
static unsigned long long sum;
static void fold(v2 r) { sum = sum * 1000003ULL + (unsigned long long)r[0] * 31 + (unsigned long long)r[1]; }
#define BIN(f) do { v2 r; f(&r, &a, &b); fold(r); } while (0)
#define UBIN(f) do { u2 r, ua = (u2)a, ub = (u2)b; f(&r, &ua, &ub); fold((v2)r); } while (0)
#define UN(f) do { v2 r; f(&r, &a); fold(r); } while (0)
int main(void)
{
    static volatile long long edge[] = {0, 1, -1, 2, -2, 0x7fffffffLL, -0x80000000LL, 0x80000000LL, 0xffffffffLL,
        0x100000000LL, -0x100000000LL, 0x1ffffffffLL, 0x7fffffffffffffffLL, -0x7fffffffffffffffLL - 1, 0x8000000000000001ULL,
        0x00000001ffffffffLL};
    int n = sizeof edge / sizeof edge[0];
    for (int i = 0; i < n; i++) {
        v2 a = {edge[i], edge[(i * 7 + 3) % n]};
        UN(negative); UN(above_minus_one); UN(not_min); UN(not_max); UN(not_zero);
        for (int j = 0; j < n; j++) {
            v2 b = {edge[j], edge[(j * 5 + i) % n]};
            BIN(gt); BIN(lt); BIN(ge); BIN(le); BIN(eq); BIN(ne); BIN(narrow_gt);
            UBIN(ugt); UBIN(ult); UBIN(uge); UBIN(ule);
        }
    }
    printf("%llu\n", sum);
    return 0;
}
