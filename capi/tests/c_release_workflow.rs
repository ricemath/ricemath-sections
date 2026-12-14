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

fn workflow() -> std::io::Result<String> {
    std::fs::read_to_string(root().join(".github/workflows/c-release.yml"))
        .map(|text| text.replace("\r\n", "\n"))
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
    validate(&workflow().expect("C release workflow exists")).expect("valid C release workflow");
}

// Given weakened release guards or action pins, when checked, then validation fails.
#[test]
fn rejects_manual_release_and_unpinned_actions() {
    let text = workflow().expect("C release workflow exists");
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

// Given staged files, when packed twice, then ZIP and tar preserve contents with stable metadata.
#[test]
fn archive_script_preserves_contents_and_normalizes_metadata() {
    let text = workflow().expect("C release workflow exists");
    let (_, rest) = text
        .split_once("          import gzip\n")
        .expect("archive Python");
    let (body, _) = rest.split_once("          PY\n").expect("Python end");
    let script = format!(
        "import gzip\n{}",
        body.lines()
            .map(|line| line.strip_prefix("          ").unwrap_or(line))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let dir = std::env::temp_dir().join(format!("sections-c-release-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temporary directory");
    let python = if cfg!(windows) { "python" } else { "python3" };
    // Run both packaging branches. No compiler, network or installed YAML parser is needed.
    let check = r"
import io
from pathlib import Path
import tarfile
import zipfile

package = 'ricemath-sections-capi-test-target'
contents = {
    'include/ricemath_sections.h': b'header\n',
    'lib/library': b'library\n',
    'LICENSE-MIT': b'license\n',
    'LICENSE-APACHE': b'license\n',
    'NOTICE': b'notice\n',
}
for name, data in contents.items():
    path = Path('stage') / package / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)
Path('dist').mkdir(exist_ok=True)
os.environ['PACKAGE'] = package
for platform, extension in [('Linux', 'tar.gz'), ('Windows', 'zip')]:
    os.environ['RUNNER_OS'] = platform
    exec(compile(pack_script, '<archive script>', 'exec'), {})
    output = Path('dist') / f'{package}.{extension}'
    first = output.read_bytes()
    # Alter input timestamps and permissions: neither may affect the output.
    for name in contents:
        path = Path('stage') / package / name
        os.utime(path, (1700000000, 1700000000))
        path.chmod(0o600)
    exec(compile(pack_script, '<archive script>', 'exec'), {})
    assert first == output.read_bytes(), 'archive differs on a second run'
    expected = {f'{package}/{name}': data for name, data in contents.items()}
    if platform == 'Windows':
        with zipfile.ZipFile(io.BytesIO(first)) as archive:
            assert archive.namelist() == sorted(expected)
            assert {name: archive.read(name) for name in archive.namelist()} == expected
            assert all(item.date_time == (1980, 1, 1, 0, 0, 0) for item in archive.infolist())
    else:
        with tarfile.open(fileobj=io.BytesIO(first), mode='r:gz') as archive:
            assert archive.getnames() == sorted(expected)
            assert {item.name: archive.extractfile(item).read() for item in archive} == expected
            assert all(item.mtime == item.uid == item.gid == 0 and item.mode == 0o644 for item in archive)
";
    let output = std::process::Command::new(python)
        .args([
            "-c",
            "import os, sys; pack_script = sys.argv[1]; exec(sys.argv[2])",
            &script,
            check,
        ])
        .current_dir(&dir)
        .output()
        .expect("Python runs archive check");
    std::fs::remove_dir_all(&dir).expect("remove temporary archive check files");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
