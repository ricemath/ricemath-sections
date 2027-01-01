//! Regression checks for the independent verification follow-up documentation.

use std::{fs, path::Path};

#[test]
fn release_notes_name_the_beyond_01_constructors() {
    // Given the checkout, when release notes are read, then the omitted constructors have a release.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/sverif").is_dir() {
        println!("sverif documentation is absent from the package; release-note check skipped");
        return;
    }
    let notes = fs::read_to_string(root.join("CHANGELOG.md")).expect("release notes");
    for name in [
        "CircularSector::annular",
        "HollowRectangle::rounded",
        "IShape::symmetric_filleted",
    ] {
        assert!(
            notes
                .lines()
                .any(|line| line.contains("Rust 0.1.0") && line.contains(name)),
            "missing release correction for {name}"
        );
    }
}

#[test]
fn followups_record_repairs_and_deferred_checks() {
    // Given the checkout, when follow-ups are read, then each finding has evidence or a limit.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/sverif").is_dir() {
        println!("sverif documentation is absent from the package; follow-up check skipped");
        return;
    }
    let followups = fs::read_to_string(root.join("docs/sverif/followups.md")).expect("follow-ups");
    for id in ["F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9"] {
        assert!(
            followups
                .lines()
                .any(|line| line.starts_with(&format!("| {id} | repaired |"))),
            "missing repair record for {id}"
        );
    }
    for id in ["D2.4", "D7.7"] {
        assert!(
            followups
                .lines()
                .any(|line| line.starts_with(&format!("| {id} | open |"))),
            "missing deferred-check reason for {id}"
        );
    }
    assert!(followups.contains("release_notes_name_the_beyond_01_constructors"));
    assert!(followups.contains("No grade is assigned"));
}
