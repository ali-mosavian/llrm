extern void use(char *p);
extern void fill(long *p);

void f(void)
{
    char outer[64];
    {
        char inner[64];
        use(inner);
    }
    use(outer);
}

void count(void)
{
    long outer[8];
    {
        long inner[8];
        fill(inner);
    }
    fill(outer);
    outer[0]++;
    fill(outer);
}
