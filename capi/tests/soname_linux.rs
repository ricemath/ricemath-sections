//! Linux check: the shared library has the SONAME lib<name>.so, and a program linked with its full path needs only that short name.
#![cfg(target_os = "linux")]
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_sections_capi.so";

type TestResult = Result<(), String>;

// `cargo test` does not build the cdylib, and an old file may sit in target/. So build the
// package here, then read the file in the debug folder of the target directory.
fn shared_library() -> Result<PathBuf, String> {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace = manifest.parent().unwrap_or(manifest);
    let status = Command::new(env!("CARGO"))
        .args(["build", "--offline", "-p", "ricemath-sections-capi"])
        .current_dir(workspace)
        .status()
        .map_err(|e| format!("run cargo build: {e}"))?;
    if !status.success() {
        return Err("cargo build -p ricemath-sections-capi failed".to_string());
    }
    let target = match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) if Path::new(&dir).is_absolute() => PathBuf::from(dir),
        Some(dir) => workspace.join(dir),
        None => workspace.join("target"),
    };
    let lib = target.join("debug").join(SHORT);
    if lib.is_file() {
        Ok(lib)
    } else {
        Err(format!("no {} after the build", lib.display()))
    }
}

fn readelf_dynamic(file: &Path) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .map_err(|e| format!("run readelf: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "readelf failed: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[test]
fn soname_is_the_short_name() -> TestResult {
    let text = readelf_dynamic(&shared_library()?)?;
    let soname = text
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .ok_or_else(|| "the library has no SONAME entry".to_string())?;
    if soname.contains(&format!("Library soname: [{SHORT}]")) {
        Ok(())
    } else {
        Err(format!("SONAME is not {SHORT}: {soname}"))
    }
}

#[test]
fn linked_program_needs_only_the_short_name() -> TestResult {
    let lib = shared_library()?;
    let dir = std::env::temp_dir().join(format!("capi-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("create temp folder: {e}"))?;
    let result = check_linked_program(&dir, &lib);
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn check_linked_program(dir: &Path, lib: &Path) -> TestResult {
    let src = dir.join("main.c");
    std::fs::write(&src, "int main(void) { return 0; }\n")
        .map_err(|e| format!("write source: {e}"))?;
    let exe = dir.join("main");
    let status = Command::new("cc")
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(lib)
        .arg("-o")
        .arg(&exe)
        .status()
        .map_err(|e| format!("run cc: {e}"))?;
    if !status.success() {
        return Err("linking with the full path failed".to_string());
    }
    let text = readelf_dynamic(&exe)?;
    let needed: Vec<&str> = text
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .collect();
    if !needed
        .iter()
        .any(|line| line.contains(&format!("[{SHORT}]")))
    {
        return Err(format!("no NEEDED {SHORT}: {needed:?}"));
    }
    if needed.iter().any(|line| line.contains('/')) {
        return Err(format!("a NEEDED entry has a path: {needed:?}"));
    }
    Ok(())
}
