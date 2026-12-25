//! Coverage of the Excel XLL folder against the C header.
//!
//! - Given `capi/include/ricemath_sections.h`, When each `rm_sections_*` function (not `_f32`, not
//!   `_u`) is looked up in `excel-xll/src/udf_list.h` and `excel-xll/src/xll.c`, Then it is present
//!   or listed in `EXCEPTIONS` with a reason.
//! - Given the five functions of the owner list, When the folder is read, Then each has a UDF entry.
//! - Given a copy of the folder without one function, When the check runs, Then it names the function.

use std::collections::BTreeSet;

/// Functions that the header has and the XLL folder does not offer, each with its reason.
const EXCEPTIONS: &[(&str, &str)] = &[
    ("error_kind", "diagnostic lookup of the C library, not a section; the worksheet has no use for it"),
    ("error_kind_name", "diagnostic text lookup of the C library, not a section"),
    ("status_name", "diagnostic text lookup of the C library, not a section"),
    ("version", "library version text, not a section"),
    // OPEN, owner decision: plain shape constructors with no worksheet entry yet. Not a finished
    // reason; remove each line when its UDF entry is added.
    ("rectangle", "OPEN: plain constructor, no UDF entry in udf_list.h"),
    ("circle", "OPEN: plain constructor, no UDF entry in udf_list.h"),
    ("ellipse", "OPEN: plain constructor, no UDF entry in udf_list.h"),
    ("hollow_circle", "OPEN: plain constructor, no UDF entry in udf_list.h"),
    ("channel", "OPEN: plain constructor, no UDF entry in udf_list.h"),
    ("i_shape_symmetric", "OPEN: plain constructor, no UDF entry in udf_list.h"),
    ("z_shape", "OPEN: plain constructor, no UDF entry in udf_list.h"),
    ("angle", "OPEN: plain constructor, no UDF entry in udf_list.h"),
    ("triangle", "OPEN: plain constructor, no UDF entry in udf_list.h"),
];

/// The five functions named by the owner list. Each must have a UDF entry.
const REQUIRED: &[&str] = &["angle_equal", "composite", "hollow_ellipse", "regular_polygon", "trapezoid"];

fn header_names(text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut rest = text;
    while let Some(pos) = rest.find("rm_sections_") {
        let tail = &rest[pos..];
        let end = tail
            .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
            .unwrap_or(tail.len());
        let name = &tail[..end];
        if tail[end..].starts_with('(') {
            names.insert(name.trim_start_matches("rm_sections_").to_string());
        }
        rest = &tail[end..];
    }
    names
}

fn has_entry(sources: &str, name: &str) -> bool {
    ["UDF(", "UDF_U1(", "UDF_U2("]
        .iter()
        .any(|macro_name| sources.contains(&format!("{macro_name}{name},")))
}

/// Names of header functions that the XLL folder must cover but does not.
fn missing(header: &str, sources: &str) -> Vec<String> {
    header_names(header)
        .into_iter()
        .filter(|n| !n.ends_with("_f32") && !n.ends_with("_u"))
        .filter(|n| !EXCEPTIONS.iter().any(|(e, _)| e == n))
        .filter(|n| !has_entry(sources, n))
        .collect()
}

fn read(root: &str, path: &str) -> Result<String, Box<dyn core::error::Error>> {
    Ok(std::fs::read_to_string(format!("{root}/{path}"))?)
}

#[test]
fn every_header_function_has_an_xll_entry() -> Result<(), Box<dyn core::error::Error>> {
    let root = env!("CARGO_MANIFEST_DIR");
    let header = read(root, "capi/include/ricemath_sections.h")?;
    let sources = format!("{}{}", read(root, "excel-xll/src/udf_list.h")?, read(root, "excel-xll/src/xll.c")?);
    let absent = missing(&header, &sources);
    assert!(absent.is_empty(), "Excel XLL folder lacks: {absent:?}");
    Ok(())
}

#[test]
fn the_owner_list_functions_have_entries() -> Result<(), Box<dyn core::error::Error>> {
    let root = env!("CARGO_MANIFEST_DIR");
    let sources = format!("{}{}", read(root, "excel-xll/src/udf_list.h")?, read(root, "excel-xll/src/xll.c")?);
    for name in REQUIRED {
        assert!(has_entry(&sources, name), "Excel XLL folder lacks {name}");
    }
    Ok(())
}

#[test]
fn a_removed_entry_is_named() {
    let header = "int32_t rm_sections_angle_equal(double a);\nconst char *rm_sections_version(void);\n";
    let sources = "UDF(other, OTHER, X, \"x\")\n";
    assert_eq!(missing(header, sources), vec!["angle_equal".to_string()]);
    let sources_ok = "UDF(angle_equal, ANGLE_EQUAL, ANGLE_EQUAL, \"x\")\n";
    assert!(missing(header, sources_ok).is_empty());
    assert!(has_entry("UDF_U1(torsion_circle, diameter)", "torsion_circle"));
}
