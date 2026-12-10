/* A byte sum: the vector total is the upper half added onto the lower, then `psadbw`. */
unsigned char count_quotes(const unsigned char *p, unsigned long n)
{
    unsigned char c = 0;
    for (unsigned long i = 0; i < n; i++)
        c += p[i] == '"';
    return c;
}

/* Whole vectors, no remainder: the total is the main loop's. */
unsigned char count_fixed(const unsigned char *p)
{
    unsigned char c = 0;
    for (unsigned long i = 0; i < 4096; i++)
        c += p[i] == '"';
    return c;
}
