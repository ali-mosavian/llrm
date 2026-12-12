/* A bump allocator whose cold path walks a block list, then calls out: the
   size, the arena and the rounded size are live across the call. */
typedef unsigned long size_t;
extern void *grow(void *, size_t);
extern void *memset(void *, int, size_t);

struct block { struct block *next; char *end; };
struct arena { struct block *first, *cur; char *top; size_t chunk; };

static struct block *next_block(struct arena *a, size_t n)
{
    struct block *b = a->cur ? a->cur->next : a->first;
    for (; b; b = b->next) {
        if ((size_t)(b->end - (char *)(b + 1)) >= n) {
            a->cur = b;
            a->top = (char *)(b + 1);
            return b;
        }
    }
    size_t want = n > a->chunk ? n : a->chunk;
    b = grow(0, want + sizeof *b);
    if (!b)
        return 0;
    b->next = 0;
    b->end = (char *)(b + 1) + want;
    if (a->cur)
        a->cur->next = b;
    else
        a->first = b;
    a->cur = b;
    a->top = (char *)(b + 1);
    return b;
}

void *take(struct arena *a, size_t size)
{
    size_t n = (size + 15) & ~(size_t)15;
    if ((!a->cur || (size_t)(a->cur->end - a->top) < n) && !next_block(a, n))
        return 0;
    void *p = a->top;
    a->top += n;
    memset(p, 0, size);
    return p;
}
