//! `Triangle`, `Trapezoid` and `RegularPolygon` against every fixture row (routes O
//! and P; see `tests/common/mod.rs`), and the properties of their specs: a triangle
//! matches its mirror image, an equal trapezoid matches the rectangle, and a
//! four-sided regular polygon matches the square.

mod common;

use ricemath_sections::straight::{RegularPolygon, Trapezoid, Triangle};
use ricemath_sections::{Float, Rectangle, Shape};

fn triangle<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("triangle", |p| Triangle::new(p[0], p[1], p[2])?.section())
}

fn trapezoid<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("trapezoid", |p| Trapezoid::new(p[0], p[1], p[2])?.section())
}

fn regular_polygon<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("regular_polygon", |p| {
        RegularPolygon::new(p[0].to_f64() as u32, p[1])?.section()
    })
}

#[test]
fn triangle_replays_the_f64_fixtures() {
    let report = triangle::<f64>();
    assert_eq!((report.rows, report.error_rows), (27, 12));
    eprintln!("triangle f64: {report:?}");
}

#[test]
fn triangle_replays_the_f32_fixtures() {
    let report = triangle::<f32>();
    assert_eq!((report.rows, report.error_rows), (27, 14));
    eprintln!("triangle f32: {report:?}");
}

#[test]
fn trapezoid_replays_the_f64_fixtures() {
    let report = trapezoid::<f64>();
    assert_eq!((report.rows, report.error_rows), (26, 14));
    eprintln!("trapezoid f64: {report:?}");
}

#[test]
fn trapezoid_replays_the_f32_fixtures() {
    let report = trapezoid::<f32>();
    assert_eq!((report.rows, report.error_rows), (26, 16));
    eprintln!("trapezoid f32: {report:?}");
}

#[test]
fn regular_polygon_replays_the_f64_fixtures() {
    let report = regular_polygon::<f64>();
    assert_eq!((report.rows, report.error_rows), (21, 8));
    eprintln!("regular_polygon f64: {report:?}");
}

#[test]
fn regular_polygon_replays_the_f32_fixtures() {
    let report = regular_polygon::<f32>();
    assert_eq!((report.rows, report.error_rows), (21, 10));
    eprintln!("regular_polygon f32: {report:?}");
}

/// Differences of area and second moments are at most 16 eps of `scale`.
fn within_16_eps<T: Float>(y: T, o: T, scale: T) -> bool {
    (y - o).abs() <= T::from_u32(16) * T::EPSILON * scale
}

fn triangle_matches_its_mirror<T: Float>(b: T, h: T, a: T) {
    let s = Triangle::new(b, h, a).unwrap().section().unwrap();
    let m = Triangle::new(b, h, b - a).unwrap().section().unwrap();
    assert!(within_16_eps(s.area, m.area, s.polar));
    assert!(within_16_eps(s.ixx, m.ixx, s.polar));
    assert!(within_16_eps(s.iyy, m.iyy, s.polar));
    assert!(within_16_eps(s.ixy, -m.ixy, s.polar));
}

#[test]
fn a_triangle_and_its_mirror_image_share_area_and_moments() {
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
        (3.0, 2.0, 0.0),
        (1.0, 4.0, -2.0),
        (1.0, 4.0, 5.0),
        (1e-3, 2e-3, 4e-3),
    ] {
        triangle_matches_its_mirror(b, h, a);
    }
}

fn equal_trapezoid_matches_rectangle<T: Float>(b: T, h: T) {
    let t = Trapezoid::new(b, b, h).unwrap().section().unwrap();
    let r = Rectangle::new(b, h).unwrap().section().unwrap();
    assert!(within_16_eps(t.area, r.area, r.area));
    assert!(within_16_eps(t.ixx, r.ixx, r.ixx));
    assert!(within_16_eps(t.iyy, r.iyy, r.iyy));
    assert!(within_16_eps(
        t.zpx.unwrap(),
        r.zpx.unwrap(),
        r.zpx.unwrap()
    ));
    assert!(within_16_eps(
        t.zpy.unwrap(),
        r.zpy.unwrap(),
        r.zpy.unwrap()
    ));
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
    let p = RegularPolygon::new(4, r).unwrap().section().unwrap();
    let s = r * T::TWO.sqrt();
    let q = Rectangle::new(s, s).unwrap().section().unwrap();
    assert!(within_16_eps(p.area, q.area, q.area));
    assert!(within_16_eps(p.ixx, q.ixx, q.ixx));
    assert!(within_16_eps(p.iyy, q.iyy, q.iyy));
}

fn polygon_moments_are_equal<T: Float>(sides: u32, r: T) {
    let s = RegularPolygon::new(sides, r).unwrap().section().unwrap();
    assert_eq!(s.ixx, s.iyy);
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
        polygon_moments_are_equal(n, 1.0_f64);
        polygon_moments_are_equal(n, 1.0_f32);
        polygon_moments_are_equal(n, 0.2_f64);
    }
}
