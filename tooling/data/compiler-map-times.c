// Linux link-time probe for bench_compiler_scaling.py. Time the outer
// parallel calls of the first participant only. Nested calls (including
// work stolen by another thread) are already inside the outer interval.
#define _GNU_SOURCE
#include <inttypes.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/syscall.h>
#include <time.h>
#include <unistd.h>

int64_t __real_cinch_par_map_array(int64_t f, int64_t arr, int64_t cls);

static _Atomic long initiator;
static _Thread_local int inside;
static int64_t calls, wall_ns, cpu_ns;

static int64_t now_ns(clockid_t id) {
    struct timespec ts;
    clock_gettime(id, &ts);
    return ts.tv_sec * INT64_C(1000000000) + ts.tv_nsec;
}

#ifdef CINCH_MAP_TIMELINE
// The interval before a map includes the preceding report's cost. The
// constructor and destructor omit process startup and teardown outside C.
static int64_t last_wall, last_cpu;

__attribute__((constructor)) static void start_timeline(void) {
    last_wall = now_ns(CLOCK_MONOTONIC);
    last_cpu = now_ns(CLOCK_PROCESS_CPUTIME_ID);
}

static void interval(const char *site, int64_t begin, int64_t cpu,
                     int64_t end, int64_t end_cpu) {
    fprintf(stderr, "cinch-interval: %s %" PRId64 " %" PRId64 " %" PRId64 " %" PRId64 "\n",
            site, begin - last_wall, cpu - last_cpu, end - begin, end_cpu - cpu);
    last_wall = end;
    last_cpu = end_cpu;
}
#endif

// All three parallel primitives use three word arguments and return a word.
typedef int64_t (*parallel_fn)(int64_t, int64_t, int64_t);

static int64_t time_call(const char *site, parallel_fn run, int64_t f, int64_t arr, int64_t cls) {
    (void)site;
    if (inside)
        return run(f, arr, cls);
    long tid = syscall(SYS_gettid);
    long unset = 0;
    if (atomic_load(&initiator) != tid &&
        !atomic_compare_exchange_strong(&initiator, &unset, tid))
        return run(f, arr, cls);

    inside = 1;
    int64_t begin = now_ns(CLOCK_MONOTONIC);
    int64_t cpu = now_ns(CLOCK_PROCESS_CPUTIME_ID);
    int64_t result = run(f, arr, cls);
    int64_t end_cpu = now_ns(CLOCK_PROCESS_CPUTIME_ID);
    int64_t end = now_ns(CLOCK_MONOTONIC);
    cpu_ns += end_cpu - cpu;
    wall_ns += end - begin;
#ifdef CINCH_MAP_TIMELINE
    interval(site, begin, cpu, end, end_cpu);
#endif
    calls++;
    inside = 0;
    return result;
}

int64_t __wrap_cinch_par_map_array(int64_t f, int64_t arr, int64_t cls) {
    return time_call("other", __real_cinch_par_map_array, f, arr, cls);
}

#ifdef CINCH_MAP_TIMELINE
// Each temporary object refers to its own shim. No unwinding, symbol
// addresses or knowledge of the runtime closure layout is required.
int64_t cinch_par_both(int64_t, int64_t, int64_t);
int64_t cinch_par_tabulate(int64_t, int64_t, int64_t);
#define PAR_SITE(id, site, entry) \
    int64_t cinch_map_site_##id(int64_t x, int64_t y, int64_t z) { \
        return time_call(site, entry, x, y, z); \
    }
#define MAP_SITE(id, site) PAR_SITE(id, site, __real_cinch_par_map_array)
#include "map-sites.h"
#endif

// Count only the separate allocation run. Unique in-capacity appends can
// bypass this runtime entry entirely. A replacement copies or moves the
// live range, including the case of a legitimate capacity increase.
static int count_copies;
static _Atomic uint64_t replacements, elements;

__attribute__((constructor)) static void setup_counters(void) {
    count_copies = getenv("CINCH_ALLOC_STATS") != NULL;
}

int64_t __real_cinch_slots_ensure_unique(int64_t, int64_t, int64_t, int64_t);

int64_t __wrap_cinch_slots_ensure_unique(int64_t store, int64_t offset, int64_t length,
                                         int64_t capacity) {
    if (!count_copies)
        return __real_cinch_slots_ensure_unique(store, offset, length, capacity);
    int64_t result = __real_cinch_slots_ensure_unique(store, offset, length, capacity);
    if (result != store) {
        atomic_fetch_add_explicit(&replacements, 1, memory_order_relaxed);
        atomic_fetch_add_explicit(&elements, length, memory_order_relaxed);
    }
    return result;
}

// This entry consumes its input. Only inspect the live result, whose
// length is the number of bytes copied on a replacement. Explicit
// capacity growth uses a separate copy and is outside this counter.
static _Atomic uint64_t byte_copies, copied_bytes;
int64_t __real_cinch_bytes_ensure_unique(int64_t);
int64_t cinch_bytes_len(int64_t);

int64_t __wrap_cinch_bytes_ensure_unique(int64_t store) {
    int64_t result = __real_cinch_bytes_ensure_unique(store);
    if (count_copies && result != store) {
        atomic_fetch_add_explicit(&byte_copies, 1, memory_order_relaxed);
        atomic_fetch_add_explicit(&copied_bytes, cinch_bytes_len(result), memory_order_relaxed);
    }
    return result;
}

__attribute__((destructor)) static void report_maps(void) {
#ifdef CINCH_MAP_TIMELINE
    int64_t wall = now_ns(CLOCK_MONOTONIC);
    int64_t cpu = now_ns(CLOCK_PROCESS_CPUTIME_ID);
    interval("end", wall, cpu, wall, cpu);
#endif
    if (count_copies) {
        fprintf(stderr, "cinch-slots: %" PRIu64 " %" PRIu64 "\n",
                atomic_load(&replacements), atomic_load(&elements));
        fprintf(stderr, "cinch-bytes: %" PRIu64 " %" PRIu64 "\n",
                atomic_load(&byte_copies), atomic_load(&copied_bytes));
    }
    fprintf(stderr, "cinch-maps: %" PRId64 " %" PRId64 " %" PRId64 "\n",
            calls, wall_ns, cpu_ns);
}
