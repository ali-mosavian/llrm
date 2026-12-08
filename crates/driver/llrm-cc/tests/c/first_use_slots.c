extern void use(char *p);

void f(void)
{
    char outer[64];
    {
        char inner[64];
        use(inner);
    }
    use(outer);
}
