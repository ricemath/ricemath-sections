//! Replay every fixture item and write a deterministic JSON validation report.
//! Usage: `cargo run --offline --locked --example validation_report -- <output-path>`

#[path = "../tests/common/mod.rs"]
pub mod common;

use core::fmt::Write;

use ricemath_sections::{
    Angle, Channel, Circle, CircularSector, CircularSegment, Composite, Ellipse, Error, Float,
    HollowCircle, HollowEllipse, HollowRectangle, IShape, Rectangle, RegularPolygon, Section,
    Semicircle, Shape, Tee, Trapezoid, Triangle, ZShape, polygon, polygon_plastic, torsion_circle,
    torsion_ellipse, torsion_equilateral_triangle, torsion_hollow_circle, torsion_rectangle,
    torsion_thin_wall_closed, torsion_thin_wall_open_approx,
};

fn parameters<T: Float, const N: usize>(p: &[T]) -> Result<[T; N], Error> {
    p.try_into().map_err(|_| Error::InvalidInput {
        name: "params",
        reason: "wrong fixture parameter count",
    })
}

fn regular_polygon<T: Float>(p: &[T]) -> Result<Section<T>, Error> {
    let [sides, radius] = parameters(p)?;
    let sides = sides
        .to_f64()
        .to_string()
        .parse::<u32>()
        .map_err(|_| Error::InvalidInput {
            name: "sides",
            reason: "must be an integer in the u32 range",
        })?;
    RegularPolygon::new(sides, radius)?.section()
}

// Same rectangle accumulator and parameter order as tests/composite.rs.
fn composite_of<T: Float>(p: &[T]) -> Result<Section<T>, Error> {
    let mut c = Composite::new();
    for q in p.chunks(6) {
        let [width, height, dx, dy, angle, weight] = parameters(q)?;
        c.add(
            &Rectangle::new(width, height)?.section()?,
            dx,
            dy,
            angle,
            weight,
        )?;
    }
    c.section()
}

