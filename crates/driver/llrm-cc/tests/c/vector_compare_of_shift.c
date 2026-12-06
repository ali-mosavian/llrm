/* `icmp ne (lshr x, 1), 0` of a v4i32 or v8i16 stored all zeros: the fold made an i1 where a <N x i1> was due. */
#include <stdio.h>
#include <string.h>
typedef int v4 __attribute__((vector_size(16)));
typedef unsigned u4 __attribute__((vector_size(16)));
typedef short v8 __attribute__((vector_size(16)));
typedef unsigned short u8 __attribute__((vector_size(16)));
__attribute__((noinline)) void shifted4(v4 *r, v4 *a) { *r = (v4)((u4)*a >> 1) != (v4){0, 0, 0, 0}; }
__attribute__((noinline)) void shifted8(v8 *r, v8 *a) { *r = (v8)((u8)*a >> 1) != (v8){0, 0, 0, 0, 0, 0, 0, 0}; }
__attribute__((noinline)) void shifted_eq(v4 *r, v4 *a) { *r = (v4)((u4)*a >> 3) == (v4){5, 5, 5, 5}; }
int main(void)
{
    v4 a = {0, 1, 2, 40}, r4;
    v8 b = {0, 1, 2, 3, 0x4000, 0x7fff, -1, 5}, r8;
    int t4[4];
    short t8[8];
    shifted4(&r4, &a);
    memcpy(t4, &r4, 16);
    shifted8(&r8, &b);
    memcpy(t8, &r8, 16);
    for (int i = 0; i < 4; i++) printf("%d ", t4[i]);
    for (int i = 0; i < 8; i++) printf("%d ", t8[i]);
    shifted_eq(&r4, &a);
    memcpy(t4, &r4, 16);
    for (int i = 0; i < 4; i++) printf("%d%c", t4[i], i == 3 ? '\n' : ' ');
    return 0;
}
