# Open Graduate Systems Curriculum for Null Knight

Curated open course references and project-oriented study sequence. Course websites, syllabus details, and availability can change; confirm each semester's site and permissions before using materials. This is self-directed study, not an accredited PhD program.

## Core systems sequence

### 1. Operating systems and systems engineering
- **MIT 6.828: Operating System Engineering (Fall 2012)** — https://ocw.mit.edu/courses/6-828-operating-system-engineering-fall-2012/
- **MIT 6.S081: Operating System Engineering** — https://pdos.csail.mit.edu/6.828/ (course site; check current semester)
- Null Knight deliverables: concurrency primitives and scheduler experiments, process model and system-call study, fault injection, invariants, benchmark harness.

### 2. Distributed systems
- **MIT 6.824: Distributed Systems** — https://pdos.csail.mit.edu/6.824/
- Null Knight deliverables: RPC and framing, replicated state, consensus exploration, failure models, network partitions, consistency tests, crash recovery.

### 3. Computer architecture
- **MIT 6.823: Computer System Architecture** — https://ocw.mit.edu/
- **Princeton computer architecture course materials** — https://www.princeton.edu/
- Null Knight deliverables: cache/memory and coherence experiments, profiling, SIMD workloads, Zig parser performance and microbenchmarks. Verify specific course pages before study.

### 4. Database and storage systems
- **MIT database systems materials (OCW catalog)** — https://ocw.mit.edu/search/?q=database%20systems
- Null Knight deliverables: binary-safe storage, index structures, write-ahead log experiment, transaction boundaries, crash consistency tests.

### 5. Formal methods and correctness
- **MIT 6.042J Mathematics for Computer Science** — https://ocw.mit.edu/courses/6-042j-mathematics-for-computer-science-spring-2010/
- **MIT OCW formal methods search** — https://ocw.mit.edu/search/?q=formal%20methods
- Null Knight deliverables: specifications, invariants, model-based tests, property testing, formal reasoning on framing, scheduler and distributed-state transitions.

### 6. Security and cryptography
- **MIT OCW computer security materials** — https://ocw.mit.edu/search/?q=computer%20security
- Null Knight deliverables: threat models, capabilities, audit logs, fuzzing, secure interface design. Use vetted cryptographic libraries; do not design novel production cryptography.

### 7. Machine-learning systems
- **MIT OCW machine learning / systems materials** — https://ocw.mit.edu/search/?q=machine%20learning
- Null Knight deliverables: bounded inference-worker interface, task scheduling, resource limits, profiling, reproducible throughput/latency experiments.

## Study and research protocol

For each course topic:
1. Save the official course URL and identify its syllabus, lecture sequence, readings, and assignment policy.
2. Track the topic and intended implementation in a course record under `research/courses/`.
3. Produce original notes and a standalone implementation or experiment; do not copy solutions.
4. Test edge cases, malformed inputs, concurrency and failure paths as relevant.
5. Record benchmarks, methodology, hardware/software versions, raw output, and limitations.
6. Read relevant primary papers; write original summaries, assumptions, strengths, weaknesses, and open questions in `research/papers/`.
7. Link implementation commits and experiment artifacts; mark work completed only when evidence exists.

## Project mapping

| Research theme | Project area | Primary language |
|---|---|---|
| Kernel and concurrency | bounded scheduler, runtime | C++20 / Rust |
| Distributed systems | RPC, task coordination, state | Rust |
| Architecture and binary data | SIMD parsing, ABI | Zig |
| Security | capabilities, validation, fuzzing | Rust / Zig / C++ |
| ML infrastructure | bounded worker integration | Rust / C++ |
| Formal methods | protocol/runtime invariants | Lean, test/property frameworks |

## Status
Course references are organized; no coursework or experiments are marked complete by this document.
