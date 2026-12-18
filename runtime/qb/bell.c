/* The bell, apart from console.c, which every program links: only a program that writes
   to the screen rings it, and the tone needs the clock and the speaker's ports. */
#include "cndriver.h"
#include "dev.h"

#define DAY 8640000L
enum { BEEP_HERTZ = 800, BEEP_LENGTH = 25 /* hundredths of a second */ };

/* A tone for a quarter of a second, on the text screen and on the graphics screen alike. */
void cn_bell(void)
{
    long start = dev_clock();

    dev_tone(BEEP_HERTZ);
    while ((dev_clock() - start + DAY) % DAY < BEEP_LENGTH)
        ;
    dev_tone(0);
}
