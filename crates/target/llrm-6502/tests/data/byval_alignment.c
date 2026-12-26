// Structs asked to be aligned to 2, 4 and 8, passed by value between odd-sized ones: a bit for each copy that is
// not, 8 for wrong bytes.
typedef struct { char a[3]; } odd;
typedef struct __attribute__((aligned(2))) { char a[3]; } two;
typedef struct __attribute__((aligned(4))) { char a[5]; } four;
typedef struct __attribute__((aligned(8))) { char a[5]; } eight;

static odd none = {{1, 2, 3}};
static two at2 = {{1, 2, 3}};
static four at4 = {{1, 2, 3, 4, 5}};
static eight at8 = {{1, 2, 3, 4, 5}};

// volatile: the address as it is, not what the compiler knows of it
static volatile unsigned seen;
static unsigned low(const volatile void *p, unsigned mask)
{
    seen = (unsigned)p;
    return (seen & mask) != 0;
}

__attribute__((noinline)) static unsigned take(odd p, two q, odd r, four s, odd t, eight u)
{
    unsigned wrong = (p.a[2] ^ 3) | (q.a[2] ^ 3) | (r.a[2] ^ 3) | (s.a[4] ^ 5) | (t.a[2] ^ 3) | (u.a[4] ^ 5);
    return low(&q, 1) | low(&s, 3) << 1 | low(&u, 7) << 2 | (wrong != 0) << 3;
}

__attribute__((noinline)) static unsigned nested(unsigned char depth)
{
    return take(none, at2, none, at4, none, at8) | (depth ? nested(depth - 1) : 0);
}

int main(void)
{
    return nested(3);
}
