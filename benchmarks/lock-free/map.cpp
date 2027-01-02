#include <cstdint>
#include <cstdlib>
#include <mutex>
#include <thread>
#include <vector>
#include <parallel_hashmap/phmap.h>

using std::int64_t;
using std::uint32_t;
using Map = phmap::parallel_flat_hash_map_m<uint32_t, uint32_t>;

extern "C" int64_t window_enter(int64_t);
extern "C" int64_t window_leave(int64_t, int64_t);
extern "C" int64_t word_config(int64_t);
extern "C" int64_t window_report(int64_t);

static void prepare(Map& table) {
    table.reserve(2048);
    for (uint32_t key = 0; key < 1024; ++key)
        if (!table.emplace(key, key).second) std::abort();
}

int main() {
    const auto workers = word_config(1), n = word_config(2);
    const bool separate = word_config(3);
    Map shared;
    prepare(shared);
    auto worker = [&](uint32_t index) {
        Map local;
        if (separate) prepare(local);
        auto& table = separate ? local : shared;
        const uint32_t offset = index * 251;
        window_enter(workers);
        for (uint32_t i = 0; i < n; ++i) {
            const uint32_t key = (i + offset) & 1023;
            if ((i & 15) == 0) {
                const uint32_t old = key | (i & 1024);
                if (!table.modify_if(key, [&](auto& entry) {
                    if (entry.second != old) std::abort();
                    entry.second = old ^ 1024;
                })) std::abort();
            } else if (!table.if_contains(key, [&](const auto& entry) {
                if ((entry.second & ~1024u) != key) std::abort();
            })) std::abort();
        }
        window_leave(workers, 0);
    };
    if (workers == 1) {
        worker(0);
    } else {
        std::vector<std::thread> team;
        for (uint32_t i = 0; i < workers; ++i) team.emplace_back(worker, i);
        for (auto& t : team) t.join();
    }
    return window_report(0);
}
