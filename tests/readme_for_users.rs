//! README.md is the crate page. These tests keep it a page for users of the crate.

const README: &str = include_str!("../README.md");

/// The byte position of a heading line.
fn heading(title: &str) -> Option<usize> {
    README.find(&format!("\n{title}\n"))
}

#[test]
fn starts_with_the_name_the_languages_line_and_a_plain_description() {
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-sections"));
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .is_some_and(|l| l.starts_with("**Languages:**"))
    );
    assert_eq!(lines.next(), Some(""));
    assert!(
        lines
            .next()
            .is_some_and(|l| l.contains("is a library that"))
    );
    assert!(README.find("is a library that") < heading("## Install"));
}

#[test]
fn sections_come_in_the_order_of_the_page() {
    let at = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ]
    .map(heading);
    assert!(at.iter().all(Option::is_some), "missing heading: {at:?}");
    assert!(at.is_sorted(), "wrong heading order: {at:?}");
    let add = README.find("cargo add ricemath-sections");
    assert!(add.is_some() && add < heading("## Quick start"));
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
        "not yet published",
        "## Other languages",
    ] {
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}

#[test]
fn install_guides_put_registry_commands_before_source_fallbacks() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let pages = ["csharp/README.md", "java/README.md", "vb/README.md"];
    let mut texts = Vec::with_capacity(pages.len());
    for page in pages {
        let path = root.join(page);
        let Ok(text) = std::fs::read_to_string(&path) else {
            eprintln!("skipping {page}: language folder is absent from this package");
            return;
        };
        texts.push(text);
    }
    let [csharp, java, vb] = texts.as_slice() else {
        unreachable!("the three language pages were loaded");
    };
    for (name, text, install, source) in [
        (
            "csharp/README.md",
            csharp.as_str(),
            "dotnet add package RiceMath.Sections --version 0.1.2",
            "If the registry does not have this version, build it from the source:",
        ),
        (
            "java/README.md",
            java.as_str(),
            "com.ricemath:ricemath-sections:0.1.2",
            "If the registry does not have this version, build it from the source:",
        ),
        (
            "vb/README.md",
            vb.as_str(),
            "dotnet add package RiceMath.Sections --version 0.1.2",
            "If the registry does not have this version, build it from the source:",
        ),
    ] {
        for banned in ["not on NuGet", "not on Maven Central", "not in NuGet"] {
            assert!(
                !text.to_lowercase().contains(&banned.to_lowercase()),
                "{name}: contains registry absence text {banned:?}"
            );
        }
        let install = text
            .find(install)
            .unwrap_or_else(|| panic!("{name}: install command missing"));
        let source = text
            .find(source)
            .unwrap_or_else(|| panic!("{name}: source fallback missing"));
        assert!(
            install < source,
            "{name}: source steps precede install command"
        );
    }
}

#[test]
fn has_release_notes_with_dates_and_the_footer() {
    let notes = README
        .split_once("\n## Release notes\n")
        .map_or("", |(_, rest)| rest.split("\n## ").next().unwrap_or(""));
    assert!(notes.contains("Rust 0.1.2 - 2026-12-14"));
    assert!(notes.contains("Rust 0.1.1 - 2026-12-08"));
    assert!(notes.contains("Rust 0.1.0 - 2026-12-08"));
    assert!(notes.find("0.1.2") < notes.find("0.1.1"), "newest first");
    assert!(notes.find("0.1.1") < notes.find("0.1.0"), "newest first");
    for text in [
        "https://justanyone.com",
        "Copyright (c) 2026 Kevin J. Rice",
        "MIT licence",
        "Apache Licence 2.0",
        "<!-- user-page -->",
    ] {
        assert!(README.contains(text), "README.md lacks {text:?}");
    }
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
}

#[test]
fn each_function_section_has_all_labels() {
    let functions = README
        .split_once("\n## Functions\n")
        .and_then(|(_, rest)| rest.split("\n## Errors\n").next())
        .unwrap_or("");
    let sections: Vec<&str> = functions.split("\n### `").skip(1).collect();
    assert!(sections.len() > 70, "found {} sections", sections.len());
    for section in sections {
        let name = section.split('`').next().unwrap_or("");
        for label in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(section.contains(label), "{name} has no {label}");
        }
    }
}
