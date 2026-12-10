#define N 1200
unsigned char a[N], b[N];

/* The index of the first difference: the vectorized scan exits early. */
int first_difference(void)
{
    for (int i = 0; i < N; i++)
        if (a[i] != b[i])
            return i;
    return -1;
}
