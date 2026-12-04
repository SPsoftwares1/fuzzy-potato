# Pareto Guides: Remote Systems and Infrastructure Roles

This guide converts remote-role archetypes from the Null Knight job engine's initial target set into repeatable preparation guides. Listings cited in the earlier job-engine document are historical discovery targets; verify that each employer listing is open, remote-eligible, and current before using it.

## Pareto operating method

Do not attempt to satisfy every bullet in a job description. Extract recurring, high-impact capabilities, build proof, and map each requirement to artifacts. Pareto percentages are a prioritization heuristic—not a claim about measured hiring distributions.

For each listing:
1. Confirm the official employer page, job status, geography/remote policy, compensation, and date checked.
2. Split requirements into **core**, **role-specific**, **supporting**, and **unknown/unsupported**.
3. Identify the smallest engineering artifact that can demonstrate several core requirements simultaneously.
4. Build in a separate branch; record tests, benchmark methodology, commit SHA and evidence.
5. Generate application materials from evidence only. Never invent experience, outcomes, credentials or production exposure.
6. Review gaps and spend effort on the highest-value missing proof; recheck the listing before applying.

## Shared high-leverage capability clusters

| Cluster | Proof worth building | Evidence |
|---|---|---|
| Linux and OS internals | Resource-aware worker/service, process lifecycle, signals, file descriptors, memory and failure tests | Tests, traces, design notes |
| Rust infrastructure | CLI/service, bounded concurrency, cancellation, error handling and state persistence | Unit/integration tests, CI |
| Distributed systems | Idempotency, retries, durability, recovery, ordering and failure handling | Fault tests, diagrams, experiments |
| Performance engineering | Reproducible workload, profiling, latency percentiles, throughput, memory usage and bottleneck analysis | Benchmark output, methodology |
| Cloud and operations | Containerized service, deployment automation, health/metrics, configuration and incident simulation | CI, deploy manifests, runbook |
| Engineering quality | CI, fuzz/property tests where appropriate, static analysis, reproducible commands and audit logs | CI results, artifacts |

## Guide A — Senior Cloud Infrastructure / Durable Execution (Restate-like)

**Focus:** systems runtime, durable work, reliability and cloud infrastructure.

### Highest-priority capabilities
- Rust or Go production systems; concurrency and service design.
- Durable state, workflow/task execution, idempotency and retry semantics.
- Linux, networking, failure handling and operational observability.
- Cloud deployment, automation and reliability-oriented testing.

### Pareto portfolio exercise
Build a small durable-task prototype in Rust:
- Persist task state across process restart.
- Implement idempotency keys and explicit retry classification.
- Bound queue and worker resources.
- Handle cancellation and shutdown.
- Inject crashes between state transitions; demonstrate recovery.
- Expose structured logs and metrics.
- Document invariants and run reproducible failure tests.

### Interview study targets
State machines; crash consistency; retries vs duplicates; timeout semantics; backpressure; transaction boundaries; debugging production-like failure scenarios.

### Evidence packet
Architecture and state-transition diagram; tests for restart/failure behavior; reproducible command; benchmark with clearly defined metrics; limitations and tradeoffs.

## Guide B — Cloud Infrastructure Platform Engineer (Render-like)

**Focus:** developer platform, infrastructure automation, service lifecycle and operational systems.

### Highest-priority capabilities
- Linux, networking and service troubleshooting.
- Cloud primitives, containers and deployment automation.
- Reliability, observability and resource management.
- API/service interfaces and platform developer experience.

### Pareto portfolio exercise
Add a reproducible service deployment lab:
- Containerized service with explicit health/readiness behavior.
- Config validation and graceful shutdown.
- Resource limits and failure modes.
- CI build, tests and deploy validation (deployment to a controlled environment only).
- Metrics, logs and a concise runbook.
- Simulate resource pressure or dependency failure and document diagnosis.

### Interview study targets
Networking layers, DNS, TLS, service discovery, container isolation, deployment rollback, incident response, health checks and resource contention.

### Evidence packet
CI pipeline, container configuration, runbook, failure-injection results, metrics and clean reproducibility instructions.

## Guide C — Compute Infrastructure / Performance and Scale

**Focus:** compute runtime, concurrency, memory, throughput, performance analysis and efficient infrastructure.

### Highest-priority capabilities
- C++20 or Rust; systems profiling and concurrency.
- Memory layout, scheduling, IO, contention and performance tradeoffs.
- Benchmark discipline and statistically defensible measurements.
- Correctness under load and resource bounds.

### Pareto portfolio exercise
Extend Grave Scheduler / native Grave Core with a measured experiment:
- Establish baseline workloads and correctness tests.
- Compare workload mixes and queue saturation.
- Measure submit/admission latency separately from task completion latency.
- Record p50, p95 and p99, throughput, memory and workload details.
- Profile before optimizing; state why the change addresses a measured bottleneck.
- Compare optimized and baseline results; retain regressions and limitations in the report.

