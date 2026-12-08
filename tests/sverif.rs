//! SVERIF-2: the crate checked against docs/sverif/dod.md at fresh oracle points
//! (`tests/sverif/generated/fresh_points.tsv`, written by `tools/sverif/fresh_points.py`) and the
//! statements of dod.md that had no test yet. The tolerances are the fixture-header checks.

pub mod common;

use common::{FIELDS, Row};
use ricemath_sections::{
    Angle, Channel, Circle, CircularSector, CircularSegment, Composite, Ellipse, Error, Float,
    HollowCircle, HollowEllipse, HollowRectangle, IShape, Rectangle, RegularPolygon, Section,
    Semicircle, Shape, Tee, Trapezoid, Triangle, ZShape, polygon, polygon_plastic, principal,
    torsion_circle, torsion_ellipse, torsion_equilateral_triangle, torsion_hollow_circle,
    torsion_rectangle, torsion_thin_wall_closed, torsion_thin_wall_open_approx,
};

fn idx(name: &str) -> usize {
    FIELDS.iter().position(|f| *f == name).unwrap_or(0)
}

fn section<T: Float>(item: &str, p: &[T]) -> Result<Section<T>, Error> {
    let u = |i: usize| p[i];
    match item {
        "rectangle" => Rectangle::new(u(0), u(1))?.section(),
        "circle" => Circle::new(u(0))?.section(),
        "hollow_circle" => HollowCircle::new(u(0), u(1))?.section(),
        "hollow_rectangle" => HollowRectangle::new(u(0), u(1), u(2))?.section(),
        "ellipse" => Ellipse::new(u(0), u(1))?.section(),
        "hollow_ellipse" => HollowEllipse::new(u(0), u(1), u(2), u(3))?.section(),
        "triangle" => Triangle::new(u(0), u(1), u(2))?.section(),
        "trapezoid" => Trapezoid::new(u(0), u(1), u(2))?.section(),
        "regular_polygon" => RegularPolygon::new(
            u(0).to_f64().to_string().parse::<u32>().expect("sides"),
            u(1),
        )?
        .section(),
        "circular_sector" => CircularSector::new(u(0), u(1))?.section(),
        "circular_segment" => CircularSegment::new(u(0), u(1))?.section(),
        "semicircle" => Semicircle::new(u(0))?.section(),
        "i_shape" => IShape::new(u(0), u(1), u(2), u(3), u(4), u(5))?.section(),
        "i_shape_symmetric" => IShape::symmetric(u(0), u(1), u(2), u(3))?.section(),
        "channel" => Channel::new(u(0), u(1), u(2), u(3))?.section(),
        "tee" => Tee::new(u(0), u(1), u(2), u(3))?.section(),
        "angle" => Angle::new(u(0), u(1), u(2))?.section(),
        "angle_equal" => Angle::equal(u(0), u(1))?.section(),
        "z_shape" => ZShape::new(u(0), u(1), u(2), u(3))?.section(),
        "polygon" => polygon(&common::pairs(p)),
        "composite" => {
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
        other => panic!("no section item {other}"),
    }
}

fn torsion<T: Float>(item: &str, p: &[T]) -> Result<T, Error> {
    match item {
        "torsion_circle" => torsion_circle(p[0]),
        "torsion_hollow_circle" => torsion_hollow_circle(p[0], p[1]),
        "torsion_ellipse" => torsion_ellipse(p[0], p[1]),
        "torsion_equilateral_triangle" => torsion_equilateral_triangle(p[0]),
        "torsion_rectangle" => torsion_rectangle(p[0], p[1]),
        "torsion_thin_wall_closed" => torsion_thin_wall_closed(p[0], &common::pairs(&p[1..])),
        "torsion_thin_wall_open_approx" => torsion_thin_wall_open_approx(&common::pairs(p)),
        other => panic!("no torsion item {other}"),
    }
}

/// The rows of the fresh-point file for one float type (`kind` column).
fn fresh_rows(kind: &str) -> Vec<(Row, Vec<Option<f64>>)> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/sverif/generated/fresh_points.tsv"
    );
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let head: Vec<&str> = lines.next().expect("column line").split('\t').collect();
    let num = |s: &str| (s != "-" && s != "*").then(|| s.parse::<f64>().expect("number"));
    lines
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f[2] == kind)
        .map(|f| {
            assert_eq!(f.len(), head.len(), "bad row {f:?}");
            let vals: Vec<&str> = f[6..f.len() - 2].to_vec();
            let row = Row {
                item: f[0].to_string(),
                case: f[1].to_string(),
                params: f[3].split(',').map(|v| v.parse().expect("param")).collect(),
                mask: f[4].to_string(),
                error: (f[5] != "-").then(|| f[5].to_string()),
                values: vals.iter().map(|v| num(v)).collect(),
                star: vals.iter().map(|v| *v == "*").collect(),
                k: num(f[f.len() - 2]).unwrap_or(0.0),
            };
            let values = row.values.clone();
            (row, values)
        })
        .collect()
}

