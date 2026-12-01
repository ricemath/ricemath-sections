//! `HollowRectangle`, `Ellipse` and `HollowEllipse` against every fixture row (routes O and P)
//! and the properties of their specs.

#[expect(
    clippy::float_cmp,
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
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
        let (hzx, ozx, izx) = (hollow.zpx.unwrap(), outer.zpx.unwrap(), inner.zpx.unwrap());
        let (hzy, ozy, izy) = (hollow.zpy.unwrap(), outer.zpy.unwrap(), inner.zpy.unwrap());
        within(hzx, ozx - izx, ozx, 64.0);
        within(hzy, ozy - izy, ozy, 64.0);
    }
}

#[test]
fn an_ellipse_of_equal_axes_matches_the_circle() {
    for d in [1.0_f64, 0.37, 2.5, 1.0e-3, 1.0e3] {
        let e = Ellipse::new(d, d).unwrap().section().unwrap();
        let c = Circle::new(d).unwrap().section().unwrap();
        let pairs = [
            (e.area, c.area),
            (e.cx, c.cx),
            (e.cy, c.cy),
            (e.ixx, c.ixx),
            (e.iyy, c.iyy),
            (e.ixy, c.ixy),
            (e.polar, c.polar),
            (e.i1, c.i1),
            (e.i2, c.i2),
            (e.theta, c.theta),
            (e.rx, c.rx),
            (e.ry, c.ry),
            (e.r1, c.r1),
            (e.r2, c.r2),
            (e.c_left, c.c_left),
            (e.c_right, c.c_right),
            (e.c_bottom, c.c_bottom),
            (e.c_top, c.c_top),
            (e.zx_bottom, c.zx_bottom),
            (e.zx_top, c.zx_top),
            (e.zy_left, c.zy_left),
            (e.zy_right, c.zy_right),
            (e.zpx.unwrap(), c.zpx.unwrap()),
            (e.zpy.unwrap(), c.zpy.unwrap()),
        ];
        for (got, want) in pairs {
            within(got, want, want, 8.0);
        }
    }
}

#[test]
fn a_round_hollow_ellipse_matches_the_hollow_circle() {
    // Keep `t` large enough that `d - 2 t` still carries the bits of `t`.
    for (d, t) in [
        (1.0_f64, 0.1),
        (2.0, 0.75),
        (0.3, 0.01),
        (10.0, 0.5),
        (4.0, 1.5),
        (100.0, 1.0),
    ] {
        let e = HollowEllipse::new(d, d, d - 2.0 * t, d - 2.0 * t)
            .unwrap()
            .section()
            .unwrap();
        let c = HollowCircle::new(d, t).unwrap().section().unwrap();
        within(e.area, c.area, c.area, 64.0);
        within(e.ixx, c.ixx, c.ixx, 64.0);
        within(e.iyy, c.iyy, c.iyy, 64.0);
        within(e.zpx.unwrap(), c.zpx.unwrap(), c.zpx.unwrap(), 64.0);
        within(e.zpy.unwrap(), c.zpy.unwrap(), c.zpy.unwrap(), 64.0);
    }
}
