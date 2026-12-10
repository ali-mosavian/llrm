extern unsigned char rsum4(const unsigned char *), rsum8(const unsigned char *), rsum16(const unsigned char *);
int main(void)
{
    unsigned char b[16];
    int bad = 0;
    for (unsigned seed = 1; seed < 4000; seed++) {
        unsigned x = seed * 2654435761u;
        for (int i = 0; i < 16; i++) {
            x = x * 1664525u + 1013904223u;
            b[i] = (unsigned char)(x >> 24);
        }
        unsigned char s4 = 0, s8 = 0, s16 = 0;
        for (int i = 0; i < 16; i++) {
            s16 = (unsigned char)(s16 + b[i]);
            if (i < 8) s8 = (unsigned char)(s8 + b[i]);
            if (i < 4) s4 = (unsigned char)(s4 + b[i]);
        }
        bad += rsum4(b) != s4;
        bad += rsum8(b) != s8;
        bad += rsum16(b) != s16;
    }
    return bad != 0;
}