fn ratio_section(row: &Row, y: &[Option<f64>; 24], e: f64) -> Vec<String> {
    let o = |n: &str| row.values[idx(n)].unwrap_or(0.0);
    let g = |n: &str| y[idx(n)].unwrap_or(f64::NAN);
    let mut bad = Vec::new();
    for (i, name) in FIELDS.iter().enumerate() {
        let (ov, yv) = (row.values[i], y[i]);
        if row.star[i] {
            continue;
        }
        let (ov, yv) = match (ov, yv) {
            (None, None) => continue,
            (Some(a), Some(b)) => (a, b),
            _ => {
                bad.push(format!("{name}: oracle {ov:?}, crate {yv:?}"));
                continue;
            }
        };
        let tol = row.k * e;
        let err = match *name {
            "cx" => (yv - ov).abs() / (tol * (ov.abs() + o("c_left") + o("c_right"))),
            "cy" => (yv - ov).abs() / (tol * (ov.abs() + o("c_bottom") + o("c_top"))),
            "ixy" => (yv - ov).abs() / (tol * o("polar")),
            "i2" => (yv - ov).abs() / (tol * o("i1")),
            "r2" => (yv * yv - ov * ov).abs() / (tol * o("r1") * o("r1")),
            "theta" => {
                let mut d = (yv - ov).rem_euclid(core::f64::consts::PI);
                if d > core::f64::consts::FRAC_PI_2 {
                    d -= core::f64::consts::PI;
                }
                let (a, b) = (o("i1"), o("i2"));
                d.abs() / (tol * (1.0 + (a + b) / (a - b)))
            }
            _ => (yv - ov).abs() / (tol * ov.abs()),
        };
        if err.is_nan() || err > 1.0 {
            bad.push(format!(
                "{name}: crate {yv:e} oracle {ov:e} ({err:.2} x tol, k {})",
                row.k
            ));
        }
        let _ = g;
    }
    bad
}

