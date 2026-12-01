# Research-derived engineering curriculum

This curriculum maps openly accessible course materials and published graduate course outlines into concrete Fuzzy Potato engineering work. It is not an affiliation, endorsement, credential, or reproduction of proprietary assignments. Each area should be implemented, tested, benchmarked and documented through original code and evidence.

## Course source index

| Institution | Course/source | Themes | Fuzzy Potato application |
|---|---|---|---|
| Princeton | Graduate CS breadth and Advanced Computer Systems / networks / reasoning | architecture, networking, theory, ML | scheduler, system boundaries, protocols, invariants |
| Yale | CPSC 5230 Operating Systems; CPSC 5260 Building Distributed Systems; CPSC 5650 Theory of Distributed Systems; CPSC 5210 Compilers | OS, consistency, RPC, consensus, parsing | scheduler, storage, Null Gate, Zero Script |
| Cornell | CS 5410 Operating Systems; graduate systems research/evaluation | concurrency, memory, protection, I/O, systems evaluation | scheduler, test/fuzz suite, performance experiments |
| Columbia | COMS W4118 OS; W4113 large-scale distributed systems; W4117 compilers; CSEE W4119 networking; CSEE E6863 formal verification | OS, distributed services, language tooling, networks, verification | runtime, wire protocol, DSL, capability model |
| Brown | CSCI 1670 OS; 1675 high-performance network systems; 1710 logic for systems; 1715 verification; 1760 synchronization; 1780 parallel/distributed | operating systems, concurrency, logic, network performance | scheduler, invariants, measurements, concurrent tests |
| Harvard | Computing at Scale (COMPSCI 2420); Advanced Networks (COMPSCI 2430); HPC (COMPSCI 2050) | inference efficiency, parallel compute, networking, hardware/software co-design | AI worker scheduling, network transport, SIMD |
| MIT (open supplementary source, not Ivy League) | 6.1810 OS Engineering; 6.5810 graduate OS engineering; 6.5840 distributed systems | kernel abstractions, concurrency, fault tolerance | scheduler, runtime, storage and replication prototypes |

## Deliverables and verification criteria

### Operating systems and concurrency
- Bounded worker pool with fixed capacity, backpressure and explicit shutdown.
- Cancellation, deadlines, fairness policy, panic/failure isolation.
- Thread-safe tests, stress tests, and benchmark reporting.

### Distributed systems
- Explicit state machines and protocol contracts.
- Idempotency, retries, deadlines, failure injection and consistency semantics.
- Documented failure model; integration tests simulating partitions/timeouts.

### Security and verification
- Capability-scoped execution; deny-by-default boundaries.
- Input validation, fuzzing, threat models and security regression tests.
- Invariants encoded in tests; formal specification for critical state transitions.

### Compiler and DSL
- Zero Script grammar, parser and diagnostics.
- Typed/validated execution plans; no arbitrary shell execution by default.
- Parser fuzz tests and semantic validation tests.

### Networking and binary interfaces
- Length-prefixed, binary-safe framing; limits; no implicit text assumptions.
- Protocol fuzzing, compatibility tests and benchmark suite.
- Transport interfaces kept separate from execution policy.

### AI infrastructure and performance
- Workload-aware bounded scheduling and resource accounting.
- Measurement of queue time, service time, throughput, tail latency, memory and failures.
- Baseline first; optimization claims only from reproducible measurements.

## Open source references

- Princeton CS doctoral breadth: https://www.cs.princeton.edu/grad/breadth-requirements
- Yale graduate CS catalog: https://catalog.yale.edu/gsas/degree-granting-departments-programs/computer-science/
- Cornell CS catalog: https://courses.cornell.edu/courses/cs/
- Columbia software systems: https://www.cs.columbia.edu/education/ms/softwareSystems/
- Columbia PhD breadth: https://www.cs.columbia.edu/education/phd/requirements/breadth/
- Brown CS courses: https://cs.brown.edu/courses/
- Brown doctoral systems-area courses: https://cs.brown.edu/degrees/doctoral/reqs/course-areas-phd/
- Harvard CS courses: https://seas.harvard.edu/computer-science/courses
- MIT OS Engineering catalog: https://catalog.mit.edu/schools/mit-schwarzman-college-computing/electrical-engineering-computer-science/

Course catalog pages verify course scope, not necessarily availability of free lectures, assignments, solutions, or enrollment. Where course websites are linked, use publicly released materials and license-compliant reuse. Build original implementation artifacts and avoid reposting copyrighted course content.
