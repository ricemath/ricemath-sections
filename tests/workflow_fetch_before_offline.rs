//! Every workflow job that runs an offline cargo call, or the script `csharp/pack.sh` (which
//! runs cargo offline), must fetch the locked dependencies in an earlier step of that job.
//! The workflow files are read at run time. When the `.github/workflows` folder is absent
//! (the unpacked crate file), the test prints a message and passes.

use std::fs;
use std::path::PathBuf;

fn workflows_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        eprintln!("no .github/workflows folder here; skipped");
        None
    }
}

/// Splits a workflow text into jobs. A job starts at a line with two spaces of indent, a name
/// and a colon, under the `jobs:` key.
fn jobs(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !line.is_empty() && !line.starts_with(' ') {
            in_jobs = false;
        }
        if !in_jobs {
            continue;
        }
        let is_job_header =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if is_job_header {
            out.push(String::new());
        }
        if let Some(job) = out.last_mut() {
            job.push_str(line);
            job.push('\n');
        }
    }
    out
}

/// True when the job runs offline cargo or the pack script.
fn runs_offline(job: &str) -> bool {
    job.lines()
        .any(|l| (l.contains("cargo") && l.contains("--offline")) || l.contains("csharp/pack.sh"))
}

/// True when a `cargo fetch` line comes before the first offline cargo call or pack script line.
fn fetch_comes_first(job: &str) -> bool {
    for line in job.lines() {
        if line.contains("cargo fetch") {
            return true;
        }
        if (line.contains("cargo") && line.contains("--offline")) || line.contains("csharp/pack.sh")
        {
            return false;
        }
    }
    false
}

/// Returns the names of the jobs that run offline work without an earlier fetch.
fn violations(text: &str) -> Vec<String> {
    jobs(text)
        .into_iter()
        .filter(|job| runs_offline(job) && !fetch_comes_first(job))
        .map(|job| {
            job.lines()
                .next()
                .unwrap_or("")
                .trim()
                .trim_end_matches(':')
                .to_string()
        })
        .collect()
}

#[test]
fn every_offline_job_fetches_first() {
    let Some(dir) = workflows_dir() else {
        return;
    };
    let mut checked = 0;
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        let bad = violations(&text);
        assert!(
            bad.is_empty(),
            "{}: jobs run offline cargo without an earlier `cargo fetch`: {bad:?}",
            path.display()
        );
        checked += 1;
    }
    assert!(checked > 0, "no workflow files found");
}

#[test]
fn nuget_package_job_fetches_before_pack() {
    let Some(dir) = workflows_dir() else {
        return;
    };
    let text = fs::read_to_string(dir.join("nuget.yml")).unwrap();
    let package = jobs(&text)
        .into_iter()
        .find(|j| j.lines().next().unwrap_or("").trim() == "package:")
        .expect("nuget.yml has a package job");
    assert!(package.contains("csharp/pack.sh"));
    assert!(
        fetch_comes_first(&package),
        "package job has no earlier cargo fetch"
    );
}

#[test]
fn a_job_without_fetch_is_reported() {
    let bad = "jobs:\n  pack:\n    steps:\n      - run: cargo build --offline --locked\n";
    assert_eq!(violations(bad), vec!["pack".to_string()]);
}

#[test]
fn a_job_with_fetch_first_passes() {
    let good = "jobs:\n  pack:\n    steps:\n      - run: cargo fetch --locked\n      - run: bash csharp/pack.sh x\n";
    assert_eq!(violations(good), Vec::<String>::new());
}

#[test]
fn a_fetch_after_the_offline_call_does_not_count() {
    let late = "jobs:\n  pack:\n    steps:\n      - run: bash csharp/pack.sh x\n      - run: cargo fetch --locked\n";
    assert_eq!(violations(late), vec!["pack".to_string()]);
}

#[test]
fn a_job_without_offline_work_needs_no_fetch() {
    let plain = "jobs:\n  lint:\n    steps:\n      - run: echo hi\n";
    assert_eq!(violations(plain), Vec::<String>::new());
}
