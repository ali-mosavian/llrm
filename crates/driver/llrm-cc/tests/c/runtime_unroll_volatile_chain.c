/* A count-down loop whose chain runs through a volatile variable. */
unsigned down_oracle(int n)
{
    volatile unsigned s = 0;
    for (int i = n; i >= 0; i--) s = s + (((unsigned)i * 3u) ^ ((unsigned)i >> 2));
    return s;
}