// Order follows tests/fixtures.rs; closures follow the corresponding item tests.
fn first_reports<T: Float>() -> [(&'static str, common::Report); 9] {
    [
        (
            "rectangle",
            common::replay_sections::<T, _>("rectangle", |p| {
                let [p0, p1] = parameters(p)?;
                Rectangle::new(p0, p1)?.section()
            }),
        ),
        (
            "circle",
            common::replay_sections::<T, _>("circle", |p| {
                let [p0] = parameters(p)?;
                Circle::new(p0)?.section()
            }),
        ),
        (
            "hollow_circle",
            common::replay_sections::<T, _>("hollow_circle", |p| {
                let [p0, p1] = parameters(p)?;
                HollowCircle::new(p0, p1)?.section()
            }),
        ),
        (
            "hollow_rectangle",
            common::replay_sections::<T, _>("hollow_rectangle", |p| {
                let [p0, p1, p2] = parameters(p)?;
                HollowRectangle::new(p0, p1, p2)?.section()
            }),
        ),
        (
            "ellipse",
            common::replay_sections::<T, _>("ellipse", |p| {
                let [p0, p1] = parameters(p)?;
                Ellipse::new(p0, p1)?.section()
            }),
        ),
        (
            "hollow_ellipse",
            common::replay_sections::<T, _>("hollow_ellipse", |p| {
                let [p0, p1, p2, p3] = parameters(p)?;
                HollowEllipse::new(p0, p1, p2, p3)?.section()
            }),
        ),
        (
            "triangle",
            common::replay_sections::<T, _>("triangle", |p| {
                let [p0, p1, p2] = parameters(p)?;
                Triangle::new(p0, p1, p2)?.section()
            }),
        ),
        (
            "trapezoid",
            common::replay_sections::<T, _>("trapezoid", |p| {
                let [p0, p1, p2] = parameters(p)?;
                Trapezoid::new(p0, p1, p2)?.section()
            }),
        ),
        (
            "regular_polygon",
            common::replay_sections::<T, _>("regular_polygon", regular_polygon),
        ),
    ]
}

fn section_reports<T: Float>() -> [(&'static str, common::Report); 12] {
    [
        (
            "circular_sector",
            common::replay_sections::<T, _>("circular_sector", |p| {
                let [p0, p1] = parameters(p)?;
                CircularSector::new(p0, p1)?.section()
            }),
        ),
        (
            "circular_segment",
            common::replay_sections::<T, _>("circular_segment", |p| {
                let [p0, p1] = parameters(p)?;
                CircularSegment::new(p0, p1)?.section()
            }),
        ),
        (
            "semicircle",
            common::replay_sections::<T, _>("semicircle", |p| {
                let [p0] = parameters(p)?;
                Semicircle::new(p0)?.section()
            }),
        ),
        (
            "i_shape",
            common::replay_sections::<T, _>("i_shape", |p| {
                let [p0, p1, p2, p3, p4, p5] = parameters(p)?;
                IShape::new(p0, p1, p2, p3, p4, p5)?.section()
            }),
        ),
        (
            "i_shape_symmetric",
            common::replay_sections::<T, _>("i_shape_symmetric", |p| {
                let [p0, p1, p2, p3] = parameters(p)?;
                IShape::symmetric(p0, p1, p2, p3)?.section()
            }),
        ),
        (
            "channel",
            common::replay_sections::<T, _>("channel", |p| {
                let [p0, p1, p2, p3] = parameters(p)?;
                Channel::new(p0, p1, p2, p3)?.section()
            }),
        ),
        (
            "tee",
            common::replay_sections::<T, _>("tee", |p| {
                let [p0, p1, p2, p3] = parameters(p)?;
                Tee::new(p0, p1, p2, p3)?.section()
            }),
        ),
        (
            "angle",
            common::replay_sections::<T, _>("angle", |p| {
                let [p0, p1, p2] = parameters(p)?;
                Angle::new(p0, p1, p2)?.section()
            }),
        ),
        (
            "angle_equal",
            common::replay_sections::<T, _>("angle_equal", |p| {
                let [p0, p1] = parameters(p)?;
                Angle::equal(p0, p1)?.section()
            }),
        ),
        (
            "z_shape",
            common::replay_sections::<T, _>("z_shape", |p| {
                let [p0, p1, p2, p3] = parameters(p)?;
                ZShape::new(p0, p1, p2, p3)?.section()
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
    ]
}

fn torsion_reports<T: Float>() -> [(&'static str, common::Report); 7] {
    [
        (
            "torsion_circle",
            common::replay_torsion::<T, _>("torsion_circle", |p| {
                let [p0] = parameters(p)?;
                torsion_circle(p0)
            }),
        ),
        (
            "torsion_hollow_circle",
            common::replay_torsion::<T, _>("torsion_hollow_circle", |p| {
                let [p0, p1] = parameters(p)?;
                torsion_hollow_circle(p0, p1)
            }),
        ),
        (
            "torsion_ellipse",
            common::replay_torsion::<T, _>("torsion_ellipse", |p| {
                let [p0, p1] = parameters(p)?;
                torsion_ellipse(p0, p1)
            }),
        ),
        (
            "torsion_equilateral_triangle",
            common::replay_torsion::<T, _>("torsion_equilateral_triangle", |p| {
                let [p0] = parameters(p)?;
                torsion_equilateral_triangle(p0)
            }),
        ),
        (
            "torsion_rectangle",
            common::replay_torsion::<T, _>("torsion_rectangle", |p| {
                let [p0, p1] = parameters(p)?;
                torsion_rectangle(p0, p1)
            }),
        ),
        (
            "torsion_thin_wall_closed",
            common::replay_torsion::<T, _>("torsion_thin_wall_closed", |p| {
                let Some((&area, segments)) = p.split_first() else {
                    return Err(Error::InvalidInput {
                        name: "params",
                        reason: "missing area",
                    });
                };
                torsion_thin_wall_closed(area, &common::pairs(segments))
            }),
        ),
        (
            "torsion_thin_wall_open_approx",
            common::replay_torsion::<T, _>("torsion_thin_wall_open_approx", |p| {
                torsion_thin_wall_open_approx(&common::pairs(p))
            }),
        ),
    ]
}

fn plastic_reports<T: Float>() -> [(&'static str, common::Report); 1] {
    [(
        "polygon_plastic",
        common::replay_plastic::<T, _>("polygon_plastic", |p| {
            polygon_plastic(&common::pairs(p)).map(|r| [r.zpx, r.zpy, r.x_pna, r.y_pna])
        }),
    )]
}

fn reports<T: Float>() -> impl Iterator<Item = (&'static str, common::Report)> {
    first_reports::<T>()
        .into_iter()
        .chain(section_reports::<T>())
        .chain(torsion_reports::<T>())
        .chain(plastic_reports::<T>())
}

fn report_json() -> Result<String, core::fmt::Error> {
    let mut json = String::from("[\n");
    let mut count = 0;
    for ((item64, r64), (item32, r32)) in reports::<f64>().zip(reports::<f32>()) {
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
            )?;
            count += 1;
        }
    }
    assert_eq!(count, 58);
    json.push_str("\n]\n");
    Ok(json)
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected output path")?;
    let json = report_json()?;
    std::fs::write(path, json)?;
    Ok(())
}
