//! Coverage of the Fortran folder against the C header.
//!
//! - Given `capi/include/ricemath_sections.h`, When each `rm_sections_*` function is compared with
//!   the `bind(c, name=...)` names in `fortran/src/ricemath_sections.f90`, Then every name is present.
//! - Given a name removed from the Fortran source, When the same check runs, Then it names the function.

use std::collections::BTreeSet;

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
            names.insert(name.to_string());
        }
        rest = &tail[end..];
    }
    names
}

fn fortran_names(text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for line in text.lines() {
        if let Some(pos) = line.find("name=") {
            let tail = line[pos + 5..].trim_start_matches(['\'', '"']);
            let end = tail
                .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'))
                .unwrap_or(tail.len());
            if tail[..end].starts_with("rm_sections_") {
                names.insert(tail[..end].to_string());
            }
        }
    }
    names
}

fn missing(header: &str, fortran: &str) -> Vec<String> {
    let have = fortran_names(fortran);
    header_names(header).into_iter().filter(|n| !have.contains(n)).collect()
}

#[test]
fn every_header_function_has_a_fortran_binding() -> Result<(), Box<dyn core::error::Error>> {
    let root = env!("CARGO_MANIFEST_DIR");
    let header = std::fs::read_to_string(format!("{root}/capi/include/ricemath_sections.h"))?;
    let fortran = std::fs::read_to_string(format!("{root}/fortran/src/ricemath_sections.f90"))?;
    let absent = missing(&header, &fortran);
    assert!(absent.is_empty(), "Fortran folder lacks: {absent:?}");
    Ok(())
}

#[test]
fn a_removed_binding_is_named() {
    let header = "int32_t rm_sections_angle_equal(double a);\n";
    let fortran = "bind(c, name='rm_sections_other')\n";
    assert_eq!(missing(header, fortran), vec!["rm_sections_angle_equal".to_string()]);
    let fortran_ok = "bind(c, name='rm_sections_angle_equal')\n";
    assert!(missing(header, fortran_ok).is_empty());
}
