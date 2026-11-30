//! `HollowRectangle`, `Ellipse` and `HollowEllipse` against every fixture row (routes O and P;
//! see `tests/common/mod.rs`), and the properties of their specs: a hollow rectangle is the
//! outer rectangle minus the inner rectangle, a round ellipse is a circle, and a round hollow
//! ellipse is a hollow circle.

mod common;

use ricemath_sections::hollow_box_ellipse::{Ellipse, HollowEllipse, HollowRectangle};
use ricemath_sections::{Circle, Float, HollowCircle, Rectangle, Shape};

fn hollow_rectangle<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("hollow_rectangle", |p| {
        HollowRectangle::new(p[0], p[1], p[2])?.section()
    })
}

fn ellipse<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("ellipse", |p| Ellipse::new(p[0], p[1])?.section())
}

fn hollow_ellipse<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("hollow_ellipse", |p| {
        HollowEllipse::new(p[0], p[1], p[2], p[3])?.section()
    })
}

#[test]
fn hollow_rectangle_replays_the_f64_fixtures() {
    let report = hollow_rectangle::<f64>();
    assert_eq!((report.rows, report.error_rows), (29, 17));
    eprintln!("hollow_rectangle f64: {report:?}");
}

#[test]
fn hollow_rectangle_replays_the_f32_fixtures() {
    let report = hollow_rectangle::<f32>();
    assert_eq!((report.rows, report.error_rows), (29, 19));
    eprintln!("hollow_rectangle f32: {report:?}");
}

#[test]
fn ellipse_replays_the_f64_fixtures() {
    let report = ellipse::<f64>();
    assert_eq!((report.rows, report.error_rows), (21, 10));
    eprintln!("ellipse f64: {report:?}");
}

#[test]
fn ellipse_replays_the_f32_fixtures() {
    let report = ellipse::<f32>();
    assert_eq!((report.rows, report.error_rows), (21, 12));
    eprintln!("ellipse f32: {report:?}");
}

#[test]
fn hollow_ellipse_replays_the_f64_fixtures() {
    let report = hollow_ellipse::<f64>();
    assert_eq!((report.rows, report.error_rows), (32, 21));
    eprintln!("hollow_ellipse f64: {report:?}");
}

#[test]
fn hollow_ellipse_replays_the_f32_fixtures() {
    let report = hollow_ellipse::<f32>();
    assert_eq!((report.rows, report.error_rows), (32, 23));
    eprintln!("hollow_ellipse f32: {report:?}");
}

/// `|got - want| <= k * eps * |scale|`. A zero scale requires the two values to be equal.
fn within(got: f64, want: f64, scale: f64, k: f64) {
    let tol = k * f64::EPSILON * scale.abs();
    assert!(
        (got - want).abs() <= tol,
        "got {got}, want {want}, scale {scale}, tol {tol}"
    );
}

#[test]
fn hollow_rectangle_is_the_outer_rectangle_minus_the_inner_rectangle() {
    // Thick wall, thin wall, square tube, and a wide shallow box.
    for (b, h, t) in [
        (4.0_f64, 6.0, 1.0),
        (20.0, 10.0, 0.01),
        (5.0, 5.0, 0.4),
        (8.0, 3.0, 1.4),
    ] {
        let hollow = HollowRectangle::new(b, h, t).unwrap().section().unwrap();
        let outer = Rectangle::new(b, h).unwrap().section().unwrap();
        let inner = Rectangle::new(b - 2.0 * t, h - 2.0 * t)
            .unwrap()
            .section()
            .unwrap();
        within(hollow.area, outer.area - inner.area, outer.area, 64.0);
        within(hollow.ixx, outer.ixx - inner.ixx, outer.ixx, 64.0);
        within(hollow.iyy, outer.iyy - inner.iyy, outer.iyy, 64.0);
        within(
            hollow.zpx.unwrap(),
            outer.zpx.unwrap() - inner.zpx.unwrap(),
            outer.zpx.unwrap(),
            64.0,
        );
        within(
            hollow.zpy.unwrap(),
            outer.zpy.unwrap() - inner.zpy.unwrap(),
            outer.zpy.unwrap(),
            64.0,
        );
    }
}

#[test]
fn an_ellipse_of_equal_axes_matches_the_circle() {
    for d in [1.0_f64, 0.37, 2.5, 1.0e-3, 1.0e3] {
        let e = Ellipse::new(d, d).unwrap().section().unwrap();
        let c = Circle::new(d).unwrap().section().unwrap();
        let k = 8.0;
        within(e.area, c.area, c.area, k);
        within(e.cx, c.cx, c.cx, k);
        within(e.cy, c.cy, c.cy, k);
        within(e.ixx, c.ixx, c.ixx, k);
        within(e.iyy, c.iyy, c.iyy, k);
        within(e.ixy, c.ixy, c.ixy, k);
        within(e.polar, c.polar, c.polar, k);
        within(e.i1, c.i1, c.i1, k);
        within(e.i2, c.i2, c.i2, k);
        within(e.theta, c.theta, c.theta, k);
        within(e.rx, c.rx, c.rx, k);
        within(e.ry, c.ry, c.ry, k);
        within(e.r1, c.r1, c.r1, k);
        within(e.r2, c.r2, c.r2, k);
        within(e.c_left, c.c_left, c.c_left, k);
        within(e.c_right, c.c_right, c.c_right, k);
        within(e.c_bottom, c.c_bottom, c.c_bottom, k);
        within(e.c_top, c.c_top, c.c_top, k);
        within(e.zx_bottom, c.zx_bottom, c.zx_bottom, k);
        within(e.zx_top, c.zx_top, c.zx_top, k);
        within(e.zy_left, c.zy_left, c.zy_left, k);
        within(e.zy_right, c.zy_right, c.zy_right, k);
        within(e.zpx.unwrap(), c.zpx.unwrap(), c.zpx.unwrap(), k);
        within(e.zpy.unwrap(), c.zpy.unwrap(), c.zpy.unwrap(), k);
    }
}

#[test]
fn a_round_hollow_ellipse_matches_the_hollow_circle() {
    for (d, t) in [
        (1.0_f64, 0.1),
        (2.0, 0.75),
        (0.3, 0.01),
        (10.0, 1.0e-4),
        (4.0, 1.5),
    ] {
        let e = HollowEllipse::new(d, d, d - 2.0 * t, d - 2.0 * t)
            .unwrap()
            .section()
            .unwrap();
        let c = HollowCircle::new(d, t).unwrap().section().unwrap();
        let k = 64.0;
        within(e.area, c.area, c.area, k);
        within(e.ixx, c.ixx, c.ixx, k);
        within(e.iyy, c.iyy, c.iyy, k);
        within(e.zpx.unwrap(), c.zpx.unwrap(), c.zpx.unwrap(), k);
        within(e.zpy.unwrap(), c.zpy.unwrap(), c.zpy.unwrap(), k);
    }
}
