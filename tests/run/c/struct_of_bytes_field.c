/* A struct of three chars holds 3 bytes and aligns as a char: m68k's `a:0:16` made it 4, so the field after it sat a byte past clang's
   offsetof and QuickrBasic on m68k printed nothing. */
#include <stddef.h>
extern void report(long value);

struct three { char a, b, c; };
struct holder { short h; struct three t; char last; };

static char *__attribute__((noinline)) last_of(struct holder *p) { return &p->last; }

int main(void)
{
    struct holder two[2] = { { 1, { 2, 3, 4 }, 5 }, { 6, { 7, 8, 9 }, 10 } };
    report(last_of(&two[0]) - (char *)&two[0]);
    report(offsetof(struct holder, last));
    report(*last_of(&two[1]));
    report(sizeof(struct holder));
    return 0;
}
