/* A small self-recursive helper (the NL wrap) called from a loop: gcc copies it into the loop, the pin refuses a recursive callee. */
typedef struct {
    unsigned char mode, col, wrap, diff;
    unsigned short n;
    unsigned char *buf;
} Out;

extern int check(Out *o);
extern void emit(Out *o, unsigned char c);
extern void flush(Out *o);

void put(Out *o, unsigned char c)
{
    if (o->mode & 1) {
        if (o->n < 60000)
            o->buf[o->n++] = c;
        return;
    }
    if (o->mode & 2) {
        if (check(o) != c)
            o->diff = 1;
        return;
    }
    if (c != 10 && o->col >= o->wrap)
        put(o, 10);
    o->col++;
    if (c == 10)
        o->col = 0;
    emit(o, c);
    if (o->n > 4000)
        flush(o);
}

void puts_n(Out *o, const unsigned char *p, unsigned short n)
{
    for (unsigned short i = 0; i < n; i++)
        put(o, p[i]);
}
