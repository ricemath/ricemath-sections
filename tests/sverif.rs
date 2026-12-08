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
#[ignore = "SVERIF F1: RegularPolygon::section with u32::MAX sides loops 4e9 times (no answer in 5 s)"]
fn regular_polygon_max_sides_answers_in_5_s() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let r = RegularPolygon::new(u32::MAX, 1.0_f64).and_then(|s| s.section());
        let _ = tx.send(r.map(|s| s.area.is_finite()));
    });
    let got = rx.recv_timeout(core::time::Duration::from_secs(5));
    assert!(matches!(got, Ok(Ok(true) | Err(_))), "{got:?}");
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
        let m = Moments { ixx, iyy, ixy: 0.0 };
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

// ---- SVERIF-FIX-3: the statements D3.1-D3.5, D3.9-D3.12, D3.14, D3.16, D3.19, D4.1-D4.18 ----

use ricemath_sections::{Moments, rotate, shift};

/// The 19 constructors: item, input names, a valid input set. "sides" is a count, not a length.
const CTORS: &[(&str, &[&str], &[f64])] = &[
    ("rectangle", &["width", "height"], &[2.0, 3.0]),
    ("circle", &["diameter"], &[2.0]),
    ("hollow_circle", &["diameter", "thickness"], &[2.0, 0.2]),
    ("hollow_rectangle", &["width", "height", "thickness"], &[2.0, 3.0, 0.2]),
    ("ellipse", &["width", "height"], &[2.0, 3.0]),
    (
        "hollow_ellipse",
        &["width", "height", "inner_width", "inner_height"],
        &[2.0, 3.0, 1.5, 2.5],
    ),
    ("triangle", &["base", "height", "apex_offset"], &[4.0, 3.0, 1.0]),
    ("trapezoid", &["bottom_width", "top_width", "height"], &[4.0, 2.0, 3.0]),
    ("regular_polygon", &["sides", "circumradius"], &[6.0, 1.5]),
    ("circular_sector", &["radius", "half_angle"], &[2.0, 1.0]),
    ("circular_segment", &["radius", "half_angle"], &[2.0, 1.0]),
    ("semicircle", &["diameter"], &[2.0]),
    (
        "i_shape",
        &[
            "depth",
            "top_width",
            "top_thickness",
            "bottom_width",
            "bottom_thickness",
            "web_thickness",
        ],
        &[0.3, 0.2, 0.02, 0.15, 0.015, 0.01],
    ),
    (
        "i_shape_symmetric",
        &["depth", "flange_width", "flange_thickness", "web_thickness"],
        &[0.3, 0.2, 0.02, 0.01],
    ),
    (
        "channel",
        &["depth", "flange_width", "flange_thickness", "web_thickness"],
        &[0.3, 0.1, 0.02, 0.01],
    ),
    (
        "tee",
        &["depth", "flange_width", "flange_thickness", "web_thickness"],
        &[0.3, 0.2, 0.02, 0.01],
    ),
    ("angle", &["leg_x", "leg_y", "thickness"], &[0.1, 0.15, 0.01]),
    ("angle_equal", &["leg", "thickness"], &[0.1, 0.01]),
    (
        "z_shape",
        &["depth", "flange_width", "flange_thickness", "web_thickness"],
        &[0.3, 0.1, 0.02, 0.01],
    ),
];

/// True when input `name` of a constructor is a length (I1 applies).
fn is_length(name: &str) -> bool {
    !matches!(name, "sides" | "apex_offset")
}

fn with<T: Float>(p: &[f64], i: usize, v: T) -> Vec<T> {
    let mut q: Vec<T> = p.iter().map(|&x| T::from_f64(x)).collect();
    q[i] = v;
    q
}

fn invalid_name(r: &Result<Section<impl Float>, Error>) -> Option<&'static str> {
    match r {
        Err(Error::InvalidInput { name, .. }) => Some(name),
        _ => None,
    }
}

fn all_finite<T: Float>(s: &Section<T>) -> bool {
    common::fields(s).iter().flatten().all(|v| v.is_finite())
}

fn d3_1_bad_lengths<T: Float>() -> Vec<String> {
    let bad = [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY].map(T::from_f64);
    let mut fails = Vec::new();
    for (item, names, p) in CTORS {
        for (i, name) in names.iter().enumerate().filter(|(_, n)| is_length(n)) {
            for v in bad {
                let r = section::<T>(item, &with(p, i, v));
                if invalid_name(&r) != Some(name) {
                    fails.push(format!("{item} {name}={v:?}: {r:?}"));
                }
            }
        }
    }
    fails
}

