//! The shared index drives C forms and their generated examples.
use std::path::Path;
use std::process::Command;

// Given each indexed form, when coverage is read, then it has a tested export or a documented reason.
#[test]
fn every_indexed_form_has_a_tested_export_or_a_documented_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let read = |path: &str| std::fs::read_to_string(root.join(path)).unwrap();
    let index = read("docs/number-forms.tsv");
    let coverage = read("docs/c-number-forms.tsv");
    let header = read("capi/include/ricemath_sections.h");
    let examples = read("capi/tests/number_forms_generated.rs");
    for page in ["docs/c-api.md", "capi/README.md"] {
        let text = read(page);
        assert!(
            text.contains("## Number types"),
            "{page}: missing number types"
        );
        assert!(
            text.contains("c-number-forms.tsv"),
            "{page}: missing coverage link"
        );
    }
    for line in index.lines().skip(1) {
        let row: Vec<_> = line.split('\t').collect();
        let matches: Vec<_> = coverage
            .lines()
            .skip(1)
            .map(|line| line.split('\t').collect::<Vec<_>>())
            .filter(|entry| entry[0] == row[0] && entry[1] == row[1])
            .collect();
        assert_eq!(matches.len(), 1, "{}::{}: coverage row", row[0], row[1]);
        let entry = &matches[0];
        assert_eq!(entry.len(), 7);
        for (column, index_column, form) in [(3, 3, "f32"), (4, 5, "ratio"), (5, 6, "i64")] {
            if entry[column] == "-" {
                assert!(
                    row[index_column] == "-" || !entry[6].trim().is_empty(),
                    "{} {form}: missing export and reason",
                    row[1]
                );
                continue;
            }
            assert!(
                header.contains(&format!(" {}(", entry[column])),
                "{}: missing declaration",
                entry[column]
            );
            // Scalar ratio/i64 bindings and their float forms use the index examples.
            // Existing array forms are exercised by the C fixture replay.
            if entry[4] != "-" || entry[5] != "-" {
                let name = entry[column].strip_prefix("rm_sections_").unwrap();
                assert!(
                    examples.contains(&format!("fn {name}_")),
                    "{name}: missing example"
                );
            }
        }
    }
}

#[test]
fn the_shared_index_and_c_coverage_are_current() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let result = Command::new("python3")
        .args(["-I", "tools/gen_c_number_forms.py", "--check"])
        .current_dir(root)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}

#[test]
fn a_result_above_float_range_stays_double_and_f32_overflow_is_an_error() {
    use ricemath_sections_capi::{
        RM_SECTIONS_INVALID_INPUT, RM_SECTIONS_OUT_OF_RANGE, rm_sections_error_kind,
        rm_sections_torsion_circle_f32, rm_sections_torsion_circle_i64,
    };
    let mut out = 0.0;
    let mut single = 17.0_f32;
    // SAFETY: the output is an aligned local, and detail is null.
    let code =
        unsafe { rm_sections_torsion_circle_i64(1_i64 << 34, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(code, 0);
    assert!(out > f64::from(f32::MAX));
    // SAFETY: the output is an aligned local, and detail is null.
    let code =
        unsafe { rm_sections_torsion_circle_f32(f32::MAX, &raw mut single, core::ptr::null_mut()) };
    assert_eq!(rm_sections_error_kind(code), RM_SECTIONS_OUT_OF_RANGE);
    assert_eq!(single, 17.0);
    // SAFETY: the output is an aligned local, and detail is null.
    let code = unsafe {
        rm_sections_torsion_circle_f32(f32::INFINITY, &raw mut single, core::ptr::null_mut())
    };
    assert_eq!(rm_sections_error_kind(code), RM_SECTIONS_INVALID_INPUT);
}
