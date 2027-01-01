//! Checks that the independent assessment reports its open findings consistently.

use std::{fs, path::Path};

#[test]
fn final_grade_is_the_lowest_open_finding() {
    // Given the assessment, when its open grades are read, then the last line gives the lowest.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/sverif").is_dir() {
        return;
    }
    let report = fs::read_to_string(root.join("docs/sverif/report.md")).expect("report");
    let assessment = report
        .split_once("## Current independent assessment")
        .expect("current assessment")
        .1;
    let mut grade = "A";
    let mut findings = 0;
    for line in assessment.lines().filter(|line| line.starts_with("| F")) {
        let cells: Vec<_> = line.split('|').map(str::trim).collect();
        if cells[1] == "Finding" {
            continue;
        }
        assert_eq!(cells.len(), 7, "finding row: {line}");
        assert!(["closed", "open", "limit"].contains(&cells[2]));
        assert!(["A", "B", "C", "D", "E", "F"].contains(&cells[3]));
        assert!(!cells[5].is_empty(), "evidence is required");
        if cells[2] != "closed" && cells[3] > grade {
            grade = cells[3];
        }
        findings += 1;
    }
    assert_eq!(findings, 9);
    let last = report.lines().last().expect("last line");
    let fields: Vec<_> = last.split_whitespace().collect();
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0], "SVERIF:");
    assert_eq!(fields[1], grade);
    assert_eq!(fields[2], "2027-01-01");
    assert_eq!(fields[3], "e9bffee8e6590c68bfc78800c10968821ae370eb");
}

#[test]
fn deferred_checks_and_precision_mismatch_stay_visible() {
    // Given the frozen criteria, when the recheck is read, then unproved claims stay open.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/sverif").is_dir() {
        return;
    }
    let report = fs::read_to_string(root.join("docs/sverif/report.md")).expect("report");
    let followups = fs::read_to_string(root.join("docs/sverif/followups.md")).expect("follow-ups");
    assert!(report.lines().any(|line| line.starts_with("| D6.5 | no |")));
    assert!(
        report
            .lines()
            .any(|line| line.starts_with("| D7.7 | SKIPPED |"))
    );
    assert!(
        report
            .lines()
            .any(|line| line.starts_with("| D7.8 | SKIPPED |"))
    );
    for id in ["D2.4", "D6.5", "D7.7"] {
        assert!(
            followups
                .lines()
                .any(|line| line.starts_with(&format!("| {id} | open |")))
        );
    }
}
