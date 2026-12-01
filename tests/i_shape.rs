//! Fixture replay and independent rectangle subtraction properties for I shapes.

#[expect(
    clippy::float_cmp,
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_sections::i_shape::IShape;
use ricemath_sections::{Float, Rectangle, Shape};

fn i_shape<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("i_shape", |p| {
        IShape::new(p[0], p[1], p[2], p[3], p[4], p[5])?.section()
    })
}

fn i_shape_symmetric<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("i_shape_symmetric", |p| {
        IShape::symmetric(p[0], p[1], p[2], p[3])?.section()
    })
}

#[test]
fn i_shape_replays_the_f64_fixtures() {
    let report = i_shape::<f64>();
    assert_eq!((report.rows, report.error_rows), (41, 29));
}

#[test]
fn i_shape_replays_the_f32_fixtures() {
    let report = i_shape::<f32>();
    assert_eq!((report.rows, report.error_rows), (41, 31));
}

#[test]
fn i_shape_symmetric_replays_the_f64_fixtures() {
    let report = i_shape_symmetric::<f64>();
    assert_eq!((report.rows, report.error_rows), (29, 20));
}

#[test]
fn i_shape_symmetric_replays_the_f32_fixtures() {
    let report = i_shape_symmetric::<f32>();
    assert_eq!((report.rows, report.error_rows), (29, 22));
}

fn symmetric_properties<T: Float>() {
    for (d, bf, tf, tw) in [
        (10.0, 6.0, 1.0, 0.5),
        (0.3, 0.2, 0.01, 0.005),
        (8.0, 4.0, 3.5, 3.0),
    ] {
        let (d, bf, tf, tw) = (
            T::from_f64(d),
            T::from_f64(bf),
            T::from_f64(tf),
            T::from_f64(tw),
        );
        let symmetric = IShape::symmetric(d, bf, tf, tw).unwrap();
        let general = IShape::new(d, bf, tf, bf, tf, tw).unwrap();
        assert_eq!(symmetric, general);
        let section = symmetric.section().unwrap();
        assert_eq!(section, general.section().unwrap());
        let outer = Rectangle::new(bf, d).unwrap().section().unwrap();
        let cutout = Rectangle::new((bf - tw) / T::TWO, d - T::TWO * tf)
            .unwrap()
            .section()
            .unwrap();
        let tolerance = T::from_f64(64.0) * T::EPSILON;
        assert!(
            (section.area - (outer.area - T::TWO * cutout.area)).abs() <= tolerance * outer.area
        );
        assert!((section.ixx - (outer.ixx - T::TWO * cutout.ixx)).abs() <= tolerance * outer.ixx);
    }
}

#[test]
fn symmetric_matches_general_and_rectangle_subtraction() {
    symmetric_properties::<f64>();
    symmetric_properties::<f32>();
}

fn unequal_properties<T: Float>() {
    for (bt, tt, bb, tb) in [(6.0, 1.0, 4.0, 0.5), (4.0, 0.5, 6.0, 1.0)] {
        let shape = IShape::new(
            T::from_f64(10.0),
            T::from_f64(bt),
            T::from_f64(tt),
            T::from_f64(bb),
            T::from_f64(tb),
            T::from_f64(0.5),
        )
        .unwrap();
        let section = shape.section().unwrap();
        assert_ne!(section.cy, shape.depth() / T::TWO);
        assert_ne!(section.zx_top, section.zx_bottom);
        assert_eq!(shape.top_width(), T::from_f64(bt));
        assert_eq!(shape.top_thickness(), T::from_f64(tt));
        assert_eq!(shape.bottom_width(), T::from_f64(bb));
        assert_eq!(shape.bottom_thickness(), T::from_f64(tb));
        assert_eq!(shape.web_thickness(), T::from_f64(0.5));
        assert!(
            (section.cx - T::from_f64(3.0)).abs()
                <= T::from_f64(64.0) * T::EPSILON * T::from_f64(3.0)
        );
    }
}

#[test]
fn unequal_flanges_shift_the_centroid_and_elastic_moduli() {
    unequal_properties::<f64>();
    unequal_properties::<f32>();
}
