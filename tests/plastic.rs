//! `polygon_plastic` against every fixture row (routes O and P; see `tests/common/mod.rs`),
//! and the properties of its spec: a rectangle outline, the reverse vertex order, and half of
//! the area on one side of each equal-area line.

#[expect(
    clippy::float_cmp,
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_sections::plastic::polygon_plastic;
use ricemath_sections::polygon::polygon;
use ricemath_sections::{Float, Rectangle, Shape};

const TOL: f64 = 64.0 * f64::EPSILON;

/// The L polygon of fixture case 03.
const ELL: [[f64; 2]; 6] = [
    [0.0, 0.0],
    [3.0, 0.0],
    [3.0, 0.5],
    [0.5, 0.5],
    [0.5, 2.0],
    [0.0, 2.0],
];

fn plastic<T: Float>() -> common::Report {
    common::replay_plastic::<T, _>("polygon_plastic", |p| {
        polygon_plastic(&common::pairs(p)).map(|r| [r.zpx, r.zpy, r.x_pna, r.y_pna])
    })
}

#[test]
fn polygon_plastic_replays_the_f64_fixtures() {
    let report = plastic::<f64>();
    assert_eq!((report.rows, report.error_rows), (15, 4));
    eprintln!("polygon_plastic f64: {report:?}");
}

#[test]
fn polygon_plastic_replays_the_f32_fixtures() {
    let report = plastic::<f32>();
    assert_eq!((report.rows, report.error_rows), (15, 4));
    eprintln!("polygon_plastic f32: {report:?}");
}

fn close(got: f64, want: f64, size: f64) {
    assert!((got - want).abs() <= TOL * size, "{got} is not {want}");
}

#[test]
fn a_rectangle_outline_gives_the_values_of_the_rectangle() {
    let s = Rectangle::new(3.0_f64, 1.5).unwrap().section().unwrap();
    let p = polygon_plastic(&[[0.0, 0.0], [3.0, 0.0], [3.0, 1.5], [0.0, 1.5]]).unwrap();
    let (zpx, zpy) = (s.zpx.unwrap(), s.zpy.unwrap());
    close(p.zpx, zpx, zpx);
    close(p.zpy, zpy, zpy);
    close(p.x_pna, 1.5, 3.0);
    close(p.y_pna, 0.75, 1.5);
}

#[test]
fn the_reverse_vertex_order_gives_the_same_result() {
    let mut reversed = ELL;
    reversed.reverse();
    let a = polygon_plastic(&ELL).unwrap();
    let b = polygon_plastic(&reversed).unwrap();
    close(b.zpx, a.zpx, a.zpx);
    close(b.zpy, a.zpy, a.zpy);
    close(b.x_pna, a.x_pna, 3.0);
    close(b.y_pna, a.y_pna, 2.0);
}

#[test]
fn each_equal_area_line_of_an_ell_has_half_of_the_area_on_one_side() {
    let half = polygon(&ELL).unwrap().area / 2.0;
    let p = polygon_plastic(&ELL).unwrap();
    close(3.0 * p.y_pna, half, half);
    close(1.0 + 0.5 * (p.x_pna - 0.5), half, half);
}
