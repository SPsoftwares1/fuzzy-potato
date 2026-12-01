# Fuzzy Potato / Null Knight Repository Rules

## Engineering execution
- Deliver implementation, tests, benchmark evidence, and concise usage instructions; avoid planning-only output.
- Run the checks relevant to changed code before reporting them. Never claim checks passed unless their output confirms it.
- Do not leave TODOs, placeholders, stubs, or unimplemented paths.
- Rust: format, clippy with warnings denied, and workspace tests.
- C++: C++20, compile with -Wall -Wextra -Werror; add automated tests.
- Zig: explicit allocator usage, tests, and stable C ABI exports where applicable.
- Favor bounded memory, explicit lengths, clear ownership, failure isolation, and binary-safe interfaces. Embedded NUL bytes are ordinary data.
- Include reproducible benchmarks with methodology and environmental context. Avoid unsupported performance claims.
- External actions, privileged operations, destructive operations, and agent tool use must be permission-gated and auditable.
- Keep dependencies lean; document rationale for new dependencies.
- Use course material as references. Do not copy restricted course solutions or redistribute copyrighted material. Keep original notes and implementation artifacts.

## CI gates
Rust workspace:
1. cargo fmt --all -- --check
2. cargo clippy --workspace --all-targets -- -D warnings
3. cargo test --workspace

C++ and Zig gates should be added to CI as those components enter the workspace.
