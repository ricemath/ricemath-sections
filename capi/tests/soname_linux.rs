//! Linux check: the shared library has the SONAME lib<name>.so, and a program linked with its full path needs only that short name.
#![cfg(target_os = "linux")]
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_sections_capi.so";

// The test executable is under target/<profile>/build/...; the cdylib is in the folder of the profile.
fn shared_library() -> PathBuf {
    let exe = std::env::current_exe().expect("test executable path");
    let lib = exe
        .ancestors()
        .map(|dir| dir.join(SHORT))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| {
            panic!(
                "no {SHORT} above {}; build the capi package first",
                exe.display()
            )
        });
    lib
}

fn readelf_dynamic(file: &Path) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(file)
        .output()
        .expect("run readelf");
    assert!(
        out.status.success(),
        "readelf failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn soname_is_the_short_name() {
    let text = readelf_dynamic(&shared_library());
    let soname = text
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .expect("the library has no SONAME entry");
    assert!(
        soname.contains(&format!("Library soname: [{SHORT}]")),
        "SONAME is not {SHORT}: {soname}"
    );
}

#[test]
fn linked_program_needs_only_the_short_name() {
    let lib = shared_library();
    let dir = std::env::temp_dir().join(format!("capi-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temp folder");
    let src = dir.join("main.c");
    std::fs::write(&src, "int main(void) { return 0; }\n").expect("write source");
    let exe = dir.join("main");
    let status = Command::new("cc")
        .arg(&src)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&exe)
        .status()
        .expect("run cc");
    assert!(status.success(), "linking with the full path failed");
    let text = readelf_dynamic(&exe);
    let needed: Vec<&str> = text
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .collect();
    assert!(
        needed
            .iter()
            .any(|line| line.contains(&format!("[{SHORT}]"))),
        "no NEEDED {SHORT}: {needed:?}"
    );
    assert!(
        !needed.iter().any(|line| line.contains('/')),
        "a NEEDED entry has a path: {needed:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