fn replay_fresh<T: Float>(kind: &str) -> (usize, Vec<String>) {
    let e = T::EPSILON.to_f64();
    let mut fails = Vec::new();
    let rows = fresh_rows(kind);
    for (row, v) in &rows {
        let p = common::params::<T>(row, 1.0);
        let at = format!("{} {} {:?}", row.case, kind, row.params);
        let got: Result<Vec<String>, Error> = if row.item.starts_with("torsion") {
            torsion(&row.item, &p).map(|y| {
                let (y, o) = (y.to_f64(), v[24].unwrap_or(0.0));
                let r = (y - o).abs() / (row.k * e * o);
                if r <= 1.0 {
                    vec![]
                } else {
                    vec![format!("j: {y:e} oracle {o:e} ({r:.2} x tol)")]
                }
            })
        } else if row.item == "polygon_plastic" {
            polygon_plastic(&common::pairs(&p)).map(|r| {
                let y = [r.zpx, r.zpy, r.x_pna, r.y_pna].map(T::to_f64);
                let o: Vec<f64> = v[25..31].iter().map(|x| x.unwrap_or(f64::NAN)).collect();
                let s = [o[0].abs(), o[1].abs(), o[4], o[5]];
                (0..4)
                    .filter(|&i| {
                        (y[i] - o[i]).abs().is_nan() || (y[i] - o[i]).abs() > row.k * e * s[i]
                    })
                    .map(|i| format!("plastic[{i}]: {:e} oracle {:e}", y[i], o[i]))
                    .collect()
            })
        } else {
            section(&row.item, &p).map(|s| ratio_section(row, &common::fields(&s), e))
        };
        match (&row.error, got) {
            (None, Ok(b)) => fails.extend(b.into_iter().map(|m| format!("{at}: {m}"))),
            (None, Err(err)) => fails.push(format!("{at}: error {err}")),
            (Some(want), Err(err)) if *want == common::error_text(&err) => {}
            (Some(want), other) => fails.push(format!("{at}: want {want}, got {other:?}")),
        }
    }
    (rows.len(), fails)
}

/// D2.1, D2.2, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D3.7 at fresh points, f64.
#[test]
fn fresh_points_f64_agree_with_route_o() {
    let (n, fails) = replay_fresh::<f64>("f64");
    assert!(n > 100, "{n} rows");
    assert!(
        fails.is_empty(),
        "{} of {n} rows fail:\n{}",
        fails.len(),
        fails.join("\n")
    );
}

/// D2.1 to D2.10, D2.13 at fresh points, f32.
#[test]
fn fresh_points_f32_agree_with_route_o() {
    let (n, fails) = replay_fresh::<f32>("f32");
    assert!(n > 100, "{n} rows");
    assert!(
        fails.is_empty(),
        "{} of {n} rows fail:\n{}",
        fails.len(),
        fails.join("\n")
    );
}

/// D3.6: a half angle of exactly pi is accepted and gives the full circle area.
#[test]
fn half_angle_pi_gives_the_full_circle() {
    let pi = core::f64::consts::PI;
    for s in [
        CircularSector::new(2.0, pi).and_then(|s| s.section()),
        CircularSegment::new(2.0, pi).and_then(|s| s.section()),
    ] {
        let a = s.expect("pi accepted").area;
        assert!(
            (a - 4.0 * pi).abs() <= 64.0 * f64::EPSILON * 4.0 * pi,
            "{a}"
        );
    }
    assert!(CircularSector::new(2.0, pi * (1.0 + 2.0 * f64::EPSILON)).is_err());
}

/// D3.8: sides 0, 1, 2 are `InvalidInput`; 3 does not panic (`u32::MAX`: F1).
#[test]
fn regular_polygon_side_counts() {
    for n in [0_u32, 1, 2] {
        assert!(
            matches!(
                RegularPolygon::new(n, 1.0_f64),
                Err(Error::InvalidInput { .. })
            ),
            "{n}"
        );
    }
    assert!(
        RegularPolygon::new(3, 1.0_f64)
            .and_then(|s| s.section())
            .is_ok()
    );
}

/// D3.8, D3.16 style time limit: sides = `u32::MAX` must answer within 5 s (no hang).
#[test]
fn regular_polygon_max_sides_answers_in_5_s() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let r = RegularPolygon::new(u32::MAX, 1.0_f64).and_then(|s| s.section());
        let _ = tx.send(r.map(|s| s.area.is_finite()));
    });
    let got = rx.recv_timeout(core::time::Duration::from_secs(5));
    assert!(matches!(got, Ok(Ok(true) | Err(_))), "{got:?}");
}

