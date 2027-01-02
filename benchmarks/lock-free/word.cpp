#include <atomic>
#include <cstdint>
#include <cstdlib>
#include <thread>
#include <vector>

extern "C" std::int64_t window_enter(std::int64_t);
extern "C" std::int64_t window_leave(std::int64_t, std::int64_t);
extern "C" std::int64_t word_config(std::int64_t);
extern "C" std::int64_t word_report(std::int64_t);

using Cell = std::atomic<std::uint64_t>;
using std::int64_t;
using std::uint64_t;
using std::memory_order_acquire;
using std::memory_order_relaxed;
using std::memory_order_release;

[[gnu::noinline]] static int64_t measure(Cell& cell, int64_t mode, int index, int64_t n, int64_t& balance) {
    int64_t wins = 0;
    switch (mode) {
    case 0:
        for (int64_t i = 0; i < n; ++i) {
            auto old = cell.load(memory_order_relaxed);
            if (old == UINT64_MAX) std::abort();
            wins += cell.compare_exchange_strong(old, old + 1, memory_order_relaxed);
        }
        break;
    case 1:
        for (int64_t i = 0; i < n; ++i) {
            const uint64_t bit = uint64_t{1} << index;
            if (cell.fetch_or(bit, memory_order_release) & bit) std::abort();
            wins += __builtin_popcountll(cell.exchange(0, memory_order_acquire));
        }
        break;
    case 2:
        for (int64_t i = 0; i < n; ++i) {
            auto old = cell.load(memory_order_relaxed);
            if (!old) std::abort();
            if (cell.compare_exchange_strong(old, old & (old - 1), memory_order_acquire,
                                             memory_order_relaxed)) {
                const uint64_t bit = uint64_t{1} << __builtin_ctzll(old);
                if (cell.fetch_or(bit, memory_order_release) & bit) std::abort();
                ++wins;
            }
        }
        break;
    case 3: {
        int64_t taken = 0;
        for (int64_t i = 0; i < n; ++i) {
            uint64_t empty = 0;
            wins += cell.compare_exchange_strong(empty, 1, memory_order_release, memory_order_relaxed);
            const auto payload = cell.exchange(0, memory_order_acquire);
            if (payload > 1) std::abort();
            taken += payload;
        }
        balance = wins - taken;
        break;
    }
    default:
        std::abort();
    }
    return wins;
}

int main() {
    const auto mode = word_config(0), workers = word_config(1), n = word_config(2);
    const bool separate = word_config(3);
    const uint64_t initial = mode == 2 ? UINT64_MAX : 0;
    Cell shared(initial);
    std::vector<int64_t> totals(workers);
    auto worker = [&](int index) {
        Cell local(initial);
        int64_t balance = 0;
        window_enter(workers);
        auto wins = measure(separate ? local : shared, mode, index, n, balance);
        window_leave(workers, balance);
        if (mode == 0 && separate && local.load(memory_order_relaxed) != uint64_t(wins))
            std::abort();
        totals[index] = wins;
    };
    if (workers == 1) {
        worker(0);
    } else {
        std::vector<std::thread> threads;
        for (int i = 0; i < workers; ++i) threads.emplace_back(worker, i);
        for (auto& t : threads) t.join();
    }
    int64_t wins = 0;
    for (auto count : totals) wins += count;
    if (mode == 0 && !separate && shared.load(memory_order_relaxed) != uint64_t(wins))
        return 1;
    return word_report(wins);
}
