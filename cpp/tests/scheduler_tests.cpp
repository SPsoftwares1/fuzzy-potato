#include "null_knight/bounded_scheduler.hpp"

#include <atomic>
#include <cassert>
#include <chrono>
#include <future>
#include <stdexcept>
#include <thread>

using namespace std::chrono_literals;

int main() {
    {
        null_knight::bounded_scheduler scheduler(1, 1);
        std::promise<void> release;
        auto gate = release.get_future().share();
        auto running = scheduler.submit([gate] { gate.wait(); return 7; });
        while (scheduler.pending() != 0) {
            std::this_thread::yield();
        }
        auto queued = scheduler.submit([] { return 11; });
        bool rejected = false;
        try {
            (void)scheduler.submit([] { return 13; });
        } catch (const null_knight::queue_full&) {
            rejected = true;
        }
        assert(rejected);
        release.set_value();
        assert(running.get() == 7);
        assert(queued.get() == 11);
        scheduler.shutdown();
        bool stopped = false;
        try {
            (void)scheduler.submit([] { return 0; });
        } catch (const null_knight::scheduler_stopped&) {
            stopped = true;
        }
        assert(stopped);
    }

    {
        null_knight::bounded_scheduler scheduler(2, 8);
        auto failed = scheduler.submit([]() -> int {
            throw std::runtime_error("task failure");
        });
        auto succeeding = scheduler.submit([] { return 42; });
        bool exception_seen = false;
        try {
            (void)failed.get();
        } catch (const std::runtime_error&) {
            exception_seen = true;
        }
        assert(exception_seen);
        assert(succeeding.get() == 42);
    }

    {
        null_knight::bounded_scheduler scheduler(4, 128);
        std::atomic<int> completed{0};
        for (int i = 0; i < 100; ++i) {
            (void)scheduler.submit([&completed] { completed.fetch_add(1); });
        }
        scheduler.shutdown();
        assert(completed.load() == 100);
    }
}
