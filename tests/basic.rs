//! `Rectangle`, `Circle` and `HollowCircle` against every fixture row (routes O and P; see
//! `tests/common/mod.rs`), and the properties of their specs: a hollow shape is the outer shape
//! minus the inner shape, a shape cut into parts gives the sum of the parts, and a turn of the
//! axes keeps the principal moments.

#[expect(
    clippy::float_cmp,
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_sections::{
    Circle, Float, HollowCircle, Moments, Rectangle, Section, Shape, principal, rotate, shift,
};

fn rectangle<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("rectangle", |p| Rectangle::new(p[0], p[1])?.section())
}

fn circle<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("circle", |p| Circle::new(p[0])?.section())
}

fn hollow_circle<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("hollow_circle", |p| {
        HollowCircle::new(p[0], p[1])?.section()
    })
}

#[test]
fn rectangle_replays_the_f64_fixtures() {
    let report = rectangle::<f64>();
    assert_eq!((report.rows, report.error_rows), (22, 10));
    eprintln!("rectangle f64: {report:?}");
}

#[test]
fn rectangle_replays_the_f32_fixtures() {
    let report = rectangle::<f32>();
    assert_eq!((report.rows, report.error_rows), (22, 12));
    eprintln!("rectangle f32: {report:?}");
}

#[test]
fn circle_replays_the_f64_fixtures() {
    let report = circle::<f64>();
    assert_eq!((report.rows, report.error_rows), (18, 6));
    eprintln!("circle f64: {report:?}");
}

#[test]
fn circle_replays_the_f32_fixtures() {
    let report = circle::<f32>();
    assert_eq!((report.rows, report.error_rows), (18, 8));
    eprintln!("circle f32: {report:?}");
}

#[test]
fn hollow_circle_replays_the_f64_fixtures() {
    let report = hollow_circle::<f64>();
    assert_eq!((report.rows, report.error_rows), (25, 12));
    eprintln!("hollow_circle f64: {report:?}");
}

#[test]
fn hollow_circle_replays_the_f32_fixtures() {
    let report = hollow_circle::<f32>();
    assert_eq!((report.rows, report.error_rows), (25, 14));
    eprintln!("hollow_circle f32: {report:?}");
}

#[test]
fn hollow_circle_is_the_outer_circle_minus_the_inner_circle() {
    for (d, t) in [(1.0_f64, 0.1), (2.0, 0.75), (0.3, 0.01)] {
        let h = HollowCircle::new(d, t).unwrap().section().unwrap();
        let o = Circle::new(d).unwrap().section().unwrap();
        let i = Circle::new(d - 2.0 * t).unwrap().section().unwrap();
        let tol = 64.0 * f64::EPSILON;
        assert!((h.area - (o.area - i.area)).abs() <= tol * o.area);
        assert!((h.ixx - (o.ixx - i.ixx)).abs() <= tol * o.ixx);
        let (zh, zo, zi) = (h.zpx.unwrap(), o.zpx.unwrap(), i.zpx.unwrap());
        assert!((zh - (zo - zi)).abs() <= tol * zo);
        assert_eq!((h.cx, h.cy), (o.cx, o.cy));
    }
}

fn moments(s: &Section<f64>) -> Moments<f64> {
    Moments {
        ixx: s.ixx,
        iyy: s.iyy,
        ixy: s.ixy,
    }
}

#[test]
fn two_halves_of_a_rectangle_give_the_whole() {
    for (b, h) in [(3.0_f64, 1.0), (0.3, 7.0), (12.5, 0.75)] {
        let whole = Rectangle::new(b, h).unwrap().section().unwrap();
        let half = Rectangle::new(b, h / 2.0).unwrap().section().unwrap();
        // The centroids of the halves are h/4 below and above the centroid of the whole.
        let low = shift(moments(&half), half.area, 0.0, -h / 4.0);
        let high = shift(moments(&half), half.area, 0.0, h / 4.0);
        let tol = 8.0 * f64::EPSILON;
        assert!((2.0 * half.area - whole.area).abs() <= tol * whole.area);
        assert!((low.ixx + high.ixx - whole.ixx).abs() <= tol * whole.ixx);
        assert!((low.iyy + high.iyy - whole.iyy).abs() <= tol * whole.iyy);
        assert_eq!(low.ixy + high.ixy, 0.0);
    }
}

#[test]
fn a_turn_of_the_axes_keeps_the_principal_moments_of_a_rectangle() {
    let s = Rectangle::new(3.0_f64, 1.0).unwrap().section().unwrap();
    for k in 0..8 {
        let r = rotate(moments(&s), 0.4 * f64::from(k));
        let p = principal(r);
        assert!((p.i1 - s.i1).abs() <= 8.0 * f64::EPSILON * s.i1);
        assert!((p.i2 - s.i2).abs() <= 8.0 * f64::EPSILON * s.i1);
        assert!((r.ixx + r.iyy - s.polar).abs() <= 8.0 * f64::EPSILON * s.polar);
    }
}

#[test]
fn a_circle_has_equal_principal_moments() {
    for d in [1.0_f64, 0.37, 250.0] {
        let s = Circle::new(d).unwrap().section().unwrap();
        assert_eq!((s.ixx, s.i1, s.theta), (s.iyy, s.i2, 0.0));
    }
}
