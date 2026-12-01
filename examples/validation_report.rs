//! Replay every fixture item and write a deterministic JSON validation report.
//! Usage: cargo run --offline --locked --example validation_report -- <output-path>

#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::doc_markdown,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::std_instead_of_core,
    clippy::too_many_lines,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[path = "../tests/common/mod.rs"]
#[expect(
    clippy::float_cmp,
    clippy::needless_pass_by_value,
    clippy::panic,
    unreachable_pub,
    reason = "lint standard v1 baseline: refactory clears it"
)]
mod common;

use std::fmt::Write;

use ricemath_sections::{
    Angle, Channel, Circle, CircularSector, CircularSegment, Composite, Ellipse, Error, Float,
    HollowCircle, HollowEllipse, HollowRectangle, IShape, Rectangle, RegularPolygon, Section,
    Semicircle, Shape, Tee, Trapezoid, Triangle, ZShape, polygon, polygon_plastic, torsion_circle,
    torsion_ellipse, torsion_equilateral_triangle, torsion_hollow_circle, torsion_rectangle,
    torsion_thin_wall_closed, torsion_thin_wall_open_approx,
};

// Same rectangle accumulator and parameter order as tests/composite.rs.
fn composite_of<T: Float>(p: &[T]) -> Result<Section<T>, Error> {
    let mut c = Composite::new();
    for q in p.chunks(6) {
        c.add(
            &Rectangle::new(q[0], q[1])?.section()?,
            q[2],
            q[3],
            q[4],
            q[5],
        )?;
    }
    c.section()
}

