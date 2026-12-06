/* The 64-bit byte swap and bit reversal at x86-64: `BSWAP64r` had no instruction form, so both stopped the compile with
   `Emit(Unmapped("BSWAP64r"))`. */
#include <stdio.h>
__attribute__((noinline)) unsigned long long swap64(unsigned long long x)
{
    return __builtin_bswap64(x);
}
__attribute__((noinline)) unsigned long long rev64(unsigned long long x)
{
    return __builtin_bitreverse64(x);
}
__attribute__((noinline)) unsigned swap32(unsigned x)
{
    return __builtin_bswap32(x);
}
__attribute__((noinline)) unsigned short swap16(unsigned short x)
{
    return __builtin_bswap16(x);
}
int main(void)
{
    unsigned long long v[] = {0, 1, 0x0102030405060708ULL, 0xfedcba9876543210ULL, ~0ULL};
    for (int i = 0; i < 5; i++)
        printf("%llx %llx %x %x\n", swap64(v[i]), rev64(v[i]), swap32((unsigned)v[i]), swap16((unsigned short)v[i]));
    return 0;
}
