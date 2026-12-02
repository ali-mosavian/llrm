/* The QB runtime on its own simulated clock (`qbclock.py build --detclock`): ticks and music run from the main
   thread's waits and polls (headless_run), not from the host tick thread, whose race with the main thread made a
   music program's count move run to run. Linked into every column; the QB objects are the product's. */
#include <stdbool.h>

void qbrt_realtime(bool yes);

/* The bytes `execcount` looks for in an image (see detclock.c). */
__attribute__((used)) const char llrm_clock_marker_qbsimclock[] = "llrm-clock-marker:qbsimclock";

__attribute__((constructor)) static void simulated_clock(void)
{
    qbrt_realtime(false);
}
