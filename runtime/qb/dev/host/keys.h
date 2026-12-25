/* The keyboard of a host: a queue of keys as a PC's, a character or an extended key's scan code. The keyboard operations
   that only look at the queue (dev_key_peek_scan, dev_key_discard) are in keys.c; headless and sdl say what a read
   that finds no key does.

   Threads: one writer (host_key_push) and one reader (the program, all the rest). */
#ifndef QB_HOST_KEYS_H
#define QB_HOST_KEYS_H

/* No keys. Before the writer starts. */
void host_key_reset(void);

/* A character, or with `ascii` 0 the extended key `scan`; a full queue loses it. */
void host_key_push(unsigned ascii, unsigned scan);

/* Whether host_key_take has a byte. */
int host_key_waiting(void);

/* The next byte: a character, or a 0 and then the scan code; -1 if there is none. */
int host_key_take(void);

#endif
