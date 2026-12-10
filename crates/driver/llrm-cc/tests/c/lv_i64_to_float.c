/* A widened i64 -> float conversion: the pin prices it (8 at 2 lanes) and vectorizes. */
long long src[4096];
float dst[4096];
void convert(int n)
{
    for (int i = 0; i < n; ++i)
        dst[i] = (float)src[i] * 0.5f;
}
