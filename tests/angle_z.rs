//! Fixture replays and symmetry and rectangle-sum properties for angles and Z sections.

mod common;

use ricemath_sections::angle_z::{Angle, ZShape};
use ricemath_sections::{Float, Moments, Rectangle, Shape, shift};

fn angle<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("angle", |p| Angle::new(p[0], p[1], p[2])?.section())
}

fn angle_equal<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("angle_equal", |p| Angle::equal(p[0], p[1])?.section())
}

fn z_shape<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("z_shape", |p| {
        ZShape::new(p[0], p[1], p[2], p[3])?.section()
    })
}

#[test]
fn angle_replays_f64() {
    let report = angle::<f64>();
    assert_eq!((report.rows, report.error_rows), (27, 16));
}

#[test]
fn angle_replays_f32() {
    let report = angle::<f32>();
    assert_eq!((report.rows, report.error_rows), (27, 18));
}

#[test]
fn angle_equal_replays_f64() {
    let report = angle_equal::<f64>();
    assert_eq!((report.rows, report.error_rows), (21, 12));
}

#[test]
fn angle_equal_replays_f32() {
    let report = angle_equal::<f32>();
    assert_eq!((report.rows, report.error_rows), (21, 14));
}

#[test]
fn z_shape_replays_f64() {
    let report = z_shape::<f64>();
    assert_eq!((report.rows, report.error_rows), (30, 20));
}

#[test]
fn z_shape_replays_f32() {
    let report = z_shape::<f32>();
    assert_eq!((report.rows, report.error_rows), (30, 22));
}

fn close<T: Float>(a: T, b: T, scale: T, eps: f64) {
    assert!(
        (a - b).abs() <= T::from_f64(eps) * T::EPSILON * scale,
        "a={a:?}, b={b:?}, scale={scale:?}"
    );
}

fn angle_properties<T: Float>() {
    for (a, b, t) in [(3.0, 5.0, 0.4), (0.3, 0.7, 0.001), (8.0, 2.0, 1.9)] {
        let (a, b, t) = (T::from_f64(a), T::from_f64(b), T::from_f64(t));
        let equal = Angle::equal(b, t).unwrap();
        assert_eq!(equal, Angle::new(b, b, t).unwrap());
        assert_eq!((equal.leg_x(), equal.leg_y(), equal.thickness()), (b, b, t));
        // Use the first leg for the axis check: an almost solid square has
        // nearly equal principal moments and an ill-conditioned axis angle.
        let s = Angle::equal(a, t).unwrap().section().unwrap();
        close(s.ixx, s.iyy, s.ixx, 16.0);
        assert!(s.ixy < T::ZERO);
        close(s.theta, T::PI / T::from_f64(4.0), T::ONE, 16.0);
        let xy = Angle::new(a, b, t).unwrap().section().unwrap();
        let yx = Angle::new(b, a, t).unwrap().section().unwrap();
        close(xy.ixx, yx.iyy, xy.polar, 16.0);
        close(xy.iyy, yx.ixx, xy.polar, 16.0);
    }
}

fn z_properties<T: Float>() {
    for (d, bf, tf, tw) in [
        (8.0, 3.0, 0.5, 0.25),
        (0.7, 0.2, 0.001, 0.002),
        (2.0, 4.0, 0.99, 3.9),
    ] {
        let (d, bf, tf, tw) = (
            T::from_f64(d),
            T::from_f64(bf),
            T::from_f64(tf),
            T::from_f64(tw),
        );
        let z = ZShape::new(d, bf, tf, tw).unwrap();
        assert_eq!(
            (
                z.depth(),
                z.flange_width(),
                z.flange_thickness(),
                z.web_thickness()
            ),
            (d, bf, tf, tw)
        );
        let s = z.section().unwrap();
        close(s.cy, d * T::HALF, d, 8.0);
        close(s.cx, bf - tw * T::HALF, bf, 8.0);
        assert!(s.ixy > T::ZERO);
        let mut sum = Moments {
            ixx: T::ZERO,
            iyy: T::ZERO,
            ixy: T::ZERO,
        };
        for (x, y, w, h) in [
            (T::ZERO, T::ZERO, bf, tf),
            (bf - tw, tf, tw, d - T::TWO * tf),
            (bf - tw, d - tf, bf, tf),
        ] {
            let r = Rectangle::new(w, h).unwrap().section().unwrap();
            let m = shift(
                Moments {
                    ixx: r.ixx,
                    iyy: r.iyy,
                    ixy: r.ixy,
                },
                r.area,
                x + r.cx - s.cx,
                y + r.cy - s.cy,
            );
            sum.ixx += m.ixx;
            sum.iyy += m.iyy;
            sum.ixy += m.ixy;
        }
        close(s.ixx, sum.ixx, s.polar, 16.0);
        close(s.iyy, sum.iyy, s.polar, 16.0);
        close(s.ixy, sum.ixy, s.polar, 16.0);
    }
}

#[test]
fn angle_symmetry_f64() {
    angle_properties::<f64>();
}
#[test]
fn angle_symmetry_f32() {
    angle_properties::<f32>();
}
#[test]
fn z_symmetry_and_rectangle_sum_f64() {
    z_properties::<f64>();
}
#[test]
fn z_symmetry_and_rectangle_sum_f32() {
    z_properties::<f32>();
}
