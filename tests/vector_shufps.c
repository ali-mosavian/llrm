#include <stdio.h>
typedef float f32x4 __attribute__((ext_vector_type(4)));

float in[4] = {1.5f, -2.25f, 3.125f, -4.0625f};
float out[6][4];

/* Shuffles of one input of four floats: `shufps` of it with itself. */
__attribute__((noinline)) void reverse(const f32x4 *a, f32x4 *d)
{
    *d = __builtin_shufflevector(*a, *a, 3, 2, 1, 0);
}

__attribute__((noinline)) void splat_lane(const f32x4 *a, f32x4 *d)
{
    *d = __builtin_shufflevector(*a, *a, 2, 2, 2, 2);
}

__attribute__((noinline)) void low_pairs(const f32x4 *a, f32x4 *d)
{
    *d = __builtin_shufflevector(*a, *a, 0, 1, 0, 1);
}

__attribute__((noinline)) void mixed(const f32x4 *a, f32x4 *d)
{
    *d = __builtin_shufflevector(*a, *a, 1, 0, 3, 3);
}

/* A scalar times a row: the scalar is broadcast by `shufps $0`, not stored
   lane by lane to the stack. */
__attribute__((noinline)) void scale(float s, const f32x4 *a, f32x4 *d)
{
    f32x4 v = {s, s, s, s};
    *d = *a * v;
}

__attribute__((noinline)) void splat_sum(float s, float t, f32x4 *d)
{
    f32x4 v = {s + t, s + t, s + t, s + t};
    *d = v;
}

int main(void)
{
    reverse((const f32x4 *)in, (f32x4 *)out[0]);
    splat_lane((const f32x4 *)in, (f32x4 *)out[1]);
    low_pairs((const f32x4 *)in, (f32x4 *)out[2]);
    mixed((const f32x4 *)in, (f32x4 *)out[3]);
    scale(2.5f, (const f32x4 *)in, (f32x4 *)out[4]);
    splat_sum(1.25f, 0.5f, (f32x4 *)out[5]);
    for (int r = 0; r < 6; ++r)
        for (int i = 0; i < 4; ++i)
            printf("%g ", out[r][i]);
    printf("\n");
    return 0;
}