/// D3.1: every length input at 0, -1, NaN, +inf, -inf is `InvalidInput` naming it, f32 and f64.
#[test]
fn every_constructor_rejects_bad_lengths() {
    let mut fails = d3_1_bad_lengths::<f64>();
    fails.extend(d3_1_bad_lengths::<f32>());
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

fn d3_2_extremes<T: Float>() -> Vec<String> {
    let mut fails = Vec::new();
    for (item, names, p) in CTORS {
        for (i, name) in names.iter().enumerate().filter(|(_, n)| is_length(n)) {
            let half_angle = *name == "half_angle";
            for v in [T::from_f64(T::MIN_POSITIVE.to_f64() / 2.0), T::MAX] {
                if half_angle && v == T::MAX {
                    continue; // above pi: D3.6
                }
                let r = section::<T>(item, &with(p, i, v));
                let ok = match &r {
                    Ok(s) => all_finite(s),
                    Err(Error::OutOfRange { .. }) => true,
                    // A relation rule (I2, I3) of another input: not the I1 reason.
                    Err(Error::InvalidInput { reason, .. }) => {
                        *reason != "must be finite and greater than 0"
                    }
                    Err(_) => false,
                };
                if !ok {
                    fails.push(format!("{item} {name}={v:?}: {r:?}"));
                }
            }
        }
    }
    fails
}

/// D3.2: a subnormal or MAX length gives finite values or `OutOfRange` (or a relation error).
#[test]
fn every_constructor_answers_subnormal_and_max() {
    let mut fails = d3_2_extremes::<f64>();
    fails.extend(d3_2_extremes::<f32>());
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// D3.3: an inner dimension not less than its outer dimension names the inner dimension.
#[test]
fn inner_not_less_than_outer_is_invalid() {
    let n = |item: &str, p: &[f64]| invalid_name(&section::<f64>(item, p));
    assert_eq!(n("hollow_ellipse", &[2.0, 3.0, 2.0, 2.5]), Some("inner_width"));
    assert_eq!(n("hollow_ellipse", &[2.0, 3.0, 1.5, 3.0]), Some("inner_height"));
    assert_eq!(n("hollow_ellipse", &[2.0, 3.0, 2.5, 2.5]), Some("inner_width"));
    assert_eq!(n("angle", &[0.1, 0.15, 0.1]), Some("thickness"));
    assert_eq!(n("angle_equal", &[0.1, 0.2]), Some("thickness"));
    assert_eq!(n("channel", &[0.3, 0.1, 0.02, 0.1]), Some("web_thickness"));
}

/// D3.4: a wall with 2 t = d or 2 t = d (1 + eps) names the thickness.
#[test]
fn wall_of_half_the_depth_is_invalid() {
    let e = 1.0 + f64::EPSILON;
    for k in [1.0, e] {
        let n = |item: &str, p: &[f64]| invalid_name(&section::<f64>(item, p));
        assert_eq!(n("hollow_circle", &[2.0, 1.0 * k]), Some("thickness"), "{k}");
        assert_eq!(n("hollow_rectangle", &[2.0, 3.0, 1.0 * k]), Some("thickness"));
        for item in ["i_shape_symmetric", "channel", "z_shape"] {
            assert_eq!(
                n(item, &[0.3, 0.2, 0.15 * k, 0.01]),
                Some("flange_thickness"),
                "{item} {k}"
            );
        }
    }
}

/// D3.5: with two bad inputs the first one names the error.
#[test]
fn first_bad_input_names_the_error() {
    let mut fails = Vec::new();
    for (item, names, p) in CTORS {
        let idx: Vec<usize> = (0..names.len()).filter(|&i| is_length(names[i])).collect();
        for w in idx.windows(2) {
            let mut q = p.to_vec();
            q[w[0]] = f64::NAN;
            q[w[1]] = -1.0;
            let r = section::<f64>(item, &q);
            if invalid_name(&r) != Some(names[w[0]]) {
                fails.push(format!("{item}: {r:?}"));
            }
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// D3.9: any finite apex offset is accepted; NaN and inf are `InvalidInput`.
#[test]
fn triangle_apex_offset_range() {
    for a in [-3.0, -1e-300, 0.0, 2.0, 4.0, 9.0] {
        let s = section::<f64>("triangle", &[4.0, 3.0, a]).expect("finite offset");
        assert!(all_finite(&s), "{a}");
    }
    for a in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let r = section::<f64>("triangle", &[4.0, 3.0, a]);
        assert_eq!(invalid_name(&r), Some("apex_offset"), "{a}");
    }
}

/// D3.10: few vertices, collinear vertices and non-finite vertices.
#[test]
fn polygon_input_errors() {
    let v = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]];
    for n in 0..3 {
        assert_eq!(polygon(&v[..n]).err(), Some(Error::TooFewVertices { count: n }));
        assert_eq!(
            polygon_plastic(&v[..n]).err(),
            Some(Error::TooFewVertices { count: n })
        );
    }
    let line = [[0.0, 0.0], [1.0, 1.0], [2.0, 2.0], [3.0, 3.0]];
    assert_eq!(polygon(&line).err(), Some(Error::ZeroArea));
    assert_eq!(polygon_plastic(&line).err(), Some(Error::ZeroArea));
    for bad in [f64::NAN, f64::INFINITY] {
        let w = [[0.0, 0.0], [1.0, 0.0], [1.0, bad]];
        assert!(matches!(polygon(&w), Err(Error::InvalidInput { .. })), "{bad}");
        assert!(
            matches!(polygon_plastic(&w), Err(Error::InvalidInput { .. })),
            "{bad}"
        );
    }
}

fn rect(b: f64, h: f64) -> Section<f64> {
    Rectangle::new(b, h).and_then(|r| r.section()).expect("rect")
}

/// D3.11: an empty or cancelled composite is `ZeroArea`; a bad `add` changes nothing.
#[test]
fn composite_input_errors() {
    let mut c = Composite::<f64>::new();
    assert_eq!(c.section().err(), Some(Error::ZeroArea));
    let r = rect(2.0, 3.0);
    c.add(&r, 0.0, 0.0, 0.0, 1.0).expect("add");
    let before = c.section().expect("one part");
    let nan = f64::NAN;
    let inf = f64::INFINITY;
    for (dx, dy, ang, w, name) in [
        (0.0, 0.0, 0.0, 0.0, "weight"),
        (0.0, 0.0, 0.0, nan, "weight"),
        (0.0, 0.0, 0.0, inf, "weight"),
        (nan, 0.0, 0.0, 1.0, "dx"),
        (0.0, inf, 0.0, 1.0, "dy"),
        (0.0, 0.0, nan, 1.0, "angle"),
    ] {
        let e = c.add(&r, dx, dy, ang, w);
        assert!(
            matches!(e, Err(Error::InvalidInput { name: n, .. }) if n == name),
            "{name}: {e:?}"
        );
        assert_eq!(
            common::fields(&c.section().expect("same")),
            common::fields(&before)
        );
    }
    c.add(&r, 0.0, 0.0, 0.0, -2.0).expect("negative weight");
    assert_eq!(c.section().err(), Some(Error::ZeroArea));
}

/// D3.12: a hole outside the solid parts never gives a centroid outside the box silently.
#[test]
fn composite_hole_outside_the_solid() {
    let mut c = Composite::<f64>::new();
    c.add(&rect(2.0, 2.0), 0.0, 0.0, 0.0, 1.0).expect("solid");
    c.add(&rect(1.0, 1.0), 10.0, 10.0, 0.0, -1.0).expect("hole");
    match c.section() {
        Ok(s) => {
            let c4 = [s.c_left, s.c_right, s.c_bottom, s.c_top];
            assert!(c4.iter().all(|v| *v >= 0.0), "centroid outside box: {s:?}");
        }
        Err(e) => assert!(matches!(e, Error::OutOfRange { .. } | Error::ZeroArea), "{e:?}"),
    }
}

/// D3.14: each torsion function rejects bad inputs and reports an out-of-range result.
#[test]
fn torsion_input_errors() {
    let good: &[(&str, &[f64])] = &[
        ("torsion_circle", &[2.0]),
        ("torsion_hollow_circle", &[2.0, 0.2]),
        ("torsion_ellipse", &[2.0, 3.0]),
        ("torsion_equilateral_triangle", &[2.0]),
        ("torsion_rectangle", &[2.0, 3.0]),
        ("torsion_thin_wall_closed", &[1.0, 4.0, 0.1]),
        ("torsion_thin_wall_open_approx", &[4.0, 0.1]),
    ];
    let mut fails = Vec::new();
    for (item, p) in good {
        assert!(torsion::<f64>(item, p).is_ok(), "{item}");
        for i in 0..p.len() {
            for v in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut q = p.to_vec();
                q[i] = v;
                let r = torsion::<f64>(item, &q);
                if !matches!(r, Err(Error::InvalidInput { .. })) {
                    fails.push(format!("{item} [{i}]={v}: {r:?}"));
                }
            }
        }
        // Lengths scale by s; the enclosed area of the closed thin wall by s^2.
        let at = |s: f64| -> Vec<f32> {
            let area = *item == "torsion_thin_wall_closed";
            let f = |i: usize, v: f64| if area && i == 0 { v * s * s } else { v * s };
            p.iter().enumerate().map(|(i, v)| f(i, *v) as f32).collect()
        };
        let (big, small) = (at(1e12), at(1e-12));
        for q in [big, small] {
            let r = torsion::<f32>(item, &q);
            if !matches!(r, Err(Error::OutOfRange { .. })) {
                fails.push(format!("{item} f32 {q:?}: {r:?}"));
            }
        }
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// D3.16: torsion_rectangle ends its series at aspect ratios 1, 10, 1e6 and 1e-6.
#[test]
fn torsion_rectangle_ends_at_any_aspect() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let r: Vec<_> = [(1.0, 1.0), (10.0, 1.0), (1e6, 1.0), (1e-6, 1.0)]
            .iter()
            .map(|&(w, h)| torsion_rectangle(w, h))
            .collect();
        let _ = tx.send(r);
    });
    let got = rx.recv_timeout(core::time::Duration::from_secs(5)).expect("no hang");
    for r in got {
        assert!(r.expect("finite").is_finite());
    }
}

