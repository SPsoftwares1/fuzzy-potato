# Null Knight

**Null Knight** is a byte-oriented systems and agent platform built around the null byte (`0x00), explicit boundaries, deterministic execution, and composable native software.

Null Knight combines systems engineering, AI-assisted automation, runtime infrastructure, performance experimentation, and software/hardware research into a single platform.

## Design principles

- **Bytes are first-class:** binary-safe APIs, explicit lengths, deliberate encoding and parsing.
- **Bounded execution:** workers operate under explicit resource and capability limits.
- **Deterministic control:** AI proposes; validated system contracts control execution.
- **Evidence over claims:** tests, reproducible builds, benchmarks and traceable artifacts.
- **Polyglot by responsibility:** Rust for platform infrastructure, C++20 for performance-critical native systems, Zig for low-level experiments and ABI, Python for AI and research orchestration.
- **Composable organs:** components communicate through explicit interfaces rather than ad hoc coupling.

## Architecture

| Component | Responsibility |
|---|---|
| Null Crown | Orchestration, mission lifecycle and policy |
| Void Core | Runtime services and coordination |
| Byte Forge | Build, compilation, testing and engineering automation |
| Null Ledger | Persistent mission state, records and artifacts |
| Hex Ward | Capability security, authorization and isolation |
| Wraith Mesh | Agent orchestration and worker coordination |
| Byte Wraith | Bounded tool and workload execution |
| Specter Scan | Discovery, reconnaissance and research |
| Echo Trace | Telemetry, tracing, diagnostics and replay |
| Null Gate | IPC, API, FFI and extension interfaces |
| Hex Vault | Artifact and data storage |
| Zero Script | Declarative mission/workload language |
| Bit Reaper | Profiling and optimization |
| Null Lab | Prototyping and computational research |
| Iron Ghost | Software/hardware co-design and hardware experiments |
| Skill Hex | Training and competency evidence |
| Remote Dominion | Job discovery, application tracking and interview preparation |

## Languages

- **Rust:** core services, orchestration, CLI, persistence, safety boundaries and agent infrastructure.
- **C++20:** native scheduling, concurrency, performance-sensitive kernels and systems integration.
- **Zig:** binary parsing, SIMD experiments, ABI and low-level utilities.
- **Python:** model/provider integrations, research workflows, experiment tooling and evaluation.
- **SQL:** structured storage and reporting.
- **Lean:** formal invariants where useful.
- **SystemVerilog:** hardware exploration, simulation and FPGA prototypes.

## Repository

The repository begins with architecture and interface foundations. Implementation status is tracked explicitly; proposals are not presented as implemented functionality.

## Null-byte engineering

Null Knight explores binary-safe system design: byte spans rather than implicit C-string assumptions, length-aware interfaces, robust framing, parser fuzzing, zero-copy where justified, explicit sentinel semantics and tests for embedded zero bytes.

A null byte is not a universal terminator: APIs must define their data model and treat arbitrary byte buffers as length-delimited unless the interface explicitly requires a terminated string.

## Status

Initial project identity and architecture. Individual runtime organs will be implemented and tested incrementally.

## License

See repository license.
