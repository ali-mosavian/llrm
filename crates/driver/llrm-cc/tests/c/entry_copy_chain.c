extern int probe(void *s, const char *pre, const char *text, int proc, long *out);

int eval(void *s, const char *text, int proc, long *out) {
    return probe(s, "PRINT ", text, proc, out);
}
