#include <atomic>
#include <cstdint>
#include <cstdlib>
#include <thread>
#include <vector>
#include <boost/lockfree/stack.hpp>
#include <rigtorp/MPMCQueue.h>
#include <taskflow/core/tsq.hpp>

using std::int64_t;
using std::uint64_t;
using Stack = boost::lockfree::stack<uint64_t, boost::lockfree::capacity<8>>;

extern "C" int64_t window_enter(int64_t);
extern "C" int64_t window_leave(int64_t, int64_t);
extern "C" int64_t word_config(int64_t);
extern "C" int64_t queue_plan(int64_t, int64_t);
extern "C" int64_t window_report(int64_t);

int main() {
    const uint64_t depth = word_config(0), n = word_config(2);
    const int64_t workers = word_config(1);
    const bool separate = word_config(3);
    rigtorp::MPMCQueue<uint64_t> queue(depth);
    Stack shared;
    // Taskflow stores task pointers. Use addresses within one allocation
    // as word-sized tickets. No task body or indirection is timed.
    static_assert(sizeof(void*) == sizeof(uint64_t));
    std::vector<char> tickets(queue_plan(0, 0) == 4 ? n + 1 : 0);
    tf::BoundedTaskQueue<char*, 3> deque;
    auto worker = [&](int64_t index) {
        const auto role = queue_plan(index, 0);
        const uint64_t start = queue_plan(index, 1), count = queue_plan(index, 2);
        uint64_t quota = queue_plan(index, 3), sum = 0, value;
        Stack local;
        auto& stack = separate ? local : shared;
        window_enter(workers);
        switch (role) {
        case 0:
            for (auto first = start; first < start + count; first += depth) {
                for (auto i = first; i < first + depth; ++i)
                    if (!queue.try_push(i)) std::abort();
                for (auto i = first; i < first + depth; ++i) {
                    if (!queue.try_pop(value) || value != i) std::abort();
                    sum += value;
                }
            }
            break;
        case 1:
            for (auto i = start; i < start + count; ++i)
                while (!queue.try_push(i)) {}
            break;
        case 2:
            for (uint64_t i = 0; i < count; ++i) {
                while (!queue.try_pop(value)) {}
                sum += value;
            }
            break;
        case 3:
            for (auto i = start; i < start + count; ++i) {
                if (!stack.push(i) || !stack.pop(value)) std::abort();
                sum += value;
            }
            break;
        case 4:
            for (auto i = start; i < start + count;) {
                const bool sent = deque.try_push(tickets.data() + i);
                if (quota && (!sent || (i & 1) == 0)) {
                    if (auto* item = deque.pop()) {
                        sum += item - tickets.data();
                        --quota;
                    }
                }
                i += sent;
            }
            while (quota) {
                if (auto* item = deque.pop()) {
                    sum += item - tickets.data();
                    --quota;
                }
            }
            break;
        case 5:
            for (uint64_t i = 0; i < count; ++i) {
                char* item;
                while (!(item = deque.steal())) {}
                sum += item - tickets.data();
            }
            break;
        default:
            std::abort();
        }
        window_leave(workers, sum);
    };
    if (workers == 1) {
        worker(0);
    } else {
        std::vector<std::thread> team;
        for (int64_t i = 0; i < workers; ++i) team.emplace_back(worker, i);
        for (auto& t : team) t.join();
    }
    return window_report(n * (n + 1) / 2);
}
