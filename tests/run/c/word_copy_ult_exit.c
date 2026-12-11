// flags: -O2 | -O3
// targets: x86-m64
// A word copy whose exit test is `ult` of the stepped induction (`i += 8; i < n`) is vectorized behind a trip-count check and a memory check. Run with n = 0, n not a multiple of 8, and a destination that overlaps the source.
extern void report(long value);

typedef unsigned long long uword;

__attribute__((noinline)) void cpy(char *to, char *entry, uword bytes) {
    for (uword i = 0; i < bytes; i += sizeof(uword))
        *(uword *)(to + i) = *(uword *)(entry + i);
}

static unsigned char buffer[512] __attribute__((aligned(16)));

static long sum(unsigned char *p, int n) {
    unsigned s = 0;
    for (int i = 0; i < n; i++) s = (s * 31 + p[i]) & 0x7fffffffu;
    return (long)s;
}

int main(void) {
    static const unsigned lengths[] = {0, 1, 8, 9, 31, 32, 33, 64, 100, 129};
    for (unsigned k = 0; k < sizeof lengths / sizeof *lengths; k++) {
        for (int i = 0; i < 512; i++) buffer[i] = (unsigned char)(i * 7 + k);
        cpy((char *)buffer + 256, (char *)buffer, lengths[k]);
        report(sum(buffer, 512));
    }
    for (unsigned k = 0; k < sizeof lengths / sizeof *lengths; k++) {
        for (int i = 0; i < 512; i++) buffer[i] = (unsigned char)(i * 7 + k);
        cpy((char *)buffer + 8, (char *)buffer, lengths[k]);
        report(sum(buffer, 512));
    }
    for (unsigned k = 0; k < sizeof lengths / sizeof *lengths; k++) {
        for (int i = 0; i < 512; i++) buffer[i] = (unsigned char)(i * 7 + k);
        cpy((char *)buffer, (char *)buffer + 16, lengths[k]);
        report(sum(buffer, 512));
    }
    // Distances from source to destination at and around the check's edges: 0 is safe, 1..31 bytes ahead conflicts, 32 is safe, behind is safe.
    static const int offsets[] = {0, 24, 32, 40, -8, -24, -32, -40};
    for (unsigned o = 0; o < sizeof offsets / sizeof *offsets; o++) {
        for (unsigned k = 0; k < sizeof lengths / sizeof *lengths; k++) {
            for (int i = 0; i < 512; i++) buffer[i] = (unsigned char)(i * 7 + k);
            cpy((char *)buffer + 128 + offsets[o], (char *)buffer + 128, lengths[k]);
            report(sum(buffer, 512));
        }
    }
    return 0;
}