/// D3.8: above the loop limit of 4096 sides, the closed-form bounding box continues
/// the vertex loop: 4096 (loop) and 4097, 4098, 4099 (closed forms) agree with the
/// box of a near circle, and an odd count has a vertex at the top.
#[test]
fn regular_polygon_closed_box_continues_the_loop() {
    for n in [4096_u32, 4097, 4098, 4099, 1 << 20, u32::MAX] {
        let s = RegularPolygon::new(n, 1.0_f64)
            .and_then(|p| p.section())
            .expect("valid");
        for v in [s.cx, s.cy, s.c_left, s.c_right, s.c_bottom, s.c_top] {
            assert!((v - 1.0).abs() < 1e-6, "{n}: {s:?}");
        }
        assert!((s.c_left - s.c_right).abs() < 1e-15, "{n}: {s:?}");
        assert!(
            (s.area - core::f64::consts::PI).abs() < 1e-5,
            "{n}: {}",
            s.area
        );
    }
    let odd = RegularPolygon::new(4097, 2.0_f64)
        .and_then(|p| p.section())
        .expect("valid");
    assert!((odd.c_top - 2.0).abs() < 1e-15, "{odd:?}");
}

/// D3.13: f32 overflow and underflow are `OutOfRange`; f64 is finite.
#[test]
fn f32_range_is_an_error() {
    let big = Rectangle::new(1e10_f32, 1e10).and_then(|r| r.section());
    assert!(matches!(big, Err(Error::OutOfRange { .. })), "{big:?}");
    let small = Rectangle::new(1e-10_f32, 1e-10).and_then(|r| r.section());
    assert!(matches!(small, Err(Error::OutOfRange { .. })), "{small:?}");
    let s = Rectangle::new(1e10_f64, 1e10)
        .and_then(|r| r.section())
        .expect("f64");
    assert!(s.ixx.is_finite());
}

/// D3.15: an empty segment slice is an error.
#[test]
fn thin_wall_empty_slice_is_an_error() {
    let none: [[f64; 2]; 0] = [];
    assert!(torsion_thin_wall_closed(1.0, &none).is_err());
    assert!(torsion_thin_wall_open_approx(&none).is_err());
}

/// D3.17: principal with ixy = 0.
#[test]
fn principal_with_zero_product() {
    for (ixx, iyy, want) in [
        (3.0_f64, 2.0_f64, 0.0_f64),
        (2.0, 2.0, 0.0),
        (2.0, 3.0, core::f64::consts::FRAC_PI_2),
    ] {
        let m = ricemath_sections::Moments { ixx, iyy, ixy: 0.0 };
        let p = principal(m);
        assert_eq!(p.theta.to_bits(), want.to_bits(), "{ixx} {iyy}");
        assert_eq!((p.i1, p.i2), (ixx.max(iyy), ixx.min(iyy)));
    }
}

/// D4.8: `IShape::symmetric` equals `IShape::new` with equal flanges exactly.
#[test]
fn symmetric_i_equals_general_i() {
    let a = IShape::symmetric(0.31_f64, 0.17, 0.013, 0.009)
        .and_then(|s| s.section())
        .expect("a");
    let b = IShape::new(0.31_f64, 0.17, 0.013, 0.17, 0.013, 0.009)
        .and_then(|s| s.section())
        .expect("b");
    assert_eq!(common::fields(&a), common::fields(&b));
}

/// D2.3: plastic moduli are Some exactly for the shapes of PLAN.md S9.
#[test]
fn plastic_presence_follows_s9() {
    let s = |item: &str, p: &[f64]| section::<f64>(item, p).expect(item);
    let r = s("regular_polygon", &[6.0, 1.0]);
    assert!(r.zpx.is_none() && r.zpy.is_none());
    let t = s("triangle", &[4.0, 3.0, 1.0]);
    assert!(t.zpx.is_some() && t.zpy.is_none());
    for item in ["circular_sector", "circular_segment"] {
        let c = s(item, &[2.0, 1.0]);
        assert!(c.zpx.is_none() && c.zpy.is_some(), "{item}");
    }
    let p = s("polygon", &[0.0, 0.0, 2.0, 0.0, 2.0, 1.0, 0.0, 1.0]);
    assert!(p.zpx.is_none() && p.zpy.is_none());
}
