# Ivy League open systems coursework and research sources

Research snapshot: 2026-12-07. These links are university-hosted course/catalog/research pages. “Public page” does not mean every assignment, recording, or paper is openly licensed. Use the access classification below; do not mirror source materials into this repository.

## High-value course map

| University | Course / research source | Publicly visible content | Null Knight mapping |
|---|---|---|---|
| Princeton | [COS 316 Principles of Computer System Design](https://www.cs.princeton.edu/courses/archive/spring26/cos316/) | Public course page, design/evaluation focus; required readings linked by course | Void Core runtime, scheduler, Null Gate IPC; evaluate modularity, performance, security |
| Princeton | [Graduate CS breadth and permanent courses](https://gradschool.princeton.edu/academics/degrees-requirements/fields-study/computer-science) | Public graduate curriculum; COS 518 systems, COS 561 networks, COS 521 algorithms, COS 516 automated reasoning | Systems paper reviews, Wraith Mesh, scheduler, algorithmic complexity and verification |
| Princeton | [COS 320 Compiling Techniques](https://www.cs.princeton.edu/academics/ugrad/courses/COS320) | Course catalog description; locate semester-specific course site for materials | Zero Script parser/compiler and Zig binary front end |
| Yale | [Computer Science graduate catalog](https://catalog.yale.edu/gsas/degree-granting-departments-programs/computer-science/) | Public course descriptions/catalog; course-specific notes and assignments may require enrollment | Distributed state, formal verification, algorithmic analysis; only adopt courses with accessible primary materials |
| Harvard | [CS course listings](https://seas.harvard.edu/computer-science/courses) | Public descriptions and course-site links; availability varies by term | AI Training/Inference Systems, parallel programming, networks and compute/storage co-design → Wraith Mesh, worker runtime, profiler |
| Harvard | [CS course topic index](https://csadvising.seas.harvard.edu/concentration/courses/tags/) | Public course taxonomy including networks, hardware, architecture, compilers and programming languages | Network, architecture and compiler tracks |
| Brown | [Systems research group and course index](https://systems.cs.brown.edu/) | Public research topics and course links: OS, distributed systems, ML systems, compilers, DB, security, high-performance networks, formal logic, datacenter OS | Strongest breadth map for Void Core, Wraith Mesh, Zero Script, Null Ledger, Hex Ward |
| Brown | [CSCI 1380 Distributed Computer Systems](https://cs.brown.edu/courses/info/csci1380/) | Public course description; semester site may expose projects/notes | RPC, naming, replication, security, distributed DB/filesystem experiments |
| Brown | [CSCI 1260 Compilers and Program Analysis](https://cs.brown.edu/courses/cs1260/) | Public course page with assignment schedule and project topics; course materials are not declared open-licensed on this page | Zero Script parser, IR, compiler passes and optimization experiments |
| Brown | [CSCI 2670 Operating Systems](https://cs.brown.edu/courses/info/csci2670/) | Public course description and hands-on ARM64 OS project description; access to full assignments varies | Scheduler semantics, process isolation, interrupts, VM and filesystem experiments |
| Brown | [CSCI 1660 Computer Systems Security](https://cs.brown.edu/courses/info/csci1660/) | Public course description; detailed labs/assignments may be restricted | Hex Ward threat models, access control, fuzzing and security tests |
| Brown | [CSCI 0300 systems syllabus](https://cs.brown.edu/courses/csci0300/s25/syllabus/) | Public syllabus; hands-on labs/projects described | Memory safety, isolation, concurrency, C/C++ systems tests |
| Columbia | [COMS 4113 Distributed Systems Fundamentals lectures](https://systems.cs.columbia.edu/ds1-class/01-lectures/) | Public lecture outline/notes links; homework series references Courseworks, so not all assignments are public | Null Gate framing/RPC, failure semantics, clocks, consensus, transaction and recovery tests |
| Cornell | [CS course catalog](https://courses.cornell.edu/courses/cs/) | Public catalog descriptions; course materials are course-site dependent | Select current graduate offerings in algorithms, databases, systems, ML and parallel computing; verify actual course sites before treating as open |
| Penn | [CIS course catalog](https://catalog.upenn.edu/courses/cis/) | Public catalog descriptions; lectures, assignments and labs are not automatically open | Identify graduate OS, networks, DB, security and AI systems topics; only map a course once a public material site is located |

## Supplemental non-Ivy material

- [MIT 6.824 / 6.5840 Distributed Systems](https://pdos.csail.mit.edu/6.824/): labs and lecture materials have historically been publicly hosted; follow the current course site's reuse terms.
- [MIT OpenCourseWare](https://ocw.mit.edu/): many course materials carry explicit Creative Commons licensing, but license varies by course and asset. Check each course's “Terms of Use” and per-item notices.
- [MIT xv6 operating system materials](https://pdos.csail.mit.edu/6.828/): source and labs provide a concrete OS implementation path; respect the specific repository and course license.

## Access and licensing rules

1. **Openly licensed:** reuse/adapt only when the specific page or file states a license; preserve attribution and comply with its conditions.
2. **Publicly accessible, license unclear:** link and take original notes; do not copy lecture PDFs, assignment text, solutions, slides, recordings, or papers into this repository.
3. **Enrollment-gated:** do not bypass Courseworks, Canvas, or institutional authentication; omit inaccessible artifacts and use public readings/papers instead.
4. **Research papers:** link publisher/author preprints and institutional repositories; check each paper's redistribution terms.
5. **Assignments:** solve independently. Never commit instructor solutions or copied student submissions.

## Engineering experiments to derive from the sources

- Scheduler: bounded queue, explicit rejection/backpressure, graceful drain, task failure isolation, contention and tail-latency measurements.
- Distributed state: request framing, duplicate/replay behavior, timeout semantics, leader/follower failure tests and deterministic fault injection.
- Compiler: tokenizer/parser/IR pipeline, malformed input rejection, optimization correctness by differential tests.
- Formal methods: state invariants for queue capacity, shutdown, framing and replicated transitions; property tests and model checks.
- AI infrastructure: bounded inference concurrency, memory budgets, batching and throughput/latency tradeoffs with hardware/software context.

## Open textbooks and reference texts (supplementary, not Ivy courses)

- [Operating Systems: Three Easy Pieces (OSTEP)](https://pages.cs.wisc.edu/~remzi/OSTEP/): free online textbook covering virtualization, concurrency and persistence. The site permits free reading; check the book's stated license before redistributing or adapting chapters.
- [The Linux Kernel documentation](https://docs.kernel.org/): freely accessible primary technical documentation, not a textbook; kernel docs and code have their own licensing notices.
- [The Rustonomicon](https://doc.rust-lang.org/nomicon/): free official Rust reference for unsafe code and aliasing/ownership constraints; use the Rust project documentation license terms.
- [The Rust Reference](https://doc.rust-lang.org/reference/): free language reference for language semantics and implementation work.
- [MIT OpenCourseWare](https://ocw.mit.edu/): supplementary non-Ivy coursework. Individual course materials may carry Creative Commons licenses; verify each course and asset before reuse.

These references are study sources. Null Knight stores links, original summaries, original implementations and measurements—not copies of book chapters, lecture slides, or assignments.

## Research papers and research-group publication indexes

Prioritize papers with author-hosted PDFs, USENIX proceedings, institutional repositories, or open-access proceedings. Verify each paper's reuse terms; a freely downloadable PDF is not automatically licensed for redistribution.

- [Brown Systems Group publications](https://systems.cs.brown.edu/publications/index.html): current and historical systems research across distributed systems, OS, networks, security and data management. Use this as a paper discovery index.
- [Brown ETOS research group](https://etos.cs.brown.edu/): OS, distributed systems, privacy, datacenter infrastructure, compilers and security; project and publication links provide concrete implementation targets.
- [Malte Schwarzkopf's Brown-hosted PhD dissertation](https://cs.brown.edu/people/malte/pub/dissertations/phd-final.pdf): data-center operating systems, resource management, isolation and distributed infrastructure; map to worker scheduling, resource accounting and Wraith Mesh.
- [How to Securely Share a Single Computer System Among Multiple Users](https://cs.brown.edu/~mph/HerlihyT87/herlihy87how.pdf): Brown-hosted historical paper on secrecy and integrity for long-lived shared data; use as a security model reference for Null Ledger and Hex Vault.
- [Your Computer Is Already a Distributed System. Why Isn't Your OS?](https://www.usenix.org/legacy/events/hotos09/tech/full_papers/baumann/baumann_html/index.html): open USENIX paper on multicore hardware and distributed-system abstractions; use for architecture and scheduler design discussion.

## Paper-to-artifact reading queue

| Paper/research area | Questions to answer | Artifact |
|---|---|---|
| Distributed OS / data-center OS | What resources are named, allocated, isolated and recovered? | Scheduler resource model and failure-injection tests |
| Shared-system security | What are the secrecy/integrity boundaries and attacker capabilities? | Hex Ward threat model and negative tests |
| Multicore as distributed system | Which local assumptions fail under heterogeneity, latency and dynamic membership? | Scheduler contention benchmark and architecture note |
| Brown systems research | Which measured bottleneck or correctness property is improved, and under what workload? | Reproduction attempt with raw data and limitations |

No course solution, paper PDF, lecture recording, or copyrighted chapter is copied into this repository.
