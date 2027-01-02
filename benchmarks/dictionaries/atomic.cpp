#include <atomic>
#include <cstdint>
#include <cstdlib>
#include <thread>
#include <vector>

#ifdef WINDOW
extern "C" std::int64_t window_enter(std::int64_t);
extern "C" std::int64_t window_leave(std::int64_t, std::int64_t);
extern "C" std::int64_t window_report(std::int64_t);
#endif

int main(int argc, char **argv) {
    if (argc != 3) return 2;
    const auto count = std::atoll(argv[1]);
    const int workers = std::atoi(argv[2]);
    std::atomic<std::int64_t> cell{0};
    auto bump = [&] {
#ifdef WINDOW
        std::int64_t sum = 0;
        window_enter(workers);
#endif
        for (long long i = 0; i < count; ++i) {
#ifdef RETURNED
            sum += cell.fetch_add(1, std::memory_order_relaxed);
#else
            cell.fetch_add(1, std::memory_order_relaxed);
#endif
        }
#ifdef WINDOW
        window_leave(workers, sum);
#endif
    };
    if (workers == 1) {
        bump();
    } else {
        std::vector<std::thread> threads;
        for (int i = 0; i < workers; ++i) threads.emplace_back(bump);
        for (auto &t : threads) t.join();
    }
    const auto n = count * workers;
    if (cell.load(std::memory_order_relaxed) != n) return 1;
#ifdef RETURNED
    return window_report(static_cast<std::uint64_t>(n) * (n - 1) / 2);
#elif defined(WINDOW)
    return window_report(0);
#else
    return 0;
#endif
}
