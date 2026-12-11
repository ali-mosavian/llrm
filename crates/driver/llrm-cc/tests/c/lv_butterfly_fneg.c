/* A radix-2 butterfly with a twiddle at a stride: the pin vectorizes it (VF 4, cost 43 against 43 scalar). */
float re[256], im[256], tw_re[128], tw_im[128];
void butterfly(int i, int half, int stride)
{
    for (int j = 0; j < half; ++j) {
        float ar = re[i + j], ai = im[i + j], br = re[i + j + half], bi = im[i + j + half];
        float tr = tw_re[j * stride] * br - tw_im[j * stride] * bi;
        float ti = tw_re[j * stride] * bi + tw_im[j * stride] * br;
        re[i + j] = (ar + tr) * 0.5f;
        im[i + j] = (ai + ti) * 0.5f;
        re[i + j + half] = (ar - tr) * 0.5f;
        im[i + j + half] = (ai - ti) * 0.5f;
    }
}
