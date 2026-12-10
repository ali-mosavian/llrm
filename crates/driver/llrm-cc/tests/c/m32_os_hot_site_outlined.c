/* A small static helper reached from a loop and from other functions: the pin
   inlines every copy; the loop's copy keeps its operands live across the call
   in the loop and they spill. */
typedef struct { unsigned a, b, c; } Triple;
typedef struct { unsigned count, size, first; unsigned char **pages; unsigned used; } Table;

extern Triple make(const Table *t, unsigned id);
extern void touch(unsigned);

static const unsigned char none[16];

static inline const unsigned char *slot(const Table *t, unsigned i)
{
    return i && i < t->used ? t->pages[i >> 10] + t->size * (i & 1023) : none;
}

unsigned first_of(const Table *t, unsigned i) { return slot(t, i)[0]; }
unsigned second_of(const Table *t, unsigned i) { return slot(t, i)[1]; }
unsigned third_of(const Table *t, unsigned i) { touch(i); return slot(t, i)[2]; }

unsigned collect(const Table *t, unsigned i, Triple *out, unsigned max)
{
    const unsigned n = i ? slot(t, i)[3] : 0;
    unsigned k = 0;

    for (; k < n && k < max; k++)
        out[k] = make(t, *(const unsigned *)(slot(t, i) + 4 + 4 * k));
    return k;
}
