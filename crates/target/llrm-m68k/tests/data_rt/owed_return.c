int owed(int, int);
int six(int a, int b, int c, int d, int e, int f) { return a + b + c + d + e + f; }
void fill(int *p) { p[0] = 1; p[1] = 2; p[2] = 3; p[3] = 4; }
static long sys3(long n,long a,long b,long c){register long d0 __asm__("d0")=n,d1 __asm__("d1")=a,d2 __asm__("d2")=b,d3 __asm__("d3")=c;__asm__ volatile("trap #0":"+d"(d0):"d"(d1),"d"(d2),"d"(d3):"memory");return d0;}
static int __attribute__((noinline)) guarded(void)
{
    volatile int guard[4] = { 7, 7, 7, 7 };
    int r = owed(0, 5);
    return r == 10 && guard[0] == 7 && guard[1] == 7 && guard[2] == 7 && guard[3] == 7 && owed(1, 2) == 13;
}
int main(void) { return guarded() ? 0 : 1; }
void _start(void){ int r = main(); sys3(1, r, 0, 0); for(;;); }
