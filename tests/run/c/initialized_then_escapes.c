// flags: -O1 | -O2 | -Os
// A callee that only writes its argument fills a local, one field is stored after it, and the local escapes to a callee the compiler
// cannot see. DSE took the call's write (size unknown) for 1 byte, the later 2-byte store for its overwrite, and deleted the call: the QB
// runtime's planar_line lost line_terms and no LINE was drawn.
extern void report(long value);

typedef struct Line {
    short first, count, step, style;
} Line;

__attribute__((noinline)) static void terms(Line *line, short n)
{
    line->count = n + 1;
    line->step = 2 * n;
    line->style = -1;
}

__attribute__((noinline)) static void use(Line *line)
{
    report(line->first);
    report(line->count);
    report(line->step);
    report(line->style);
}

static void (*volatile seen)(Line *) = use;

int main(void)
{
    Line line;

    terms(&line, 20);
    line.first = 7;
    seen(&line);
    return 0;
}
