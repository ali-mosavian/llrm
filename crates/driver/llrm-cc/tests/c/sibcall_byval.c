#include <stdio.h>

struct Big { long a, b, c, d; };
struct Small { long a, b; };

__attribute__((noinline)) long big_sum(struct Big s) { return s.a + s.b * 10 + s.c * 100 + s.d * 1000; }
__attribute__((noinline)) long two_sum(struct Big x, struct Big y) { return x.a - y.a + 10 * (x.d - y.d); }
__attribute__((noinline)) long small_sum(struct Small s) { return s.a + s.b * 10; }

long forward(struct Big s) { return big_sum(s); }
long swapped(struct Big x, struct Big y) { return two_sum(y, x); }
long same_pair(struct Big x, struct Big y) { return two_sum(x, y); }
long changed(struct Big s) { s.a = 7; return big_sum(s); }
long narrower(struct Big s) { return small_sum(*(struct Small *)&s); }
long local_copy(struct Big s) { struct Big t = s; t.b = 9; return big_sum(t); }

int main(void)
{
    struct Big x = {1, 2, 3, 4}, y = {5, 6, 7, 8};
    printf("%ld %ld %ld %ld %ld %ld\n", forward(x), swapped(x, y), same_pair(x, y), changed(x), narrower(x),
           local_copy(x));
    return 0;
}
