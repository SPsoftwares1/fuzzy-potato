# Job-targeted engineering evidence — 2026-12-07

This issue file translates verified job requirements into implementable portfolio evidence. It does not claim production experience or completed work.

## Target roles

- Render — Software Engineer, Cloud Infrastructure: https://jobs.ashbyhq.com/render/a22230e6-803d-4e2e-82f8-ff5f500cdc3d/
- Render — Software Engineer, Compute Infrastructure: https://jobs.ashbyhq.com/render/af5b6699-2e4a-47de-99f7-664baa738190
- Render — Software Engineer, Network Infrastructure: https://jobs.ashbyhq.com/render/88cb74a4-bc28-40b1-b792-d3041e3e17d3
- WorkOS — Infrastructure Engineer, SRE: https://jobs.ashbyhq.com/workos/cff5a16f-fd1c-4b64-9b66-8a8321122375/
- ClickHouse — Senior Site Reliability Engineer: https://jobs.ashbyhq.com/clickhouse/6b2709a0-ee6b-481a-b72c-87a669acd055
- Temporal — Senior Software Engineer, Infrastructure Foundations: https://temporal.io/careers/1929137d-1aef-4eae-9490-b934a90bc2ab
- Netflix — Distributed Systems Engineer (L5), Compute: https://explore.jobs.netflix.net/careers?pid=790317912171
- NVIDIA — AI Infrastructure Engineer, NVIS: https://nvidia.wd5.myworkdayjobs.com/en-US/NVIDIAExternalCareerSite/job/US-TX-Remote/AI-Infrastructure-Engineer---NVIS_JR2030522
- Replit — Senior Site Reliability Engineer: https://jobs.ashbyhq.com/replit/9936ea0d-071a-4b51-8154-fdde89ded616
- SherlockTalent — Rust Systems Engineer (remote-first; contract $85–$120/hr): https://www.sherlocktalent.com/job/7376-rust-systems-engineer/

## Prioritized requirements translated into repository evidence

### P0 — bounded C++20 worker pool / scheduler
Job signals: concurrency, backpressure, safe rollouts, resource management, throughput and latency, failure isolation.

Acceptance evidence:
- Bounded FIFO queue with explicit capacity and deterministic full-queue behavior.
- Fixed worker count; no unbounded thread creation.
- Submit returns a typed result/future; task exceptions are isolated and surfaced to the submitter.
- Shutdown modes: drain accepted work and cancel pending work; both are race-tested.
- No task executes after shutdown completion.
- Tests cover queue saturation, concurrent submitters, task exceptions, shutdown races, zero workers/invalid configuration, and exactly-once completion.
- Benchmark reports throughput and p50/p95/p99 queue wait and execution latency at multiple worker/queue sizes; includes compiler, CPU, OS, build flags, repetitions.
- CMake build with C++20 and -Wall -Wextra -Werror; CI builds and runs tests.

### P0 — Rust Null Gate protocol hardening
Job signals: reliable service interfaces, distributed-systems failure handling, binary protocol correctness.

Acceptance evidence:
- Property tests for arbitrary payloads including embedded 0x00, empty frames, concatenated frames.
- Fuzz target for malformed/truncated/oversized frames; no panic or unbounded allocation.
- Explicit maximum frame size and checked arithmetic.
- Benchmarks for encode/decode throughput and allocation behavior.
- Document protocol versioning and compatibility behavior.

### P1 — Linux operational / SRE evidence
Job signals: Linux, observability, incident response, SLOs, Kubernetes/platform operations.

Acceptance evidence:
- Structured logs, metrics for queue depth, rejected submissions, active workers, task duration, failures and shutdown duration.
- Define service-level indicators and an example SLO; demonstrate error-budget calculation from synthetic test data.
- Runbook for saturation, worker failure, stuck tasks and graceful shutdown.
- Failure-injection tests and reproducible incident report using synthetic scenarios.
- Add a minimal containerized Linux integration test where feasible; do not imply Kubernetes production operation.

### P1 — distributed coordination
Job signals: idempotency, consistency, failure recovery, RPC, distributed compute.

Acceptance evidence:
- Specify request IDs, idempotency semantics, retry policy, deadlines and cancellation.
- Simulate process restart, duplicate request, delayed response and network partition.
- State consistency guarantees and limitations precisely.
- Test crash recovery and replay against a deterministic fixture.

### P1 — AI/HPC infrastructure
Job signals: Linux compute, scheduling, accelerator/GPU awareness, resource isolation.

Acceptance evidence:
- Define a provider-neutral worker interface with explicit CPU/memory/time budgets.
- Mock provider tests for timeout, cancellation, capacity exhaustion and provider failure.
- Collect per-task resource/latency telemetry.
- Keep hardware-specific paths optional; do not claim GPU cluster operations without actual test hardware and logs.

## Candidate evidence gaps to resolve honestly

The current repository evidence available for this targeting pass is a Rust workspace, a binary-safe length-prefixed Null Gate implementation, and Rust CI configuration. It does not establish:
- years of production systems/SRE experience or ownership of production on-call;
- Kubernetes cluster lifecycle, Terraform/Helm, AWS/GCP/Azure production operation;
- operating large distributed fleets, multi-region HA/DR, or production incident response;
- SLURM/GPU cluster operations;
- production Rust migration of firmware or safety-critical systems;
- professional Go experience.

These are evidence gaps, not claims about the candidate's full background. Add verified experience only from the candidate's actual work history.

## Application material — factual project summary

Fuzzy Potato / Null Knight is an actively developed systems portfolio repository. Its current Rust foundation includes a length-prefixed binary framing library designed to preserve arbitrary payload bytes, including embedded NUL bytes, with explicit frame-size limits and tests for framing edge cases. The repository also defines workspace quality gates. The next engineering deliverable is a bounded C++20 scheduler with saturation behavior, shutdown semantics, failure isolation, concurrency tests and reproducible benchmarks. Do not describe planned scheduler work as completed.

## Tailored positioning

- Render / WorkOS / ClickHouse SRE: lead with bounded resource management, queue saturation behavior, observable failure modes, Linux test evidence and operational runbooks. State Kubernetes/cloud production experience only if independently supported by the candidate's resume.
- Temporal: emphasize idempotency, reconciliation, safe state transitions, recovery tests and distributed-systems reasoning. Posting specifies Go as primary and 8+ years production software/infrastructure; Rust is accepted as another systems language, but Go readiness and production tenure must be evidenced.
- Netflix: emphasize deterministic distributed compute experiments, scheduling, failure injection and performance measurements. The role is L5 and no salary was verified in the accessible employer page during this pass.
- NVIDIA: emphasize Linux systems troubleshooting and resource-aware scheduling; verify salary and complete qualifications directly in the employer portal before prioritizing.
- Rust contract role: emphasize Rust/C/C++ migration judgment, FFI boundary design and production Rust only where actual prior work can be documented. Contract rate is listed at $85–$120/hr; $100/hr threshold is met only within the upper part of the advertised range.

## Application tracking rule

Before applying, re-open the employer page and confirm the role is still accepting applications, location eligibility, compensation and full requirements. Record application date and status only after the candidate submits it. No applications were submitted as part of this research run.
