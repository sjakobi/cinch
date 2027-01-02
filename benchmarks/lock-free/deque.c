// Plan each worker before entering the shared timing window. The runner
// supplies the same four fields for every implementation.
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

int64_t queue_plan(int64_t index, int64_t field) {
    const char *names[] = {"JOB_0", "JOB_1", "JOB_2", "JOB_3"};
    int64_t job[4];
    if (index < 0 || index >= 4 || field < 0 || field >= 4) abort();
    const char *text = getenv(names[index]);
    if (!text || sscanf(text, "%" SCNd64 " %" SCNd64 " %" SCNd64 " %" SCNd64,
                        &job[0], &job[1], &job[2], &job[3]) != 4) abort();
    return job[field];
}
