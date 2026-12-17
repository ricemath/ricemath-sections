//! Behavioral checks for the public-function documentation gate.
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

/// True when `python3` runs. The tests of this repository tool skip with a reason when it does not.
fn python_available() -> bool {
    let found = Command::new("python3").arg("-V").output().is_ok();
    if !found {
        eprintln!("SKIP: python3 is not installed; the documentation checker needs it");
    }
    found
}

fn check(source: &str) -> Output {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let tree = root.join("target/fn-docs-test");
    fs::create_dir_all(tree.join("src/nested")).expect("test source directory");
    fs::write(tree.join("src/nested/sample.rs"), source).expect("test source");
    Command::new("python3")
        .arg("-I")
        .arg(root.join("tools/lint/check_fn_docs.py"))
        .arg(tree)
        .output()
        .expect("run documentation checker")
}

#[test]
fn public_function_docs_are_enforced() {
    if !python_available() {
        return;
    }
    // Given missing sections, when checked, then report the path, line and every section.
    let bad = check("pub fn missing() -> Result<(), ()> { Ok(()) }\n");
    let output = String::from_utf8(bad.stdout).expect("UTF-8 diagnostics");
    assert_eq!(bad.status.code(), Some(1), "{output}");
    assert!(output.contains("src/nested/sample.rs:1:"), "{output}");
    for heading in ["# Usage", "# Examples", "# See also", "# Errors"] {
        assert!(output.contains(heading), "{output}");
    }
    let docs =
        "/// # Usage\n/// Use it.\n/// # Examples\n/// Example.\n/// # See also\n/// Related.\n";
    // Given multiline Result returns, then Errors is required only on the returning function.
    let source = format!(
        "{docs}#[inline]\npub fn good(x: Result<(), ()>) {{}}\n{docs}pub fn bad()\n -> core::result::Result<(), ()> {{ Ok(()) }}\n"
    );
    let bad = check(&source);
    let output = String::from_utf8(bad.stdout).expect("UTF-8 diagnostics");
    assert_eq!(bad.status.code(), Some(1));
    assert_eq!(output.lines().count(), 1, "{output}");
    assert!(output.contains("# Errors"), "{output}");
    // Given complete docs, private helpers and decoys, then the checker passes.
    let source = format!(
        r##"{docs}#[inline]
    pub const fn good() {{}}
    {docs}/// # Errors
    pub fn result() -> Result<(), ()> {{ Ok(()) }}
    fn private() {{}}
    pub(crate) fn internal() {{}}
    /* outer /* pub fn decoy() {{}} */ comment */
    const TEXT: &str = r#"pub fn decoy() {{}}"#;
    "##
    );
    assert!(check(&source).status.success());
    // Given macro-generated accessors, then check each supplied doc literal.
    let source = r##"macro_rules! access {
        ($name:ident, $doc:literal) => { #[doc = $doc] pub fn $name() {} };
    }
    access!(good, r#"# Usage
    # Examples
    # See also"#);
    access!(bad, "missing sections");
    "##;
    assert_eq!(check(source).status.code(), Some(1));
    let good = source.replace("missing sections", "# Usage\\n# Examples\\n# See also");
    assert!(check(&good).status.success());
    // Given this crate, when checked, then every public function passes.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert!(
        Command::new("python3")
            .arg("-I")
            .arg(root.join("tools/lint/check_fn_docs.py"))
            .current_dir(root)
            .status()
            .expect("check crate")
            .success()
    );
}
