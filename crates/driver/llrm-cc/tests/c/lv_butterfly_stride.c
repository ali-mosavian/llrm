/* A butterfly with a run-time twiddle stride (DEVIATE LV-SYMSTRIDE: ours does not version on stride == 1; the strided
   loads are scalarized per lane, right for any stride). `fg`: distinct globals, as stft_single; `fp`: pointers that may
   overlap. Stride 1, 2, 3 and m = 256 (half 128) are all run; the hash is compared against -O0. */
#include <stdio.h>
float re[1024], im[1024], twr[1024], twi[1024], buf[2048];
void fg(int half, int stride) {
    for (int j = 0; j < half; ++j) {
        float br = re[j + half], bi = im[j + half];
        float tr = twr[j * stride] * br - twi[j * stride] * bi;
        float ti = twr[j * stride] * bi + twi[j * stride] * br;
        re[j] = (re[j] + tr) * 0.5f;
        im[j] = (im[j] + ti) * 0.5f;
        re[j + half] = (re[j] - tr) * 0.5f;
        im[j + half] = (im[j] - ti) * 0.5f;
    }
}
void fp(float *r, float *i, const float *tr_, const float *ti_, int half, int stride) {
    for (int j = 0; j < half; ++j) {
        float br = r[j + half], bi = i[j + half];
        float tr = tr_[j * stride] * br - ti_[j * stride] * bi;
        float ti = tr_[j * stride] * bi + ti_[j * stride] * br;
        r[j] = (r[j] + tr) * 0.5f;
        i[j] = (i[j] + ti) * 0.5f;
        r[j + half] = (r[j] - tr) * 0.5f;
        i[j + half] = (i[j] - ti) * 0.5f;
    }
}
static unsigned long long h = 1469598103934665603ULL;
static void mix(const float *p, int n) {
    for (int k = 0; k < n; ++k) { unsigned v; __builtin_memcpy(&v, &p[k], 4); h = (h ^ v) * 1099511628211ULL; }
}
static void fill(float *p, int n, int seed) { for (int k = 0; k < n; ++k) p[k] = (float)((k * seed) % 101) - 50.0f; }
int main(void) {
    static const int halves[] = {1, 2, 3, 4, 5, 7, 8, 9, 15, 16, 17, 40, 127, 128, 129};
    for (unsigned a = 0; a < sizeof halves / sizeof *halves; ++a)
        for (int stride = 1; stride <= 3; ++stride) {
            int half = halves[a];
            fill(re, 1024, 37); fill(im, 1024, 41); fill(twr, 1024, 43); fill(twi, 1024, 47);
            fg(half, stride);
            mix(re, 400); mix(im, 400);
            for (int mode = 0; mode < 4; ++mode) {
                fill(buf, 2048, 37);
                float *r = buf, *i = buf + 400, *a_ = buf + 800, *b_ = buf + 1200;
                if (mode == 1) a_ = r + 1;
                if (mode == 2) b_ = i + half;
                if (mode == 3) { a_ = r + half; b_ = i + 2; }
                fp(r, i, a_, b_, half, stride);
                mix(buf, 2048);
            }
        }
    printf("%llu\n", h);
    return 0;
}
