#include <stdatomic.h>
#include <stdint.h>

#include "dev.h"
#include "keys.h"

enum { QUEUE = 256, EXTENDED = 0x100 };

/* An entry is the character, or EXTENDED | scan. */
static uint16_t queue[QUEUE];
static atomic_uint head, tail;
static int pending_scan = -1;

void host_key_reset(void)
{
    atomic_store(&head, 0);
    atomic_store(&tail, 0);
    pending_scan = -1;
}

void host_key_push(unsigned ascii, unsigned scan)
{
    unsigned at = atomic_load_explicit(&tail, memory_order_relaxed);

    if (at - atomic_load_explicit(&head, memory_order_acquire) >= QUEUE)
        return;
    queue[at % QUEUE] = (uint16_t)(ascii ? ascii : EXTENDED | scan);
    atomic_store_explicit(&tail, at + 1, memory_order_release);
}

/* The key at the head, or -1 for an empty queue. */
static int first(void)
{
    unsigned at = atomic_load_explicit(&head, memory_order_relaxed);

    return at == atomic_load_explicit(&tail, memory_order_acquire) ? -1 : queue[at % QUEUE];
}

int host_key_waiting(void)
{
    return pending_scan >= 0 || first() >= 0;
}

int host_key_take(void)
{
    int key = pending_scan;

    if (key >= 0) {
        pending_scan = -1;
        return key;
    }
    key = first();
    if (key < 0)
        return -1;
    atomic_store_explicit(&head, atomic_load_explicit(&head, memory_order_relaxed) + 1, memory_order_release);
    if (key & EXTENDED) {
        pending_scan = key & 0xFF;
        return 0;
    }
    return key;
}

int dev_key_peek_scan(void)
{
    int key = pending_scan >= 0 ? -1 : first();

    return key >= 0 && key & EXTENDED ? key & 0xFF : -1;
}

void dev_key_discard(void)
{
    if (host_key_take() == 0)
        host_key_take();
}
