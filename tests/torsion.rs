//! Torsion fixture replays and the independent relations of each spec, for both float types.

#![expect(
    clippy::float_cmp,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[expect(
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_sections::torsion::*;
use ricemath_sections::{Circle, Float, HollowCircle, Shape};

fn circle<T: Float>() -> common::Report {
    common::replay_torsion::<T, _>("torsion_circle", |p| torsion_circle(p[0]))
}
fn hollow_circle<T: Float>() -> common::Report {
    common::replay_torsion::<T, _>("torsion_hollow_circle", |p| {
        torsion_hollow_circle(p[0], p[1])
    })
}
fn ellipse<T: Float>() -> common::Report {
    common::replay_torsion::<T, _>("torsion_ellipse", |p| torsion_ellipse(p[0], p[1]))
}
fn equilateral_triangle<T: Float>() -> common::Report {
    common::replay_torsion::<T, _>("torsion_equilateral_triangle", |p| {
        torsion_equilateral_triangle(p[0])
    })
}
fn rectangle<T: Float>() -> common::Report {
    common::replay_torsion::<T, _>("torsion_rectangle", |p| torsion_rectangle(p[0], p[1]))
}
fn thin_wall_closed<T: Float>() -> common::Report {
    common::replay_torsion::<T, _>("torsion_thin_wall_closed", |p| {
        torsion_thin_wall_closed(p[0], &common::pairs(&p[1..]))
    })
}
fn thin_wall_open_approx<T: Float>() -> common::Report {
    common::replay_torsion::<T, _>("torsion_thin_wall_open_approx", |p| {
        torsion_thin_wall_open_approx(&common::pairs(p))
    })
}

macro_rules! replay_tests {
    ($helper:ident, $f64:ident, $f32:ident, $rows:expr, $errors64:expr, $errors32:expr) => {
        #[test]
        fn $f64() {
            let report = $helper::<f64>();
            assert_eq!((report.rows, report.error_rows), ($rows, $errors64));
        }
        #[test]
        fn $f32() {
            let report = $helper::<f32>();
            assert_eq!((report.rows, report.error_rows), ($rows, $errors32));
        }
    };
}
replay_tests!(circle, circle_f64, circle_f32, 15, 6, 8);
replay_tests!(
    hollow_circle,
    hollow_circle_f64,
    hollow_circle_f32,
    20,
    11,
    13
);
replay_tests!(ellipse, ellipse_f64, ellipse_f32, 19, 10, 12);
replay_tests!(equilateral_triangle, triangle_f64, triangle_f32, 15, 6, 8);
replay_tests!(rectangle, rectangle_f64, rectangle_f32, 23, 10, 12);
replay_tests!(thin_wall_closed, closed_f64, closed_f32, 11, 7, 7);
replay_tests!(thin_wall_open_approx, open_f64, open_f32, 7, 4, 4);

fn close<T: Float>(actual: T, expected: T, eps: f64) {
    assert!(
        (actual - expected).abs() <= T::from_f64(eps) * T::EPSILON * expected.abs(),
        "actual {actual}, expected {expected}"
    );
}

fn solid_properties<T: Float>() {
    for size in [0.37, 1.0, 12.5] {
        let d = T::from_f64(size);
        let t = d / T::from_f64(10.0);
        close(
            torsion_circle(d).unwrap(),
            Circle::new(d).unwrap().section().unwrap().polar,
            8.0,
        );
        close(
            torsion_hollow_circle(d, t).unwrap(),
            HollowCircle::new(d, t).unwrap().section().unwrap().polar,
            8.0,
        );
        close(
            torsion_ellipse(d, d).unwrap(),
            torsion_circle(d).unwrap(),
            8.0,
        );
        let triangle = torsion_equilateral_triangle(d).unwrap();
        let polar = T::from_f64(3.0).sqrt() * (d * d) * (d * d) / T::from_f64(48.0);
        assert!(triangle < polar);
        for ratio in [1.0, 2.5, 1000.0] {
            let l = d * T::from_f64(ratio);
            assert_eq!(torsion_ellipse(l, d), torsion_ellipse(d, l));
            assert_eq!(torsion_rectangle(l, d), torsion_rectangle(d, l));
            let j = torsion_rectangle(l, d).unwrap();
            let limit = l * d * d * d / T::from_f64(3.0);
            assert!(j < limit);
            assert!(torsion_rectangle(l * T::TWO, d).unwrap() > j);
            if ratio == 1000.0 {
                assert!((j - limit).abs() <= T::from_f64(0.001) * limit);
            }
        }
    }
}

fn thin_wall_properties<T: Float>() {
    for radius in [0.37, 1.0, 12.5] {
        let r = T::from_f64(radius);
        let t = r / T::from_f64(100.0);
        let length = T::TWO * T::PI * r;
        let area = T::PI * r * r;
        let closed = torsion_thin_wall_closed(area, &[[length, t]]).unwrap();
        close(closed, T::TWO * T::PI * r * r * r * t, 8.0);
        close(
            torsion_thin_wall_closed(area, &[[length / T::TWO, t]; 2]).unwrap(),
            closed,
            8.0,
        );
        let open = torsion_thin_wall_open_approx(&[[length, t]]).unwrap();
        close(open, length * t * t * t / T::from_f64(3.0), 4.0);
        let other = [r, t * T::TWO];
        close(
            torsion_thin_wall_open_approx(&[[length, t], other]).unwrap(),
            open + torsion_thin_wall_open_approx(&[other]).unwrap(),
            4.0,
        );
    }
}

#[test]
fn solid_properties_f64() {
    solid_properties::<f64>();
}
#[test]
fn solid_properties_f32() {
    solid_properties::<f32>();
}
#[test]
fn thin_wall_properties_f64() {
    thin_wall_properties::<f64>();
}
#[test]
fn thin_wall_properties_f32() {
    thin_wall_properties::<f32>();
}
