/* The keyboard queue of a host (runtime/qb/dev/host/keys.h) with a typist on its own thread, as the headless main has: the
   program must read every key typed, in order. */
#include <pthread.h>
#include <stdatomic.h>
#include <stdio.h>

#include "dev.h"
#include "headless.h"

enum { KEYS = 2000000, BEHIND = 100, EXTENDED_EVERY = 7, F1 = 0x3B };

static atomic_int consumed;

static char letter(int at)
{
    return (char)('a' + at % 26);
}

static void *typist(void *unused)
{
    (void)unused;
    for (int at = 0; at < KEYS; at++) {
        char text[2] = {letter(at), 0};

        while (at - atomic_load(&consumed) > BEHIND)
            ;
        if (at % EXTENDED_EVERY == 0)
            headless_type_extended(F1);
        else
            headless_type(text);
    }
    return 0;
}

static unsigned char next_byte(void)
{
    while (!dev_key_ready())
        ;
    return dev_key_read();
}

int main(void)
{
    pthread_t thread;

    headless_reset();
    pthread_create(&thread, 0, typist, 0);
    for (int at = 0; at < KEYS; at++) {
        int extended = at % EXTENDED_EVERY == 0;
        int first = next_byte(), second = extended ? next_byte() : 0;

        if (first != (extended ? 0 : letter(at)) || (extended && second != F1)) {
            printf("key %d read as %d %d\n", at, first, second);
            return 1;
        }
        atomic_store(&consumed, at + 1);
    }
    pthread_join(thread, 0);
    puts("ok");
    return 0;
}
