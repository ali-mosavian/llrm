/* A byte store down a column of a converted float row: the pin vectorizes it. */
unsigned char planes[1024][256];
float tmp[8192];
void rows(int x, int n)
{
    for (int y = 0; y < n; ++y) {
        float v = tmp[y * 8 + x] * 0.5f + 128.5f;
        planes[y][x] = (unsigned char)(int)v;
    }
}
