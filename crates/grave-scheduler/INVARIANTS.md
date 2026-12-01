# Grave Scheduler invariants

- Worker count is fixed at construction and must be nonzero.
- Admission queue capacity is bounded; submit blocks when it is full.
- Queue capacity counts queued work, not currently executing jobs.
- Accepted work is drained before workers stop.
- Jobs execute outside the receiver mutex.
- A panic inside a job is caught and does not terminate that worker.
- Shutdown joins worker threads and is idempotent.
- Queue capacity zero is supported as rendezvous admission.

## Benchmark

Run: `cargo bench -p grave-scheduler --bench throughput`

The benchmark is a simple throughput smoke measurement; compare results only under documented hardware, workload and load conditions.
