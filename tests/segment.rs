//! `CircularSegment` against every fixture row (routes O and P; see `tests/common/mod.rs`),
//! and the property of its spec: half angles `a` and `pi - a` of one radius make the circle,
//! and the area rises with the half angle.

#[expect(
    clippy::float_cmp,
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_sections::segment::CircularSegment;
use ricemath_sections::{Float, Shape};

fn circular_segment<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("circular_segment", |p| {
        CircularSegment::new(p[0], p[1])?.section()
    })
}

#[test]
fn circular_segment_replays_the_f64_fixtures() {
    let report = circular_segment::<f64>();
    assert_eq!((report.rows, report.error_rows), (23, 8));
    eprintln!("circular_segment f64: {report:?}");
}

#[test]
fn circular_segment_replays_the_f32_fixtures() {
    let report = circular_segment::<f32>();
    assert_eq!((report.rows, report.error_rows), (23, 10));
    eprintln!("circular_segment f32: {report:?}");
}

#[test]
fn complementary_half_angles_make_the_circle() {
    let r = 1.0_f64;
    let r2 = r * r;
    let circle_area = core::f64::consts::PI * r2;
    let circle_iyy = core::f64::consts::PI * r2 * r2 / 4.0;
    let tol_a = 64.0 * f64::EPSILON * circle_area;
    let tol_i = 64.0 * f64::EPSILON * circle_iyy;
    for a in [0.4_f64, 1.0, 1.5] {
        let small = CircularSegment::new(r, a).unwrap().section().unwrap();
        let large = CircularSegment::new(r, core::f64::consts::PI - a)
            .unwrap()
            .section()
            .unwrap();
        assert!(
            (small.area + large.area - circle_area).abs() <= tol_a,
            "areas at {a}"
        );
        assert!(
            (small.iyy + large.iyy - circle_iyy).abs() <= tol_i,
            "iyy at {a}"
        );
    }
}

#[test]
fn the_area_rises_with_the_half_angle() {
    let r = 1.0_f64;
    let pi = core::f64::consts::PI;
    let angles = [0.4_f64, 1.0, 1.5, pi - 1.5, pi - 1.0, pi - 0.4];
    let mut previous = 0.0_f64;
    for a in angles {
        let area = CircularSegment::new(r, a).unwrap().section().unwrap().area;
        assert!(area > previous, "area at {a} did not rise");
        previous = area;
    }
}
