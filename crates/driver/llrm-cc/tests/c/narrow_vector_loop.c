/* A sum of remainders by tail recursion: the pin vectorizes it over `<2 x i32>` widened to the pmuludq ladder, 8 pshufd a trip. */
static long sum(long acc, int n)
{
    if (n == 0) return acc;
    return sum(acc + (n * 3) % 11, n - 1);
}

long run(void)
{
    return sum(0, 2000);
}
