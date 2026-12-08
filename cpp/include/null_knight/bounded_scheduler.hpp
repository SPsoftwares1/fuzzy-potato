#pragma once

#include <condition_variable>
#include <cstddef>
#include <deque>
#include <exception>
#include <functional>
#include <future>
#include <mutex>
#include <memory>
#include <stdexcept>
#include <thread>
#include <type_traits>
#include <utility>
#include <vector>

namespace null_knight {

class queue_full final : public std::runtime_error {
public:
    queue_full() : std::runtime_error("bounded scheduler queue is full") {}
};

class scheduler_stopped final : public std::runtime_error {
public:
    scheduler_stopped() : std::runtime_error("scheduler is stopped") {}
};

class bounded_scheduler final {
public:
    bounded_scheduler(std::size_t worker_count, std::size_t queue_capacity)
        : capacity_(queue_capacity) {
        if (worker_count == 0) {
            throw std::invalid_argument("worker_count must be greater than zero");
        }
        if (queue_capacity == 0) {
            throw std::invalid_argument("queue_capacity must be greater than zero");
        }

        try {
            workers_.reserve(worker_count);
            for (std::size_t i = 0; i < worker_count; ++i) {
                workers_.emplace_back([this] { worker_loop(); });
            }
        } catch (...) {
            {
                std::lock_guard lock(mutex_);
                stopping_ = true;
            }
            ready_.notify_all();
            for (auto& worker : workers_) {
                if (worker.joinable()) {
                    worker.join();
                }
            }
            throw;
        }
    }

    bounded_scheduler(const bounded_scheduler&) = delete;
    bounded_scheduler& operator=(const bounded_scheduler&) = delete;
    bounded_scheduler(bounded_scheduler&&) = delete;
    bounded_scheduler& operator=(bounded_scheduler&&) = delete;

    ~bounded_scheduler() { shutdown(); }

    template <class Function>
    auto submit(Function&& function)
        -> std::future<std::invoke_result_t<std::decay_t<Function>&>> {
        using result_type = std::invoke_result_t<std::decay_t<Function>&>;
        auto task = std::make_shared<std::packaged_task<result_type()>>(
            std::forward<Function>(function));
        auto result = task->get_future();

        {
            std::lock_guard lock(mutex_);
            if (stopping_) {
                throw scheduler_stopped();
            }
            if (queue_.size() >= capacity_) {
                throw queue_full();
            }
            queue_.emplace_back([task] { (*task)(); });
        }
        ready_.notify_one();
        return result;
    }

    void shutdown() noexcept {
        {
            std::lock_guard lock(mutex_);
            stopping_ = true;
        }
        ready_.notify_all();
        for (auto& worker : workers_) {
            if (worker.joinable()) {
                worker.join();
            }
        }
    }

    [[nodiscard]] std::size_t pending() const {
        std::lock_guard lock(mutex_);
        return queue_.size();
    }

    [[nodiscard]] std::size_t capacity() const noexcept { return capacity_; }

private:
    void worker_loop() noexcept {
        for (;;) {
            std::function<void()> task;
            {
                std::unique_lock lock(mutex_);
                ready_.wait(lock, [this] { return stopping_ || !queue_.empty(); });
                if (queue_.empty()) {
                    if (stopping_) {
                        return;
                    }
                    continue;
                }
                task = std::move(queue_.front());
                queue_.pop_front();
            }
            try {
                task();
            } catch (...) {
                // packaged_task transports callable exceptions through its future.
                // This guard isolates unexpected wrapper failures from the worker.
            }
        }
    }

    const std::size_t capacity_;
    mutable std::mutex mutex_;
    std::condition_variable ready_;
    std::deque<std::function<void()>> queue_;
    std::vector<std::thread> workers_;
    bool stopping_{false};
};

} // namespace null_knight
