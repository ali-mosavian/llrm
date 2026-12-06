/* sfm16_float's loop in small: float lanes read at a 44-byte stride, folded
 * with NaN canonicalization, a float to int and an int to float. */
#include <stdio.h>

struct row { unsigned v[11]; };
static struct row V[64];

static float bits(unsigned u) { union { unsigned u; float f; } x; x.u = u; return x.f; }
static unsigned canon(float f) { union { unsigned u; float f; } x; if (f != f) return 0x7FC00000u; x.f = f; return x.u; }

__attribute__((noinline)) int fold(int n)
{
    unsigned acc = 0;
    for (int i = 0; i < n; ++i) {
        float a = bits(V[i].v[0]), b = bits(V[i].v[1]);
        acc += canon(a + b) + 3 * canon(a - b) + 5 * canon(a * b) + 7 * canon(a / b);
        if (((V[i].v[0] >> 23) & 0xFF) < 157) acc += (int)a;
        acc += canon((float)(int)V[i].v[1]);
    }
    return (int)acc;
}

int main(void)
{
    for (int i = 0; i < 64; ++i) {
        V[i].v[0] = 0x3f800000u + (unsigned)i * 0x00123457u;
        V[i].v[1] = 0x40000000u ^ ((unsigned)i * 0x0089abcdu);
    }
    printf("%d\n", fold(64));
    return 0;
}
