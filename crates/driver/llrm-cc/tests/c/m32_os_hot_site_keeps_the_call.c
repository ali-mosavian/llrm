// The -Os size guard (SZ1) holds at a hot site too. The yield there (SZ1-HOT, dropped)
// inlined both calls of the loop below; m32 -Os paid +23 B net with it.
int a[65];
int o[512];

static int mix(int v)
{
    return ((v * 5) ^ (v >> 3)) + (v & 7);
}

void f(int m)
{
    for (int r = 0; r < m; r++)
        for (int x = 0; x < 64; x++) {
            o[x] = mix(a[x]);
            o[64 + x] = mix(a[x] + 1);
        }
}

void cold(int x)
{
    o[x] = mix(a[x] + 9);
}
