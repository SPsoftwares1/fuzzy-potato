#include "null_knight/bounded_scheduler.hpp"

#include <chrono>
#include <cstdint>
#include <iostream>
#include <vector>

int main() {
    constexpr std::size_t task_count = 100000;
    null_knight::bounded_scheduler scheduler(4, task_count);
    std::vector<std::future<std::uint64_t>> results;
    results.reserve(task_count);

    const auto start = std::chrono::steady_clock::now();
    for (std::size_t i = 0; i < task_count; ++i) {
        results.emplace_back(scheduler.submit([i] {
            return static_cast<std::uint64_t>(i) * 3U;
        }));
    }

    std::uint64_t checksum = 0;
    for (auto& result : results) {
        checksum += result.get();
    }
    scheduler.shutdown();

    const auto elapsed = std::chrono::steady_clock::now() - start;
    const auto milliseconds =
        std::chrono::duration_cast<std::chrono::milliseconds>(elapsed).count();
    std::cout << "tasks=" << task_count << " workers=4 queue_capacity="
              << task_count << " elapsed_ms=" << milliseconds
              << " checksum=" << checksum << '\n';
}
