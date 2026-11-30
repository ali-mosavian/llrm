/* a long double carried round a loop keeps its three words: exit is the number of the first wrong sum */
typedef struct { unsigned short se, pad; unsigned hi, lo; } image;
typedef union { image bits; long double value; } cell;
long double ld_phi_sum(const long double *, int);

int main(void)
{
    static const cell in[2] = { { { 0x3FFF, 0, 0xC0000000, 0 } }, { { 0x4000, 0, 0x90000000, 0 } } };
    cell r;
    r.value = ld_phi_sum(&in[0].value, 1); /* 1.5 */
    if (r.bits.se != 0x3FFF || r.bits.hi != 0xC0000000 || r.bits.lo != 0)
        return 1;
    r.value = ld_phi_sum(&in[0].value, 2); /* 1.5 + 2.25 = 3.75 */
    if (r.bits.se != 0x4000 || r.bits.hi != 0xF0000000 || r.bits.lo != 0)
        return 2;
    return 0;
}
static long sys3(long n, long a, long b, long c)
{
    register long d0 __asm__("d0") = n, d1 __asm__("d1") = a, d2 __asm__("d2") = b, d3 __asm__("d3") = c;
    __asm__ volatile("trap #0" : "+d"(d0) : "d"(d1), "d"(d2), "d"(d3) : "memory");
    return d0;
}
void _start(void)
{
    sys3(1, main(), 0, 0);
    for (;;)
        ;
}
