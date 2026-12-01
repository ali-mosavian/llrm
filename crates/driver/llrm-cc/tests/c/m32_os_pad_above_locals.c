__attribute__((regparm(3))) extern void fault(int, int);

int padded(int *p)
{
    volatile int a = *p;
    volatile int b = a + 1;
    if (b == 7)
        fault(a, 5);
    return a + b;
}
