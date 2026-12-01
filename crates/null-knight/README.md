# Null Knight

Null Knight is a small, executable job-requirement/evidence matcher. It accepts employer-source job records and evidence records, validates input integrity, and computes transparent exact-string skill coverage. It does not scrape pages, submit applications, or claim skills without evidence.

## Run

```sh
cargo run -p null-knight -- validate jobs.json
cargo run -p null-knight -- match jobs.json evidence.json
```

Job JSON is an array. Every record requires id, employer, title, source_url (HTTP(S)), verified_at, location, remote_us (boolean), requirements (non-empty array), status; salary fields are optional integers.

Evidence JSON is an array of {"skill":"Rust","artifact":"URL or commit/test reference","verified":true}. Only verified records with non-empty artifact references count. Matching is case-insensitive exact-string matching; this intentionally avoids implying semantic equivalence.

## Example job record

```json
[
  {
    "id":"sample-001",
    "employer":"Example employer",
    "title":"Infrastructure engineer",
    "source_url":"https://example.com/jobs/001",
    "verified_at":"2026-11-30",
    "location":"Remote US",
    "remote_us":true,
    "salary_min_usd":200000,
    "salary_max_usd":250000,
    "requirements":["Rust","Linux","Kubernetes"],
    "status":"open"
  }
]
```

## Example evidence record

```json
[
  {"skill":"Rust","artifact":"https://github.com/SPsoftwares1/fuzzy-potato","verified":true}
]
```

Coverage is matched requirements divided by total requirements. This is a simple, inspectable signal—not a hiring probability or recommendation to misrepresent qualifications.
