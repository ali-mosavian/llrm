/* `icmp eq (select c, a, b), b` on byte vectors was an ill-typed select of i1 over <16 x i1>. Expected: "16 11 16 11". */
#include <stdio.h>
#include <string.h>
typedef unsigned char v16 __attribute__((vector_size(16)));
v16 va, vb;
__attribute__((noinline)) int equal_lanes(int c)
{
    v16 pb = vb;
    v16 q = pb;
    if (c) q = va;
    v16 m = q == pb;
    return __builtin_reduce_add(m & 1);
}
int main(void)
{
    unsigned char a[16], b[16];
    for (int i = 0; i < 16; i++) { b[i] = i; a[i] = i < 5 ? i + 100 : i; }
    memcpy(&va, a, 16);
    memcpy(&vb, b, 16);
    printf("%d %d ", equal_lanes(0), equal_lanes(1));
    memcpy(&va, b, 16);
    printf("%d ", equal_lanes(1));
    for (int i = 0; i < 5; i++) a[i] = 99 - i;
    for (int i = 5; i < 16; i++) a[i] = i;
    memcpy(&va, a, 16);
    printf("%d\n", equal_lanes(1));
    return 0;
}
