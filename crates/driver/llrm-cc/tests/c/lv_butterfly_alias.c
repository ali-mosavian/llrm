/* The twiddles and the data are pointers that may overlap: the loop is vectorized only behind a runtime check. */
void f(float *re, float *im, const float *tw_re, const float *tw_im, int half, int stride)
{
    for (int j = 0; j < half; ++j) {
        float br = re[j + half], bi = im[j + half];
        float tr = tw_re[j * stride] * br - tw_im[j * stride] * bi;
        float ti = tw_re[j * stride] * bi + tw_im[j * stride] * br;
        re[j] = (re[j] + tr) * 0.5f;
        im[j] = (im[j] + ti) * 0.5f;
        re[j + half] = (re[j] - tr) * 0.5f;
        im[j + half] = (im[j] - ti) * 0.5f;
    }
}
