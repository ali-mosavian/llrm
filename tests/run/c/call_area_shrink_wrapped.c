// flags: -O1 | -O2 | -Os
// targets: x86-m16 x86-m32 x86-m64
/* QuickrBasic's lh_take_from_strings: the cold path calls with its argument stored at [esp], the registers are saved
   past the entry (shrink-wrapped) and one of them where the exit both paths share needs it, at the entry above the
   call area. m32 -Os stored the argument over that saved register (8038 for 8004). */
extern void report(long value);
typedef unsigned long uword;
typedef struct LhEntry { uword size; unsigned char type, file; void *owner; } LhEntry;
enum { HEADER = sizeof(LhEntry), FOOTER = sizeof(uword), FREE = 1 };
char arena[256];
char *heap_low = arena + 192, *heap_top = arena + 192;
uword tail = 4, taken;
__attribute__((noinline)) uword give_tail(void) { return tail; }
__attribute__((noinline)) void take(uword room) { taken += room; }
static LhEntry *make(void *at, uword size, int type)
{
    LhEntry *entry = at;
    entry->size = size; entry->type = type; entry->file = 0; entry->owner = 0;
    *(uword *)((char *)at + size - FOOTER) = size;
    return entry;
}
static LhEntry *next(const LhEntry *entry) { return (LhEntry *)((char *)entry + entry->size); }
__attribute__((noinline)) int wrapped(void)
{
    uword room = give_tail();
    if (room < HEADER + FOOTER) {
        take(room);
        return 0;
    }
    heap_low -= room;
    make(heap_low, room, FREE);
    if (heap_low + room != heap_top && next((LhEntry *)heap_low)->type == FREE)
        make(heap_low, room + next((LhEntry *)heap_low)->size, FREE);
    return 1;
}
__attribute__((noinline)) int opaque(int v) { return v * 7 + 3; }
__attribute__((noinline)) int caller(int k) {
  int x = opaque(k), y = opaque(x), z = opaque(y);
  int r = wrapped();
  return r ^ x ^ (y << 1) ^ (z << 2);
}
int main(void)
{
    report(caller(5));
    tail = 40;
    report(caller(6));
    report(taken);
    return 0;
}
