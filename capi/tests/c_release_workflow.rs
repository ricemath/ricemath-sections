//! Offline contract checks for C archive builds and tag-only release uploads.
use std::path::PathBuf;

const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];
const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn workflow() -> String {
    std::fs::read_to_string(root().join(".github/workflows/c-release.yml"))
        .expect("C release workflow exists")
}

// Check the deliberately small block-style job layout without a YAML dependency.
fn job<'a>(text: &'a str, name: &str) -> Result<&'a str, String> {
    let start = format!("\n  {name}:\n");
    let (_, rest) = text
        .split_once(&start)
        .ok_or_else(|| format!("missing job {name}"))?;
    let end = rest
        .lines()
        .scan(0, |offset, line| {
            let current = *offset;
            *offset += line.len() + 1;
            Some((current, line))
        })
        .find(|(_, line)| {
            line.starts_with("  ") && !line.starts_with("   ") && !line.trim().is_empty()
        })
        .map_or(rest.len(), |(offset, _)| offset);
    Ok(&rest[..end])
}

fn validate(text: &str) -> Result<(), String> {
    let (header, _) = text.split_once("\njobs:\n").ok_or("missing jobs")?;
    for required in [
        "  push:",
        "    tags: ['v*', 'c-v*']",
        "  workflow_dispatch:",
        "permissions:\n  contents: read",
    ] {
        if !header.contains(required) {
            return Err(format!("missing trigger or permission: {required}"));
        }
    }
    let mut pins = 0;
    for line in text.lines() {
        if let Some(action) = line.trim().trim_start_matches("- ").strip_prefix("uses:") {
            let (_, reference) = action.trim().split_once('@').ok_or("action has no pin")?;
            let sha = reference.split_whitespace().next().ok_or("empty pin")?;
            if sha.len() != 40 || !sha.bytes().all(|c| c.is_ascii_hexdigit()) {
                return Err("action must have a 40-hex pin".into());
            }
            pins += 1;
        }
    }
    if pins < 3 {
        return Err("missing checkout, upload or download action".into());
    }
    let build = job(text, "build")?;
    for target in TARGETS {
        if !build.contains(target) {
            return Err(format!("missing target {target}"));
        }
    }
    for required in [
        "fail-fast: false",
        "cargo build --offline --locked --release",
        "-p ricemath-sections-capi",
        "ricemath_sections.h",
        "LICENSE-MIT",
        "LICENSE-APACHE",
        "NOTICE",
        "capi/tests/smoke.c",
        "if-no-files-found: error",
    ] {
        if !build.contains(required) {
            return Err(format!("missing build requirement {required}"));
        }
    }
    if build.contains("gh release") || build.contains("contents: write") {
        return Err("build must not publish".into());
    }
    let release = job(text, "release")?;
    let conditions: Vec<_> = release
        .lines()
        .filter(|line| line.starts_with("    if:"))
        .collect();
    if conditions != [RELEASE_IF] {
        return Err("release must require a tag push".into());
    }
    for required in [
        "needs: build",
        "contents: write",
        "Cargo.toml",
        "capi/Cargo.toml",
        "GITHUB_REF_NAME",
        "sha256sum",
        "SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
        "GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}",
    ] {
        if !release.contains(required) {
            return Err(format!("missing release requirement {required}"));
        }
    }
    Ok(())
}

// Given the workflow, when checked, then all five archives and tag-only uploads are required.
#[test]
fn workflow_builds_archives_and_releases_only_on_tag_pushes() {
    validate(&workflow()).expect("valid C release workflow");
}

// Given weakened release guards or action pins, when checked, then validation fails.
#[test]
fn rejects_manual_release_and_unpinned_actions() {
    let text = workflow();
    validate(&text).expect("unmodified workflow passes");
    for replacement in [
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        assert!(validate(&text.replace(RELEASE_IF, replacement)).is_err());
    }
    for line in text
        .lines()
        .filter(|line| line.trim_start().starts_with("- uses:"))
    {
        let (action, _) = line.split_once('@').expect("pinned action");
        for bad in [format!("{action}@v7"), action.to_string()] {
            assert!(validate(&text.replacen(line, &bad, 1)).is_err());
        }
    }
}

// Given the C guide, when read, then users can select an archive and verify its checksum.
#[test]
fn documents_prebuilt_archives_and_checksum_verification() {
    let text = std::fs::read_to_string(root().join("docs/c-api.md")).expect("C guide");
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-sections/releases",
        "ricemath-sections-capi-<version>-<target>",
        ".tar.gz",
        ".zip",
        "sha256sum -c SHA256SUMS.txt",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(text.contains(required), "missing documentation: {required}");
    }
}
