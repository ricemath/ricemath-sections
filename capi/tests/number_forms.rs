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
    use ricemath_sections_capi::*;
    let mut out = 0.0;
    let mut single = 17.0_f32;
    // SAFETY: the outputs are aligned locals, and the optional detail is null.
    unsafe {
        assert_eq!(
            rm_sections_torsion_circle_i64(1_i64 << 34, &mut out, core::ptr::null_mut()),
            0
        );
        assert!(out > f64::from(f32::MAX));
        assert_eq!(
            rm_sections_error_kind(rm_sections_torsion_circle_f32(
                f32::MAX,
                &mut single,
                core::ptr::null_mut()
            )),
            RM_SECTIONS_OUT_OF_RANGE
        );
        assert_eq!(single, 17.0);
        assert_eq!(
            rm_sections_error_kind(rm_sections_torsion_circle_f32(
                f32::INFINITY,
                &mut single,
                core::ptr::null_mut()
            )),
            RM_SECTIONS_INVALID_INPUT
        );
    }
}
