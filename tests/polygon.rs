//! Polygon fixture replays and translation, orientation, rotation and rectangle properties.

#[expect(
    clippy::float_cmp,
    clippy::needless_pass_by_value,
    clippy::std_instead_of_core,
    dead_code,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use ricemath_sections::polygon::polygon;
use ricemath_sections::{Float, Rectangle, Shape};

fn replay_polygon<T: Float>() -> common::Report {
    common::replay_sections::<T, _>("polygon", |p| polygon(&common::pairs(p)))
}

#[test]
fn polygon_replays_the_f64_fixtures() {
    let report = replay_polygon::<f64>();
    assert_eq!((report.rows, report.error_rows), (27, 8));
}

#[test]
fn polygon_replays_the_f32_fixtures() {
    let report = replay_polygon::<f32>();
    assert_eq!((report.rows, report.error_rows), (27, 10));
}

fn l_vertices<T: Float>() -> [[T; 2]; 6] {
    [
        [0.0, 0.0],
        [3.0, 0.0],
        [3.0, 0.5],
        [0.5, 0.5],
        [0.5, 2.0],
        [0.0, 2.0],
    ]
    .map(|p| p.map(T::from_f64))
}

fn close<T: Float>(actual: f64, expected: f64, scale: f64, k: f64) {
    assert!(
        (actual - expected).abs() <= k * T::EPSILON.to_f64() * scale,
        "{actual} != {expected}, scale {scale}, k {k}"
    );
}

fn translation<T: Float>() {
    let vertices = l_vertices::<T>();
    let original = polygon(&vertices).unwrap();
    let moved = vertices.map(|[x, y]| [x + T::from_f64(16.0), y - T::from_f64(8.0)]);
    let mut translated = polygon(&moved).unwrap();
    let cx = (original.cx + T::from_f64(16.0)).to_f64();
    let cy = (original.cy - T::from_f64(8.0)).to_f64();
    close::<T>(translated.cx.to_f64(), cx, cx.abs(), 8.0);
    close::<T>(translated.cy.to_f64(), cy, cy.abs(), 8.0);
    translated.cx = original.cx;
    translated.cy = original.cy;
    assert_eq!(translated, original);
}

#[test]
fn translation_changes_only_the_centroid() {
    translation::<f64>();
    translation::<f32>();
}

fn reversal<T: Float>() {
    let mut vertices = l_vertices::<T>();
    let original = polygon(&vertices).unwrap();
    vertices.reverse();
    let reversed = polygon(&vertices).unwrap();
    for (i, (a, b)) in common::fields(&reversed)
        .into_iter()
        .zip(common::fields(&original))
        .enumerate()
    {
        match (a, b) {
            (Some(a), Some(b)) => {
                let scale = match common::FIELDS[i] {
                    "ixy" => original.polar.to_f64(),
                    "i2" => original.i1.to_f64(),
                    _ => b.abs(),
                };
                close::<T>(a, b, scale, 16.0);
            }
            _ => assert_eq!(a, b),
        }
    }
}

#[test]
fn either_vertex_order_gives_the_same_section() {
    reversal::<f64>();
    reversal::<f32>();
}

fn rotation<T: Float>() {
    let vertices = l_vertices::<T>();
    let original = polygon(&vertices).unwrap();
    for angle in [0.3, 1.1, 2.0] {
        let angle = T::from_f64(angle);
        let (c, s) = (angle.cos(), angle.sin());
        let turned = vertices.map(|[x, y]| [c * x - s * y, s * x + c * y]);
        let rotated = polygon(&turned).unwrap();
        for (a, b, scale) in [
            (rotated.area, original.area, original.area),
            (rotated.i1, original.i1, original.i1),
            (rotated.i2, original.i2, original.i1),
            (rotated.polar, original.polar, original.polar),
        ] {
            close::<T>(a.to_f64(), b.to_f64(), scale.to_f64(), 64.0);
        }
    }
}

#[test]
fn rotation_keeps_area_and_principal_moments() {
    rotation::<f64>();
    rotation::<f32>();
}

fn rectangle_outline<T: Float>() {
    let vertices = [[0.0, 0.0], [3.0, 0.0], [3.0, 1.5], [0.0, 1.5]].map(|p| p.map(T::from_f64));
    let outline = polygon(&vertices).unwrap();
    let mut rectangle = Rectangle::new(T::from_f64(3.0), T::from_f64(1.5))
        .unwrap()
        .section()
        .unwrap();
    assert_eq!((outline.zpx, outline.zpy), (None, None));
    rectangle.zpx = None;
    rectangle.zpy = None;
    for (a, b) in common::fields(&outline)
        .into_iter()
        .zip(common::fields(&rectangle))
    {
        match (a, b) {
            (Some(a), Some(b)) => close::<T>(a, b, b.abs(), 16.0),
            _ => assert_eq!(a, b),
        }
    }
}

#[test]
fn rectangle_outline_matches_the_rectangle() {
    rectangle_outline::<f64>();
    rectangle_outline::<f32>();
}
