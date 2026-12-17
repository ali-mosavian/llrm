unsigned long long pick(unsigned long long w, unsigned long long shape)
{
    return shape == 3 ? w >> 29 : w;
}

int negate(int x, int c)
{
    return c ? -x : x;
}
