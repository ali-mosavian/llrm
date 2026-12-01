/* exit 0 when llrm's layout of `long double` agrees with gcc's on every probe, else the probe's number + 1 */
int layout(int);
int layout_gcc(int);
int main(void)
{
    for (int what = 0; what < 7; what++)
        if (layout(what) != layout_gcc(what))
            return what + 1;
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
    int r = main();
    sys3(1, r, 0, 0);
    for (;;)
        ;
}
