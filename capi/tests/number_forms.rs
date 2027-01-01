//! The shared index drives C forms and their generated examples.
use std::path::Path;
use std::process::Command;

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
