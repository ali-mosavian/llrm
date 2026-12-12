struct S { struct E *items; unsigned count; char pad[84]; char running; };
struct E { char p[48]; void (*stop)(void); char q[24]; };
void stop(struct S *s)
{
    if (!s->running) return;
    s->running = 0;
    for (unsigned i = 0; i < s->count; i++) {
        struct E *e = (struct E *)((char *)s->items + 80 * i);
        if (e->stop) e->stop();
    }
}
