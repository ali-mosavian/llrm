/* A small recursive function called with a constant: below the pin's 500-instruction minimum for the specializer. */
extern void report(long value);

static int fib(int n)
{
    if (n < 2) return n;
    return fib(n - 1) + fib(n - 2);
}

int main(void)
{
    report(fib(20));
    return 0;
}
