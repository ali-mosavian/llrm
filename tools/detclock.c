/* A fixed clock for A/B execution counts (`execcount.detclock_link_args`): every clock read advances a fixed step and
   an interval timer fires on that clock, so a program that polls the time (QB's evnt_poll, localtime) or ticks on
   SIGALRM (QB's 18.2 Hz ptick) runs the same instructions every run, with its polls and ticks still firing.
   Compiled without _TIME_BITS: the plain names take the native structs, and 32-bit glibc's time64 names take
   their own. */
#include <signal.h>
#include <stdint.h>
#include <sys/time.h>
#include <time.h>

enum { STEP_NS = 1000000 };
/* The bytes `execcount` looks for in an image: another wrap of clock_gettime is not this clock, and a stripped
   image keeps them. */
__attribute__((used)) const char llrm_clock_marker_detclock[] = "llrm-clock-marker:detclock";
static const int64_t EPOCH = 1767225600; /* 2026-01-01T00:00:00Z */
static uint64_t now_ns, alarm_at, alarm_every; /* alarm_at 0: no timer armed */

static uint64_t step(void)
{
    now_ns += STEP_NS;
    if (alarm_at && now_ns >= alarm_at) {
        alarm_at = alarm_every ? alarm_at + alarm_every : 0;
        raise(SIGALRM);
    }
    return now_ns;
}

static void arm(int which, uint64_t first, uint64_t every)
{
    if (which != ITIMER_REAL)
        return;
    alarm_every = every;
    alarm_at = first ? now_ns + first : 0;
}

int __wrap_clock_gettime(clockid_t clock, struct timespec *ts)
{
    (void)clock;
    const uint64_t at = step();
    ts->tv_sec = (time_t)(EPOCH + (int64_t)(at / 1000000000u));
    ts->tv_nsec = (long)(at % 1000000000u);
    return 0;
}

int __wrap_setitimer(int which, const struct itimerval *set, struct itimerval *old)
{
    if (old)
        *old = (struct itimerval){{0, 0}, {0, 0}};
    arm(which, (uint64_t)set->it_value.tv_sec * 1000000000u + (uint64_t)set->it_value.tv_usec * 1000u,
        (uint64_t)set->it_interval.tv_sec * 1000000000u + (uint64_t)set->it_interval.tv_usec * 1000u);
    return 0;
}

#if __SIZEOF_LONG__ == 4
/* glibc's __timespec64: the 32-bit nanoseconds sit beside 32 bits of padding, in byte order. */
struct timespec64 {
    int64_t tv_sec;
#if __BYTE_ORDER__ == __ORDER_BIG_ENDIAN__
    int32_t pad, tv_nsec;
#else
    int32_t tv_nsec, pad;
#endif
};
struct timeval64 { int64_t tv_sec, tv_usec; };
struct itimerval64 { struct timeval64 it_interval, it_value; };

int __wrap___clock_gettime64(clockid_t clock, struct timespec64 *ts)
{
    (void)clock;
    const uint64_t at = step();
    ts->tv_sec = EPOCH + (int64_t)(at / 1000000000u);
    ts->pad = 0;
    ts->tv_nsec = (int32_t)(at % 1000000000u);
    return 0;
}

int __wrap___setitimer64(int which, const struct itimerval64 *set, struct itimerval64 *old)
{
    if (old)
        *old = (struct itimerval64){{0, 0}, {0, 0}};
    arm(which, (uint64_t)set->it_value.tv_sec * 1000000000u + (uint64_t)set->it_value.tv_usec * 1000u,
        (uint64_t)set->it_interval.tv_sec * 1000000000u + (uint64_t)set->it_interval.tv_usec * 1000u);
    return 0;
}
#endif
