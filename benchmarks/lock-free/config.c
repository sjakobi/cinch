// Configuration and reporting only. Timing uses the dictionary benchmark's
// shared C11 window, including the same worker rendezvous in all languages.
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int64_t window_report(int64_t);

int64_t word_config(int64_t index) {
    const char *names[] = {"WORD_CASE", "WORD_THREADS", "WORD_COUNT", "WORD_PRIVATE"};
    if (index < 0 || index >= 4) abort();
    const char *value = getenv(names[index]);
    if (!value) abort();
    return strtoll(value, NULL, 10);
}

int64_t word_report(int64_t successes) {
    const int64_t attempts = word_config(1) * word_config(2);
    if (successes < 1 || successes > attempts ||
        ((word_config(0) == 1 || word_config(3) || word_config(1) == 1) &&
         successes != attempts)) return 1;
    printf("%" PRId64 "\n", successes);
    return window_report(0);
}
