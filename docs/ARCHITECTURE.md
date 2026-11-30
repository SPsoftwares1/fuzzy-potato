# Null Knight Architecture

## System hierarchy

- **Null Crown:** system authority; mission orchestration, lifecycle and policy.
- **Void Core:** foundational runtime and coordination.
- **Wraith Mesh:** agent and worker coordination.
- **Byte Wraith:** isolated execution units with explicit capabilities and budgets.
- **Byte Forge:** build/test/compile and engineering operations.
- **Null Ledger:** durable mission state and execution history.
- **Hex Ward:** policy enforcement, capability checks and isolation.
- **Echo Trace:** logs, metrics, traces, diagnostics and reproducibility.
- **Null Gate:** APIs, IPC, ABI and plugin boundary.
- **Hex Vault:** data and artifact storage.
- **Zero Script:** declarative workload and campaign format.
- **Bit Reaper:** benchmark, profile and optimization workflows.
- **Specter Scan:** system/job discovery and research.
- **Remote Dominion:** employment workflow.
- **Skill Hex:** learning and evidence tracking.
- **Null Lab:** scientific and computational experiments.
- **Iron Ghost:** simulation and hardware co-design.

## Organ contracts

Each organ should expose a documented interface, explicit error behavior, bounded resource usage where applicable, tests and reproducible outputs. Avoid dependency cycles; shared contracts belong in a narrowly scoped interface layer.

## Language assignments

| Language | Contract |
|---|---|
| Rust | core, runtime, storage, policy, orchestration, services |
| C++20 | scheduler, optimized native workloads, performance-sensitive paths |
| Zig | binary parser experiments, SIMD, ABI and low-level utilities |
| Python | AI adapters, experiment orchestration, research and evaluation |
| SQL | structured persistence and reporting |
| Lean | formal properties and invariants |
| SystemVerilog | hardware exploration |

## Null byte and byte-safe APIs

- Represent arbitrary byte sequences with pointer/length or slice types, never implicit terminator assumptions.
- Define whether each protocol permits embedded `0x00`.
- Validate lengths and bounds before indexing or allocation.
- Separate byte buffers from text and define encoding at boundaries.
- Avoid unnecessary copies when lifetime, ownership and safety permit.
- Test embedded nulls, empty buffers, truncation, malformed inputs, overflow and boundary conditions.
- Fuzz parsers and serialization/deserialization paths.
- Use zero-copy only when benchmarks and correctness justify it.

## Agent execution model

Agents propose tasks and invoke declared tools. The runtime validates capability, input, policy and resource budgets before dispatch. Results, errors and execution metadata are recorded. External or destructive operations require appropriate human authorization.

## Progress status

Architecture definition only unless a component's implementation, tests and build evidence are documented separately.