// Order follows tests/fixtures.rs; closures follow the corresponding item tests.
fn reports<T: Float>() -> [(&'static str, common::Report); 29] {
    [
        (
            "rectangle",
            common::replay_sections::<T, _>("rectangle", |p| Rectangle::new(p[0], p[1])?.section()),
        ),
        (
            "circle",
            common::replay_sections::<T, _>("circle", |p| Circle::new(p[0])?.section()),
        ),
        (
            "hollow_circle",
            common::replay_sections::<T, _>("hollow_circle", |p| {
                HollowCircle::new(p[0], p[1])?.section()
            }),
        ),
        (
            "hollow_rectangle",
            common::replay_sections::<T, _>("hollow_rectangle", |p| {
                HollowRectangle::new(p[0], p[1], p[2])?.section()
            }),
        ),
        (
            "ellipse",
            common::replay_sections::<T, _>("ellipse", |p| Ellipse::new(p[0], p[1])?.section()),
        ),
        (
            "hollow_ellipse",
            common::replay_sections::<T, _>("hollow_ellipse", |p| {
                HollowEllipse::new(p[0], p[1], p[2], p[3])?.section()
            }),
        ),
        (
            "triangle",
            common::replay_sections::<T, _>("triangle", |p| {
                Triangle::new(p[0], p[1], p[2])?.section()
            }),
        ),
        (
            "trapezoid",
            common::replay_sections::<T, _>("trapezoid", |p| {
                Trapezoid::new(p[0], p[1], p[2])?.section()
            }),
        ),
        (
            "regular_polygon",
            common::replay_sections::<T, _>("regular_polygon", |p| {
                RegularPolygon::new(p[0].to_f64() as u32, p[1])?.section()
            }),
        ),
        (
            "circular_sector",
            common::replay_sections::<T, _>("circular_sector", |p| {
                CircularSector::new(p[0], p[1])?.section()
            }),
        ),
        (
            "circular_segment",
            common::replay_sections::<T, _>("circular_segment", |p| {
                CircularSegment::new(p[0], p[1])?.section()
            }),
        ),
        (
            "semicircle",
            common::replay_sections::<T, _>("semicircle", |p| Semicircle::new(p[0])?.section()),
        ),
        (
            "i_shape",
            common::replay_sections::<T, _>("i_shape", |p| {
                IShape::new(p[0], p[1], p[2], p[3], p[4], p[5])?.section()
            }),
        ),
        (
            "i_shape_symmetric",
            common::replay_sections::<T, _>("i_shape_symmetric", |p| {
                IShape::symmetric(p[0], p[1], p[2], p[3])?.section()
            }),
        ),
        (
            "channel",
            common::replay_sections::<T, _>("channel", |p| {
                Channel::new(p[0], p[1], p[2], p[3])?.section()
            }),
        ),
        (
            "tee",
            common::replay_sections::<T, _>("tee", |p| Tee::new(p[0], p[1], p[2], p[3])?.section()),
        ),
        (
            "angle",
            common::replay_sections::<T, _>("angle", |p| Angle::new(p[0], p[1], p[2])?.section()),
        ),
        (
            "angle_equal",
            common::replay_sections::<T, _>("angle_equal", |p| Angle::equal(p[0], p[1])?.section()),
        ),
        (
            "z_shape",
            common::replay_sections::<T, _>("z_shape", |p| {
                ZShape::new(p[0], p[1], p[2], p[3])?.section()
            }),
        ),
        (
            "polygon",
            common::replay_sections::<T, _>("polygon", |p| polygon(&common::pairs(p))),
        ),
        (
            "composite",
            common::replay_sections::<T, _>("composite", composite_of),
        ),
        (
            "torsion_circle",
            common::replay_torsion::<T, _>("torsion_circle", |p| torsion_circle(p[0])),
        ),
        (
            "torsion_hollow_circle",
            common::replay_torsion::<T, _>("torsion_hollow_circle", |p| {
                torsion_hollow_circle(p[0], p[1])
            }),
        ),
        (
            "torsion_ellipse",
            common::replay_torsion::<T, _>("torsion_ellipse", |p| torsion_ellipse(p[0], p[1])),
        ),
        (
            "torsion_equilateral_triangle",
            common::replay_torsion::<T, _>("torsion_equilateral_triangle", |p| {
                torsion_equilateral_triangle(p[0])
            }),
        ),
        (
            "torsion_rectangle",
            common::replay_torsion::<T, _>("torsion_rectangle", |p| torsion_rectangle(p[0], p[1])),
        ),
        (
            "torsion_thin_wall_closed",
            common::replay_torsion::<T, _>("torsion_thin_wall_closed", |p| {
                torsion_thin_wall_closed(p[0], &common::pairs(&p[1..]))
            }),
        ),
        (
            "torsion_thin_wall_open_approx",
            common::replay_torsion::<T, _>("torsion_thin_wall_open_approx", |p| {
                torsion_thin_wall_open_approx(&common::pairs(p))
            }),
        ),
        (
            "polygon_plastic",
            common::replay_plastic::<T, _>("polygon_plastic", |p| {
                polygon_plastic(&common::pairs(p)).map(|r| [r.zpx, r.zpy, r.x_pna, r.y_pna])
            }),
        ),
    ]
}

fn report_json() -> String {
    let mut json = String::from("[\n");
    let mut count = 0;
    for ((item64, r64), (item32, r32)) in reports::<f64>().into_iter().zip(reports::<f32>()) {
        assert_eq!(item64, item32);
        for (kind, report) in [("f64", r64), ("f32", r32)] {
            assert!(report.rows > 0);
            assert!(report.error_rows <= report.rows);
            assert!(report.max_ratio.is_finite() && (0.0..=1.0).contains(&report.max_ratio));
            if count > 0 {
                json.push_str(",\n");
            }
            write!(
                json,
                "  {{\"item\":\"{item64}\",\"type\":\"{kind}\",\"rows\":{},\"error_rows\":{},\"max_ratio\":{:.3e}}}",
                report.rows, report.error_rows, report.max_ratio
            )
            .expect("write to string");
            count += 1;
        }
    }
    assert_eq!(count, 58);
    json.push_str("\n]\n");
    json
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected output path")?;
    let json = report_json();
    std::fs::write(path, json)?;
    Ok(())
}
