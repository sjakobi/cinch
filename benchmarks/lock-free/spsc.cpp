#include <rigtorp/SPSCQueue.h>
#include <cstdint>
#include <thread>

extern "C" std::int64_t window_enter(std::int64_t);
extern "C" std::int64_t window_leave(std::int64_t, std::int64_t);
extern "C" std::int64_t window_report(std::int64_t);
extern "C" std::int64_t word_config(std::int64_t);

int main() {
    const std::uint64_t capacity = word_config(0), n = word_config(2);
    rigtorp::SPSCQueue<std::uint64_t> queue(capacity);
    if (queue.capacity() != capacity) return 1;
    std::thread producer([&] {
        window_enter(2);
        for (std::uint64_t i = 0; i < n; ++i)
            while (!queue.try_push(i)) {}
        window_leave(2, 0);
    });
    std::thread consumer([&] {
        window_enter(2);
        bool valid = true;
        for (std::uint64_t i = 0; i < n; ++i) {
            std::uint64_t item;
            while (!queue.try_pop(item)) {}
            valid = valid && item == i;
        }
        window_leave(2, valid ? 0 : 1);
    });
    producer.join();
    consumer.join();
    if (queue.front()) return 2;
    return window_report(0);
}
