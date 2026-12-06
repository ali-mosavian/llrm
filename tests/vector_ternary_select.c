#include <math.h>
#include <stdio.h>
#include <string.h>
typedef float f4 __attribute__((ext_vector_type(4)));

float in[16] = {-0.0f, 0.0f, 3.0f, 254.99f, 255.0f, 255.5f, 1e30f, -1e30f, NAN, -NAN, INFINITY, -INFINITY, 2.0f, 4.0f, -3.0f, 100.0f};
float out[3][16];

/* clang spells a vector ternary as a sign test of a sign-extended compare. */
__attribute__((noinline)) void clamp(const f4 *p, f4 *hi, f4 *lo, f4 *both)
{
    f4 c = {255.0f, 255.0f, 255.0f, 255.0f};
    f4 z = {3.0f, 3.0f, 3.0f, 3.0f};
    for (int i = 0; i < 4; ++i) {
        f4 x = p[i];
        hi[i] = x >= c ? c : x;
        lo[i] = x <= z ? z : x;
        both[i] = x > c ? c : (x < z ? z : x);
    }
}

int main(void)
{
    clamp((const f4 *)in, (f4 *)out[0], (f4 *)out[1], (f4 *)out[2]);
    unsigned long long sum = 0;
    for (int r = 0; r < 3; ++r)
        for (int i = 0; i < 16; ++i) {
            unsigned bits;
            memcpy(&bits, &out[r][i], 4);
            sum = sum * 1000003u + bits;
        }
    printf("%llu\n", sum);
    return 0;
}
