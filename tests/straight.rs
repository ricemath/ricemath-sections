//! `Triangle`, `Trapezoid` and `RegularPolygon` against every fixture row (routes O
//! and P) and the properties of their specs.

#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[expect(
    clippy::float_cmp,
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_sections::straight::{RegularPolygon, Trapezoid, Triangle};
use ricemath_sections::{Float, Rectangle, Shape};

fn triangle<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("triangle", |p| Triangle::new(p[0], p[1], p[2])?.section())
}

fn trapezoid<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("trapezoid", |p| Trapezoid::new(p[0], p[1], p[2])?.section())
}

fn regular_polygon_from_fixture<T: Float>(
    p: &[T],
) -> Result<ricemath_sections::Section<T>, ricemath_sections::Error> {
    let sides = p[0].to_f64();
    if !sides.is_finite() || sides.fract() != 0.0 || !(3.0..=f64::from(u32::MAX)).contains(&sides) {
        return Err(ricemath_sections::Error::InvalidInput {
            name: "sides",
            reason: "must be an integer in the u32 range and at least 3",
        });
    }
    RegularPolygon::new(sides as u32, p[1])?.section()
}

fn regular_polygon<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("regular_polygon", regular_polygon_from_fixture)
}

fn counts(report: &common::Report) -> (usize, usize) {
    (report.rows, report.error_rows)
}

fn covers_baseline(report: &common::Report, values: usize, errors: usize) {
    // Densification adds rows; retain baseline coverage without fixing the grid size.
    assert!(report.rows - report.error_rows >= values);
    assert!(report.error_rows >= errors);
}

#[test]
fn triangle_replays_the_f64_fixtures() {
    assert_eq!(counts(&triangle::<f64>()), (27, 12));
}
#[test]
fn triangle_replays_the_f32_fixtures() {
    assert_eq!(counts(&triangle::<f32>()), (27, 14));
}
#[test]
fn trapezoid_replays_the_f64_fixtures() {
    covers_baseline(&trapezoid::<f64>(), 12, 14);
}
#[test]
fn trapezoid_replays_the_f32_fixtures() {
    covers_baseline(&trapezoid::<f32>(), 10, 16);
}
#[test]
fn regular_polygon_replays_the_f64_fixtures() {
    covers_baseline(&regular_polygon::<f64>(), 13, 8);
}
#[test]
fn regular_polygon_replays_the_f32_fixtures() {
    covers_baseline(&regular_polygon::<f32>(), 11, 10);
}

/// `|y - o|` is at most 16 eps of `scale` (the spec's route P tolerance).
fn within_16_eps<T: Float>(y: T, o: T, scale: T) -> bool {
    (y - o).abs() <= T::from_u32(16) * T::EPSILON * scale
}

fn triangle_matches_its_mirror<T: Float>(b: T, h: T, a: T) {
    let left = Triangle::new(b, h, a).unwrap();
    assert_eq!((left.base(), left.height(), left.apex_offset()), (b, h, a));
    let s = left.section().unwrap();
    let m = Triangle::new(b, h, b - a).unwrap().section().unwrap();
    assert!(within_16_eps(s.area, m.area, s.polar));
    assert!(within_16_eps(s.ixx, m.ixx, s.polar));
    assert!(within_16_eps(s.iyy, m.iyy, s.polar));
    assert!(within_16_eps(s.ixy, -m.ixy, s.polar));
}

#[test]
fn a_triangle_and_its_mirror_image_share_area_and_moments() {
    // Apex inside the base, on each end, left of the base, and right of the base.
    for (b, h, a) in [
        (2.0_f64, 1.0, 0.3),
        (3.0, 2.0, 0.0),
        (3.0, 2.0, 3.0),
        (1.0, 4.0, -2.0),
        (1.0, 4.0, 5.0),
        (1e-6, 2e-6, -3e-6),
        (1e6, 2e6, 4e6),
    ] {
        triangle_matches_its_mirror(b, h, a);
    }
    for (b, h, a) in [
        (2.0_f32, 1.0, 0.3),
        (1.0, 4.0, -2.0),
        (1.0, 4.0, 5.0),
        (1e-3, 2e-3, 4e-3),
    ] {
        triangle_matches_its_mirror(b, h, a);
    }
}

