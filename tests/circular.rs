//! `CircularSector` and `Semicircle` against every fixture row (routes O and P; see
//! `tests/common/mod.rs`), and the properties of their specs: a sector of half angle
//! `pi/2` is a semicircle, and two semicircles make a circle.

#[expect(
    clippy::float_cmp,
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_sections::circular::{CircularSector, Semicircle};
use ricemath_sections::{Circle, Float, Shape};

fn circular_sector<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("circular_sector", |p| {
        CircularSector::new(p[0], p[1])?.section()
    })
}

fn semicircle<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("semicircle", |p| Semicircle::new(p[0])?.section())
}

#[test]
fn circular_sector_replays_the_f64_fixtures() {
    let report = circular_sector::<f64>();
    assert_eq!((report.rows, report.error_rows), (24, 10));
    eprintln!("circular_sector f64: {report:?}");
}

#[test]
fn circular_sector_replays_the_f32_fixtures() {
    let report = circular_sector::<f32>();
    assert_eq!((report.rows, report.error_rows), (24, 12));
    eprintln!("circular_sector f32: {report:?}");
}

#[test]
fn semicircle_replays_the_f64_fixtures() {
    let report = semicircle::<f64>();
    assert_eq!((report.rows, report.error_rows), (16, 6));
    eprintln!("semicircle f64: {report:?}");
}

#[test]
fn semicircle_replays_the_f32_fixtures() {
    let report = semicircle::<f32>();
    assert_eq!((report.rows, report.error_rows), (16, 8));
    eprintln!("semicircle f32: {report:?}");
}

#[test]
fn a_sector_of_half_angle_pi_over_2_is_a_semicircle() {
    let tol = 64.0 * f64::EPSILON;
    for r in [0.5_f64, 1.0, 2.0, 13.0] {
        let sector = CircularSector::new(r, core::f64::consts::FRAC_PI_2).unwrap();
        let semi = Semicircle::new(2.0 * r).unwrap();
        assert_eq!(sector.radius(), r);
        assert_eq!(sector.half_angle(), core::f64::consts::FRAC_PI_2);
        assert_eq!(semi.diameter(), 2.0 * r);
        let sector = sector.section().unwrap();
        let semi = semi.section().unwrap();
        assert!((sector.area - semi.area).abs() <= tol * semi.area);
        assert!((sector.ixx - semi.ixx).abs() <= tol * semi.ixx);
        assert!((sector.iyy - semi.iyy).abs() <= tol * semi.iyy);
        assert!((sector.cy - semi.cy).abs() <= tol * semi.cy);
        let (zs, zm) = (sector.zpy.unwrap(), semi.zpy.unwrap());
        assert!((zs - zm).abs() <= tol * zm);
        assert!(sector.zpx.is_none());
        assert!(semi.zpx.is_none());
    }
}

#[test]
fn two_semicircles_make_a_circle() {
    let tol = 16.0 * f64::EPSILON;
    for d in [0.5_f64, 1.0, 2.0, 13.0] {
        let semi = Semicircle::new(d).unwrap().section().unwrap();
        let circle = Circle::new(d).unwrap().section().unwrap();
        assert!((semi.area - circle.area * 0.5).abs() <= tol * circle.area);
        assert!((semi.iyy - circle.iyy * 0.5).abs() <= tol * circle.iyy);
        let about_diameter = semi.ixx + semi.area * semi.cy * semi.cy;
        assert!((2.0 * about_diameter - circle.ixx).abs() <= tol * circle.ixx);
    }
}
