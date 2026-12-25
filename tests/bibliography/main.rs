//! The bibliography check: the self-test proves each failure on a small sample, and the register of the
//! repository passes. Needs python3; it skips only when python3 is missing and the repository tests are
//! not required (`RICEMATH_REPO_TESTS` unset).

use std::process::Command;

fn run(arg: &str) -> Option<(bool, String)> {
    let root = env!("CARGO_MANIFEST_DIR");
    match Command::new("python3")
        .args(["-I", "tools/bibliography.py", arg])
        .current_dir(root)
        .output()
    {
        Ok(out) => Some((
            out.status.success(),
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        )),
        Err(_) => {
            assert!(
                std::env::var_os("RICEMATH_REPO_TESTS").is_none(),
                "python3 is required"
            );
            None
        }
    }
}

#[test]
fn self_test_proves_every_failure() {
    if let Some((ok, text)) = run("--self-test") {
        assert!(ok, "{text}");
    }
}

#[test]
fn register_of_the_repository_is_complete_and_current() {
    if let Some((ok, text)) = run("--check") {
        assert!(ok, "{text}");
    }
}
