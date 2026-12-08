//! README.md is the crate page. These tests keep it a page for users of the crate.

const README: &str = include_str!("../README.md");

/// The byte position of a heading line.
fn heading(title: &str) -> Option<usize> {
    README.find(&format!("\n{title}\n"))
}

#[test]
fn starts_with_the_crate_name_and_a_description() {
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-sections"));
    assert_eq!(lines.next(), Some(""));
    assert!(lines.next().is_some_and(|l| l.contains("calculates")));
}

#[test]
fn install_comes_before_the_example_and_the_licence() {
    let at = [
        "## Install",
        "## Example",
        "## What you can calculate",
        "## Citations and licence",
    ]
    .map(heading);
    assert!(at.iter().all(Option::is_some), "missing heading: {at:?}");
    assert!(at.is_sorted(), "wrong heading order: {at:?}");
    let add = README.find("cargo add ricemath-sections");
    assert!(add.is_some() && add < heading("## Example"));
}

#[test]
fn has_no_text_about_work_on_the_repository() {
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}

#[test]
fn each_other_language_has_a_header_a_status_and_a_document() {
    let languages = [
        ("Python", "docs/python.md"),
        ("C", "docs/c-api.md"),
        ("WebAssembly and JavaScript", "docs/wasm.md"),
        ("Go", "docs/go.md"),
        ("Perl", "docs/perl.md"),
        ("Excel (Office add-in)", "docs/excel.md"),
        ("Excel (XLL add-in)", "docs/excel-xll.md"),
        ("MATLAB and Octave", "docs/matlab.md"),
    ];
    let start = heading("## Other languages");
    assert!(start.is_some() && start > heading("## Example"));
    let mut last = start;
    for (name, document) in languages {
        let at = heading(&format!("### {name}"));
        assert!(at > last, "missing or out of order: {name}");
        last = at;
        let body = at.map_or("", |i| &README[i + 1..]);
        let body = body.split("\n##").next().unwrap_or("");
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "no status: {name}"
        );
        let link = format!("See [{document}]({document}).");
        assert!(body.contains(&link), "no link: {name}");
    }
    assert!(last < heading("## Citations and licence"));
}