### Interview study targets
Cache locality, allocation, false sharing, lock contention, queue design, CPU profiling, tail latency, benchmarking pitfalls and complexity tradeoffs.

### Evidence packet
Benchmark source, workload description, environment, baseline, results, profiler findings, tests and commit.

## Guide D — AI Inference / Performance and Scale (Inferact-like)

**Focus:** serving infrastructure, performance, runtime behavior, IO and systems-level optimization.

### Highest-priority capabilities
- Systems languages and high-performance IO.
- Parallelism, resource scheduling and performance diagnosis.
- Runtime/serving concepts and workload measurement.
- Linux, distributed execution and reliability.

### Pareto portfolio exercise
Create a constrained inference-serving simulation (without claiming model-production experience):
- Model a request queue and worker/resource limits.
- Test concurrency, cancellation and overload behavior.
- Compare batching policies using a synthetic or clearly identified workload.
- Measure latency distributions, throughput and resource utilization.
- Add graceful degradation and structured observability.
- Clearly separate simulation findings from real inference measurements.

### Interview study targets
Serving bottlenecks, throughput/latency tradeoffs, batching, memory pressure, parallelism, saturation, resource isolation and performance experiment design.

### Evidence packet
Simulation design, source, workload definition, graphs/data, limits and reproducible run.

## Guide E — Blockchain / Distributed Infrastructure (QuickNode-like)

**Focus:** distributed systems, backend infrastructure, reliability and data/network services.

### Highest-priority capabilities
- Rust or Go, networking and distributed services.
- Operational reliability, observability and resource management.
- API/service design, failure recovery and latency analysis.
- Data integrity and testing.

### Pareto portfolio exercise
Build a network-service reliability harness:
- Simulate multiple peers or service nodes.
- Exercise disconnects, slow responses, malformed messages and retry limits.
- Validate framing and parser robustness.
- Add timeouts, backpressure and cancellation.
- Collect service latency and failure metrics.
- Avoid claiming protocol expertise unless implemented and tested against the relevant protocol.

### Interview study targets
Network partitions, timeouts, backpressure, rate limiting, data integrity, concurrency, reliability and API service design.

### Evidence packet
Failure tests, protocol/service boundaries, observability, performance data and reproducible instructions.

## Guide F — AI Infrastructure Tooling / Agent Runtime (Tessera-like)

**Focus:** runtime/tooling automation, infrastructure, agents, Kubernetes and reliable orchestration.

### Highest-priority capabilities
- Infrastructure automation and container/cloud concepts.
- Tool/API orchestration, isolation and resource quotas.
- Networking, observability, reliability and testing.
- Agent workflows with controlled permissions and measurable outcomes.

### Pareto portfolio exercise
Implement a bounded agent-task execution harness:
- Tasks carry explicit tool permissions, budget, deadline and cancellation policy.
- Workers run under resource limits where available.
- Persist task state and audit events.
- Handle timeouts, retry classification and failure containment.
- Separate model-proposed actions from authorized execution.
- Require user approval for consequential external actions.
- Test malformed tool output, denial, timeout, cancellation and retry paths.

### Interview study targets
Agent/tool security, least privilege, sandbox limitations, orchestration, state management, failure recovery, prompt injection as untrusted input and auditability.

### Evidence packet
Threat model, permission policy, tests, execution trace, CI and documented sandbox boundaries.

## Application packet checklist

- [ ] Official employer listing URL and checked date.
- [ ] Listing still open; location and remote policy confirmed.
- [ ] Requirements extracted and categorized; evidence/gap mapped.
- [ ] Resume bullets backed by a specific artifact or truthful work-history record.
- [ ] Cover letter/short answers customized to this employer and role.
- [ ] GitHub project link and relevant artifact links.
- [ ] Interview preparation notes and concise technical project explanation.
- [ ] User reviews and approves the application before submission.

## How Null Knight should automate this

- **Specter Scan:** source and freshness verification; do not treat indexed listings as confirmed.
- **Skill Hex:** classify requirements and normalize terms without pretending synonyms are proof.
- **Null Ledger:** bind each claimed skill to a verified artifact and record provenance.
- **Byte Forge:** propose an isolated project issue or task that closes multiple gaps.
- **Hex Ward:** test, lint, scan, benchmark and validate.
- **Echo Trace:** store command, environment, commit, outputs and failure status.
- **Remote Dominion:** draft application packets; require explicit user approval to submit.

## Scoring model (transparent prioritization, not hiring probability)

Prioritize tasks using a configurable rule:
- **Breadth:** how many target role requirement clusters the artifact supports.
- **Evidence quality:** tests and reproducible outputs outweigh unsupported narrative.
- **Gap severity:** prioritize core requirements not yet evidenced.
- **Cost:** estimated effort to produce the artifact.
- **Freshness:** only current, verified listings contribute to active targeting.

Do not output a fabricated hiring probability or treat a percentage of exact text matches as qualification.
