extern int sink(int);
extern char *grab(int);
static void scan(const char *t, int fill, int *lines, int *links)
{
    int a = 0, b = 0;
    for (const char *p = t; *p; p++) {
        if (*p == '\n') { a++; if (fill) sink(a); }
        else if (*p == '[') { b++; if (fill) sink(-b); }
        else if (*p == ']' && b) b--;
        else if (*p == '\t') { a += 2; }
        else if (*p == '{') { a += sink(1); b += sink(2); }
    }
    *lines = a;
    *links = b;
}
int load(const char *t, int *x, int *y)
{
    int lines, links;
    scan(t, 0, &lines, &links);
    char *buf = grab(lines + 1);
    if (!buf) return 0;
    scan(t, 1, x, y);
    return links;
}
