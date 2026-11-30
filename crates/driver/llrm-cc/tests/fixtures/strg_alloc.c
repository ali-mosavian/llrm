// QB string.c reduced: `alloc` (inline cost 135) called from `cat`.
typedef unsigned short u16;
typedef unsigned Addr;

struct Allo { Addr strings, arrays; };
struct Strg { struct Allo *allo; int fault; };
struct Tail { u16 len, owner; };

[[gnu::noinline]] void gc(struct Strg *sg);
[[gnu::noinline]] void fault_error(int fault, int code);
extern unsigned char mem[];

static Addr fit(struct Strg *sg, u16 len)
{
    const Addr c = sg->allo->strings - len - 4;
    return sg->allo->arrays < c ? c : 0;
}

Addr alloc(struct Strg *sg, u16 len)
{
    Addr c = fit(sg, len);
    if (!c) {
        gc(sg);
        c = fit(sg, len);
        if (!c)
            fault_error(sg->fault, 7);
    }
    sg->allo->strings = c;
    *(struct Tail *)&mem[c + len] = (struct Tail){.len = len, .owner = 0};
    return c;
}

Addr cat(struct Strg *sg, u16 left, u16 right)
{
    const unsigned n = left + right;
    if (n > 32767)
        fault_error(sg->fault, 15);
    return alloc(sg, (u16)n) + left;
}
