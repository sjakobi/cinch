// Optional Linux link-time probe for parser-benchmark.cinch. The four clock
// reads bracket parsing and tree release. Only the initiating thread's
// outermost parMap calls count, including scheduling and joining workers.
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int64_t __real_cinch_clock_monotonic_ns(void);
int64_t __real_cinch_par_map_array(int64_t, int64_t, int64_t);

static _Thread_local int clocks, inside;
static _Thread_local int64_t start, stop, calls, first, last, total;

int64_t __wrap_cinch_par_map_array(int64_t f, int64_t arr, int64_t cls) {
    if (clocks != 1 || inside)
        return __real_cinch_par_map_array(f, arr, cls);
    inside = 1;
    int64_t begin = __real_cinch_clock_monotonic_ns();
    int64_t result = __real_cinch_par_map_array(f, arr, cls);
    last = __real_cinch_clock_monotonic_ns();
    if (calls++ == 0)
        first = begin;
    total += last - begin;
    inside = 0;
    return result;
}

int64_t __wrap_cinch_clock_monotonic_ns(void) {
    int64_t now = __real_cinch_clock_monotonic_ns();
    switch (++clocks) {
    case 1:
        start = now;
        break;
    case 2:
        stop = now;
        break;
    case 4: {
        // Keep file I/O outside both intervals. The Python driver compares
        // the first field with the probe's own parse interval.
        FILE *out = fopen("map-ns.txt", "w");
        if (!out || fprintf(out, "%" PRId64 " %" PRId64 " %" PRId64 " %" PRId64 " %" PRId64 "\n",
                            stop - start, calls, calls ? first - start : 0,
                            total, calls ? stop - last : 0) < 0 || fclose(out))
            exit(7);
        break;
    }
    }
    return now;
}
