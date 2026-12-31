//! Checks of the release workflows. The files are read at run time. When the
//! `.github/workflows` folder is absent (the unpacked crate file), the tests
//! print a message and pass.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn workflows() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        eprintln!("no .github/workflows folder here; skipped");
        None
    }
}

fn read(name: &str) -> Option<String> {
    let dir = workflows()?;
    Some(fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}")))
}

fn all() -> Vec<(String, String)> {
    let Some(dir) = workflows() else {
        return vec![];
    };
    let mut out = vec![];
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, fs::read_to_string(&path).unwrap()));
        }
    }
    out.sort();
    out
}

/// Split a workflow into its jobs: (job name, text).
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = vec![];
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn lib_names(text: &str) -> Vec<String> {
    let mut names = vec![];
    let b = text.as_bytes();
    let mut i = 0;
    while let Some(p) = text[i..].find("LIB_") {
        let s = i + p;
        if s > 0 && (b[s - 1].is_ascii_alphanumeric() || b[s - 1] == b'_') {
            i = s + 4;
            continue;
        }
        let mut e = s + 4;
        while e < b.len() && (b[e].is_ascii_uppercase() || b[e].is_ascii_digit() || b[e] == b'_') {
            e += 1;
        }
        names.push(text[s..e].to_string());
        i = e;
    }
    names
}

#[test]
fn every_lib_name_is_defined() {
    for (name, text) in all() {
        for lib in lib_names(&text) {
            let def = format!("  {lib}:");
            assert!(text.contains(&def), "{name}: {lib} is used and not defined");
        }
    }
}

#[test]
fn tools_are_installed_in_the_job() {
    for (name, text) in all() {
        for (job, body) in jobs(&text) {
            if body.contains("cpanm ") {
                assert!(
                    body.contains("apt-get install -y cpanminus"),
                    "{name}/{job}: cpanm not installed"
                );
                assert!(
                    body.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
                    "{name}/{job}: no PERL5LIB"
                );
            }
            if body.contains("pytest") && !body.contains("pip install pytest") {
                assert!(
                    body.contains("install \"maturin") || body.contains("pip install"),
                    "{name}/{job}: pytest not installed"
                );
            }
            let java = body.lines().any(|l| {
                let l = l.trim_start();
                l.starts_with("javac ") || l.starts_with("java ") || l.starts_with("mvn ")
            });
            if java {
                assert!(
                    body.contains("actions/setup-java@"),
                    "{name}/{job}: no setup-java step"
                );
            }
        }
    }
    if let Some(m) = read("maven.yml") {
        assert!(
            !m.contains("JAVA_HOME_25"),
            "maven.yml still searches for a runner JDK"
        );
    }
}

/// The `run:` text of the step that compares the tag with the tarball.
fn tag_step() -> Option<String> {
    let text = read("cpan.yml")?;
    let start = text.find("- name: Check that the tag version matches the tarball")?;
    let rest = &text[start..];
    let run = rest.find("run: |\n")? + "run: |\n".len();
    let mut out = String::new();
    for line in rest[run..].lines() {
        if !line.starts_with("          ") {
            break;
        }
        out.push_str(&line[10..]);
        out.push('\n');
    }
    Some(out)
}

fn run_tag_step(script: &str, reference: &str) -> bool {
    let dir = std::env::temp_dir().join(format!("tagstep-{}-{}", std::process::id(), reference));
    fs::create_dir_all(dir.join("dist")).unwrap();
    fs::write(dir.join("dist/Math-RiceMath-Sections-v0.2.0.tar.gz"), "").unwrap();
    let ok = Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(&dir)
        .env("GITHUB_REF_NAME", reference)
        .output()
        .is_ok_and(|o| o.status.success());
    let _ = fs::remove_dir_all(&dir);
    ok
}

#[test]
fn tag_step_compares_versions_without_v() {
    let Some(script) = tag_step() else { return };
    if Command::new("bash").arg("-c").arg("true").status().is_err() {
        eprintln!("no bash; skipped");
        return;
    }
    assert!(run_tag_step(&script, "v0.2.0"));
    assert!(run_tag_step(&script, "perl-v0.2.0"));
    assert!(!run_tag_step(&script, "v0.2.1"));
}