fn equal_trapezoid_matches_rectangle<T: Float>(b: T, h: T) {
    let trap = Trapezoid::new(b, b, h).unwrap();
    assert_eq!(trap.bottom_width(), b);
    assert_eq!((trap.top_width(), trap.height()), (b, h));
    let t = trap.section().unwrap();
    let r = Rectangle::new(b, h).unwrap().section().unwrap();
    let (px, py) = (t.zpx.unwrap(), t.zpy.unwrap());
    let (rx, ry) = (r.zpx.unwrap(), r.zpy.unwrap());
    assert!(within_16_eps(t.area, r.area, r.area));
    assert!(within_16_eps(t.ixx, r.ixx, r.ixx));
    assert!(within_16_eps(t.iyy, r.iyy, r.iyy));
    assert!(within_16_eps(px, rx, rx));
    assert!(within_16_eps(py, ry, ry));
}

#[test]
fn an_equal_trapezoid_matches_the_rectangle() {
    for (b, h) in [
        (2.0_f64, 1.0),
        (4.0, 0.5),
        (0.3, 7.0),
        (1e-4, 1e-4),
        (8.0, 8.0),
    ] {
        equal_trapezoid_matches_rectangle(b, h);
    }
    for (b, h) in [(2.0_f32, 1.0), (0.3, 7.0), (1e-3, 4e-3)] {
        equal_trapezoid_matches_rectangle(b, h);
    }
}

fn square_polygon_matches_the_square<T: Float>(r: T) {
    let poly = RegularPolygon::new(4, r).unwrap();
    assert_eq!((poly.sides(), poly.circumradius()), (4, r));
    let p = poly.section().unwrap();
    let side = r * T::TWO.sqrt();
    let q = Rectangle::new(side, side).unwrap().section().unwrap();
    assert!(within_16_eps(p.area, q.area, q.area));
    assert!(within_16_eps(p.ixx, q.ixx, q.ixx));
    assert!(within_16_eps(p.iyy, q.iyy, q.iyy));
}

#[test]
fn a_four_sided_polygon_matches_the_square_and_moments_are_equal() {
    for r in [1.0_f64, 2.5, 0.01, 100.0] {
        square_polygon_matches_the_square(r);
    }
    for r in [1.0_f32, 0.5, 20.0] {
        square_polygon_matches_the_square(r);
    }
    for n in [3_u32, 5, 6, 12] {
        for r in [1.0_f64, 0.2] {
            let s = RegularPolygon::new(n, r).unwrap().section().unwrap();
            assert_eq!(s.ixx, s.iyy);
        }
        let s = RegularPolygon::new(n, 1.0_f32).unwrap().section().unwrap();
        assert_eq!(s.ixx, s.iyy);
    }
}

#[test]
fn polygon_fixture_counts_are_checked_before_integer_conversion() {
    for sides in [3.1, f64::NAN, f64::INFINITY, 4_294_967_296.0] {
        // Reject fixture values outside the constructor's u32 domain before casting.
        let p = [sides, 1.0];
        assert!(regular_polygon_from_fixture(&p).is_err());
    }
    assert!(regular_polygon_from_fixture(&[8.0, 0.6]).is_ok());
}

fn regression_inputs_are_present<T: Float>() {
    for (item, inputs) in [
        (
            "trapezoid",
            vec![
                vec![1.9, 1.1, 1.0],
                vec![2.8, 0.100_899_999_999_999_99, 1.9],
            ],
        ),
        ("regular_polygon", vec![vec![8.0, 0.6]]),
    ] {
        let rows = common::rows_of::<T>("sections", &common::FIELDS, item);
        for input in inputs {
            let rounded: Vec<f64> = input.into_iter().map(|v| T::from_f64(v).to_f64()).collect();
            assert!(
                rows.iter()
                    .any(|row| row.error.is_none() && row.params == rounded)
            );
        }
    }
}

#[test]
fn interior_density_regressions_remain_in_the_normal_replay() {
    regression_inputs_are_present::<f64>();
    regression_inputs_are_present::<f32>();
}
