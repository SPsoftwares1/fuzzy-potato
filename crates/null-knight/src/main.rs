use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, env, fs, process};

#[derive(Debug, Deserialize, Serialize)]
struct Job {
    id: String,
    employer: String,
    title: String,
    source_url: String,
    verified_at: String,
    location: String,
    remote_us: bool,
    salary_min_usd: Option<u64>,
    salary_max_usd: Option<u64>,
    requirements: Vec<String>,
    status: String,
}

#[derive(Debug, Deserialize)]
struct Evidence {
    skill: String,
    artifact: String,
    verified: bool,
}

#[derive(Debug, Serialize)]
struct MatchReport<'a> {
    job_id: &'a str,
    employer: &'a str,
    title: &'a str,
    matched: Vec<String>,
    missing: Vec<String>,
    coverage: f64,
}

fn fail(message: &str) -> ! {
    eprintln!("null-knight: {message}");
    process::exit(2);
}

fn read_json<T: for<'de> Deserialize<'de>>(path: &str) -> T {
    let bytes = fs::read(path).unwrap_or_else(|e| fail(&format!("read {path}: {e}")));
    serde_json::from_slice(&bytes).unwrap_or_else(|e| fail(&format!("parse {path}: {e}")))
}

fn validate_job(job: &Job) -> Result<(), String> {
    for (name, value) in [
        ("id", job.id.as_str()),
        ("employer", job.employer.as_str()),
        ("title", job.title.as_str()),
        ("source_url", job.source_url.as_str()),
        ("verified_at", job.verified_at.as_str()),
        ("location", job.location.as_str()),
        ("status", job.status.as_str()),
    ] {
        if value.trim().is_empty() { return Err(format!("{name} must not be empty")); }
    }
    if !(job.source_url.starts_with("https://") || job.source_url.starts_with("http://")) {
        return Err("source_url must be an HTTP(S) URL".into());
    }
    if job.requirements.is_empty() { return Err("requirements must not be empty".into()); }
    if let (Some(min), Some(max)) = (job.salary_min_usd, job.salary_max_usd) {
        if min > max { return Err("salary_min_usd must not exceed salary_max_usd".into()); }
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 { fail("usage: null-knight validate <jobs.json> | match <jobs.json> <evidence.json> (see README usage below)"); }
    match args[1].as_str() {
        "validate" => {
            let jobs: Vec<Job> = read_json(&args[2]);
            if jobs.is_empty() { fail("jobs file contains no records"); }
            let mut ids = BTreeSet::new();
            for job in &jobs {
                validate_job(job).unwrap_or_else(|e| fail(&format!("job {}: {e}", job.id)));
                if !ids.insert(&job.id) { fail(&format!("duplicate job id: {}", job.id)); }
            }
            println!("validated {} job records", jobs.len());
        }
        "match" => {
            if args.len() != 4 { fail("usage: null-knight match <jobs.json> <evidence.json>"); }
            let jobs: Vec<Job> = read_json(&args[2]);
            let evidence: Vec<Evidence> = read_json(&args[3]);
            for job in &jobs { validate_job(job).unwrap_or_else(|e| fail(&format!("job {}: {e}", job.id))); }
            let proven: BTreeSet<String> = evidence.into_iter().filter(|e| e.verified && !e.artifact.trim().is_empty()).map(|e| e.skill.to_lowercase()).collect();
            let reports: Vec<MatchReport> = jobs.iter().map(|job| {
                let matched: Vec<String> = job.requirements.iter().filter(|r| proven.contains(&r.to_lowercase())).cloned().collect();
                let missing: Vec<String> = job.requirements.iter().filter(|r| !proven.contains(&r.to_lowercase())).cloned().collect();
                let coverage = matched.len() as f64 / job.requirements.len() as f64;
                MatchReport { job_id: &job.id, employer: &job.employer, title: &job.title, matched, missing, coverage }
            }).collect();
            println!("{}", serde_json::to_string_pretty(&reports).unwrap_or_else(|e| fail(&format!("serialize: {e}"))));
        }
        _ => fail("command must be validate or match"),
    }
}
