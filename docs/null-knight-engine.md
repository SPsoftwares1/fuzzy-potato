# Null Knight planning CLI

The CLI validates job records, reports literal evidence matches, and generates a requirements task plan.

## Commands

```sh
cargo run -p null-knight -- validate jobs.json
cargo run -p null-knight -- match jobs.json evidence.json
cargo run -p null-knight -- plan jobs.json evidence.json
cargo test -p null-knight
```

## Input

Copy `examples/jobs.json` and `examples/evidence.json`. Job listing dates and statuses must be independently verified; the engine does not fetch or verify URLs. Match coverage is literal, case-insensitive matching only. `plan` clusters requirement strings using a transparent heuristic and proposes portfolio tasks; it does not claim proficiency or semantic equivalence.

Evidence records require a skill, artifact reference and verified boolean. Verified evidence is included only when the artifact reference is non-empty. Review and attest evidence yourself; the engine does not verify artifact authenticity.
