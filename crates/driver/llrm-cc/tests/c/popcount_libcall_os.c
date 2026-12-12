#include <stdio.h>

__attribute__((noinline)) int ones64(unsigned long long x) { return __builtin_popcountll(x); }
__attribute__((noinline)) int ones32(unsigned x) { return __builtin_popcount(x); }

int main(void)
{
    static const unsigned long long v[] = {0, 1, 0xff, 0x8000000000000000ull, 0x5555555555555555ull, ~0ull};
    for (int i = 0; i < 6; i++)
        printf("%d %d\n", ones64(v[i]), ones32((unsigned)v[i]));
    return 0;
}
