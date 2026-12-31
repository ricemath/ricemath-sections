#![cfg(unix)]

//! Tests of `tools/lint.sh` in a temporary git repository with two language folders and a false linter.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run(dir: &Path, program: &str, args: &[&str], path: Option<&str>) -> Output {
    let mut command = Command::new(program);
    command.args(args).current_dir(dir);
    if let Some(path) = path {
        command.env("PATH", path);
    }
    command.output().expect("run command")
}

fn git(dir: &Path, args: &[&str]) {
    let out = run(dir, "git", args, None);
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A temporary repository with the script, `go/` and `perl/`, and a folder of false linters.
fn setup(name: &str, script: &Path) -> (PathBuf, String) {
    let root = std::env::temp_dir().join(format!("lint_script_{}_{name}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    for folder in ["tools", "go", "perl/lib", "bin"] {
        fs::create_dir_all(root.join(folder)).expect("create folder");
    }
    fs::copy(script, root.join("tools/lint.sh")).expect("copy script");
    fs::write(root.join("go/a.go"), "package a\n").expect("write");
    fs::write(root.join("perl/lib/A.pm"), "1;\n").expect("write");
    // The false linters: each one exits with the status in the file `status`, or 0.
    for tool in ["gofmt", "go", "golangci-lint", "perlcritic", "podchecker"] {
        let file = root.join("bin").join(tool);
        fs::write(&file, "#!/bin/sh\n[ -e \"$FALSE_LINT_FAIL\" ] && [ \"$(basename \"$0\")\" = \"$(cat \"$FALSE_LINT_FAIL\")\" ] && exit 1\nexit 0\n")
            .expect("write linter");
        let chmod = Command::new("chmod")
            .arg("+x")
            .arg(&file)
            .status()
            .expect("chmod");
        assert!(chmod.success());
    }
    git(&root, &["init", "-q"]);
    git(&root, &["config", "user.email", "t@example.invalid"]);
    git(&root, &["config", "user.name", "t"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "start"]);
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    // Only these shell helpers and the false linters are visible to the script.
    for tool in [
        "sh", "dirname", "mktemp", "rm", "git", "sort", "cut", "grep", "touch", "basename", "cat",
    ] {
        std::os::unix::fs::symlink(
            Path::new("/usr/bin").join(tool),
            root.join("bin").join(tool),
        )
        .expect("link shell helper");
    }
    let path = root.join("bin").display().to_string();
    (root, path)
}

fn lint(root: &Path, path: &str, args: &[&str], fail_tool: Option<&Path>) -> (i32, String) {
    let mut command = Command::new("sh");
    command
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(root)
        .env("PATH", path)
        .env("HOME", root);
    if let Some(file) = fail_tool {
        command.env("FALSE_LINT_FAIL", file);
    }
    let out = command.output().expect("run script");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.code().unwrap_or(-1), text)
}

#[test]
fn lint_script_selects_changed_languages_and_reports_findings() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint.sh");
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("tools").is_dir() {
        println!("no tools/ folder (unpacked crate): test skipped");
        return;
    }
    assert!(script.is_file(), "tools/lint.sh is missing");
    let (root, path) = setup("main", &script);

    // A clean branch: no language.
    let (code, text) = lint(&root, &path, &[], None);
    assert_eq!(code, 0, "{text}");
    assert!(
        !text.contains("lint: go") && !text.contains("lint: perl"),
        "{text}"
    );

    // A new file that is not in git: only its language.
    fs::write(root.join("perl/lib/B.pm"), "1;\n").expect("write");
    let (code, text) = lint(&root, &path, &[], None);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("lint: perl is done"), "{text}");
    assert!(!text.contains("lint: go"), "{text}");

    // A finding: exit 1 and the language is named.
    let marker = root.join("fail");
    fs::write(&marker, "perlcritic").expect("write");
    let (code, text) = lint(&root, &path, &["--all"], Some(&marker));
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("lint: perl has findings"), "{text}");
    assert!(text.contains("lint: go is done"), "{text}");

    // A tool that is not installed is an error, not a skip.
    fs::remove_file(root.join("bin/gofmt")).expect("remove");
    let (code, text) = lint(&root, &path, &["go"], None);
    assert_eq!(code, 1, "{text}");
    assert!(text.contains("lint: go has findings"), "{text}");
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn excel_gate_retains_strict_eslint_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("no tools/ folder (unpacked crate): test skipped");
        return;
    }
    let gate = fs::read_to_string(root.join("tools/gate.sh")).expect("read gate");
    assert!(
        gate.lines().any(|line| line.trim() ==
            "eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests"),
        "the Excel gate must retain the strict ESLint invocation"
    );
}
