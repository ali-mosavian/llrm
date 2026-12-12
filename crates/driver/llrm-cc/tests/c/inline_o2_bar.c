typedef struct { const unsigned char *p, *end, *word; } Cur;

static int wc(int c)
{
    return (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9') || c == '_';
}

static void blanks(Cur *c)
{
    while (c->p < c->end && (*c->p == ' ' || *c->p == '\t'))
        c->p++;
}

static void word(Cur *c, char *w)
{
    blanks(c);
    c->word = c->p;
    unsigned n = 0;
    while (c->p < c->end && (wc(*c->p) || *c->p == '$')) {
        if (n < 31)
            w[n++] = (char)(*c->p & 0xDF);
        c->p++;
    }
    w[n] = 0;
}

int then(Cur c)
{
    char w[32];
    int k = 0;
    while (c.p < c.end) {
        word(&c, w);
        k += w[0];
        c.p++;
    }
    return k;
}

int count(Cur c, int *out)
{
    char w[32];
    int k = 0;
    for (int i = 0; i < 8; i++) {
        word(&c, w);
        out[i] = w[0];
        k += w[1];
    }
    return k;
}