fn no_panic(label: &str, f: impl FnOnce()) -> Option<String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f))
        .err()
        .map(|_| label.to_string())
}

fn d3_19_specials<T: Float>() -> Vec<String> {
    let sp = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        T::MIN_POSITIVE.to_f64() / 2.0,
        T::MAX.to_f64(),
        -0.0,
    ]
    .map(T::from_f64);
    let one = T::ONE;
    let mut fails = Vec::new();
    for v in sp {
        for (item, names, p) in CTORS {
            for (i, name) in names.iter().enumerate().filter(|(_, n)| **n != "sides") {
                let q = with(p, i, v);
                fails.extend(no_panic(&format!("{item} {name}={v:?}"), || {
                    let _ = section::<T>(item, &q);
                }));
            }
        }
        let poly = [[T::ZERO, T::ZERO], [one, T::ZERO], [one, v], [v, one]];
        fails.extend(no_panic(&format!("polygon {v:?}"), || {
            let _ = polygon(&poly);
            let _ = polygon_plastic(&poly);
        }));
        for item in [
            "torsion_circle",
            "torsion_hollow_circle",
            "torsion_ellipse",
            "torsion_equilateral_triangle",
            "torsion_rectangle",
            "torsion_thin_wall_closed",
            "torsion_thin_wall_open_approx",
        ] {
            for i in 0..3 {
                let mut q = [one, T::from_f64(0.1), one];
                q[i] = v;
                fails.extend(no_panic(&format!("{item} [{i}]={v:?}"), || {
                    let n = if item.ends_with("open_approx") { 2 } else { 3 };
                    let _ = torsion::<T>(item, &q[..n]);
                }));
            }
        }
        fails.extend(no_panic(&format!("transform {v:?}"), || {
            let m = Moments { ixx: v, iyy: one, ixy: v };
            let _ = shift(m, v, v, one);
            let _ = rotate(m, v);
            let _ = principal(m);
        }));
        fails.extend(no_panic(&format!("composite {v:?}"), || {
            let mut c = Composite::<T>::new();
            if let Ok(s) = Rectangle::new(one, one).and_then(|r| r.section()) {
                let _ = c.add(&s, v, v, v, v);
                let _ = c.add(&s, T::ZERO, T::ZERO, T::ZERO, one);
                let _ = c.section();
            }
        }));
        fails.extend(no_panic(&format!("warping {v:?}"), || {
            let h = T::from_f64(0.02);
            if let Ok(s) = IShape::symmetric(v, one, h, h) {
                let _ = (s.warping_constant(), s.shear_centre_y());
            }
            if let Ok(s) = Channel::new(v, one, h, h) {
                let _ = (s.warping_constant(), s.shear_centre_x());
            }
            if let Ok(s) = ZShape::new(v, one, h, h) {
                let _ = (s.warping_constant(), s.shear_centre());
            }
            if let Ok(s) = Angle::new(v, one, h) {
                let _ = s.shear_centre();
            }
        }));
    }
    fails
}

/// D3.19: no public call panics for NaN, inf, subnormal, MAX or -0.0 (f32 and f64).
#[test]
fn special_values_never_panic() {
    let mut fails = d3_19_specials::<f64>();
    fails.extend(d3_19_specials::<f32>());
    assert!(fails.is_empty(), "panics:\n{}", fails.join("\n"));
}
