//! Runs the self-test of `tools/gate_scope.py`, which checks the shorter gate of a review.
//! The crate package has no `tools/` folder, so the test passes with a message when python3 or the
//! file is not there.

use std::path::Path;
use std::process::Command;

/// The self-test of `tools/gate_scope.py` exits 0 and prints its ok line.
#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.is_file() {
        eprintln!("gate_scope self-test skipped: tools/gate_scope.py is not in this package");
        return;
    }
    let Ok(out) = Command::new("python3")
        .args(["-I", "tools/gate_scope.py", "--self-test"])
        .current_dir(root)
        .output()
    else {
        assert_ne!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref(),
            Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("gate_scope self-test skipped: python3 is not installed");
        return;
    };
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{text}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        text.contains("gate_scope self-test: ok"),
        "unexpected output: {text}"
    );
}
