#include <array>
#include <atomic>
#include <cstdint>
#include <cstdlib>
#include <memory>
#include <thread>
#include <vector>

using std::int64_t;
using Snapshot = std::array<std::uint64_t, 8>;
extern "C" int64_t window_enter(int64_t);
extern "C" int64_t window_leave(int64_t, int64_t);
extern "C" int64_t word_config(int64_t);
extern "C" int64_t window_report(int64_t);

int main() {
    const auto writers = word_config(0), workers = word_config(1), n = word_config(2);
    Snapshot ones;
    ones.fill(UINT64_MAX);
    const std::shared_ptr<const Snapshot> versions[] = {
        std::make_shared<const Snapshot>(), std::make_shared<const Snapshot>(ones)
    };
    std::atomic<std::shared_ptr<const Snapshot>> store(versions[0]);
    auto worker = [&](int64_t role) {
        window_enter(workers);
        if (role < writers) {
            for (int64_t i = 0; i < n; ++i)
                store.store(versions[1 - (i & 1)], std::memory_order_release);
        } else {
            for (int64_t i = 0; i < n; ++i) {
                auto snapshot = store.load(std::memory_order_acquire);
                if (*snapshot != *versions[0] && *snapshot != *versions[1]) std::abort();
            }
        }
        window_leave(workers, 0);
    };
    if (workers == 1) {
        worker(0);
    } else {
        std::vector<std::thread> team;
        for (int64_t i = 0; i < workers; ++i) team.emplace_back(worker, i);
        for (auto& t : team) t.join();
    }
    if (*store.load() != *versions[writers == 0 ? 0 : (n & 1)]) return 1;
    return window_report(0);
}
