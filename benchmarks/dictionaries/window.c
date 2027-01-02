// One measurement window per process. All three languages use these same
// boundaries. Keep synchronization and validation off the measured cell.
#define _POSIX_C_SOURCE 200809L
#include <inttypes.h>
#include <sched.h>
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

static atomic_int arrivals, completions;
static atomic_int_fast64_t start;
static atomic_uint_fast64_t checksum;
static int64_t elapsed;

static int64_t now(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) abort();
    return (int64_t)t.tv_sec * 1000000000 + t.tv_nsec;
}

int64_t window_enter(int64_t workers) {
    if (atomic_fetch_add(&arrivals, 1) + 1 == workers) {
        atomic_store(&start, now());
    } else {
        const int64_t deadline = now() + 10000000000LL;
        while (!atomic_load(&start)) {
            if (now() > deadline) {
                fputs("workers failed to rendezvous\n", stderr);
                exit(3);
            }
            sched_yield();
        }
    }
    return 0;
}

int64_t window_leave(int64_t workers, int64_t sum) {
    if (atomic_fetch_add(&completions, 1) + 1 == workers)
        elapsed = now() - atomic_load(&start);
    atomic_fetch_add(&checksum, (uint64_t)sum);
    return 0;
}

// Called after all worker joins. The previous values must permute [0, n).
int64_t window_report(int64_t expected_sum) {
    if (elapsed <= 0 || atomic_load(&checksum) != (uint64_t)expected_sum) return 1;
    printf("%" PRId64 "\n", elapsed);
    return 0;
}
