typedef short v16s __attribute__((vector_size(32)));
typedef int v8i __attribute__((vector_size(32)));
typedef signed char v32c __attribute__((vector_size(32)));
int printf(const char *, ...);
__attribute__((noinline)) int word(const v16s *p, int i) { return (*p)[i]; }
__attribute__((noinline)) int dword(const v8i *p, int i) { return (*p)[i]; }
__attribute__((noinline)) int byte(const v32c *p, int i) { return (*p)[i]; }
static v16s s = {0, -1, 2, -3, 4, -5, 6, -7, 8, -9, 10, -11, 12, -13, 14, -32768};
static v8i d = {-2147483647, 1, -2, 3, -4, 5, -6, 7};
static v32c c = {0, 1, -1, 127, -128, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, -16, 17, -18, 19, -20, 21, -22, 23, -24, 25, -26, 27, -28, 29, -30, 31};
int main(void) {
    for (int i = 0; i < 16; ++i) printf("%d ", word(&s, i));
    printf("\n");
    for (int i = 0; i < 8; ++i) printf("%d ", dword(&d, i));
    printf("\n");
    for (int i = 0; i < 32; ++i) printf("%d ", byte(&c, i));
    printf("\n");
    return 0;
}
