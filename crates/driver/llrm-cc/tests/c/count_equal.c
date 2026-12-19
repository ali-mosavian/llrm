/* A count of equal bytes: `x + zext(cmpeq)` is `x - cmpeq`, one `psubb`. */
unsigned char count_quotes(const unsigned char *p, unsigned long n)
{
    unsigned char c = 0;
    for (unsigned long i = 0; i < n; i++)
        c += p[i] == '"';
    return c;
}

/* The fold read the lane type of a scalar and panicked ("a vector type"):
   a QB module, select.c, program.c and four more refused. */
unsigned long add_low_bit(unsigned long x, unsigned long y)
{
    return x + (y & 1);
}
