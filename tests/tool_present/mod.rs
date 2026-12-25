//! Shared helper: tells a test whether an outside program starts on this machine.

/// True when `program` starts. In the gate a missing program is an error, not a skip.
// Used by test crates that start an outside program; not every test crate includes it.
#[allow(dead_code)]
pub(crate) fn tool_present(program: &str, version_argument: &str) -> bool {
    let starts = std::process::Command::new(program)
        .arg(version_argument)
        .output()
        .is_ok_and(|o| o.status.success());
    assert!(
        starts || std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
        "the gate needs {program}"
    );
    if !starts {
        eprintln!("SKIP: {program} is not installed");
    }
    starts
}
