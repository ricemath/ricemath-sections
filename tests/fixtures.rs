//! Checks of the fixture files themselves: both file types hold the items of the plan, every
//! value row has a tolerance factor, and the inputs of every row can be read and scaled.

#[expect(
    clippy::float_cmp,
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

const SECTIONS: [&str; 21] = [
    "rectangle",
    "circle",
    "hollow_circle",
    "hollow_rectangle",
    "ellipse",
    "hollow_ellipse",
    "triangle",
    "trapezoid",
    "regular_polygon",
    "circular_sector",
    "circular_segment",
    "semicircle",
    "i_shape",
    "i_shape_symmetric",
    "channel",
    "tee",
    "angle",
    "angle_equal",
    "z_shape",
    "polygon",
    "composite",
];

const TORSION: [&str; 7] = [
    "torsion_circle",
    "torsion_hollow_circle",
    "torsion_ellipse",
    "torsion_equilateral_triangle",
    "torsion_rectangle",
    "torsion_thin_wall_closed",
    "torsion_thin_wall_open_approx",
];

fn check(file: &str, columns: &[&str], want: &[&str], rows: usize, k_min: f64) {
    let all = common::read_rows(file, columns);
    assert_eq!(all.len(), rows, "{file}");
    let mut names: Vec<&str> = all.iter().map(|r| r.item.as_str()).collect();
    names.sort_unstable();
    names.dedup();
    let mut want = want.to_vec();
    want.sort_unstable();
    assert_eq!(names, want, "{file}");
    for r in &all {
        if r.error.is_none() {
            assert!(r.k >= k_min, "{file}: {r:?}");
            assert!(r.values[0].is_some(), "{file}: {r:?}");
        } else {
            assert!(r.values.iter().all(Option::is_none), "{file}: {r:?}");
        }
        if !r.params.is_empty() {
            assert_eq!(r.mask.len(), r.params.len(), "{file}: {r:?}");
        }
        let doubled = common::params::<f64>(r, 2.0);
        assert_eq!(doubled.len(), r.params.len(), "{file}: {r:?}");
    }
}

#[test]
fn both_section_files_hold_the_items_of_the_plan() {
    check("sections.tsv", &common::FIELDS, &SECTIONS, 544, 32.0);
    check("sections_f32.tsv", &common::FIELDS, &SECTIONS, 544, 32.0);
}

#[test]
fn both_torsion_files_hold_the_functions_of_the_plan() {
    check("torsion.tsv", &common::TORSION, &TORSION, 110, 32.0);
    check("torsion_f32.tsv", &common::TORSION, &TORSION, 110, 32.0);
}

#[test]
fn both_plastic_files_have_rows() {
    check(
        "plastic.tsv",
        &common::PLASTIC,
        &["polygon_plastic"],
        15,
        64.0,
    );
    check(
        "plastic_f32.tsv",
        &common::PLASTIC,
        &["polygon_plastic"],
        15,
        64.0,
    );
}
