# Null Knight: Remote Systems Job Engine

Null Knight is the job-hunting and engineering-evidence subsystem for Fuzzy Potato. Warcraft III Undead is inspiration for thematic naming and modular orchestration only; the software mechanics are original.

## Core loop
- **Specter Scan (Recon):** collect employer-hosted job pages; capture URL, date checked, location eligibility, pay, requirements, status, and evidence source.
- **Skill Hex (Requirement extraction):** normalize requirements into skills, seniority, must-have/nice-to-have, and observable proof.
- **Null Ledger (Truth ledger):** track claims with evidence links and confidence; prohibit fabricated resume claims.
- **Byte Forge (Build):** map gaps to isolated, measurable repository changes.
- **Grave Scheduler (Execution):** bounded, cancelable, resource-aware jobs; deadline and priority policies.
- **Hex Ward (Validation):** automated tests, fuzzing, static analysis, reproducible builds, security checks.
- **Echo Trace (Evidence):** record command, toolchain, commit, output, metrics, artifact hashes and failure states.
- **Remote Dominion (Applications):** produce role-specific resume bullets, cover-letter drafts, application checklists and interview packets; submission requires human approval.
- **Wraith Mesh (Agent coordination):** task delegation with explicit capability, budget, timeout, sandbox, and audit policies.

## Original engineering features beyond Warcraft mechanics
- Job requirement graph and evidence coverage graph; skills are linked to commits, tests, benchmarks, and artifacts.
- Reversible experiment branches; work is ranked by job coverage, measurable impact, and risk.
- Employer-page freshness checks; listings expire from active queue when source verification fails.
- Application rate limits, duplicate detection, user approval gates, and truthful claim provenance.
- Workload isolation: resource quotas, cancellation, task deadlines, retry classification, and failure containment.
- Benchmark regression detection with machine-readable baseline comparisons.
- Job/application data export as JSONL; no scraping behind login, CAPTCHA bypass, or bulk submission.

## Target roles (discovered Nov 30, 2026; verify status before applying)
- Restate Senior Cloud Infrastructure Engineer — remote US, $200k-$250k: Rust/Go/C++, Kubernetes, cloud infrastructure, IaC, durable execution, operations.
  https://jobs.ashbyhq.com/restate/fe90faab-5417-4034-b915-0770e2477a73?embed=js
- Render Software Engineer, Cloud Infrastructure — remote US/Canada, $230k-$290k: cloud platform, infrastructure engineering.
  https://jobs.ashbyhq.com/render/a22230e6-803d-4e2e-82f8-ff5f500cdc3d/
- Render Software Engineer, Compute Infrastructure — remote US/Canada, $170k-$290k: compute/platform internals.
  https://jobs.ashbyhq.com/render/af5b6699-2e4a-47de-99f7-664baa738190/
- Inferact Member of Technical Staff, Performance and Scale — US remote exception, $200k-$400k: Rust/Go/C++, distributed systems, high-performance IO, inference.
  https://jobs.ashbyhq.com/inferact/7f934a1b-1845-4f25-8fe4-1def2b039f60/
- Quicknode Senior Software Engineer, Go & Rust Blockchain Infrastructure — US remote, $171k-$214k: Rust, distributed infrastructure.
  https://jobs.ashbyhq.com/quicknode/b81545ab-8cb3-44d2-b98b-b29a8d4c15ea
- Tessera Labs AI Infrastructure Engineer, Tooling — remote US, $200k-$230k: Kubernetes, networking, automation, model/agent runtime and tooling.
  https://jobs.ashbyhq.com/tessera-labs/f151b0cf-86d6-4176-b018-d4f9b8d34df2/

## Initial measurable backlog
1. Build a job-record schema and validation CLI (Rust): required employer URL, verified_at timestamp, status, compensation, geography, requirements and evidence.
2. Implement evidence-coverage scoring as a transparent rule-based report; no opaque AI score.
3. Generate role-to-project issue files from requirement mappings; never modify main branch automatically.
4. Add benchmark runner metadata and JSON output for Grave Core; compare p50/p99 and throughput with a checked-in baseline.
5. Add Hex Ward CI: C++ warnings-as-errors, CTest, Rust fmt/clippy/test, Zig tests, and parser fuzz target where supported.
6. Add application packet generator that only emits claims found in Null Ledger evidence; mark unsupported requirements as gaps.
7. Add resource limits, cancellation, deadline and failure-class tests to the task scheduler.

## Definition of done for job-targeted evidence
- Reproducible commands and toolchain versions documented in the artifact.
- Tests run in CI and status visible; no success claims without verified output.
- Benchmarks include workload, sample count, warm-up, hardware/toolchain and percentile definitions.
- Every resume claim has a linkable artifact, commit, test, benchmark or explicit verified work-history source.
- Job status and source checked date recorded; stale roles excluded from active targets.
